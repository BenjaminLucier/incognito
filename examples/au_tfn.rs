//! What the `AuTfn` detector finds and leaves alone.

use incognito::{AuTfn, Engine, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(AuTfn::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("TFN 876 543 210"), "TFN <AU_TFN>");
    // The check is wrong.
    assert_eq!(redact("824 753 557"), "824 753 557");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Without spaces it could be any nine digits.
    assert_eq!(redact("876543210"), "876543210");
    // ANCHOR_END: limits
}
