//! Catalog store — CRUD operations for the SQLite catalog database.

use std::path::{Path, PathBuf};

use apertune_core::{EditGraph, ImageId, ImageRef};
use rusqlite::{Connection, params};
use tracing::{debug, info};

use crate::error::CatalogError;
use crate::schema;

/// The catalog database — a single SQLite file (`.apcat`).
///
/// Provides CRUD operations for image references and their edit graphs.
/// The catalog is the single source of truth for all non-destructive edits.
pub struct Catalog {
    conn: Connection,
    path: PathBuf,
}

impl Catalog {
    /// Create a new catalog at the given path.
    ///
    /// Returns an error if a catalog already exists at that path.
    pub fn create(path: &Path) -> Result<Self, CatalogError> {
        if path.exists() {
            return Err(CatalogError::AlreadyExists(path.display().to_string()));
        }

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let conn = Connection::open(path)?;
        schema::initialize(&conn)?;

        info!(path = %path.display(), "Created new catalog");

        Ok(Self {
            conn,
            path: path.to_path_buf(),
        })
    }

    /// Open an existing catalog at the given path.
    ///
    /// Runs any pending schema migrations.
    pub fn open(path: &Path) -> Result<Self, CatalogError> {
        if !path.exists() {
            return Err(CatalogError::NotFound(path.display().to_string()));
        }

        let conn = Connection::open(path)?;
        schema::migrate(&conn)?;

        info!(path = %path.display(), "Opened catalog");

        Ok(Self {
            conn,
            path: path.to_path_buf(),
        })
    }

    /// Create a new in-memory catalog (for testing).
    pub fn in_memory() -> Result<Self, CatalogError> {
        let conn = Connection::open_in_memory()?;
        schema::initialize(&conn)?;

        Ok(Self {
            conn,
            path: PathBuf::from(":memory:"),
        })
    }

    /// Get the path of this catalog file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Insert a new image into the catalog with an empty edit graph.
    pub fn insert_image(&self, image: &ImageRef) -> Result<(), CatalogError> {
        let edit_graph = EditGraph::new(image.id);
        self.insert_image_with_graph(image, &edit_graph)
    }

    /// Insert a new image with a specific edit graph.
    pub fn insert_image_with_graph(
        &self,
        image: &ImageRef,
        graph: &EditGraph,
    ) -> Result<(), CatalogError> {
        let graph_json = graph.to_json()?;

        self.conn.execute(
            "INSERT INTO images (id, path, filename, width, height, format, file_hash, imported_at, edit_graph)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                image.id.to_string(),
                image.path.to_string_lossy().to_string(),
                image.filename,
                image.width,
                image.height,
                image.format.as_str(),
                image.file_hash,
                image.imported_at.to_rfc3339(),
                graph_json,
            ],
        )?;

        debug!(id = %image.id, filename = %image.filename, "Inserted image into catalog");
        Ok(())
    }

    /// Get an image reference and its edit graph by ID.
    pub fn get_image(&self, id: ImageId) -> Result<(ImageRef, EditGraph), CatalogError> {
        let result = self.conn.query_row(
            "SELECT id, path, filename, width, height, format, file_hash, imported_at, edit_graph
             FROM images WHERE id = ?1",
            params![id.to_string()],
            |row| {
                let id_str: String = row.get(0)?;
                let path_str: String = row.get(1)?;
                let filename: String = row.get(2)?;
                let width: u32 = row.get(3)?;
                let height: u32 = row.get(4)?;
                let format_str: String = row.get(5)?;
                let file_hash: String = row.get(6)?;
                let imported_at_str: String = row.get(7)?;
                let edit_graph_json: String = row.get(8)?;

                Ok((
                    id_str,
                    path_str,
                    filename,
                    width,
                    height,
                    format_str,
                    file_hash,
                    imported_at_str,
                    edit_graph_json,
                ))
            },
        );

        match result {
            Ok((
                id_str,
                path_str,
                filename,
                width,
                height,
                format_str,
                file_hash,
                imported_at_str,
                edit_graph_json,
            )) => {
                let image_id = ImageId(uuid::Uuid::parse_str(&id_str).map_err(|e| {
                    CatalogError::Database(rusqlite::Error::InvalidParameterName(format!(
                        "Invalid UUID: {}",
                        e
                    )))
                })?);

                let format = parse_format(&format_str)?;
                let imported_at = chrono::DateTime::parse_from_rfc3339(&imported_at_str)
                    .map_err(|e| {
                        CatalogError::Database(rusqlite::Error::InvalidParameterName(format!(
                            "Invalid datetime: {}",
                            e
                        )))
                    })?
                    .with_timezone(&chrono::Utc);

                let image = ImageRef {
                    id: image_id,
                    path: PathBuf::from(path_str),
                    filename,
                    width,
                    height,
                    format,
                    file_hash,
                    imported_at,
                };

                let graph = EditGraph::from_json(&edit_graph_json)?;

                Ok((image, graph))
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => {
                Err(CatalogError::ImageNotFound(id.to_string()))
            }
            Err(e) => Err(CatalogError::Database(e)),
        }
    }

    /// List all image references in the catalog.
    pub fn list_images(&self) -> Result<Vec<ImageRef>, CatalogError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, path, filename, width, height, format, file_hash, imported_at
             FROM images ORDER BY imported_at DESC",
        )?;

        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, u32>(3)?,
                row.get::<_, u32>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
                row.get::<_, String>(7)?,
            ))
        })?;

        let mut images = Vec::new();
        for row in rows {
            let (id_str, path_str, filename, width, height, format_str, file_hash, imported_at_str) =
                row?;

            let id = ImageId(uuid::Uuid::parse_str(&id_str).map_err(|e| {
                CatalogError::Database(rusqlite::Error::InvalidParameterName(format!(
                    "Invalid UUID: {}",
                    e
                )))
            })?);

            let format = parse_format(&format_str)?;
            let imported_at = chrono::DateTime::parse_from_rfc3339(&imported_at_str)
                .map_err(|e| {
                    CatalogError::Database(rusqlite::Error::InvalidParameterName(format!(
                        "Invalid datetime: {}",
                        e
                    )))
                })?
                .with_timezone(&chrono::Utc);

            images.push(ImageRef {
                id,
                path: PathBuf::from(path_str),
                filename,
                width,
                height,
                format,
                file_hash,
                imported_at,
            });
        }

        Ok(images)
    }

    /// Update the edit graph for an image.
    pub fn update_edit_graph(&self, id: ImageId, graph: &EditGraph) -> Result<(), CatalogError> {
        let graph_json = graph.to_json()?;

        let rows_affected = self.conn.execute(
            "UPDATE images SET edit_graph = ?1 WHERE id = ?2",
            params![graph_json, id.to_string()],
        )?;

        if rows_affected == 0 {
            return Err(CatalogError::ImageNotFound(id.to_string()));
        }

        debug!(id = %id, "Updated edit graph");
        Ok(())
    }

    /// Delete an image from the catalog.
    ///
    /// Note: This only removes the catalog entry. The original file
    /// on disk is never touched.
    pub fn delete_image(&self, id: ImageId) -> Result<(), CatalogError> {
        let rows_affected = self
            .conn
            .execute("DELETE FROM images WHERE id = ?1", params![id.to_string()])?;

        if rows_affected == 0 {
            return Err(CatalogError::ImageNotFound(id.to_string()));
        }

        debug!(id = %id, "Deleted image from catalog");
        Ok(())
    }

    /// Count the number of images in the catalog.
    pub fn count(&self) -> Result<usize, CatalogError> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM images", [], |row| row.get(0))?;
        Ok(count as usize)
    }

    /// Find an image by its file path.
    pub fn find_by_path(&self, path: &Path) -> Result<Option<ImageRef>, CatalogError> {
        let path_str = path.to_string_lossy().to_string();

        let result = self.conn.query_row(
            "SELECT id, path, filename, width, height, format, file_hash, imported_at
             FROM images WHERE path = ?1",
            params![path_str],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, u32>(3)?,
                    row.get::<_, u32>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                ))
            },
        );

        match result {
            Ok((
                id_str,
                path_str,
                filename,
                width,
                height,
                format_str,
                file_hash,
                imported_at_str,
            )) => {
                let id = ImageId(uuid::Uuid::parse_str(&id_str).map_err(|e| {
                    CatalogError::Database(rusqlite::Error::InvalidParameterName(format!(
                        "Invalid UUID: {}",
                        e
                    )))
                })?);
                let format = parse_format(&format_str)?;
                let imported_at = chrono::DateTime::parse_from_rfc3339(&imported_at_str)
                    .map_err(|e| {
                        CatalogError::Database(rusqlite::Error::InvalidParameterName(format!(
                            "Invalid datetime: {}",
                            e
                        )))
                    })?
                    .with_timezone(&chrono::Utc);

                Ok(Some(ImageRef {
                    id,
                    path: PathBuf::from(path_str),
                    filename,
                    width,
                    height,
                    format,
                    file_hash,
                    imported_at,
                }))
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(CatalogError::Database(e)),
        }
    }
}

/// Parse a format string from the database into an ImageFormat.
fn parse_format(s: &str) -> Result<apertune_core::ImageFormat, CatalogError> {
    use apertune_core::ImageFormat;
    match s {
        "jpeg" => Ok(ImageFormat::Jpeg),
        "png" => Ok(ImageFormat::Png),
        "tiff" => Ok(ImageFormat::Tiff),
        "webp" => Ok(ImageFormat::Webp),
        "cr2" => Ok(ImageFormat::Cr2),
        "cr3" => Ok(ImageFormat::Cr3),
        "nef" => Ok(ImageFormat::Nef),
        "arw" => Ok(ImageFormat::Arw),
        "dng" => Ok(ImageFormat::Dng),
        "raf" => Ok(ImageFormat::Raf),
        _ => Err(CatalogError::Database(
            rusqlite::Error::InvalidParameterName(format!("Unknown image format: {}", s)),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use apertune_core::{ImageFormat, Layer};
    use std::path::PathBuf;

    fn make_test_image(name: &str) -> ImageRef {
        ImageRef::new(
            PathBuf::from(format!("/photos/{}", name)),
            6000,
            4000,
            ImageFormat::Jpeg,
            format!("hash_{}", name),
        )
    }

    #[test]
    fn test_create_and_open_catalog() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.apcat");

        // Create
        {
            let catalog = Catalog::create(&path).unwrap();
            assert_eq!(catalog.count().unwrap(), 0);
        }

        // Open existing
        {
            let catalog = Catalog::open(&path).unwrap();
            assert_eq!(catalog.count().unwrap(), 0);
        }
    }

    #[test]
    fn test_create_existing_fails() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.apcat");

        let _catalog = Catalog::create(&path).unwrap();
        let result = Catalog::create(&path);
        assert!(result.is_err());
    }

    #[test]
    fn test_open_nonexistent_fails() {
        let result = Catalog::open(Path::new("/nonexistent/path.apcat"));
        assert!(result.is_err());
    }

    #[test]
    fn test_insert_and_get_image() {
        let catalog = Catalog::in_memory().unwrap();
        let image = make_test_image("test.jpg");
        let image_id = image.id;

        catalog.insert_image(&image).unwrap();
        assert_eq!(catalog.count().unwrap(), 1);

        let (retrieved, graph) = catalog.get_image(image_id).unwrap();
        assert_eq!(retrieved.id, image.id);
        assert_eq!(retrieved.filename, image.filename);
        assert_eq!(retrieved.width, image.width);
        assert_eq!(retrieved.height, image.height);
        assert_eq!(retrieved.format, image.format);
        assert!(graph.layers.is_empty());
    }

    #[test]
    fn test_get_nonexistent_image() {
        let catalog = Catalog::in_memory().unwrap();
        let result = catalog.get_image(ImageId::new());
        assert!(result.is_err());
    }

    #[test]
    fn test_list_images() {
        let catalog = Catalog::in_memory().unwrap();

        catalog.insert_image(&make_test_image("a.jpg")).unwrap();
        catalog.insert_image(&make_test_image("b.jpg")).unwrap();
        catalog.insert_image(&make_test_image("c.jpg")).unwrap();

        let images = catalog.list_images().unwrap();
        assert_eq!(images.len(), 3);
    }

    #[test]
    fn test_update_edit_graph() {
        let catalog = Catalog::in_memory().unwrap();
        let image = make_test_image("test.jpg");
        let image_id = image.id;

        catalog.insert_image(&image).unwrap();

        // Update with an exposure layer
        let mut graph = EditGraph::new(image_id);
        graph.add_layer(Layer::exposure(0.5));
        catalog.update_edit_graph(image_id, &graph).unwrap();

        // Verify
        let (_, retrieved_graph) = catalog.get_image(image_id).unwrap();
        assert_eq!(retrieved_graph.layers.len(), 1);
        assert!((retrieved_graph.total_exposure_ev() - 0.5).abs() < 0.001);
    }

    #[test]
    fn test_update_nonexistent_image_graph() {
        let catalog = Catalog::in_memory().unwrap();
        let graph = EditGraph::new(ImageId::new());
        let result = catalog.update_edit_graph(ImageId::new(), &graph);
        assert!(result.is_err());
    }

    #[test]
    fn test_delete_image() {
        let catalog = Catalog::in_memory().unwrap();
        let image = make_test_image("test.jpg");
        let image_id = image.id;

        catalog.insert_image(&image).unwrap();
        assert_eq!(catalog.count().unwrap(), 1);

        catalog.delete_image(image_id).unwrap();
        assert_eq!(catalog.count().unwrap(), 0);
    }

    #[test]
    fn test_delete_nonexistent_image() {
        let catalog = Catalog::in_memory().unwrap();
        let result = catalog.delete_image(ImageId::new());
        assert!(result.is_err());
    }

    #[test]
    fn test_find_by_path() {
        let catalog = Catalog::in_memory().unwrap();
        let image = make_test_image("findme.jpg");
        let path = image.path.clone();

        catalog.insert_image(&image).unwrap();

        let found = catalog.find_by_path(&path).unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().id, image.id);

        let not_found = catalog
            .find_by_path(Path::new("/photos/nonexistent.jpg"))
            .unwrap();
        assert!(not_found.is_none());
    }

    #[test]
    fn test_duplicate_path_fails() {
        let catalog = Catalog::in_memory().unwrap();
        let image = make_test_image("dup.jpg");

        catalog.insert_image(&image).unwrap();
        let result = catalog.insert_image(&image);
        assert!(result.is_err());
    }

    #[test]
    fn test_persistence_across_open() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("persist.apcat");
        let image = make_test_image("persist.jpg");
        let image_id = image.id;

        // Insert and close
        {
            let catalog = Catalog::create(&path).unwrap();
            catalog.insert_image(&image).unwrap();

            let mut graph = EditGraph::new(image_id);
            graph.add_layer(Layer::exposure(1.0));
            catalog.update_edit_graph(image_id, &graph).unwrap();
        }

        // Reopen and verify
        {
            let catalog = Catalog::open(&path).unwrap();
            assert_eq!(catalog.count().unwrap(), 1);

            let (retrieved, graph) = catalog.get_image(image_id).unwrap();
            assert_eq!(retrieved.filename, "persist.jpg");
            assert_eq!(graph.layers.len(), 1);
            assert!((graph.total_exposure_ev() - 1.0).abs() < 0.001);
        }
    }
}
