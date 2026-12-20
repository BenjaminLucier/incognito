//! Configuration for detector thresholds, score weights and operating modes.
//!
//! [`AnalysisConfig`] controls the ensemble of detectors in an [`Engine`](crate::Engine):
//! a semantic operating mode (`high_recall`, `balanced`, `high_precision`), optional global and
//! per-detector/per-entity thresholds, weights and enables. The default is `balanced`, which
//! keeps every current built-in detector's findings.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use crate::{EntityType, Finding};

/// A semantic operating mode for detection trade-offs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "config", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "config", serde(rename_all = "snake_case"))]
pub enum OperatingMode {
    /// Keep low-confidence candidates too; optimise recall.
    HighRecall,
    /// Sensible default: keep current high-precision rules and clear-confidence model findings.
    #[default]
    Balanced,
    /// Raise the floor to reduce weak detections; optimise precision.
    HighPrecision,
}

impl OperatingMode {
    /// The default minimum score for this mode.
    #[must_use]
    pub const fn min_score(self) -> f32 {
        match self {
            Self::HighRecall => 0.0,
            Self::Balanced => 0.35,
            Self::HighPrecision => 0.45,
        }
    }

    /// The mode's configuration/CLI name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::HighRecall => "high_recall",
            Self::Balanced => "balanced",
            Self::HighPrecision => "high_precision",
        }
    }
}

impl fmt::Display for OperatingMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for OperatingMode {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let normalized = value.trim().to_ascii_lowercase().replace('-', "_");
        match normalized.as_str() {
            "high_recall" | "recall" => Ok(Self::HighRecall),
            "balanced" | "default" => Ok(Self::Balanced),
            "high_precision" | "precision" => Ok(Self::HighPrecision),
            other => Err(format!(
                "unknown operating mode {other:?}; choose high_recall, balanced or high_precision"
            )),
        }
    }
}

/// Per-detector configuration overriding the operating mode.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "config", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "config",
    serde(default, deny_unknown_fields, rename_all = "snake_case")
)]
pub struct DetectorConfig {
    /// Whether to run this detector. Disabled detectors are skipped.
    pub enabled: bool,
    /// Minimum effective score for findings from this detector; overrides the global threshold.
    #[cfg_attr(feature = "config", serde(skip_serializing_if = "Option::is_none"))]
    pub threshold: Option<f32>,
    /// Multiplier applied to findings from this detector before overlap resolution.
    pub weight: f32,
}

impl Default for DetectorConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            threshold: None,
            weight: 1.0,
        }
    }
}

/// Per-entity-type configuration overriding detector settings.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "config", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "config",
    serde(default, deny_unknown_fields, rename_all = "snake_case")
)]
pub struct EntityConfig {
    /// Whether findings of this entity type are kept.
    pub enabled: bool,
    /// Minimum effective score for findings of this entity type; overrides detector settings.
    #[cfg_attr(feature = "config", serde(skip_serializing_if = "Option::is_none"))]
    pub threshold: Option<f32>,
    /// Multiplier applied to findings of this entity type before overlap resolution.
    pub weight: f32,
}

impl Default for EntityConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            threshold: None,
            weight: 1.0,
        }
    }
}

/// Error from invalid configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigError {
    message: String,
}

impl ConfigError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    /// The human-readable error message.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for ConfigError {}

/// Detection configuration for an [`Engine`](crate::Engine).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "config", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "config",
    serde(default, deny_unknown_fields, rename_all = "snake_case")
)]
pub struct AnalysisConfig {
    /// Semantic operating mode. Defaults to [`OperatingMode::Balanced`].
    pub mode: OperatingMode,
    /// Global minimum score; when omitted, the mode's default is used.
    #[cfg_attr(feature = "config", serde(skip_serializing_if = "Option::is_none"))]
    pub min_score: Option<f32>,
    /// Per-detector overrides, keyed by detector name (for example `phone_number`).
    pub detectors: BTreeMap<String, DetectorConfig>,
    /// Per-entity overrides, keyed by entity type name (for example `DATE`).
    pub entities: BTreeMap<String, EntityConfig>,
}

impl Default for AnalysisConfig {
    fn default() -> Self {
        Self {
            mode: OperatingMode::Balanced,
            min_score: None,
            detectors: BTreeMap::new(),
            entities: BTreeMap::new(),
        }
    }
}

impl AnalysisConfig {
    /// A configuration for `mode` with defaults everywhere else.
    #[must_use]
    pub fn new(mode: OperatingMode) -> Self {
        Self {
            mode,
            ..Self::default()
        }
    }

    /// Use a specific operating mode.
    #[must_use]
    pub fn with_mode(mut self, mode: OperatingMode) -> Self {
        self.mode = mode;
        self
    }

    /// Set an explicit global minimum score, overriding the mode's default.
    #[must_use]
    pub fn with_min_score(mut self, min_score: f32) -> Self {
        self.min_score = Some(min_score);
        self
    }

    /// Add or replace a per-detector override.
    #[must_use]
    pub fn with_detector(mut self, name: impl AsRef<str>, config: DetectorConfig) -> Self {
        self.detectors
            .insert(name.as_ref().to_ascii_lowercase(), config);
        self
    }

    /// Add or replace a per-entity override.
    #[must_use]
    pub fn with_entity(mut self, name: impl AsRef<str>, config: EntityConfig) -> Self {
        self.entities
            .insert(name.as_ref().to_ascii_uppercase(), config);
        self
    }

    /// Normalize detector names to lowercase and entity names to uppercase for lookup.
    pub fn normalize(&mut self) {
        let detectors = std::mem::take(&mut self.detectors);
        self.detectors = detectors
            .into_iter()
            .map(|(name, config)| (name.to_ascii_lowercase(), config))
            .collect();
        let entities = std::mem::take(&mut self.entities);
        self.entities = entities
            .into_iter()
            .map(|(name, config)| (name.to_ascii_uppercase(), config))
            .collect();
    }

    /// The effective global minimum score: explicit `min_score` or the mode's default.
    #[must_use]
    pub fn effective_min_score(&self) -> f32 {
        self.min_score.unwrap_or_else(|| self.mode.min_score())
    }

    /// Look up a detector override by name, case-insensitively.
    fn detector_config(&self, detector_name: &str) -> Option<&DetectorConfig> {
        self.detectors.get(detector_name).or_else(|| {
            detector_name
                .bytes()
                .any(|byte| byte.is_ascii_uppercase())
                .then(|| self.detectors.get(&detector_name.to_ascii_lowercase()))
                .flatten()
        })
    }

    /// Look up an entity override by type name, case-insensitively.
    fn entity_config(&self, entity_name: &str) -> Option<&EntityConfig> {
        self.entities.get(entity_name).or_else(|| {
            entity_name
                .bytes()
                .any(|byte| byte.is_ascii_lowercase())
                .then(|| self.entities.get(&entity_name.to_ascii_uppercase()))
                .flatten()
        })
    }

    /// Whether a detector is enabled (unknown detectors are enabled).
    #[must_use]
    pub fn detector_enabled(&self, detector_name: &str) -> bool {
        self.detector_config(detector_name)
            .is_none_or(|config| config.enabled)
    }

    /// Return the adjusted score for a finding, or `None` when it is disabled or below threshold.
    ///
    /// The effective threshold is the entity threshold if set, otherwise the detector threshold if
    /// set, otherwise the effective global minimum score. Detector and entity weights multiply.
    #[must_use]
    pub fn filter_finding(&self, detector_name: &str, finding: Finding) -> Option<Finding> {
        if !finding.score.is_finite() {
            return None;
        }
        let detector = self.detector_config(detector_name);
        if detector.is_some_and(|config| !config.enabled) {
            return None;
        }
        let entity = self.entity_config(finding.entity.as_str());
        if entity.is_some_and(|config| !config.enabled) {
            return None;
        }
        let det_weight = detector.map_or(1.0, |config| config.weight);
        let ent_weight = entity.map_or(1.0, |config| config.weight);
        let score = (finding.score * det_weight * ent_weight).clamp(0.0, 1.0);
        let threshold = entity
            .and_then(|config| config.threshold)
            .or_else(|| detector.and_then(|config| config.threshold))
            .unwrap_or_else(|| self.effective_min_score());
        if score >= threshold {
            let mut finding = finding;
            finding.score = score;
            Some(finding)
        } else {
            None
        }
    }

    /// Validate thresholds and weights, and ensure names are usable.
    ///
    /// # Errors
    ///
    /// Returns an error for a non-finite or out-of-range threshold, a negative or non-finite
    /// weight, or an empty detector/entity name.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if let Some(min_score) = self.min_score {
            validate_score("min_score", min_score)?;
        }
        for (name, config) in &self.detectors {
            if name.trim().is_empty() {
                return Err(ConfigError::new("detector names cannot be empty"));
            }
            if let Some(threshold) = config.threshold {
                validate_score(&format!("detectors.{name}.threshold"), threshold)?;
            }
            validate_weight(&format!("detectors.{name}.weight"), config.weight)?;
        }
        for (name, config) in &self.entities {
            if name.trim().is_empty() {
                return Err(ConfigError::new("entity names cannot be empty"));
            }
            if let Some(threshold) = config.threshold {
                validate_score(&format!("entities.{name}.threshold"), threshold)?;
            }
            validate_weight(&format!("entities.{name}.weight"), config.weight)?;
        }
        Ok(())
    }

    /// The detector/entity name check used by `filter_finding` for a custom finding.
    #[must_use]
    pub fn entity_enabled(&self, entity: &EntityType) -> bool {
        self.entity_config(entity.as_str())
            .is_none_or(|config| config.enabled)
    }
}

fn validate_score(name: &str, value: f32) -> Result<(), ConfigError> {
    if !value.is_finite() || !(0.0..=1.0).contains(&value) {
        return Err(ConfigError::new(format!(
            "{name} must be between 0 and 1, got {value}"
        )));
    }
    Ok(())
}

fn validate_weight(name: &str, value: f32) -> Result<(), ConfigError> {
    if !value.is_finite() || value < 0.0 {
        return Err(ConfigError::new(format!(
            "{name} must be a non-negative finite number, got {value}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_have_expected_thresholds_and_parse_names() {
        assert_eq!(OperatingMode::default(), OperatingMode::Balanced);
        assert_eq!(
            OperatingMode::from_str("high_recall"),
            Ok(OperatingMode::HighRecall)
        );
        assert_eq!(
            OperatingMode::from_str("high-precision"),
            Ok(OperatingMode::HighPrecision)
        );
        assert_eq!(OperatingMode::HighRecall.min_score(), 0.0);
        assert_eq!(OperatingMode::Balanced.min_score(), 0.35);
        assert_eq!(OperatingMode::HighPrecision.min_score(), 0.45);
        assert!(OperatingMode::from_str("unknown").is_err());
    }

    #[test]
    fn filters_by_threshold_detector_entity_and_weight() {
        let finding = || {
            Finding::new(
                EntityType::EMAIL_ADDRESS,
                (0..4).into(),
                0.4,
                "email_address",
            )
        };
        let config = AnalysisConfig::default();
        assert_eq!(
            config
                .filter_finding("email_address", finding())
                .unwrap()
                .score,
            0.4
        );
        let high = AnalysisConfig::new(OperatingMode::HighPrecision);
        assert!(high.filter_finding("email_address", finding()).is_none());
        let lowered = AnalysisConfig::default().with_detector(
            "email_address",
            DetectorConfig {
                threshold: Some(0.2),
                weight: 0.5,
                ..DetectorConfig::default()
            },
        );
        assert!(
            (lowered
                .filter_finding("email_address", finding())
                .unwrap()
                .score
                - 0.2)
                .abs()
                < 1e-6
        );
        let entity = AnalysisConfig::default().with_entity(
            "EMAIL_ADDRESS",
            EntityConfig {
                enabled: false,
                ..EntityConfig::default()
            },
        );
        assert!(entity.filter_finding("email_address", finding()).is_none());
    }

    #[test]
    fn validates_scores_and_weights() {
        let config = AnalysisConfig::default().with_min_score(1.5);
        assert!(config.validate().is_err());
        let config = AnalysisConfig::default().with_detector(
            "email_address",
            DetectorConfig {
                weight: -1.0,
                ..DetectorConfig::default()
            },
        );
        assert!(config.validate().is_err());
    }
}
