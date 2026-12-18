//! What the `EsNie` detector finds and leaves alone.

use incognito::{Engine, EsNie, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(EsNie::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("NIE X9613851N"), "NIE <ES_NIE>");
    assert_eq!(redact("Y8063915-Z"), "<ES_NIE>");
    assert_eq!(redact("z8078221m"), "<ES_NIE>");
    // The letter is wrong.
    assert_eq!(redact("Y8063915Q"), "Y8063915Q");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Numbers issued with six digits, before 2008, are missed.
    assert_eq!(redact("X123456L"), "X123456L");
    // ANCHOR_END: limits
}
