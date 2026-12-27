//! Galleries that show photos to visitors through a Lumenark Hub (ADR-056).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{ImageFormat, ImageId, OutputSharpening, WatermarkConfig};

/// What visitors may do. Each right includes those before it. Nobody can edit photos.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum VisitorRights {
    #[default]
    View,
    Comment,
    CommentAndRate,
}

impl VisitorRights {
    pub const ALL: [Self; 3] = [Self::View, Self::Comment, Self::CommentAndRate];

    pub fn name(self) -> &'static str {
        match self {
            Self::View => "View",
            Self::Comment => "Comment",
            Self::CommentAndRate => "Comment and rate",
        }
    }
}

/// Which contributions of visitors come back into Lumenark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FeedbackChoice {
    pub comments: bool,
    /// Stars and color marks.
    pub ratings: bool,
}

impl Default for FeedbackChoice {
    fn default() -> Self {
        Self {
            comments: true,
            ratings: true,
        }
    }
}

impl FeedbackChoice {
    /// Only what visitors may do.
    pub fn within(self, rights: VisitorRights) -> Self {
        Self {
            comments: self.comments && rights >= VisitorRights::Comment,
            ratings: self.ratings && rights >= VisitorRights::CommentAndRate,
        }
    }
}

/// What is sent together with the pictures. Everything else stays on the computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryMetadata {
    pub title: bool,
    pub caption: bool,
    pub capture_time: bool,
    /// Camera, lens, and exposure.
    pub camera: bool,
    /// Creator and copyright. They are only in the pictures, because the Hub does not show them.
    pub copyright: bool,
    /// Never taken over from another gallery.
    pub location: bool,
}

impl Default for GalleryMetadata {
    fn default() -> Self {
        Self {
            title: true,
            caption: true,
            capture_time: true,
            camera: true,
            copyright: true,
            location: false,
        }
    }
}

/// The pictures of a gallery. Originals are never published.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GalleryPictures {
    /// JPEG or WebP. It stays the same, because the Hub would go on to show the previous format.
    pub format: ImageFormat,
    /// In pixels. Smaller photos keep their size.
    pub long_edge: u32,
    pub quality: u8,
    pub sharpening: Option<OutputSharpening>,
    /// Whether to show the JPEG of RAW and JPEG pairs, like the exports.
    pub uses_camera_jpeg: bool,
}

impl GalleryPictures {
    pub const LONG_EDGES: [u32; 4] = [1600, 2048, 2560, 4096];
}

impl Default for GalleryPictures {
    fn default() -> Self {
        Self {
            format: ImageFormat::Jpeg,
            long_edge: 2560,
            quality: 85,
            sharpening: None,
            uses_camera_jpeg: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GalleryState {
    /// Photos wait for being sent, or the link does not exist yet.
    Publishing,
    /// Like that, but the user has to continue.
    Paused,
    Ready,
    /// The link does not work any more. The gallery stays for the feedback.
    Ended,
}

/// A gallery that was published from this catalog.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gallery {
    pub id: Uuid,
    /// Address of the Hub, like `https://hub.example.com`.
    pub server: String,
    pub name: String,
    pub rights: VisitorRights,
    pub brings_back: FeedbackChoice,
    pub expires_at: DateTime<Utc>,
    pub metadata: GalleryMetadata,
    pub pictures: GalleryPictures,
    pub state: GalleryState,
    /// Why it is paused.
    pub problem: Option<String>,
    pub created_at: DateTime<Utc>,
    /// What the Hub calls the photos of the gallery, once it knows them.
    pub collection: Option<Uuid>,
    pub share: Option<Uuid>,
    /// The Hub only tells it once.
    pub link: Option<String>,
    /// All feedback is here, and there will be no more.
    #[serde(default)]
    pub has_all_feedback: bool,
}

impl Gallery {
    /// Whether visitors can still say something about the photos.
    pub fn is_open_for_feedback(&self, now: DateTime<Utc>) -> bool {
        self.state != GalleryState::Ended
            && self.expires_at > now
            && self.rights >= VisitorRights::Comment
    }

    /// Whether the Hub can have feedback that is not here.
    pub fn can_have_feedback(&self, now: DateTime<Utc>) -> bool {
        self.share.is_some()
            && (self.brings_back.comments || self.brings_back.ratings)
            && (self.is_open_for_feedback(now) || !self.has_all_feedback)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GalleryPhotoState {
    Waiting,
    Sent,
    Failed,
    /// Taken out of the gallery.
    Removed,
}

/// A photo of a gallery.
#[derive(Debug, Clone, PartialEq)]
pub struct GalleryPhoto {
    pub image: ImageId,
    /// For the user, also after the photo left the library.
    pub label: String,
    /// What the Hub calls it. A photo that is published again keeps it, and so its feedback.
    pub photo: Option<Uuid>,
    pub state: GalleryPhotoState,
    /// Why it failed.
    pub problem: Option<String>,
    /// Whether visitors can see a picture of it, maybe a previous one.
    pub is_shown: bool,
    /// That of its project, or the general one, when the user published it. The other photos of a
    /// gallery can have another one.
    pub watermark: Option<WatermarkConfig>,
    /// Changes each time the user publishes it, to tell answers about previous edits.
    pub revision: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_only_what_visitors_may_do_comes_back() {
        let all = FeedbackChoice::default();
        let of = |rights| {
            let choice = all.within(rights);
            (choice.comments, choice.ratings)
        };
        assert_eq!(of(VisitorRights::View), (false, false));
        assert_eq!(of(VisitorRights::Comment), (true, false));
        assert_eq!(of(VisitorRights::CommentAndRate), (true, true));
    }

    #[test]
    fn test_location_is_off_unless_chosen() {
        assert!(!GalleryMetadata::default().location);
        let old: GalleryMetadata = serde_json::from_str(r#"{"title": false}"#).unwrap();
        assert!(!old.title && !old.location);
    }
}
