# IBANs

An **IBAN** (International Bank Account Number) writes a bank account in one format across
countries: a country code, two check digits and the domestic account details. It is used in Europe
and parts of the Middle East and elsewhere, not in the United States, Canada or Australia. It is
reported as `IBAN_CODE`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/iban.rs:matches}}
```

## How it checks

The country must be in the IBAN registry and the length must be that country's. The number is
written unbroken or in groups of four, split by spaces or by hyphens. Then the **mod 97** check:
move the first four characters to the end, read each letter as a number (A is 10, Z is 35) and
divide by 97. The remainder must be 1.

## When it fails

Lower-case IBANs are missed.

```rust,ignore
{{#rustdoc_include ../../../examples/iban.rs:limits}}
```

## Differences from Presidio

- Presidio also checks where each country's IBAN has letters and where digits. This crate checks
  only the length and mod 97.
- Presidio accepts uneven or mixed separators.
