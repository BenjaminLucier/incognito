# Payment cards

Finds payment card numbers and reports them as `CREDIT_CARD`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/credit_card.rs:matches}}
```

## How it checks

A number has 13 to 19 digits, with single spaces or hyphens allowed. It must:

- start with 3 to 6, or 2221 to 2720, or with 1 if it has 15 digits;
- not be one digit repeated;
- pass the [Luhn check](https://en.wikipedia.org/wiki/Luhn_algorithm), which catches a mistyped
  digit.

Where other numbers sit beside it, it must also be unbroken or grouped as cards are printed.

## When it fails

Other separators are not recognised. Any number that passes the checks is redacted, card or not:
about one in ten numbers with a card's prefix and length passes Luhn.

PCI DSS has rules for stored card numbers. Removing them from text is not meeting those rules.

```rust,ignore
{{#rustdoc_include ../../../examples/credit_card.rs:limits}}
```

## Differences from Presidio

- Presidio starts from a narrower set of prefixes starting with 5 (50 to 55). This crate takes
  any 5 and 6.
- Presidio takes any number starting with 1 except 13 digits. This crate takes only 15 digits, so
  that times in milliseconds are left alone.
- Presidio raises its score when words such as "card" are nearby. This crate does not look at
  context.
