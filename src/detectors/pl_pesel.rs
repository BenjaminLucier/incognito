use std::sync::LazyLock;

use regex::Regex;

use crate::{Detector, EntityType, Finding, Span};

/// Finds Polish national identification numbers (PESEL), such as `44051401458`.
///
/// Eleven digits: the date of birth as year, month and day, four more digits, and a check digit.
/// The century is encoded in the month (add 20 for the 2000s, 40 for the 2100s, 60 for the 2200s,
/// 80 for the 1800s), the date must exist, and the check digit must match the **weighted sum** of
/// the first ten.
///
/// ```
/// use incognito::{Detector, EntityType, PlPesel};
///
/// let findings = PlPesel::new().detect("PESEL 44051401458 on file.");
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::PL_PESEL);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct PlPesel;

impl PlPesel {
    /// A detector for PESEL numbers. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for PlPesel {
    fn name(&self) -> &'static str {
        "pl_pesel"
    }

    fn detect(&self, text: &str) -> Vec<Finding> {
        PESEL
            .find_iter(text)
            .filter(|found| is_pesel(found.as_str().as_bytes()))
            .map(|found| {
                Finding::new(
                    EntityType::PL_PESEL,
                    Span::new(found.start(), found.end()),
                    1.0,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether the eleven digits of `pesel` hold a real date and the right check digit.
fn is_pesel(pesel: &[u8]) -> bool {
    let digits: Vec<u32> = pesel.iter().map(|&digit| u32::from(digit - b'0')).collect();
    let (year, coded_month, day) = (
        digits[0] * 10 + digits[1],
        digits[2] * 10 + digits[3],
        digits[4] * 10 + digits[5],
    );
    let century = match coded_month / 20 {
        0 => 1900,
        1 => 2000,
        2 => 2100,
        3 => 2200,
        _ => 1800,
    };
    let month = coded_month % 20;
    let weighted: u32 = digits
        .iter()
        .zip([1, 3, 7, 9, 1, 3, 7, 9, 1, 3])
        .map(|(digit, weight)| digit * weight)
        .sum();
    (1..=days_in(century + year, month)).contains(&day) && (10 - weighted % 10) % 10 == digits[10]
}

/// The days in `month` of `year`, or none for a month that doesn't exist.
fn days_in(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        _ => 0,
    }
}

static PESEL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b[0-9]{11}\b").expect("the PESEL pattern is valid"));
