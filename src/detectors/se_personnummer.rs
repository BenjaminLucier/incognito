use std::sync::LazyLock;

use regex::Regex;

use crate::calendar::days_in;
use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// Finds Swedish personal identity numbers (*personnummer*), such as `871220-2384`.
///
/// The date of birth as `YYMMDD` or `YYYYMMDD`, a hyphen (a plus for someone over 100), and four
/// digits; or twelve digits written together, starting with the century. The date must exist
/// (a day with 60 added is a coordination number, *samordningsnummer*), and the last ten digits
/// must pass the **Luhn** check.
///
/// ```
/// use incognito::{Detector, EntityType, SePersonnummer};
///
/// let context = incognito::AnalysisContext::new("Personnummer 871220-2384 on file.");
/// let findings = SePersonnummer::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::SE_PERSONNUMMER);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct SePersonnummer;

impl SePersonnummer {
    /// A detector for Swedish personal identity numbers. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for SePersonnummer {
    fn name(&self) -> &'static str {
        "se_personnummer"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        PERSONNUMMER
            .find_iter(text)
            .filter(|found| is_personnummer(found.as_str().as_bytes()))
            .map(|found| {
                Finding::new(
                    EntityType::SE_PERSONNUMMER,
                    Span::new(found.start(), found.end()),
                    1.0,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether `candidate` holds a real date and passes the Luhn check.
fn is_personnummer(candidate: &[u8]) -> bool {
    let digits: Vec<u32> = candidate
        .iter()
        .filter(|byte| byte.is_ascii_digit())
        .map(|digit| u32::from(digit - b'0'))
        .collect();
    // The century is there for twelve digits, and the year is not needed otherwise: a leap year
    // is allowed.
    let (century, ten) = match digits.len() {
        12 => (Some(digits[0] * 10 + digits[1]), &digits[2..]),
        _ => (None, &digits[..]),
    };
    if century.is_some_and(|century| !(18..=20).contains(&century)) {
        return false;
    }
    let year = century.map_or(2000, |century| century * 100 + ten[0] * 10 + ten[1]);
    let month = ten[2] * 10 + ten[3];
    let day = ten[4] * 10 + ten[5];
    // A coordination number has 60 added to the day.
    let day = if day > 60 { day - 60 } else { day };
    (1..=days_in(year, month)).contains(&day) && luhn(ten)
}

/// Whether `digits` pass the Luhn check.
fn luhn(digits: &[u32]) -> bool {
    digits
        .iter()
        .rev()
        .enumerate()
        .map(|(index, &digit)| {
            if index % 2 == 1 {
                let doubled = digit * 2;
                if doubled > 9 { doubled - 9 } else { doubled }
            } else {
                digit
            }
        })
        .sum::<u32>()
        .is_multiple_of(10)
}

static PERSONNUMMER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:(?:[0-9]{6}|[0-9]{8})[-+][0-9]{4}|(?:18|19|20)[0-9]{10})\b")
        .expect("the personnummer pattern is valid")
});
