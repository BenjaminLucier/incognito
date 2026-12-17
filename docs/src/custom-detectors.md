# Your own detector

Write one when your text holds identifiers that only you know about, such as customer or ticket
numbers. A detector implements [`Detector`](https://docs.rs/incognito/latest/incognito/trait.Detector.html): a name, and a function from
text to findings.

```rust,ignore
{{#rustdoc_include ../../examples/custom_detector.rs:detector}}
```

Add it to an engine:

```rust,ignore
{{#rustdoc_include ../../examples/custom_detector.rs:use}}
```

`EntityType::new` names the placeholder. Spans are byte offsets, not character counts. To beat a
built-in detector where they overlap, cover more text; a score below 1.0 loses to any of them.
