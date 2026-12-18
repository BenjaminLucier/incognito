# URLs

A **URL** is a web address. It can name a person's profile, a private document or a service, and
it can carry a user name, a password or a token in its address and query. It is reported as `URL`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/url.rs:matches}}
```

## How it checks

It finds two shapes:

- A **scheme** of two or more characters, then `://` and a host: `https://`, `ftp://`, `ssh://`,
  `postgres://`, `s3://` and the like. The host can be a name, an IPv4 address or an IPv6 address
  in brackets, and can have a user name and password before it and a port after it. The path, query
  and fragment follow to the next space or to one of `<`, `>`, `"`, `'`, a backtick or `\`.
- `www.` and a name that ends in a top-level domain of letters, with the same port, path, query and
  fragment: `www.example.com/docs`.

The punctuation that ends a sentence is not part of the URL: `.`, `,`, `;`, `:`, `!`, `?` and `*`
at the end are left out, and so is a `)`, `]` or `}` that has no opening bracket in the URL. A URL
with brackets of its own, such as `https://en.wikipedia.org/wiki/Rust_(language)`, is kept whole.

The score is `1.0`. A URL that holds an email address, an IP address or a UUID is redacted as one
URL, because the URL is the longer finding.

## When it fails

An address with no scheme and no `www.` is missed, as in `example.com/docs`. It could equally be a
file name, and the file names `main.py`, `index.rs` and `notes.md` all look like domains to a
pattern that does not need a scheme. A URL is cut at an apostrophe, since that is how it is most
often quoted, so one with an apostrophe in its path loses the rest of the path.

```rust,ignore
{{#rustdoc_include ../../../examples/url.rs:limits}}
```

## Differences from Presidio

- Presidio also reports a name with no scheme, such as `microsoft.com`, when it ends in one of
  about 670 listed top-level domains. That list includes `py`, `rs`, `sh` and `md`, so Presidio
  reports `main.py`, `index.rs` and `setup.sh` too. This crate needs a scheme or `www.`.
- Presidio needs a known top-level domain, so it leaves `http://microsoft` and `http://localhost`
  alone. This crate reports anything after a scheme.
- This crate also reports schemes other than `http` and `https`, so a database address with a
  password in it is found.
- Presidio includes the quotes in the span when a URL is quoted. This crate leaves them out.
- Presidio gives `0.6` with a scheme and `0.5` without, raised by words such as "url" or "link"
  near it. This crate gives `1.0`.
- Presidio's pattern comes from the MIT-licensed
  [CommonRegex](https://github.com/madisonmay/CommonRegex). No code from it is used here.
