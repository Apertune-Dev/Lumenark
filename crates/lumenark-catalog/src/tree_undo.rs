//! Taking back changes of folders and keywords.

use std::collections::{HashMap, HashSet};

use lumenark_core::{ImageId, ProjectSettings};
use rusqlite::params;

use crate::error::CatalogError;
use crate::store::Catalog;
use crate::tree::{FOLDERS, KEYWORDS, Tree};

/// Folders or keywords.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeKind {
    Folders,
    Keywords,
}

impl TreeKind {
    fn tree(self) -> &'static Tree {
        match self {
            Self::Folders => &FOLDERS,
            Self::Keywords => &KEYWORDS,
        }
    }
}

/// Everything about a folder or keyword, except for its photos.
#[derive(Debug, Clone, PartialEq)]
pub struct TreeNode {
    id: i64,
    parent: Option<i64>,
    name: String,
    /// The others are for folders only.
    rule: Option<String>,
    is_project: bool,
    settings: Option<ProjectSettings>,
}

/// Folders or keywords that are different.
#[derive(Debug, Clone, PartialEq)]
pub struct NodesChange {
    kind: TreeKind,
    before: Vec<TreeNode>,
    after: Vec<TreeNode>,
}

impl NodesChange {
    /// Compare all nodes of a tree. `None` if they are the same.
    pub fn between(
        kind: TreeKind,
        mut before: Vec<TreeNode>,
        mut after: Vec<TreeNode>,
    ) -> Option<Self> {
        let by_id = |nodes: &[TreeNode]| -> HashMap<i64, TreeNode> {
            nodes.iter().map(|node| (node.id, node.clone())).collect()
        };
        let (known_before, known_after) = (by_id(&before), by_id(&after));
        before.retain(|node| known_after.get(&node.id) != Some(node));
        after.retain(|node| known_before.get(&node.id) != Some(node));
        let is_different = !before.is_empty() || !after.is_empty();
        is_different.then_some(Self {
            kind,
            before,
            after,
        })
    }
}

impl Catalog {
    /// All folders or keywords, to compare them after a change.
    pub fn tree_nodes(&self, kind: TreeKind) -> Result<Vec<TreeNode>, CatalogError> {
        let sql = match kind {
            TreeKind::Folders => {
                "SELECT id, parent_id, name, rule, is_project, folder_id IS NOT NULL,
                     default_develop_preset, export_preset, watermark
                 FROM folders LEFT JOIN project_settings ON folder_id = id"
            }
            TreeKind::Keywords => {
                "SELECT id, parent_id, name, NULL, 0, 0, NULL, NULL, NULL FROM keywords"
            }
        };
        let mut statement = self.conn.prepare_cached(sql)?;
        let nodes = statement.query_map([], |row| {
            let settings = ProjectSettings {
                default_develop_preset: row.get(6)?,
                export_preset: row.get(7)?,
                watermark: row.get(8)?,
            };
            Ok(TreeNode {
                id: row.get(0)?,
                parent: row.get(1)?,
                name: row.get(2)?,
                rule: row.get(3)?,
                is_project: row.get(4)?,
                settings: row.get::<_, bool>(5)?.then_some(settings),
            })
        })?;
        Ok(nodes.collect::<Result<_, _>>()?)
    }

    /// Folders or keywords that did not exist in `before` and have some of these photos, with
    /// those around them. `None` if there are none.
    pub fn nodes_created_for(
        &self,
        kind: TreeKind,
        before: &[TreeNode],
        images: &[ImageId],
    ) -> Result<Option<NodesChange>, CatalogError> {
        let known: HashSet<_> = before.iter().map(|node| node.id).collect();
        let mut after = self.tree_nodes(kind)?;
        after.retain(|node| !known.contains(&node.id));
        let parents: HashMap<_, _> = after.iter().map(|node| (node.id, node.parent)).collect();
        let images: HashSet<_> = images.iter().map(ToString::to_string).collect();
        let tree = kind.tree();
        let sql = format!(
            "SELECT image_id FROM {} WHERE {} = ?1",
            tree.links, tree.node_column
        );
        let mut statement = self.conn.prepare_cached(&sql)?;
        let mut used = HashSet::new();
        for node in &after {
            let mut rows = statement.query([node.id])?;
            let mut has_images = false;
            while let Some(row) = rows.next()?
                && !has_images
            {
                has_images = images.contains(&row.get::<_, String>(0)?);
            }
            let mut next = has_images.then_some(node.id);
            while let Some(id) = next
                && let Some(parent) = parents.get(&id)
                && used.insert(id)
            {
                next = *parent;
            }
        }
        after.retain(|node| used.contains(&node.id));
        Ok(NodesChange::between(kind, Vec::new(), after))
    }

    /// Change nodes from one side of the change to the other. Returns whether anything is
    /// different now. Needs a transaction.
    pub(crate) fn apply_nodes(
        &self,
        change: &NodesChange,
        is_undo: bool,
    ) -> Result<bool, CatalogError> {
        let (from, to) = if is_undo {
            (&change.after, &change.before)
        } else {
            (&change.before, &change.after)
        };
        let tree = change.kind.tree();
        let current = self.tree_nodes(change.kind)?;
        let current: HashMap<_, _> = current.into_iter().map(|node| (node.id, node)).collect();
        let is_in = |nodes: &[TreeNode], id| nodes.iter().any(|node| node.id == id);

        let mut updated = Vec::new();
        for new in to {
            if let Some(old) = from.iter().find(|old| old.id == new.id)
                && let Some(current) = current.get(&new.id)
            {
                let node = with_changes(current, old, new);
                if node != *current {
                    updated.push(node);
                }
            }
        }
        let deleted = from.iter().filter(|node| !is_in(to, node.id));
        let mut deleted: Vec<_> = deleted.filter_map(|node| current.get(&node.id)).collect();
        let added = to.iter().filter(|node| !is_in(from, node.id));
        let mut added: Vec<_> = added
            .filter(|node| !current.contains_key(&node.id))
            .collect();
        let mut is_changed = !updated.is_empty() || !added.is_empty();

        // A keyword and the one inside of it can have the same name, and one takes the place of
        // the other when they are merged.
        let frees_names = !updated.is_empty() && (!added.is_empty() || !deleted.is_empty());
        if frees_names {
            for id in updated.iter().map(|node| node.id) {
                tree.set_name(self, id, &format!("\u{1}{id}"))?;
            }
            for node in &deleted {
                tree.set_name(self, node.id, &format!("\u{1}{}", node.id))?;
            }
        }
        // Outer ones first.
        while !added.is_empty() {
            let ids: HashSet<_> = added.iter().map(|node| node.id).collect();
            let is_inside = |node: &&TreeNode| node.parent.is_some_and(|id| ids.contains(&id));
            let (inner, outer): (Vec<_>, Vec<_>) = added.into_iter().partition(is_inside);
            if outer.is_empty() {
                // They would be inside of each other, which the catalog never allows.
                return Err(CatalogError::InsideItself);
            }
            for node in outer {
                self.write_node(tree, node, true)?;
            }
            added = inner;
        }
        for node in &updated {
            self.write_node(tree, node, false)?;
        }
        // Inner ones first. Those with something that is not a part of the change stay.
        loop {
            let count = deleted.len();
            let mut kept = Vec::new();
            for node in deleted {
                if !tree.delete_empty(self, node.id)? {
                    kept.push(node);
                }
            }
            deleted = kept;
            is_changed |= deleted.len() < count;
            if deleted.is_empty() || deleted.len() == count {
                break;
            }
        }
        if frees_names {
            for node in deleted {
                self.write_node(tree, node, false)?;
            }
        }
        Ok(is_changed)
    }

    fn write_node(&self, tree: &Tree, node: &TreeNode, is_new: bool) -> Result<(), CatalogError> {
        // It could have been deleted by something that is not a step.
        let parent = match node.parent {
            Some(id) if tree.parent(self, id).is_ok() => Some(id),
            _ => None,
        };
        let mut name = node.name.clone();
        let mut number = 2;
        while tree
            .find(self, parent, &name)?
            .is_some_and(|other| other != node.id)
        {
            name = format!("{} {number}", node.name);
            number += 1;
        }
        let nodes = tree.nodes;
        let sql = if is_new {
            format!("INSERT INTO {nodes} (parent_id, name, id) VALUES (?1, ?2, ?3)")
        } else {
            format!("UPDATE {nodes} SET parent_id = ?1, name = ?2 WHERE id = ?3")
        };
        self.conn.execute(&sql, params![parent, name, node.id])?;
        if tree.nodes != FOLDERS.nodes {
            return Ok(());
        }
        self.conn.execute(
            "UPDATE folders SET rule = ?1, is_project = ?2 WHERE id = ?3",
            params![node.rule, node.is_project, node.id],
        )?;
        let sql = "DELETE FROM project_settings WHERE folder_id = ?1";
        self.conn.execute(sql, [node.id])?;
        if let Some(settings) = &node.settings {
            self.conn.execute(
                "INSERT INTO project_settings
                     (folder_id, default_develop_preset, export_preset, watermark)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    node.id,
                    settings.default_develop_preset,
                    settings.export_preset,
                    settings.watermark
                ],
            )?;
        }
        Ok(())
    }
}

impl Tree {
    fn set_name(&self, catalog: &Catalog, id: i64, name: &str) -> Result<(), CatalogError> {
        let sql = format!("UPDATE {} SET name = ?1 WHERE id = ?2", self.nodes);
        catalog.conn.execute(&sql, params![name, id])?;
        Ok(())
    }

    /// Returns whether it was empty.
    fn delete_empty(&self, catalog: &Catalog, id: i64) -> Result<bool, CatalogError> {
        let (nodes, links, column) = (self.nodes, self.links, self.node_column);
        let sql = format!(
            "DELETE FROM {nodes} WHERE id = ?1
                 AND NOT EXISTS (SELECT 1 FROM {nodes} WHERE parent_id = ?1)
                 AND NOT EXISTS (SELECT 1 FROM {links} WHERE {column} = ?1)"
        );
        Ok(catalog.conn.execute(&sql, [id])? > 0)
    }
}

/// `current` with everything that is different between `from` and `to`, unless something else
/// changed it.
fn with_changes(current: &TreeNode, from: &TreeNode, to: &TreeNode) -> TreeNode {
    fn change<T: Clone + PartialEq>(current: &T, from: &T, to: &T) -> T {
        if current == from { to } else { current }.clone()
    }
    TreeNode {
        id: current.id,
        parent: change(&current.parent, &from.parent, &to.parent),
        name: change(&current.name, &from.name, &to.name),
        rule: change(&current.rule, &from.rule, &to.rule),
        is_project: change(&current.is_project, &from.is_project, &to.is_project),
        settings: change(&current.settings, &from.settings, &to.settings),
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::{FolderId, ImageFormat, ImageRef, KeywordId};

    use super::*;
    use crate::LibraryChange;

    /// Make a change, and return what to undo.
    fn change(catalog: &Catalog, kind: TreeKind, change: impl FnOnce()) -> [LibraryChange; 1] {
        let before = catalog.tree_nodes(kind).unwrap();
        change();
        let after = catalog.tree_nodes(kind).unwrap();
        [LibraryChange::Nodes(
            NodesChange::between(kind, before, after).unwrap(),
        )]
    }

    fn names(catalog: &Catalog) -> Vec<(i64, Option<i64>, String)> {
        let folders = catalog.folders().unwrap().into_iter();
        let folders = folders.map(|f| (f.id.0, f.parent.map(|id| id.0), f.name));
        let mut folders: Vec<_> = folders.collect();
        folders.sort();
        folders
    }

    #[test]
    fn test_name_that_was_taken_in_the_meantime() {
        let catalog = Catalog::in_memory().unwrap();
        let trips = catalog.create_folder(None, "Trips").unwrap();
        let rome = catalog.create_folder(Some(trips), "Rome").unwrap();
        let deletion = change(&catalog, TreeKind::Folders, || {
            catalog.delete_folder(trips).unwrap();
        });
        let other = catalog.create_folder(None, "Trips").unwrap();
        assert!(other > rome, "IDs are not used again");

        assert!(catalog.undo(&deletion).unwrap().has_nodes);
        let expected = [
            (trips.0, None, "Trips 2".to_string()),
            (rome.0, Some(trips.0), "Rome".into()),
            (other.0, None, "Trips".into()),
        ];
        assert_eq!(names(&catalog), expected);
        catalog.redo(&deletion).unwrap();
        assert_eq!(names(&catalog), expected[2..]);
    }

    #[test]
    fn test_created_folder_with_photos_stays() {
        let catalog = Catalog::in_memory().unwrap();
        let mut ids = (FolderId(0), FolderId(0));
        let creation = change(&catalog, TreeKind::Folders, || {
            ids.0 = catalog.create_folder(None, "A").unwrap();
            ids.1 = catalog.create_folder(Some(ids.0), "B").unwrap();
        });
        let image = ImageRef::new("/a.jpg".into(), 6, 4, ImageFormat::Jpeg, String::new());
        catalog.insert_image(&image).unwrap();
        catalog.add_to_folder(ids.1, &[image.id]).unwrap();
        assert!(!catalog.undo(&creation).unwrap().has_nodes);
        assert_eq!(names(&catalog).len(), 2);

        catalog.remove_from_folders(&[ids.1], &[image.id]).unwrap();
        assert!(catalog.undo(&creation).unwrap().has_nodes);
        assert!(names(&catalog).is_empty());
    }

    #[test]
    fn test_only_changed_values_are_set_back() {
        let catalog = Catalog::in_memory().unwrap();
        let [a, b] = ["A", "B"].map(|name| catalog.create_folder(None, name).unwrap());
        let renaming = change(&catalog, TreeKind::Folders, || {
            catalog.rename_folder(a, "New").unwrap();
        });
        catalog.move_folder(a, Some(b)).unwrap();
        catalog.undo(&renaming).unwrap();
        assert_eq!(names(&catalog)[0], (a.0, Some(b.0), "A".into()));

        catalog.rename_folder(a, "Other").unwrap();
        assert!(!catalog.redo(&renaming).unwrap().has_nodes);
        assert_eq!(names(&catalog)[0].2, "Other");
    }

    #[test]
    fn test_merge_of_keywords_with_the_same_names() {
        let catalog = Catalog::in_memory().unwrap();
        let create = |path| catalog.create_keyword(None, path).unwrap();
        // The inner keyword takes the place of the outer one.
        create("Places/Rome/Rome/Center");
        create("Places/Rome/Forum");
        create("Places/Forum");
        let rome = create("Places/Rome");
        let places = create("Places");
        let read = || {
            let mut nodes = catalog.tree_nodes(TreeKind::Keywords).unwrap();
            nodes.sort_by_key(|node| node.id);
            nodes
        };
        let before = read();
        let merge = change(&catalog, TreeKind::Keywords, || {
            catalog.merge_keyword(rome, places).unwrap();
        });
        let after = read();
        for _ in 0..2 {
            catalog.undo(&merge).unwrap();
            assert_eq!(read(), before);
            catalog.redo(&merge).unwrap();
            assert_eq!(read(), after);
        }
        assert!(catalog.rename_keyword(KeywordId(99), "A").is_err());
    }
}
