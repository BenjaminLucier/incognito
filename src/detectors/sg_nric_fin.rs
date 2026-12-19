use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

/// The score of an NRIC or FIN: a number in this shape passes the check one time in eleven.
const SCORE: f32 = 0.5;

/// Finds Singapore NRIC and FIN numbers, such as `S2740116C`.
///
/// The letter S, T, F, G or M, seven digits and a check letter, in either case. S and T are for
/// citizens and permanent residents; F, G and M for foreigners. The digits are multiplied by 2, 7,
/// 6, 5, 4, 3 and 2 and added (with 4 more for T and G, or 3 for M), and the sum mod 11 picks the
/// check letter.
///
/// ```
/// use incognito::{Detector, EntityType, SgNricFin};
///
/// let context = incognito::AnalysisContext::new("NRIC S2740116C on file.");
/// let findings = SgNricFin::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::SG_NRIC_FIN);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct SgNricFin;

impl SgNricFin {
    /// A detector for Singapore NRIC and FIN numbers. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for SgNricFin {
    fn name(&self) -> &'static str {
        "sg_nric_fin"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        NRIC.find_iter(text)
            .filter(|found| is_nric(found.as_str().as_bytes()))
            .map(|found| {
                Finding::new(
                    EntityType::SG_NRIC_FIN,
                    Span::new(found.start(), found.end()),
                    SCORE,
                    self.name(),
                )
            })
            .collect()
    }
}

/// Whether the check letter of `candidate` is the one its prefix and digits give.
fn is_nric(candidate: &[u8]) -> bool {
    const WEIGHTS: [u32; 7] = [2, 7, 6, 5, 4, 3, 2];
    const CITIZEN: &[u8; 11] = b"JZIHGFEDCBA";
    const FOREIGNER: &[u8; 11] = b"XWUTRQPNMLK";
    let candidate = candidate.to_ascii_uppercase();
    let prefix = candidate[0];
    let sum: u32 = candidate[1..8]
        .iter()
        .zip(WEIGHTS)
        .map(|(digit, weight)| u32::from(digit - b'0') * weight)
        .sum();
    let sum = match prefix {
        b'T' | b'G' => sum + 4,
        b'M' => sum + 3,
        _ => sum,
    };
    let letters = if matches!(prefix, b'S' | b'T') {
        CITIZEN
    } else {
        FOREIGNER
    };
    letters[(sum % 11) as usize] == candidate[8]
}

static NRIC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b[STFGM][0-9]{7}[A-Z]\b").expect("the NRIC pattern is valid")
});
