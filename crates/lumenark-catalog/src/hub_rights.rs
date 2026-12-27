//! What the user may change in shared projects of others (ADR-056).
//!
//! The Hub refuses the rest. So everything that changes photos for the user asks here first, and
//! nobody works on something that only they would ever see.

use std::collections::HashMap;

use lumenark_core::{FolderId, ImageId, MemberRights, SharedKind};
use rusqlite::{OptionalExtension, params};

use crate::error::CatalogError;
use crate::store::{Catalog, image_id};

/// Photos that everybody in a project has. What somebody removed only belongs to the user.
const SHARED: &str = "FROM hub_items JOIN hub_projects p ON p.id = project_id
    WHERE NOT is_removed AND NOT has_ended AND p.folder_id IN (SELECT id FROM folders)";

impl Catalog {
    /// Photos of others that the user cannot change completely, with their rights.
    pub fn limited_photos(&self) -> Result<HashMap<ImageId, MemberRights>, CatalogError> {
        if !self.has_limited_projects()? {
            return Ok(HashMap::new());
        }
        let sql = format!("SELECT image_id, rights {SHARED} AND image_id IS NOT NULL");
        let mut statement = self.conn.prepare_cached(&sql)?;
        let rows = statement.query_map([], |row| {
            Ok((
                image_id(&row.get::<_, String>(0)?)?,
                row.get::<_, String>(1)?,
            ))
        })?;
        let mut photos = HashMap::new();
        for row in rows {
            let (image, rights) = row?;
            let rights: MemberRights = serde_json::from_str(&rights)?;
            // It can be in several projects, and then the strictest one counts.
            let known = photos.entry(image).or_insert(rights);
            if !rights.may_change_all() && *known != MemberRights::View {
                *known = rights;
            }
        }
        photos.retain(|_, rights| !rights.may_change_all());
        Ok(photos)
    }

    /// Whether there is any project that the user cannot change completely. Nearly always not, so
    /// this comes first.
    fn has_limited_projects(&self) -> Result<bool, CatalogError> {
        let mut statement = self
            .conn
            .prepare_cached("SELECT DISTINCT rights FROM hub_projects WHERE NOT has_ended")?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let rights: MemberRights = serde_json::from_str(&row.get::<_, String>(0)?)?;
            if !rights.may_change_all() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Fail if one of these photos is in a project where the user cannot change values of a kind.
    pub fn check_may_change(
        &self,
        photos: &[ImageId],
        kind: SharedKind,
    ) -> Result<(), CatalogError> {
        if photos.is_empty() || !self.has_limited_projects()? {
            return Ok(());
        }
        let sql = format!("SELECT rights {SHARED} AND image_id = ?1");
        let mut statement = self.conn.prepare_cached(&sql)?;
        for photo in photos {
            let mut rows = statement.query([photo.to_string()])?;
            while let Some(row) = rows.next()? {
                let rights: MemberRights = serde_json::from_str(&row.get::<_, String>(0)?)?;
                if !rights.may_change(kind) {
                    return Err(CatalogError::NotAllowed);
                }
            }
        }
        Ok(())
    }

    /// Whether the user can add photos and folders to a folder, and change it. Always, except for
    /// shared projects of others.
    pub fn may_change_folder(&self, folder: FolderId) -> Result<bool, CatalogError> {
        let sql = "WITH RECURSIVE above (id) AS (
                       SELECT ?1
                       UNION SELECT parent_id FROM folders JOIN above ON folders.id = above.id
                       WHERE parent_id IS NOT NULL
                   ) SELECT rights FROM hub_projects
                   WHERE NOT has_ended AND folder_id IN (SELECT id FROM above)";
        let mut statement = self.conn.prepare_cached(sql)?;
        // Projects are not in each other.
        let rights = statement.query_row([folder.0], |row| row.get::<_, String>(0));
        match rights.optional()? {
            Some(rights) => Ok(serde_json::from_str::<MemberRights>(&rights)?.may_change_all()),
            None => Ok(true),
        }
    }

    pub(crate) fn check_folder(&self, folder: Option<FolderId>) -> Result<(), CatalogError> {
        match folder {
            Some(folder) if !self.may_change_folder(folder)? => Err(CatalogError::NotAllowed),
            _ => Ok(()),
        }
    }

    /// Whether a folder is a shared project itself. What the user calls it, and whether it is here
    /// at all, is nothing that others need to know.
    fn is_shared_root(&self, folder: FolderId) -> Result<bool, CatalogError> {
        let sql = "SELECT 1 FROM hub_projects WHERE folder_id = ?1";
        Ok(self.conn.prepare_cached(sql)?.exists(params![folder.0])?)
    }

    /// Like [`Self::check_folder`], for its name and place.
    pub(crate) fn check_folder_itself(&self, folder: FolderId) -> Result<(), CatalogError> {
        match self.is_shared_root(folder)? {
            true => Ok(()),
            false => self.check_folder(Some(folder)),
        }
    }
}
