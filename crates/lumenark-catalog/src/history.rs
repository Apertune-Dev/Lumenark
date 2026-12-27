//! The edit history of an image: an append-only log of states in the catalog.
//!
//! Every state is a full edit graph. The log keeps skipped states when the
//! user edits after undoing, so undo and redo follow the visited path, which
//! the session tracks; the catalog only stores the log and the current
//! position.

use chrono::{DateTime, Utc};
use lumenark_core::{EditGraph, ImageId, SharedKind};
use rusqlite::{Connection, OptionalExtension, params};

use crate::error::CatalogError;
use crate::store::{Catalog, invalid_text};

/// Unnamed states kept per image, beyond the base state (entry 0).
const STEP_CAP: usize = 100;
/// Bytes of unnamed states kept per image, beyond the base state.
const BYTE_BUDGET: usize = 10 * 1024 * 1024;

/// One state in the history log of an image.
#[derive(Debug, Clone, PartialEq)]
pub struct HistoryEntry {
    /// Position in the log. Gaps are possible after pruning.
    pub position: i64,
    /// Name of a snapshot. `None` for a plain step.
    pub name: Option<String>,
    /// The edits of this state.
    pub graph: EditGraph,
    /// When the state was recorded.
    pub created_at: DateTime<Utc>,
    /// Who made the edits, if they came from another computer through a Lumenark Hub.
    pub author: Option<String>,
}

impl HistoryEntry {
    /// A new entry, stamped with the current time.
    pub fn new(position: i64, name: Option<String>, graph: EditGraph) -> Self {
        Self {
            position,
            name,
            graph,
            created_at: Utc::now(),
            author: None,
        }
    }
}

/// Where the history of an image was when it was read. Every step, undo, and redo changes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HistoryState {
    /// The current position.
    pub position: i64,
    /// The highest position in the log.
    pub newest: i64,
}

/// What a save writes to the history, all in one transaction.
pub struct HistorySave<'a> {
    /// What the save is based on. If the catalog is different by now, because another program
    /// edited the image, nothing is saved. `None` for images that nobody else can know yet.
    pub based_on: Option<HistoryState>,
    /// The current edits of the image.
    pub graph: &'a EditGraph,
    /// The position that matches them.
    pub position: i64,
    /// States appended since the last save, as (position, name, graph).
    pub new_entries: &'a [(i64, Option<String>, EditGraph)],
    /// Names changed since the last save, as (position, name).
    pub renamed: &'a [(i64, String)],
}

impl Catalog {
    /// Read the history log of an image and its current position, starting the
    /// log with entry 0 if the image has none yet.
    pub fn ensure_history(
        &self,
        image_id: ImageId,
        graph: &EditGraph,
    ) -> Result<(Vec<HistoryEntry>, i64), CatalogError> {
        let tx = self.write_transaction()?;
        let position: i64 = tx
            .query_row(
                "SELECT history_position FROM images WHERE id = ?1",
                params![image_id.to_string()],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| CatalogError::ImageNotFound(image_id.to_string()))?;
        let count: i64 = tx.query_row(
            "SELECT COUNT(*) FROM history_entries WHERE image_id = ?1",
            params![image_id.to_string()],
            |row| row.get(0),
        )?;
        if count == 0 {
            tx.execute(
                "INSERT INTO history_entries (image_id, position, name, edit_graph, created_at)
                 VALUES (?1, 0, NULL, ?2, ?3)",
                params![
                    image_id.to_string(),
                    graph.to_json()?,
                    Utc::now().to_rfc3339()
                ],
            )?;
            tx.execute(
                "UPDATE images SET history_position = 0 WHERE id = ?1",
                params![image_id.to_string()],
            )?;
        }
        let log = list_history_conn(&tx, image_id)?;
        tx.commit()?;
        Ok((log, position))
    }

    /// The history log of an image, ordered by position.
    pub fn list_history(&self, image_id: ImageId) -> Result<Vec<HistoryEntry>, CatalogError> {
        list_history_conn(&self.conn, image_id)
    }

    /// Save edits and history in one transaction. Returns the positions that
    /// pruning removed, so the caller can drop them from its own copy. Fails with
    /// [`CatalogError::EditedElsewhere`] if it would replace unknown edits.
    pub fn save_history(
        &self,
        image_id: ImageId,
        save: &HistorySave,
    ) -> Result<Vec<i64>, CatalogError> {
        let tx = self.write_transaction()?;
        self.check_has_original(image_id)?;
        self.check_may_change(&[image_id], SharedKind::EditGraph)?;
        let pruned = self.write_history(image_id, save)?;
        tx.commit()?;
        Ok(pruned)
    }

    /// Where the history of an image is now.
    pub fn history_state(&self, image_id: ImageId) -> Result<HistoryState, CatalogError> {
        let state = self.conn.query_row(
            "SELECT history_position,
                    (SELECT COALESCE(MAX(position), 0) FROM history_entries WHERE image_id = ?1)
             FROM images WHERE id = ?1",
            params![image_id.to_string()],
            |row| {
                Ok(HistoryState {
                    position: row.get(0)?,
                    newest: row.get(1)?,
                })
            },
        );
        let state = state.optional()?;
        state.ok_or_else(|| CatalogError::ImageNotFound(image_id.to_string()))
    }

    /// Like [`Self::save_history`], as a part of another change.
    pub(crate) fn write_history(
        &self,
        image_id: ImageId,
        save: &HistorySave,
    ) -> Result<Vec<i64>, CatalogError> {
        let tx = &self.conn;
        if let Some(based_on) = save.based_on
            && self.history_state(image_id)? != based_on
        {
            return Err(CatalogError::EditedElsewhere);
        }
        let updated = tx.execute(
            "UPDATE images SET edit_graph = ?1, history_position = ?2 WHERE id = ?3",
            params![save.graph.to_json()?, save.position, image_id.to_string()],
        )?;
        if updated == 0 {
            return Err(CatalogError::ImageNotFound(image_id.to_string()));
        }
        let now = Utc::now().to_rfc3339();
        for (position, name, graph) in save.new_entries {
            tx.execute(
                "INSERT INTO history_entries (image_id, position, name, edit_graph, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![image_id.to_string(), position, name, graph.to_json()?, now],
            )?;
        }
        for (position, name) in save.renamed {
            tx.execute(
                "UPDATE history_entries SET name = ?1 WHERE image_id = ?2 AND position = ?3",
                params![name, image_id.to_string(), position],
            )?;
        }
        prune_history(tx, image_id, save.position)
    }
}

impl Catalog {
    /// Add edits of somebody else as the newest step, as a part of another change.
    pub(crate) fn add_step_of(
        &self,
        image_id: ImageId,
        graph: &EditGraph,
        author: &str,
    ) -> Result<(), CatalogError> {
        let position = self.history_state(image_id)?.newest + 1;
        self.write_history(
            image_id,
            &HistorySave {
                based_on: None,
                graph,
                position,
                new_entries: &[(position, None, graph.clone())],
                renamed: &[],
            },
        )?;
        self.conn.execute(
            "UPDATE history_entries SET author = ?1 WHERE image_id = ?2 AND position = ?3",
            params![author, image_id.to_string(), position],
        )?;
        Ok(())
    }
}

/// Read the log of an image, ordered by position.
fn list_history_conn(
    conn: &Connection,
    image_id: ImageId,
) -> Result<Vec<HistoryEntry>, CatalogError> {
    let mut stmt = conn.prepare(
        "SELECT position, name, edit_graph, created_at, author FROM history_entries
         WHERE image_id = ?1 ORDER BY position",
    )?;
    type Row = (i64, Option<String>, String, String, Option<String>);
    let rows: Vec<Row> = stmt
        .query_map(params![image_id.to_string()], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })?
        .collect::<Result<_, _>>()?;
    rows.into_iter()
        .map(|(position, name, json, created, author)| {
            Ok(HistoryEntry {
                position,
                name,
                graph: EditGraph::from_json(&json)?,
                created_at: DateTime::parse_from_rfc3339(&created)
                    .map_err(invalid_text)?
                    .with_timezone(&Utc),
                author,
            })
        })
        .collect()
}

/// Delete the oldest unnamed states until the log fits the step cap and the
/// byte budget. Named snapshots, the base state (position 0), and the current
/// position are never deleted. Returns the deleted positions.
fn prune_history(
    conn: &Connection,
    image_id: ImageId,
    current: i64,
) -> Result<Vec<i64>, CatalogError> {
    let mut stmt = conn.prepare(
        "SELECT position, length(CAST(edit_graph AS BLOB)) FROM history_entries
         WHERE image_id = ?1 AND name IS NULL AND position > 0 ORDER BY position",
    )?;
    let rows: Vec<(i64, usize)> = stmt
        .query_map(params![image_id.to_string()], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)? as usize))
        })?
        .collect::<Result<_, _>>()?;

    let mut count = rows.len();
    let mut bytes: usize = rows.iter().map(|(_, size)| *size).sum();
    let mut pruned = Vec::new();
    for (position, size) in rows {
        if count <= STEP_CAP && bytes <= BYTE_BUDGET {
            break;
        }
        if position == current {
            continue;
        }
        pruned.push(position);
        count -= 1;
        bytes -= size;
    }
    for position in &pruned {
        conn.execute(
            "DELETE FROM history_entries WHERE image_id = ?1 AND position = ?2",
            params![image_id.to_string(), position],
        )?;
    }
    Ok(pruned)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use lumenark_core::{ImageFormat, ImageRef};

    use super::*;

    fn catalog_with_image() -> (Catalog, ImageId) {
        let catalog = Catalog::in_memory().unwrap();
        let image = ImageRef::new(
            PathBuf::from("/photos/a.jpg"),
            6000,
            4000,
            ImageFormat::Jpeg,
            "hash".into(),
        );
        let id = image.id;
        catalog.insert_image(&image).unwrap();
        (catalog, id)
    }

    fn graph_with_exposure(id: ImageId, ev: f32) -> EditGraph {
        let mut graph = EditGraph::new(id);
        graph.base.light.exposure = ev;
        graph
    }

    fn save(
        catalog: &Catalog,
        id: ImageId,
        graph: &EditGraph,
        position: i64,
        new_entries: &[(i64, Option<String>, EditGraph)],
    ) -> Vec<i64> {
        catalog
            .save_history(
                id,
                &HistorySave {
                    based_on: None,
                    graph,
                    position,
                    new_entries,
                    renamed: &[],
                },
            )
            .unwrap()
    }

    #[test]
    fn test_insert_starts_entry_zero() {
        let (catalog, id) = catalog_with_image();
        let (log, position) = catalog.ensure_history(id, &EditGraph::new(id)).unwrap();
        assert_eq!(position, 0);
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].position, 0);
        assert_eq!(log[0].name, None);
        assert_eq!(log[0].graph, EditGraph::new(id));
    }

    #[test]
    fn test_ensure_history_is_idempotent() {
        let (catalog, id) = catalog_with_image();
        catalog.ensure_history(id, &EditGraph::new(id)).unwrap();
        let (log, _) = catalog.ensure_history(id, &EditGraph::new(id)).unwrap();
        assert_eq!(log.len(), 1);
    }

    #[test]
    fn test_ensure_history_unknown_image_fails() {
        let (catalog, _) = catalog_with_image();
        let result = catalog.ensure_history(ImageId::new(), &EditGraph::new(ImageId::new()));
        assert!(matches!(result, Err(CatalogError::ImageNotFound(_))));
    }

    #[test]
    fn test_save_appends_and_moves_position() {
        let (catalog, id) = catalog_with_image();
        let first = graph_with_exposure(id, 1.0);
        let pruned = save(&catalog, id, &first, 1, &[(1, None, first.clone())]);
        assert!(pruned.is_empty());

        let (log, position) = catalog.ensure_history(id, &first).unwrap();
        assert_eq!(position, 1);
        assert_eq!(log.len(), 2);
        assert_eq!(log[1].graph, first);
        // The image row carries the same graph.
        assert_eq!(catalog.get_image(id).unwrap().1, first);
    }

    #[test]
    fn test_save_unknown_image_fails() {
        let (catalog, _) = catalog_with_image();
        let graph = EditGraph::new(ImageId::new());
        let result = catalog.save_history(
            ImageId::new(),
            &HistorySave {
                based_on: None,
                graph: &graph,
                position: 0,
                new_entries: &[],
                renamed: &[],
            },
        );
        assert!(matches!(result, Err(CatalogError::ImageNotFound(_))));
    }

    #[test]
    fn test_rename_persists() {
        let (catalog, id) = catalog_with_image();
        let graph = EditGraph::new(id);
        catalog
            .save_history(
                id,
                &HistorySave {
                    based_on: None,
                    graph: &graph,
                    position: 0,
                    new_entries: &[],
                    renamed: &[(0, "Base".to_string())],
                },
            )
            .unwrap();
        let log = catalog.list_history(id).unwrap();
        assert_eq!(log[0].name.as_deref(), Some("Base"));
    }

    #[test]
    fn test_step_cap_prunes_oldest() {
        let (catalog, id) = catalog_with_image();
        for position in 1..=105 {
            let graph = graph_with_exposure(id, position as f32);
            save(
                &catalog,
                id,
                &graph,
                position,
                &[(position, None, graph.clone())],
            );
        }
        let log = catalog.list_history(id).unwrap();
        // Entry 0 plus the newest 100 steps; the oldest 5 are gone.
        assert_eq!(log.len(), 101);
        assert_eq!(log[0].position, 0);
        assert_eq!(log[1].position, 6);
        assert_eq!(log.last().unwrap().position, 105);
    }

    #[test]
    fn test_pruning_keeps_snapshots() {
        let (catalog, id) = catalog_with_image();
        let snapshot = graph_with_exposure(id, 0.5);
        save(
            &catalog,
            id,
            &snapshot,
            1,
            &[(1, Some("Keep".to_string()), snapshot.clone())],
        );
        for position in 2..=106 {
            let graph = graph_with_exposure(id, position as f32);
            save(
                &catalog,
                id,
                &graph,
                position,
                &[(position, None, graph.clone())],
            );
        }
        let log = catalog.list_history(id).unwrap();
        assert_eq!(log.len(), 102);
        assert_eq!(log[1].position, 1);
        assert_eq!(log[1].name.as_deref(), Some("Keep"));
        assert_eq!(log[2].position, 7);
    }

    #[test]
    fn test_byte_budget_prunes_oldest() {
        let (catalog, id) = catalog_with_image();
        // Two states of 6 MB each exceed the 10 MB budget.
        let padding = "x".repeat(6 * 1024 * 1024);
        for position in 1..=2 {
            catalog
                .conn
                .execute(
                    "INSERT INTO history_entries (image_id, position, name, edit_graph, created_at)
                     VALUES (?1, ?2, NULL, ?3, '2025-01-01T00:00:00Z')",
                    params![id.to_string(), position, padding],
                )
                .unwrap();
        }
        let graph = EditGraph::new(id);
        let pruned = save(&catalog, id, &graph, 2, &[]);
        assert_eq!(pruned, vec![1]);
        let count: i64 = catalog
            .conn
            .query_row(
                "SELECT COUNT(*) FROM history_entries WHERE image_id = ?1",
                params![id.to_string()],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 2);
    }

    #[test]
    fn test_pruning_never_removes_current() {
        let (catalog, id) = catalog_with_image();
        let padding = "x".repeat(6 * 1024 * 1024);
        for position in 1..=2 {
            catalog
                .conn
                .execute(
                    "INSERT INTO history_entries (image_id, position, name, edit_graph, created_at)
                     VALUES (?1, ?2, NULL, ?3, '2025-01-01T00:00:00Z')",
                    params![id.to_string(), position, padding],
                )
                .unwrap();
        }
        // The current position is the oldest one; the newer state is pruned instead.
        let graph = EditGraph::new(id);
        let pruned = save(&catalog, id, &graph, 1, &[]);
        assert_eq!(pruned, vec![2]);
    }

    #[test]
    fn test_delete_image_cascades_history() {
        let (catalog, id) = catalog_with_image();
        let graph = graph_with_exposure(id, 1.0);
        save(&catalog, id, &graph, 1, &[(1, None, graph.clone())]);
        catalog.delete_images(&[id]).unwrap();
        let count: i64 = catalog
            .conn
            .query_row(
                "SELECT COUNT(*) FROM history_entries WHERE image_id = ?1",
                params![id.to_string()],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn test_variants_have_separate_histories() {
        let (catalog, id) = catalog_with_image();
        let graph = graph_with_exposure(id, 1.0);
        save(&catalog, id, &graph, 1, &[(1, None, graph.clone())]);

        // The copy starts with its own entry 0 and no steps.
        let copy = catalog.create_variant(id).unwrap();
        let (log, position) = catalog.ensure_history(copy.id, &graph).unwrap();
        assert_eq!(position, 0);
        assert_eq!(log.len(), 1);

        // The original keeps its steps.
        let (log, position) = catalog.ensure_history(id, &graph).unwrap();
        assert_eq!(position, 1);
        assert_eq!(log.len(), 2);
    }

    #[test]
    fn test_unknown_edits_are_not_replaced() {
        let (catalog, id) = catalog_with_image();
        catalog.ensure_history(id, &EditGraph::new(id)).unwrap();
        let known = catalog.history_state(id).unwrap();
        let [first, second] = [1.0, 2.0].map(|ev| graph_with_exposure(id, ev));
        let entries = [(1, None, first.clone())];
        save(&catalog, id, &first, 1, &entries);
        let entries = [(1, None, second.clone())];
        let late = HistorySave {
            based_on: Some(known),
            graph: &second,
            position: 1,
            new_entries: &entries,
            renamed: &[],
        };
        let result = catalog.save_history(id, &late);
        assert!(matches!(result, Err(CatalogError::EditedElsewhere)));
        assert_eq!(catalog.get_image(id).unwrap().1, first);
        // Undoing is a change as well, although it adds nothing to the log.
        let known = catalog.history_state(id).unwrap();
        save(&catalog, id, &EditGraph::new(id), 0, &[]);
        assert_ne!(catalog.history_state(id).unwrap(), known);
    }
}
