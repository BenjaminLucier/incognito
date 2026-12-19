use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// Finds Spanish foreigner identity numbers (NIE), such as `X9613851N`.
///
/// The letter X, Y or Z, seven digits, an optional hyphen and a check letter, in either case. The
/// X, Y or Z counts as 0, 1 or 2 at the front of the digits, and the letter is picked from
/// `TRWAGMYFPDXBNJZSQVHLCKE` by that number mod 23, and must be the right one.
///
/// ```
/// use incognito::{Detector, EntityType, EsNie};
///
/// let context = incognito::AnalysisContext::new("NIE X9613851N on file.");
/// let findings = EsNie::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::ES_NIE);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct EsNie;

impl EsNie {
    /// A detector for Spanish NIEs. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for EsNie {
    fn name(&self) -> &'static str {
        "es_nie"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        NIE.find_iter(text)
            .filter(|found| is_nie(found.as_str()))
            .map(|found| {
                Finding::new(
                    EntityType::ES_NIE,
                    Span::new(found.start(), found.end()),
                    1.0,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether the check letter of `candidate` is the one its prefix and digits give.
fn is_nie(candidate: &str) -> bool {
    const LETTERS: &[u8; 23] = b"TRWAGMYFPDXBNJZSQVHLCKE";
    let bytes = candidate.as_bytes();
    let prefix = u32::from(bytes[0].to_ascii_uppercase() - b'X');
    let number = bytes[1..]
        .iter()
        .filter(|byte| byte.is_ascii_digit())
        .fold(prefix, |number, digit| {
            number * 10 + u32::from(digit - b'0')
        });
    bytes.last().map(u8::to_ascii_uppercase) == Some(LETTERS[(number % 23) as usize])
}

static NIE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b[XYZ][0-9]{7}-?[A-Z]\b").expect("the NIE pattern is valid")
});
