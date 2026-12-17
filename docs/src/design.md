# Design

```mermaid
flowchart LR
    text --> Engine
    Engine -->|runs| Detector
    Detector -->|returns| Finding
    Finding -->|overlaps resolved| redact
    Strategy --> redact
    redact --> output
```

The engine runs every detector over the whole text, resolves overlaps and hands the findings to
`redact`, which copies the text and writes each finding as the strategy says.

## Detection and redaction are separate

A finding is plain data, so you can filter or add to the findings between the two steps, and use
`redact` with findings from somewhere else.

## Precision over coverage

A redactor that changes ordinary text is worse than one that misses a rare format. A detector
checks a candidate (a checksum, a parser) before it reports it.

## Presidio as a guide

[Presidio](https://github.com/microsoft/presidio) is the reference for what each detector should
find. Where this crate differs, the detector's page says so. Entity types use Presidio's names.

## One crate

The library and the command are one crate. The command is the default `cli` feature, which a
library user turns off.
