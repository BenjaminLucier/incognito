use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// Finds International Bank Account Numbers such as `GB82 WEST 1234 5698 7654 32`.
///
/// An IBAN is a country code, two check digits and the account number. It is kept only if the
/// country is in the IBAN registry, the length is the one that country uses, and the whole number
/// passes the mod-97 check. It must be written in capitals, either with no separators or in groups
/// of four split by single spaces or hyphens.
///
/// ```
/// use incognito::{Detector, EntityType, Iban};
///
/// let context = incognito::AnalysisContext::new("Pay GB82 WEST 1234 5698 7654 32 today.");
/// let findings = Iban::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::IBAN_CODE);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct Iban;

impl Iban {
    /// A detector for IBANs. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for Iban {
    fn name(&self) -> &'static str {
        "iban"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        START
            .find_iter(text)
            .filter_map(|found| {
                let start = found.start();
                let end = iban_end(text, start)?;
                Some(Finding::new(
                    EntityType::IBAN_CODE,
                    Span::new(start, end),
                    1.0,
                    self.name(),
                ))
            })
            .collect()
    }
}

/// Where the IBAN that starts at `start` ends, if there is a valid one there.
///
/// The country code fixes the length, so this reads exactly that many characters and never runs on
/// into a following word.
fn iban_end(text: &str, start: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let length = country_length(text.get(start..start + 2)?)?;
    // Grouped numbers use one separator throughout.
    let separator = bytes
        .get(start + 4)
        .copied()
        .filter(|&byte| byte == b' ' || byte == b'-');
    let mut number = Vec::with_capacity(length);
    let mut end = start;
    while number.len() < length {
        if separator.is_some() && !number.is_empty() && number.len().is_multiple_of(4) {
            if bytes.get(end).copied() != separator {
                return None;
            }
            end += 1;
        }
        let byte = *bytes.get(end)?;
        if !(byte.is_ascii_uppercase() || byte.is_ascii_digit()) {
            return None;
        }
        number.push(byte);
        end += 1;
    }
    let runs_on = text[end..]
        .chars()
        .next()
        .is_some_and(|next| next.is_alphanumeric() || next == '_');
    (!runs_on && passes_mod_97(&number)).then_some(end)
}

/// The ISO 13616 check: with the first four characters moved to the end and each letter read as a
/// number from 10 (`A`) to 35 (`Z`), the result leaves 1 when divided by 97.
fn passes_mod_97(number: &[u8]) -> bool {
    // Check digits are always 02 to 98; 00, 01 and 99 pass the division but are never issued.
    if matches!(&number[2..4], b"00" | b"01" | b"99") {
        return false;
    }
    let (head, account) = number.split_at(4);
    let remainder = account.iter().chain(head).fold(0_u32, |remainder, &byte| {
        if byte.is_ascii_digit() {
            (remainder * 10 + u32::from(byte - b'0')) % 97
        } else {
            (remainder * 100 + u32::from(byte - b'A') + 10) % 97
        }
    });
    remainder == 1
}

/// The IBAN length each country uses, from the SWIFT IBAN registry.
fn country_length(country: &str) -> Option<usize> {
    let length = match country {
        "NO" => 15,
        "BE" => 16,
        "DK" | "FI" | "FK" | "FO" | "GL" | "NL" | "SD" => 18,
        "MK" | "SI" => 19,
        "AT" | "BA" | "EE" | "KZ" | "LT" | "LU" | "MN" | "XK" => 20,
        "CH" | "HR" | "LI" | "LV" => 21,
        "BG" | "BH" | "CR" | "DE" | "GB" | "GE" | "IE" | "ME" | "RS" | "VA" => 22,
        "AE" | "GI" | "IL" | "IQ" | "OM" | "SO" | "TL" => 23,
        "AD" | "CZ" | "ES" | "MD" | "PK" | "RO" | "SA" | "SE" | "SK" | "TN" | "VG" => 24,
        "LY" | "PT" | "ST" => 25,
        "IS" | "TR" => 26,
        "BI" | "DJ" | "FR" | "GR" | "IT" | "MC" | "MR" | "SM" => 27,
        "AL" | "AZ" | "BY" | "CY" | "DO" | "GT" | "HN" | "HU" | "LB" | "NI" | "PL" | "SV" => 28,
        "BR" | "EG" | "PS" | "QA" | "UA" => 29,
        "JO" | "KW" | "MU" | "YE" => 30,
        "MT" | "SC" => 31,
        "LC" => 32,
        "RU" => 33,
        _ => return None,
    };
    Some(length)
}

static START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b[A-Z]{2}[0-9]{2}").expect("the IBAN start pattern is valid"));

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mod_97_accepts_valid_numbers() {
        assert!(passes_mod_97(b"GB82WEST12345698765432"));
        assert!(passes_mod_97(b"DE89370400440532013000"));
        assert!(passes_mod_97(b"NO9386011117947"));
    }

    #[test]
    fn mod_97_rejects_a_changed_digit() {
        assert!(!passes_mod_97(b"GB82WEST12345698765433"));
    }
}
