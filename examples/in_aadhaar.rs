//! What the `InAadhaar` detector finds and leaves alone.

use incognito::{Engine, InAadhaar, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(InAadhaar::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("Aadhaar 312345678909"), "Aadhaar <IN_AADHAAR>");
    assert_eq!(redact("3123 4567 8909"), "<IN_AADHAAR>");
    assert_eq!(redact("3123-4567-8909"), "<IN_AADHAAR>");
    // The check digit is wrong.
    assert_eq!(redact("3123 4567 8900"), "3123 4567 8900");
    // Aadhaar numbers never start with 0 or 1.
    assert_eq!(redact("123456789012"), "123456789012");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Mixed separators are left alone.
    assert_eq!(redact("3123-4567 8909"), "3123-4567 8909");
    // ANCHOR_END: limits
}
