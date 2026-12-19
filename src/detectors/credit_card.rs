use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// Finds payment card numbers such as `4111 1111 1111 1111`.
///
/// A number is 13 to 19 digits, with single spaces or hyphens allowed between them. Where other
/// numbers sit beside it, it must be unbroken or grouped the way cards are printed (fours, or the
/// 4-6-5 and 4-6-4 of some issuers). It is kept only if it has
/// an issuer's prefix, is not one digit repeated, and passes the Luhn check.
///
/// ```
/// use incognito::{CreditCard, Detector, EntityType};
///
/// let context = incognito::AnalysisContext::new("Card 4111 1111 1111 1111.");
/// let findings = CreditCard::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::CREDIT_CARD);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct CreditCard;

impl CreditCard {
    /// A detector for payment card numbers. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for CreditCard {
    fn name(&self) -> &'static str {
        "credit_card"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        let mut findings = Vec::new();
        for run in RUN.find_iter(text) {
            // The groups of digits, as offsets into `text`.
            let mut offset = run.start();
            let groups: Vec<(usize, &str)> = run
                .as_str()
                .split([' ', '-'])
                .map(|group| {
                    let start = offset;
                    offset += group.len() + 1;
                    (start, group)
                })
                .collect();
            let mut first = 0;
            while first < groups.len() {
                // Longest first, so a 19-digit card isn't cut to the 16 it starts with.
                let longest = groups.len().min(first + 5);
                let card = (first + 1..=longest).rev().find(|&after| {
                    // A number standing alone may be grouped any way.
                    let alone = first == 0 && after == groups.len();
                    is_card(&groups[first..after], alone)
                });
                let Some(after) = card else {
                    first += 1;
                    continue;
                };
                let (last_start, last) = groups[after - 1];
                findings.push(Finding::new(
                    EntityType::CREDIT_CARD,
                    Span::new(groups[first].0, last_start + last.len()),
                    1.0,
                    self.name(),
                ));
                first = after;
            }
        }
        findings
    }
}

/// Whether these groups hold a card number. Picked out from among other numbers, they must also be
/// laid out as cards are printed.
fn is_card(groups: &[(usize, &str)], alone: bool) -> bool {
    let lengths: Vec<usize> = groups.iter().map(|(_, group)| group.len()).collect();
    let printed = matches!(
        lengths[..],
        [_] | [4, 4, 4, 1..=4] | [4, 4, 4, 4, 1..=3] | [4, 6, 4 | 5]
    );
    let digits: Vec<u8> = groups.iter().flat_map(|(_, group)| group.bytes()).collect();
    (alone || printed) && is_card_number(&digits)
}

/// 13 to 19 digits with an issuer's prefix, not all the same digit, that pass Luhn.
fn is_card_number(digits: &[u8]) -> bool {
    (13..=19).contains(&digits.len())
        && has_issuer_prefix(digits)
        && digits.iter().any(|&digit| digit != digits[0])
        && luhn(digits)
}

/// Cards start with 3 to 6, with 2221 to 2720 (Mastercard), or with 1 for the 15-digit travel
/// cards. Other numbers starting with 1 are left alone: a time in milliseconds is one.
fn has_issuer_prefix(digits: &[u8]) -> bool {
    match digits {
        [b'1', ..] => digits.len() == 15,
        [b'2', ..] => digits
            .get(..4)
            .is_some_and(|prefix| (&b"2221"[..]..=&b"2720"[..]).contains(&prefix)),
        [b'3'..=b'6', ..] => true,
        _ => false,
    }
}

fn luhn(digits: &[u8]) -> bool {
    let mut sum = 0_u32;
    let mut double = false;
    for &digit in digits.iter().rev() {
        let mut value = u32::from(digit - b'0');
        if double {
            value *= 2;
            if value > 9 {
                value -= 9;
            }
        }
        sum += value;
        double = !double;
    }
    sum.is_multiple_of(10)
}

/// Groups of digits separated by single spaces or hyphens.
static RUN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b[0-9]+(?:[ -][0-9]+)*\b").expect("the digit run pattern is valid")
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luhn_accepts_known_test_numbers() {
        assert!(luhn(b"4111111111111111"));
        assert!(luhn(b"378282246310005"));
        assert!(luhn(b"5555555555554444"));
    }

    #[test]
    fn luhn_rejects_a_transposed_pair() {
        assert!(!luhn(b"4111111111111112"));
    }

    #[test]
    fn card_numbers_have_a_plausible_prefix_and_length() {
        assert!(is_card_number(b"4111111111111111"));
        assert!(!is_card_number(b"411111111111"));
        assert!(!is_card_number(b"41111111111111111111"));
        assert!(!is_card_number(b"00000000000000000"));
        assert!(!is_card_number(b"1111111111111111"));
    }
}
