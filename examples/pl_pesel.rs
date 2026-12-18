//! What the `PlPesel` detector finds and leaves alone.

use incognito::{Engine, PlPesel, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(PlPesel::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("PESEL 44051401458"), "PESEL <PL_PESEL>");
    // A month of 22 is February in the 2000s.
    assert_eq!(redact("00222901239"), "<PL_PESEL>");
    // The check digit is wrong.
    assert_eq!(redact("44051401459"), "44051401459");
    // 1999 was not a leap year.
    assert_eq!(redact("99022901237"), "99022901237");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Written with separators it is missed.
    assert_eq!(redact("440514 01458"), "440514 01458");
    // ANCHOR_END: limits
}
