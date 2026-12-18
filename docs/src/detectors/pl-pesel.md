# Polish PESEL numbers

A **PESEL** is the 11-digit number every resident of Poland is given. It holds the person's date of
birth and sex, and it is used to identify them to the government, banks and doctors, so it is
personal data wherever it appears. It is reported as `PL_PESEL`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/pl_pesel.rs:matches}}
```

## How it checks

It is 11 digits written together. The first six are the date of birth: the year, then a month with
the century added to it (20 for the 2000s, 40 for the 2100s, 60 for the 2200s, 80 for the 1800s)
and the day. The date must exist, leap years included. The last digit is a check digit: the first
ten digits are multiplied by 1, 3, 7, 9, 1, 3, 7, 9, 1, 3 and added, and the check digit is what
brings the sum up to a multiple of 10.

## When it fails

A number written with spaces or hyphens is missed.

```rust,ignore
{{#rustdoc_include ../../../examples/pl_pesel.rs:limits}}
```

Any other 11-digit number that happens to have a real date and the right check digit is redacted,
about one in a few hundred.

## Differences from Presidio

- Presidio also reports a number with a date that doesn't exist, such as 29 February 1999, and one
  inside a longer run of digits. This crate checks that the date exists and wants the 11 digits to
  stand alone.
- Presidio reports a number with a wrong check digit at a lower score. This crate leaves it alone.
- Presidio scores a number higher with the word "PESEL" nearby. This crate does not look at
  context, and every number that passes is reported with a score of 1.
