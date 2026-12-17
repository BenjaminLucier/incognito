//! Redact a sentence with every built-in detector.

use incognito::{Engine, Strategy};

fn main() {
    // ANCHOR: redact
    let engine = Engine::new();
    let text = "Mail jane@example.com about card 4111 1111 1111 1111.";
    let cleaned = engine.redact(text, &Strategy::Replace);
    println!("{cleaned}");
    // ANCHOR_END: redact
    assert_eq!(cleaned, "Mail <EMAIL_ADDRESS> about card <CREDIT_CARD>.");
}
