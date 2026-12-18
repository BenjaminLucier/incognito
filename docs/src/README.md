# Introduction

`incognito` is a Rust library and command-line tool that finds personal data in free text and
redacts it. It is for text on its way somewhere it shouldn't carry that data: agent traces, logs,
and the inputs of machine learning pipelines. It runs on your own machine, so the text isn't sent
to anyone to be checked.

It finds [email addresses, payment cards, IBANs, IP addresses, MAC addresses, US Social Security numbers, phone numbers, UUIDs, URLs and Bitcoin addresses](detectors.md).

> [!WARNING]
> `incognito` helps with one technical step: finding and removing some kinds of personal data in
> text. Using it does not make you compliant with HIPAA, GDPR, PCI DSS or any other law or
> standard. Detectors can miss things, so check the output against your own requirements. The
> [coverage pages](presidio.md) show what is and isn't detected.

[Microsoft Presidio](https://github.com/microsoft/presidio) guides what each detector should find.
`incognito` is an independent Rust implementation, not a port, and is not affiliated with
Microsoft. The API reference is on [docs.rs](https://docs.rs/incognito/latest/incognito/).

It is at an early version: names and the API may change between releases.
