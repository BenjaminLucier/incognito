# Context and detector passes

The engine builds one shared, read-only **analysis context** per document and passes it to every
detector. Detectors do not only get the text: they can use precomputed line, sentence and token
boundaries, read optional typed extensions supplied by context providers, and inspect findings
from earlier passes.

## The shape

```mermaid
flowchart LR
    text --> providers[Context providers]
    providers -->|extensions| context[AnalysisContext]
    text --> context
    context --> primary[Primary detectors, parallel]
    primary -->|findings snapshot| contextual[Contextual detectors, in order]
    contextual --> resolve[Overlap resolution]
    resolve --> findings[Findings]
```

1. The engine builds a `DocumentContext` for the text and lets every registered `ContextProvider`
   add typed values to `Extensions`.
2. It runs the **primary detectors** in parallel (or sequentially with
   `Engine::with_parallel(false)`), each with a context holding the text, document index and
   extensions, and an empty `prior_findings()` slice.
3. Each detector added with `Engine::with_contextual_detector` runs afterwards, in registration
   order. Its context contains a snapshot of all findings produced before it, so it can add refined
   or new findings.
4. The engine resolves overlaps as before: higher score wins, then longer span, then registration
   order. Parallel primary results are assembled in registration order, so the output is identical
   to sequential execution.

## Reading the context

`AnalysisContext` exposes the text (`text`, `len`, `is_empty`), the precomputed `DocumentContext`
(`document`), typed extensions (`extension::<T>()`), and findings from earlier passes
(`prior_findings()`). Common lookups are direct:

```rust
let line = context.line_at(span.start());
let sentence = context.sentence_at(span.start());
let around = context.surrounding(span, 16, 16);
let tokens = context.document().tokens();
```

The document index is deliberately lightweight: lines include their trailing newline in
`line_bounds` (`line_at` trims it), sentences split on `.`, `!` or `?` followed by whitespace, and
tokens are whitespace-delimited byte ranges. It needs no model and is shared by every detector.

## Extensions and context providers

An extension is any `Send + Sync + 'static` value inserted by a provider, stored by its Rust type.
A future NLP engine, gazetteer or embedding provider can be added without changing `Detector` or
`AnalysisContext`: it implements `ContextProvider` and calls `builder.insert(value)`, and detectors
that want it read `context.extension::<Value>()`. Detectors that do not need it are unaffected.

`examples/context_detector.rs` shows a provider inserting a cue-word extension, a primary detector
reading it, and a contextual detector inspecting `prior_findings`:

```rust,ignore
{{#rustdoc_include ../../examples/context_detector.rs}}
```

## Detectors and contextual passes

A detector implements `Detector::detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding>`.
Most built-in detectors just read `context.text()`. A contextual detector can look at
`context.prior_findings()` and emit additional findings; for example, the built-in phone number
detector uses `context.sentence_at(...)` to raise its confidence from 0.4 to 0.45 when the same
sentence contains a phone cue word such as "Call" or "phone". The span is unchanged; context only
adjusts confidence.

```rust
let engine = Engine::empty()
    .with_context_provider(MyProvider)
    .with_detector(MyDetector)
    .with_contextual_detector(MyConsolidator);
```

`Engine::with_parallel(false)` forces the primary pass to run sequentially, which is useful for
debugging or comparing performance. Results are deterministic and identical in either mode.

The optional embedding detector (`--features embedding`) is an ordinary primary-pass detector: it
reads `context.text()` and returns scored findings. Context providers can run an embedding model
once and expose its token/entity artifacts as a typed extension when several detectors should
share one inference pass; see [Embedding models](embedding.md).
