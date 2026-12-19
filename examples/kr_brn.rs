//! What the `KrBrn` detector finds and leaves alone.

use incognito::{Engine, KrBrn, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(KrBrn::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("BRN 104-86-56659"), "BRN <KR_BRN>");
    assert_eq!(redact("104-82-13138"), "<KR_BRN>");
    // The check digit is wrong.
    assert_eq!(redact("104-86-56658"), "104-86-56658");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Without hyphens it could be any ten digits.
    assert_eq!(redact("1048656659"), "1048656659");
    // ANCHOR_END: limits
}
