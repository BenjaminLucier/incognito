use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// Finds MAC addresses such as `00:1A:2B:3C:4D:5E`.
///
/// Six pairs of hex digits split by colons or by hyphens, or three groups of four split by dots.
/// The all-zero and all-`F` addresses are left alone, and so are six pairs taken from a longer
/// chain, such as a key fingerprint.
///
/// ```
/// use incognito::{Detector, EntityType, MacAddress};
///
/// let context = incognito::AnalysisContext::new("Device 00:1A:2B:3C:4D:5E joined.");
/// let findings = MacAddress::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::MAC_ADDRESS);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct MacAddress;

impl MacAddress {
    /// A detector for MAC addresses. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for MacAddress {
    fn name(&self) -> &'static str {
        "mac_address"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        MAC.find_iter(text)
            .filter(|found| is_address(found.as_str()) && !in_a_chain(text, found.range()))
            .map(|found| {
                Finding::new(
                    EntityType::MAC_ADDRESS,
                    Span::new(found.start(), found.end()),
                    1.0,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Neither of the placeholder addresses, which name no device.
fn is_address(candidate: &str) -> bool {
    let digits = || candidate.bytes().filter(u8::is_ascii_hexdigit);
    !digits().all(|digit| digit == b'0') && !digits().all(|digit| digit.eq_ignore_ascii_case(&b'f'))
}

/// Whether another group of the same kind sits against either end, across the same separator.
fn in_a_chain(text: &str, found: std::ops::Range<usize>) -> bool {
    // The separator follows the first group: two characters, or four in the dotted form.
    let candidate = &text.as_bytes()[found.clone()];
    let width = if candidate[4] == b'.' { 4 } else { 2 };
    let separator = candidate[width];
    let is_group = |group: &[u8]| group.len() == width && group.iter().all(u8::is_ascii_hexdigit);
    let is_word = |byte: &u8| byte.is_ascii_alphanumeric();

    let before = &text.as_bytes()[..found.start];
    let longer_before = before.strip_suffix(&[separator]).is_some_and(|rest| {
        let length = rest.iter().rev().take_while(|byte| is_word(byte)).count();
        is_group(&rest[rest.len() - length..])
    });
    let after = &text.as_bytes()[found.end..];
    let longer_after = after.strip_prefix(&[separator]).is_some_and(|rest| {
        let length = rest.iter().take_while(|byte| is_word(byte)).count();
        is_group(&rest[..length])
    });
    longer_before || longer_after
}

static MAC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"\b(?:[0-9A-Fa-f]{2}(?::[0-9A-Fa-f]{2}){5}",
        r"|[0-9A-Fa-f]{2}(?:-[0-9A-Fa-f]{2}){5}",
        r"|[0-9A-Fa-f]{4}(?:\.[0-9A-Fa-f]{4}){2})\b",
    ))
    .expect("the MAC address pattern is valid")
});
