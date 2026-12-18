//! What the `MacAddress` detector finds and leaves alone.

use incognito::{Engine, MacAddress, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(MacAddress::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("00:1A:2B:3C:4D:5E"), "<MAC_ADDRESS>");
    assert_eq!(redact("00-1a-2b-3c-4d-5e"), "<MAC_ADDRESS>");
    assert_eq!(redact("001a.2b3c.4d5e"), "<MAC_ADDRESS>");
    // The broadcast address names no device.
    assert_eq!(redact("FF:FF:FF:FF:FF:FF"), "FF:FF:FF:FF:FF:FF");
    // Seven pairs are something else.
    assert_eq!(redact("00:1A:2B:3C:4D:5E:6F"), "00:1A:2B:3C:4D:5E:6F");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Written without separators, it is not found.
    assert_eq!(redact("001A2B3C4D5E"), "001A2B3C4D5E");
    // ANCHOR_END: limits
}
