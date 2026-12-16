//! Redaction: the strategies, and preserving the text around findings.

use incognito::{Engine, EntityType, Finding, Span, Strategy};

#[test]
fn replace_uses_the_entity_type_as_a_placeholder() {
    let engine = Engine::new();
    let text = "Contact jane@example.com about 4111 1111 1111 1111.";
    assert_eq!(
        engine.redact(text, &Strategy::Replace),
        "Contact <EMAIL_ADDRESS> about <CREDIT_CARD>."
    );
}

#[test]
fn redact_removes_the_data() {
    let engine = Engine::new();
    let text = "Contact jane@example.com about 4111 1111 1111 1111.";
    assert_eq!(engine.redact(text, &Strategy::Redact), "Contact  about .");
}

#[test]
fn text_without_findings_is_unchanged() {
    let engine = Engine::new();
    let text = "Nothing to see here — naïve.";
    assert_eq!(engine.redact(text, &Strategy::Replace), text);
    assert_eq!(engine.redact(text, &Strategy::Redact), text);
}

#[test]
fn text_around_and_between_findings_is_preserved() {
    let engine = Engine::new();
    let text = "日本語 jane@example.com — ok; 4111-1111-1111-1111 終わり";
    assert_eq!(
        engine.redact(text, &Strategy::Replace),
        "日本語 <EMAIL_ADDRESS> — ok; <CREDIT_CARD> 終わり"
    );
}

#[test]
fn replace_is_the_default_strategy() {
    assert_eq!(Strategy::default(), Strategy::Replace);
}

#[test]
fn the_open_redact_function_handles_any_order() {
    let text = "one jane@example.com two bob@example.com three";
    let jane = Finding::new(EntityType::EMAIL_ADDRESS, Span::new(4, 20), 1.0, "test");
    let bob = Finding::new(EntityType::EMAIL_ADDRESS, Span::new(25, 40), 1.0, "test");
    assert_eq!(
        incognito::redact(text, &[bob, jane], &Strategy::Replace),
        "one <EMAIL_ADDRESS> two <EMAIL_ADDRESS> three"
    );
}

#[test]
fn the_open_redact_function_resolves_overlaps_and_drops_invalid_spans() {
    let text = "0123456789";
    let low = Finding::new(EntityType::new("LOW"), Span::new(0, 8), 0.5, "test");
    let high = Finding::new(EntityType::new("HIGH"), Span::new(4, 6), 0.9, "test");
    let invalid = Finding::new(EntityType::new("BAD"), Span::new(8, 99), 1.0, "test");
    let result = incognito::redact(text, &[low, invalid, high], &Strategy::Replace);
    assert_eq!(result, "0123<HIGH>6789");
}
