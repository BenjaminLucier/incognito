use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// Finds Italian fiscal codes (*codice fiscale*), such as `RSSMRA85T10A562S`.
///
/// Sixteen letters and digits: six letters from the surname and first name, the year, a letter for
/// the month, the day (plus 40 for women), the code of the town or country of birth, and a check
/// letter. The month, the day for that month, the town code and the check letter must be right.
/// Letters that stand in for digits, which the registry issues when two people would share a
/// code, are accepted.
///
/// ```
/// use incognito::{Detector, EntityType, ItFiscalCode};
///
/// let context = incognito::AnalysisContext::new("Codice fiscale RSSMRA85T10A562S.");
/// let findings = ItFiscalCode::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::IT_FISCAL_CODE);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct ItFiscalCode;

impl ItFiscalCode {
    /// A detector for Italian fiscal codes. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for ItFiscalCode {
    fn name(&self) -> &'static str {
        "it_fiscal_code"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        FISCAL_CODE
            .find_iter(text)
            .filter(|found| is_fiscal_code(found.as_str().as_bytes()))
            .map(|found| {
                Finding::new(
                    EntityType::IT_FISCAL_CODE,
                    Span::new(found.start(), found.end()),
                    1.0,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether the 16 letters and digits of `code` are a fiscal code.
fn is_fiscal_code(code: &[u8]) -> bool {
    let code = code.to_ascii_uppercase();
    // The registry swaps digits for these letters, from the right, to tell two people apart.
    let digit = |index: usize| match code[index] {
        letter @ b'0'..=b'9' => Some(letter - b'0'),
        letter => b"LMNPQRSTUV"
            .iter()
            .position(|&l| l == letter)
            .and_then(|n| u8::try_from(n).ok()),
    };
    let (Some(day_tens), Some(day_ones)) = (digit(9), digit(10)) else {
        return false;
    };
    let Some(month_index) = b"ABCDEHLMPRST".iter().position(|&l| l == code[8]) else {
        return false;
    };
    let day = day_tens * 10 + day_ones;
    let max_day = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][month_index];
    // Women's days have 40 added.
    let day_in_month = if day > 40 { day - 40 } else { day };
    (1..=max_day).contains(&day_in_month)
        && digit(6).is_some()
        && digit(7).is_some()
        && (matches!(code[11], b'A'..=b'M' | b'Z'))
        && (12..15).all(|index| digit(index).is_some())
        && check_letter(&code[..15]) == code[15]
}

/// The check letter of the first 15 characters of a fiscal code.
fn check_letter(code: &[u8]) -> u8 {
    const ODD_LETTERS: [u32; 26] = [
        1, 0, 5, 7, 9, 13, 15, 17, 19, 21, 2, 4, 18, 20, 11, 3, 6, 8, 12, 14, 16, 10, 22, 25, 24,
        23,
    ];
    const ODD_DIGITS: [u32; 10] = [1, 0, 5, 7, 9, 13, 15, 17, 19, 21];
    let sum: u32 = code
        .iter()
        .enumerate()
        .map(|(index, &c)| {
            let number = if c.is_ascii_digit() {
                c - b'0'
            } else {
                c - b'A'
            };
            let value = usize::from(number);
            match (index % 2 == 0, c.is_ascii_digit()) {
                (true, true) => ODD_DIGITS[value],
                (true, false) => ODD_LETTERS[value],
                _ => u32::from(number),
            }
        })
        .sum();
    b'A' + u8::try_from(sum % 26).unwrap_or_default()
}

static FISCAL_CODE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b[A-Z]{6}[0-9A-Z]{2}[A-Z][0-9A-Z]{2}[A-Z][0-9A-Z]{3}[A-Z]\b")
        .expect("the fiscal code pattern is valid")
});
