//! What the `EmailAddress` detector finds and leaves alone.

use incognito::{EmailAddress, Engine, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(EmailAddress::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("jane.doe+alerts@example.co.uk"), "<EMAIL_ADDRESS>");
    assert_eq!(redact("a@xn--d1acufc.xn--p1ai"), "<EMAIL_ADDRESS>");
    // Not an address: no dot in the domain.
    assert_eq!(redact("user@localhost"), "user@localhost");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Only part of a local part with an apostrophe is found.
    assert_eq!(redact("o'brien@example.com"), "o'<EMAIL_ADDRESS>");
    // Non-ASCII addresses and domains are missed.
    assert_eq!(redact("josé@example.com"), "josé@example.com");
    assert_eq!(redact("jane@bücher.de"), "jane@bücher.de");
    // ANCHOR_END: limits
}
