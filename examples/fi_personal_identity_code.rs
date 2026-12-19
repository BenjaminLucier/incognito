//! What the `FiPersonalIdentityCode` detector finds and leaves alone.

use incognito::{Engine, FiPersonalIdentityCode, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(FiPersonalIdentityCode::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(
        redact("Hetu 010594Y9032"),
        "Hetu <FI_PERSONAL_IDENTITY_CODE>"
    );
    assert_eq!(redact("020594X903P"), "<FI_PERSONAL_IDENTITY_CODE>");
    // The check character is wrong.
    assert_eq!(redact("010594Y9033"), "010594Y9033");
    // 31 June does not exist.
    assert_eq!(redact("310694Y9032"), "310694Y9032");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // A code stuck to the word before it is missed.
    assert_eq!(redact("code is030594W903B"), "code is030594W903B");
    // ANCHOR_END: limits
}
