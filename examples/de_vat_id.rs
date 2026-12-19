//! What the `DeVatId` detector finds and leaves alone.

use incognito::{DeVatId, Engine, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(DeVatId::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("USt-IdNr. DE136695976"), "USt-IdNr. <DE_VAT_ID>");
    assert_eq!(redact("DE 136 695 976"), "<DE_VAT_ID>");
    assert_eq!(redact("de136695976"), "<DE_VAT_ID>");
    // The check digit is wrong.
    assert_eq!(redact("DE136695977"), "DE136695977");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Without DE it could be any nine digits.
    assert_eq!(redact("136695976"), "136695976");
    // ANCHOR_END: limits
}
