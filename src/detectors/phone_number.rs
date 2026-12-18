use rlibphonenumber::enums::Region;
use rlibphonenumber::phonenumber_matcher::FindNumberExt;

use crate::{Detector, EntityType, Finding, Span};

/// The countries whose numbers are looked for, the same as Presidio's default.
const REGIONS: [Region; 8] = [
    Region::US,
    Region::GB,
    Region::DE,
    Region::FR,
    Region::IL,
    Region::IN,
    Region::CA,
    Region::BR,
];

/// How sure this detector is of a number it finds. It is below the other detectors' score, so
/// that where a number is also an account number or an address, the other detector wins.
const SCORE: f32 = 0.4;

/// Finds telephone numbers such as `+1 415 555 0132` and `(415) 555-0132`.
///
/// A number is kept only if Google's libphonenumber data says it is valid for one of the United
/// States, the United Kingdom, Germany, France, Israel, India, Canada or Brazil. A number with a
/// `+` and its country code is found for any country, but one written the way it is dialled at
/// home is found only for those eight. Needs the `phone` feature, which is on by default.
///
/// ```
/// use incognito::{Detector, EntityType, PhoneNumber};
///
/// let findings = PhoneNumber::new().detect("Call (415) 555-0132 today.");
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::PHONE_NUMBER);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct PhoneNumber;

impl PhoneNumber {
    /// A detector for telephone numbers. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for PhoneNumber {
    fn name(&self) -> &'static str {
        "phone_number"
    }

    fn detect(&self, text: &str) -> Vec<Finding> {
        let mut spans: Vec<(usize, usize)> = text
            .find_phone_numbers_with_regions(REGIONS)
            .map(|found| (found.start, found.start + found.raw_string.len()))
            .collect();
        // A number valid for more than one region is found once for each.
        spans.sort_unstable();
        spans.dedup();
        spans
            .into_iter()
            .map(|(start, end)| {
                Finding::new(
                    EntityType::PHONE_NUMBER,
                    Span::new(start, end),
                    SCORE,
                    self.name(),
                )
            })
            .collect()
    }
}
