//! Persistent security audit records for automation frontends.
//!
//! Edit history records photo states; it is not a record of who called an
//! automation tool. These records are append-only apart from finishing the
//! outcome of an attempt that was started before the operation.

use chrono::{DateTime, Utc};
use rusqlite::{OptionalExtension, Row, params};

use crate::error::CatalogError;
use crate::store::{Catalog, invalid_text};

pub const MAX_AUDIT_DETAIL_CHARS: usize = 4_096;

/// Bound audit text by Unicode characters without splitting a codepoint.
/// The ellipsis explicitly marks truncation of an individual field or detail.
pub fn bounded_audit_text(text: &str, max_chars: usize) -> String {
    let limit = max_chars.max(1);
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let mut bounded = text.chars().take(limit - 1).collect::<String>();
    bounded.push('…');
    bounded
}

/// Bound a complete audit detail to the shared protocol limit.
pub fn bounded_audit_detail(detail: &str) -> String {
    bounded_audit_text(detail, MAX_AUDIT_DETAIL_CHARS)
}

/// The state of one audited operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditOutcome {
    Started,
    Success,
    Partial,
    Error,
    Rejected,
    /// The process stopped before the outcome could be recorded.
    Unknown,
}

impl AuditOutcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Started => "started",
            Self::Success => "success",
            Self::Partial => "partial",
            Self::Error => "error",
            Self::Rejected => "rejected",
            Self::Unknown => "unknown",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        [
            Self::Started,
            Self::Success,
            Self::Partial,
            Self::Error,
            Self::Rejected,
            Self::Unknown,
        ]
        .into_iter()
        .find(|outcome| outcome.as_str() == name)
    }
}

/// A write attempt to record before calling the operation.
#[derive(Debug, Clone, Copy)]
pub struct AuditRecord<'a> {
    pub transport: &'a str,
    pub actor: &'a str,
    pub tool: &'a str,
    pub target_ids: &'a [String],
    pub detail: Option<&'a str>,
}

/// One persisted audit record.
#[derive(Debug, Clone, PartialEq)]
pub struct AuditEntry {
    pub id: i64,
    pub created_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub transport: String,
    pub actor: String,
    pub tool: String,
    pub target_ids: Vec<String>,
    pub outcome: AuditOutcome,
    pub detail: Option<String>,
}

impl Catalog {
    /// Start an audit record. Returns its ID for [`Self::finish_audit`].
    pub fn begin_audit(&self, record: AuditRecord<'_>) -> Result<i64, CatalogError> {
        let detail = record.detail.map(bounded_audit_detail);
        let target_ids = serde_json::to_string(record.target_ids)
            .map_err(|error| CatalogError::Audit(error.to_string()))?;
        self.conn.execute(
            "INSERT INTO audit_log
                 (created_at, transport, actor, tool, target_ids, outcome, detail)
             VALUES (?1, ?2, ?3, ?4, ?5, 'started', ?6)",
            params![
                Utc::now().to_rfc3339(),
                record.transport,
                record.actor,
                record.tool,
                target_ids,
                detail,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Finish a previously started audit record exactly once.
    ///
    /// A finished record is immutable. This predicate is part of the UPDATE,
    /// rather than a separate read, so two finalizers cannot both succeed.
    pub fn finish_audit(
        &self,
        id: i64,
        outcome: AuditOutcome,
        detail: Option<&str>,
    ) -> Result<(), CatalogError> {
        if outcome == AuditOutcome::Started {
            return Err(CatalogError::Audit(
                "an audit attempt cannot be finished as started".to_string(),
            ));
        }
        let detail = detail.map(bounded_audit_detail);
        let changed = self.conn.execute(
            "UPDATE audit_log SET finished_at = ?1, outcome = ?2, detail = ?3
             WHERE id = ?4 AND finished_at IS NULL AND outcome = 'started'",
            params![Utc::now().to_rfc3339(), outcome.as_str(), detail, id],
        )?;
        if changed == 0 {
            if self.get_audit(id)?.is_some() {
                return Err(CatalogError::Audit(format!(
                    "audit record {id} was already finished"
                )));
            }
            return Err(CatalogError::EntryNotFound);
        }
        Ok(())
    }

    /// Resolve rows left `started` by a previous process as explicitly unknown.
    /// Returns the number recovered. No success or failure is inferred.
    pub fn recover_interrupted_audits(&self) -> Result<usize, CatalogError> {
        const RECOVERY: &str = "server restarted before the operation outcome was recorded; the operation may have committed, so do not retry it blindly";
        let mut statement = self.conn.prepare(
            "SELECT id, detail FROM audit_log WHERE finished_at IS NULL AND outcome = 'started'",
        )?;
        let rows = statement
            .query_map([], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, Option<String>>(1)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        drop(statement);
        let mut recovered = 0;
        for (id, existing) in rows {
            // Put the warning first so bounding cannot truncate it away.
            let detail = match existing {
                Some(existing) if !existing.is_empty() => format!("{RECOVERY}; {existing}"),
                _ => RECOVERY.to_string(),
            };
            let detail = bounded_audit_detail(&detail);
            self.finish_audit(id, AuditOutcome::Unknown, Some(&detail))?;
            recovered += 1;
        }
        Ok(recovered)
    }

    /// Latest audit records, newest first. The limit is capped by the caller's
    /// protocol DTO as well as here to keep a response bounded.
    pub fn list_audit(&self, limit: usize) -> Result<Vec<AuditEntry>, CatalogError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let mut statement = self.conn.prepare(
            "SELECT id, created_at, finished_at, transport, actor, tool, target_ids,
                    outcome, detail
             FROM audit_log ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = statement.query_map([limit.min(10_000) as i64], audit_from_row)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// The ID of the latest finished audit record, or 0.
    pub fn latest_finished_audit(&self) -> Result<i64, CatalogError> {
        let sql = "SELECT COALESCE(MAX(id), 0) FROM audit_log WHERE finished_at IS NOT NULL";
        Ok(self.conn.query_row(sql, [], |row| row.get(0))?)
    }

    /// Finished audit records after `id`, the oldest first.
    pub fn finished_audits_after(&self, id: i64) -> Result<Vec<AuditEntry>, CatalogError> {
        let mut statement = self.conn.prepare(
            "SELECT id, created_at, finished_at, transport, actor, tool, target_ids,
                    outcome, detail
             FROM audit_log WHERE id > ?1 AND finished_at IS NOT NULL ORDER BY id",
        )?;
        let rows = statement.query_map([id], audit_from_row)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Find one audit record directly, including records outside the latest page.
    pub fn get_audit(&self, id: i64) -> Result<Option<AuditEntry>, CatalogError> {
        Ok(self
            .conn
            .query_row(
                "SELECT id, created_at, finished_at, transport, actor, tool, target_ids,
                        outcome, detail
                 FROM audit_log WHERE id = ?1",
                [id],
                audit_from_row,
            )
            .optional()?)
    }
}

fn audit_from_row(row: &Row<'_>) -> rusqlite::Result<AuditEntry> {
    let created_at: String = row.get("created_at")?;
    let finished_at: Option<String> = row.get("finished_at")?;
    let target_ids: String = row.get("target_ids")?;
    let outcome: String = row.get("outcome")?;
    let parse_time = |value: String| {
        DateTime::parse_from_rfc3339(&value)
            .map(|time| time.with_timezone(&Utc))
            .map_err(invalid_text)
    };
    let outcome = AuditOutcome::from_name(&outcome)
        .ok_or_else(|| invalid_text(format!("Unknown audit outcome: {outcome}")))?;
    let target_ids = serde_json::from_str(&target_ids)
        .map_err(|error| invalid_text(format!("Invalid audit targets: {error}")))?;
    Ok(AuditEntry {
        id: row.get("id")?,
        created_at: parse_time(created_at)?,
        finished_at: finished_at.map(parse_time).transpose()?,
        transport: row.get("transport")?,
        actor: row.get("actor")?,
        tool: row.get("tool")?,
        target_ids,
        outcome,
        detail: row.get("detail")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audit_records_attempt_and_outcome() {
        let catalog = Catalog::in_memory().unwrap();
        let targets = vec!["image-1".to_string(), "image-2".to_string()];
        let id = catalog
            .begin_audit(AuditRecord {
                transport: "stdio",
                actor: "local",
                tool: "library_set_rating",
                target_ids: &targets,
                detail: None,
            })
            .unwrap();
        let started = catalog.get_audit(id).unwrap().unwrap();
        assert_eq!(started.outcome, AuditOutcome::Started);
        assert_eq!(started.target_ids, targets);
        assert_eq!(started.finished_at, None);

        catalog
            .finish_audit(id, AuditOutcome::Success, Some("2 photos"))
            .unwrap();
        let finished = catalog.get_audit(id).unwrap().unwrap();
        assert_eq!(finished.outcome, AuditOutcome::Success);
        assert_eq!(finished.detail.as_deref(), Some("2 photos"));
        assert!(finished.finished_at.is_some());

        let second = catalog.finish_audit(id, AuditOutcome::Error, Some("replacement"));
        assert!(second.is_err());
        let unchanged = catalog.get_audit(id).unwrap().unwrap();
        assert_eq!(unchanged, finished);
        assert!(catalog.get_audit(id + 1000).unwrap().is_none());
    }

    #[test]
    fn audit_list_is_newest_first_and_bounded() {
        let catalog = Catalog::in_memory().unwrap();
        for tool in ["one", "two", "three"] {
            catalog
                .begin_audit(AuditRecord {
                    transport: "stdio",
                    actor: "local",
                    tool,
                    target_ids: &[],
                    detail: None,
                })
                .unwrap();
        }
        let entries = catalog.list_audit(2).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].tool, "three");
        assert_eq!(entries[1].tool, "two");
        assert!(catalog.list_audit(0).unwrap().is_empty());
    }

    #[test]
    fn interrupted_attempts_recover_as_unknown_only_once() {
        let catalog = Catalog::in_memory().unwrap();
        let id = catalog
            .begin_audit(AuditRecord {
                transport: "stdio",
                actor: "local",
                tool: "library_set_rating",
                target_ids: &[],
                detail: Some("rating=5"),
            })
            .unwrap();
        assert_eq!(catalog.recover_interrupted_audits().unwrap(), 1);
        let recovered = catalog.get_audit(id).unwrap().unwrap();
        assert_eq!(recovered.outcome, AuditOutcome::Unknown);
        assert!(recovered.finished_at.is_some());
        assert!(recovered.detail.as_deref().is_some_and(
            |detail| detail.contains("rating=5") && detail.contains("may have committed")
        ));
        assert_eq!(catalog.recover_interrupted_audits().unwrap(), 0);
        assert_eq!(catalog.get_audit(id).unwrap().unwrap(), recovered);
    }

    #[test]
    fn field_bounds_are_unicode_safe_and_explicit() {
        assert_eq!(bounded_audit_text("short", 10), "short");
        assert_eq!(bounded_audit_text("abcd", 3), "ab…");
        assert_eq!(bounded_audit_text("a🦀b", 2), "a…");
        assert_eq!(bounded_audit_text("abcd", 0), "…");
    }

    #[test]
    fn recovery_detail_stays_bounded_and_keeps_the_warning() {
        let catalog = Catalog::in_memory().unwrap();
        let long = "x".repeat(MAX_AUDIT_DETAIL_CHARS);
        let id = catalog
            .begin_audit(AuditRecord {
                transport: "stdio",
                actor: "local",
                tool: "library_set_rating",
                target_ids: &[],
                detail: Some(&long),
            })
            .unwrap();
        assert_eq!(catalog.recover_interrupted_audits().unwrap(), 1);
        let recovered = catalog.get_audit(id).unwrap().unwrap();
        let detail = recovered.detail.unwrap();
        assert!(detail.chars().count() <= MAX_AUDIT_DETAIL_CHARS);
        assert!(detail.contains("server restarted"));
        assert!(detail.contains("may have committed"));
    }
}
