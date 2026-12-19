use crate::{AnalysisContext, Finding};

/// A source of [`Finding`]s in text.
///
/// The built-in detectors are the types of this crate that implement it, such as
/// [`EmailAddress`](crate::EmailAddress) and [`Iban`](crate::Iban). Implement this trait to add
/// your own to an [`Engine`](crate::Engine) with
/// [`Engine::with_detector`](crate::Engine::with_detector).
///
/// The detector receives an [`AnalysisContext`] with the text, a precomputed document index,
/// optional typed extensions from [`ContextProvider`](crate::ContextProvider)s and findings from
/// earlier passes. Primary detectors run in the engine's parallel first pass with no prior
/// findings; a contextual detector added with
/// [`Engine::with_contextual_detector`](crate::Engine::with_contextual_detector) runs afterwards
/// and can inspect [`AnalysisContext::prior_findings`].
pub trait Detector: Send + Sync {
    /// A short name for this detector, recorded on every finding it returns.
    fn name(&self) -> &'static str;

    /// Find personal data in the document described by `context`.
    ///
    /// Spans are byte offsets into [`AnalysisContext::text`]. A span that is empty, out of bounds,
    /// or not on UTF-8 character boundaries is ignored by the engine.
    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding>;
}
