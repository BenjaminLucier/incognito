#[cfg(feature = "phone")]
use crate::PhoneNumber;
use crate::{
    AnalysisConfig, AnalysisContext, AuAbn, AuAcn, AuMedicare, AuTfn, ContextBuilder,
    ContextProvider, CreditCard, Crypto, DeVatId, Detector, DocumentContext, EmailAddress, EsNie,
    EsNif, Extensions, FiPersonalIdentityCode, Finding, Iban, InAadhaar, InGstin, IpAddress,
    ItFiscalCode, ItVatCode, KrBrn, KrRrn, MacAddress, PlPesel, SePersonnummer, SgNricFin,
    Strategy, UkNhs, Url, UsSsn, Uuid, redact,
};

/// A set of [`Detector`]s that finds personal data in text.
///
/// [`Engine::new`] comes with the built-in detectors. Add your own with
/// [`Engine::with_detector`], or start from [`Engine::empty`].
///
/// The engine builds a shared [`AnalysisContext`] once per document. Primary detectors run in a
/// parallel first pass (see [`Engine::with_parallel`]) and see no prior findings; each contextual
/// detector added with [`Engine::with_contextual_detector`] runs afterwards in registration order
/// and sees the findings accumulated before it. Context providers registered with
/// [`Engine::with_context_provider`] fill optional typed extensions before any detector runs.
///
/// [`Engine::with_config`] controls thresholds, detector/entity weights and enabling, and the
/// semantic operating mode (`high_recall`, `balanced`, `high_precision`). The default is
/// [`AnalysisConfig::default`] (`balanced`).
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
    context_providers: Vec<Box<dyn ContextProvider>>,
    detectors: Vec<Box<dyn Detector>>,
    contextual_detectors: Vec<Box<dyn Detector>>,
    parallel: bool,
    config: AnalysisConfig,
}

impl Engine {
    /// An engine with every built-in detector. The telephone number detector is included with the
    /// `phone` feature.
    #[must_use]
    pub fn new() -> Self {
        Self::empty()
            .with_detector(EmailAddress::new())
            .with_detector(CreditCard::new())
            .with_detector(Iban::new())
            .with_detector(IpAddress::new())
            .with_detector(MacAddress::new())
            .with_detector(UsSsn::new())
            .with_detector(InGstin::new())
            .with_detector(ItVatCode::new())
            .with_detector(DeVatId::new())
            .with_detector(KrBrn::new())
            .with_detector(SgNricFin::new())
            .with_detector(KrRrn::new())
            .with_detector(SePersonnummer::new())
            .with_detector(FiPersonalIdentityCode::new())
            .with_detector(AuMedicare::new())
            .with_detector(AuTfn::new())
            .with_detector(AuAcn::new())
            .with_detector(AuAbn::new())
            .with_detector(EsNie::new())
            .with_detector(UkNhs::new())
            .with_detector(EsNif::new())
            .with_detector(PlPesel::new())
            .with_detector(ItFiscalCode::new())
            .with_detector(InAadhaar::new())
            .with_detector(Uuid::new())
            .with_detector(Url::new())
            .with_detector(Crypto::new())
            .with_phone_detector()
    }

    /// An engine with no detectors.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            context_providers: Vec::new(),
            detectors: Vec::new(),
            contextual_detectors: Vec::new(),
            parallel: true,
            config: AnalysisConfig::default(),
        }
    }

    #[cfg(feature = "phone")]
    fn with_phone_detector(self) -> Self {
        self.with_detector(PhoneNumber::new())
    }

    #[cfg(not(feature = "phone"))]
    const fn with_phone_detector(self) -> Self {
        self
    }

    /// Add a primary detector, run in the parallel first pass.
    #[must_use]
    pub fn with_detector(mut self, detector: impl Detector + 'static) -> Self {
        self.detectors.push(Box::new(detector));
        self
    }

    /// Add a contextual detector that runs after the primary pass and earlier contextual passes.
    ///
    /// Each contextual detector sees all findings produced before it through
    /// [`AnalysisContext::prior_findings`], and may add refined or new findings. Contextual
    /// detectors run sequentially in registration order.
    #[must_use]
    pub fn with_contextual_detector(mut self, detector: impl Detector + 'static) -> Self {
        self.contextual_detectors.push(Box::new(detector));
        self
    }

    /// Add a [`ContextProvider`] that contributes typed extensions before detectors run.
    #[must_use]
    pub fn with_context_provider(mut self, provider: impl ContextProvider + 'static) -> Self {
        self.context_providers.push(Box::new(provider));
        self
    }

    /// Enable or disable parallel execution of the primary detector pass (enabled by default).
    ///
    /// Parallel results are assembled in detector registration order, so overlap tie-breaking and
    /// output order are identical to sequential execution.
    #[must_use]
    pub fn with_parallel(mut self, parallel: bool) -> Self {
        self.parallel = parallel;
        self
    }

    /// Apply detection thresholds, weights, enables and an operating mode.
    ///
    /// The configuration is normalized before use. Call [`AnalysisConfig::validate`] first if the
    /// configuration came from an untrusted source.
    #[must_use]
    pub fn with_config(mut self, mut config: AnalysisConfig) -> Self {
        config.normalize();
        self.config = config;
        self
    }

    /// The active detection configuration.
    #[must_use]
    pub fn config(&self) -> &AnalysisConfig {
        &self.config
    }

    fn build_extensions(&self, text: &str, document: &DocumentContext) -> Extensions {
        let mut extensions = Extensions::new();
        for provider in &self.context_providers {
            let mut builder = ContextBuilder::new(text, document, &mut extensions);
            provider.augment(&mut builder);
        }
        extensions
    }

    fn run_primary(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let config = &self.config;
        if !self.parallel || self.detectors.len() < 2 {
            return self
                .detectors
                .iter()
                .filter(|detector| config.detector_enabled(detector.name()))
                .flat_map(|detector| {
                    let name = detector.name();
                    detector
                        .detect(context)
                        .into_iter()
                        .filter_map(|finding| config.filter_finding(name, finding))
                })
                .collect();
        }
        std::thread::scope(|scope| {
            let handles: Vec<_> = self
                .detectors
                .iter()
                .map(|detector| {
                    let detector = detector.as_ref();
                    scope.spawn(move || {
                        let name = detector.name();
                        if !config.detector_enabled(name) {
                            return Vec::new();
                        }
                        detector
                            .detect(context)
                            .into_iter()
                            .filter_map(|finding| config.filter_finding(name, finding))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|handle| handle.join().expect("detector thread panicked"))
                .collect()
        })
    }

    /// Find personal data in `text`.
    ///
    /// Builds the context, runs context providers, runs the primary detectors (in parallel by
    /// default), then runs contextual detectors in order, each seeing prior findings. Finally
    /// applies the configured thresholds, weights and enables, then resolves overlaps: among
    /// overlapping findings the higher score wins, then the longer span, then the one found first.
    /// Spans that are empty, out of bounds or off UTF-8 character boundaries are dropped. The
    /// findings returned are sorted by position and never overlap.
    #[must_use]
    pub fn detect(&self, text: &str) -> Vec<Finding> {
        let document = DocumentContext::new(text);
        let extensions = self.build_extensions(text, &document);
        let primary_context =
            AnalysisContext::with_parts(text, document.clone(), extensions.clone(), &[]);
        let mut findings = self.run_primary(&primary_context);
        for detector in &self.contextual_detectors {
            let name = detector.name();
            if !self.config.detector_enabled(name) {
                continue;
            }
            let prior = findings.clone();
            let context =
                AnalysisContext::with_parts(text, document.clone(), extensions.clone(), &prior);
            findings.extend(
                detector
                    .detect(&context)
                    .into_iter()
                    .filter_map(|finding| self.config.filter_finding(name, finding)),
            );
        }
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
