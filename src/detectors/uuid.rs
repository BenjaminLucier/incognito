use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// How sure this detector is of a UUID it finds. A UUID names a record, not a person, so it is
/// below the score of the detectors for things that are personal data in themselves.
const SCORE: f32 = 0.5;

/// Finds UUIDs written as `550e8400-e29b-41d4-a716-446655440000`.
///
/// Eight, four, four, four and twelve hex digits split by hyphens, in either case. The version
/// digit must be 1 to 8 and the variant digit 8, 9, a or b, which is what RFC 4122 and RFC 9562
/// issue. The all-zero nil UUID is left alone, and so are 32 hex digits with no hyphens.
///
/// ```
/// use incognito::{Detector, EntityType, Uuid};
///
/// let context = incognito::AnalysisContext::new("Request 550e8400-e29b-41d4-a716-446655440000 failed.");
/// let findings = Uuid::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::UUID);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct Uuid;

impl Uuid {
    /// A detector for UUIDs. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for Uuid {
    fn name(&self) -> &'static str {
        "uuid"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        UUID.find_iter(text)
            .filter(|found| is_issued(found.as_str()) && !in_a_chain(text, found.range()))
            .map(|found| {
                Finding::new(
                    EntityType::UUID,
                    Span::new(found.start(), found.end()),
                    SCORE,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether the version and variant digits are ones a UUID can have. This rules out the nil UUID.
fn is_issued(candidate: &str) -> bool {
    let bytes = candidate.as_bytes();
    // Positions of the version digit (the first of the third group) and the variant digit.
    matches!(bytes[14], b'1'..=b'8') && matches!(bytes[19], b'8' | b'9' | b'a' | b'b' | b'A' | b'B')
}

/// Whether another group of hex digits as long as a UUID's is joined on by a hyphen, as in a longer
/// identifier. A prefix such as `trace-` or `id-ab-` is not a group, so a UUID after it is found.
fn in_a_chain(text: &str, found: Range<usize>) -> bool {
    let bytes = text.as_bytes();
    let word = |byte: &u8| byte.is_ascii_alphanumeric() || *byte == b'_';
    let group_is_uuid_sized =
        |group: &[u8]| matches!(group.len(), 4 | 8 | 12) && group.iter().all(u8::is_ascii_hexdigit);
    let before = &bytes[..found.start];
    if let [rest @ .., b'-'] = before {
        let start = rest
            .iter()
            .rposition(|byte| !word(byte))
            .map_or(0, |at| at + 1);
        if group_is_uuid_sized(&rest[start..]) {
            return true;
        }
    }
    let after = &bytes[found.end..];
    if let [b'-', rest @ ..] = after {
        let end = rest
            .iter()
            .position(|byte| !word(byte))
            .unwrap_or(rest.len());
        if group_is_uuid_sized(&rest[..end]) {
            return true;
        }
    }
    false
}

static UUID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"\b[0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}",
        r"-[0-9A-Fa-f]{12}\b",
    ))
    .expect("the UUID pattern is valid")
});
