# Swedish personal identity numbers

A Swedish **personal identity number** (*personnummer*) is the number every person registered in
Sweden has, and is used in the tax, health and banking systems. It holds the person's date of
birth, so it identifies them and reveals that. It is reported as `SE_PERSONNUMMER`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/se_personnummer.rs:matches}}
```

## How it checks

It is the date of birth as `YYMMDD` or `YYYYMMDD`, a hyphen or plus, and four digits; or twelve
digits written together, which start with 18, 19 or 20. The month and day must exist, and a day
with 60 added is accepted, as it is for the *samordningsnummer* given to people who are not
residents. The last ten digits must pass the **Luhn** check, as a payment card does.

## When it fails

Ten digits written together are missed, as any ten digits, such as a timestamp, could be one.

```rust,ignore
{{#rustdoc_include ../../../examples/se_personnummer.rs:limits}}
```

## Differences from Presidio

- Presidio also reports ten digits written together, and numbers inside a longer run of digits.
  This crate does not look at context, and ten digits are too common to guess at.
- Presidio only checks that a day is 1 to 31. This crate checks the days in the month.
