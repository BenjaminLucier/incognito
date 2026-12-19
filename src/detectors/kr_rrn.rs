use std::sync::LazyLock;

use regex::Regex;

use crate::calendar::days_in;
use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// Finds Korean resident registration numbers (RRN), such as `960121-1021413`.
///
/// Six digits for the date of birth, an optional hyphen, and seven more: a digit from 1 to 4 for
/// the century and sex, a region from 00 to 95, and a check digit. The date must exist, and the
/// check digit must match: the first twelve digits are multiplied by 2 to 9 and 2 to 5 and added,
/// and the check digit is 11 less the sum mod 11, mod 10. Numbers issued after October 2020 have
/// no check digit and are not detected.
///
/// ```
/// use incognito::{Detector, EntityType, KrRrn};
///
/// let context = incognito::AnalysisContext::new("RRN 960121-1021413 on file.");
/// let findings = KrRrn::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::KR_RRN);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct KrRrn;

impl KrRrn {
    /// A detector for Korean resident registration numbers. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for KrRrn {
    fn name(&self) -> &'static str {
        "kr_rrn"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        RRN.find_iter(text)
            .filter(|found| is_rrn(found.as_str().as_bytes()))
            .map(|found| {
                Finding::new(
                    EntityType::KR_RRN,
                    Span::new(found.start(), found.end()),
                    1.0,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether the 13 digits of `candidate` hold a real date and region and the right check digit.
fn is_rrn(candidate: &[u8]) -> bool {
    const WEIGHTS: [u32; 12] = [2, 3, 4, 5, 6, 7, 8, 9, 2, 3, 4, 5];
    let digits: Vec<u32> = candidate
        .iter()
        .filter(|byte| byte.is_ascii_digit())
        .map(|digit| u32::from(digit - b'0'))
        .collect();
    let century = if digits[6] <= 2 { 1900 } else { 2000 };
    let year = century + digits[0] * 10 + digits[1];
    let month = digits[2] * 10 + digits[3];
    let day = digits[4] * 10 + digits[5];
    let region = digits[7] * 10 + digits[8];
    let sum: u32 = digits
        .iter()
        .zip(WEIGHTS)
        .map(|(digit, weight)| digit * weight)
        .sum();
    (1..=days_in(year, month)).contains(&day) && region <= 95 && (11 - sum % 11) % 10 == digits[12]
}

static RRN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b[0-9]{6}-?[1-4][0-9]{6}\b").expect("the RRN pattern is valid"));
