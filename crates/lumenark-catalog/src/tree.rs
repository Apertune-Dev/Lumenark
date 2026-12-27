//! Folders and keywords: names in a tree, each with a set of photos.
//!
//! Both are stored in the same way, so they share this code.

use std::collections::{HashMap, HashSet};

use lumenark_core::ImageId;
use rusqlite::{OptionalExtension, params};

use crate::error::CatalogError;
use crate::store::{Catalog, image_id};

/// The tables of a tree.
pub(crate) struct Tree {
    /// Table with `id`, `parent_id`, and `name`.
    pub(crate) nodes: &'static str,
    /// Table with `node_column` and `image_id`.
    pub(crate) links: &'static str,
    pub(crate) node_column: &'static str,
    /// How names are compared.
    collation: &'static str,
}

pub(crate) const FOLDERS: Tree = Tree {
    nodes: "folders",
    links: "folder_images",
    node_column: "folder_id",
    collation: "BINARY",
};

pub(crate) const KEYWORDS: Tree = Tree {
    nodes: "keywords",
    links: "keyword_images",
    node_column: "keyword_id",
    collation: "NOCASE",
};

impl Tree {
    /// Photos directly in each node. Empty nodes are left out.
    pub fn contents(
        &self,
        catalog: &Catalog,
    ) -> Result<HashMap<i64, HashSet<ImageId>>, CatalogError> {
        let sql = format!("SELECT {}, image_id FROM {}", self.node_column, self.links);
        let mut statement = catalog.conn.prepare(&sql)?;
        let mut rows = statement.query([])?;
        let mut contents: HashMap<_, HashSet<_>> = HashMap::new();
        while let Some(row) = rows.next()? {
            let image = image_id(&row.get::<_, String>(1)?)?;
            contents.entry(row.get(0)?).or_default().insert(image);
        }
        Ok(contents)
    }

    pub fn insert(
        &self,
        catalog: &Catalog,
        parent: Option<i64>,
        name: &str,
    ) -> Result<i64, CatalogError> {
        let sql = format!(
            "INSERT INTO {} (parent_id, name) VALUES (?1, ?2)",
            self.nodes
        );
        catalog.conn.execute(&sql, params![parent, name])?;
        Ok(catalog.conn.last_insert_rowid())
    }

    pub fn find(
        &self,
        catalog: &Catalog,
        parent: Option<i64>,
        name: &str,
    ) -> Result<Option<i64>, CatalogError> {
        let sql = format!(
            "SELECT id FROM {} WHERE parent_id IS ?1 AND name = ?2 COLLATE {}",
            self.nodes, self.collation
        );
        let mut statement = catalog.conn.prepare_cached(&sql)?;
        let id = statement.query_row(params![parent, name], |row| row.get(0));
        Ok(id.optional()?)
    }

    /// The name, with a number if another node has it already.
    pub fn free_name(
        &self,
        catalog: &Catalog,
        parent: Option<i64>,
        name: &str,
    ) -> Result<String, CatalogError> {
        self.free_name_for(catalog, None, parent, name)
    }

    /// Like [`Self::free_name`], for a node that can keep the name that it has.
    pub fn free_name_for(
        &self,
        catalog: &Catalog,
        id: Option<i64>,
        parent: Option<i64>,
        name: &str,
    ) -> Result<String, CatalogError> {
        let mut free_name = name.to_string();
        let mut number = 2;
        let is_taken = |name: &str| {
            let other = self.find(catalog, parent, name)?;
            Ok::<_, CatalogError>(other.is_some() && other != id)
        };
        while is_taken(&free_name)? {
            free_name = format!("{name} {number}");
            number += 1;
        }
        Ok(free_name)
    }

    /// Fails if the node does not exist.
    pub fn parent(&self, catalog: &Catalog, id: i64) -> Result<Option<i64>, CatalogError> {
        let sql = format!("SELECT parent_id FROM {} WHERE id = ?1", self.nodes);
        let parent = catalog.conn.query_row(&sql, [id], |row| row.get(0));
        parent.optional()?.ok_or(CatalogError::EntryNotFound)
    }

    pub fn name(&self, catalog: &Catalog, id: i64) -> Result<String, CatalogError> {
        let sql = format!("SELECT name FROM {} WHERE id = ?1", self.nodes);
        let name = catalog.conn.query_row(&sql, [id], |row| row.get(0));
        name.optional()?.ok_or(CatalogError::EntryNotFound)
    }

    pub fn children(&self, catalog: &Catalog, id: i64) -> Result<Vec<i64>, CatalogError> {
        let sql = format!("SELECT id FROM {} WHERE parent_id = ?1", self.nodes);
        let mut statement = catalog.conn.prepare(&sql)?;
        let children = statement.query_map([id], |row| row.get(0))?;
        Ok(children.collect::<Result<_, _>>()?)
    }

    /// Fails if the parent has another node with this name.
    pub fn rename(&self, catalog: &Catalog, id: i64, name: &str) -> Result<(), CatalogError> {
        let tx = catalog.write_transaction()?;
        self.check_free(catalog, id, self.parent(catalog, id)?, name)?;
        let sql = format!("UPDATE {} SET name = ?1 WHERE id = ?2", self.nodes);
        tx.execute(&sql, params![name, id])?;
        tx.commit()?;
        Ok(())
    }

    /// Put a node with everything inside of it into another one.
    ///
    /// Fails if that is inside of the node, or has another node with this name.
    /// Does not start a transaction.
    pub fn move_to(
        &self,
        catalog: &Catalog,
        id: i64,
        parent: Option<i64>,
    ) -> Result<(), CatalogError> {
        if let Some(parent) = parent
            && self.contains(catalog, id, parent)?
        {
            return Err(CatalogError::InsideItself);
        }
        self.check_free(catalog, id, parent, &self.name(catalog, id)?)?;
        let sql = format!("UPDATE {} SET parent_id = ?1 WHERE id = ?2", self.nodes);
        catalog.conn.execute(&sql, params![parent, id])?;
        Ok(())
    }

    /// Whether `inner` is `outer` or somewhere inside of it.
    pub fn contains(
        &self,
        catalog: &Catalog,
        outer: i64,
        inner: i64,
    ) -> Result<bool, CatalogError> {
        let mut next = Some(inner);
        while let Some(id) = next {
            if id == outer {
                return Ok(true);
            }
            next = self.parent(catalog, id)?;
        }
        Ok(false)
    }

    fn check_free(
        &self,
        catalog: &Catalog,
        id: i64,
        parent: Option<i64>,
        name: &str,
    ) -> Result<(), CatalogError> {
        match self.find(catalog, parent, name)? {
            Some(other) if other != id => Err(CatalogError::NameExists(name.to_string())),
            _ => Ok(()),
        }
    }

    /// Delete a node and everything inside of it. The photos stay.
    pub fn delete(&self, catalog: &Catalog, id: i64) -> Result<(), CatalogError> {
        let sql = format!("DELETE FROM {} WHERE id = ?1", self.nodes);
        catalog.conn.execute(&sql, [id])?;
        Ok(())
    }

    /// Move the photos and children of a node to another one, and delete it.
    /// Children with the same name are merged as well. Needs a transaction.
    pub fn merge(&self, catalog: &Catalog, from: i64, into: i64) -> Result<(), CatalogError> {
        if self.contains(catalog, from, into)? {
            return Err(CatalogError::InsideItself);
        }
        // Its name must be free for a child when merging into the parent. No keyword
        // has a name like this.
        let sql = format!("UPDATE {} SET name = '/' WHERE id = ?1", self.nodes);
        catalog.conn.execute(&sql, [from])?;
        for child in self.children(catalog, from)? {
            match self.find(catalog, Some(into), &self.name(catalog, child)?)? {
                Some(same) => self.merge(catalog, child, same)?,
                None => self.move_to(catalog, child, Some(into))?,
            }
        }
        self.move_photos(catalog, from, into)?;
        self.delete(catalog, from)
    }

    fn move_photos(&self, catalog: &Catalog, from: i64, into: i64) -> Result<(), CatalogError> {
        let (links, column) = (self.links, self.node_column);
        let sql = format!(
            "INSERT INTO {links} ({column}, image_id)
             SELECT ?1, image_id FROM {links} WHERE {column} = ?2
             ON CONFLICT DO NOTHING"
        );
        catalog.conn.execute(&sql, [into, from])?;
        Ok(())
    }

    /// Does not start a transaction.
    pub fn link(&self, catalog: &Catalog, id: i64, images: &[ImageId]) -> Result<(), CatalogError> {
        let sql = format!(
            "INSERT INTO {} ({}, image_id) VALUES (?1, ?2) ON CONFLICT DO NOTHING",
            self.links, self.node_column
        );
        let mut statement = catalog.conn.prepare_cached(&sql)?;
        for image in images {
            statement.execute(params![id, image.to_string()])?;
        }
        Ok(())
    }

    /// Remove photos from several nodes.
    pub fn unlink(
        &self,
        catalog: &Catalog,
        ids: &[i64],
        images: &[ImageId],
    ) -> Result<(), CatalogError> {
        let tx = catalog.write_transaction()?;
        let sql = format!(
            "DELETE FROM {} WHERE {} = ?1 AND image_id = ?2",
            self.links, self.node_column
        );
        let mut statement = tx.prepare(&sql)?;
        for id in ids {
            for image in images {
                statement.execute(params![id, image.to_string()])?;
            }
        }
        drop(statement);
        tx.commit()?;
        Ok(())
    }

    /// The nodes that a photo is directly in.
    pub fn nodes_of(&self, catalog: &Catalog, image: ImageId) -> Result<Vec<i64>, CatalogError> {
        let sql = format!(
            "SELECT {} FROM {} WHERE image_id = ?1",
            self.node_column, self.links
        );
        let mut statement = catalog.conn.prepare_cached(&sql)?;
        let nodes = statement.query_map([image.to_string()], |row| row.get(0))?;
        Ok(nodes.collect::<Result<_, _>>()?)
    }

    /// Give a virtual copy the same nodes as the photo it was made from.
    pub fn copy_links(
        &self,
        catalog: &Catalog,
        from: ImageId,
        to: ImageId,
    ) -> Result<(), CatalogError> {
        let (links, column) = (self.links, self.node_column);
        let sql = format!(
            "INSERT OR IGNORE INTO {links} ({column}, image_id)
             SELECT {column}, ?1 FROM {links} WHERE image_id = ?2"
        );
        let ids = [to.to_string(), from.to_string()];
        catalog.conn.execute(&sql, ids)?;
        Ok(())
    }
}
