# Australian Medicare numbers

A **Medicare number** is the number on an Australian's Medicare card, which pays for their health
care. It links a person to their health records and claims, so it is health data wherever it
appears. It is reported as `AU_MEDICARE`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/au_medicare.rs:matches}}
```

## How it checks

It is ten digits split as four, five and one by spaces. The first digit is 2 to 6, and the last is
the number of the card in the family, 1 to 9. The ninth is a check digit: the first eight digits
are multiplied by 1, 3, 7, 9, 1, 3, 7 and 9 and added, and the check digit is the last digit of the
sum.

One in ten other numbers of this shape passes the check, so a finding is reported with a score of
0.5, not 1.

## When it fails

Ten digits written together are missed, as any ten digits, such as a timestamp, could be one. So
is a number with the eleventh digit that some cards print, which is the person's place in the
family.

```rust,ignore
{{#rustdoc_include ../../../examples/au_medicare.rs:limits}}
```

## Differences from Presidio

- Presidio also reports ten digits written together, at a score of 0.01 that the word "Medicare"
  raises. This crate does not look at context, and ten digits together are too common to guess at.
- Presidio accepts a card number of 0. This crate wants 1 to 9.
