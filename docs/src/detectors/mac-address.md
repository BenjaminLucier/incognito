# MAC addresses

A **MAC address** identifies a network card, and so often one person's device. It is reported as
`MAC_ADDRESS`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/mac_address.rs:matches}}
```

## How it checks

It is six pairs of hex digits split by colons or by hyphens, or three groups of four split by dots
(the form Cisco equipment prints). The all-zero and all-`F` addresses are left alone, as is a match
that is part of a longer chain, such as a key fingerprint.

## When it fails

An address written without separators, or with spaces, is missed. Three dotted groups of four
digits are redacted even if they are some other number.

```rust,ignore
{{#rustdoc_include ../../../examples/mac_address.rs:limits}}
```

## Differences from Presidio

- Presidio takes six pairs from inside a longer chain. This crate leaves the whole chain.
- Presidio raises its score when words such as "ethernet" are nearby. This crate does not look at
  context.
