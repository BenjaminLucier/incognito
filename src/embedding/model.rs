//! Pure-Rust token-classification inference backed by Candle and Hugging Face tokenizers.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, anyhow, bail};
use candle_core::{DType, Device, Tensor};
use candle_nn::{Linear, Module, VarBuilder, linear};
use candle_transformers::models::{bert, debertav2};
use serde_json::Value;
use tokenizers::Tokenizer;

use crate::{AnalysisContext, Detector, EntityType, Finding, Span};

use super::labels::map_label;
use super::spec::{Architecture, ModelId};
use super::store::{ModelFiles, ModelStore};

#[derive(Clone, Debug)]
struct Word {
    ids: Vec<u32>,
    start: usize,
    end: usize,
}

enum Backbone {
    Bert {
        model: Box<bert::BertModel>,
        classifier: Linear,
    },
    Deberta {
        model: Box<debertav2::DebertaV2Model>,
        classifier: Linear,
    },
}

/// A loaded token-classification model that turns raw UTF-8 text into [`Finding`]s.
///
/// Weights must already be present in a [`ModelStore`]; loading never downloads anything. Use
/// [`ModelStore::download`] (or `incognito models download <id>`) first.
pub struct EmbeddingModel {
    model_id: ModelId,
    tokenizer: Tokenizer,
    backbone: Backbone,
    id2label: Vec<String>,
    cls_token_id: u32,
    sep_token_id: u32,
    max_tokens: usize,
    device: Device,
}

impl EmbeddingModel {
    /// Load a model from the local cache after checking that all pinned files are present.
    ///
    /// # Errors
    ///
    /// Returns an error if files are missing, the config or tokenizer cannot be loaded, or the
    /// weights do not match the model architecture.
    pub fn load(store: &ModelStore, model: ModelId) -> Result<Self> {
        let files = store.files(model)?;
        Self::from_files(model, &files)
    }

    /// Load a model from an explicit directory.
    ///
    /// # Errors
    ///
    /// Returns an error if the directory lacks the files or the model cannot be loaded.
    pub fn from_directory(model: ModelId, directory: &Path) -> Result<Self> {
        let files = ModelFiles::from_directory(directory);
        Self::from_files(model, &files)
    }

    fn from_files(model: ModelId, files: &ModelFiles) -> Result<Self> {
        let spec = model.spec();
        let config_bytes = fs::read(files.config())
            .with_context(|| format!("reading {}", files.config().display()))?;
        let config_json: Value = serde_json::from_slice(&config_bytes)
            .with_context(|| format!("parsing {}", files.config().display()))?;
        let id2label = parse_labels(&config_json)?;
        let num_labels = id2label.len();
        let max_tokens = config_json
            .get("max_position_embeddings")
            .and_then(Value::as_u64)
            .and_then(|value| usize::try_from(value).ok())
            .map_or(spec.max_tokens, |value| value.min(spec.max_tokens));
        if max_tokens < 8 {
            bail!("model {model} has an unusably small token window ({max_tokens})");
        }
        let tokenizer = Tokenizer::from_file(files.tokenizer()).map_err(|error| {
            anyhow!("loading tokenizer {}: {error}", files.tokenizer().display())
        })?;
        let cls_token_id = tokenizer
            .token_to_id("[CLS]")
            .or_else(|| tokenizer.token_to_id("<s>"))
            .ok_or_else(|| anyhow!("tokenizer for {model} has no CLS token"))?;
        let sep_token_id = tokenizer
            .token_to_id("[SEP]")
            .or_else(|| tokenizer.token_to_id("</s>"))
            .ok_or_else(|| anyhow!("tokenizer for {model} has no SEP token"))?;
        let weights = fs::read(files.weights())
            .with_context(|| format!("reading {}", files.weights().display()))?;
        let device = Device::Cpu;
        let vb = VarBuilder::from_buffered_safetensors(weights, DType::F32, &device)
            .with_context(|| format!("loading {}", files.weights().display()))?;
        let backbone = match spec.architecture {
            Architecture::Bert => {
                let config: bert::Config = serde_json::from_value(config_json)
                    .context("parsing BERT token-classification config")?;
                if config.hidden_size == 0 {
                    bail!("invalid hidden size in BERT config");
                }
                let model =
                    bert::BertModel::load(vb.clone(), &config).context("loading BERT encoder")?;
                let classifier = linear(config.hidden_size, num_labels, vb.pp("classifier"))
                    .context("loading BERT classifier head")?;
                Backbone::Bert {
                    model: Box::new(model),
                    classifier,
                }
            }
            Architecture::DebertaV2 => {
                let config: debertav2::Config = serde_json::from_value(config_json)
                    .context("parsing DeBERTa-v2 token-classification config")?;
                if config.hidden_size == 0 {
                    bail!("invalid hidden size in DeBERTa-v2 config");
                }
                let model = debertav2::DebertaV2Model::load(vb.pp("deberta"), &config)
                    .context("loading DeBERTa-v2 encoder")?;
                let classifier = linear(config.hidden_size, num_labels, vb.pp("classifier"))
                    .context("loading DeBERTa-v2 classifier head")?;
                Backbone::Deberta {
                    model: Box::new(model),
                    classifier,
                }
            }
        };
        drop(vb);
        Ok(Self {
            model_id: model,
            tokenizer,
            backbone,
            id2label,
            cls_token_id,
            sep_token_id,
            max_tokens,
            device,
        })
    }

    /// The model identifier that was loaded.
    #[must_use]
    pub fn model_id(&self) -> ModelId {
        self.model_id
    }

    /// Run token classification over `text` and return scored byte spans.
    ///
    /// # Errors
    ///
    /// Returns an error if tokenization or model inference fails.
    pub fn detect(&self, text: &str) -> Result<Vec<Finding>> {
        if text.is_empty() {
            return Ok(Vec::new());
        }
        let words = self.tokenize_words(text)?;
        if words.is_empty() {
            return Ok(Vec::new());
        }
        let (probability_sums, token_counts) = self.accumulate_words(&words)?;

        let mut raw_spans: Vec<DecodedSpan> = Vec::new();
        let mut current: Option<DecodedSpan> = None;
        for (word_index, word) in words.iter().enumerate() {
            let count = token_counts[word_index];
            if count == 0 {
                continue;
            }
            let sums = &probability_sums[word_index];
            let (label_id, score) = argmax(sums)?;
            let label = self
                .id2label
                .get(label_id)
                .ok_or_else(|| anyhow!("classifier returned unknown label id {label_id}"))?;
            let Some((prefix, entity_name)) = parse_tag(label) else {
                close_span(&mut current, &mut raw_spans);
                continue;
            };
            let Some(canonical) = map_label(self.model_id, entity_name) else {
                close_span(&mut current, &mut raw_spans);
                continue;
            };
            let Some((start, end)) = trim_span_bytes(text, word.start, word.end) else {
                continue;
            };
            let starts_new = matches!(prefix, 'B' | 'U' | 'S')
                || current.as_ref().is_none_or(|span| {
                    span.raw_entity != entity_name || span.canonical != canonical
                });
            if starts_new {
                close_span(&mut current, &mut raw_spans);
                current = Some(DecodedSpan {
                    raw_entity: entity_name.to_owned(),
                    canonical,
                    start,
                    end,
                    scores: vec![score],
                });
            } else if let Some(span) = current.as_mut() {
                span.end = end;
                span.scores.push(score);
            }
            if matches!(prefix, 'E' | 'L' | 'S' | 'U') {
                close_span(&mut current, &mut raw_spans);
            }
        }
        close_span(&mut current, &mut raw_spans);

        Ok(raw_spans
            .into_iter()
            .map(|span| {
                let mean = if span.scores.is_empty() {
                    0.0
                } else {
                    let count = f32::from(u16::try_from(span.scores.len()).unwrap_or(u16::MAX));
                    span.scores.iter().sum::<f32>() / count
                };
                Finding::new(
                    span.canonical,
                    Span::new(span.start, span.end),
                    mean.clamp(0.0, 1.0),
                    self.model_id.as_str(),
                )
            })
            .collect())
    }

    fn accumulate_words(&self, words: &[Word]) -> Result<(Vec<Vec<f32>>, Vec<u32>)> {
        let max_content = self.max_tokens.saturating_sub(2).max(1);
        let windows = word_windows(words, max_content)?;
        let label_count = self.id2label.len();
        let mut probability_sums = vec![vec![0.0_f32; label_count]; words.len()];
        let mut token_counts = vec![0_u32; words.len()];
        for (start_word, end_word) in windows {
            let mut input_ids = Vec::new();
            let mut token_words = Vec::new();
            input_ids.push(self.cls_token_id);
            for (word_index, word) in words.iter().enumerate().take(end_word).skip(start_word) {
                for token in &word.ids {
                    input_ids.push(*token);
                    token_words.push(word_index);
                }
            }
            input_ids.push(self.sep_token_id);
            let logits = self.forward(&input_ids)?;
            if logits.len() != input_ids.len() {
                bail!(
                    "model returned {} token rows for {} inputs",
                    logits.len(),
                    input_ids.len()
                );
            }
            for (position, word_index) in token_words.iter().enumerate() {
                let row = logits
                    .get(position + 1)
                    .ok_or_else(|| anyhow!("missing classifier row for token {}", position + 1))?;
                let probabilities = softmax(row);
                let sums = &mut probability_sums[*word_index];
                for (sum, probability) in sums.iter_mut().zip(&probabilities) {
                    *sum += *probability;
                }
                token_counts[*word_index] += 1;
            }
        }
        Ok((probability_sums, token_counts))
    }

    fn tokenize_words(&self, text: &str) -> Result<Vec<Word>> {
        let encoding = self
            .tokenizer
            .encode(text, false)
            .map_err(|error| anyhow!("tokenizing text: {error}"))?;
        let ids = encoding.get_ids();
        let offsets = encoding.get_offsets();
        let word_ids = encoding.get_word_ids();
        let mut words: Vec<Word> = Vec::new();
        let mut last_word_id: Option<u32> = None;
        for index in 0..ids.len() {
            let (start, end) = offsets[index];
            if start >= end {
                continue;
            }
            let word_id = word_ids.get(index).copied().flatten();
            let same_word = word_id.is_some() && word_id == last_word_id;
            if same_word && let Some(word) = words.last_mut() {
                word.ids.push(ids[index]);
                word.start = word.start.min(start);
                word.end = word.end.max(end);
                continue;
            }
            words.push(Word {
                ids: vec![ids[index]],
                start,
                end,
            });
            last_word_id = word_id;
        }
        Ok(words)
    }

    fn forward(&self, input_ids: &[u32]) -> Result<Vec<Vec<f32>>> {
        let length = input_ids.len();
        let input = Tensor::from_slice(input_ids, (1, length), &self.device)
            .context("building input tensor")?;
        match &self.backbone {
            Backbone::Bert { model, classifier } => {
                let token_type_ids = Tensor::zeros((1, length), DType::U32, &self.device)
                    .context("building token-type tensor")?;
                let attention_mask = Tensor::ones((1, length), DType::I64, &self.device)
                    .context("building attention mask")?;
                let hidden = model
                    .forward(&input, &token_type_ids, Some(&attention_mask))
                    .context("running BERT encoder")?;
                let logits = classifier
                    .forward(&hidden)
                    .context("running BERT classifier head")?;
                tensor_to_rows(&logits, length)
            }
            Backbone::Deberta { model, classifier } => {
                let token_type_ids = Tensor::zeros((1, length), DType::U32, &self.device)
                    .context("building token-type tensor")?;
                let attention_mask = Tensor::ones((1, length), DType::I64, &self.device)
                    .context("building attention mask")?;
                let hidden = model
                    .forward(&input, Some(token_type_ids), Some(attention_mask))
                    .context("running DeBERTa-v2 encoder")?;
                let logits = classifier
                    .forward(&hidden)
                    .context("running DeBERTa-v2 classifier head")?;
                tensor_to_rows(&logits, length)
            }
        }
    }
}

/// A detector wrapper around an [`EmbeddingModel`].
///
/// Attach it to an engine with [`Engine::with_detector`](crate::Engine::with_detector). Detection
/// runs the model once per document; an inference error yields no findings from this detector, so
/// use [`EmbeddingDetector::try_detect`] when errors need to be reported by the caller.
pub struct EmbeddingDetector {
    model: EmbeddingModel,
}

impl EmbeddingDetector {
    /// Load a model from the local cache; weights must already be downloaded.
    ///
    /// # Errors
    ///
    /// Returns an error if model files are missing or cannot be loaded.
    pub fn load(store: &ModelStore, model: ModelId) -> Result<Self> {
        Ok(Self {
            model: EmbeddingModel::load(store, model)?,
        })
    }

    /// Wrap an already-loaded model.
    #[must_use]
    pub fn from_model(model: EmbeddingModel) -> Self {
        Self { model }
    }

    /// The wrapped model.
    #[must_use]
    pub fn model(&self) -> &EmbeddingModel {
        &self.model
    }

    /// Run inference and surface errors to the caller.
    ///
    /// # Errors
    ///
    /// Returns an error if tokenization or model inference fails.
    pub fn try_detect(&self, text: &str) -> Result<Vec<Finding>> {
        self.model.detect(text)
    }
}

impl Detector for EmbeddingDetector {
    fn name(&self) -> &'static str {
        self.model.model_id().as_str()
    }

    fn detect(&self, context: &AnalysisContext<'_>) -> Vec<Finding> {
        self.model.detect(context.text()).unwrap_or_default()
    }
}

fn parse_labels(config: &Value) -> Result<Vec<String>> {
    let mut labels: Vec<(usize, String)> = Vec::new();
    if let Some(map) = config.get("id2label").and_then(Value::as_object) {
        for (key, value) in map {
            let index = key
                .parse::<usize>()
                .with_context(|| format!("invalid id2label key {key:?}"))?;
            let label = value
                .as_str()
                .ok_or_else(|| anyhow!("id2label value for {key} is not a string"))?;
            labels.push((index, label.to_owned()));
        }
    } else if let Some(map) = config.get("label2id").and_then(Value::as_object) {
        for (label, value) in map {
            let raw_index = value
                .as_u64()
                .ok_or_else(|| anyhow!("label2id value for {label:?} is not an integer"))?;
            let index = usize::try_from(raw_index)
                .with_context(|| format!("label2id value out of range for {label:?}"))?;
            labels.push((index, label.to_owned()));
        }
    } else {
        bail!("model config has no id2label or label2id mapping");
    }
    if labels.is_empty() {
        bail!("model config has an empty label mapping");
    }
    labels.sort_by_key(|(index, _)| *index);
    let count = labels.len();
    let mut result = vec![String::new(); count];
    for (expected, (index, label)) in labels.into_iter().enumerate() {
        if expected != index {
            bail!("model label ids are not contiguous from 0");
        }
        result[expected] = label;
    }
    Ok(result)
}

fn parse_tag(label: &str) -> Option<(char, &str)> {
    let trimmed = label.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("O") {
        return None;
    }
    let (prefix, name) = trimmed.split_once('-')?;
    let prefix = prefix.chars().next()?.to_ascii_uppercase();
    if !matches!(prefix, 'B' | 'I' | 'L' | 'E' | 'S' | 'U') {
        return None;
    }
    Some((prefix, name))
}

#[derive(Clone, Debug)]
struct DecodedSpan {
    raw_entity: String,
    canonical: EntityType,
    start: usize,
    end: usize,
    scores: Vec<f32>,
}

fn close_span(current: &mut Option<DecodedSpan>, output: &mut Vec<DecodedSpan>) {
    if let Some(span) = current.take() {
        output.push(span);
    }
}

fn softmax(values: &[f32]) -> Vec<f32> {
    let max = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let mut sum = 0.0_f32;
    let mut probabilities = Vec::with_capacity(values.len());
    for value in values {
        let exponential = (value - max).exp();
        probabilities.push(exponential);
        sum += exponential;
    }
    if sum > 0.0 {
        for probability in &mut probabilities {
            *probability /= sum;
        }
    }
    probabilities
}

fn argmax(values: &[f32]) -> Result<(usize, f32)> {
    let mut best_index = None;
    let mut best_value = f32::NEG_INFINITY;
    for (index, value) in values.iter().enumerate() {
        if value.is_finite() && (best_index.is_none() || *value > best_value) {
            best_index = Some(index);
            best_value = *value;
        }
    }
    let index = best_index.ok_or_else(|| anyhow!("classifier produced no scores"))?;
    let total: f32 = values
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .sum();
    let score = if total > 0.0 {
        (best_value / total).clamp(0.0, 1.0)
    } else {
        0.0
    };
    Ok((index, score))
}

fn word_windows(words: &[Word], max_content: usize) -> Result<Vec<(usize, usize)>> {
    if words.is_empty() {
        return Ok(Vec::new());
    }
    if words.iter().any(|word| word.ids.len() > max_content) {
        bail!("a single tokenized word exceeds the model token window");
    }
    let total: usize = words.iter().map(|word| word.ids.len()).sum();
    if total <= max_content {
        return Ok(vec![(0, words.len())]);
    }
    let overlap_target = 32_usize.min(max_content / 4);
    let mut windows = Vec::new();
    let mut start = 0;
    loop {
        let mut end = start;
        let mut tokens = 0;
        while end < words.len() && tokens + words[end].ids.len() <= max_content {
            tokens += words[end].ids.len();
            end += 1;
        }
        if end == start {
            bail!("empty model token window");
        }
        windows.push((start, end));
        if end == words.len() {
            break;
        }
        let mut next_start = end;
        let mut overlap = 0;
        while next_start > start + 1 {
            let previous = next_start - 1;
            let additional = words[previous].ids.len();
            if overlap + additional > overlap_target {
                break;
            }
            overlap += additional;
            next_start = previous;
        }
        if next_start <= start {
            next_start = (start + 1).min(end);
        }
        start = next_start;
    }
    Ok(windows)
}

fn trim_span_bytes(text: &str, start: usize, end: usize) -> Option<(usize, usize)> {
    let mut start = start.min(text.len());
    let mut end = end.min(text.len());
    if start >= end || !text.is_char_boundary(start) || !text.is_char_boundary(end) {
        return None;
    }
    while start < end {
        let character = text[start..end].chars().next()?;
        if character.is_whitespace() {
            start += character.len_utf8();
        } else {
            break;
        }
    }
    while end > start {
        let character = text[start..end].chars().next_back()?;
        if character.is_whitespace() {
            end -= character.len_utf8();
        } else {
            break;
        }
    }
    (start < end).then_some((start, end))
}

fn tensor_to_rows(logits: &Tensor, expected_length: usize) -> Result<Vec<Vec<f32>>> {
    let squeezed = logits
        .squeeze(0)
        .context("squeezing batch dimension from classifier output")?
        .to_dtype(DType::F32)
        .context("converting classifier output to f32")?;
    if squeezed.dims().first().copied() != Some(expected_length) {
        bail!(
            "classifier output has shape {:?}, expected first dimension {expected_length}",
            squeezed.dims()
        );
    }
    squeezed
        .to_vec2::<f32>()
        .context("reading classifier output")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_id2label_and_bio_prefixes() {
        let config: Value =
            serde_json::from_str(r#"{"id2label":{"0":"O","1":"B-PERSON","2":"I-PERSON"}}"#)
                .unwrap();
        assert_eq!(
            parse_labels(&config).unwrap(),
            vec!["O".to_owned(), "B-PERSON".to_owned(), "I-PERSON".to_owned()]
        );
        assert_eq!(parse_tag("B-PERSON"), Some(('B', "PERSON")));
        assert_eq!(parse_tag("O"), None);
        assert_eq!(parse_tag("nonsense"), None);
    }

    #[test]
    fn trims_word_offsets_and_groups_softmax() {
        assert_eq!(trim_span_bytes(" hello ", 0, 7), Some((1, 6)));
        let probabilities = softmax(&[1.0, 1.0]);
        assert!((probabilities[0] - 0.5).abs() < 1e-6);
        assert_eq!(argmax(&probabilities).unwrap().0, 0);
    }

    #[test]
    fn windows_cover_long_input() {
        let words = (0..20)
            .map(|_| Word {
                ids: vec![1, 2, 3],
                start: 0,
                end: 1,
            })
            .collect::<Vec<_>>();
        let windows = word_windows(&words, 12).unwrap();
        assert!(windows.len() > 1);
        assert_eq!(windows[0].0, 0);
        assert_eq!(windows.last().unwrap().1, 20);
    }
}
