//! The `incognito` command: redact personal data in text, reading standard input or a file and
//! writing the result to standard output.

mod theme;

use std::io::{ErrorKind, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::Parser;
use incognito::{Engine, Strategy};

/// Redact personal data in text.
#[derive(Parser)]
#[command(
    name = "incognito",
    version,
    about,
    styles = theme::clap_styles()
)]
struct Args {
    /// File to read; standard input is read when omitted.
    #[arg(value_name = "FILE")]
    file: Option<PathBuf>,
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
    let text = if let Some(path) = &args.file {
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?
    } else {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .context("reading standard input")?;
        text
    };
    let cleaned = Engine::new().redact(&text, &Strategy::Replace);
    write_output(&cleaned)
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
        Err(error) => Err(error).context("writing to standard output"),
    }
}
