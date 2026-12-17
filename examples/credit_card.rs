//! What the `CreditCard` detector finds and leaves alone.

use incognito::{CreditCard, Engine, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(CreditCard::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("4111 1111 1111 1111"), "<CREDIT_CARD>");
    assert_eq!(redact("3782-822463-10005"), "<CREDIT_CARD>");
    // A security code beside the card stays.
    assert_eq!(redact("4111 1111 1111 1111 123"), "<CREDIT_CARD> 123");
    // Fails the Luhn check.
    assert_eq!(redact("4111 1111 1111 1112"), "4111 1111 1111 1112");
    // ANCHOR_END: matches

    // ANCHOR: limits
    assert_eq!(redact("4111.1111.1111.1111"), "4111.1111.1111.1111");
    // ANCHOR_END: limits
}
