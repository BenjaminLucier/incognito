//! What the `SgNricFin` detector finds and leaves alone.

use incognito::{Engine, SgNricFin, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(SgNricFin::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("NRIC S2740116C"), "NRIC <SG_NRIC_FIN>");
    assert_eq!(redact("F2346401L"), "<SG_NRIC_FIN>");
    assert_eq!(redact("M4332674T"), "<SG_NRIC_FIN>");
    assert_eq!(redact("s2740116c"), "<SG_NRIC_FIN>");
    // The check letter is wrong.
    assert_eq!(redact("S2740116D"), "S2740116D");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // A wrong check letter is left alone, including for an M series FIN.
    assert_eq!(redact("M4332674D"), "M4332674D");
    // ANCHOR_END: limits
}
