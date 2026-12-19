# Finnish personal identity codes

A Finnish **personal identity code** (*henkilötunnus*, or *hetu*) is the 11-character number every
person registered in Finland has. It holds their date of birth and sex, and is used to identify
them to the government, banks and doctors. It is reported as `FI_PERSONAL_IDENTITY_CODE`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/fi_personal_identity_code.rs:matches}}
```

## How it checks

It is six digits for the day, month and year of birth, a sign for the century, three digits and a
check character, in either case. The sign is `+` for the 1800s, `-` or `U` to `Y` for the 1900s,
and `A` to `F` for the 2000s. The date must exist, leap years included. The check character is the
one in `0123456789ABCDEFHJKLMNPRSTUVWXY` at the position the nine digits give as a number mod 31.

## When it fails

A code with a wrong check character is missed, as is one with no break before it.

```rust,ignore
{{#rustdoc_include ../../../examples/fi_personal_identity_code.rs:limits}}
```

## Differences from Presidio

- Presidio also reports a code with no break before or after it, at a score of 0.1, and a code
  with a date that doesn't exist at a lower score. This crate wants a break, and a real date.
- Presidio raises the score with words such as "hetu". This crate does not look at context, and
  every code that passes is reported with a score of 1.
