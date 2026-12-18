//! What the `ItFiscalCode` detector finds and leaves alone.

use incognito::{Engine, ItFiscalCode, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(ItFiscalCode::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(
        redact("Codice fiscale RSSMRA85T10A562S"),
        "Codice fiscale <IT_FISCAL_CODE>"
    );
    // A woman's day of birth has 40 added.
    assert_eq!(redact("RSSMRA85T50A562W"), "<IT_FISCAL_CODE>");
    // Lower case is read too.
    assert_eq!(redact("rssmra85t10a562s"), "<IT_FISCAL_CODE>");
    // The check letter is wrong.
    assert_eq!(redact("RSSMRA85T10A562X"), "RSSMRA85T10A562X");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // A code with the wrong check letter is left alone, even if it is the right shape.
    assert_eq!(redact("AAAAAA00B11C333N"), "AAAAAA00B11C333N");
    // ANCHOR_END: limits
}
