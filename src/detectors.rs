//! The built-in detectors.

mod au_abn;
mod au_acn;
mod au_medicare;
mod au_tfn;
mod credit_card;
mod crypto;
mod de_vat_id;
mod email;
mod es_nie;
mod es_nif;
mod fi_personal_identity_code;
mod iban;
mod in_aadhaar;
mod ip_address;
mod it_fiscal_code;
mod it_vat_code;
mod kr_brn;
mod kr_rrn;
mod mac_address;
#[cfg(feature = "phone")]
mod phone_number;
mod pl_pesel;
mod se_personnummer;
mod sg_nric_fin;
mod uk_nhs;
mod url;
mod us_ssn;
mod uuid;

pub use au_abn::AuAbn;
pub use au_acn::AuAcn;
pub use au_medicare::AuMedicare;
pub use au_tfn::AuTfn;
pub use credit_card::CreditCard;
pub use crypto::Crypto;
pub use de_vat_id::DeVatId;
pub use email::EmailAddress;
pub use es_nie::EsNie;
pub use es_nif::EsNif;
pub use fi_personal_identity_code::FiPersonalIdentityCode;
pub use iban::Iban;
pub use in_aadhaar::InAadhaar;
pub use ip_address::IpAddress;
pub use it_fiscal_code::ItFiscalCode;
pub use it_vat_code::ItVatCode;
pub use kr_brn::KrBrn;
pub use kr_rrn::KrRrn;
pub use mac_address::MacAddress;
#[cfg(feature = "phone")]
pub use phone_number::PhoneNumber;
pub use pl_pesel::PlPesel;
pub use se_personnummer::SePersonnummer;
pub use sg_nric_fin::SgNricFin;
pub use uk_nhs::UkNhs;
pub use url::Url;
pub use us_ssn::UsSsn;
pub use uuid::Uuid;
