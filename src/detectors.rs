//! The built-in detectors.

mod credit_card;
mod email;
mod iban;
mod ip_address;
mod mac_address;

pub use credit_card::CreditCard;
pub use email::EmailAddress;
pub use iban::Iban;
pub use ip_address::IpAddress;
pub use mac_address::MacAddress;
