use crate::Finding;

/// A source of [`Finding`]s in text.
///
/// The built-in detectors are [`EmailAddress`](crate::EmailAddress),
/// [`CreditCard`](crate::CreditCard), [`Iban`](crate::Iban),
/// [`IpAddress`](crate::IpAddress), [`MacAddress`](crate::MacAddress) and
/// [`UsSsn`](crate::UsSsn), [`Uuid`](crate::Uuid), [`Url`](crate::Url), [`Crypto`](crate::Crypto), and, with the `phone` feature, `PhoneNumber`. Implement this trait to add your own to an
/// [`Engine`](crate::Engine) with [`Engine::with_detector`](crate::Engine::with_detector).
pub trait Detector: Send + Sync {
    /// A short name for this detector, recorded on every finding it returns.
    fn name(&self) -> &'static str;

    /// Find personal data in `text`.
    ///
    /// Spans are byte offsets into `text`. A span that is empty, out of bounds, or not on UTF-8
    /// character boundaries is ignored by the engine.
    fn detect(&self, text: &str) -> Vec<Finding>;
}
