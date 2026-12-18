# Australian business numbers

An **ABN** (Australian business number) is the 11-digit number that identifies a business to the
Australian government. Sole traders use one for their own work, so it can identify a person. It is
reported as `AU_ABN`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/au_abn.rs:matches}}
```

## How it checks

It is 11 digits written together, or as 2, 3, 3 and 3 split by spaces. The first digit is not 0.
Then the check from the Australian Business Register: take 1 from the first digit, multiply the
digits by 10, 1, 3, 5, 7, 9, 11, 13, 15, 17 and 19, and add them. The sum must be a multiple of
89.

## When it fails

A number written with hyphens or other splits is missed.

```rust,ignore
{{#rustdoc_include ../../../examples/au_abn.rs:limits}}
```

About one in 89 other 11-digit numbers passes the check and is redacted.

## Differences from Presidio

- Presidio scores a number with the words "ABN" nearby higher. This crate does not look at
  context, and every number that passes is reported with a score of 1.
