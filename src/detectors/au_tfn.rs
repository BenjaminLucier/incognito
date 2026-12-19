use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// The score of a TFN: nine digits in this shape pass the check one time in eleven.
const SCORE: f32 = 0.5;

/// Finds Australian tax file numbers (TFN), such as `876 543 210`.
///
/// Nine digits in three groups of three, split by spaces. Multiply the digits by 1, 4, 3, 7, 5, 8,
/// 6, 9 and 10 and add them: the sum must be a multiple of 11.
///
/// ```
/// use incognito::{AuTfn, Detector, EntityType};
///
/// let context = incognito::AnalysisContext::new("TFN 876 543 210 on file.");
/// let findings = AuTfn::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::AU_TFN);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct AuTfn;

impl AuTfn {
    /// A detector for Australian tax file numbers. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for AuTfn {
    fn name(&self) -> &'static str {
        "au_tfn"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        TFN.find_iter(text)
            .filter(|found| is_tfn(found.as_str().as_bytes()))
            .map(|found| {
                Finding::new(
                    EntityType::AU_TFN,
                    Span::new(found.start(), found.end()),
                    SCORE,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether the nine digits of `candidate` pass the TFN check.
fn is_tfn(candidate: &[u8]) -> bool {
    const WEIGHTS: [u32; 9] = [1, 4, 3, 7, 5, 8, 6, 9, 10];
    candidate
        .iter()
        .filter(|byte| byte.is_ascii_digit())
        .zip(WEIGHTS)
        .map(|(digit, weight)| u32::from(digit - b'0') * weight)
        .sum::<u32>()
        .is_multiple_of(11)
}

static TFN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b[0-9]{3} [0-9]{3} [0-9]{3}\b").expect("the TFN pattern is valid")
});
