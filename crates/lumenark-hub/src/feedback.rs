//! Requests for what visitors say about the photos of a gallery.

use chrono::{DateTime, Utc};
use lumenark_core::{ColorLabel, Contribution, FeedbackKind, FeedbackValue};
use reqwest::Method;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::client::shorten;
use crate::{HubClient, HubError};

/// The Hub sends everything at once.
const MAX_ANSWER_BYTES: usize = 32 * 1024 * 1024;
/// Longest texts that the Hub accepts from visitors, in characters.
const MAX_AUTHOR: usize = 80;
const MAX_COMMENT: usize = 2000;

#[derive(Deserialize)]
struct Answer {
    comments: Vec<Entry<Comment>>,
    ratings: Vec<Entry<Rating>>,
    color_tags: Vec<Entry<Color>>,
}

/// What all kinds have in common.
#[derive(Deserialize)]
struct Entry<T> {
    id: Uuid,
    photo_id: Uuid,
    author_name: String,
    #[serde(alias = "created_at")]
    updated_at: DateTime<Utc>,
    #[serde(alias = "tombstone")]
    hidden: bool,
    #[serde(flatten)]
    value: T,
}

#[derive(Deserialize)]
struct Comment {
    body: String,
}

#[derive(Deserialize)]
struct Rating {
    value: i64,
}

#[derive(Deserialize)]
struct Color {
    color: String,
}

impl<T> Entry<T> {
    /// Values that this version does not know are left out.
    fn read(self, to_value: impl Fn(T) -> Option<FeedbackValue>) -> Option<Contribution> {
        Some(Contribution {
            id: self.id,
            photo: self.photo_id,
            author: shorten(self.author_name.trim(), MAX_AUTHOR),
            value: to_value(self.value)?,
            time: self.updated_at,
            is_hidden: self.hidden,
        })
    }
}

/// Without control characters, except for new lines.
fn comment(text: &str) -> FeedbackValue {
    let text = text.replace("\r\n", "\n");
    let shown = |c: &char| *c == '\n' || !c.is_control();
    let text: String = text.chars().filter(shown).take(MAX_COMMENT).collect();
    FeedbackValue::Comment(text.trim().to_string())
}

impl HubClient {
    /// Everything that visitors said with a link, also what is hidden.
    pub async fn feedback(&self, share: Uuid) -> Result<Vec<Contribution>, HubError> {
        let request = self.with_auth(Method::GET, &format!("shares/{share}/contributions"))?;
        let answer: Answer = self.ask_much(request, MAX_ANSWER_BYTES).await?;
        let comments = answer.comments.into_iter();
        let comments = comments.filter_map(|entry| entry.read(|value| Some(comment(&value.body))));
        let ratings = answer.ratings.into_iter().filter_map(|entry| {
            entry.read(|value| {
                let stars = u8::try_from(value.value).ok()?;
                (1..=5)
                    .contains(&stars)
                    .then_some(FeedbackValue::Rating(stars))
            })
        });
        let colors = answer.color_tags.into_iter().filter_map(|entry| {
            entry.read(|value| ColorLabel::from_name(&value.color).map(FeedbackValue::Color))
        });
        Ok(comments.chain(ratings).chain(colors).collect())
    }

    /// Hide a contribution from all visitors, or show it again.
    pub async fn hide_feedback(
        &self,
        kind: FeedbackKind,
        id: Uuid,
        is_hidden: bool,
    ) -> Result<(), HubError> {
        let kind = match kind {
            FeedbackKind::Comment => "comments",
            FeedbackKind::Rating => "ratings",
            FeedbackKind::Color => "color_tags",
        };
        let request = self.with_auth(Method::PATCH, &format!("contributions/{kind}/{id}"))?;
        self.check(request.json(&json!({"hidden": is_hidden})))
            .await
    }
}
