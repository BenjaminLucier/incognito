//! What the `AuAbn` detector finds and leaves alone.

use incognito::{AuAbn, Engine, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(AuAbn::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("ABN 51 824 753 556"), "ABN <AU_ABN>");
    assert_eq!(redact("51824753556"), "<AU_ABN>");
    // The check is wrong.
    assert_eq!(redact("52 824 753 556"), "52 824 753 556");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Hyphens and other splits are missed.
    assert_eq!(redact("51-824-753-556"), "51-824-753-556");
    // ANCHOR_END: limits
}
