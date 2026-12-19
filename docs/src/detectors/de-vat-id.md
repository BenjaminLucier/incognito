# German VAT IDs

A German **VAT identification number** (*Umsatzsteuer-Identifikationsnummer*, USt-IdNr.) is the
number a business in Germany uses to trade with other countries of the EU, and it is printed on
its invoices. A sole trader's number identifies the person. It is reported as `DE_VAT_ID`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/de_vat_id.rs:matches}}
```

## How it checks

It is the letters DE and nine digits, in either case, written together or in groups of three split
by spaces, dots or hyphens. The ninth digit is a check digit of the first eight by the **ISO 7064
mod 11,10** method, which is also used for the German tax ID.

## When it fails

A number without the DE is missed, as any nine digits could be one.

```rust,ignore
{{#rustdoc_include ../../../examples/de_vat_id.rs:limits}}
```

About one in ten other numbers with DE in front has the right check digit and is redacted.

## Differences from Presidio

- Presidio reports a number with a wrong check digit by default, at a score of 0.4 or 0.5 that
  words such as "USt-IdNr." and "VAT" raise, unless `strict_checksum` is on. This crate always
  checks, so examples such as `DE123456789` are left alone.
