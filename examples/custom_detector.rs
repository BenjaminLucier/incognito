//! A detector of your own beside the built-in ones.

use incognito::{AnalysisContext, Detector, Engine, EntityType, Finding, Span, Strategy};

// ANCHOR: detector
/// Finds ticket numbers written `TCK-` followed by digits.
struct Ticket;

impl Detector for Ticket {
    fn name(&self) -> &'static str {
        "ticket"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        text.match_indices("TCK-")
            .filter_map(|(start, prefix)| {
                let digits = text[start + prefix.len()..]
                    .bytes()
                    .take_while(u8::is_ascii_digit)
                    .count();
                (digits > 0).then(|| {
                    let span = Span::new(start, start + prefix.len() + digits);
                    Finding::new(EntityType::new("TICKET"), span, 1.0, self.name())
                })
            })
            .collect()
    }
}
// ANCHOR_END: detector

fn main() {
    // ANCHOR: use
    let engine = Engine::new().with_detector(Ticket);
    let cleaned = engine.redact("TCK-42 from jane@example.com", &Strategy::Replace);
    assert_eq!(cleaned, "<TICKET> from <EMAIL_ADDRESS>");
    // ANCHOR_END: use
}
