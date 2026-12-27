//! Requests for galleries. The Hub knows them as a collection of photos and a share with a link.

use std::collections::BTreeMap;
use std::time::Duration;

use chrono::{DateTime, Utc};
use lumenark_core::VisitorRights;
use reqwest::Method;
use reqwest::header::CONTENT_TYPE;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::client::shorten;
use crate::{HubClient, HubError};

/// Largest picture that a Hub accepts, unless it is configured differently.
pub const MAX_PICTURE_BYTES: usize = 10 * 1024 * 1024;
/// For sending a picture with a slow connection.
const UPLOAD_TIMEOUT: Duration = Duration::from_secs(300);
/// Longest texts that the Hub accepts, in characters.
const MAX_NAME: usize = 200;
const MAX_TITLE: usize = 500;
const MAX_CAPTION: usize = 5000;

/// What the Hub knows about a photo. All of this is sent, so it contains only what the user chose.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NewPhoto {
    pub title: String,
    pub caption: String,
    pub capture_time: Option<DateTime<Utc>>,
    /// Shown below the picture with these names.
    pub metadata: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PictureFormat {
    Jpeg,
    Webp,
}

/// An encoded picture.
#[derive(Clone, PartialEq, Eq)]
pub struct SharePicture {
    pub format: PictureFormat,
    pub size: (u32, u32),
    pub bytes: Vec<u8>,
}

/// A link for visitors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewShare {
    pub collection: Uuid,
    pub rights: VisitorRights,
    pub expires_at: DateTime<Utc>,
    pub allows_location: bool,
    /// Names of the metadata that visitors see.
    pub fields: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatedShare {
    pub id: Uuid,
    /// The Hub never shows it again.
    pub link: String,
}

/// A link that exists. The Hub does not tell its address.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Share {
    pub id: Uuid,
    #[serde(rename = "collection_id")]
    pub collection: Uuid,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub revoked: bool,
}

#[derive(Deserialize)]
struct Created {
    id: Uuid,
}

#[derive(Deserialize)]
struct ShareAnswer {
    id: Uuid,
    url: String,
}

impl HubClient {
    /// Make room for the photos of a gallery.
    pub async fn create_collection(&self, name: &str) -> Result<Uuid, HubError> {
        let body = json!({"name": shorten(name, MAX_NAME)});
        let request = self.with_auth(Method::POST, "collections")?;
        let created: Created = self.ask(request.json(&body)).await?;
        Ok(created.id)
    }

    /// Add a photo without a picture. Visitors do not see it yet.
    pub async fn create_photo(&self, collection: Uuid, photo: &NewPhoto) -> Result<Uuid, HubError> {
        let mut body = json!({
            "title": shorten(&photo.title, MAX_TITLE),
            "caption": shorten(&photo.caption, MAX_CAPTION),
            "metadata": photo.metadata,
        });
        if let Some(time) = photo.capture_time {
            body["capture_time"] = json!(time);
        }
        let path = format!("collections/{collection}/photos");
        let request = self.with_auth(Method::POST, &path)?.json(&body);
        self.ask::<Created>(request).await.map(|photo| photo.id)
    }

    /// Send the picture of a photo, or replace it.
    pub async fn put_picture(&self, photo: Uuid, picture: &SharePicture) -> Result<(), HubError> {
        let (format, mime) = match picture.format {
            PictureFormat::Jpeg => ("jpeg", "image/jpeg"),
            PictureFormat::Webp => ("webp", "image/webp"),
        };
        let (width, height) = picture.size;
        let path =
            format!("photos/{photo}/rendition?format={format}&width={width}&height={height}");
        let request = self
            .with_auth(Method::PUT, &path)?
            .header(CONTENT_TYPE, mime)
            .timeout(UPLOAD_TIMEOUT)
            .body(picture.bytes.clone());
        self.check(request).await
    }

    /// Take a photo out of its gallery. It can be gone already.
    pub async fn delete_photo(&self, photo: Uuid) -> Result<(), HubError> {
        let request = self.with_auth(Method::DELETE, &format!("photos/{photo}"))?;
        gone(self.check(request).await)
    }

    pub async fn create_share(&self, share: &NewShare) -> Result<CreatedShare, HubError> {
        let body = json!({
            "collection_id": share.collection,
            "tier": tier(share.rights),
            "expires_at": share.expires_at,
            "allow_location": share.allows_location,
            "metadata_visibility": {"fields": share.fields},
        });
        let request = self.with_auth(Method::POST, "shares")?.json(&body);
        let answer: ShareAnswer = self.ask(request).await?;
        // Users open and send this, so it must not lead to another server.
        let is_path = answer.url.starts_with("/s/")
            && (answer.url[3..].chars()).all(|c| c.is_ascii_alphanumeric() || "-_".contains(c));
        if !is_path {
            return Err(HubError::Hub("Its answer has no link".into()));
        }
        Ok(CreatedShare {
            id: answer.id,
            link: format!("{}{}", self.address.origin(), answer.url),
        })
    }

    /// The links of the user that work, or that could work again with another end.
    pub async fn shares(&self) -> Result<Vec<Share>, HubError> {
        let mut shares: Vec<Share> = self.ask(self.with_auth(Method::GET, "shares")?).await?;
        shares.retain(|share| !share.revoked);
        Ok(shares)
    }

    pub async fn change_share(
        &self,
        share: Uuid,
        rights: VisitorRights,
        expires_at: DateTime<Utc>,
    ) -> Result<(), HubError> {
        let body: Value = json!({"tier": tier(rights), "expires_at": expires_at});
        let request = self.with_auth(Method::PATCH, &format!("shares/{share}"))?;
        self.check(request.json(&body)).await
    }

    /// Visitors cannot use the link any more, immediately.
    pub async fn end_share(&self, share: Uuid) -> Result<(), HubError> {
        let request = self.with_auth(Method::DELETE, &format!("shares/{share}"))?;
        gone(self.check(request).await)
    }
}

fn gone(result: Result<(), HubError>) -> Result<(), HubError> {
    match result {
        Err(HubError::NotFound) => Ok(()),
        result => result,
    }
}

fn tier(rights: VisitorRights) -> &'static str {
    match rights {
        VisitorRights::View => "read",
        VisitorRights::Comment => "comment",
        VisitorRights::CommentAndRate => "comment+rate",
    }
}
