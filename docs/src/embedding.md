# Embedding models

The optional `embedding` feature adds **pure-Rust transformer token-classification** to
`incognito`. It runs pretrained Hugging Face models in-process with
[Candle](https://github.com/huggingface/candle) and the Hugging Face `tokenizers` crate; there is no
Python runtime and no network call during detection. Model weights are not part of the crate or
its binaries: download them explicitly into a local cache.

The feature is separate from the default build. Enable it when installing or depending on the
library:

```sh
cargo install --locked incognito --features embedding
cargo add incognito --features embedding
```

## Models

One Apache-2.0 English PII token-classification model is pinned by revision and SHA-256:

| Id | Source | Architecture | Weights | Notes |
|---|---|---|---:|---|
| `gravitee-bert-small` | `gravitee-io/bert-small-pii-detection` | BERT-small | ~115 MB total | Fast baseline trained on Apache-2.0 PII data; 25 English PII labels |

The model's labels are mapped onto the crate's entity types (`PERSON`, `LOCATION`, `DATE`,
`SECRET`, `ID` and the matching rule classes). Labels outside this namespace, such as organization
or age, are dropped. Rules from the deterministic layer still run alongside the embedding
detector; overlaps are resolved by score, length and registration order as usual.

The weights remain the property of their authors under their licenses; the pinned manifest records
the repository, revision, license and attribution URL for each model.

## Downloading weights

Weights are downloaded only by an explicit command (or library call), never automatically during
`detect` or `redact`:

```sh
incognito models list
incognito models download gravitee-bert-small
incognito models check gravitee-bert-small
```

`models list` prints the supported models, licenses, sizes and whether a model is in the cache.
`models download` downloads missing files to a temporary `.part` file, checks the expected size
and SHA-256, then renames them into place. `models check` re-verifies every file's hash.

The default cache is `$XDG_CACHE_HOME/incognito/models` (`~/.cache/incognito/models`; XDG
directories are used on macOS too). On Windows `%LOCALAPPDATA%\incognito\models` is used unless an
absolute `XDG_CACHE_HOME` is set. Set `INCOGNITO_MODEL_DIR` to use a different directory. Each
model lives under `<cache>/<model-id>/<revision>/`.

From the library:

```rust,ignore
use incognito::{EmbeddingDetector, Engine, ModelId, ModelStore, Strategy};

fn main() -> anyhow::Result<()> {
    let store = ModelStore::with_cache_dir("target/dev/models");
    let model_id: ModelId = "gravitee-bert-small".parse().unwrap();
    store.download(model_id)?;
    let engine = Engine::new().with_detector(EmbeddingDetector::load(&store, model_id)?);
    let cleaned = engine.redact("Contact Alice Smith at alice@example.com", &Strategy::Replace);
    assert!(cleaned.contains("<PERSON>"));
    Ok(())
}
```

Use `ModelStore::with_cache_dir` or the default `ModelStore::new()`. `ModelStore::files` checks
only that the pinned files are present with the expected size; loading calls that check.
`ModelStore::verify` (or the CLI `models check`) checks every SHA-256. To load weights placed by an
external tool, use `EmbeddingModel::from_directory` (or `EmbeddingDetector::from_model`).

## Command line

With `--model`, the command runs the regular detectors plus the named embedding model:

```sh
echo "Contact Alice Smith at alice@example.com" | \
  incognito --model gravitee-bert-small
```

With the feature compiled in, the command also exposes:

```sh
incognito models list
incognito models download gravitee-bert-small
incognito models check gravitee-bert-small
```

If weights for the chosen model are missing, `--model` fails with a clear message telling you to run
`incognito models download <id>`.

## How inference runs

`EmbeddingModel` loads `config.json`, `tokenizer.json` and `model.safetensors`, tokenizes the
document into words/subwords, runs a rolling token window (512 tokens, overlapping longer
documents), averages per-word probabilities across subwords/windows, decodes BIO/BILUO entity
tags, maps labels to crate entity types, and returns scored byte `Finding`s. The architecture is
implemented with Candle; there are no custom ops and no pretrained weights in the source tree.

`EmbeddingDetector` implements the standard `Detector` trait and therefore runs in the engine's
parallel primary pass with the other built-in detectors. It reads `AnalysisContext::text()`; its
inference errors are surfaced by `EmbeddingDetector::try_detect` and are otherwise treated as no
findings for that document. Only CPU inference is enabled by the current `embedding` feature.
