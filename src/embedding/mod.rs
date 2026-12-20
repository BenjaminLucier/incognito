//! Optional pure-Rust embedding/token-classification models.
//!
//! The `embedding` feature adds in-process transformer inference using
//! [Candle](https://github.com/huggingface/candle) and the Hugging Face `tokenizers` crate. Model
//! weights are **not** included in the crate or binaries: they are downloaded explicitly with
//! [`ModelStore::download`] (or `incognito models download <id>`) into a local cache and verified
//! against pinned SHA-256 hashes.

mod labels;
mod model;
mod spec;
mod store;

pub use model::{EmbeddingDetector, EmbeddingModel};
pub use spec::{Architecture, ModelFile, ModelId, ModelSpec};
pub use store::{ModelFiles, ModelStore, default_cache_dir};
