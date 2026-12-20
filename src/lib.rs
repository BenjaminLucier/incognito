//! Detect and redact personal data in free text.
//!
//! An [`Engine`] runs a set of [`Detector`]s over a string and returns scored [`Finding`]s with
//! byte spans. A [`Strategy`] turns those findings into a new string, either replacing each one
//! with its entity type or removing it.
//!
//! ```
//! use incognito::{Engine, Strategy};
//!
//! let engine = Engine::new();
//! let text = "Mail jane@example.com about card 4111 1111 1111 1111.";
//! let cleaned = engine.redact(text, &Strategy::Replace);
//! assert_eq!(cleaned, "Mail <EMAIL_ADDRESS> about card <CREDIT_CARD>.");
//! ```
//!
//! It detects email addresses, payment cards, phone numbers, national identity numbers and more:
//! the constants of [`EntityType`] name each kind, and the
//! [book](https://benjaminlucier.github.io/incognito/detectors.html) lists the detectors. Redaction
//! is one-way. Custom detectors through [`Detector`], context providers through [`ContextProvider`]
//! and ordered contextual passes build on the same engine.
//!
//! # Features
//!
//! - `cli` (default): the `incognito` command.
//! - `phone` (default): the [`PhoneNumber`] detector, which adds about 70 crates to a build. Turn
//!   it off, with `cli`, using `default-features = false`.
//! - `config`: serde support for [`AnalysisConfig`], so applications can load thresholds and
//!   operating modes from TOML or other formats. The `cli` feature enables it.
//! - `embedding`: optional pure-Rust transformer token-classification models run with Candle and
//!   Hugging Face tokenizers. Model weights are downloaded explicitly and are not part of the
//!   crate or its binaries; see the book's embedding chapter.
#![cfg_attr(docsrs, feature(doc_cfg))]

mod calendar;
mod config;
mod context;
mod detector;
mod detectors;
#[cfg(feature = "embedding")]
mod embedding;
mod engine;
mod entity;
mod finding;
mod redact;
mod span;

pub use config::{AnalysisConfig, ConfigError, DetectorConfig, EntityConfig, OperatingMode};
pub use context::{AnalysisContext, ContextBuilder, ContextProvider, DocumentContext, Extensions};
pub use detector::Detector;
#[cfg(feature = "phone")]
#[cfg_attr(docsrs, doc(cfg(feature = "phone")))]
pub use detectors::PhoneNumber;
pub use detectors::{
    AuAbn, AuAcn, AuMedicare, AuTfn, CreditCard, Crypto, DeVatId, EmailAddress, EsNie, EsNif,
    FiPersonalIdentityCode, Iban, InAadhaar, InGstin, IpAddress, ItFiscalCode, ItVatCode, KrBrn,
    KrRrn, MacAddress, PlPesel, SePersonnummer, SgNricFin, UkNhs, Url, UsSsn, Uuid,
};
#[cfg(feature = "embedding")]
#[cfg_attr(docsrs, doc(cfg(feature = "embedding")))]
pub use embedding::{
    Architecture, EmbeddingDetector, EmbeddingModel, ModelFile, ModelFiles, ModelId, ModelSpec,
    ModelStore, default_cache_dir,
};
pub use engine::Engine;
pub use entity::EntityType;
pub use finding::Finding;
pub use redact::{Strategy, redact};
pub use span::Span;
