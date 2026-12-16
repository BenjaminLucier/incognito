use crate::Finding;

use crate::engine::resolve;

/// What [`redact`] does with each finding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Strategy {
    /// Remove the data: `jane@example.com` becomes nothing.
    Redact,
    /// Replace the data with its entity type in angle brackets, such as `<EMAIL_ADDRESS>`.
    #[default]
    Replace,
}

/// Replace each finding in `text` using `strategy`.
///
/// `findings` may come from [`Engine::detect`](crate::Engine::detect) or be your own. They may be
/// in any order and overlap: the same rules as the engine apply, so a higher score wins over a
/// lower one and invalid spans are ignored.
///
/// ```
/// use incognito::{Engine, Strategy};
///
/// let engine = Engine::new();
/// let text = "Mail jane@example.com";
/// let findings = engine.detect(text);
/// assert_eq!(
///     incognito::redact(text, &findings, &Strategy::Redact),
///     "Mail ",
/// );
/// ```
#[must_use]
pub fn redact(text: &str, findings: &[Finding], strategy: &Strategy) -> String {
    let findings = resolve(findings.to_vec(), text);
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0;
    for finding in &findings {
        out.push_str(&text[cursor..finding.span.start()]);
        if *strategy == Strategy::Replace {
            out.push('<');
            out.push_str(finding.entity.as_str());
            out.push('>');
        }
        cursor = finding.span.end();
    }
    out.push_str(&text[cursor..]);
    out
}
