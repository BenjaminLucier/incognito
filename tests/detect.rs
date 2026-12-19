//! Detection: what the built-in detectors find, and how the engine resolves findings.

use incognito::{
    AnalysisContext, AuAbn, AuAcn, AuMedicare, AuTfn, CreditCard, Crypto, DeVatId, Detector,
    EmailAddress, EntityType, EsNie, EsNif, FiPersonalIdentityCode, Finding, Iban, InAadhaar,
    InGstin, IpAddress, ItFiscalCode, ItVatCode, KrBrn, KrRrn, MacAddress, PlPesel, SePersonnummer,
    SgNricFin, UkNhs, Url, UsSsn, Uuid,
};

#[test]
fn finds_bitcoin_addresses_whose_checksum_is_right() {
    let valid = [
        "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa",
        // Many leading ones: the version byte and a hash of zeros.
        "1111111111111111111114oLvT2",
        "16Yeky6GMjeNkAiNcBY7ZhrLoMSgg1BoyZ",
        "3J98t1WpEZ73CNmQviecrnyiWrnqRhWNLy",
        "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq",
        "BC1QW508D6QEJXTDG4Y5R3ZARVARY0C5XW7KV8F3T4",
        "bc1qrp33g0q5c5txsp9arysrx4k6zdkfs4nce4xj0gdcccefvpysxf3qccfmv3",
        "bc1p5d7rjq7g6rdk2yhzks9smlaqtedr4dekq08ge8ztwac72sfr9rusxg3297",
        "bc1p0xlxvlhemja6c4dqv22uapctqupfhlxm9h8z3k2e72q4k9hcz7vqzk5jj0",
    ];
    for address in valid {
        let text = format!("Send to {address}, then bitcoin:{address}?amount=1.");
        let findings = detect(&Crypto::new(), &text);
        let found: Vec<_> = findings.iter().map(|f| f.span.text(&text)).collect();
        assert_eq!(found, [address, address], "{address}");
        assert_eq!(findings[0].entity, EntityType::CRYPTO);
        assert_eq!(findings[0].score, 1.0);
    }
}

#[test]
fn leaves_strings_that_only_look_like_bitcoin_addresses() {
    for text in [
        // The last character is changed, or one is added.
        "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNb",
        "16Yeky6GMjeNkAiNcBY7ZhrLoMSgg1BoyZ2",
        // A different network's version byte.
        "mipcBbFg9gMiCh81Kj8tqqdgoZub1ZJRfn",
        // Mixed case, a wrong checksum, a Bech32m checksum on a version 0 address.
        "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdQ",
        "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdp",
        "bc1p0xlxvlhemja6c4dqv22uapctqupfhlxm9h8z3k2e72q4k9hcz7vqh2y7hd",
        // A test network.
        "tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx",
        // Other things that are long and made of letters and digits.
        "8f953371d3e85eddb89b05ed6b9e680791055315c73e1025ab5dba7bb2aee189",
        "x1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa",
    ] {
        assert_eq!(detect(&Crypto::new(), text), [], "{text}");
    }
}

#[test]
fn finds_urls_and_leaves_their_surroundings() {
    let cases = [
        (
            "Go to https://example.com/a?b=c#d now",
            "https://example.com/a?b=c#d",
        ),
        ("Go to HTTP://EXAMPLE.COM now.", "HTTP://EXAMPLE.COM"),
        ("see https://example.com/docs.", "https://example.com/docs"),
        ("(see https://example.com/a)", "https://example.com/a"),
        (
            "[a](https://example.com/a_(b))",
            "https://example.com/a_(b)",
        ),
        ("\"https://example.com/\"", "https://example.com/"),
        ("'https://example.com/x'", "https://example.com/x"),
        ("<https://example.com/x>", "https://example.com/x"),
        ("https://example.com, then", "https://example.com"),
        ("https://example.com:8080/x", "https://example.com:8080/x"),
        ("http://localhost:3000/", "http://localhost:3000/"),
        ("http://[::1]:80/x", "http://[::1]:80/x"),
        ("http://10.0.0.1/x", "http://10.0.0.1/x"),
        (
            "postgres://app:s3cret@db:5432/app",
            "postgres://app:s3cret@db:5432/app",
        ),
        (
            "https://bücher.example/straße",
            "https://bücher.example/straße",
        ),
        (
            "ssh://git@github.com/a/b.git",
            "ssh://git@github.com/a/b.git",
        ),
        ("see www.example.com/x?y=1.", "www.example.com/x?y=1"),
        ("see www2.example.co.uk", "www2.example.co.uk"),
        (
            "https://example.com/?e=jane@example.com",
            "https://example.com/?e=jane@example.com",
        ),
    ];
    for (text, expected) in cases {
        let findings = detect(&Url::new(), text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), expected, "{text}");
        assert_eq!(findings[0].entity, EntityType::URL);
        assert_eq!(findings[0].score, 1.0);
    }
}

#[test]
fn leaves_what_only_looks_like_a_url() {
    for text in [
        "main.py and notes.md and setup.sh",
        "example.com/docs",
        "microsoft.com",
        "www.microsoft",
        "http://",
        "see http://.",
        "std::fmt::Display",
        "a://b",
        "mailto:jane@example.com",
        "10:30 a.m. at 5.5.5",
    ] {
        assert_eq!(detect(&Url::new(), text), [], "{text}");
    }
}

#[test]
fn a_url_that_holds_other_data_is_redacted_whole() {
    let engine = incognito::Engine::new();
    for text in [
        "https://example.com/?e=jane@example.com",
        "http://10.0.0.1/admin",
        "https://example.com/u/550e8400-e29b-41d4-a716-446655440000",
        "https://user:pw@example.com/x",
    ] {
        let findings = engine.detect(text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].entity, EntityType::URL, "{text}");
        assert_eq!(findings[0].span.text(text), text, "{text}");
    }
}

#[test]
fn finds_uuids_with_their_spans_and_leaves_other_hex_alone() {
    let text =
        "ids 550E8400-E29B-41D4-A716-446655440000, trace-018f4f8e-9a3b-7c3d-8e9f-1a2b3c4d5e6f.";
    let findings = detect(&Uuid::new(), text);
    let found: Vec<_> = findings.iter().map(|f| f.span.text(text)).collect();
    assert_eq!(
        found,
        [
            "550E8400-E29B-41D4-A716-446655440000",
            "018f4f8e-9a3b-7c3d-8e9f-1a2b3c4d5e6f"
        ]
    );
    assert_eq!(findings[0].entity, EntityType::UUID);
    assert_eq!(findings[0].score, 0.5);
    for text in [
        "00000000-0000-0000-0000-000000000000",
        "550e8400-e29b-01d4-a716-446655440000",
        "550e8400-e29b-91d4-a716-446655440000",
        "550e8400-e29b-41d4-1716-446655440000",
        "550e8400-e29b-41d4-a716",
        "550e8400e29b41d4a716446655440000",
        "zzzzzzzz-zzzz-zzzz-zzzz-zzzzzzzzzzzz",
        // Longer chains of hex groups.
        "550e8400-e29b-41d4-a716-446655440000-1234",
        "deadbeef-550e8400-e29b-41d4-a716-446655440000",
    ] {
        assert_eq!(detect(&Uuid::new(), text), [], "{text}");
    }
}

#[cfg(feature = "phone")]
#[test]
fn finds_telephone_numbers_with_their_spans() {
    let text = "Call (415) 555-0132 or +44 20 7946 0958; é 020 7946 0958.";
    let findings = detect(&incognito::PhoneNumber::new(), text);
    let found: Vec<_> = findings.iter().map(|f| f.span.text(text)).collect();
    assert_eq!(
        found,
        ["(415) 555-0132", "+44 20 7946 0958", "020 7946 0958"]
    );
    assert_eq!(findings[0].entity, EntityType::PHONE_NUMBER);
    assert_eq!(findings[0].detector, "phone_number");
    assert!(findings[0].score < 1.0);
}

#[cfg(feature = "phone")]
#[test]
fn leaves_other_numbers_alone_and_lets_other_detectors_win() {
    let engine = incognito::Engine::new();
    for text in [
        "built 2026-12-18 at 14:03:22",
        "timestamp 1766102400000",
        "version 4.8.0-rc1 released",
        "id 20261218143022",
        "total 1,234,567.89 USD",
    ] {
        assert_eq!(engine.detect(text), [], "{text}");
    }
    // Other detectors score higher where a number is also one of theirs.
    for (text, entity) in [
        ("4111 1111 1111 1111", EntityType::CREDIT_CARD),
        ("219-09-9999", EntityType::US_SSN),
        ("10.0.0.1", EntityType::IP_ADDRESS),
        ("GB82 WEST 1234 5698 7654 32", EntityType::IBAN_CODE),
    ] {
        let findings = engine.detect(text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].entity, entity, "{text}");
    }
}

#[test]
fn finds_an_email_address_with_its_span() {
    let text = "Write to jane.doe+alerts@example.co.uk or jane@example.com.";
    let findings = detect(&EmailAddress::new(), text);
    assert_eq!(findings.len(), 2);
    assert_eq!(findings[0].span.text(text), "jane.doe+alerts@example.co.uk");
    assert_eq!(findings[1].span.text(text), "jane@example.com");
    assert_eq!(findings[0].entity, EntityType::EMAIL_ADDRESS);
    assert_eq!(findings[0].detector, "email_address");
    assert_eq!(findings[0].score, 1.0);
}

#[test]
fn finds_the_whole_of_an_internationalized_domain() {
    let text = "a@xn--d1acufc.xn--p1ai";
    let findings = detect(&EmailAddress::new(), text);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].span.text(text), text);
}

#[test]
fn finds_the_whole_of_an_address_with_other_characters() {
    for address in [
        "o'brien@example.com",
        "o’brien@example.com",
        "josé@example.com",
        "jose\u{301}@example.com", // the accent as a separate character
        "jane@bücher.de",
        "иван@почта.рф",
        "_jane@example.com",
        "a!b#c$d&e*f~g@example.com",
    ] {
        let text = format!("to {address}, thanks");
        assert_eq!(found(&EmailAddress::new(), &text), [address]);
    }
}

#[test]
fn leaves_the_text_around_an_address() {
    for text in [
        "email=jane@example.com",
        "'jane@example.com'",
        "**jane@example.com**",
        "<jane@example.com>",
        "/to/jane@example.com?x=1",
        "jane@example.com谢谢",
    ] {
        assert_eq!(
            found(&EmailAddress::new(), text),
            ["jane@example.com"],
            "{text}"
        );
    }
}

#[test]
fn does_not_find_things_that_are_not_email_addresses() {
    let text = "not-an-email@ @example.com user@localhost a@b.c @example.co.uk";
    assert_eq!(detect(&EmailAddress::new(), text), Vec::<Finding>::new());
}

#[test]
fn finds_a_card_number_formatted_with_spaces_or_hyphens() {
    for card in [
        "4111 1111 1111 1111",
        "4111-1111-1111-1111",
        "378282246310005",
        "4111 11111111 1111",
    ] {
        let text = format!("Card {card}.");
        let findings = detect(&CreditCard::new(), &text);
        assert_eq!(findings.len(), 1, "{card}");
        assert_eq!(findings[0].span.text(&text), card);
        assert_eq!(findings[0].entity, EntityType::CREDIT_CARD);
        assert_eq!(findings[0].detector, "credit_card");
    }
}

#[test]
fn finds_card_numbers_next_to_other_numbers() {
    let text = "4012888888881881 4012-8888-8888-1881 4012 8888 8888 1881";
    assert_eq!(detect(&CreditCard::new(), text).len(), 3);
    for (text, card) in [
        ("4111 1111 1111 1111 123", "4111 1111 1111 1111"),
        ("12 4111 1111 1111 1111", "4111 1111 1111 1111"),
        ("3782 822463 10005 04", "3782 822463 10005"),
        ("UATP 122000000000003", "122000000000003"),
        ("2221000000000009", "2221000000000009"),
    ] {
        let findings = detect(&CreditCard::new(), text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), card);
    }
}

#[test]
fn does_not_find_numbers_that_fail_the_card_checks() {
    for text in [
        "4111 1111 1111 1112",            // bad Luhn
        "4111 1111 1111",                 // too short
        "0000 0000 0000 0000",            // not a real prefix, one digit repeated
        "order 1234 5678 9012 3456 7890", // 20 digits
        "2220000000000000",               // below the Mastercard 2-series
        "2721000000000004",               // above it
    ] {
        let findings = detect(&CreditCard::new(), text);
        assert_eq!(findings, Vec::<Finding>::new(), "{text}");
    }
}

#[test]
fn does_not_find_a_card_number_inside_a_word() {
    assert_eq!(
        detect(&CreditCard::new(), "x4111111111111111"),
        Vec::<Finding>::new()
    );
    assert_eq!(
        detect(&CreditCard::new(), "4111111111111111x"),
        Vec::<Finding>::new()
    );
}

fn detect(detector: &impl Detector, text: &str) -> Vec<Finding> {
    let context = AnalysisContext::new(text);
    detector.detect(&context)
}

fn found<'a>(detector: &impl Detector, text: &'a str) -> Vec<&'a str> {
    let context = AnalysisContext::new(text);
    detector
        .detect(&context)
        .iter()
        .map(|finding| finding.span.text(text))
        .collect()
}

#[test]
fn finds_ibans_compact_or_grouped() {
    for iban in [
        "GB82 WEST 1234 5698 7654 32",
        "DE89370400440532013000",
        "NO93 8601 1117 947",
        "BE68 5390 0754 7034",
        "AL47-2121-1009-0000-0002-3569-8741",
        "FR14 2004 1010 0505 0001 3M02 606",
    ] {
        let text = format!("Pay {iban} BIC ABCD, ref 12.");
        assert_eq!(found(&Iban::new(), &text), [iban]);
    }
}

#[test]
fn does_not_find_things_that_are_not_ibans() {
    for text in [
        "GB82 WEST 1234 5698 7654 33",  // fails mod 97
        "GB82 WEST 1234 5698 7654",     // too short for GB
        "GB82 WEST 1234 5698 7654 321", // too long for GB
        "ZZ82WEST12345698765432",       // no such country
        "gb82west12345698765432",       // lower case
        "GB82 WEST1234 5698 7654 32",   // uneven groups
        "GB82 WEST-1234 5698 7654 32",  // mixed separators
        "XGB82WEST12345698765432",      // inside a word
    ] {
        assert_eq!(found(&Iban::new(), text), Vec::<&str>::new(), "{text}");
    }
}

#[test]
fn finds_ip_addresses_without_the_punctuation_around_them() {
    for (text, address) in [
        ("from 192.168.0.1.", "192.168.0.1"),
        ("10.0.0.1:8080", "10.0.0.1"),
        ("ip=203.0.113.7, ok", "203.0.113.7"),
        ("[2001:db8::1]:443", "2001:db8::1"),
        ("peer fe80::1: refused", "fe80::1"),
        ("to ::1.", "::1"),
        ("net fe80:: up", "fe80::"),
        ("Received: IPv6:2001:db8::25 ok", "2001:db8::25"),
        ("addr:fe80::1", "fe80::1"),
        ("foo2001:db8::10.0.0.1", "10.0.0.1"),
        ("net 10.0.0.0/8.", "10.0.0.0/8"),
        ("net 2001:db8::/32 up", "2001:db8::/32"),
        ("via fe80::1%eth0/64", "fe80::1%eth0/64"),
        ("::ffff:192.168.1.0/96", "::ffff:192.168.1.0/96"),
        ("bad 10.0.0.0/123", "10.0.0.0"),
        ("at ::ffff:192.0.2.1 now", "::ffff:192.0.2.1"),
    ] {
        let findings = incognito::Engine::new().detect(text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), address);
        assert_eq!(findings[0].entity, EntityType::IP_ADDRESS);
    }
}

#[test]
fn does_not_find_things_that_are_not_ip_addresses() {
    for text in [
        "999.1.1.1",
        "version 1.2.3",
        "section 1.2.3.4.5",
        "v1.2.3.4",
        "at 12:34:56",
        "mac aa:bb:cc:dd:ee:ff",
        "Add::add and std::net",
        "Self::add2",
        "text2001:db8::1",
        "a :: b",
    ] {
        assert_eq!(found(&IpAddress::new(), text), Vec::<&str>::new(), "{text}");
    }
}

#[test]
fn finds_mac_addresses() {
    for (text, address) in [
        ("MAC: 00:1A:2B:3C:4D:5E.", "00:1A:2B:3C:4D:5E"),
        ("MAC:0a:23:f5:67:89:ac: down", "0a:23:f5:67:89:ac"),
        ("[AA-BB-CC-DD-EE-FF]", "AA-BB-CC-DD-EE-FF"),
        ("on aabb.ccdd.eeff now", "aabb.ccdd.eeff"),
    ] {
        let findings = incognito::Engine::new().detect(text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), address);
        assert_eq!(findings[0].entity, EntityType::MAC_ADDRESS);
    }
}

#[test]
fn does_not_find_things_that_are_not_mac_addresses() {
    for text in [
        "00:1A:2B:3C:4D",
        "ZZ:ZZ:ZZ:ZZ:ZZ:ZZ",
        "FF:FF:FF:FF:FF:FF",
        "00:00:00:00:00:00",
        "10:2F:33-AC-29-C3",
        "de:ad:be:ef:00:11:22:33:44:55",
        "aabb.ccdd.eeff.0011",
    ] {
        assert_eq!(
            found(&MacAddress::new(), text),
            Vec::<&str>::new(),
            "{text}"
        );
    }
}

#[test]
fn finds_us_social_security_numbers() {
    for (text, number) in [
        ("SSN: 219-09-9999.", "219-09-9999"),
        ("219.09.9999", "219.09.9999"),
        ("number 219 09 9999 2 dependents", "219 09 9999"),
        ("987-65-4321", "987-65-4321"),
    ] {
        let findings = incognito::Engine::new().detect(text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), number);
        assert_eq!(findings[0].entity, EntityType::US_SSN);
    }
}

#[test]
fn does_not_find_things_that_are_not_social_security_numbers() {
    for text in [
        "219099999",
        "219-09.9999",
        "000-12-3456",
        "666-12-3456",
        "219-00-9999",
        "219-09-0000",
        "111-11-1111",
        "123-45-6789",
        "078-05-1120",
        "1-219-09-9999",
        "219-09-9999-01",
    ] {
        assert_eq!(found(&UsSsn::new(), text), Vec::<&str>::new(), "{text}");
    }
}

#[test]
fn finds_indian_aadhaar_numbers() {
    for (text, number) in [
        // These are from Presidio's tests.
        ("312345678909", "312345678909"),
        ("399876543211", "399876543211"),
        ("3123 4567 8909", "3123 4567 8909"),
        ("3998 7654 3211", "3998 7654 3211"),
        ("3123-4567-8909", "3123-4567-8909"),
        ("3123:4567:8909", "3123:4567:8909"),
        (
            "My Aadhaar number is 400123456787 with a lot of text beyond it",
            "400123456787",
        ),
    ] {
        let findings = incognito::Engine::new().detect(text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), number);
        assert_eq!(findings[0].entity, EntityType::IN_AADHAAR);
    }
}

#[test]
fn does_not_find_things_that_are_not_aadhaar_numbers() {
    for text in [
        "123456789012",
        "1234 5678 9012",
        "1234-5678-9012",
        "1234:5678:9012",
        // The check digit is wrong.
        "312345678900",
        // It starts with 0 or 1.
        "012345678909",
        // A palindrome.
        "200000000002",
        // Mixed separators.
        "3123-4567 8909",
        // Too short and too long.
        "31234567890",
        "3123456789090",
        // Part of a chain.
        "3123-4567-8909-12",
        "1-3123-4567-8909",
        "312345678909.5",
    ] {
        assert_eq!(found(&InAadhaar::new(), text), Vec::<&str>::new(), "{text}");
    }
}

#[test]
fn finds_italian_fiscal_codes() {
    for (text, code) in [
        ("RSSMRA85T10A562S", "RSSMRA85T10A562S"),
        ("rssmra85t10a562s", "rssmra85t10a562s"),
        ("RSSMRA85T50A562W", "RSSMRA85T50A562W"),
        // Presidio's test code, with the check letter that is right for it.
        ("AAAAAA00B11C333Y", "AAAAAA00B11C333Y"),
        ("Codice fiscale: RSSMRA85T10A562S.", "RSSMRA85T10A562S"),
    ] {
        let findings = incognito::Engine::new().detect(text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), code);
        assert_eq!(findings[0].entity, EntityType::IT_FISCAL_CODE);
    }
}

#[test]
fn does_not_find_things_that_are_not_italian_fiscal_codes() {
    for text in [
        // The check letter is wrong.
        "AAAAAA00B11C333N",
        "RSSMRA85T10A562X",
        // Not a month, or a day the month doesn't have.
        "RSSMRA85F10A562S",
        "RSSMRA85T00A562S",
        "RSSMRA85T32A562S",
        "RSSMRA85T72A562S",
        // Not a town code.
        "RSSMRA85T10N562S",
        "A55AAA00B11C333N",
        "AAAAAA - 00B11C333N",
        // Too long or short.
        "RSSMRA85T10A562SX",
        "RSSMRA85T10A562",
        "internationalization",
    ] {
        assert_eq!(
            found(&ItFiscalCode::new(), text),
            Vec::<&str>::new(),
            "{text}"
        );
    }
}

#[test]
fn finds_polish_pesel_numbers() {
    for (text, number) in [
        // These are from Presidio's tests.
        ("44051401458", "44051401458"),
        ("My pesel is 44051401458.", "44051401458"),
        ("02070803628", "02070803628"),
        ("11111111116", "11111111116"),
        // 29 February 2000, written as month 22.
        ("00222901239", "00222901239"),
    ] {
        let findings = incognito::Engine::new().detect(text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), number);
        assert_eq!(findings[0].entity, EntityType::PL_PESEL);
    }
}

#[test]
fn does_not_find_things_that_are_not_pesel_numbers() {
    for text in [
        // The check digit is wrong.
        "44051401459",
        "85040812345",
        // Not a month or a day.
        "1111321111",
        "11110021111",
        "90133101231",
        // A date that doesn't exist, with the right check digit.
        "92023001234",
        "99022901237",
        "87022901234",
        // Too long or short, or with separators.
        "4405140145",
        "440514014588",
        "11-11-11-11114",
        "4405140145A",
    ] {
        assert_eq!(found(&PlPesel::new(), text), Vec::<&str>::new(), "{text}");
    }
}

#[test]
fn finds_spanish_nifs() {
    for (text, number) in [
        // These are from Presidio's tests.
        ("55555555K", "55555555K"),
        ("55555555-K", "55555555-K"),
        ("1111111-G", "1111111-G"),
        ("1111111G", "1111111G"),
        ("01111111G", "01111111G"),
        ("55555555k", "55555555k"),
        ("12345678z", "12345678z"),
        ("12345678Z", "12345678Z"),
        ("DNI: 12345678Z.", "12345678Z"),
    ] {
        let findings = incognito::Engine::new().detect(text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), number);
        assert_eq!(findings[0].entity, EntityType::ES_NIF);
    }
}

#[test]
fn does_not_find_things_that_are_not_spanish_nifs() {
    for text in [
        "401-023-2138",
        // The letter is wrong, in either case.
        "12345678A",
        "12345678a",
        // Too long or short.
        "123456Z",
        "123456789Z",
        "12345678ZZ",
        // The wrong shape.
        "X1234567L",
        "12345678",
        "1234 5678 Z",
    ] {
        assert_eq!(found(&EsNif::new(), text), Vec::<&str>::new(), "{text}");
    }
}

#[test]
fn finds_uk_nhs_numbers() {
    for (text, number) in [
        // These are from Presidio's tests.
        ("401-023-2137", "401-023-2137"),
        ("221 395 1837", "221 395 1837"),
        ("NHS number 943 476 5919.", "943 476 5919"),
    ] {
        let findings = incognito::Engine::new().detect(text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), number);
        assert_eq!(findings[0].entity, EntityType::UK_NHS);
    }
}

#[test]
fn does_not_find_things_that_are_not_nhs_numbers() {
    for text in [
        "401-023-2138",
        "943 476 5918",
        // Written together, or with mixed separators.
        "0032698674",
        "9434765919",
        "943-476 5919",
        // Too short or long.
        "943 476 591",
        "943 476 59190",
        // Part of a chain.
        "943-476-5919-12",
        "1-943-476-5919",
    ] {
        assert_eq!(found(&UkNhs::new(), text), Vec::<&str>::new(), "{text}");
    }
}

#[test]
fn an_nhs_number_that_is_also_a_phone_number_is_an_nhs_number() {
    let findings = incognito::Engine::new().detect("Call 401-023-2137");
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].entity, EntityType::UK_NHS);
}

#[test]
fn finds_spanish_nies() {
    for (text, number) in [
        // These are from Presidio's tests.
        ("Z8078221M", "Z8078221M"),
        ("X9613851N", "X9613851N"),
        ("Y8063915Z", "Y8063915Z"),
        ("Y8063915-Z", "Y8063915-Z"),
        ("Mi NIE es X9613851N", "X9613851N"),
        ("Z8078221M en mi NIE", "Z8078221M"),
        ("x9613851n", "x9613851n"),
        ("z8078221m", "z8078221m"),
    ] {
        let findings = incognito::Engine::new().detect(text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), number);
        assert_eq!(findings[0].entity, EntityType::ES_NIE);
    }
}

#[test]
fn does_not_find_things_that_are_not_spanish_nies() {
    for text in [
        // The letter is wrong, in either case.
        "Y8063915Q",
        "x9613851q",
        // Too short, or the wrong first letter.
        "Y806391Q",
        "58063915Q",
        "W8063915Q",
        "X96138512N",
    ] {
        assert_eq!(found(&EsNie::new(), text), Vec::<&str>::new(), "{text}");
    }
}

#[test]
fn finds_australian_business_numbers() {
    for (text, number) in [
        // These are from Presidio's tests.
        ("51 824 753 556", "51 824 753 556"),
        ("51824753556", "51824753556"),
        ("ABN: 51 824 753 556.", "51 824 753 556"),
    ] {
        let findings = incognito::Engine::new().detect(text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), number);
        assert_eq!(findings[0].entity, EntityType::AU_ABN);
    }
}

#[test]
fn does_not_find_things_that_are_not_australian_business_numbers() {
    for text in [
        "52 824 753 556",
        "52824753556",
        // A leading zero never passes.
        "00000000560",
        // The wrong length, or splits.
        "5282475355632",
        "52824753556AF",
        "51 824 753 5564",
        "123 456\n789",
        "51-824-753-556",
    ] {
        assert_eq!(found(&AuAbn::new(), text), Vec::<&str>::new(), "{text}");
    }
}

#[test]
fn finds_australian_company_numbers() {
    for (text, number) in [
        // These are from Presidio's tests.
        ("000 000 019", "000 000 019"),
        ("005 499 981", "005 499 981"),
        ("ACN: 005 499 981.", "005 499 981"),
    ] {
        let findings = detect(&AuAcn::new(), text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), number);
        assert_eq!(findings[0].entity, EntityType::AU_ACN);
    }
}

#[test]
fn does_not_find_things_that_are_not_australian_company_numbers() {
    for text in [
        "824 753 557",
        // Written together, which could be any nine digits.
        "006249976",
        "000000180",
        // The wrong length, or splits.
        "5282475355632",
        "52824753556AF",
        "51 824 753 5564",
        "123 456\n789",
        "005-499-981",
    ] {
        assert_eq!(found(&AuAcn::new(), text), Vec::<&str>::new(), "{text}");
    }
}

#[test]
fn finds_australian_tax_file_numbers() {
    for (text, number) in [
        // This is from Presidio's tests.
        ("876 543 210", "876 543 210"),
        ("TFN: 876 543 210.", "876 543 210"),
    ] {
        let findings = detect(&AuTfn::new(), text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), number);
        assert_eq!(findings[0].entity, EntityType::AU_TFN);
    }
}

#[test]
fn does_not_find_things_that_are_not_australian_tax_file_numbers() {
    for text in [
        "824 753 557",
        // Written together, which could be any nine digits.
        "876543210",
        "824753557",
        // The wrong length, or splits.
        "5282475355632",
        "52824753556AF",
        "51 824 753 5564",
        "123 456\n789",
        "876-543-210",
    ] {
        assert_eq!(found(&AuTfn::new(), text), Vec::<&str>::new(), "{text}");
    }
}

#[test]
fn finds_australian_medicare_numbers() {
    for (text, number) in [
        // This is from Presidio's tests.
        ("2123 45670 1", "2123 45670 1"),
        ("Medicare: 2123 45670 1.", "2123 45670 1"),
    ] {
        let findings = detect(&AuMedicare::new(), text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), number);
        assert_eq!(findings[0].entity, EntityType::AU_MEDICARE);
    }
}

#[test]
fn does_not_find_things_that_are_not_australian_medicare_numbers() {
    for text in [
        "2123 25870 1",
        // Written together, which could be any ten digits.
        "2123456701",
        "2123258701",
        // The first digit, or the card number, is wrong.
        "1123 45670 1",
        "2123 45670 0",
        // The wrong length, or splits.
        "212345670221",
        "2123456702AF",
        "123 456\n789",
        "2123-45670-1",
    ] {
        assert_eq!(
            found(&AuMedicare::new(), text),
            Vec::<&str>::new(),
            "{text}"
        );
    }
}

#[test]
fn finds_finnish_personal_identity_codes() {
    for (text, code) in [
        // These are from Presidio's tests.
        ("010594Y9032", "010594Y9032"),
        (
            "My personal identity code is: 010594Y9032. Thank you.",
            "010594Y9032",
        ),
        ("010594Y9021", "010594Y9021"),
        ("020594X903P", "020594X903P"),
        ("020594X903P is my hetu.", "020594X903P"),
        ("Here's my henkilötunnus 020594X902N.", "020594X902N"),
        ("030594W903B", "030594W903B"),
        ("030694W9024", "030694W9024"),
        ("040594V9030", "040594V9030"),
        ("020594x903p", "020594x903p"),
    ] {
        let findings = incognito::Engine::new().detect(text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), code);
        assert_eq!(findings[0].entity, EntityType::FI_PERSONAL_IDENTITY_CODE);
    }
}

#[test]
fn does_not_find_things_that_are_not_finnish_personal_identity_codes() {
    for text in [
        // The check character is wrong.
        "010594Y9033",
        // Not a date.
        "310694Y9032",
        "000594Y9032",
        "290295Y9032",
        // Not a century sign.
        "010594G9032",
        // Too long or short, or no break.
        "010594Y90322",
        "010594Y903",
        "code is030594W903B",
    ] {
        assert_eq!(
            found(&FiPersonalIdentityCode::new(), text),
            Vec::<&str>::new(),
            "{text}"
        );
    }
}

#[test]
fn finds_swedish_personal_identity_numbers() {
    for (text, number) in [
        // These are from Presidio's tests.
        ("189004119807", "189004119807"),
        (
            "My personal identity code is: 189110089811. Thank you.",
            "189110089811",
        ),
        ("191005059801", "191005059801"),
        ("198712202384", "198712202384"),
        ("871220-2384", "871220-2384"),
        ("199109242397 är mitt pnr.", "199109242397"),
        ("19910924-2397 är mitt pnr.", "19910924-2397"),
        ("199201232387", "199201232387"),
        ("Here's my personnummer 200109022392.", "200109022392"),
        ("20110925-2385", "20110925-2385"),
    ] {
        let findings = detect(&SePersonnummer::new(), text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), number);
        assert_eq!(findings[0].entity, EntityType::SE_PERSONNUMMER);
    }
}

#[test]
fn does_not_find_things_that_are_not_swedish_personal_identity_numbers() {
    for text in [
        // The Luhn check is wrong.
        "871220-2385",
        "198712202385",
        // Not a date.
        "871320-2384",
        "870020-2384",
        "198702302380",
        // Not a century.
        "211220202384",
        // Written together, with ten digits.
        "8712202384",
        "9201232387",
        // Too long or short.
        "871220-23844",
        "871220-238",
    ] {
        assert_eq!(
            found(&SePersonnummer::new(), text),
            Vec::<&str>::new(),
            "{text}"
        );
    }
}

#[test]
fn finds_korean_resident_registration_numbers() {
    for (text, number) in [
        // These are from Presidio's tests.
        ("960121-1021413", "960121-1021413"),
        ("9601211021413", "9601211021413"),
        ("050912-2000019", "050912-2000019"),
        ("0509122000019", "0509122000019"),
        ("His RRN is 9601211021413", "9601211021413"),
    ] {
        let findings = detect(&KrRrn::new(), text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), number);
        assert_eq!(findings[0].entity, EntityType::KR_RRN);
    }
}

#[test]
fn does_not_find_things_that_are_not_korean_resident_registration_numbers() {
    for text in [
        // The check digit is wrong: Presidio reports these at a lower score.
        "960121-1234567",
        "9601211234567",
        "000505-3637892",
        // These are from Presidio's tests.
        "001332-1234567",
        "960121+1021413",
        "960111-10214131",
        "960303-0021413",
        "760413-5212134",
        "000402-6214431",
        "051102-9234110",
    ] {
        assert_eq!(found(&KrRrn::new(), text), Vec::<&str>::new(), "{text}");
    }
}

#[test]
fn finds_singapore_nric_and_fin_numbers() {
    for (text, number) in [
        // These are from Presidio's tests.
        ("S2740116C", "S2740116C"),
        ("F2346401L", "F2346401L"),
        ("NRIC S2740116C was processed", "S2740116C"),
        ("s2740116c", "s2740116c"),
        // The check letters for T, G and M.
        ("T1234567J", "T1234567J"),
        ("G1122144R", "G1122144R"),
        ("M4332674T", "M4332674T"),
        ("m4332674t", "m4332674t"),
    ] {
        let findings = detect(&SgNricFin::new(), text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), number);
        assert_eq!(findings[0].entity, EntityType::SG_NRIC_FIN);
    }
}

#[test]
fn does_not_find_things_that_are_not_singapore_nric_or_fin_numbers() {
    for text in [
        // The check letter is wrong. Presidio reports the first two.
        "T1234567Z",
        "G1122144L",
        "M4332674D",
        "S2740116D",
        // Not S, T, F, G or M.
        "A1234567Z",
        "B1234567Z",
        // Too short.
        "PA12348L",
        "",
    ] {
        assert_eq!(found(&SgNricFin::new(), text), Vec::<&str>::new(), "{text}");
    }
}

#[test]
fn finds_korean_business_registration_numbers() {
    for (text, number) in [
        // These are from Presidio's tests.
        ("104-86-56659", "104-86-56659"),
        ("104-82-13138", "104-82-13138"),
        ("My BRN is 104-86-56659", "104-86-56659"),
    ] {
        let findings = detect(&KrBrn::new(), text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), number);
        assert_eq!(findings[0].entity, EntityType::KR_BRN);
    }
}

#[test]
fn does_not_find_things_that_are_not_korean_business_registration_numbers() {
    for text in [
        // These are from Presidio's tests.
        "104-86-56658",
        "110-81-4127",
        "110-81-412722",
        "110-81-4127A",
        "123-45-67890",
        // Written together, which could be any ten digits.
        "1048656659",
        // Part of a chain.
        "104-86-56659-1",
        "1-104-86-56659",
    ] {
        assert_eq!(found(&KrBrn::new(), text), Vec::<&str>::new(), "{text}");
    }
}

#[test]
fn finds_german_vat_ids() {
    for (text, number) in [
        // These are from Presidio's tests.
        ("DE136695976", "DE136695976"),
        ("DE129273398", "DE129273398"),
        ("DE123456788", "DE123456788"),
        ("DE111111117", "DE111111117"),
        ("USt-IdNr.: DE136695976", "DE136695976"),
        (
            "Bitte angeben: DE129273398 auf der Rechnung.",
            "DE129273398",
        ),
        ("de136695976", "de136695976"),
        ("DE 136 695 976", "DE 136 695 976"),
        ("DE-136-695-976", "DE-136-695-976"),
        ("DE.136.695.976", "DE.136.695.976"),
        ("DE 136-695.976", "DE 136-695.976"),
        (
            "Rechnung USt-IdNr. DE 136 695 976 von Beispiel GmbH",
            "DE 136 695 976",
        ),
    ] {
        let findings = detect(&DeVatId::new(), text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), number);
        assert_eq!(findings[0].entity, EntityType::DE_VAT_ID);
    }
}

#[test]
fn does_not_find_things_that_are_not_german_vat_ids() {
    for text in [
        // The check digit is wrong. Presidio reports these by default.
        "DE123456789",
        "DE987654321",
        "DE100000001",
        // The wrong country, too short or too long.
        "AT123456789",
        "FR12345678901",
        "DE12345678",
        "DE1234567890",
        "136695976",
    ] {
        assert_eq!(found(&DeVatId::new(), text), Vec::<&str>::new(), "{text}");
    }
}

#[test]
fn finds_italian_vat_codes() {
    for (text, code) in [
        // Presidio's valid test code, with the IT in front.
        ("IT01333550323", "IT01333550323"),
        ("it01333550323", "it01333550323"),
        ("IT 01333550323", "IT 01333550323"),
        ("P.IVA: IT01333550323.", "IT01333550323"),
    ] {
        let findings = detect(&ItVatCode::new(), text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), code);
        assert_eq!(findings[0].entity, EntityType::IT_VAT_CODE);
    }
}

#[test]
fn does_not_find_things_that_are_not_italian_vat_codes() {
    for text in [
        // These are from Presidio's tests, with the IT in front.
        "IT00000000000",
        "IT00000000001",
        // Written without the IT.
        "01333550323",
        // The check digit is wrong.
        "IT01333550324",
        // Too long or short.
        "IT0133355032",
        "IT013335503233",
    ] {
        assert_eq!(found(&ItVatCode::new(), text), Vec::<&str>::new(), "{text}");
    }
}

#[test]
fn finds_indian_gstins() {
    for (text, number) in [
        ("27AAPFU0939F1ZV", "27AAPFU0939F1ZV"),
        ("24AAACC1206D1ZM", "24AAACC1206D1ZM"),
        ("07AABCS1429B1ZW", "07AABCS1429B1ZW"),
        ("29AAGCB7383J1Z4", "29AAGCB7383J1Z4"),
        ("19AABCT1332L1ZB", "19AABCT1332L1ZB"),
        ("24aaacc1206d1zm", "24aaacc1206d1zm"),
        (
            "My GSTIN number is 27AAPFU0939F1ZV for registration",
            "27AAPFU0939F1ZV",
        ),
    ] {
        let findings = detect(&InGstin::new(), text);
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].span.text(text), number);
        assert_eq!(findings[0].entity, EntityType::IN_GSTIN);
    }
}

#[test]
fn does_not_find_things_that_are_not_indian_gstins() {
    for text in [
        // The check character is wrong. These are Presidio's examples.
        "27ABCDE1234F1Z5",
        "07PQRST6789K1Z2",
        "27AAPFU0939F1ZW",
        // These are from Presidio's tests.
        "27ABCDE1234F1Z",
        "27ABCDE1234F1Z55",
        "00ABCDE1234F1Z5",
        "39ABCDE1234F1Z5",
        "27ABCDE1234F1Y5",
        "123456789012345",
        "ABCDEFGHIJKLMNO",
    ] {
        assert_eq!(found(&InGstin::new(), text), Vec::<&str>::new(), "{text}");
    }
}

#[test]
fn findings_are_sorted_and_never_overlap() {
    let engine = incognito::Engine::new();
    let text = "jane@example.com then 4111 1111 1111 1111 then bob@example.com";
    let findings = engine.detect(text);
    assert_eq!(findings.len(), 3);
    assert_eq!(findings[0].span.text(text), "jane@example.com");
    assert_eq!(findings[1].span.text(text), "4111 1111 1111 1111");
    assert_eq!(findings[2].span.text(text), "bob@example.com");
    for pair in findings.windows(2) {
        assert!(pair[0].span.end() <= pair[1].span.start());
    }
}

#[test]
fn an_empty_engine_finds_nothing() {
    assert_eq!(
        incognito::Engine::empty().detect("jane@example.com"),
        Vec::<Finding>::new()
    );
}

#[test]
fn default_engine_is_the_built_in_one() {
    let text = "jane@example.com";
    assert_eq!(
        incognito::Engine::default().detect(text),
        incognito::Engine::new().detect(text)
    );
}

#[test]
fn custom_detectors_are_run_and_attributed() {
    struct Greeting;

    impl Detector for Greeting {
        fn name(&self) -> &'static str {
            "greeting"
        }

        fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
            let text = context.text();
            text.match_indices("hello")
                .map(|(start, found)| {
                    Finding::new(
                        EntityType::new("GREETING"),
                        (start..start + found.len()).into(),
                        0.5,
                        self.name(),
                    )
                })
                .collect()
        }
    }

    let engine = incognito::Engine::empty().with_detector(Greeting);
    let findings = engine.detect("hello, hello");
    assert_eq!(findings.len(), 2);
    assert!(
        findings
            .iter()
            .all(|f| f.entity == EntityType::new("GREETING"))
    );
    assert_eq!(findings[0].detector, "greeting");
    assert_eq!(findings[0].span.text("hello, hello"), "hello");
}

struct Fixed(Vec<Finding>);

impl Detector for Fixed {
    fn name(&self) -> &'static str {
        "fixed"
    }

    fn detect(&self, _context: &AnalysisContext<'_>) -> Vec<Finding> {
        self.0.clone()
    }
}

fn fixed(span: std::ops::Range<usize>, score: f32) -> Finding {
    Finding::new(EntityType::new("TEST"), span.into(), score, "fixed")
}

#[test]
fn a_higher_score_wins_an_overlap() {
    let engine = incognito::Engine::empty()
        .with_detector(Fixed(vec![fixed(0..6, 0.5)]))
        .with_detector(Fixed(vec![fixed(2..5, 0.9)]));
    let text = "0123456789";
    let findings = engine.detect(text);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].span, (2..5).into());
}

#[test]
fn a_longer_span_wins_an_equal_score_overlap() {
    let engine = incognito::Engine::empty()
        .with_detector(Fixed(vec![fixed(0..4, 0.5)]))
        .with_detector(Fixed(vec![fixed(0..6, 0.5)]));
    let findings = engine.detect("0123456789");
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].span, (0..6).into());
}

#[test]
fn the_first_registered_detector_wins_an_exact_tie() {
    let first = Finding::new(EntityType::new("FIRST"), (0..4).into(), 0.5, "first");
    let second = Finding::new(EntityType::new("SECOND"), (0..4).into(), 0.5, "second");
    let engine = incognito::Engine::empty()
        .with_detector(Fixed(vec![first]))
        .with_detector(Fixed(vec![second]));
    let findings = engine.detect("0123456789");
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].entity, EntityType::new("FIRST"));
    assert_eq!(findings[0].detector, "first");
}

#[test]
fn adjacent_findings_do_not_conflict() {
    let engine = incognito::Engine::empty()
        .with_detector(Fixed(vec![fixed(0..2, 0.5)]))
        .with_detector(Fixed(vec![fixed(2..4, 0.5)]));
    let findings = engine.detect("0123");
    assert_eq!(findings.len(), 2);
}

#[test]
fn invalid_spans_are_dropped() {
    let engine = incognito::Engine::empty().with_detector(Fixed(vec![
        fixed(3..5, 1.0), // past the end
        fixed(1..2, 1.0), // inside a two-byte character
        fixed(1..1, 1.0), // empty
        fixed(0..1, 1.0), // valid
    ]));
    let text = "aé";
    let findings = engine.detect(text);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].span.text(text), "a");
}
