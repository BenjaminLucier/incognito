use rlibphonenumber::enums::Region;
use rlibphonenumber::phonenumber_matcher::FindNumberExt;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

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

/// Confidence when the sentence around the number mentions a phone word such as "call" or
/// "phone". Still below the other detectors' scores.
const CONTEXT_SCORE: f32 = 0.45;

/// Words in the same sentence that raise a phone number's confidence.
const CONTEXT_WORDS: [&str; 9] = [
    "call",
    "phone",
    "telephone",
    "tel",
    "mobile",
    "cell",
    "fax",
    "contact",
    "dial",
];

/// Finds telephone numbers such as `+1 415 555 0132` and `(415) 555-0132`.
///
/// A number is kept only if Google's libphonenumber data says it is valid for one of the United
/// States, the United Kingdom, Germany, France, Israel, India, Canada or Brazil. A number with a
/// `+` and its country code is found for any country, but one written the way it is dialled at
/// home is found only for those eight. Needs the `phone` feature, which is on by default.
///
/// A number's score is 0.4, or 0.45 when the same sentence contains a phone context word such as
/// `Call` or `phone`; the context changes confidence only, not which spans are found.
///
/// ```
/// use incognito::{Detector, EntityType, PhoneNumber};
///
/// let context = incognito::AnalysisContext::new("Call (415) 555-0132 today.");
/// let findings = PhoneNumber::new().detect(&context);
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

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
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
                let span = Span::new(start, end);
                Finding::new(
                    EntityType::PHONE_NUMBER,
                    span,
                    score_for(context, span),
                    self.name(),
                )
            })
            .collect()
    }
}

fn score_for(context: &AnalysisContext<'_>, span: Span) -> f32 {
    let sentence = context.sentence_at(span.start());
    let has_context = sentence
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .any(|word| {
            CONTEXT_WORDS
                .iter()
                .any(|cue| word.eq_ignore_ascii_case(cue))
        });
    if has_context { CONTEXT_SCORE } else { SCORE }
}
