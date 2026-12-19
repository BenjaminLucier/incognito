//! What the `KrRrn` detector finds and leaves alone.

use incognito::{Engine, KrRrn, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(KrRrn::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("RRN 960121-1021413"), "RRN <KR_RRN>");
    assert_eq!(redact("9601211021413"), "<KR_RRN>");
    // The check digit is wrong.
    assert_eq!(redact("960121-1234567"), "960121-1234567");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Numbers issued after October 2020 have no check digit, so they can't be told apart.
    assert_eq!(redact("200101-3123456"), "200101-3123456");
    // ANCHOR_END: limits
}
