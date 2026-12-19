use std::sync::LazyLock;

use regex::Regex;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

mod sha256;

use sha256::sha256;

/// Finds Bitcoin addresses: `1…` and `3…` addresses, and `bc1…` `SegWit` and Taproot addresses.
///
/// A candidate is kept only if its checksum is right, so a random string of the same shape is left
/// alone. Addresses for other coins and for test networks are not detected.
///
/// ```
/// use incognito::{Crypto, Detector, EntityType};
///
/// let text = "Pay 16Yeky6GMjeNkAiNcBY7ZhrLoMSgg1BoyZ today.";
/// let context = incognito::AnalysisContext::new(text);
/// let findings = Crypto::new().detect(&context);
/// assert_eq!(findings.len(), 1);
/// assert_eq!(findings[0].entity, EntityType::CRYPTO);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct Crypto;

impl Crypto {
    /// A detector for cryptocurrency addresses. It has no state, so this is cheap.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Detector for Crypto {
    fn name(&self) -> &'static str {
        "crypto"
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        let text = context.text();
        CANDIDATE
            .find_iter(text)
            .filter(|found| is_address(found.as_str()))
            .map(|found| {
                Finding::new(
                    EntityType::CRYPTO,
                    Span::new(found.start(), found.end()),
                    1.0,
                    self.name(),
                )
            })
            .collect()
    }
}

fn is_address(candidate: &str) -> bool {
    if candidate.as_bytes()[..3].eq_ignore_ascii_case(b"bc1") {
        is_segwit(candidate)
    } else {
        is_base58check(candidate)
    }
}

/// Where `symbol` is in `alphabet`.
fn index_in(alphabet: &[u8], symbol: u8) -> Option<u32> {
    alphabet
        .iter()
        .zip(0..)
        .find_map(|(&known, index)| (known == symbol).then_some(index))
}

const BASE58: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

/// A pay-to-public-key-hash (`1…`) or pay-to-script-hash (`3…`) address: a version byte, a 20-byte
/// hash and a 4-byte checksum, written in base 58.
fn is_base58check(candidate: &str) -> bool {
    let mut bytes = [0_u8; 25];
    for digit in candidate.bytes() {
        let Some(mut carry) = index_in(BASE58, digit) else {
            return false;
        };
        for byte in bytes.iter_mut().rev() {
            carry += u32::from(*byte) * 58;
            *byte = (carry & 0xff) as u8;
            carry >>= 8;
        }
        if carry != 0 {
            return false;
        }
    }
    let version = match candidate.as_bytes()[0] {
        b'1' => 0x00,
        _ => 0x05,
    };
    bytes[0] == version && sha256(&sha256(&bytes[..21]))[..4] == bytes[21..]
}

const BECH32: &[u8; 32] = b"qpzry9x8gf2tvdw0s3jn54khce6mua7l";

/// A `SegWit` address, version 0 (Bech32, 42 or 62 characters) or Taproot, version 1 (Bech32m, 62).
fn is_segwit(candidate: &str) -> bool {
    let lower = candidate.to_ascii_lowercase();
    if candidate != lower && candidate != candidate.to_ascii_uppercase() {
        return false;
    }
    let mut values = vec![3, 3, 0, 2, 3]; // The prefix `bc`, expanded for the checksum.
    for symbol in lower.bytes().skip(3) {
        match index_in(BECH32, symbol) {
            Some(value) => values.push(value),
            None => return false,
        }
    }
    let (expected_len, constant) = match values.get(5) {
        Some(0) => ([42, 62].as_slice(), 1),
        Some(1) => ([62].as_slice(), 0x2bc8_30a3),
        _ => return false,
    };
    expected_len.contains(&lower.len()) && bech32_polymod(&values) == constant
}

/// The Bech32 checksum of `values` (BIP 173).
fn bech32_polymod(values: &[u32]) -> u32 {
    const GENERATOR: [u32; 5] = [
        0x3b6a_57b2,
        0x2650_8e6d,
        0x1ea1_19fa,
        0x3d42_33dd,
        0x2a14_62b3,
    ];
    let mut checksum = 1_u32;
    for &value in values {
        let top = checksum >> 25;
        checksum = ((checksum & 0x01ff_ffff) << 5) ^ value;
        for (bit, generator) in GENERATOR.iter().enumerate() {
            if (top >> bit) & 1 == 1 {
                checksum ^= generator;
            }
        }
    }
    checksum
}

static CANDIDATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        // Base58: no 0, O, I or l.
        r"\b[13][1-9A-HJ-NP-Za-km-z]{25,34}\b",
        // Bech32: no 1, b, i or o after the prefix.
        r"|\b(?i:bc1)[qpzry9x8gf2tvdw0s3jn54khce6mua7lQPZRY9X8GF2TVDW0S3JN54KHCE6MUA7L]{39,59}\b",
    ))
    .expect("the Bitcoin address pattern is valid")
});
