use std::sync::LazyLock;

use regex::Regex;

use crate::{Detector, EntityType, Finding, Span};

/// Finds email addresses such as `jane.doe+alerts@example.co.uk`.
///
/// The pattern is ASCII and requires a dot in the domain and a TLD of at least two letters or an
/// internationalized one (`xn--p1ai`), which keeps it to addresses that are almost certainly email rather than a word followed by an `@`.
///
/// ```
/// use incognito::{Detector, EmailAddress, EntityType};
///
/// let findings = EmailAddress::new().detect("Write to jane@example.com.");
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::EMAIL_ADDRESS);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct EmailAddress;

impl EmailAddress {
    /// A detector for email addresses. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for EmailAddress {
    fn name(&self) -> &'static str {
        "email_address"
    }

    fn detect(&self, text: &str) -> Vec<Finding> {
        EMAIL
            .find_iter(text)
            .map(|found| {
                Finding::new(
                    EntityType::EMAIL_ADDRESS,
                    Span::new(found.start(), found.end()),
                    1.0,
                    self.name(),
                )
            })
            .collect()
    }
}

static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i-u)\b[a-z0-9][a-z0-9._%+\-]*@(?:[a-z0-9](?:[a-z0-9\-]{0,61}[a-z0-9])?\.)+(?:xn--[a-z0-9\-]*[a-z0-9]|[a-z]{2,})\b",
    )
    .expect("the email address pattern is valid")
});
