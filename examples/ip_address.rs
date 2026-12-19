//! What the `IpAddress` detector finds and leaves alone.

use incognito::{Engine, IpAddress, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(IpAddress::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("192.168.0.1:8080"), "<IP_ADDRESS>:8080");
    assert_eq!(redact("[2001:db8::1]:443"), "[<IP_ADDRESS>]:443");
    assert_eq!(
        redact("10.0.0.0/8 via fe80::1%eth0"),
        "<IP_ADDRESS> via <IP_ADDRESS>"
    );
    assert_eq!(redact("999.1.1.1 at 12:34:56"), "999.1.1.1 at 12:34:56");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // A four-part version number reads as an address.
    assert_eq!(redact("version 4.8.0.1"), "version <IP_ADDRESS>");
    // An IPv6 address with no digit, and the unspecified address, are left alone.
    assert_eq!(redact("dead::beef and ::"), "dead::beef and ::");
    // A word with digits before a colon is not a header label.
    assert_eq!(redact("text2001:db8::1"), "text2001:db8::1");
    // ANCHOR_END: limits
}
