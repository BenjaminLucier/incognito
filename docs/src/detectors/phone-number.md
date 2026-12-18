# Phone numbers

A **telephone number** identifies a person or a household, and is one of the 18 kinds of
identifier HIPAA lists. It is reported as `PHONE_NUMBER`. Needs the `phone` feature, which is on by
default.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/phone_number.rs:matches}}
```

## How it checks

Telephone numbers differ by country in length, prefix and grouping, so no single pattern checks
them. This detector uses [`rlibphonenumber`](https://crates.io/crates/rlibphonenumber), a Rust
port of Google's libphonenumber, which holds the rules for every country, and its matcher for
finding numbers in text. A number is kept only if it is valid.

- A number with a `+` and its country code is found for any country.
- A number written the way it is dialled at home, with no `+`, is found only for the United
  States, the United Kingdom, Germany, France, Israel, India, Canada and Brazil. These are
  Presidio's default countries. Without them `020 7946 0958` is a string of digits.
- The score is `0.4`, not `1.0`. A number that is also a card, IBAN, SSN or IP address is reported
  as that, because the higher score wins.

## When it fails

It cannot tell a number from digits that look like one. Ten digits that form a valid number are
redacted wherever they are, an order number included. Numbers for other countries, written without
a `+`, are missed.

```rust,ignore
{{#rustdoc_include ../../../examples/phone_number.rs:limits}}
```

## The `phone` feature

The library is small without it, and this is the one heavy dependency. It brings about 70 crates
into a build, most of them used only while compiling Google's data into Rust, and it adds about
2 MB to a program. It is on by default, so the command and `cargo add incognito` have it. To leave
it out, use `default-features = false`, and add `features = ["phone"]` if you want it back.

## Differences from Presidio

- Presidio uses the Python port of the same library and the same eight countries. All 11 of its
  test cases give the same result here.
- Presidio gives every number the score `0.4` and raises it when a word such as "phone" is near.
  This crate has no context, so it stays at `0.4`.
- Presidio can be given other countries and a stricter or looser check. This crate has the eight
  countries fixed, and the check "valid".
