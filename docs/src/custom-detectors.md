# Your own detector

Write one when your text holds identifiers that only you know about, such as customer or ticket
numbers. A detector implements [`Detector`](https://docs.rs/incognito/latest/incognito/trait.Detector.html):
a name, and a function from an [`AnalysisContext`](context.md) to findings. Use
`context.text()` for the text, the document index for line/sentence/token boundaries, typed
extensions from context providers when present, and `prior_findings()` in a contextual detector.

```rust,ignore
{{#rustdoc_include ../../examples/custom_detector.rs:detector}}
```

Add it to an engine:

```rust,ignore
{{#rustdoc_include ../../examples/custom_detector.rs:use}}
```

`EntityType::new` names the placeholder. Spans are byte offsets, not character counts. To beat a
built-in detector where they overlap, cover more text; a score below 1.0 loses to any of them.

## Context, providers and later passes

Add a `ContextProvider` with `Engine::with_context_provider` to insert typed data into the context
before detectors run, and add a detector with `Engine::with_contextual_detector` to run after the
primary pass and inspect earlier findings through `context.prior_findings()`. See
[Context and detector passes](context.md) for the API and a full example.
