//! What the `EsNif` detector finds and leaves alone.

use incognito::{Engine, EsNif, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(EsNif::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("DNI 12345678Z"), "DNI <ES_NIF>");
    assert_eq!(redact("55555555-K"), "<ES_NIF>");
    assert_eq!(redact("12345678z"), "<ES_NIF>");
    // The letter is wrong.
    assert_eq!(redact("12345678A"), "12345678A");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Company numbers (CIF) and foreigners' numbers (NIE) start with a letter.
    assert_eq!(redact("X1234567L"), "X1234567L");
    // ANCHOR_END: limits
}
