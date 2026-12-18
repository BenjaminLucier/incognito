//! What the `AuAcn` detector finds and leaves alone.

use incognito::{AuAcn, Engine, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(AuAcn::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("ACN 005 499 981"), "ACN <AU_ACN>");
    assert_eq!(redact("000 000 019"), "<AU_ACN>");
    // The check digit is wrong.
    assert_eq!(redact("824 753 557"), "824 753 557");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Without spaces it could be any nine digits.
    assert_eq!(redact("006249976"), "006249976");
    // ANCHOR_END: limits
}
