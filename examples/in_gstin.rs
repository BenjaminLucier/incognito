//! What the `InGstin` detector finds and leaves alone.

use incognito::{Engine, InGstin, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(InGstin::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("GSTIN 27AAPFU0939F1ZV"), "GSTIN <IN_GSTIN>");
    assert_eq!(redact("24aaacc1206d1zm"), "<IN_GSTIN>");
    // The check character is wrong.
    assert_eq!(redact("27AAPFU0939F1ZW"), "27AAPFU0939F1ZW");
    // There is no state 00.
    assert_eq!(redact("00AAPFU0939F1ZV"), "00AAPFU0939F1ZV");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Presidio's examples have the right shape, but not the right check character.
    assert_eq!(redact("27ABCDE1234F1Z5"), "27ABCDE1234F1Z5");
    // ANCHOR_END: limits
}
