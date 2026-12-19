# Korean business registration numbers

A **business registration number** (BRN, *saeopja deungnok beonho*) is the ten-digit number the
Korean tax office gives to a business. For a sole trader it identifies the person, as it appears on
their invoices and receipts. It is reported as `KR_BRN`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/kr_brn.rs:matches}}
```

## How it checks

It is ten digits in groups of three, two and five, split by hyphens. The first nine digits are
multiplied by 1, 3, 7, 1, 3, 7, 1, 3 and 5 and added, and the tens of the last product (the ninth
digit times 5) are added again. The last digit is what brings the sum up to a multiple of 10. A
number with more digits joined on by a hyphen is left alone.

One in ten other numbers of this shape passes the check, so a finding is reported with a score of
0.5, not 1.

## When it fails

Ten digits written together are missed, as any ten digits, such as a timestamp, could be one.

```rust,ignore
{{#rustdoc_include ../../../examples/kr_brn.rs:limits}}
```

## Differences from Presidio

- Presidio also reports ten digits written together, at a score of 0.05 that the words "사업자등록번호"
  or "BRN" raise. This crate does not look at context, and ten digits are too common to guess at.
- Presidio takes a number from inside a longer chain. This crate leaves the chain.
