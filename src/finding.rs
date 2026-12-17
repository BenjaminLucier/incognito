use crate::{EntityType, Span};

/// One piece of personal data found in a string.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    /// What kind of data it is.
    pub entity: EntityType,
    /// Where it is, as byte offsets into the string.
    pub span: Span,
    /// How confident the detector is, from 0.0 to 1.0.
    pub score: f32,
    /// The name of the detector that found it.
    pub detector: &'static str,
}

impl Finding {
    /// A finding of `entity` at `span`, with confidence `score`, made by `detector`.
    pub const fn new(entity: EntityType, span: Span, score: f32, detector: &'static str) -> Self {
        Self {
            entity,
            span,
            score,
            detector,
        }
    }
}
