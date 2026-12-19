# Design

```mermaid
flowchart LR
    text --> Engine
    Engine -->|builds once| Context[AnalysisContext]
    Context --> Primary[Primary detectors, parallel]
    Primary -->|findings| Contextual[Contextual detectors, in order]
    Contextual --> Findings[Findings]
    Findings -->|overlaps resolved| redact
    Strategy --> redact
    redact --> output
```

The engine builds one `AnalysisContext` per document (text, precomputed line/sentence/token index,
typed extensions from context providers, and prior findings for later passes), runs primary
detectors in parallel, then ordered contextual detectors, resolves overlaps, and hands the findings
to `redact`. See [Context and detector passes](context.md).

## Detection and redaction are separate

A finding is plain data, so you can filter or add to the findings between the two steps, and use
`redact` with findings from somewhere else.

## Context is shared, readable and extensible

Context providers run once before detectors and add typed extensions, so an optional NLP engine or
gazetteer can plug in later without changing the detector trait. Contextual detectors see earlier
findings and run in order; primary detectors run in parallel with deterministic result ordering.
See [Context and detector passes](context.md) for the API and an example.

## Precision over coverage

A redactor that changes ordinary text is worse than one that misses a rare format. A detector
checks a candidate (a checksum, a parser) before it reports it.

## Presidio as a guide

[Presidio](https://github.com/microsoft/presidio) is the reference for what each detector should
find. Where this crate differs, the detector's page says so. Entity types use Presidio's names.

## One crate

The library and the command are one crate. The command is the default `cli` feature, which a
library user turns off.
