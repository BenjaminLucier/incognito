use std::sync::LazyLock;

use regex::Regex;

use crate::calendar::days_in;
use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// Finds Finnish personal identity codes (*henkilötunnus*), such as `010594Y9032`.
///
/// Six digits for the day, month and year of birth, a sign for the century (`+` for the 1800s, `-`
/// or `U` to `Y` for the 1900s, `A` to `F` for the 2000s), three digits and a check character.
/// The date must exist, and the check character is picked from `0123456789ABCDEFHJKLMNPRSTUVWXY`
/// by the nine digits as a number mod 31.
///
/// ```
/// use incognito::{Detector, EntityType, FiPersonalIdentityCode};
///
/// let context = incognito::AnalysisContext::new("Hetu 010594Y9032 on file.");
/// let findings = FiPersonalIdentityCode::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::FI_PERSONAL_IDENTITY_CODE);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct FiPersonalIdentityCode;

impl FiPersonalIdentityCode {
    /// A detector for Finnish personal identity codes. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for FiPersonalIdentityCode {
    fn name(&self) -> &'static str {
        "fi_personal_identity_code"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        CODE.find_iter(text)
            .filter(|found| is_code(&found.as_str().to_ascii_uppercase()))
            .map(|found| {
                Finding::new(
                    EntityType::FI_PERSONAL_IDENTITY_CODE,
                    Span::new(found.start(), found.end()),
                    1.0,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether the 11 characters of `code` hold a real date and the right check character.
fn is_code(code: &str) -> bool {
    const CHECKS: &[u8; 31] = b"0123456789ABCDEFHJKLMNPRSTUVWXY";
    let bytes = code.as_bytes();
    let number = |range: std::ops::Range<usize>| {
        bytes[range]
            .iter()
            .fold(0_u32, |number, digit| number * 10 + u32::from(digit - b'0'))
    };
    let century = match bytes[6] {
        b'+' => 1800,
        b'-' | b'U'..=b'Y' => 1900,
        _ => 2000,
    };
    let (day, month, year) = (number(0..2), number(2..4), century + number(4..6));
    let digits = number(0..6) * 1000 + number(7..10);
    (1..=days_in(year, month)).contains(&day) && CHECKS[(digits % 31) as usize] == bytes[10]
}

static CODE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b[0-9]{6}[-+A-FU-Y][0-9]{3}[0-9A-FHJ-NPR-Y]\b")
        .expect("the personal identity code pattern is valid")
});
