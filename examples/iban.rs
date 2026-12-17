//! What the `Iban` detector finds and leaves alone.

use incognito::{Engine, Iban, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(Iban::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("GB82 WEST 1234 5698 7654 32"), "<IBAN_CODE>");
    assert_eq!(redact("DE89370400440532013000"), "<IBAN_CODE>");
    // One digit changed: the mod-97 check fails.
    assert_eq!(redact("DE89370400440532013001"), "DE89370400440532013001");
    // ANCHOR_END: matches

    // ANCHOR: limits
    assert_eq!(redact("gb82west12345698765432"), "gb82west12345698765432");
    // ANCHOR_END: limits
}
