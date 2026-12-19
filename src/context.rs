//! The analysis context shared by every detector during one engine run.
//!
//! The engine builds one [`DocumentContext`] and one [`Extensions`] store per document, runs any
//! [`ContextProvider`]s once, and passes a read-only [`AnalysisContext`] to each detector. Primary
//! detectors see no prior findings; later contextual detectors see findings from earlier passes.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::fmt;
use std::ops::Range;
use std::sync::Arc;

use crate::{Finding, Span};

/// Precomputed text structure shared by detectors: lines, sentences and whitespace tokens.
#[derive(Clone, Debug)]
pub struct DocumentContext {
    length: usize,
    lines: Vec<Range<usize>>,
    sentences: Vec<Range<usize>>,
    tokens: Vec<Range<usize>>,
}

impl DocumentContext {
    /// Build the index for `text` once per engine run.
    #[must_use]
    pub fn new(text: &str) -> Self {
        Self {
            length: text.len(),
            lines: line_ranges(text),
            sentences: sentence_ranges(text),
            tokens: token_ranges(text),
        }
    }

    /// Length of the document in bytes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.length
    }

    /// Whether the document is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.length == 0
    }

    /// Byte ranges of every line, including its trailing newline when present.
    #[must_use]
    pub fn lines(&self) -> &[Range<usize>] {
        &self.lines
    }

    /// Byte ranges of every heuristically split sentence, trimmed of outer whitespace.
    ///
    /// This is a lightweight punctuation splitter, not a linguistic sentence parser: a
    /// punctuation mark ends a sentence when followed by whitespace or the end of the text.
    #[must_use]
    pub fn sentences(&self) -> &[Range<usize>] {
        &self.sentences
    }

    /// Byte ranges of whitespace-delimited tokens.
    #[must_use]
    pub fn tokens(&self) -> &[Range<usize>] {
        &self.tokens
    }

    /// Byte range of the line containing `offset`, clamped to the document.
    #[must_use]
    pub fn line_bounds(&self, offset: usize) -> Range<usize> {
        let offset = offset.min(self.length);
        for range in &self.lines {
            if range.start <= offset && offset < range.end {
                return range.clone();
            }
        }
        self.lines.last().cloned().unwrap_or(0..0)
    }

    /// Byte range of the sentence containing `offset`, clamped to the document.
    #[must_use]
    pub fn sentence_bounds(&self, offset: usize) -> Range<usize> {
        let offset = offset.min(self.length);
        for range in &self.sentences {
            if range.start <= offset && offset < range.end {
                return range.clone();
            }
        }
        if let Some(range) = self
            .sentences
            .iter()
            .rev()
            .find(|range| range.start <= offset)
        {
            return range.clone();
        }
        self.sentences.first().cloned().unwrap_or(0..0)
    }

    /// Byte range of the whitespace token containing `offset`, if any.
    #[must_use]
    pub fn token_bounds(&self, offset: usize) -> Option<Range<usize>> {
        let offset = offset.min(self.length);
        self.tokens
            .iter()
            .find(|range| range.start <= offset && offset < range.end)
            .cloned()
    }
}

/// Typed values added to the context by [`ContextProvider`]s for detectors to read.
///
/// Values are stored by Rust type, so a future NLP engine, gazetteer or embedding provider can add
/// an extension without changing [`Detector`](crate::Detector) or [`AnalysisContext`]. Reading an
/// extension that was not installed returns `None`.
#[derive(Clone, Default)]
pub struct Extensions {
    values: HashMap<TypeId, Arc<dyn Any + Send + Sync>>,
}

impl Extensions {
    /// An empty extension store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert a typed value, replacing any value of the same type.
    pub fn insert<T: Any + Send + Sync>(&mut self, value: T) {
        self.values.insert(TypeId::of::<T>(), Arc::new(value));
    }

    /// Get a typed value previously inserted by a context provider.
    #[must_use]
    pub fn get<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.values
            .get(&TypeId::of::<T>())
            .and_then(|value| value.as_ref().downcast_ref::<T>())
    }

    /// Whether a value of type `T` is present.
    #[must_use]
    pub fn contains<T: Any + Send + Sync>(&self) -> bool {
        self.values.contains_key(&TypeId::of::<T>())
    }
}

impl fmt::Debug for Extensions {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Extensions")
            .field("len", &self.values.len())
            .finish()
    }
}

/// Builder passed to [`ContextProvider::augment`] before detectors run.
pub struct ContextBuilder<'a> {
    text: &'a str,
    document: &'a DocumentContext,
    extensions: &'a mut Extensions,
}

impl<'a> ContextBuilder<'a> {
    pub(crate) fn new(
        text: &'a str,
        document: &'a DocumentContext,
        extensions: &'a mut Extensions,
    ) -> Self {
        Self {
            text,
            document,
            extensions,
        }
    }

    /// The document text.
    #[must_use]
    pub fn text(&self) -> &'a str {
        self.text
    }

    /// The precomputed document structure.
    #[must_use]
    pub fn document(&self) -> &'a DocumentContext {
        self.document
    }

    /// Insert a typed extension for detectors to read from [`AnalysisContext::extension`].
    pub fn insert<T: Any + Send + Sync>(&mut self, value: T) {
        self.extensions.insert(value);
    }

    /// Read an extension already inserted by an earlier provider.
    #[must_use]
    pub fn extension<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.extensions.get::<T>()
    }
}

/// Adds optional shared data to the [`AnalysisContext`] before detectors run.
///
/// A provider runs once per document, before the primary detection pass. For example, a future
/// NLP engine could implement this trait and insert its token/lemma/NER artifact type as an
/// extension; detectors opt in with [`AnalysisContext::extension`].
pub trait ContextProvider: Send + Sync {
    /// A short name for this provider, used in diagnostics.
    fn name(&self) -> &'static str;

    /// Add data to the context for one document.
    fn augment(&self, builder: &mut ContextBuilder<'_>);
}

/// Read-only analysis state passed to every [`Detector`](crate::Detector).
///
/// It holds the text, a precomputed [`DocumentContext`], optional typed [`Extensions`], and the
/// findings produced by earlier passes (empty during the primary parallel pass).
pub struct AnalysisContext<'a> {
    text: &'a str,
    document: DocumentContext,
    extensions: Extensions,
    prior_findings: &'a [Finding],
}

impl<'a> AnalysisContext<'a> {
    /// A context for `text` with no extensions and no prior findings.
    ///
    /// This is convenient for calling a detector directly in a test or example. Inside an engine,
    /// the engine creates contexts with shared providers and prior findings.
    #[must_use]
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            document: DocumentContext::new(text),
            extensions: Extensions::new(),
            prior_findings: &[],
        }
    }

    pub(crate) fn with_parts(
        text: &'a str,
        document: DocumentContext,
        extensions: Extensions,
        prior_findings: &'a [Finding],
    ) -> Self {
        Self {
            text,
            document,
            extensions,
            prior_findings,
        }
    }

    /// The document text.
    #[must_use]
    pub fn text(&self) -> &'a str {
        self.text
    }

    /// The document text length in bytes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.text.len()
    }

    /// Whether the document text is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// The precomputed line, sentence and token index for the document.
    #[must_use]
    pub fn document(&self) -> &DocumentContext {
        &self.document
    }

    /// Read a typed extension installed by a [`ContextProvider`].
    #[must_use]
    pub fn extension<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.extensions.get::<T>()
    }

    /// Findings produced by earlier passes or detectors, in registration order.
    ///
    /// This is always empty in the primary parallel pass. A contextual detector added with
    /// [`Engine::with_contextual_detector`](crate::Engine::with_contextual_detector) sees all
    /// findings accumulated before it runs.
    #[must_use]
    pub fn prior_findings(&self) -> &[Finding] {
        self.prior_findings
    }

    /// Byte bounds of the line containing `offset`, including its trailing newline.
    #[must_use]
    pub fn line_bounds(&self, offset: usize) -> Range<usize> {
        self.document.line_bounds(offset)
    }

    /// The line containing `offset`, without its trailing newline.
    #[must_use]
    pub fn line_at(&self, offset: usize) -> &'a str {
        let bounds = self.document.line_bounds(offset);
        self.text[bounds].trim_end_matches(['\r', '\n'].as_slice())
    }

    /// Byte bounds of the sentence containing `offset`.
    #[must_use]
    pub fn sentence_bounds(&self, offset: usize) -> Range<usize> {
        self.document.sentence_bounds(offset)
    }

    /// The sentence containing `offset`.
    #[must_use]
    pub fn sentence_at(&self, offset: usize) -> &'a str {
        let bounds = self.document.sentence_bounds(offset);
        &self.text[bounds]
    }

    /// Text around `span`, extending up to `before` and `after` bytes and clamped to the document.
    ///
    /// Byte boundaries are moved outward to the nearest UTF-8 character boundaries.
    #[must_use]
    pub fn surrounding(&self, span: Span, before: usize, after: usize) -> &'a str {
        let length = self.text.len();
        let span_start = span.start().min(length);
        let span_end = span.end().min(length).max(span_start);
        let start = floor_char_boundary(self.text, span_start.saturating_sub(before));
        let end = ceil_char_boundary(self.text, span_end.saturating_add(after).min(length));
        &self.text[start..end.max(start)]
    }
}

fn line_ranges(text: &str) -> Vec<Range<usize>> {
    let bytes = text.as_bytes();
    let mut ranges = Vec::new();
    let mut start = 0;
    for (index, byte) in bytes.iter().enumerate() {
        if *byte == b'\n' {
            ranges.push(start..index + 1);
            start = index + 1;
        }
    }
    if start < text.len() || text.is_empty() {
        ranges.push(start..text.len());
    }
    ranges
}

fn token_ranges(text: &str) -> Vec<Range<usize>> {
    let mut tokens = Vec::new();
    let mut start = None;
    for (index, character) in text.char_indices() {
        if character.is_whitespace() {
            if let Some(token_start) = start.take() {
                tokens.push(token_start..index);
            }
        } else if start.is_none() {
            start = Some(index);
        }
    }
    if let Some(token_start) = start {
        tokens.push(token_start..text.len());
    }
    tokens
}

fn sentence_ranges(text: &str) -> Vec<Range<usize>> {
    let mut cuts = vec![0usize];
    for (index, character) in text.char_indices() {
        if matches!(character, '.' | '!' | '?') {
            let end = index + character.len_utf8();
            let next_is_boundary = text[end..].chars().next().is_none_or(char::is_whitespace);
            if next_is_boundary && cuts.last().is_none_or(|last| *last < end) {
                cuts.push(end);
            }
        }
    }
    if cuts.last() != Some(&text.len()) {
        cuts.push(text.len());
    }
    let mut sentences = Vec::new();
    for pair in cuts.windows(2) {
        if let Some(range) = trimmed_range(text, pair[0], pair[1]) {
            sentences.push(range);
        }
    }
    if sentences.is_empty() {
        sentences.push(0..text.len());
    }
    sentences
}

fn trimmed_range(text: &str, start: usize, end: usize) -> Option<Range<usize>> {
    let mut trimmed_start = start;
    while trimmed_start < end {
        let character = text[trimmed_start..end].chars().next()?;
        if character.is_whitespace() {
            trimmed_start += character.len_utf8();
        } else {
            break;
        }
    }
    let mut trimmed_end = end;
    while trimmed_end > trimmed_start {
        let character = text[trimmed_start..trimmed_end].chars().next_back()?;
        if character.is_whitespace() {
            trimmed_end -= character.len_utf8();
        } else {
            break;
        }
    }
    (trimmed_start < trimmed_end).then_some(trimmed_start..trimmed_end)
}

fn floor_char_boundary(text: &str, mut index: usize) -> usize {
    index = index.min(text.len());
    while index > 0 && !text.is_char_boundary(index) {
        index -= 1;
    }
    index
}

fn ceil_char_boundary(text: &str, mut index: usize) -> usize {
    index = index.min(text.len());
    while index < text.len() && !text.is_char_boundary(index) {
        index += 1;
    }
    index
}
