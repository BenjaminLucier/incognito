# Email addresses

Finds addresses such as `jane.doe+alerts@example.co.uk` and reports them as `EMAIL_ADDRESS`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/email.rs:matches}}
```

## How it checks

The local part is ASCII letters, digits and `.`, `_`, `%`, `+`, `-`, starting with a letter or
digit. The domain needs a dot and ends in at least two letters or an internationalized (`xn--`)
name.

## When it fails

Addresses using other characters are missed or only partly redacted. If your text may hold them,
add your own detector.

```rust,ignore
{{#rustdoc_include ../../../examples/email.rs:limits}}
```

## Differences from Presidio

- Presidio allows more punctuation in the local part, including apostrophes, and non-ASCII
  letters.
- Presidio checks the ending against the list of public suffixes, so it rejects a made-up one.
  This crate accepts any ending of two or more letters.
