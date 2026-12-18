# Italian fiscal codes

An Italian **fiscal code** (*codice fiscale*) is the 16-character tax code every person in Italy
has. It is worked out from a person's name, date and place of birth, so it identifies them and
reveals those details. It is reported as `IT_FISCAL_CODE`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/it_fiscal_code.rs:matches}}
```

## How it checks

It is 16 letters and digits in the fiscal code's layout: six letters, two digits for the year, a
month letter, two digits for the day, a town letter and three digits, and a check letter. The
month letter must be one of the twelve in use, the day must exist in that month (a woman's has 40
added), the town letter is A to M or Z, and the check letter must match the **weighted sum** of
the first 15 characters, taken mod 26. The letters `L M N P Q R S T U V` may stand in for digits,
as the registry issues them when two people would share a code.

## When it fails

A code with the wrong check letter is missed, even if it has the right shape.

```rust,ignore
{{#rustdoc_include ../../../examples/it_fiscal_code.rs:limits}}
```

## Differences from Presidio

- Presidio reports a code with a wrong check letter, with a low score of 0.3 that the context
  words "codice fiscale" raise. This crate does not look at context, so it leaves it alone.
- Presidio requires the six name letters to have the vowels and consonants a name would give. This
  crate accepts any six letters, and relies on the rest.
