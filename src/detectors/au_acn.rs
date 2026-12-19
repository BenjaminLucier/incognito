use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// The score of an ACN: nine digits in this shape pass the check one time in ten.
const SCORE: f32 = 0.5;

/// Finds Australian company numbers (ACN), such as `005 499 981`.
///
/// Nine digits in three groups of three, split by spaces. The last digit is a check digit of the
/// first eight: multiply them by 8 down to 1 and add them, and the check digit is what brings the
/// sum up to a multiple of 10.
///
/// ```
/// use incognito::{AuAcn, Detector, EntityType};
///
/// let context = incognito::AnalysisContext::new("ACN 005 499 981 on file.");
/// let findings = AuAcn::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::AU_ACN);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct AuAcn;

impl AuAcn {
    /// A detector for Australian company numbers. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for AuAcn {
    fn name(&self) -> &'static str {
        "au_acn"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        ACN.find_iter(text)
            .filter(|found| is_acn(found.as_str().as_bytes()))
            .map(|found| {
                Finding::new(
                    EntityType::AU_ACN,
                    Span::new(found.start(), found.end()),
                    SCORE,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether the nine digits of `candidate` end in the check digit the first eight give.
fn is_acn(candidate: &[u8]) -> bool {
    let digits: Vec<u32> = candidate
        .iter()
        .filter(|byte| byte.is_ascii_digit())
        .map(|digit| u32::from(digit - b'0'))
        .collect();
    let sum: u32 = digits
        .iter()
        .zip((1..=8).rev())
        .map(|(digit, weight)| digit * weight)
        .sum();
    (10 - sum % 10) % 10 == digits[8]
}

static ACN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b[0-9]{3} [0-9]{3} [0-9]{3}\b").expect("the ACN pattern is valid")
});
