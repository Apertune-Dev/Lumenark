//! The edit history of an open image: a log of states and the path through them.
//!
//! The log mirrors the `history_entries` table of the catalog. Undo and redo
//! follow the path the user visited, which differs from the log order when the
//! user edits after undoing: the skipped states stay in the log, dimmed in the
//! UI, and can be reverted to.

use lumenark_catalog::{Catalog, HistoryEntry};
use lumenark_core::{EditGraph, ImageId};

use crate::error::ServiceError;

/// The history of one open image.
pub struct History {
    /// All states, ordered by position. Positions can have gaps after pruning.
    log: Vec<HistoryEntry>,
    /// Positions below the current one, in the order they were visited.
    undo: Vec<i64>,
    /// The position of the current state.
    current: i64,
    /// Positions above the current one, the nearest redo target last.
    redo: Vec<i64>,
    /// The highest position written to the catalog so far.
    persisted: i64,
    /// Names changed since the last save, as (position, name).
    renamed: Vec<(i64, String)>,
}

impl History {
    /// A history that starts with `graph` as its only state. For photos that
    /// are edited without a catalog.
    pub fn fresh(graph: &EditGraph) -> Self {
        Self::load(vec![HistoryEntry::new(0, None, graph.clone())], 0)
    }

    /// A history read from the catalog. States below `position` can be undone,
    /// states above it redone. A position that is not in the log (it was
    /// pruned elsewhere) falls back to the newest state.
    pub fn load(log: Vec<HistoryEntry>, position: i64) -> Self {
        let current = if log.iter().any(|entry| entry.position == position) {
            position
        } else {
            log.last().map_or(0, |entry| entry.position)
        };
        let undo = log
            .iter()
            .filter(|entry| entry.position < current)
            .map(|entry| entry.position)
            .collect();
        let redo = log
            .iter()
            .filter(|entry| entry.position > current)
            .map(|entry| entry.position)
            .rev()
            .collect();
        let persisted = log.last().map_or(0, |entry| entry.position);
        Self {
            log,
            undo,
            current,
            redo,
            persisted,
            renamed: Vec::new(),
        }
    }

    /// Read the history of an image from the catalog, starting the log with
    /// entry 0 if the image has none yet.
    pub fn load_from(
        catalog: &Catalog,
        image_id: ImageId,
        graph: &EditGraph,
    ) -> Result<Self, ServiceError> {
        let (log, position) = catalog.ensure_history(image_id, graph)?;
        Ok(Self::load(log, position))
    }

    /// All states, ordered by position.
    pub fn log(&self) -> &[HistoryEntry] {
        &self.log
    }

    /// The position of the current state.
    pub fn current_position(&self) -> i64 {
        self.current
    }

    /// The graph of the state at `position`.
    fn graph_at(&self, position: i64) -> Option<&EditGraph> {
        self.log
            .iter()
            .find(|entry| entry.position == position)
            .map(|entry| &entry.graph)
    }

    /// The position a newly appended state would get.
    fn next_position(&self) -> i64 {
        self.log.last().map_or(0, |entry| entry.position) + 1
    }

    /// Append `graph` as a new current state if it differs from the current
    /// one. States that were redone before stay in the log, off the path.
    /// Returns whether a state was appended.
    pub fn finish_step(&mut self, graph: &EditGraph) -> bool {
        if self.graph_at(self.current) == Some(graph) {
            return false;
        }
        let position = self.next_position();
        self.undo.push(self.current);
        self.log
            .push(HistoryEntry::new(position, None, graph.clone()));
        self.current = position;
        self.redo.clear();
        true
    }

    /// Go back to the previously visited state. Returns its graph.
    pub fn undo(&mut self) -> Option<EditGraph> {
        let position = *self.undo.last()?;
        let graph = self.graph_at(position)?.clone();
        self.undo.pop();
        self.redo.push(self.current);
        self.current = position;
        Some(graph)
    }

    /// Go forward to the state that was undone last. Returns its graph.
    pub fn redo(&mut self) -> Option<EditGraph> {
        let position = *self.redo.last()?;
        let graph = self.graph_at(position)?.clone();
        self.redo.pop();
        self.undo.push(self.current);
        self.current = position;
        Some(graph)
    }

    /// Append a copy of the state at `position` as a new current state.
    /// Later states stay in the log. Returns the graph, or `None` if the
    /// state is already current or unknown.
    pub fn revert_to(&mut self, position: i64) -> Option<EditGraph> {
        if position == self.current {
            return None;
        }
        let graph = self.graph_at(position)?.clone();
        let next = self.next_position();
        self.undo.push(self.current);
        self.log.push(HistoryEntry::new(next, None, graph.clone()));
        self.current = next;
        self.redo.clear();
        Some(graph)
    }

    /// Name the current state as a snapshot. A state that already has a name
    /// is renamed; otherwise a named copy is appended and becomes current.
    pub fn create_snapshot(&mut self, name: &str, graph: &EditGraph) {
        let already_named = self
            .log
            .iter()
            .any(|entry| entry.position == self.current && entry.name.is_some());
        if already_named {
            if let Some(entry) = self
                .log
                .iter_mut()
                .find(|entry| entry.position == self.current)
            {
                entry.name = Some(name.to_string());
            }
            self.renamed.push((self.current, name.to_string()));
            return;
        }
        let position = self.next_position();
        self.undo.push(self.current);
        self.log.push(HistoryEntry::new(
            position,
            Some(name.to_string()),
            graph.clone(),
        ));
        self.current = position;
        self.redo.clear();
    }

    /// Whether the state at `position` is shown dimmed: a plain step that is
    /// not on the visited path. Named snapshots are never dimmed.
    pub fn is_dimmed(&self, position: i64) -> bool {
        let Some(entry) = self.log.iter().find(|entry| entry.position == position) else {
            return false;
        };
        entry.name.is_none() && position != self.current && !self.undo.contains(&position)
    }

    /// Whether there is a state to go back to, or edits that are not a step yet.
    pub fn can_undo(&self, graph: &EditGraph) -> bool {
        !self.undo.is_empty() || self.graph_at(self.current) != Some(graph)
    }

    /// Whether there is a state to go forward to, and no unfinished edits.
    pub fn can_redo(&self, graph: &EditGraph) -> bool {
        !self.redo.is_empty() && self.graph_at(self.current) == Some(graph)
    }

    /// What the next save must write: states appended since the last save,
    /// and names changed since then.
    #[allow(clippy::type_complexity)]
    pub fn pending_save(&self) -> (Vec<(i64, Option<String>, EditGraph)>, Vec<(i64, String)>) {
        let new_entries = self
            .log
            .iter()
            .filter(|entry| entry.position > self.persisted)
            .map(|entry| (entry.position, entry.name.clone(), entry.graph.clone()))
            .collect();
        (new_entries, self.renamed.clone())
    }

    /// Record a successful save. `pruned` are positions the catalog deleted;
    /// they are dropped from the log and the path.
    pub fn mark_saved(&mut self, pruned: &[i64]) {
        self.persisted = self
            .log
            .last()
            .map_or(self.persisted, |entry| entry.position);
        self.renamed.clear();
        if pruned.is_empty() {
            return;
        }
        self.log.retain(|entry| !pruned.contains(&entry.position));
        self.undo.retain(|position| !pruned.contains(position));
        self.redo.retain(|position| !pruned.contains(position));
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::ImageId;

    use super::*;

    fn graph(id: ImageId, ev: f32) -> EditGraph {
        let mut graph = EditGraph::new(id);
        graph.base.light.exposure = ev;
        graph
    }

    /// A history with states 0, 1, 2 (exposures 0, 1, 2), current at 2.
    fn three_states() -> (ImageId, History) {
        let id = ImageId::new();
        let mut history = History::fresh(&graph(id, 0.0));
        history.finish_step(&graph(id, 1.0));
        history.finish_step(&graph(id, 2.0));
        (id, history)
    }

    #[test]
    fn test_fresh_starts_with_one_state() {
        let id = ImageId::new();
        let history = History::fresh(&graph(id, 0.0));
        assert_eq!(history.log().len(), 1);
        assert_eq!(history.current_position(), 0);
        assert!(!history.can_undo(&graph(id, 0.0)));
        assert!(!history.can_redo(&graph(id, 0.0)));
    }

    #[test]
    fn test_finish_step_appends_only_on_change() {
        let (id, mut history) = three_states();
        assert!(!history.finish_step(&graph(id, 2.0)));
        assert!(history.finish_step(&graph(id, 3.0)));
        assert_eq!(history.log().len(), 4);
        assert_eq!(history.current_position(), 3);
    }

    #[test]
    fn test_undo_and_redo_follow_the_visited_path() {
        let (id, mut history) = three_states();
        assert_eq!(history.undo(), Some(graph(id, 1.0)));
        assert_eq!(history.undo(), Some(graph(id, 0.0)));
        assert_eq!(history.undo(), None);
        assert_eq!(history.redo(), Some(graph(id, 1.0)));
        assert_eq!(history.current_position(), 1);
    }

    #[test]
    fn test_edit_after_undo_keeps_skipped_states_dimmed() {
        let (id, mut history) = three_states();
        history.undo();
        history.undo();
        // Current is 0; states 1 and 2 are redoable and dimmed.
        assert!(history.is_dimmed(1));
        assert!(history.is_dimmed(2));
        assert!(!history.is_dimmed(0));

        // A new edit appends at the end; the skipped states stay, dimmed.
        history.finish_step(&graph(id, 9.0));
        assert_eq!(history.current_position(), 3);
        assert_eq!(history.log().len(), 4);
        assert!(history.is_dimmed(1));
        assert!(history.is_dimmed(2));
        // Undo follows the visited path back to state 0, not to state 2.
        assert_eq!(history.undo(), Some(graph(id, 0.0)));
    }

    #[test]
    fn test_revert_appends_a_copy_and_keeps_later_states() {
        let (id, mut history) = three_states();
        let reverted = history.revert_to(0).unwrap();
        assert_eq!(reverted, graph(id, 0.0));
        assert_eq!(history.current_position(), 3);
        assert_eq!(history.log().len(), 4);
        // The later states are still there.
        assert!(history.log().iter().any(|entry| entry.position == 2));
        // Reverting to the current state is a no-op.
        assert_eq!(history.revert_to(3), None);
    }

    #[test]
    fn test_snapshot_appends_a_named_copy() {
        let (id, mut history) = three_states();
        history.create_snapshot("Before retouching", &graph(id, 2.0));
        assert_eq!(history.current_position(), 3);
        let entry = history.log().last().unwrap();
        assert_eq!(entry.name.as_deref(), Some("Before retouching"));
        assert!(!history.is_dimmed(3));
        // Naming the current state again renames it, without a new entry.
        history.create_snapshot("After retouching", &graph(id, 2.0));
        assert_eq!(history.log().len(), 4);
        assert_eq!(
            history.log().last().unwrap().name.as_deref(),
            Some("After retouching")
        );
    }

    #[test]
    fn test_snapshots_are_never_dimmed() {
        let (id, mut history) = three_states();
        history.create_snapshot("Snap", &graph(id, 2.0));
        history.undo();
        history.undo();
        // Current is 1. State 2 is a plain step above it and dimmed; the
        // snapshot 3 is above it too but stays visible.
        assert_eq!(history.current_position(), 1);
        assert!(history.is_dimmed(2));
        assert!(!history.is_dimmed(3));
    }

    #[test]
    fn test_load_restores_undo_and_redo() {
        let (id, mut history) = three_states();
        history.undo();
        let log = history.log().to_vec();
        let loaded = History::load(log, 1);
        assert_eq!(loaded.current_position(), 1);
        assert!(loaded.can_undo(&graph(id, 1.0)));
        assert!(loaded.can_redo(&graph(id, 1.0)));
        assert_eq!(loaded.log().len(), 3);
    }

    #[test]
    fn test_load_with_pruned_position_falls_back_to_newest() {
        let (_, history) = three_states();
        let log: Vec<_> = history
            .log()
            .iter()
            .filter(|entry| entry.position != 1)
            .cloned()
            .collect();
        let loaded = History::load(log, 1);
        assert_eq!(loaded.current_position(), 2);
    }

    #[test]
    fn test_pending_save_and_mark_saved() {
        let (id, mut history) = three_states();
        let (new_entries, renamed) = history.pending_save();
        assert!(renamed.is_empty());
        // fresh() marks everything as persisted, so only new steps count.
        assert_eq!(new_entries.len(), 2);
        history.mark_saved(&[]);
        let (new_entries, _) = history.pending_save();
        assert!(new_entries.is_empty());

        // Pruned positions disappear from the log and the path. Pruning never
        // removes the current position, so prune the redoable state 2.
        history.undo();
        history.mark_saved(&[2]);
        assert_eq!(history.log().len(), 2);
        assert_eq!(history.undo(), Some(graph(id, 0.0)));
        assert_eq!(history.undo(), None);
    }

    #[test]
    fn test_undo_after_reopen() {
        let (id, mut history) = three_states();
        // Simulate a save and a reopen: the log and position come from the catalog.
        let (new_entries, _) = history.pending_save();
        assert_eq!(new_entries.len(), 2);
        history.mark_saved(&[]);
        let log = history.log().to_vec();
        let position = history.current_position();
        let mut reopened = History::load(log, position);
        assert_eq!(reopened.undo(), Some(graph(id, 1.0)));
        assert_eq!(reopened.undo(), Some(graph(id, 0.0)));
        assert_eq!(reopened.redo(), Some(graph(id, 1.0)));
    }
}
