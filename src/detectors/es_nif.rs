use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// Finds Spanish tax identification numbers (NIF, the DNI of citizens), such as `12345678Z`.
///
/// Seven or eight digits, an optional hyphen and a check letter, in either case. The letter is
/// picked from `TRWAGMYFPDXBNJZSQVHLCKE` by the number mod 23, and must be the right one.
///
/// ```
/// use incognito::{Detector, EntityType, EsNif};
///
/// let context = incognito::AnalysisContext::new("DNI 12345678Z on file.");
/// let findings = EsNif::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::ES_NIF);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct EsNif;

impl EsNif {
    /// A detector for Spanish NIFs. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for EsNif {
    fn name(&self) -> &'static str {
        "es_nif"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        NIF.find_iter(text)
            .filter(|found| is_nif(found.as_str()))
            .map(|found| {
                Finding::new(
                    EntityType::ES_NIF,
                    Span::new(found.start(), found.end()),
                    1.0,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether the check letter of `candidate` is the one its digits give.
fn is_nif(candidate: &str) -> bool {
    const LETTERS: &[u8; 23] = b"TRWAGMYFPDXBNJZSQVHLCKE";
    let bytes = candidate.as_bytes();
    let number = bytes
        .iter()
        .filter(|byte| byte.is_ascii_digit())
        .fold(0_u32, |number, digit| number * 10 + u32::from(digit - b'0'));
    bytes.last().map(u8::to_ascii_uppercase) == Some(LETTERS[(number % 23) as usize])
}

static NIF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b[0-9]{7,8}-?[A-Z]\b").expect("the NIF pattern is valid"));
