# Australian company numbers

An **ACN** (Australian company number) is the nine-digit number given to each company registered
in Australia. A company's number is public, but one in a log or a data set can link a record to
the company, and for a one-person company to a person. It is reported as `AU_ACN`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/au_acn.rs:matches}}
```

## How it checks

It is nine digits in three groups of three, split by spaces. The last digit is a check digit: the
first eight digits are multiplied by 8, 7, down to 1 and added, and the check digit is what brings
the sum up to a multiple of 10.

One in ten other numbers of this shape passes the check, so a finding is reported with a score of
0.5, not 1. A number that is also a valid [tax file number](au-tfn.md) is reported once, as
whichever came first in the engine.

## When it fails

Nine digits written together are missed, as any nine digits could be one.

```rust,ignore
{{#rustdoc_include ../../../examples/au_acn.rs:limits}}
```

## Differences from Presidio

- Presidio also reports nine digits written together, at a score of 0.01 that the words "ACN" raise.
  This crate does not look at context, and nine digits together are too common to guess at.
