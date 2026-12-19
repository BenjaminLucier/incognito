# IP addresses

Finds IPv4 addresses such as `192.168.0.1` and IPv6 addresses such as `2001:db8::1`, and reports
them as `IP_ADDRESS`. A network prefix (`/24`) and an IPv6 zone (`%eth0`) are part of the
finding.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/ip_address.rs:matches}}
```

## How it checks

Whatever has the rough shape must parse as an address with Rust's standard library. An IPv6
address must also hold a digit, so that code such as `Add::add` is not one. A label such as
`IPv6:` or `addr:` before an IPv6 address is skipped; a word with digits such as `text2001:` is
not a label.

## When it fails

Every address is redacted, including local ones such as `127.0.0.1`.

```rust,ignore
{{#rustdoc_include ../../../examples/ip_address.rs:limits}}
```

## Differences from Presidio

- Presidio finds `::` on its own, with a low score. This crate leaves it, as it is common in code.
- In `1.2.3.4.5` Presidio redacts the first four parts. This crate leaves the whole number.
