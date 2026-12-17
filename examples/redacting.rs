//! The two strategies, and working with the findings yourself.

use incognito::{Engine, EntityType, Strategy, redact};

fn main() {
    let engine = Engine::new();
    let text = "From 10.0.0.1: write to jane@example.com";

    // ANCHOR: strategies
    let replaced = engine.redact(text, &Strategy::Replace);
    assert_eq!(replaced, "From <IP_ADDRESS>: write to <EMAIL_ADDRESS>");

    let removed = engine.redact(text, &Strategy::Redact);
    assert_eq!(removed, "From : write to ");
    // ANCHOR_END: strategies

    // ANCHOR: findings
    let mut findings = engine.detect(text);
    for finding in &findings {
        println!("{} {:?}", finding.entity, finding.span.text(text));
    }
    // Keep IP addresses and redact the rest.
    findings.retain(|finding| finding.entity != EntityType::IP_ADDRESS);
    let cleaned = redact(text, &findings, &Strategy::Replace);
    assert_eq!(cleaned, "From 10.0.0.1: write to <EMAIL_ADDRESS>");
    // ANCHOR_END: findings
}
