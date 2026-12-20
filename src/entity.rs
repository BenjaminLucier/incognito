use std::borrow::Cow;
use std::fmt;

/// The kind of personal data a [`Finding`](crate::Finding) is.
///
/// The built-in kinds are associated constants. `EntityType` is open, so a custom detector can
/// name its own with [`EntityType::new`].
///
/// ```
/// use incognito::EntityType;
///
/// assert_eq!(EntityType::EMAIL_ADDRESS.as_str(), "EMAIL_ADDRESS");
/// assert_eq!(EntityType::new("CUSTOMER_ID").to_string(), "CUSTOMER_ID");
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntityType(Cow<'static, str>);

impl EntityType {
    /// An email address, found by [`EmailAddress`](crate::EmailAddress).
    pub const EMAIL_ADDRESS: Self = Self(Cow::Borrowed("EMAIL_ADDRESS"));
    /// A payment card number, found by [`CreditCard`](crate::CreditCard).
    pub const CREDIT_CARD: Self = Self(Cow::Borrowed("CREDIT_CARD"));
    /// An International Bank Account Number, found by [`Iban`](crate::Iban).
    pub const IBAN_CODE: Self = Self(Cow::Borrowed("IBAN_CODE"));
    /// An IPv4 or IPv6 address, found by [`IpAddress`](crate::IpAddress).
    pub const IP_ADDRESS: Self = Self(Cow::Borrowed("IP_ADDRESS"));
    /// A network card's MAC address, found by [`MacAddress`](crate::MacAddress).
    pub const MAC_ADDRESS: Self = Self(Cow::Borrowed("MAC_ADDRESS"));
    /// A US Social Security number, found by [`UsSsn`](crate::UsSsn).
    pub const US_SSN: Self = Self(Cow::Borrowed("US_SSN"));
    /// A natural person's name, nickname or handle, found by embedding models.
    pub const PERSON: Self = Self(Cow::Borrowed("PERSON"));
    /// A street-level postal address, found by embedding models.
    pub const ADDRESS: Self = Self(Cow::Borrowed("ADDRESS"));
    /// A city, region, country or named place tied to a person, found by embedding models.
    pub const LOCATION: Self = Self(Cow::Borrowed("LOCATION"));
    /// A personal or sensitive date, found by embedding models.
    pub const DATE: Self = Self(Cow::Borrowed("DATE"));
    /// A secret such as a password or unprefixed token, found by embedding models.
    pub const SECRET: Self = Self(Cow::Borrowed("SECRET"));
    /// A free-form identifier tied to a person or case, found by embedding models.
    pub const ID: Self = Self(Cow::Borrowed("ID"));
    /// An Indian Aadhaar number, found by [`InAadhaar`](crate::InAadhaar).
    pub const IN_AADHAAR: Self = Self(Cow::Borrowed("IN_AADHAAR"));
    /// An Italian fiscal code, found by [`ItFiscalCode`](crate::ItFiscalCode).
    pub const IT_FISCAL_CODE: Self = Self(Cow::Borrowed("IT_FISCAL_CODE"));
    /// A Polish PESEL number, found by [`PlPesel`](crate::PlPesel).
    pub const PL_PESEL: Self = Self(Cow::Borrowed("PL_PESEL"));
    /// A Spanish NIF, found by [`EsNif`](crate::EsNif).
    pub const ES_NIF: Self = Self(Cow::Borrowed("ES_NIF"));
    /// A UK National Health Service number, found by [`UkNhs`](crate::UkNhs).
    pub const UK_NHS: Self = Self(Cow::Borrowed("UK_NHS"));
    /// A Spanish foreigner identity number, found by [`EsNie`](crate::EsNie).
    pub const ES_NIE: Self = Self(Cow::Borrowed("ES_NIE"));
    /// An Australian business number, found by [`AuAbn`](crate::AuAbn).
    pub const AU_ABN: Self = Self(Cow::Borrowed("AU_ABN"));
    /// An Australian company number, found by [`AuAcn`](crate::AuAcn).
    pub const AU_ACN: Self = Self(Cow::Borrowed("AU_ACN"));
    /// An Australian tax file number, found by [`AuTfn`](crate::AuTfn).
    pub const AU_TFN: Self = Self(Cow::Borrowed("AU_TFN"));
    /// An Australian Medicare card number, found by [`AuMedicare`](crate::AuMedicare).
    pub const AU_MEDICARE: Self = Self(Cow::Borrowed("AU_MEDICARE"));
    /// A Finnish personal identity code, found by [`FiPersonalIdentityCode`](crate::FiPersonalIdentityCode).
    pub const FI_PERSONAL_IDENTITY_CODE: Self = Self(Cow::Borrowed("FI_PERSONAL_IDENTITY_CODE"));
    /// A Swedish personal identity number, found by [`SePersonnummer`](crate::SePersonnummer).
    pub const SE_PERSONNUMMER: Self = Self(Cow::Borrowed("SE_PERSONNUMMER"));
    /// A Korean resident registration number, found by [`KrRrn`](crate::KrRrn).
    pub const KR_RRN: Self = Self(Cow::Borrowed("KR_RRN"));
    /// A Singapore NRIC or FIN, found by [`SgNricFin`](crate::SgNricFin).
    pub const SG_NRIC_FIN: Self = Self(Cow::Borrowed("SG_NRIC_FIN"));
    /// A Korean business registration number, found by [`KrBrn`](crate::KrBrn).
    pub const KR_BRN: Self = Self(Cow::Borrowed("KR_BRN"));
    /// A German VAT identification number, found by [`DeVatId`](crate::DeVatId).
    pub const DE_VAT_ID: Self = Self(Cow::Borrowed("DE_VAT_ID"));
    /// An Italian VAT code, found by [`ItVatCode`](crate::ItVatCode).
    pub const IT_VAT_CODE: Self = Self(Cow::Borrowed("IT_VAT_CODE"));
    /// An Indian GSTIN, found by [`InGstin`](crate::InGstin).
    pub const IN_GSTIN: Self = Self(Cow::Borrowed("IN_GSTIN"));
    /// A cryptocurrency address, found by [`Crypto`](crate::Crypto).
    pub const CRYPTO: Self = Self(Cow::Borrowed("CRYPTO"));
    /// A URL, found by [`Url`](crate::Url).
    pub const URL: Self = Self(Cow::Borrowed("URL"));
    /// A universally unique identifier, found by [`Uuid`](crate::Uuid).
    pub const UUID: Self = Self(Cow::Borrowed("UUID"));
    /// A telephone number, found by [`PhoneNumber`](crate::PhoneNumber) (the `phone` feature).
    pub const PHONE_NUMBER: Self = Self(Cow::Borrowed("PHONE_NUMBER"));

    /// An entity kind named `name`, such as `"CUSTOMER_ID"`.
    ///
    /// # Panics
    ///
    /// Panics if `name` is empty.
    pub fn new(name: impl Into<Cow<'static, str>>) -> Self {
        let name = name.into();
        assert!(!name.is_empty(), "an entity type name can't be empty");
        Self(name)
    }

    /// The name, such as `EMAIL_ADDRESS`.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for EntityType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&'static str> for EntityType {
    fn from(name: &'static str) -> Self {
        Self::new(name)
    }
}

impl From<String> for EntityType {
    fn from(name: String) -> Self {
        Self::new(name)
    }
}
