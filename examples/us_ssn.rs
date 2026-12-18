//! What the `UsSsn` detector finds and leaves alone.

use incognito::{Engine, Strategy, UsSsn};

fn main() {
    let engine = Engine::empty().with_detector(UsSsn::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("219-09-9999"), "<US_SSN>");
    assert_eq!(redact("219.09.9999"), "<US_SSN>");
    assert_eq!(redact("219 09 9999"), "<US_SSN>");
    // Area 666 is never issued.
    assert_eq!(redact("666-12-3456"), "666-12-3456");
    // A well-known sample number.
    assert_eq!(redact("123-45-6789"), "123-45-6789");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Without separators it could be any nine digits.
    assert_eq!(redact("SSN 219099999"), "SSN 219099999");
    // ANCHOR_END: limits
}
