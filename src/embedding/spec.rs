//! Pinned model manifests for optional embedding models.
//!
//! Weights are downloaded explicitly by the user; they are not embedded in this crate or its
//! binaries. Every file is pinned to a Hugging Face revision and verified by SHA-256.

use std::fmt;
use std::str::FromStr;

/// Architecture family implemented by the pure-Rust inference path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Architecture {
    /// BERT-style encoder with absolute position embeddings.
    Bert,
    /// DeBERTa-v2 encoder with disentangled relative attention.
    DebertaV2,
}

/// The optional token-classification models supported by the `embedding` feature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelId {
    /// `gravitee-io/bert-small-pii-detection` (Apache-2.0).
    GraviteeBertSmall,
}

impl ModelId {
    /// Every supported model in a stable order.
    pub const ALL: [ModelId; 1] = [ModelId::GraviteeBertSmall];

    /// The CLI and cache name for this model.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            ModelId::GraviteeBertSmall => "gravitee-bert-small",
        }
    }

    /// The pinned manifest for this model.
    #[must_use]
    pub const fn spec(self) -> &'static ModelSpec {
        match self {
            ModelId::GraviteeBertSmall => &GRAVITEE_BERT_SMALL,
        }
    }
}

impl fmt::Display for ModelId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for ModelId {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let normalized = value.trim().to_ascii_lowercase();
        match normalized.as_str() {
            "gravitee-bert-small" | "gravitee" => Ok(ModelId::GraviteeBertSmall),
            other => Err(format!(
                "unknown model {other:?}; available models: {}",
                ModelId::ALL
                    .iter()
                    .map(|model| model.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
        }
    }
}

/// One pinned file in a model download.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelFile {
    /// Path inside the model repository and the local cache directory.
    pub path: &'static str,
    /// Expected SHA-256 of the file, lowercase hexadecimal.
    pub sha256: &'static str,
    /// Expected size in bytes.
    pub bytes: u64,
}

/// Metadata and pinned files for a downloadable model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelSpec {
    /// Model identifier.
    pub id: ModelId,
    /// Human-readable name.
    pub display_name: &'static str,
    /// Hugging Face repository id.
    pub repo: &'static str,
    /// Pinned Hugging Face git revision.
    pub revision: &'static str,
    /// SPDX license identifier of the model weights/card.
    pub license: &'static str,
    /// License/attribution URL or note.
    pub attribution: &'static str,
    /// Model architecture family.
    pub architecture: Architecture,
    /// Maximum token window for one forward pass.
    pub max_tokens: usize,
    /// Files downloaded into the cache; the first is the safetensors weights.
    pub files: &'static [ModelFile],
}

impl ModelSpec {
    /// URL for a file at the pinned revision.
    #[must_use]
    pub fn file_url(&self, path: &str) -> String {
        format!(
            "https://huggingface.co/{}/resolve/{}/{}",
            self.repo, self.revision, path
        )
    }

    /// Total expected bytes for all files.
    #[must_use]
    pub fn total_bytes(&self) -> u64 {
        self.files.iter().map(|file| file.bytes).sum()
    }
}

const GRAVITEE_FILES: &[ModelFile] = &[
    ModelFile {
        path: "model.safetensors",
        sha256: "a6319abf8718ec15956b241e8800b0ff4b6b8be5c6b5aa2a43aef765c6e20de3",
        bytes: 114_116_788,
    },
    ModelFile {
        path: "config.json",
        sha256: "6757df1ae2ec9ca16cef63009af337a66573d06c721d03c7820590f69eefa6c8",
        bytes: 3_044,
    },
    ModelFile {
        path: "tokenizer.json",
        sha256: "d241a60d5e8f04cc1b2b3e9ef7a4921b27bf526d9f6050ab90f9267a1f9e5c66",
        bytes: 711_396,
    },
    ModelFile {
        path: "tokenizer_config.json",
        sha256: "01a629a4923673b9a7a6d7da214952152c87c7ab3e002aae8e1e025486942163",
        bytes: 1_408,
    },
    ModelFile {
        path: "special_tokens_map.json",
        sha256: "5d5b662e421ea9fac075174bb0688ee0d9431699900b90662acd44b2a350503a",
        bytes: 695,
    },
];

static GRAVITEE_BERT_SMALL: ModelSpec = ModelSpec {
    id: ModelId::GraviteeBertSmall,
    display_name: "Gravitee BERT Small PII Detection",
    repo: "gravitee-io/bert-small-pii-detection",
    revision: "f8c27a85c51c0168f07b9dcf00265bf0a4097939",
    license: "Apache-2.0",
    attribution: "gravitee-io/bert-small-pii-detection, fine-tuned from prajjwal1/bert-small",
    architecture: Architecture::Bert,
    max_tokens: 512,
    files: GRAVITEE_FILES,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_ids_round_trip() {
        for model in ModelId::ALL {
            assert_eq!(model.as_str().parse::<ModelId>().unwrap(), model);
            assert_eq!(model.spec().id, model);
            assert_ne!(model.spec().files, []);
        }
        assert!("not-a-model".parse::<ModelId>().is_err());
    }
}
