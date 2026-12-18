# Spanish NIFs

A Spanish **NIF** (*número de identificación fiscal*) is the tax number of a person in Spain. For
citizens it is the number on their national identity card, the **DNI**, so it identifies them to
the government, banks and employers. It is reported as `ES_NIF`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/es_nif.rs:matches}}
```

## How it checks

It is seven or eight digits, an optional hyphen and a letter, in either case. The letter must be
the one the digits give: the number divided by 23, and the remainder as a position in
`TRWAGMYFPDXBNJZSQVHLCKE`. A wrong letter is rejected, which keeps out most other numbers that end
in a letter.

## When it fails

A number that starts with a letter is missed: the NIE of foreigners, and the CIF of companies.

```rust,ignore
{{#rustdoc_include ../../../examples/es_nif.rs:limits}}
```

About one in 23 other numbers of this shape has the right letter and is redacted.

## Differences from Presidio

- Presidio reports a number with a wrong letter, or an uncommon one, at a score of 0.5 that the
  words "DNI" or "NIF" raise. This crate does not look at context, so it leaves it alone.
- Presidio accepts spaces inside the number. This crate does not.
