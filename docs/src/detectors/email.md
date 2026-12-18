# Email addresses

Finds addresses such as `jane.doe+alerts@example.co.uk` and reports them as `EMAIL_ADDRESS`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/email.rs:matches}}
```

## How it checks

The part before the `@` starts with a letter, digit or `_` and may also hold `. _ % + - ' ’ ! # $ &
* ~`. Letters may be in any script. The domain needs a dot and ends in at least two letters or an
internationalized (`xn--`) name.

## When it fails

Quoted local parts, such as `"jane doe"@example.com`, are not found whole. The other characters
that the standard allows, `= / ? ^ { | }` and the backtick, end the address.

```rust,ignore
{{#rustdoc_include ../../../examples/email.rs:limits}}
```

## Differences from Presidio

- Presidio also allows `= / ? ^ { | }` and a backtick before the `@`, and a quote mark first. This
  crate does not, so that the `email=` of `email=jane@example.com` and the quotes around an address
  stay in the text.
- This crate also allows the typographic apostrophe `’`.
- Presidio checks the ending against the list of public suffixes, so it rejects a made-up one.
  This crate accepts any ending of two or more letters.
