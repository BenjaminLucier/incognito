use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// The score of a Medicare number: ten digits in this shape pass the check one time in ten.
const SCORE: f32 = 0.5;

/// Finds Australian Medicare card numbers, such as `2123 45670 1`.
///
/// Ten digits split as four, five and one by spaces. The first digit is 2 to 6, the last is the
/// number of the card, 1 to 9, and the ninth is a check digit of the first eight: multiply them
/// by 1, 3, 7, 9, 1, 3, 7 and 9, add them, and the check digit is the last digit of the sum.
///
/// ```
/// use incognito::{AuMedicare, Detector, EntityType};
///
/// let context = incognito::AnalysisContext::new("Medicare 2123 45670 1 on file.");
/// let findings = AuMedicare::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::AU_MEDICARE);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct AuMedicare;

impl AuMedicare {
    /// A detector for Medicare numbers. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for AuMedicare {
    fn name(&self) -> &'static str {
        "au_medicare"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        MEDICARE
            .find_iter(text)
            .filter(|found| is_medicare(found.as_str().as_bytes()))
            .map(|found| {
                Finding::new(
                    EntityType::AU_MEDICARE,
                    Span::new(found.start(), found.end()),
                    SCORE,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether the ten digits of `candidate` have the check digit the first eight give.
fn is_medicare(candidate: &[u8]) -> bool {
    const WEIGHTS: [u32; 8] = [1, 3, 7, 9, 1, 3, 7, 9];
    let digits: Vec<u32> = candidate
        .iter()
        .filter(|byte| byte.is_ascii_digit())
        .map(|digit| u32::from(digit - b'0'))
        .collect();
    let sum: u32 = digits
        .iter()
        .zip(WEIGHTS)
        .map(|(digit, weight)| digit * weight)
        .sum();
    sum % 10 == digits[8] && digits[9] > 0
}

static MEDICARE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b[2-6][0-9]{3} [0-9]{5} [0-9]\b").expect("the Medicare pattern is valid")
});
