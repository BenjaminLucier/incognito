//! What the `Uuid` detector finds and leaves alone.

use incognito::{Engine, Strategy, Uuid};

fn main() {
    let engine = Engine::empty().with_detector(Uuid::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("550e8400-e29b-41d4-a716-446655440000"), "<UUID>");
    assert_eq!(redact("550E8400-E29B-41D4-A716-446655440000"), "<UUID>");
    assert_eq!(
        redact("trace-018f4f8e-9a3b-7c3d-8e9f-1a2b3c4d5e6f"),
        "trace-<UUID>"
    );
    // The nil UUID names nothing.
    assert_eq!(
        redact("00000000-0000-0000-0000-000000000000"),
        "00000000-0000-0000-0000-000000000000"
    );
    // Version 9 and variant 1 are not issued.
    assert_eq!(
        redact("550e8400-e29b-91d4-a716-446655440000"),
        "550e8400-e29b-91d4-a716-446655440000"
    );
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Without hyphens it could be any 32 hex digits.
    assert_eq!(
        redact("550e8400e29b41d4a716446655440000"),
        "550e8400e29b41d4a716446655440000"
    );
    // ANCHOR_END: limits
}
