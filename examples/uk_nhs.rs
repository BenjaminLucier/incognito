//! What the `UkNhs` detector finds and leaves alone.

use incognito::{Engine, Strategy, UkNhs};

fn main() {
    let engine = Engine::empty().with_detector(UkNhs::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("NHS number 943 476 5919"), "NHS number <UK_NHS>");
    assert_eq!(redact("401-023-2137"), "<UK_NHS>");
    // The check digit is wrong.
    assert_eq!(redact("401-023-2138"), "401-023-2138");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Without separators it could be any ten digits.
    assert_eq!(redact("9434765919"), "9434765919");
    // ANCHOR_END: limits
}
