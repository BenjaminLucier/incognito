use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// Finds email addresses such as `jane.doe+alerts@example.co.uk`.
///
/// Letters in any script are accepted, and the part before the `@` may also hold `. _ % + - ' ! #
/// $ & * ~`. The domain needs a dot and ends in at least two letters or an internationalized
/// (`xn--`) name.
///
/// Presidio also allows `= / ? ^ { | }` and a backtick, and a quote mark first. This detector does
/// not, so that the `email=` of `email=jane@example.com` and the quotes around an address stay.
///
/// ```
/// use incognito::{Detector, EmailAddress, EntityType};
///
/// let context = incognito::AnalysisContext::new("Write to jane@example.com.");
/// let findings = EmailAddress::new().detect(&context);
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

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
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

// An ASCII ending stops at the next letter of another script, as in text written without spaces.
static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)\b\w[\w.%+\-'’!#$&*~]*@",
        r"(?:[^\W_](?:[\w\-]*[^\W_])?\.)+",
        r"(?:xn--[a-z0-9\-]*[a-z0-9](?-u:\b)|[a-z]{2,}(?-u:\b)|[[\p{L}\p{M}]--[a-z]]{2,}\b)",
    ))
    .expect("the email address pattern is valid")
});
