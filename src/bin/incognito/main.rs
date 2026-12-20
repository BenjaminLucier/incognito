//! The `incognito` command: redact personal data in text, reading standard input or a file and
//! writing the result to standard output. With the `embedding` feature, also downloads optional
//! model weights and runs a local embedding detector.

mod config;
mod theme;

use std::io::{ErrorKind, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use incognito::{AnalysisConfig, Engine, Strategy};
#[cfg(feature = "embedding")]
use incognito::{EmbeddingDetector, ModelId, ModelStore};

/// Redact personal data in text.
#[derive(Parser)]
#[command(
    name = "incognito",
    version,
    about,
    styles = theme::clap_styles()
)]
struct Args {
    /// Use an embedding model for redaction (requires the `embedding` feature and downloaded weights).
    #[cfg(feature = "embedding")]
    #[arg(long, value_name = "MODEL")]
    model: Option<String>,

    /// Detection configuration file.
    #[arg(long, global = true, env = "INCOGNITO_CONFIG", value_name = "PATH")]
    config: Option<PathBuf>,

    /// Operating mode: `high_recall`, `balanced` or `high_precision`.
    #[arg(long, global = true, value_name = "MODE")]
    mode: Option<String>,

    /// Minimum score threshold, overriding the mode's default.
    #[arg(long, global = true, value_name = "SCORE")]
    min_score: Option<f32>,

    #[command(subcommand)]
    command: Option<Command>,

    /// File to read; standard input is read when omitted.
    #[arg(value_name = "FILE")]
    file: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Command {
    /// Show or create the detection configuration.
    Config {
        #[command(subcommand)]
        action: Option<ConfigAction>,
    },
    /// Manage downloaded embedding model weights.
    #[cfg(feature = "embedding")]
    Models {
        #[command(subcommand)]
        command: ModelsCommand,
    },
}

#[derive(Subcommand)]
enum ConfigAction {
    /// Write a commented configuration template.
    Init,
    /// Print the resolved configuration in effect.
    Show,
    /// Print the configuration file path.
    Path,
}

#[cfg(feature = "embedding")]
#[derive(Clone, Subcommand)]
enum ModelsCommand {
    /// List supported models, licenses, sizes and cache status.
    List,
    /// Download model weights into the local cache and verify their SHA-256.
    Download {
        /// Model id; omit with --all to download every model.
        model: Option<String>,
        /// Download every supported model.
        #[arg(long)]
        all: bool,
    },
    /// Verify downloaded model files against their pinned SHA-256 hashes.
    Check {
        /// Model id; omit with --all to check every model.
        model: Option<String>,
        /// Check every supported model.
        #[arg(long)]
        all: bool,
    },
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let mut stderr = anstream::stderr();
            let _ = writeln!(stderr, "{} {error:#}", theme::paint(theme::BAD, "error:"));
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let args = Args::parse();
    match args.command.as_ref() {
        Some(Command::Config { action }) => return config_command(action.as_ref(), &args),
        #[cfg(feature = "embedding")]
        Some(Command::Models { command }) => return run_models(command.clone()),
        None => {}
    }
    let config_path = config::path(args.config)?;
    let analysis = config::load(&config_path, args.mode.as_deref(), args.min_score)?;
    let text = if let Some(path) = &args.file {
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?
    } else {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .context("reading standard input")?;
        text
    };
    #[cfg(feature = "embedding")]
    let engine = if let Some(model) = &args.model {
        let model_id: ModelId = model.parse::<ModelId>().map_err(anyhow::Error::msg)?;
        let store = ModelStore::new()?;
        Engine::new()
            .with_detector(EmbeddingDetector::load(&store, model_id)?)
            .with_config(analysis)
    } else {
        Engine::new().with_config(analysis)
    };
    #[cfg(not(feature = "embedding"))]
    let engine = Engine::new().with_config(analysis);
    let cleaned = engine.redact(&text, &Strategy::Replace);
    write_output(&cleaned)
}

fn config_command(action: Option<&ConfigAction>, args: &Args) -> Result<()> {
    let path = config::path(args.config.clone())?;
    match action {
        None | Some(ConfigAction::Path) => write_output(&format!("{}\n", path.display())),
        Some(ConfigAction::Init) => {
            if path.exists() {
                bail!("{} already exists", path.display());
            }
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("creating {}", parent.display()))?;
            }
            std::fs::write(&path, config::TEMPLATE)
                .with_context(|| format!("writing {}", path.display()))?;
            let mut stderr = anstream::stderr();
            let _ = writeln!(
                stderr,
                "{} {}",
                theme::paint(theme::GOOD, "✓ Wrote"),
                theme::paint(theme::INFO, path.display())
            );
            Ok(())
        }
        Some(ConfigAction::Show) => {
            let config: AnalysisConfig = config::load(&path, args.mode.as_deref(), args.min_score)?;
            let text = toml::to_string_pretty(&config).context("formatting configuration")?;
            write_output(&text)
        }
    }
}

#[cfg(feature = "embedding")]
fn selected_models(model: Option<String>, all: bool) -> Result<Vec<ModelId>> {
    if all {
        if model.is_some() {
            bail!("pass a model id or --all, not both");
        }
        return Ok(ModelId::ALL.to_vec());
    }
    let Some(model) = model else {
        bail!("pass a model id or --all");
    };
    Ok(vec![model.parse::<ModelId>().map_err(anyhow::Error::msg)?])
}

#[cfg(feature = "embedding")]
fn run_models(command: ModelsCommand) -> Result<()> {
    let store = ModelStore::new()?;
    match command {
        ModelsCommand::List => {
            println!("Model cache: {}", store.cache_dir().display());
            for model in ModelId::ALL {
                let spec = model.spec();
                let status = if store.is_downloaded(model) {
                    "downloaded"
                } else {
                    "not downloaded"
                };
                println!("{}  ({})", spec.display_name, spec.id);
                println!(
                    "  license: {}  architecture: {}  size: {} MB  status: {status}",
                    spec.license,
                    match spec.architecture {
                        incognito::Architecture::Bert => "BERT",
                        incognito::Architecture::DebertaV2 => "DeBERTa-v2",
                    },
                    spec.total_bytes().div_ceil(1_000_000),
                );
                println!(
                    "  source: https://huggingface.co/{} @ {}",
                    spec.repo, spec.revision
                );
                println!("  {}", spec.attribution);
            }
        }
        ModelsCommand::Download { model, all } => {
            for model_id in selected_models(model, all)? {
                let spec = model_id.spec();
                println!(
                    "Downloading {} ({}) into {} ...",
                    spec.display_name,
                    spec.license,
                    store.model_dir(model_id).display()
                );
                let files = store.download(model_id)?;
                println!(
                    "Verified {} files ({} MB): {}",
                    spec.files.len(),
                    spec.total_bytes().div_ceil(1_000_000),
                    files.directory().display()
                );
            }
        }
        ModelsCommand::Check { model, all } => {
            for model_id in selected_models(model, all)? {
                store.verify(model_id)?;
                println!("{model_id}: ok");
            }
        }
    }
    Ok(())
}

fn write_output(text: &str) -> Result<()> {
    let mut stdout = anstream::stdout();
    match stdout.write_all(text.as_bytes()) {
        Ok(()) => {
            let _ = stdout.flush();
            Ok(())
        }
        // A closed pipe (`incognito file | head`) is not a failure.
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(error).context("writing standard output"),
    }
}
