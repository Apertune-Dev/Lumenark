//! Files of shared projects. The Hub passes them on from one computer to another.

use std::io::Write;
use std::time::Duration;

use lumenark_core::SharedFileKind;
use reqwest::Method;
use reqwest::header::CONTENT_TYPE;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::client::TOO_MUCH;
use crate::project::{MAX_PAGE_BYTES, TIMEOUT};
use crate::{HubClient, HubError};

/// Largest file that the Hub accepts, unless its owner chose another limit.
pub const MAX_FILE_BYTES: u64 = 512 * 1024 * 1024;
/// Larger than any preview.
pub const MAX_PREVIEW_BYTES: u64 = 32 * 1024 * 1024;
/// Slower connections cannot send files.
const SLOWEST_BYTES_PER_SECOND: u64 = 50_000;

/// A file that somebody needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenFileRequest {
    pub id: Uuid,
    pub record: Uuid,
    pub kind: SharedFileKind,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileRequests {
    pub open: Vec<OpenFileRequest>,
    /// Whether the Hub has changes that this computer does not know.
    pub has_changes: bool,
}

#[derive(Deserialize)]
struct Request {
    id: Uuid,
    record_id: Uuid,
    /// Later Hubs can have more.
    file_kind: serde_json::Value,
}

#[derive(Deserialize)]
struct Page {
    changes: Vec<serde::de::IgnoredAny>,
    #[serde(default)]
    pending_file_requests: Vec<Request>,
}

#[derive(Deserialize)]
struct Created {
    id: Uuid,
}

impl HubClient {
    /// Ask the other members for a file. Returns the ID of the request.
    pub async fn request_file(
        &self,
        project: Uuid,
        record: Uuid,
        kind: SharedFileKind,
    ) -> Result<Uuid, HubError> {
        let request = self.with_auth(Method::POST, &format!("projects/{project}/file-requests"))?;
        let body = json!({"record_id": record, "file_kind": kind});
        let created: Created = self.ask(request.json(&body)).await?;
        Ok(created.id)
    }

    /// The files of a project that members wait for. `cursor` is the last change that this
    /// computer knows.
    pub async fn file_requests(
        &self,
        project: Uuid,
        cursor: i64,
    ) -> Result<FileRequests, HubError> {
        let path = format!("projects/{project}/changes?since={cursor}&limit=1");
        let request = self.with_auth(Method::GET, &path)?.timeout(TIMEOUT);
        // One change can be large.
        let page: Page = self.ask_much(request, MAX_PAGE_BYTES).await?;
        let open = page.pending_file_requests.into_iter().filter_map(|found| {
            Some(OpenFileRequest {
                id: found.id,
                record: found.record_id,
                kind: serde_json::from_value(found.file_kind).ok()?,
            })
        });
        Ok(FileRequests {
            open: open.collect(),
            has_changes: !page.changes.is_empty(),
        })
    }

    /// Send a file that somebody asked for. [`HubError::NotFound`] if nobody needs it any more.
    pub async fn send_file(&self, request: Uuid, bytes: Vec<u8>) -> Result<(), HubError> {
        let seconds = bytes.len() as u64 / SLOWEST_BYTES_PER_SECOND;
        let request = self
            .with_auth(Method::PUT, &format!("file-requests/{request}/file"))?
            .header(CONTENT_TYPE, "application/octet-stream")
            .timeout(TIMEOUT + Duration::from_secs(seconds))
            .body(bytes);
        self.check(request).await
    }

    /// Get a file that this computer has asked for. The Hub deletes its copy, so this works once,
    /// and [`HubError::NotFound`] comes after that. [`HubError::NotReady`] if nobody has sent it.
    pub async fn receive_file(
        &self,
        request: Uuid,
        max_bytes: u64,
        file: &mut (impl Write + Send),
    ) -> Result<(), HubError> {
        let request = self.with_auth(Method::GET, &format!("file-requests/{request}/file"))?;
        // There is no limit for all of it, only for breaks.
        let mut response = self.stream(request).await?;
        let expected = response.content_length();
        let mut received = 0;
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|e| self.connection_error(&e))?
        {
            received += chunk.len() as u64;
            if received > max_bytes {
                return Err(HubError::Hub(TOO_MUCH.into()));
            }
            file.write_all(&chunk)
                .map_err(|e| HubError::Local(format!("Cannot store a file: {e}")))?;
        }
        if expected.is_some_and(|expected| expected != received) {
            return Err(self.disconnected());
        }
        Ok(())
    }

    /// Nobody has to send a file any more. It can be gone already.
    pub async fn cancel_file_request(&self, request: Uuid) -> Result<(), HubError> {
        let request = self.with_auth(Method::DELETE, &format!("file-requests/{request}"))?;
        match self.check(request).await {
            Err(HubError::NotFound) => Ok(()),
            result => result,
        }
    }
}
