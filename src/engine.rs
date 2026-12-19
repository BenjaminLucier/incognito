#[cfg(feature = "phone")]
use crate::PhoneNumber;
use crate::{
    AuAbn, AuAcn, AuMedicare, AuTfn, CreditCard, Crypto, DeVatId, Detector, EmailAddress, EsNie,
    EsNif, FiPersonalIdentityCode, Finding, Iban, InAadhaar, InGstin, IpAddress, ItFiscalCode,
    ItVatCode, KrBrn, KrRrn, MacAddress, PlPesel, SePersonnummer, SgNricFin, Strategy, UkNhs, Url,
    UsSsn, Uuid, redact,
};

/// A set of [`Detector`]s that finds personal data in text.
///
/// [`Engine::new`] comes with the built-in detectors. Add your own with
/// [`Engine::with_detector`], or start from [`Engine::empty`].
///
/// ```
/// use incognito::{Engine, Strategy};
///
/// let engine = Engine::new();
/// assert_eq!(
///     engine.redact("Reach jane@example.com", &Strategy::Replace),
///     "Reach <EMAIL_ADDRESS>",
/// );
/// ```
pub struct Engine {
    detectors: Vec<Box<dyn Detector>>,
}

impl Engine {
    /// An engine with every built-in detector. The telephone number detector is included with the
    /// `phone` feature.
    #[must_use]
    pub fn new() -> Self {
        Self {
            detectors: vec![
                Box::new(EmailAddress::new()),
                Box::new(CreditCard::new()),
                Box::new(Iban::new()),
                Box::new(IpAddress::new()),
                Box::new(MacAddress::new()),
                Box::new(UsSsn::new()),
                Box::new(InGstin::new()),
                Box::new(ItVatCode::new()),
                Box::new(DeVatId::new()),
                Box::new(KrBrn::new()),
                Box::new(SgNricFin::new()),
                Box::new(KrRrn::new()),
                Box::new(SePersonnummer::new()),
                Box::new(FiPersonalIdentityCode::new()),
                Box::new(AuMedicare::new()),
                Box::new(AuTfn::new()),
                Box::new(AuAcn::new()),
                Box::new(AuAbn::new()),
                Box::new(EsNie::new()),
                Box::new(UkNhs::new()),
                Box::new(EsNif::new()),
                Box::new(PlPesel::new()),
                Box::new(ItFiscalCode::new()),
                Box::new(InAadhaar::new()),
                Box::new(Uuid::new()),
                Box::new(Url::new()),
                Box::new(Crypto::new()),
                #[cfg(feature = "phone")]
                Box::new(PhoneNumber::new()),
            ],
        }
    }

    /// An engine with no detectors.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            detectors: Vec::new(),
        }
    }

    /// Add `detector` to the engine.
    #[must_use]
    pub fn with_detector(mut self, detector: impl Detector + 'static) -> Self {
        self.detectors.push(Box::new(detector));
        self
    }

    /// Find personal data in `text`.
    ///
    /// Runs every detector and resolves overlaps. Among overlapping findings the higher score
    /// wins, then the longer span, then the one found first. Spans that are empty, out of bounds
    /// or off UTF-8 character boundaries are dropped. The findings returned are sorted by
    /// position and never overlap.
    #[must_use]
    pub fn detect(&self, text: &str) -> Vec<Finding> {
        let findings = self
            .detectors
            .iter()
            .flat_map(|detector| detector.detect(text))
            .collect();
        resolve(findings, text)
    }

    /// Replace every piece of personal data in `text` using `strategy`.
    #[must_use]
    pub fn redact(&self, text: &str, strategy: &Strategy) -> String {
        redact(text, &self.detect(text), strategy)
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

/// Drop findings whose spans aren't valid in `text`, resolve overlaps, and sort by position.
///
/// The sort before picking is stable, so equal scores, lengths and starts keep the order the
/// detectors were registered in.
pub(crate) fn resolve(mut findings: Vec<Finding>, text: &str) -> Vec<Finding> {
    findings.retain(|finding| is_valid(finding, text));
    findings.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| b.span.len().cmp(&a.span.len()))
            .then_with(|| a.span.start().cmp(&b.span.start()))
    });
    let mut kept: Vec<Finding> = Vec::new();
    for finding in findings {
        let overlaps = kept.iter().any(|other| {
            finding.span.start() < other.span.end() && other.span.start() < finding.span.end()
        });
        if !overlaps {
            kept.push(finding);
        }
    }
    kept.sort_by_key(|finding| finding.span.start());
    kept
}

fn is_valid(finding: &Finding, text: &str) -> bool {
    let span = finding.span;
    !span.is_empty()
        && span.end() <= text.len()
        && text.is_char_boundary(span.start())
        && text.is_char_boundary(span.end())
}
