//! The built-in detectors.

mod credit_card;
mod email;
mod iban;

pub use credit_card::CreditCard;
pub use email::EmailAddress;
pub use iban::Iban;
