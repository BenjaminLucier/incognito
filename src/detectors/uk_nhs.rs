use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// The score of an NHS number: ten digits in this shape pass the check one time in eleven.
const SCORE: f32 = 0.5;

/// Finds UK National Health Service numbers, such as `943 476 5919`.
///
/// Ten digits in groups of three, three and four, split by spaces or by hyphens, the same one
/// twice. The last digit is a check digit of the first nine: they are multiplied by 10 down to 2
/// and added, and the check digit brings the sum up to a multiple of 11.
///
/// ```
/// use incognito::{Detector, EntityType, UkNhs};
///
/// let context = incognito::AnalysisContext::new("NHS number 943 476 5919.");
/// let findings = UkNhs::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::UK_NHS);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct UkNhs;

impl UkNhs {
    /// A detector for NHS numbers. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for UkNhs {
    fn name(&self) -> &'static str {
        "uk_nhs"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        NHS.find_iter(text)
            .filter(|found| {
                let bytes = found.as_str().as_bytes();
                bytes[3] == bytes[7] && is_nhs(bytes) && !in_a_chain(text, found.range())
            })
            .map(|found| {
                Finding::new(
                    EntityType::UK_NHS,
                    Span::new(found.start(), found.end()),
                    SCORE,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether the digits of `candidate` end in the check digit the first nine give.
fn is_nhs(candidate: &[u8]) -> bool {
    let sum: u32 = candidate
        .iter()
        .filter(|byte| byte.is_ascii_digit())
        .zip((1..=10).rev())
        .map(|(digit, weight)| u32::from(digit - b'0') * weight)
        .sum();
    sum.is_multiple_of(11)
}

/// Whether more digits are joined on by a hyphen or dot, as in a longer identifier. Digits after a
/// space don't count: a number can follow in a sentence.
fn in_a_chain(text: &str, found: std::ops::Range<usize>) -> bool {
    let bytes = text.as_bytes();
    let joined_before = matches!(
        bytes[..found.start],
        [.., digit, b'-' | b'.'] if digit.is_ascii_digit()
    );
    let joined_after = matches!(
        bytes[found.end..],
        [b'-' | b'.', digit, ..] if digit.is_ascii_digit()
    );
    joined_before || joined_after
}

static NHS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b[0-9]{3}[- ][0-9]{3}[- ][0-9]{4}\b").expect("the NHS number pattern is valid")
});
