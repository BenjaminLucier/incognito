//! Using a context provider, a typed extension and a contextual detector pass.

use incognito::{
    AnalysisContext, ContextBuilder, ContextProvider, Detector, Engine, EntityType, Finding, Span,
    Strategy,
};

/// Data a context provider adds to the analysis context for this run.
struct CueWords(Vec<String>);

struct CuesProvider {
    words: Vec<String>,
}

impl ContextProvider for CuesProvider {
    fn name(&self) -> &'static str {
        "cue_words"
    }

    fn augment(&self, builder: &mut ContextBuilder<'_>) {
        builder.insert(CueWords(self.words.clone()));
    }
}

/// A primary detector that uses an extension when present.
struct CueMatcher;

impl Detector for CueMatcher {
    fn name(&self) -> &'static str {
        "cue_matcher"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let Some(CueWords(words)) = context.extension::<CueWords>() else {
            return Vec::new();
        };
        let text = context.text();
        let mut findings = Vec::new();
        for word in words {
            for (start, found) in text.match_indices(word) {
                findings.push(Finding::new(
                    EntityType::new("CUE"),
                    Span::new(start, start + found.len()),
                    0.5,
                    self.name(),
                ));
            }
        }
        findings
    }
}

/// A contextual detector that sees the primary findings and adds a reminder span.
struct Reminder;

impl Detector for Reminder {
    fn name(&self) -> &'static str {
        "reminder"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        if context.prior_findings().is_empty() || context.is_empty() {
            return Vec::new();
        }
        vec![Finding::new(
            EntityType::new("REMINDER"),
            Span::new(0, 1),
            0.5,
            self.name(),
        )]
    }
}

fn main() {
    let engine = Engine::empty()
        .with_context_provider(CuesProvider {
            words: vec!["secret".to_owned()],
        })
        .with_detector(CueMatcher)
        .with_contextual_detector(Reminder);
    let cleaned = engine.redact("a secret reminder", &Strategy::Replace);
    assert_eq!(cleaned, "<REMINDER> <CUE> reminder");
}
