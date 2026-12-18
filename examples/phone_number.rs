//! What the `PhoneNumber` detector finds and leaves alone.

use incognito::{Engine, PhoneNumber, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(PhoneNumber::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("+1 415 555 0132"), "<PHONE_NUMBER>");
    assert_eq!(redact("(415) 555-0132"), "<PHONE_NUMBER>");
    assert_eq!(redact("020 7946 0958"), "<PHONE_NUMBER>");
    assert_eq!(redact("+55 11 98456 5666"), "<PHONE_NUMBER>");
    // Not a valid number anywhere.
    assert_eq!(redact("555-0132"), "555-0132");
    assert_eq!(
        redact("built 2026-12-18 at 14:03:22"),
        "built 2026-12-18 at 14:03:22"
    );
    // ANCHOR_END: matches

    // ANCHOR: limits
    // A Chinese number written the way it is dialled in China, which is not among the
    // countries looked for.
    assert_eq!(
        redact("My CN number is 13812345678"),
        "My CN number is 13812345678"
    );
    // Ten digits that happen to be a valid number are redacted.
    assert_eq!(
        redact("order 1234567890 shipped"),
        "order <PHONE_NUMBER> shipped"
    );
    // ANCHOR_END: limits
}
