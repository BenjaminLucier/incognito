# Redacting text

An **engine** runs a set of detectors over a string. Each **finding** says what kind of data was
found (its entity type), where (a span of byte offsets), how confident the detector is (a score
from 0 to 1) and which detector found it. `Engine::new` has every built-in detector;
`Engine::empty` has none.

## Strategies

A **strategy** says what happens to each finding.

| Strategy | Result |
|---|---|
| `Strategy::Replace` (default) | the entity type in angle brackets, such as `<EMAIL_ADDRESS>` |
| `Strategy::Redact` | nothing: the data is removed |

```rust,ignore
{{#rustdoc_include ../../examples/redacting.rs:strategies}}
```

Both are one-way: the original can't be recovered from the output. Text outside the findings is
never changed. The command always replaces.

## Working with findings

Call `detect` to look at the findings before redacting, or to redact only some of them.

```rust,ignore
{{#rustdoc_include ../../examples/redacting.rs:findings}}
```

## Overlapping findings

Two detectors can claim the same characters. The finding with the higher score wins, then the
longer one, then the one whose detector was added first. A finding is kept or dropped whole. Spans
that are empty, past the end of the text or inside a character are ignored.

Most built-in detectors score 1.0; the phone number detector scores lower (0.4, or 0.45 with a phone context word in the same sentence). Between equal scores the longer finding wins.
