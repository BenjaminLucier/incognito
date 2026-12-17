use std::sync::LazyLock;

use regex::Regex;

use crate::{Detector, EntityType, Finding, Span};

/// Finds payment card numbers such as `4111 1111 1111 1111`.
///
/// A candidate is 13 to 19 digits, optionally separated by single spaces or hyphens. It is kept
/// only if it starts with a digit from 2 to 6, is not one digit repeated, and passes the Luhn
/// check.
///
/// ```
/// use incognito::{CreditCard, Detector, EntityType};
///
/// let findings = CreditCard::new().detect("Card 4111 1111 1111 1111.");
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

    fn detect(&self, text: &str) -> Vec<Finding> {
        CARD.find_iter(text)
            .filter_map(|found| {
                let digits: Vec<u8> = text[found.start()..found.end()]
                    .bytes()
                    .filter(u8::is_ascii_digit)
                    .collect();
                is_card_number(&digits).then(|| {
                    Finding::new(
                        EntityType::CREDIT_CARD,
                        Span::new(found.start(), found.end()),
                        1.0,
                        self.name(),
                    )
                })
            })
            .collect()
    }
}

/// A candidate is 13 to 19 digits, starts with 2–6, is not all the same digit, and passes Luhn.
fn is_card_number(digits: &[u8]) -> bool {
    let Some(&first) = digits.first() else {
        return false;
    };
    (13..=19).contains(&digits.len())
        && (b'2'..=b'6').contains(&first)
        && digits.iter().any(|&digit| digit != first)
        && luhn(digits)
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

static CARD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b[0-9](?:[ -]?[0-9]){12,}\b").expect("the card number pattern is valid")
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
