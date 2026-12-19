use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// The score of a BRN: ten digits in this shape pass the check one time in ten.
const SCORE: f32 = 0.5;

/// Finds Korean business registration numbers (BRN), such as `104-86-56659`.
///
/// Ten digits in groups of three, two and five, split by hyphens. The first nine digits are
/// multiplied by 1, 3, 7, 1, 3, 7, 1, 3 and 5 and added, with the tens of the last product added
/// again. The last digit is what brings that sum up to a multiple of 10.
///
/// ```
/// use incognito::{Detector, EntityType, KrBrn};
///
/// let context = incognito::AnalysisContext::new("BRN 104-86-56659 on file.");
/// let findings = KrBrn::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::KR_BRN);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct KrBrn;

impl KrBrn {
    /// A detector for Korean business registration numbers. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for KrBrn {
    fn name(&self) -> &'static str {
        "kr_brn"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        BRN.find_iter(text)
            .filter(|found| is_brn(found.as_str().as_bytes()) && !in_a_chain(text, found.range()))
            .map(|found| {
                Finding::new(
                    EntityType::KR_BRN,
                    Span::new(found.start(), found.end()),
                    SCORE,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether the ten digits of `candidate` end in the check digit the first nine give.
fn is_brn(candidate: &[u8]) -> bool {
    const WEIGHTS: [u32; 9] = [1, 3, 7, 1, 3, 7, 1, 3, 5];
    let digits: Vec<u32> = candidate
        .iter()
        .filter(|byte| byte.is_ascii_digit())
        .map(|digit| u32::from(digit - b'0'))
        .collect();
    let mut sum: u32 = digits
        .iter()
        .zip(WEIGHTS)
        .map(|(digit, weight)| digit * weight)
        .sum();
    sum += digits[8] * 5 / 10;
    (10 - sum % 10) % 10 == digits[9]
}

/// Whether more digits are joined on by a hyphen, as in a longer identifier.
fn in_a_chain(text: &str, found: std::ops::Range<usize>) -> bool {
    let bytes = text.as_bytes();
    let joined_before = matches!(bytes[..found.start], [.., digit, b'-'] if digit.is_ascii_digit());
    let joined_after = matches!(bytes[found.end..], [b'-', digit, ..] if digit.is_ascii_digit());
    joined_before || joined_after
}

static BRN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b[0-9]{3}-[0-9]{2}-[0-9]{5}\b").expect("the BRN pattern is valid")
});
