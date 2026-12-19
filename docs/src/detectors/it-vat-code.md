# Italian VAT codes

An Italian **VAT code** (*partita IVA*) is the 11-digit number of a business or self-employed
person in Italy, printed on invoices and websites. A freelancer's number identifies the person. It
is reported as `IT_VAT_CODE`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/it_vat_code.rs:matches}}
```

## How it checks

It is the letters IT, an optional space, and eleven digits, in either case. The digits are not all
zero, and must pass the **Luhn** check, as a payment card number does.

## When it fails

A code without the IT in front is missed, as any eleven digits, such as a phone number or a
timestamp, could be one.

```rust,ignore
{{#rustdoc_include ../../../examples/it_vat_code.rs:limits}}
```

About one in ten other numbers with IT in front passes the check and is redacted.

## Differences from Presidio

- Presidio reports eleven digits with no IT, with spaces or underscores between any of them, at a
  score of 0.1 that the words "partita iva" raise. This crate does not look at context, and eleven
  digits are too common to guess at.
