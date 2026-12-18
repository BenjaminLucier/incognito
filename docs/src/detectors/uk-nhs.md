# UK NHS numbers

An **NHS number** is the 10-digit number the National Health Service gives to each patient in
England, Wales and the Isle of Man. It links a person to their health records, so it is health
data wherever it appears. It is reported as `UK_NHS`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/uk_nhs.rs:matches}}
```

## How it checks

It is ten digits in groups of three, three and four, split by spaces or by hyphens, the same one
twice. The last digit is a check digit: the first nine digits are multiplied by 10, 9, down to 2
and added, and the check digit is what brings the sum up to a multiple of 11. A number with more
digits joined on by a hyphen or dot is left alone.

One in eleven other numbers of this shape passes the check, so a finding is reported with a score
of 0.5, not 1. A US-style telephone number is one of those, and where both detectors find it, the
NHS number is reported.

## When it fails

Ten digits written together are missed, as any ten digits, such as a timestamp, could be one.

```rust,ignore
{{#rustdoc_include ../../../examples/uk_nhs.rs:limits}}
```

## Differences from Presidio

- Presidio also reports ten digits written together, and mixed separators, as `0032698674`. This
  crate does not look at context, and ten digits together are too common to guess at.
- Presidio takes a number from inside a longer chain. This crate leaves the chain.
- Presidio raises the score with words such as "NHS". This crate does not look at context.
