# Korean resident registration numbers

A **resident registration number** (RRN) is the 13-digit number every South Korean citizen has. It
holds their date of birth and sex, and is used to identify them to the government, banks and
online services, so a leaked one can be used for fraud. It is reported as `KR_RRN`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/kr_rrn.rs:matches}}
```

## How it checks

It is six digits for the date of birth, an optional hyphen and seven digits. The first of the
seven is 1 to 4, for the century and sex, and the next two are a region from 00 to 95. The date
must exist, leap years included. The last digit is a check digit: the first twelve digits are
multiplied by 2, 3, 4, 5, 6, 7, 8, 9, 2, 3, 4 and 5 and added, and the check digit is 11 less the
sum mod 11, taken mod 10.

## When it fails

Numbers issued after October 2020 are missed: they are random, with no check digit.

```rust,ignore
{{#rustdoc_include ../../../examples/kr_rrn.rs:limits}}
```

## Differences from Presidio

- Presidio also reports a number with the right shape and a wrong check digit, at a score of 0.5
  that the words "RRN" raise. That is how it catches numbers issued after 2020. This crate does
  not look at context, so it leaves them alone.
- Presidio checks that the day is 1 to 31. This crate checks the days in the month.
