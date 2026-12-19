use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// Finds US Social Security numbers written as `219-09-9999`.
///
/// Three, two and four digits split by hyphens, dots or spaces, the same one twice. Numbers that
/// are never issued (area `000` or `666`, a group or serial of zeros) and well-known sample numbers
/// are left alone. Nine digits written together are not detected.
///
/// ```
/// use incognito::{Detector, EntityType, UsSsn};
///
/// let context = incognito::AnalysisContext::new("SSN 219-09-9999 on file.");
/// let findings = UsSsn::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::US_SSN);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct UsSsn;

impl UsSsn {
    /// A detector for US Social Security numbers. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for UsSsn {
    fn name(&self) -> &'static str {
        "us_ssn"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        SSN.find_iter(text)
            .filter(|found| is_issuable(found.as_str()) && !in_a_chain(text, found.range()))
            .map(|found| {
                Finding::new(
                    EntityType::US_SSN,
                    Span::new(found.start(), found.end()),
                    1.0,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether a number of this shape could belong to someone.
fn is_issuable(candidate: &str) -> bool {
    let digits: String = candidate.chars().filter(char::is_ascii_digit).collect();
    let (area, group, serial) = (&digits[..3], &digits[3..5], &digits[5..]);
    !matches!(area, "000" | "666")
        && group != "00"
        && serial != "0000"
        && digits.bytes().any(|digit| digit != digits.as_bytes()[0])
        // Printed in advertisements and documentation.
        && !matches!(digits.as_str(), "123456789" | "987654320" | "078051120")
}

/// Whether more digits are joined on by the same hyphen or dot, as in a longer identifier. A space
/// doesn't count: a number can follow in a sentence.
fn in_a_chain(text: &str, found: std::ops::Range<usize>) -> bool {
    let bytes = text.as_bytes();
    let separator = bytes[found.start + 3];
    if separator == b' ' {
        return false;
    }
    let joined_before = matches!(
        bytes[..found.start],
        [.., digit, joint] if joint == separator && digit.is_ascii_digit()
    );
    let joined_after = matches!(
        bytes[found.end..],
        [joint, digit, ..] if joint == separator && digit.is_ascii_digit()
    );
    joined_before || joined_after
}

static SSN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"\b(?:[0-9]{3}-[0-9]{2}-[0-9]{4}",
        r"|[0-9]{3}\.[0-9]{2}\.[0-9]{4}",
        r"|[0-9]{3} [0-9]{2} [0-9]{4})\b",
    ))
    .expect("the Social Security number pattern is valid")
});
