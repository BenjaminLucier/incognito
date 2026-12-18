//! What the `AuMedicare` detector finds and leaves alone.

use incognito::{AuMedicare, Engine, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(AuMedicare::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("Medicare 2123 45670 1"), "Medicare <AU_MEDICARE>");
    // The check digit is wrong.
    assert_eq!(redact("2123 25870 1"), "2123 25870 1");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Without spaces it could be any ten digits.
    assert_eq!(redact("2123456701"), "2123456701");
    // ANCHOR_END: limits
}
