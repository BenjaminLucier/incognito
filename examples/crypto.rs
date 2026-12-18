//! What the `Crypto` detector finds and leaves alone.

use incognito::{Crypto, Engine, Strategy};

fn main() {
    let engine = Engine::empty().with_detector(Crypto::new());
    let redact = |text| engine.redact(text, &Strategy::Replace);

    // ANCHOR: matches
    assert_eq!(redact("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa"), "<CRYPTO>");
    assert_eq!(redact("3J98t1WpEZ73CNmQviecrnyiWrnqRhWNLy"), "<CRYPTO>");
    assert_eq!(
        redact("bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq"),
        "<CRYPTO>"
    );
    assert_eq!(
        redact("pay bitcoin:16Yeky6GMjeNkAiNcBY7ZhrLoMSgg1BoyZ?amount=1"),
        "pay bitcoin:<CRYPTO>?amount=1"
    );
    // One character wrong, so the checksum fails.
    assert_eq!(
        redact("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNb"),
        "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNb"
    );
    // ANCHOR_END: matches

    // ANCHOR: limits
    // An Ethereum address.
    assert_eq!(
        redact("0x52908400098527886E0F7030069857D2E4169EE7"),
        "0x52908400098527886E0F7030069857D2E4169EE7"
    );
    // ANCHOR_END: limits
}
