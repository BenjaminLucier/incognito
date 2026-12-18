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
//! It detects [`EMAIL_ADDRESS`](EntityType::EMAIL_ADDRESS),
//! [`CREDIT_CARD`](EntityType::CREDIT_CARD), [`IBAN_CODE`](EntityType::IBAN_CODE),
//! [`IP_ADDRESS`](EntityType::IP_ADDRESS), [`MAC_ADDRESS`](EntityType::MAC_ADDRESS) and
//! [`US_SSN`](EntityType::US_SSN), and redaction is one-way. More detectors, custom detectors through [`Detector`], and other
//! strategies build on the same engine.

mod detector;
mod detectors;
mod engine;
mod entity;
mod finding;
mod redact;
mod span;

pub use detector::Detector;
pub use detectors::{CreditCard, EmailAddress, Iban, IpAddress, MacAddress, UsSsn};
pub use engine::Engine;
pub use entity::EntityType;
pub use finding::Finding;
pub use redact::{Strategy, redact};
pub use span::Span;
