//! What the `EmailAddress` detector finds and leaves alone.

use incognito::{EmailAddress, Engine, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(EmailAddress::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("jane.doe+alerts@example.co.uk"), "<EMAIL_ADDRESS>");
    assert_eq!(redact("a@xn--d1acufc.xn--p1ai"), "<EMAIL_ADDRESS>");
    assert_eq!(redact("o'brien@example.com"), "<EMAIL_ADDRESS>");
    assert_eq!(redact("josé@bücher.de"), "<EMAIL_ADDRESS>");
    // Not an address: no dot in the domain.
    assert_eq!(redact("user@localhost"), "user@localhost");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // Without a space, words in another script before an address are taken as part of it.
    assert_eq!(redact("联系jane@example.com"), "<EMAIL_ADDRESS>");
    // A made-up ending is accepted.
    assert_eq!(redact("jane@example.invalidtld"), "<EMAIL_ADDRESS>");
    // ANCHOR_END: limits
}
