//! Context helpers, typed extensions, context providers, contextual passes and parallel order.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use incognito::{
    AnalysisContext, ContextBuilder, ContextProvider, Detector, DocumentContext, Engine,
    EntityType, Extensions, Finding, Span,
};

fn finding(
    entity: &'static str,
    start: usize,
    end: usize,
    score: f32,
    detector: &'static str,
) -> Finding {
    Finding::new(
        EntityType::new(entity),
        Span::new(start, end),
        score,
        detector,
    )
}

fn detect(detector: &impl Detector, text: &str) -> Vec<Finding> {
    let context = AnalysisContext::new(text);
    detector.detect(&context)
}

#[test]
fn document_context_finds_lines_sentences_and_tokens() {
    let text = "On call.\nSecond line here.\n";
    let second = text.find("Second").expect("present");
    let document = DocumentContext::new(text);
    assert_eq!(document.len(), text.len());
    assert!(!document.is_empty());
    assert_eq!(document.lines().len(), 2);
    assert_eq!(document.sentence_bounds(0), 0..8);
    assert_eq!(
        document.sentence_bounds(second),
        second..second + "Second line here.".len()
    );
    assert_eq!(document.token_bounds(0), Some(0..2));
    let context = AnalysisContext::new(text);
    assert_eq!(context.line_at(0), "On call.");
    assert_eq!(context.line_at(second), "Second line here.");
    assert_eq!(context.sentence_at(0), "On call.");
    assert_eq!(context.surrounding(Span::new(3, 7), 1, 2), " call.\n");
}

#[test]
fn context_handles_multibyte_surrounding() {
    let context = AnalysisContext::new("😀Alice😀");
    let span = Span::new(4, 9);
    let text = context.surrounding(span, 1, 1);
    assert_eq!(text, "😀Alice😀");
    assert_eq!(context.sentence_at(0), "😀Alice😀");
}

#[test]
fn extensions_hold_typed_values() {
    let mut extensions = Extensions::new();
    assert!(!extensions.contains::<u32>());
    extensions.insert(42u32);
    assert_eq!(extensions.get::<u32>(), Some(&42));
    extensions.insert(String::from("value"));
    assert_eq!(
        extensions.get::<String>().map(String::as_str),
        Some("value")
    );
    assert_eq!(extensions.get::<u64>(), None);
}

struct Marker(&'static str);

struct MarkerProvider;

impl ContextProvider for MarkerProvider {
    fn name(&self) -> &'static str {
        "marker_provider"
    }

    fn augment(&self, builder: &mut ContextBuilder<'_>) {
        let _ = builder.text();
        let _ = builder.document();
        builder.insert(Marker("present"));
    }
}

struct MarkerDetector;

impl Detector for MarkerDetector {
    fn name(&self) -> &'static str {
        "marker_detector"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        context
            .extension::<Marker>()
            .filter(|marker| marker.0 == "present" && !context.text().is_empty())
            .map(|_| finding("MARKER", 0, context.text().len(), 1.0, self.name()))
            .into_iter()
            .collect()
    }
}

#[test]
fn context_providers_run_before_primary_detectors() {
    let with_provider = Engine::empty()
        .with_context_provider(MarkerProvider)
        .with_detector(MarkerDetector);
    let findings = with_provider.detect("text");
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].entity, EntityType::new("MARKER"));
    let without_provider = Engine::empty().with_detector(MarkerDetector);
    assert_eq!(without_provider.detect("text"), Vec::<Finding>::new());
}

struct Primary;

impl Detector for Primary {
    fn name(&self) -> &'static str {
        "primary"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        assert_eq!(context.prior_findings().len(), 0);
        vec![finding("PRIMARY", 0, 1, 1.0, self.name())]
    }
}

struct SeesPrimary;

impl Detector for SeesPrimary {
    fn name(&self) -> &'static str {
        "sees_primary"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let has_primary = context
            .prior_findings()
            .iter()
            .any(|finding| finding.entity == EntityType::new("PRIMARY"));
        if has_primary {
            vec![finding("SECOND", 2, 3, 1.0, self.name())]
        } else {
            Vec::new()
        }
    }
}

struct SeesBoth;

impl Detector for SeesBoth {
    fn name(&self) -> &'static str {
        "sees_both"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let entities: Vec<_> = context
            .prior_findings()
            .iter()
            .map(|finding| finding.entity.as_str().to_owned())
            .collect();
        if entities.contains(&"PRIMARY".to_owned()) && entities.contains(&"SECOND".to_owned()) {
            vec![finding("THIRD", 4, 5, 1.0, self.name())]
        } else {
            Vec::new()
        }
    }
}

#[test]
fn contextual_detectors_see_prior_findings_in_order() {
    let engine = Engine::empty()
        .with_detector(Primary)
        .with_contextual_detector(SeesPrimary)
        .with_contextual_detector(SeesBoth);
    let findings = engine.detect("abcde");
    let entities: Vec<_> = findings.iter().map(|f| f.entity.as_str()).collect();
    assert_eq!(entities, vec!["PRIMARY", "SECOND", "THIRD"]);
}

struct Counting;

impl Detector for Counting {
    fn name(&self) -> &'static str {
        "counting"
    }

    fn detect(&self, _context: &AnalysisContext<'_>) -> Vec<Finding> {
        vec![finding("COUNT", 0, 1, 1.0, self.name())]
    }
}

#[test]
fn parallel_primary_pass_matches_sequential_order() {
    let sequential = Engine::empty()
        .with_parallel(false)
        .with_detector(Primary)
        .with_detector(Counting);
    let parallel = Engine::empty()
        .with_parallel(true)
        .with_detector(Primary)
        .with_detector(Counting);
    let expected = sequential.detect("abcd");
    for _ in 0..8 {
        assert_eq!(parallel.detect("abcd"), expected);
    }
    assert_eq!(detect(&Counting, "abcd").len(), 1);
}

struct CountingProvider(Arc<AtomicUsize>);

impl ContextProvider for CountingProvider {
    fn name(&self) -> &'static str {
        "counting_provider"
    }

    fn augment(&self, _builder: &mut ContextBuilder<'_>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn context_provider_runs_once_per_detect_call() {
    let calls = Arc::new(AtomicUsize::new(0));
    let engine = Engine::empty().with_context_provider(CountingProvider(Arc::clone(&calls)));
    let _ = engine.detect("first");
    let _ = engine.detect("second");
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[cfg(feature = "phone")]
#[test]
fn phone_number_score_uses_sentence_context() {
    use incognito::PhoneNumber;

    let with_cue = detect(&PhoneNumber::new(), "Call (415) 555-0132 today.");
    assert_eq!(with_cue.len(), 1);
    assert!((with_cue[0].score - 0.45).abs() < f32::EPSILON);
    let without_cue = detect(&PhoneNumber::new(), "The number (415) 555-0132 is listed.");
    assert_eq!(without_cue.len(), 1);
    assert!((without_cue[0].score - 0.4).abs() < f32::EPSILON);
    let other_sentence = detect(&PhoneNumber::new(), "Call now. (415) 555-0132");
    assert_eq!(other_sentence.len(), 1);
    assert!((other_sentence[0].score - 0.4).abs() < f32::EPSILON);
}
