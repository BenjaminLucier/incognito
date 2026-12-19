use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// Finds Indian goods and services tax identification numbers (GSTIN), such as
/// `27AAPFU0939F1ZV`.
///
/// Fifteen characters, in either case: a state code from 01 to 38, the holder's PAN (five letters,
/// four digits and a letter), a digit or letter for the holder's registrations in that state, the
/// letter Z, and a check character. The check character is picked by a **mod 36** check, as the
/// Luhn check is for digits, over the first fourteen.
///
/// ```
/// use incognito::{Detector, EntityType, InGstin};
///
/// let context = incognito::AnalysisContext::new("GSTIN 27AAPFU0939F1ZV on the invoice.");
/// let findings = InGstin::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::IN_GSTIN);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct InGstin;

impl InGstin {
    /// A detector for Indian GSTINs. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for InGstin {
    fn name(&self) -> &'static str {
        "in_gstin"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        GSTIN
            .find_iter(text)
            .filter(|found| is_gstin(found.as_str().as_bytes()))
            .map(|found| {
                Finding::new(
                    EntityType::IN_GSTIN,
                    Span::new(found.start(), found.end()),
                    1.0,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether the last character of `candidate` is the check character the first fourteen give.
fn is_gstin(candidate: &[u8]) -> bool {
    let candidate = candidate.to_ascii_uppercase();
    let value = |byte: u8| match byte {
        b'0'..=b'9' => u32::from(byte - b'0'),
        _ => u32::from(byte - b'A') + 10,
    };
    let sum: u32 = candidate[..14]
        .iter()
        .enumerate()
        .map(|(index, &byte)| {
            let product = value(byte) * if index % 2 == 0 { 1 } else { 2 };
            product / 36 + product % 36
        })
        .sum();
    (36 - sum % 36) % 36 == value(candidate[14])
}

static GSTIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)\b(?:0[1-9]|[12][0-9]|3[0-8])",
        r"[A-Z]{5}[0-9]{4}[A-Z][1-9A-Z]Z[0-9A-Z]\b",
    ))
    .expect("the GSTIN pattern is valid")
});
