use std::ops::Range;

/// A half-open range of bytes in a string: `start..end`.
///
/// A span is meaningful only against the string it was found in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Span {
    start: usize,
    end: usize,
}

impl Span {
    /// A span from `start` to `end`.
    ///
    /// # Panics
    ///
    /// Panics if `start` is after `end`.
    pub const fn new(start: usize, end: usize) -> Self {
        assert!(start <= end, "a span's start is after its end");
        Self { start, end }
    }

    /// The first byte.
    pub const fn start(self) -> usize {
        self.start
    }

    /// One past the last byte.
    pub const fn end(self) -> usize {
        self.end
    }

    /// The length in bytes.
    pub const fn len(self) -> usize {
        self.end - self.start
    }

    /// Whether the span covers no bytes.
    pub const fn is_empty(self) -> bool {
        self.start == self.end
    }

    /// The part of `text` the span covers.
    ///
    /// # Panics
    ///
    /// Panics if the span is past the end of `text` or either offset is not on a UTF-8 character
    /// boundary.
    pub fn text(self, text: &str) -> &str {
        &text[self.start..self.end]
    }
}

impl From<Range<usize>> for Span {
    fn from(range: Range<usize>) -> Self {
        Self::new(range.start, range.end)
    }
}

impl From<Span> for Range<usize> {
    fn from(span: Span) -> Self {
        span.start..span.end
    }
}
