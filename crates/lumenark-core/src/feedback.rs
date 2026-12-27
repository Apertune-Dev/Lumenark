//! What visitors of galleries say about photos (ADR-056).
//!
//! It is never mixed with the user's own ratings, labels, and comments. So it cannot get into
//! sidecars or exports, unless the user takes over a value.

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{ColorLabel, FeedbackChoice};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FeedbackKind {
    Comment,
    Rating,
    Color,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FeedbackValue {
    Comment(String),
    /// 1 to 5 stars.
    Rating(u8),
    Color(ColorLabel),
}

impl FeedbackValue {
    pub fn kind(&self) -> FeedbackKind {
        match self {
            Self::Comment(_) => FeedbackKind::Comment,
            Self::Rating(_) => FeedbackKind::Rating,
            Self::Color(_) => FeedbackKind::Color,
        }
    }
}

impl FeedbackChoice {
    pub fn includes(self, kind: FeedbackKind) -> bool {
        match kind {
            FeedbackKind::Comment => self.comments,
            FeedbackKind::Rating | FeedbackKind::Color => self.ratings,
        }
    }
}

/// A comment, rating, or color mark, as the Hub knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contribution {
    pub id: Uuid,
    /// What the Hub calls the photo.
    pub photo: Uuid,
    /// The name that the visitor entered. Nobody checks it.
    pub author: String,
    pub value: FeedbackValue,
    pub time: DateTime<Utc>,
    /// Visitors do not see it any more. The visitor can have deleted it.
    pub is_hidden: bool,
}

/// A contribution to a photo of this catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feedback {
    pub id: Uuid,
    pub gallery: Uuid,
    pub author: String,
    pub value: FeedbackValue,
    pub time: DateTime<Utc>,
    /// The user hid it here, and can show it again.
    pub is_hidden: bool,
    pub is_new: bool,
}
