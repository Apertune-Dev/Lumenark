//! Where the camera focused.

use std::path::Path;

use lumenark_core::{FocusInfo, ImageId};
use rusqlite::{OptionalExtension, params};

use crate::{Catalog, CatalogError};

impl Catalog {
    /// Store what the file of a photo says about the autofocus, for all its virtual copies.
    pub fn set_focus(&self, path: &Path, focus: &FocusInfo) -> Result<(), CatalogError> {
        self.conn.execute(
            "UPDATE images SET focus = ?1 WHERE path = ?2 AND focus IS NOT ?1",
            params![serde_json::to_string(focus)?, path.to_string_lossy()],
        )?;
        Ok(())
    }

    /// What is known about the autofocus. `None` if the file was not read for it yet.
    pub fn focus(&self, id: ImageId) -> Result<Option<FocusInfo>, CatalogError> {
        let query = "SELECT focus FROM images WHERE id = ?1";
        let text: Option<Option<String>> = self
            .conn
            .query_row(query, [id.to_string()], |row| row.get(0))
            .optional()?;
        let text = text.ok_or_else(|| CatalogError::ImageNotFound(id.to_string()))?;
        let focus = text.map(|text| serde_json::from_str(&text)).transpose();
        focus.map_err(|e| CatalogError::Damaged(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::{FocusArea, ImageFormat, ImageRef};

    use super::*;

    #[test]
    fn test_focus() {
        let catalog = Catalog::in_memory().unwrap();
        let image = ImageRef::new("/a.jpg".into(), 6, 4, ImageFormat::Jpeg, "hash".into());
        catalog.insert_image(&image).unwrap();
        assert_eq!(catalog.focus(image.id).unwrap(), None);
        let none = FocusInfo::default();
        catalog.set_focus(&image.path, &none).unwrap();
        assert_eq!(catalog.focus(image.id).unwrap(), Some(none));
        let focus = FocusInfo {
            areas: vec![FocusArea {
                center: [0.25, 0.5],
                size: Some([0.1, 0.2]),
                is_primary: true,
            }],
            mode: Some("Zone".into()),
            distance: Some(1.5),
        };
        catalog.set_focus(&image.path, &focus).unwrap();
        assert_eq!(catalog.focus(image.id).unwrap(), Some(focus));
        assert!(catalog.focus(ImageId::new()).is_err());
    }
}
