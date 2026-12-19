//! What the `SgNricFin` detector finds and leaves alone.

use incognito::{Engine, SgNricFin, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(SgNricFin::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("NRIC S2740116C"), "NRIC <SG_NRIC_FIN>");
    assert_eq!(redact("F2346401L"), "<SG_NRIC_FIN>");
    assert_eq!(redact("s2740116c"), "<SG_NRIC_FIN>");
    // The check letter is wrong.
    assert_eq!(redact("S2740116D"), "S2740116D");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // FINs that start with M, issued since 2022, are missed.
    assert_eq!(redact("M4332674T"), "M4332674T");
    // ANCHOR_END: limits
}
