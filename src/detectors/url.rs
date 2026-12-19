use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// Finds URLs that start with a scheme, such as `https://example.com/a?b=c` or
/// `postgres://user:secret@db:5432/app`, and addresses that start with `www.`.
///
/// A scheme is two or more characters from RFC 3986 followed by `://`, then a host, with an
/// optional user name and password, port, path, query and fragment. Punctuation that ends a
/// sentence, and a closing bracket that has no opening one in the URL, are left out of it. An
/// address with no scheme is found only when it starts with `www.` and ends in a top-level domain
/// of letters, so file names such as `main.py` are left alone.
///
/// ```
/// use incognito::{Detector, EntityType, Url};
///
/// let context = incognito::AnalysisContext::new("See https://example.com/docs.");
/// let findings = Url::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::URL);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct Url;

impl Url {
    /// A detector for URLs. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for Url {
    fn name(&self) -> &'static str {
        "url"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        URL.find_iter(text)
            .filter_map(|found| {
                let end = found.start() + trimmed(found.as_str()).len();
                let url = &text[found.start()..end];
                let has_host = url.find("://").is_none_or(|at| url.len() > at + 3);
                has_host.then(|| {
                    Finding::new(
                        EntityType::URL,
                        Span::new(found.start(), end),
                        1.0,
                        self.name(),
                    )
                })
            })
            .collect()
    }
}

/// `url` without the punctuation that more likely ends a sentence or a bracket around it than the
/// URL itself.
fn trimmed(url: &str) -> &str {
    let mut url = url;
    while let Some(last) = url.chars().next_back() {
        let unbalanced = |open: char| url.matches(last).count() > url.matches(open).count();
        let drop = match last {
            '.' | ',' | ';' | ':' | '!' | '?' | '*' => true,
            ')' => unbalanced('('),
            ']' => unbalanced('['),
            '}' => unbalanced('{'),
            _ => false,
        };
        if !drop {
            break;
        }
        url = &url[..url.len() - last.len_utf8()];
    }
    url
}

static URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r#"(?i)(?:"#,
        // A scheme, then a host, with what can come before and after it.
        r#"\b[a-z][a-z0-9+.\-]+://(?:[^\s/?#@<>"'`\\]+@)?"#,
        r#"(?:\[[0-9a-f:.]+\]|\w[\w.\-]*)(?::[0-9]{1,5})?"#,
        r#"|"#,
        // Or `www.` and a name that ends in a top-level domain.
        r#"\bwww[0-9]{0,3}\.[\w\-]+(?:\.[\w\-]+)*\.(?:[a-z]{2,}|xn--[a-z0-9\-]+)(?::[0-9]{1,5})?"#,
        r#")(?:[/?#][^\s<>"'`\\]*)?"#,
    ))
    .expect("the URL pattern is valid")
});
