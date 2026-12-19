use std::net::{Ipv4Addr, Ipv6Addr};
use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// Finds IPv4 and IPv6 addresses such as `192.168.0.1` and `2001:db8::1`.
///
/// A candidate is kept only if the standard library parses it as an address, so `999.1.1.1`, a
/// time such as `12:34:56` and a longer dotted number such as `1.2.3.4.5` are left alone. An IPv6
/// address must also hold a digit, so a path such as `Add::add` is not one.
///
/// A network prefix (`/24`) and an IPv6 zone (`%eth0`) are part of the finding.
///
/// This follows Presidio except where it would change ordinary text or leak part of an address:
/// the unspecified address `::` is left alone, and so is a longer dotted number such as
/// `1.2.3.4.5`. A label before an IPv6 address, such as `IPv6:` or `addr:`, is skipped; a word
/// such as `text2001:` is not a label.
///
/// A version number with four parts, such as `4.8.0.1`, reads the same as an IPv4 address and is
/// found too.
///
/// ```
/// use incognito::{Detector, EntityType, IpAddress};
///
/// let context = incognito::AnalysisContext::new("Login from 192.168.0.1:8080.");
/// let findings = IpAddress::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::IP_ADDRESS);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct IpAddress;

impl IpAddress {
    /// A detector for IP addresses. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    fn finding(self, start: usize, end: usize) -> Finding {
        Finding::new(
            EntityType::IP_ADDRESS,
            Span::new(start, end),
            1.0,
            self.name(),
        )
    }
}

impl Detector for IpAddress {
    fn name(&self) -> &'static str {
        "ip_address"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        let v4 = V4_TOKEN.find_iter(text).filter_map(|token| {
            let dotted = token.as_str().trim_start_matches('.');
            let start = token.end() - dotted.len();
            let address = dotted.trim_end_matches('.');
            address.parse::<Ipv4Addr>().ok()?;
            let end = start + address.len();
            Some(self.finding(start, after_prefix(text, end, 32)))
        });
        let v6 = V6_TOKEN.find_iter(text).filter_map(|token| {
            let unlabelled = without_label(token.as_str());
            let start = token.end() - unlabelled.len();
            let address = v6_address(unlabelled)?;
            let end = after_zone(text, start + address.len());
            Some(self.finding(start, after_prefix(text, end, 128)))
        });
        v4.chain(v6).collect()
    }
}

/// The end of an address once a zone such as `%eth0` is included.
fn after_zone(text: &str, end: usize) -> usize {
    let Some(zone) = text[end..].strip_prefix('%') else {
        return end;
    };
    let length = zone
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(zone.len());
    if length == 0 { end } else { end + 1 + length }
}

/// The end of an address once a network prefix such as `/24` is included, if it is no longer than
/// the address's `bits`.
fn after_prefix(text: &str, end: usize, bits: u8) -> usize {
    let Some(rest) = text[end..].strip_prefix('/') else {
        return end;
    };
    let length = rest
        .find(|c: char| !c.is_alphanumeric() && c != '_')
        .unwrap_or(rest.len());
    match rest[..length].parse::<u8>() {
        Ok(prefix) if prefix <= bits => end + 1 + length,
        _ => end,
    }
}

/// `token` without a label such as the `IPv6:` of a mail header or the `addr:` of a log line.
///
/// A label is alphabetic (or `IPv4`/`IPv6`) and isn't a hex group, so the first group of an
/// address is never taken for one, nor is the start of a path such as `Self::add2` or a word with
/// digits such as `text2001:`.
fn without_label(token: &str) -> &str {
    match token.split_once(':') {
        Some((label, rest)) if !rest.starts_with(':') && is_label(label) => rest,
        _ => token,
    }
}

/// Whether `label` names an address the way a header or log line can.
fn is_label(label: &str) -> bool {
    if label.is_empty() || !label.bytes().any(|byte| !byte.is_ascii_hexdigit()) {
        return false;
    }
    label.bytes().all(|byte| byte.is_ascii_alphabetic())
        || label.eq_ignore_ascii_case("ipv4")
        || label.eq_ignore_ascii_case("ipv6")
}

/// The IPv6 address at the start of `token`, without any punctuation that follows it.
fn v6_address(token: &str) -> Option<&str> {
    let mut address = token.trim_end_matches('.');
    if address.parse::<Ipv6Addr>().is_err() {
        // The colon of "fe80::1: refused", which is not part of the address.
        address = address.strip_suffix(':')?;
        address.parse::<Ipv6Addr>().ok()?;
    }
    address
        .bytes()
        .any(|byte| byte.is_ascii_digit())
        .then_some(address)
}

/// A run of word characters and dots. A colon ends it, so a port is not part of the address.
static V4_TOKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\w.]+").expect("the IPv4 token pattern is valid"));

/// A run of word characters, dots and colons that holds at least two colons.
static V6_TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[\w.]*:[\w.]*:[\w.:]*").expect("the IPv6 token pattern is valid")
});
