//! Requests for projects that several computers share.

use chrono::{DateTime, Utc};
use lumenark_core::{
    MemberRights, NewSharedChange, SHARED_VALUE_VERSION, SharedChange, SharedKind, SharedOutcome,
    SharedValue,
};
use reqwest::Method;
use reqwest::header::CONTENT_TYPE;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::client::{TOO_MUCH, normalize_code, shorten, time_to_send};
use crate::{HubClient, HubError, PairingCode};

/// Most changes that the Hub accepts at once.
pub const MAX_CHANGES: usize = 500;
/// Most bytes of changes to send at once. Single ones with painted masks can be larger.
pub const MAX_CHANGE_BYTES: usize = 8 * 1024 * 1024;
/// Most bytes that the Hub accepts in a request with changes, unless it has another limit.
const MAX_REQUEST_BYTES: usize = 32 * 1024 * 1024;
/// Most changes to ask for at once. Less if they are too large.
pub const MAX_PAGE: usize = 200;
/// More than any single change, with everything around it.
pub(crate) const MAX_PAGE_BYTES: usize = 64 * 1024 * 1024;
/// Longest name of a project that the Hub accepts, in characters.
const MAX_NAME: usize = 200;

/// A project of the Hub that the user can sync.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubProject {
    pub id: Uuid,
    pub name: String,
    pub rights: MemberRights,
    pub has_originals: bool,
    /// Whether a photo that somebody removes takes the files with it that others received.
    pub deletes_files: bool,
    /// Whether the Hub knows what each member may do. Otherwise, all of them can edit.
    pub has_member_rights: bool,
}

/// Somebody else who can use a project, with all of their computers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubMember {
    /// The user.
    pub id: Uuid,
    /// The key that they joined with, which stands for all of them in requests.
    pub key: Uuid,
    pub name: String,
    pub rights: MemberRights,
    pub since: DateTime<Utc>,
}

/// Changes in the order of the Hub.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChangePage {
    pub changes: Vec<SharedChange>,
    /// Ask for the ones after this next.
    pub cursor: i64,
    pub has_more: bool,
}

#[derive(Deserialize)]
struct Project {
    id: Uuid,
    name: String,
    /// Early Hubs have none. All members can edit there.
    role: Option<String>,
    original_sync_enabled: bool,
    #[serde(default)]
    propagate_file_deletion: bool,
}

#[derive(Deserialize)]
struct Member {
    key_id: Uuid,
    /// Early Hubs have none, and each computer is a member.
    user_id: Option<Uuid>,
    #[serde(default)]
    key_label: String,
    #[serde(default)]
    display_name: String,
    role: Option<String>,
    added_at: DateTime<Utc>,
}

#[derive(Deserialize)]
struct ProjectId {
    project_id: Uuid,
}

#[derive(Deserialize)]
struct Page {
    changes: Vec<Change>,
    cursor: i64,
}

#[derive(Deserialize)]
struct Change {
    seq: i64,
    id: Uuid,
    record_id: Uuid,
    record_type: String,
    #[serde(default)]
    field: Option<String>,
    #[serde(default)]
    author_display_name: String,
    client_timestamp: DateTime<Utc>,
    schema_version: u32,
    #[serde(default)]
    payload: Payload,
    #[serde(default)]
    tombstone: bool,
    #[serde(default)]
    delete_files: bool,
}

#[derive(Default, Deserialize)]
struct Payload {
    #[serde(default)]
    value: Value,
    #[serde(default)]
    details: Option<Value>,
}

#[derive(Deserialize)]
struct Pushed {
    results: Vec<PushResult>,
}

#[derive(Deserialize)]
struct PushResult {
    id: Uuid,
    status: String,
    #[serde(default)]
    seq: Option<i64>,
    #[serde(default)]
    message: String,
}

impl Project {
    fn read(self) -> HubProject {
        HubProject {
            id: self.id,
            name: self.name,
            rights: rights_of(self.role.as_deref()),
            has_originals: self.original_sync_enabled,
            deletes_files: self.propagate_file_deletion,
            has_member_rights: self.role.is_some(),
        }
    }
}

fn rights_of(role: Option<&str>) -> MemberRights {
    match role {
        Some("owner") => MemberRights::Owner,
        Some("edit") | None => MemberRights::Edit,
        Some("comment+rate") => MemberRights::CommentAndRate,
        // Also those of later versions. The Hub checks them anyway.
        _ => MemberRights::View,
    }
}

/// The Hub has no owner to choose, because there is one already.
fn role_of(rights: MemberRights) -> &'static str {
    match rights {
        MemberRights::View => "view",
        MemberRights::CommentAndRate => "comment+rate",
        MemberRights::Edit | MemberRights::Owner => "edit",
    }
}

impl Member {
    fn read(self) -> HubMember {
        let name = if self.display_name.trim().is_empty() {
            &self.key_label
        } else {
            &self.display_name
        };
        HubMember {
            id: self.user_id.unwrap_or(self.key_id),
            key: self.key_id,
            name: shorten(name, MAX_NAME),
            rights: rights_of(self.role.as_deref()),
            since: self.added_at,
        }
    }
}

impl Change {
    fn read(self) -> SharedChange {
        let kind = serde_json::from_value::<SharedKind>(self.record_type.into());
        SharedChange {
            id: self.id,
            seq: self.seq,
            record: self.record_id,
            kind: kind.ok(),
            field: self.field.unwrap_or_default(),
            value: (!self.tombstone).then_some(SharedValue {
                version: self.schema_version,
                value: self.payload.value,
                details: self.payload.details,
            }),
            author: shorten(&self.author_display_name, MAX_NAME),
            time: self.client_timestamp,
            deletes_files: self.delete_files,
        }
    }
}

fn change_json(change: &NewSharedChange) -> Value {
    let value = change.value.as_ref();
    let mut payload = json!({});
    if let Some(value) = value {
        payload["value"] = value.value.clone();
        if let Some(details) = &value.details {
            payload["details"] = details.clone();
        }
    }
    json!({
        "id": change.id,
        "record_id": change.record,
        "record_type": change.kind,
        "field": Some(&change.field).filter(|field| !field.is_empty()),
        "revision": change.revision,
        "client_timestamp": change.time,
        "schema_version": value.map_or(SHARED_VALUE_VERSION, |value| value.version),
        "payload": payload,
        "tombstone": value.is_none(),
    })
}

impl HubClient {
    /// The projects that the user has access to.
    pub async fn projects(&self) -> Result<Vec<HubProject>, HubError> {
        let request = self.with_auth(Method::GET, "projects")?;
        let projects: Vec<Project> = self.ask(request).await?;
        Ok(projects.into_iter().map(Project::read).collect())
    }

    /// Only the owner of the Hub can do this.
    pub async fn create_project(
        &self,
        name: &str,
        has_originals: bool,
    ) -> Result<HubProject, HubError> {
        let body = json!({
            "name": shorten(name, MAX_NAME),
            "original_sync_enabled": has_originals,
            "propagate_file_deletion": false,
        });
        let request = self.with_auth(Method::POST, "projects")?.json(&body);
        self.ask::<Project>(request).await.map(Project::read)
    }

    pub async fn rename_project(&self, id: Uuid, name: &str) -> Result<(), HubError> {
        let request = self.with_auth(Method::PATCH, &format!("projects/{id}"))?;
        let body = json!({"name": shorten(name, MAX_NAME)});
        self.check(request.json(&body)).await
    }

    /// Stop sharing for everybody. Nothing is deleted on any computer.
    pub async fn delete_project(&self, id: Uuid) -> Result<(), HubError> {
        let request = self.with_auth(Method::DELETE, &format!("projects/{id}"))?;
        self.check(request).await
    }

    pub async fn project(&self, id: Uuid) -> Result<HubProject, HubError> {
        let request = self.with_auth(Method::GET, &format!("projects/{id}"))?;
        self.ask::<Project>(request).await.map(Project::read)
    }

    /// Whether removed photos take the files with them that others received. Counts for photos
    /// that are removed from now on. Only the owner can change it.
    pub async fn set_deletes_files(&self, id: Uuid, deletes_files: bool) -> Result<(), HubError> {
        let request = self.with_auth(Method::PATCH, &format!("projects/{id}"))?;
        let body = json!({"propagate_file_deletion": deletes_files});
        self.check(request.json(&body)).await
    }

    /// A code that one other person can join a project with.
    pub async fn invite(&self, id: Uuid, rights: MemberRights) -> Result<PairingCode, HubError> {
        let request = self.with_auth(Method::POST, &format!("projects/{id}/invite-codes"))?;
        self.ask(request.json(&json!({"role": role_of(rights)})))
            .await
    }

    /// Join a project as somebody who the Hub knows already. Returns its ID.
    pub async fn accept_invitation(&self, code: &str) -> Result<Uuid, HubError> {
        let request = self.with_auth(Method::POST, "projects/invitations/redeem")?;
        let request = request.json(&json!({"code": normalize_code(code)}));
        let joined = self.ask::<ProjectId>(request).await?;
        Ok(joined.project_id)
    }

    /// Everybody who was invited to a project and joined it. The owner is not one of them.
    pub async fn members(&self, id: Uuid) -> Result<Vec<HubMember>, HubError> {
        let request = self.with_auth(Method::GET, &format!("projects/{id}/collaborators"))?;
        let members: Vec<Member> = self.ask(request).await?;
        let mut found: Vec<HubMember> = Vec::new();
        for member in members.into_iter().map(Member::read) {
            // There can be one for each of their computers.
            if found.iter().all(|other| other.id != member.id) {
                found.push(member);
            }
        }
        Ok(found)
    }

    pub async fn set_member_rights(
        &self,
        id: Uuid,
        member: &HubMember,
        rights: MemberRights,
    ) -> Result<(), HubError> {
        let path = format!("projects/{id}/collaborators/{}", member.key);
        let request = self.with_auth(Method::PATCH, &path)?;
        self.check(request.json(&json!({"role": role_of(rights)})))
            .await
    }

    /// Take the access to a project from a member, immediately.
    pub async fn remove_member(&self, id: Uuid, member: &HubMember) -> Result<(), HubError> {
        let path = format!("projects/{id}/collaborators/{}", member.key);
        self.check(self.with_auth(Method::DELETE, &path)?).await
    }

    /// Stop being a member of a project, with all computers of the user.
    pub async fn leave_project(&self, id: Uuid) -> Result<(), HubError> {
        let request = self.with_auth(Method::DELETE, &format!("projects/{id}/membership"))?;
        self.check(request).await
    }

    /// The changes after a number. `limit` is how many to ask for, and is adapted to their size.
    pub async fn changes(
        &self,
        project: Uuid,
        since: i64,
        limit: &mut usize,
    ) -> Result<ChangePage, HubError> {
        *limit = (*limit).clamp(1, MAX_PAGE);
        loop {
            let path = format!("projects/{project}/changes?since={since}&limit={limit}");
            let request = self.with_auth(Method::GET, &path)?;
            match self.ask_long::<Page>(request, MAX_PAGE_BYTES).await {
                Ok(page) => {
                    let has_more = page.changes.len() >= *limit;
                    *limit = (*limit * 2).min(MAX_PAGE);
                    return Ok(ChangePage {
                        has_more,
                        cursor: page.cursor,
                        changes: page.changes.into_iter().map(Change::read).collect(),
                    });
                }
                Err(HubError::Hub(text)) if text == TOO_MUCH && *limit > 1 => {
                    *limit = (*limit / 4).max(1);
                }
                Err(e) => return Err(e),
            }
        }
    }

    /// Send changes, in several parts if they are too large together. `cursor` is the last one that
    /// this computer knows. After a problem, there are only outcomes for those before it.
    pub async fn send_changes(
        &self,
        project: Uuid,
        cursor: i64,
        changes: &[NewSharedChange],
    ) -> Result<Vec<(Uuid, SharedOutcome)>, HubError> {
        let mut outcomes = Vec::new();
        let mut rest = changes;
        let mut count = changes.len();
        while !rest.is_empty() {
            count = count.min(rest.len());
            let (part, later) = rest.split_at(count);
            match self.send_part(project, cursor, part).await {
                Ok(new) => outcomes.extend(new),
                Err(HubError::TooLarge) if count > 1 => {
                    count = count.div_ceil(2);
                    continue;
                }
                Err(HubError::TooLarge) => {
                    let problem = "Too large for the Hub, or for a server in front of it";
                    outcomes.push((part[0].id, SharedOutcome::Refused(problem.into())));
                }
                Err(e) if outcomes.is_empty() => return Err(e),
                Err(_) => break,
            }
            rest = later;
            count *= 2;
        }
        Ok(outcomes)
    }

    async fn send_part(
        &self,
        project: Uuid,
        cursor: i64,
        changes: &[NewSharedChange],
    ) -> Result<Vec<(Uuid, SharedOutcome)>, HubError> {
        let body = json!({
            "base_cursor": cursor,
            "changes": changes.iter().map(change_json).collect::<Vec<_>>(),
        });
        let body = body.to_string();
        if body.len() > MAX_REQUEST_BYTES {
            // Others could not receive it, even if this Hub is configured to accept it.
            return Err(HubError::TooLarge);
        }
        let request = self
            .with_auth(Method::POST, &format!("projects/{project}/changes"))?
            .header(CONTENT_TYPE, "application/json")
            .timeout(time_to_send(body.len()))
            .body(body);
        let pushed: Pushed = self.ask(request).await?;
        let outcomes = pushed.results.into_iter().filter_map(|result| {
            let outcome = match result.status.as_str() {
                "accepted" => SharedOutcome::Accepted(result.seq),
                "duplicate" => SharedOutcome::Accepted(None),
                "conflict" => SharedOutcome::Conflict,
                "forbidden" => {
                    SharedOutcome::Refused("You do not have the permission to change this".into())
                }
                "invalid" => SharedOutcome::Refused(shorten(&result.message, 200)),
                _ => return None,
            };
            Some((result.id, outcome))
        });
        Ok(outcomes.collect())
    }

    /// Get told when projects have something new.
    pub async fn events(&self) -> Result<HubEvents, HubError> {
        let request = self.with_auth(Method::GET, "events")?;
        // The connection stays open, so there is no limit for all of it.
        let response = self.stream(request).await?;
        Ok(HubEvents {
            client: self.clone(),
            response,
            text: Vec::new(),
            name: String::new(),
        })
    }
}

/// What the Hub says that is new. It never has the content, only where to ask for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HubEvent {
    /// The number of the last change of a project. Comes for each one when connecting, too.
    Changes { project: Uuid, last: i64 },
    /// Somebody needs a file that this computer could have.
    FileRequested { project: Uuid, request: Uuid },
    /// A file that the user has asked for can be downloaded.
    FileReady { project: Uuid, request: Uuid },
    /// The user can do more or less in a project than before, or not see it any more.
    Membership { project: Uuid },
    /// Visitors of a gallery left something.
    Feedback { share: Uuid },
}

#[derive(Deserialize)]
struct EventData {
    project_id: Option<Uuid>,
    share_id: Option<Uuid>,
    request_id: Option<Uuid>,
    seq: Option<i64>,
}

impl HubEvent {
    /// `None` for those of later versions.
    fn read(name: &str, data: &[u8]) -> Option<Self> {
        let data: EventData = serde_json::from_slice(data).ok()?;
        Some(match name {
            "head" | "changes" => Self::Changes {
                project: data.project_id?,
                last: data.seq?,
            },
            "file_requested" => Self::FileRequested {
                project: data.project_id?,
                request: data.request_id?,
            },
            "file_ready" => Self::FileReady {
                project: data.project_id?,
                request: data.request_id?,
            },
            "membership" => Self::Membership {
                project: data.project_id?,
            },
            "feedback" => Self::Feedback {
                share: data.share_id?,
            },
            _ => return None,
        })
    }
}

/// An open connection on which the Hub says that something is new.
pub struct HubEvents {
    client: HubClient,
    response: reqwest::Response,
    /// What was received and not read yet.
    text: Vec<u8>,
    /// The kind of the event that is being received.
    name: String,
}

/// Longest message of the Hub. They have two short values.
const MAX_EVENT: usize = 64 * 1024;

impl HubEvents {
    /// Wait for the next event. Fails if the connection has ended. Events are lost until there is
    /// a new one.
    pub async fn next(&mut self) -> Result<HubEvent, HubError> {
        loop {
            while let Some(end) = self.text.iter().position(|byte| *byte == b'\n') {
                let line: Vec<_> = self.text.drain(..=end).collect();
                let line = line.trim_ascii();
                // Others are comments, which only keep the connection open.
                if line.is_empty() {
                    self.name.clear();
                } else if let Some(name) = line.strip_prefix(b"event:") {
                    self.name = String::from_utf8_lossy(name.trim_ascii()).into_owned();
                } else if let Some(data) = line.strip_prefix(b"data:")
                    && let Some(event) = HubEvent::read(&self.name, data)
                {
                    return Ok(event);
                }
            }
            if self.text.len() > MAX_EVENT {
                return Err(HubError::Hub(TOO_MUCH.into()));
            }
            let chunk = self.response.chunk().await;
            let chunk = chunk.map_err(|e| self.client.connection_error(&e))?;
            let chunk = chunk.ok_or_else(|| self.client.disconnected())?;
            self.text.extend_from_slice(&chunk);
        }
    }
}
