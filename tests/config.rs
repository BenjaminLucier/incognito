//! Detection configuration: operating modes, detector/entity thresholds and weights.

use incognito::{
    AnalysisConfig, AnalysisContext, Detector, DetectorConfig, Engine, EntityConfig, EntityType,
    Finding, OperatingMode, Span,
};

struct Fixed(Vec<Finding>);

impl Detector for Fixed {
    fn name(&self) -> &'static str {
        "fixed"
    }

    fn detect(&self, _context: &AnalysisContext<'_>) -> Vec<Finding> {
        self.0.clone()
    }
}

fn finding(entity: &'static str, score: f32) -> Finding {
    Finding::new(EntityType::new(entity), Span::new(0, 4), score, "fixed")
}

fn engine(config: AnalysisConfig, finding: Finding) -> Vec<Finding> {
    Engine::empty()
        .with_detector(Fixed(vec![finding]))
        .with_config(config)
        .detect("text")
}

#[test]
fn modes_change_the_default_score_floor() {
    let low = finding("TEST", 0.4);
    assert_eq!(
        engine(AnalysisConfig::new(OperatingMode::HighRecall), low.clone()).len(),
        1
    );
    assert_eq!(
        engine(AnalysisConfig::new(OperatingMode::Balanced), low.clone()).len(),
        1
    );
    assert_eq!(
        engine(AnalysisConfig::new(OperatingMode::HighPrecision), low).len(),
        0
    );
    assert_eq!(
        engine(
            AnalysisConfig::new(OperatingMode::HighRecall).with_min_score(0.5),
            finding("TEST", 0.4)
        )
        .len(),
        0
    );
}

#[test]
fn detector_and_entity_overrides_control_keep_and_weight() {
    let disabled_detector = AnalysisConfig::default().with_detector(
        "fixed",
        DetectorConfig {
            enabled: false,
            ..DetectorConfig::default()
        },
    );
    assert_eq!(engine(disabled_detector, finding("TEST", 1.0)).len(), 0);

    let disabled_entity = AnalysisConfig::default().with_entity(
        "TEST",
        EntityConfig {
            enabled: false,
            ..EntityConfig::default()
        },
    );
    assert_eq!(engine(disabled_entity, finding("TEST", 1.0)).len(), 0);

    let weighted = AnalysisConfig::default()
        .with_detector(
            "fixed",
            DetectorConfig {
                threshold: Some(0.2),
                weight: 0.5,
                ..DetectorConfig::default()
            },
        )
        .with_entity(
            "TEST",
            EntityConfig {
                threshold: Some(0.05),
                weight: 0.5,
                ..EntityConfig::default()
            },
        );
    let findings = engine(weighted, finding("TEST", 0.4));
    assert_eq!(findings.len(), 1);
    assert!((findings[0].score - 0.1).abs() < 1e-6);
}

#[test]
fn validation_rejects_bad_thresholds_and_weights() {
    let config = AnalysisConfig::default().with_min_score(f32::NAN);
    assert!(config.validate().is_err());
    let config = AnalysisConfig::default().with_min_score(1.1);
    assert!(config.validate().is_err());
    let config = AnalysisConfig::default().with_detector(
        "fixed",
        DetectorConfig {
            weight: -1.0,
            ..DetectorConfig::default()
        },
    );
    assert!(config.validate().is_err());
}
