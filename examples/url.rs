//! What the `Url` detector finds and leaves alone.

use incognito::{Engine, Strategy, Url};

fn main() {
    let engine = Engine::empty().with_detector(Url::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("https://example.com/a?b=c#d"), "<URL>");
    assert_eq!(redact("See www.example.com."), "See <URL>.");
    // Anything with a scheme, so a database password goes too.
    assert_eq!(redact("postgres://app:secret@db:5432/app"), "<URL>");
    // The punctuation around a URL stays.
    assert_eq!(redact("(see https://example.com/a)"), "(see <URL>)");
    assert_eq!(redact("\"https://example.com/\""), "\"<URL>\"");
    // ANCHOR_END: matches

    // ANCHOR: limits
    // No scheme and no `www.`: it could be a file name.
    assert_eq!(redact("example.com/docs"), "example.com/docs");
    assert_eq!(
        redact("open main.py and notes.md"),
        "open main.py and notes.md"
    );
    // ANCHOR_END: limits
}
