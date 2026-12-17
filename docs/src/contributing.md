# Development

[CONTRIBUTING.md](https://github.com/BenjaminLucier/incognito/blob/main/CONTRIBUTING.md) has the
checks CI runs and how to propose a detector.

## The book

```sh
cargo install --locked mdbook@0.5.4 mdbook-mermaid@0.17.1 mdbook-katex@0.10.0
mdbook serve docs --open
```

Code on the pages comes from `examples/`, and each example asserts what its page says. Run them
all with `just examples`.

A new detector needs a page under `docs/src/detectors/`, a line in `SUMMARY.md`, a row in the
[detector table](detectors.md) and an update to the [Presidio](presidio.md) and
[HIPAA](hipaa.md) tables. A test fails if the page is missing.
