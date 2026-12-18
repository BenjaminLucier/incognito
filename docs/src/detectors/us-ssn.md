# US Social Security numbers

A **Social Security number** (SSN) identifies a person to the US government, and is widely used to
prove identity, so a leaked one can be used for fraud. It is reported as `US_SSN`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/us_ssn.rs:matches}}
```

## How it checks

It is three, two and four digits split by hyphens, dots or spaces, the same one twice. An SSN has
no check digit, so the rest is ruling out numbers that are never issued (area `000` or `666`, a
group or serial of zeros, one digit repeated) and three sample numbers that are widely printed. A
number with more digits joined on by a hyphen or dot is left alone.

## When it fails

Nine digits written together are missed. Any other number with this shape is redacted.

```rust,ignore
{{#rustdoc_include ../../../examples/us_ssn.rs:limits}}
```

## Differences from Presidio

- Presidio also reports nine digits together, and the splits `12345-6789` and `123-456789`, with
  very low confidence that words such as "ssn" raise. This crate does not look at context, so it
  leaves them alone.
- Presidio takes a number from inside a longer chain. This crate leaves the chain.
