# Detectors

| Entity type | Finds | Checked by | Page |
|---|---|---|---|
| `EMAIL_ADDRESS` | email addresses | pattern | [Email addresses](detectors/email.md) |
| `CREDIT_CARD` | payment card numbers | prefix, length, Luhn | [Payment cards](detectors/credit-card.md) |
| `IBAN_CODE` | international bank account numbers | country, length, mod 97 | [IBANs](detectors/iban.md) |
| `IP_ADDRESS` | IPv4 and IPv6 addresses | parsing | [IP addresses](detectors/ip-address.md) |
| `MAC_ADDRESS` | network card addresses | pattern, not part of a longer chain | [MAC addresses](detectors/mac-address.md) |
| `US_SSN` | US Social Security numbers | shape, never-issued numbers | [US Social Security numbers](detectors/us-ssn.md) |
| `IN_AADHAAR` | Indian Aadhaar numbers | 12 digits, Verhoeff check digit | [Indian Aadhaar numbers](detectors/in-aadhaar.md) |
| `IT_FISCAL_CODE` | Italian tax codes (codice fiscale) | structure, check letter | [Italian fiscal codes](detectors/it-fiscal-code.md) |
| `PL_PESEL` | Polish national identification numbers (PESEL) | date of birth, check digit | [Polish PESEL numbers](detectors/pl-pesel.md) |
| `ES_NIF` | Spanish tax identification numbers (NIF, DNI) | 7 or 8 digits, check letter | [Spanish NIFs](detectors/es-nif.md) |
| `UK_NHS` | UK National Health Service numbers | 3-3-4 groups, mod 11 check digit | [UK NHS numbers](detectors/uk-nhs.md) |
| `ES_NIE` | Spanish foreigner identity numbers (NIE) | X, Y or Z, 7 digits, check letter | [Spanish NIEs](detectors/es-nie.md) |
| `AU_ABN` | Australian business numbers (ABN) | 11 digits, mod 89 | [Australian business numbers](detectors/au-abn.md) |
| `AU_ACN` | Australian company numbers (ACN) | 3-3-3 groups, check digit | [Australian company numbers](detectors/au-acn.md) |
| `AU_TFN` | Australian tax file numbers (TFN) | 3-3-3 groups, mod 11 | [Australian tax file numbers](detectors/au-tfn.md) |
| `AU_MEDICARE` | Australian Medicare card numbers | 4-5-1 groups, check digit | [Australian Medicare numbers](detectors/au-medicare.md) |
| `FI_PERSONAL_IDENTITY_CODE` | Finnish personal identity codes (henkilötunnus) | date, mod 31 check character | [Finnish personal identity codes](detectors/fi-personal-identity-code.md) |
| `SE_PERSONNUMMER` | Swedish personal identity numbers (personnummer) | date, Luhn | [Swedish personal identity numbers](detectors/se-personnummer.md) |
| `KR_RRN` | Korean resident registration numbers (RRN) | date, region, check digit | [Korean resident registration numbers](detectors/kr-rrn.md) |
| `SG_NRIC_FIN` | Singapore NRIC and FIN numbers | S, T, F, G or M, 7 digits, check letter | [Singapore NRIC and FIN numbers](detectors/sg-nric-fin.md) |
| `KR_BRN` | Korean business registration numbers (BRN) | 3-2-5 groups, check digit | [Korean business registration numbers](detectors/kr-brn.md) |
| `DE_VAT_ID` | German VAT identification numbers (USt-IdNr.) | DE and 9 digits, mod 11,10 check digit | [German VAT IDs](detectors/de-vat-id.md) |
| `IT_VAT_CODE` | Italian VAT codes (partita IVA) | IT and 11 digits, Luhn | [Italian VAT codes](detectors/it-vat-code.md) |
| `IN_GSTIN` | Indian goods and services tax identification numbers (GSTIN) | state, PAN layout, check character | [Indian GSTINs](detectors/in-gstin.md) |
| `PHONE_NUMBER` | telephone numbers | libphonenumber rules for the country | [Phone numbers](detectors/phone-number.md) |
| `UUID` | universally unique identifiers | shape, version, variant | [UUIDs](detectors/uuid.md) |
| `URL` | web addresses | scheme and host, or `www.` and a domain | [URLs](detectors/url.md) |
| `CRYPTO` | Bitcoin addresses | base58 and Bech32 checksums | [Cryptocurrency addresses](detectors/crypto.md) |

All of them are on in `Engine::new`; `PHONE_NUMBER` needs the `phone` feature, which is on by
default. The entity type names are Presidio's.

A detector looks for a shape and then checks it. The check is what keeps ordinary text unchanged:
a redactor that rewrites a build number is worse than one that misses a rare format. Each page
says what is matched, what is missed, and how it differs from Presidio.
