# UUIDs

A **UUID** (universally unique identifier) is a 128-bit label that software gives to a record, a
user, a session or a request, written as 32 hex digits in five groups. It is not personal data by
itself, but in a log or an agent trace it points at one person's account or session, and the same
one appears wherever that record is used. It is reported as `UUID`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/uuid.rs:matches}}
```

## How it checks

It is eight, four, four, four and twelve hex digits split by hyphens, in either case. Two digits
are then checked, as [RFC 4122](https://datatracker.ietf.org/doc/html/rfc4122) and [RFC
9562](https://datatracker.ietf.org/doc/html/rfc9562) define them:

- the first digit of the third group is the **version**, 1 to 8;
- the first digit of the fourth group is the **variant**, 8, 9, a or b.

This leaves out the nil UUID (all zeros), which names nothing, and hex strings in the same shape
that nothing issued. A UUID that has another group of 4, 8 or 12 hex digits joined to it by a
hyphen is part of a longer identifier and is left alone. A UUID after a prefix such as `trace-` is
found.

The score is `0.5`, as in Presidio, since a UUID names a record rather than a person.

## When it fails

The 32 digits written without hyphens are missed, because they could be any hex string, such as a
hash. Every well-formed UUID is redacted, including ones in documentation and tests, since a
detector cannot tell a real one from an example.

```rust,ignore
{{#rustdoc_include ../../../examples/uuid.rs:limits}}
```

## Differences from Presidio

- Presidio uses the same pattern, version and variant check, nil exclusion and score. All 19 of its
  test cases give the same result here.
- Presidio raises the score when a word such as "uuid" or "guid" is near. This crate has no
  context, so it stays at `0.5`.
- Presidio takes a UUID from inside a longer chain of hex groups. This crate leaves the chain.
