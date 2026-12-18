# Cryptocurrency addresses

A **cryptocurrency address** is where a coin is sent. It is public, but it names one owner's
wallet, and everything that wallet has ever received or spent can be looked up from it. It is
reported as `CRYPTO`. This detector finds Bitcoin addresses.

## What it finds

```rust,ignore
{{#rustdoc_include ../../../examples/crypto.rs:matches}}
```

## How it checks

There are two kinds, and both end in a checksum, so a random string of the same shape is not
mistaken for one.

- **`1…` and `3…` addresses** are 26 to 35 characters of base 58, which leaves out `0`, `O`, `I` and
  `l`. They decode to 25 bytes: a version byte (`0` for a `1…` address, `5` for a `3…` address), a
  20-byte hash and a 4-byte checksum. The checksum is the first four bytes of the SHA-256 of the
  SHA-256 of the first 21 bytes.
- **`bc1…` addresses** are [Bech32](https://github.com/bitcoin/bips/blob/master/bip-0173.mediawiki)
  (version 0, 42 or 62 characters) or
  [Bech32m](https://github.com/bitcoin/bips/blob/master/bip-0350.mediawiki) (version 1, Taproot, 62
  characters). The case must be all lower or all upper, and the Bech32 checksum must be right for
  the version.

A candidate must stand alone, not inside a longer run of letters and digits. An address in a
`bitcoin:` link, after a space, or in punctuation is found.

The score is `1.0`.

## When it fails

Only Bitcoin on the main network is found. An address for another coin or for a test network
(`tb1…`, or `m…` and `n…`) is left alone, and so is an Ethereum address, which has a checksum
only if its capitals were chosen for it.

```rust,ignore
{{#rustdoc_include ../../../examples/crypto.rs:limits}}
```

## Differences from Presidio

- Presidio also finds only Bitcoin, with the same two kinds of address and the same checksums. All
  10 of its test cases give the same result here.
- Presidio takes an address from inside a longer run of letters and digits, since its pattern has no
  boundary. This crate leaves it.
- Presidio accepts a Bech32 or a Bech32m checksum on any `bc1…` address. This crate needs Bech32
  for version 0 and Bech32m for version 1, as BIP 350 says, and only those two versions.
- Presidio gives `0.5`, raised by words such as "wallet" or "bitcoin" near it. This crate gives
  `1.0` and has no context.
