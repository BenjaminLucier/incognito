//! What the `ItVatCode` detector finds and leaves alone.

use incognito::{Engine, ItVatCode, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(ItVatCode::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("P.IVA IT01333550323"), "P.IVA <IT_VAT_CODE>");
    assert_eq!(redact("IT 01333550323"), "<IT_VAT_CODE>");
    // The check digit is wrong.
    assert_eq!(redact("IT01333550324"), "IT01333550324");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Without IT it could be any eleven digits.
    assert_eq!(redact("01333550323"), "01333550323");
    // ANCHOR_END: limits
}
