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
#![cfg_attr(docsrs, feature(doc_cfg))]

mod calendar;
mod context;
mod detector;
mod detectors;
mod engine;
mod entity;
mod finding;
mod redact;
mod span;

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
pub use engine::Engine;
pub use entity::EntityType;
pub use finding::Finding;
pub use redact::{Strategy, redact};
pub use span::Span;
