# Australian tax file numbers

A **TFN** (tax file number) is the nine-digit number the Australian Taxation Office gives to each
person and business. It is used to find a person's tax records, and it is kept private by law, so
a leaked one can be used for fraud. It is reported as `AU_TFN`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/au_tfn.rs:matches}}
```

## How it checks

It is nine digits in three groups of three, split by spaces. The digits are multiplied by 1, 4, 3,
7, 5, 8, 6, 9 and 10 and added, and the sum must be a multiple of 11.

One in eleven other numbers of this shape passes the check, so a finding is reported with a score
of 0.5, not 1. An [ACN](au-acn.md) has the same shape, so a number that passes both is reported
once, as whichever came first in the engine.

## When it fails

Nine digits written together are missed, as any nine digits could be one. The older
eight-digit TFNs are missed too.

```rust,ignore
{{#rustdoc_include ../../../examples/au_tfn.rs:limits}}
```

## Differences from Presidio

- Presidio also reports nine digits written together, at a score of 0.01 that the words "TFN" raise.
  This crate does not look at context, and nine digits together are too common to guess at.
