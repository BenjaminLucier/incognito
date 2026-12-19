# Indian GSTINs

A **GSTIN** (goods and services tax identification number) is the 15-character number India gives
to each business registered for GST. It contains the holder's PAN, the tax number of a person or
company, so for a sole trader it identifies the person. It is reported as `IN_GSTIN`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/in_gstin.rs:matches}}
```

## How it checks

It is 15 letters and digits, in either case:

1. a state code from 01 to 38,
2. five letters, four digits and a letter: the holder's PAN,
3. a digit or letter for the number of the holder's registration in the state, not 0,
4. the letter Z, and
5. a check character.

The check character comes from a **mod 36** check over the first fourteen characters, the way the
Luhn check works for digits, and must match.

## When it fails

A number with the right shape and a wrong check character is missed, which includes the examples in
Presidio's tests.

```rust,ignore
{{#rustdoc_include ../../../examples/in_gstin.rs:limits}}
```

## Differences from Presidio

- Presidio does not check the last character. It reports any number of the right shape, at a score
  of 0.8 for a state from 01 to 37, and lower for others, that words such as "GSTIN" raise. This
  crate checks it, so Presidio's examples such as `27ABCDE1234F1Z5` are left alone here.
- This crate accepts state code 38, for Ladakh.
