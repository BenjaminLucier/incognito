//! What the `SePersonnummer` detector finds and leaves alone.

use incognito::{Engine, SePersonnummer, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(SePersonnummer::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("Pnr 871220-2384"), "Pnr <SE_PERSONNUMMER>");
    assert_eq!(redact("19871220-2384"), "<SE_PERSONNUMMER>");
    assert_eq!(redact("198712202384"), "<SE_PERSONNUMMER>");
    // The Luhn check is wrong.
    assert_eq!(redact("871220-2385"), "871220-2385");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Ten digits written together could be any number.
    assert_eq!(redact("8712202384"), "8712202384");
    // ANCHOR_END: limits
}
