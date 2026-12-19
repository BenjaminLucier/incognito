use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// Finds German VAT identification numbers (*Umsatzsteuer-Identifikationsnummer*), such as
/// `DE136695976`.
///
/// The letters DE and nine digits, written together or in groups of three split by spaces, dots or
/// hyphens, in either case. The ninth digit is a check digit of the first eight by the **ISO 7064
/// mod 11,10** method.
///
/// ```
/// use incognito::{DeVatId, Detector, EntityType};
///
/// let context = incognito::AnalysisContext::new("USt-IdNr. DE136695976 on the invoice.");
/// let findings = DeVatId::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::DE_VAT_ID);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct DeVatId;

impl DeVatId {
    /// A detector for German VAT IDs. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for DeVatId {
    fn name(&self) -> &'static str {
        "de_vat_id"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        VAT_ID
            .find_iter(text)
            .filter(|found| is_vat_id(found.as_str().as_bytes()))
            .map(|found| {
                Finding::new(
                    EntityType::DE_VAT_ID,
                    Span::new(found.start(), found.end()),
                    1.0,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether the ninth digit of `candidate` is the one the first eight give.
fn is_vat_id(candidate: &[u8]) -> bool {
    let digits: Vec<u32> = candidate
        .iter()
        .filter(|byte| byte.is_ascii_digit())
        .map(|digit| u32::from(digit - b'0'))
        .collect();
    let product = digits[..8].iter().fold(10, |product, digit| {
        let total = match (digit + product) % 10 {
            0 => 10,
            total => total,
        };
        total * 2 % 11
    });
    (11 - product) % 10 == digits[8]
}

static VAT_ID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\bDE(?:[ .-]?[0-9]{3}){3}\b").expect("the VAT ID pattern is valid")
});
