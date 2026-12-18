# HIPAA Safe Harbor

The **Safe Harbor** method of de-identifying health data, in [45 CFR
164.514(b)(2)](https://www.govinfo.gov/content/pkg/CFR-2023-title45-vol2/xml/CFR-2023-title45-vol2-sec164-514.xml),
requires removing 18 kinds of identifier about a person and their relatives, employers and
household, and having no actual knowledge that what is left could identify them.

> [!WARNING]
> `incognito` does not meet Safe Harbor. Most of the identifiers are not detected. Do not treat its
> output as de-identified data.

| | Identifier | Detected |
|---|---|---|
| A | Names | No |
| B | Geographic subdivisions smaller than a state | No |
| C | Dates (except year) and ages over 89 | No |
| D | Telephone numbers | Yes, with [limits](detectors/phone-number.md#when-it-fails) |
| E | Fax numbers | No |
| F | Email addresses | Yes, with [limits](detectors/email.md#when-it-fails) |
| G | Social security numbers | Yes, with [limits](detectors/us-ssn.md#when-it-fails) |
| H | Medical record numbers | No |
| I | Health plan beneficiary numbers | No |
| J | Account numbers | Partly: payment cards, IBANs and [Bitcoin addresses](detectors/crypto.md) only |
| K | Certificate and license numbers | No |
| L | Vehicle identifiers, including license plates | No |
| M | Device identifiers and serial numbers | Partly: [MAC addresses](detectors/mac-address.md) only |
| N | Web URLs | Yes, with [limits](detectors/url.md#when-it-fails) |
| O | IP addresses | Yes, with [limits](detectors/ip-address.md#when-it-fails) |
| P | Biometric identifiers | No: not text |
| Q | Full-face photographs | No: not text |
| R | Any other unique identifying number or code | Partly: [UUIDs](detectors/uuid.md) only |
