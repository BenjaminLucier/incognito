//! Loading incognito's detection configuration from TOML, environment and flags.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use etcetera::BaseStrategy;
use figment::Figment;
use figment::providers::{Env, Format, Serialized, Toml};
use incognito::{AnalysisConfig, OperatingMode};
use serde::Serialize;

/// The commented configuration template written by `incognito config init`.
pub(crate) const TEMPLATE: &str = r#"# incognito detection configuration. Flags and INCOGNITO_* environment variables
# override this file. Detector names are lowercase; entity names are uppercase.
#
# mode = "balanced"              # high_recall | balanced | high_precision
# min_score = 0.35
#
# [detectors.phone_number]
# enabled = true
# threshold = 0.45
# weight = 1.0
#
# [entities.DATE]
# enabled = true
# threshold = 0.5
# weight = 1.0
"#;

#[derive(Debug, Serialize)]
struct Overrides {
    #[serde(skip_serializing_if = "Option::is_none")]
    mode: Option<OperatingMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    min_score: Option<f32>,
}

/// The configuration file path: `--config`/`INCOGNITO_CONFIG`, otherwise
/// `~/.config/incognito/config.toml` (or `$XDG_CONFIG_HOME/incognito/config.toml`).
pub(crate) fn path(flag: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(path) = flag {
        return Ok(path);
    }
    let strategy = etcetera::choose_base_strategy().context("finding your home directory")?;
    Ok(strategy.config_dir().join("incognito").join("config.toml"))
}

/// Load and validate the merged configuration.
pub(crate) fn load(
    path: &Path,
    mode: Option<&str>,
    min_score: Option<f32>,
) -> Result<AnalysisConfig> {
    let mode = mode
        .map(str::parse::<OperatingMode>)
        .transpose()
        .map_err(anyhow::Error::msg)?;
    let overrides = Overrides { mode, min_score };
    let mut figment = Figment::new();
    if path.exists() {
        figment = figment.merge(Toml::file_exact(path));
    }
    let mut config: AnalysisConfig = figment
        .merge(
            Env::prefixed("INCOGNITO_")
                .split("__")
                .ignore(&["config", "model_dir"]),
        )
        .merge(Serialized::defaults(&overrides))
        .extract()
        .with_context(|| {
            format!(
                "reading configuration from {} (and INCOGNITO_* environment)",
                path.display()
            )
        })?;
    config.normalize();
    config.validate().map_err(anyhow::Error::msg)?;
    Ok(config)
}
