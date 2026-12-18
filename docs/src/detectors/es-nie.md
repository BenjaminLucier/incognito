# Spanish NIEs

A Spanish **NIE** (*número de identidad de extranjero*) is the identity number given to foreigners
who live or work in Spain, and it does the job of the DNI for them, so it identifies a person to
the government, banks and employers. It is reported as `ES_NIE`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/es_nie.rs:matches}}
```

## How it checks

It is the letter X, Y or Z, seven digits, an optional hyphen and a letter, in either case. The
check letter works as it does for a [Spanish NIF](es-nif.md), after X, Y or Z is changed to 0, 1 or
2 and put in front of the digits: the number mod 23 is a position in `TRWAGMYFPDXBNJZSQVHLCKE`.
A wrong letter is rejected.

## When it fails

A NIE with six digits is missed. Presidio accepts them, but they are not issued any more.

```rust,ignore
{{#rustdoc_include ../../../examples/es_nie.rs:limits}}
```

About one in 23 other numbers of this shape has the right letter and is redacted.

## Differences from Presidio

- Presidio also accepts six digits, as above.
- Presidio reports a number with a wrong letter at a score of 0.5 that the words "NIE" raise. This
  crate does not look at context, so it leaves it alone.
