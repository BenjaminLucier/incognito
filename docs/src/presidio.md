# Compared with Presidio

This compares what is detected with [Presidio's supported
entities](https://microsoft.github.io/presidio/supported_entities/), as of Presidio 2.2.366.
Behaviour was compared with the expected results in Presidio's tests; Presidio itself was not run.

| Status | Meaning |
|---|---|
| Differs | detected, with differences listed on the detector's page |
| Not built | `incognito` does not detect it; [write your own detector](custom-detectors.md) |

## Global entities

| Presidio entity | Status |
|---|---|
| `CREDIT_CARD` | [Differs](detectors/credit-card.md#differences-from-presidio) |
| `EMAIL_ADDRESS` | [Differs](detectors/email.md#differences-from-presidio) |
| `IBAN_CODE` | [Differs](detectors/iban.md#differences-from-presidio) |
| `IP_ADDRESS` | [Differs](detectors/ip-address.md#differences-from-presidio) |
| `MAC_ADDRESS` | [Differs](detectors/mac-address.md#differences-from-presidio) |
| `CRYPTO` | [Differs](detectors/crypto.md#differences-from-presidio) |
| `DATE_TIME` | Not built |
| `GEO_COORDINATES` | Not built |
| `LOCATION` | Not built |
| `MEDICAL_LICENSE` | Not built |
| `NRP` (nationality, religion, politics) | Not built |
| `PERSON` | Not built |
| `PHONE_NUMBER` | [Differs](detectors/phone-number.md#differences-from-presidio) |
| `URL` | [Differs](detectors/url.md#differences-from-presidio) |
| `UUID` | [Differs](detectors/uuid.md#differences-from-presidio) |

## Country and medical entities

Presidio also has identifiers for the United States, the United Kingdom, Spain, Italy, Poland,
Singapore, Australia, India, Finland, Korea, Nigeria, the Philippines, Canada, Sweden, South
Africa, Thailand, Turkey and Germany, and a group of medical terms. Of these, these are built:

| Presidio entity | Status |
|---|---|
| `US_SSN` | [Differs](detectors/us-ssn.md#differences-from-presidio) |
| `IN_AADHAAR` | [Differs](detectors/in-aadhaar.md#differences-from-presidio) |
| `IT_FISCAL_CODE` | [Differs](detectors/it-fiscal-code.md#differences-from-presidio) |
| `PL_PESEL` | [Differs](detectors/pl-pesel.md#differences-from-presidio) |
| `ES_NIF` | [Differs](detectors/es-nif.md#differences-from-presidio) |
| `UK_NHS` | [Differs](detectors/uk-nhs.md#differences-from-presidio) |
| `ES_NIE` | [Differs](detectors/es-nie.md#differences-from-presidio) |
| `AU_ABN` | [Differs](detectors/au-abn.md#differences-from-presidio) |
| `AU_ACN` | [Differs](detectors/au-acn.md#differences-from-presidio) |
| `AU_TFN` | [Differs](detectors/au-tfn.md#differences-from-presidio) |
| `AU_MEDICARE` | [Differs](detectors/au-medicare.md#differences-from-presidio) |
| `FI_PERSONAL_IDENTITY_CODE` | [Differs](detectors/fi-personal-identity-code.md#differences-from-presidio) |
| `SE_PERSONNUMMER` | [Differs](detectors/se-personnummer.md#differences-from-presidio) |
| `KR_RRN` | [Differs](detectors/kr-rrn.md#differences-from-presidio) |
| `SG_NRIC_FIN` | [Differs](detectors/sg-nric-fin.md#differences-from-presidio) |
| `KR_BRN` | [Differs](detectors/kr-brn.md#differences-from-presidio) |
| `DE_VAT_ID` | [Differs](detectors/de-vat-id.md#differences-from-presidio) |
| `IT_VAT_CODE` | [Differs](detectors/it-vat-code.md#differences-from-presidio) |
| `IN_GSTIN` | [Differs](detectors/in-gstin.md#differences-from-presidio) |
