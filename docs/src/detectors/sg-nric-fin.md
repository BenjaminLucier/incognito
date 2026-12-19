# Singapore NRIC and FIN numbers

An **NRIC** is the identity card number of a Singapore citizen or permanent resident, and a
**FIN** is the number of a foreigner who lives or works there. Both are used to identify a person
to the government, banks and employers. They are reported as `SG_NRIC_FIN`.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/sg_nric_fin.rs:matches}}
```

## How it checks

It is the letter S, T, F or G, seven digits and a letter, in either case. The digits are
multiplied by 2, 7, 6, 5, 4, 3 and 2 and added, with 4 more for T and G. The sum mod 11 picks the
check letter from `JZIHGFEDCBA` for S and T, and from `XWUTRQPNMLK` for F and G. A wrong letter is
rejected.

One in eleven other numbers of this shape passes the check, so a finding is reported with a score
of 0.5, not 1.

## When it fails

FINs that start with M, issued since 2022, are missed.

```rust,ignore
{{#rustdoc_include ../../../examples/sg_nric_fin.rs:limits}}
```

## Differences from Presidio

- Presidio does not check the letter at all. It reports any letter, seven digits and a letter, at a
  score of 0.3 or 0.5 that the words "NRIC" and "FIN" raise. This crate checks the letter, so a
  number such as `T1234567Z` that Presidio reports is left alone here.
- Presidio also reports the first letters A to Z, and M. This crate wants S, T, F or G.
