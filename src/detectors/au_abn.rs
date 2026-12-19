use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// Finds Australian business numbers (ABN), such as `51 824 753 556`.
///
/// Eleven digits, together or split as 2, 3, 3 and 3 by spaces. The first digit is not 0. Take 1
/// from the first digit, multiply the digits by 10, 1, 3, 5, 7, 9, 11, 13, 15, 17 and 19, and add
/// them: the sum must be a multiple of 89.
///
/// ```
/// use incognito::{AuAbn, Detector, EntityType};
///
/// let context = incognito::AnalysisContext::new("ABN 51 824 753 556 on file.");
/// let findings = AuAbn::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::AU_ABN);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct AuAbn;

impl AuAbn {
    /// A detector for Australian business numbers. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for AuAbn {
    fn name(&self) -> &'static str {
        "au_abn"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        ABN.find_iter(text)
            .filter(|found| is_abn(found.as_str().as_bytes()))
            .map(|found| {
                Finding::new(
                    EntityType::AU_ABN,
                    Span::new(found.start(), found.end()),
                    1.0,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether the eleven digits of `candidate` pass the ABN check.
fn is_abn(candidate: &[u8]) -> bool {
    const WEIGHTS: [u32; 11] = [10, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19];
    let digits: Vec<u32> = candidate
        .iter()
        .filter(|byte| byte.is_ascii_digit())
        .map(|digit| u32::from(digit - b'0'))
        .collect();
    // A valid ABN never starts with 0, which would also make the first digit less 1 negative.
    digits[0] > 0
        && digits
            .iter()
            .zip(WEIGHTS)
            .map(|(digit, weight)| (if weight == 10 { digit - 1 } else { *digit }) * weight)
            .sum::<u32>()
            .is_multiple_of(89)
}

static ABN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:[0-9]{11}|[0-9]{2} [0-9]{3} [0-9]{3} [0-9]{3})\b")
        .expect("the ABN pattern is valid")
});
