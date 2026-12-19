use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// Finds Indian Aadhaar numbers, such as `3123 4567 8909`.
///
/// Twelve digits, written together or in three groups of four split by spaces, hyphens or colons,
/// the same one twice. The first digit is 2 to 9, the digits are not a palindrome, and the last
/// digit is the **Verhoeff** check digit of the rest.
///
/// ```
/// use incognito::{Detector, EntityType, InAadhaar};
///
/// let context = incognito::AnalysisContext::new("Aadhaar 3123 4567 8909 on file.");
/// let findings = InAadhaar::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::IN_AADHAAR);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct InAadhaar;

impl InAadhaar {
    /// A detector for Aadhaar numbers. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for InAadhaar {
    fn name(&self) -> &'static str {
        "in_aadhaar"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        AADHAAR
            .find_iter(text)
            .filter(|found| {
                let candidate = found.as_str();
                let bytes = candidate.as_bytes();
                // Written in groups, the two separators are the same.
                let grouped = bytes.len() == 14;
                (!grouped || bytes[4] == bytes[9])
                    && is_aadhaar(candidate)
                    && !in_a_chain(text, found.range())
            })
            .map(|found| {
                Finding::new(
                    EntityType::IN_AADHAAR,
                    Span::new(found.start(), found.end()),
                    1.0,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether the digits of `candidate` are issuable and pass the Verhoeff check.
fn is_aadhaar(candidate: &str) -> bool {
    let digits: Vec<u8> = candidate
        .bytes()
        .filter(u8::is_ascii_digit)
        .map(|digit| digit - b'0')
        .collect();
    digits.len() == 12
        && digits[0] >= 2
        && digits.iter().ne(digits.iter().rev())
        && verhoeff(&digits)
}

/// Whether `digits` end in a correct Verhoeff check digit.
fn verhoeff(digits: &[u8]) -> bool {
    const D: [[u8; 10]; 10] = [
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
        [1, 2, 3, 4, 0, 6, 7, 8, 9, 5],
        [2, 3, 4, 0, 1, 7, 8, 9, 5, 6],
        [3, 4, 0, 1, 2, 8, 9, 5, 6, 7],
        [4, 0, 1, 2, 3, 9, 5, 6, 7, 8],
        [5, 9, 8, 7, 6, 0, 4, 3, 2, 1],
        [6, 5, 9, 8, 7, 1, 0, 4, 3, 2],
        [7, 6, 5, 9, 8, 2, 1, 0, 4, 3],
        [8, 7, 6, 5, 9, 3, 2, 1, 0, 4],
        [9, 8, 7, 6, 5, 4, 3, 2, 1, 0],
    ];
    const P: [[u8; 10]; 8] = [
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
        [1, 5, 7, 6, 2, 8, 3, 0, 9, 4],
        [5, 8, 0, 3, 7, 9, 6, 1, 4, 2],
        [8, 9, 1, 6, 0, 4, 3, 5, 2, 7],
        [9, 4, 5, 3, 1, 2, 6, 8, 7, 0],
        [4, 2, 8, 6, 5, 7, 3, 9, 0, 1],
        [2, 7, 9, 3, 8, 0, 6, 4, 1, 5],
        [7, 0, 4, 6, 9, 1, 3, 2, 5, 8],
    ];
    digits.iter().rev().enumerate().fold(0, |c, (i, &digit)| {
        D[usize::from(c)][usize::from(P[i % 8][usize::from(digit)])]
    }) == 0
}

/// Whether more digits are joined on by a hyphen or dot, as in a longer identifier. Digits after a
/// space or colon don't count: a number can follow in a sentence.
fn in_a_chain(text: &str, found: std::ops::Range<usize>) -> bool {
    let bytes = text.as_bytes();
    let joined_before = matches!(
        bytes[..found.start],
        [.., digit, b'-' | b'.'] if digit.is_ascii_digit()
    );
    let joined_after = matches!(
        bytes[found.end..],
        [b'-' | b'.', digit, ..] if digit.is_ascii_digit()
    );
    joined_before || joined_after
}

static AADHAAR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:[0-9]{12}|[0-9]{4}[- :][0-9]{4}[- :][0-9]{4})\b")
        .expect("the Aadhaar pattern is valid")
});
