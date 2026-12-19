use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// Finds Italian VAT codes (*partita IVA*), such as `IT01333550323`.
///
/// The letters IT, an optional space, and eleven digits, in either case. The digits are not all
/// zero, and pass the **Luhn** check, as a payment card does.
///
/// ```
/// use incognito::{Detector, EntityType, ItVatCode};
///
/// let context = incognito::AnalysisContext::new("Partita IVA IT01333550323 on the invoice.");
/// let findings = ItVatCode::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::IT_VAT_CODE);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct ItVatCode;

impl ItVatCode {
    /// A detector for Italian VAT codes. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for ItVatCode {
    fn name(&self) -> &'static str {
        "it_vat_code"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        VAT_CODE
            .find_iter(text)
            .filter(|found| is_vat_code(found.as_str().as_bytes()))
            .map(|found| {
                Finding::new(
                    EntityType::IT_VAT_CODE,
                    Span::new(found.start(), found.end()),
                    1.0,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether the eleven digits of `candidate` are not all zero and pass the Luhn check.
fn is_vat_code(candidate: &[u8]) -> bool {
    let digits: Vec<u32> = candidate
        .iter()
        .filter(|byte| byte.is_ascii_digit())
        .map(|digit| u32::from(digit - b'0'))
        .collect();
    digits.iter().any(|&digit| digit != 0)
        && digits
            .iter()
            .rev()
            .enumerate()
            .map(|(index, &digit)| {
                if index % 2 == 1 {
                    let doubled = digit * 2;
                    if doubled > 9 { doubled - 9 } else { doubled }
                } else {
                    digit
                }
            })
            .sum::<u32>()
            .is_multiple_of(10)
}

static VAT_CODE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bIT ?[0-9]{11}\b").expect("the VAT code pattern is valid"));
