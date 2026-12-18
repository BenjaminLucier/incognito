# Indian Aadhaar numbers

An **Aadhaar number** is the 12-digit identity number the Indian government issues to residents,
and it is used to open accounts and prove identity, so a leaked one can be used for fraud. It is
reported as `IN_AADHAAR`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/in_aadhaar.rs:matches}}
```

## How it checks

It is 12 digits written together, or in three groups of four split by spaces, hyphens or colons,
the same one twice. The first digit is 2 to 9, the digits are not a palindrome, and the last digit
must be the **Verhoeff** check digit of the first eleven, which catches any single wrong digit and
most swapped neighbours. A number with more digits joined on by a hyphen or dot is left alone.

## When it fails

A number with the wrong check digit is missed, as is one split in another way.

```rust,ignore
{{#rustdoc_include ../../../examples/in_aadhaar.rs:limits}}
```

## Differences from Presidio

- Presidio takes mixed separators such as `3123-4567 8909`. This crate wants the same one twice.
- Presidio takes a number from inside a longer chain. This crate leaves the chain.
- Presidio reports a number with a context word such as "aadhaar" with a higher score. This crate
  does not look at context, and every number that passes is reported with a score of 1.
