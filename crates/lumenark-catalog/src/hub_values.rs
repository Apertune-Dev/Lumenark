//! Values of photos and folders as they are shared through a Lumenark Hub.
//!
//! See [`SharedField`] for what there is, and `hub_sync` for when values are read and replaced.

use chrono::NaiveDateTime;
use lumenark_core::{
    CaptureTimeDetails, CaptureTimeProvenance, ColorLabel, CustomFieldDefinition, CustomFieldId,
    CustomMetadataField, CustomMetadataImportReport, Description, DescriptionText, EditGraph, Flag,
    ImageFormat, ImageId, ImageRef, PhotoComment, SharedField, SharedFile, SharedValue,
};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::descriptions::CaptureTimeUpdate;
use crate::error::CatalogError;
use crate::galleries::parse_id;
use crate::store::{Catalog, image_id};
use crate::tree::{FOLDERS, KEYWORDS};

/// Longest name of a received file, in characters. Systems allow 255 bytes.
const MAX_FILE_NAME: usize = 60;

/// Name of a virtual folder and the record of its parent.
#[derive(Serialize, Deserialize)]
pub(crate) struct FolderValue {
    pub name: String,
    pub parent: Uuid,
}

#[derive(Serialize, Deserialize)]
struct TimeValue {
    local: NaiveDateTime,
    offset: Option<i32>,
    zone: Option<String>,
}

/// Whether a value could be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Applied {
    Yes,
    /// It needs a newer version, or something that did not arrive yet.
    NotYet,
}

/// The edits in a value of a shared project, for a photo of this catalog.
pub fn shared_edits(image: ImageId, value: &SharedValue) -> Result<EditGraph, CatalogError> {
    let mut json = value.value.clone();
    if let Some(graph) = json.as_object_mut() {
        graph.insert("image_id".into(), serde_json::to_value(image)?);
    }
    Ok(EditGraph::from_json(&json.to_string())?)
}

impl Catalog {
    /// The fields of a photo that have a value.
    pub(crate) fn photo_fields(
        &self,
        project: Uuid,
        image: ImageId,
    ) -> Result<Vec<SharedField>, CatalogError> {
        let mut fields = vec![
            SharedField::Record,
            SharedField::Edits,
            SharedField::Rating,
            SharedField::Color,
            SharedField::Flag,
            SharedField::Title,
            SharedField::Caption,
            SharedField::Creator,
            SharedField::Copyright,
            SharedField::Location,
            SharedField::CaptureTime,
        ];
        let folders = self.shared_folders_of(project, image)?;
        fields.extend(folders.into_iter().map(SharedField::InFolder));
        let keywords = self.keyword_paths(image)?;
        fields.extend(keywords.iter().map(|names| SharedField::keyword(names)));
        let sql = "SELECT field_id FROM custom_field_values WHERE image_id = ?1";
        let mut statement = self.conn.prepare_cached(sql)?;
        let ids = statement.query_map([image.to_string()], |row| row.get::<_, String>(0))?;
        for id in ids {
            fields.push(SharedField::Custom(CustomFieldId(parse_id(&id?)?)));
        }
        let comments = self.comment_projection(image)?;
        fields.extend(comments.iter().map(|c| SharedField::Comment(c.id)));
        Ok(fields)
    }

    /// What a photo has for a field here.
    pub(crate) fn photo_value(
        &self,
        project: Uuid,
        photo: &ImageRef,
        field: &SharedField,
    ) -> Result<Option<SharedValue>, CatalogError> {
        let text = |value: &Option<String>| value.clone().map(SharedValue::new);
        let description = &photo.description;
        Ok(match field {
            SharedField::Record => {
                let file = serde_json::to_value(shared_file(photo))?;
                Some(SharedValue::new(true).with_details(file))
            }
            SharedField::Name | SharedField::Folder => None,
            SharedField::Edits => Some(self.edits_value(photo.id)?),
            SharedField::Rating => (photo.rating != 0).then(|| SharedValue::new(photo.rating)),
            SharedField::Color => photo.label.map(|label| SharedValue::new(label.as_str())),
            SharedField::Flag => {
                let number = photo.flag.as_number();
                (number != 0).then(|| SharedValue::new(number))
            }
            SharedField::Title => text(&description.title),
            SharedField::Caption => text(&description.caption),
            SharedField::Creator => text(&description.creator),
            SharedField::Copyright => text(&description.copyright),
            SharedField::Location if description.location_is_removed => {
                Some(SharedValue::new(false))
            }
            SharedField::Location => description
                .location
                .map(|location| SharedValue::new(location.to_vec())),
            SharedField::CaptureTime => time_value(photo)?,
            SharedField::Keyword(_) => {
                let mut paths = self.keyword_paths(photo.id)?.into_iter();
                let path = paths.find(|names| SharedField::keyword(names) == *field);
                path.map(SharedValue::new)
            }
            SharedField::Custom(id) => self.custom_value(photo.id, *id)?,
            SharedField::Comment(id) => {
                let comment = self.comment(photo.id, *id)?;
                let value = comment.map(serde_json::to_value);
                value.transpose()?.map(SharedValue::new)
            }
            SharedField::InFolder(folder) => {
                let folders = self.shared_folders_of(project, photo.id)?;
                folders.contains(folder).then(|| SharedValue::new(true))
            }
        })
    }

    /// The edits as they are stored. Reading them would upgrade those of an earlier version, which
    /// is no change of the user, and others could not read them any more.
    fn edits_value(&self, image: ImageId) -> Result<SharedValue, CatalogError> {
        let sql = "SELECT edit_graph FROM images WHERE id = ?1";
        let mut statement = self.conn.prepare_cached(sql)?;
        let json = statement.query_row([image.to_string()], |row| row.get::<_, String>(0));
        let json = json.optional()?;
        let json = json.ok_or_else(|| CatalogError::ImageNotFound(image.to_string()))?;
        let mut value: Value = serde_json::from_str(&json)?;
        if let Some(graph) = value.as_object_mut() {
            graph.remove("image_id");
        }
        let version = value["version"].as_u64().unwrap_or(1) as u32;
        Ok(SharedValue {
            version,
            value,
            details: None,
        })
    }

    fn custom_value(
        &self,
        image: ImageId,
        field: CustomFieldId,
    ) -> Result<Option<SharedValue>, CatalogError> {
        let sql = "SELECT value FROM custom_field_values WHERE image_id = ?1 AND field_id = ?2";
        let mut statement = self.conn.prepare_cached(sql)?;
        let ids = [image.to_string(), field.to_string()];
        let value: Option<String> = statement.query_row(ids, |row| row.get(0)).optional()?;
        let Some(value) = value else {
            return Ok(None);
        };
        let definition = serde_json::to_value(self.custom_field(field)?)?;
        Ok(Some(SharedValue::new(value).with_details(definition)))
    }

    /// The names of the keywords of a photo, each starting at the top level.
    fn keyword_paths(&self, image: ImageId) -> Result<Vec<Vec<String>>, CatalogError> {
        let sql = "SELECT keyword_id FROM keyword_images WHERE image_id = ?1";
        let mut statement = self.conn.prepare_cached(sql)?;
        let ids = statement.query_map([image.to_string()], |row| row.get::<_, i64>(0))?;
        let mut paths = Vec::new();
        for id in ids {
            let mut names = Vec::new();
            let mut next = Some(id?);
            while let Some(id) = next {
                names.push(KEYWORDS.name(self, id)?);
                next = KEYWORDS.parent(self, id)?;
            }
            names.reverse();
            paths.push(names);
        }
        Ok(paths)
    }

    /// The records of the folders of a project that have the photo directly.
    pub(crate) fn shared_folders_of(
        &self,
        project: Uuid,
        image: ImageId,
    ) -> Result<Vec<Uuid>, CatalogError> {
        let mut statement = self.conn.prepare_cached(
            "SELECT record_id FROM folder_images JOIN hub_items USING (folder_id)
             WHERE project_id = ?1 AND folder_images.image_id = ?2 AND NOT is_removed",
        )?;
        let ids = [project.to_string(), image.to_string()];
        let records = statement.query_map(ids, |row| row.get::<_, String>(0))?;
        records.map(|record| parse_id(&record?)).collect()
    }

    /// Replace what a photo has for a field. `author` changed it.
    pub(crate) fn apply_photo_value(
        &self,
        project: Uuid,
        image: ImageId,
        field: &SharedField,
        value: Option<&SharedValue>,
        author: &str,
    ) -> Result<Applied, CatalogError> {
        let json = value.map(|value| &value.value);
        let is_newer = value
            .is_some_and(|value| value.version > lumenark_core::SHARED_VALUE_VERSION)
            && *field != SharedField::Edits;
        if is_newer {
            return Ok(Applied::NotYet);
        }
        let done = match field {
            SharedField::Record | SharedField::Name | SharedField::Folder => true,
            SharedField::Edits => return self.apply_edits(image, value, author),
            SharedField::Rating => {
                let rating = json.map_or(Some(0), Value::as_u64);
                let rating = rating.filter(|rating| *rating <= 5);
                self.set_number(image, "rating", rating.map(|rating| rating as i64))?
            }
            SharedField::Color => match json.and_then(Value::as_str) {
                Some(name) if ColorLabel::from_name(name).is_none() => false,
                None if json.is_some() => false,
                name => {
                    let sql = "UPDATE images SET label = ?1 WHERE id = ?2";
                    self.conn.execute(sql, params![name, image.to_string()])?;
                    true
                }
            },
            SharedField::Flag => {
                let flag = json.map_or(Some(0), Value::as_i64);
                let flag = flag.and_then(|flag| i8::try_from(flag).ok());
                let flag = flag.and_then(Flag::from_number);
                self.set_number(image, "flag", flag.map(|flag| flag.as_number().into()))?
            }
            SharedField::Title => self.apply_text(image, DescriptionText::Title, json)?,
            SharedField::Caption => self.apply_text(image, DescriptionText::Caption, json)?,
            SharedField::Creator => self.apply_text(image, DescriptionText::Creator, json)?,
            SharedField::Copyright => self.apply_text(image, DescriptionText::Copyright, json)?,
            SharedField::Location => self.apply_location(image, json)?,
            SharedField::CaptureTime => self.apply_time(image, value)?,
            SharedField::Keyword(_) => self.apply_keyword(image, field, json)?,
            SharedField::Custom(id) => self.apply_custom(image, *id, value)?,
            SharedField::Comment(id) => {
                let comment = json.map(|json| PhotoComment::deserialize(json).ok());
                match comment {
                    // Deleted comments stay, as in ADR-049.
                    None => true,
                    Some(Some(comment)) if comment.id == *id => self
                        .merge_comments_in_transaction(image, &[comment])
                        .is_ok(),
                    Some(_) => false,
                }
            }
            SharedField::InFolder(folder) => {
                match self.shared_folder(project, *folder)? {
                    Some(folder) if value.is_some() => FOLDERS.link(self, folder, &[image])?,
                    Some(folder) => self.unlink(folder, image)?,
                    None if value.is_some() => return Ok(Applied::NotYet),
                    None => {}
                }
                true
            }
        };
        Ok(if done { Applied::Yes } else { Applied::NotYet })
    }

    /// Whether there was a valid value.
    fn set_number(
        &self,
        image: ImageId,
        column: &'static str,
        value: Option<i64>,
    ) -> Result<bool, CatalogError> {
        if let Some(value) = value {
            let sql = format!("UPDATE images SET {column} = ?1 WHERE id = ?2");
            let mut statement = self.conn.prepare_cached(&sql)?;
            statement.execute(params![value, image.to_string()])?;
        }
        Ok(value.is_some())
    }

    fn apply_edits(
        &self,
        image: ImageId,
        value: Option<&SharedValue>,
        author: &str,
    ) -> Result<Applied, CatalogError> {
        let (_, current) = self.get_image(image)?;
        let graph = match value {
            None => current.at_start(),
            Some(value) if value.version > EditGraph::CURRENT_VERSION => {
                return Ok(Applied::NotYet);
            }
            Some(value) => match shared_edits(image, value) {
                Ok(graph) => graph,
                Err(e) => {
                    tracing::warn!(%image, "Cannot read edits from the Hub: {e}");
                    return Ok(Applied::NotYet);
                }
            },
        };
        if graph != current {
            self.add_step_of(image, &graph, author)?;
        }
        Ok(Applied::Yes)
    }

    fn change_description(
        &self,
        image: ImageId,
        change: impl FnOnce(&mut Description),
    ) -> Result<(), CatalogError> {
        let mut description = self.image(image)?.description;
        change(&mut description);
        self.write_description(image, &description)?;
        self.mark_description_as_own(image)
    }

    fn apply_text(
        &self,
        image: ImageId,
        text: DescriptionText,
        json: Option<&Value>,
    ) -> Result<bool, CatalogError> {
        let value = json.and_then(Value::as_str);
        if json.is_some() && value.is_none() {
            return Ok(false);
        }
        self.change_description(image, |description| {
            let field = match text {
                DescriptionText::Title => &mut description.title,
                DescriptionText::Caption => &mut description.caption,
                DescriptionText::Creator => &mut description.creator,
                DescriptionText::Copyright => &mut description.copyright,
            };
            *field = value.map(str::to_string);
        })?;
        Ok(true)
    }

    fn apply_location(&self, image: ImageId, json: Option<&Value>) -> Result<bool, CatalogError> {
        let (location, is_removed) = match json {
            None => (None, false),
            Some(Value::Bool(false)) => (None, true),
            Some(json) => match <[f64; 2]>::deserialize(json) {
                Ok([latitude, longitude]) if latitude.abs() <= 90.0 && longitude.abs() <= 180.0 => {
                    (Some([latitude, longitude]), false)
                }
                _ => return Ok(false),
            },
        };
        self.change_description(image, |description| {
            description.location = location;
            description.location_is_removed = is_removed;
        })?;
        Ok(true)
    }

    /// Unknown capture times stay as they are, because the time of the file is as good.
    fn apply_time(
        &self,
        image: ImageId,
        value: Option<&SharedValue>,
    ) -> Result<bool, CatalogError> {
        let Some(value) = value else {
            let sql = "UPDATE images SET has_capture_time = 0 WHERE id = ?1";
            self.conn.execute(sql, [image.to_string()])?;
            return Ok(true);
        };
        let Ok(time) = TimeValue::deserialize(&value.value) else {
            return Ok(false);
        };
        let details = value.details.as_ref();
        let details =
            details.and_then(|json| CaptureTimeDetails::from_json(&json.to_string()).ok());
        let mut details =
            details.unwrap_or_else(|| CaptureTimeDetails::new(CaptureTimeProvenance::User));
        details.offset_seconds = time.offset;
        details.zone_name = time.zone;
        let update = CaptureTimeUpdate {
            time: time.local,
            is_known: true,
            details: Some(details),
        };
        self.write_capture_time(image, &update)?;
        Ok(true)
    }

    fn apply_keyword(
        &self,
        image: ImageId,
        field: &SharedField,
        json: Option<&Value>,
    ) -> Result<bool, CatalogError> {
        if let Some(json) = json {
            let Ok(names) = Vec::<String>::deserialize(json) else {
                return Ok(false);
            };
            let is_same = SharedField::keyword(&names) == *field;
            let names = names.iter().map(String::as_str);
            let keyword = self.keyword_with_names(None, names)?;
            if let Some(keyword) = keyword.filter(|_| is_same) {
                self.link_keyword(keyword, image)?;
            }
            return Ok(is_same);
        }
        let sql = "SELECT keyword_id FROM keyword_images WHERE image_id = ?1";
        let mut statement = self.conn.prepare_cached(sql)?;
        let ids = statement.query_map([image.to_string()], |row| row.get::<_, i64>(0))?;
        let ids = ids.collect::<Result<Vec<_>, _>>()?;
        for (id, names) in ids.iter().zip(self.keyword_paths(image)?) {
            if SharedField::keyword(&names) == *field {
                let sql = "DELETE FROM keyword_images WHERE keyword_id = ?1 AND image_id = ?2";
                self.conn.execute(sql, params![id, image.to_string()])?;
            }
        }
        Ok(true)
    }

    fn apply_custom(
        &self,
        image: ImageId,
        id: CustomFieldId,
        value: Option<&SharedValue>,
    ) -> Result<bool, CatalogError> {
        let Some(value) = value else {
            let sql = "DELETE FROM custom_field_values WHERE image_id = ?1 AND field_id = ?2";
            let ids = [image.to_string(), id.to_string()];
            self.conn.execute(sql, ids)?;
            return Ok(true);
        };
        let details = value.details.as_ref();
        let definition = details.and_then(|json| CustomFieldDefinition::deserialize(json).ok());
        let (Some(definition), Some(text)) = (definition, value.value.as_str()) else {
            return Ok(false);
        };
        if definition.id != id {
            return Ok(false);
        }
        let field = CustomMetadataField::new(definition, Some(text.to_string()));
        let mut report = CustomMetadataImportReport::default();
        self.import_custom_metadata(image, &[field], &mut report)?;
        // Another field here can have the same name. The value waits until that is different.
        Ok(self.custom_value(image, id)?.is_some())
    }

    pub(crate) fn unlink(&self, folder: i64, image: ImageId) -> Result<(), CatalogError> {
        let sql = "DELETE FROM folder_images WHERE folder_id = ?1 AND image_id = ?2";
        let mut statement = self.conn.prepare_cached(sql)?;
        statement.execute(params![folder, image.to_string()])?;
        Ok(())
    }

    /// The folder with a record. `None` if there is none here.
    pub(crate) fn shared_folder(
        &self,
        project: Uuid,
        record: Uuid,
    ) -> Result<Option<i64>, CatalogError> {
        let mut statement = self.conn.prepare_cached(
            "SELECT folder_id FROM hub_items JOIN folders ON folders.id = folder_id
             WHERE project_id = ?1 AND record_id = ?2",
        )?;
        let ids = [project.to_string(), record.to_string()];
        Ok(statement.query_row(ids, |row| row.get(0)).optional()?)
    }

    /// Add a photo that somebody else shared. It uses the file of a photo with the same content if
    /// there is one, and otherwise one in `folder` that does not exist yet. Returns whether the
    /// file is here. `None` if this version cannot use the photo.
    pub(crate) fn insert_shared_photo(
        &self,
        value: &SharedValue,
        folder: &std::path::Path,
    ) -> Result<Option<(ImageId, &'static str)>, CatalogError> {
        let file = value.details.as_ref();
        let file = file.and_then(|json| SharedFile::deserialize(json).ok());
        let Some(file) = file else {
            return Ok(None);
        };
        let format = ImageFormat::from_extension(&file.format);
        let Some(format) =
            format.filter(|format| format.is_video() || (file.width > 0 && file.height > 0))
        else {
            return Ok(None);
        };
        let same = self.find_by_hash(&file.hash)?;
        let same = same.iter().min_by_key(|image| image.variant);
        let path = match same {
            Some(image) => image.path.clone(),
            None => self.free_path(folder, &file.name, format)?,
        };
        let mut image = ImageRef::new(path, file.width, file.height, format, file.hash);
        if let Some(same) = same {
            let sql = "SELECT MAX(variant) + 1 FROM images WHERE path = ?1";
            let path = same.path.to_string_lossy().to_string();
            image.variant = self.conn.query_row(sql, [path], |row| row.get(0))?;
        }
        image.camera = file.camera;
        image.captured_at = file.time;
        self.insert_image(&image)?;

        let sql = "SELECT EXISTS (SELECT 1 FROM hub_items JOIN images ON images.id = image_id
                   WHERE path = ?1 AND file = 'missing')";
        let path = image.path.to_string_lossy().to_string();
        let is_missing: bool = self.conn.query_row(sql, [path], |row| row.get(0))?;
        // It can be from a project that was not shared any more before the file arrived.
        let is_received = folder
            .parent()
            .is_some_and(|all| image.path.starts_with(all));
        let is_missing = is_missing || (is_received && !image.path.exists());
        Ok(Some((
            image.id,
            match same {
                None => "missing",
                Some(_) if is_missing => "missing",
                Some(_) if is_received => "received",
                Some(_) => "own",
            },
        )))
    }

    /// A path for a file with a name that somebody else has chosen.
    fn free_path(
        &self,
        folder: &std::path::Path,
        name: &str,
        format: ImageFormat,
    ) -> Result<std::path::PathBuf, CatalogError> {
        let name = safe_name(name);
        let (stem, extension) = match name.rsplit_once('.') {
            Some((stem, extension))
                if !stem.is_empty() && ImageFormat::from_extension(extension) == Some(format) =>
            {
                (stem, extension)
            }
            _ => (name.as_str(), format.as_str()),
        };
        let stem: String = stem.chars().take(MAX_FILE_NAME).collect();
        let mut number = 1;
        loop {
            let path = folder.join(match number {
                1 => format!("{stem}.{extension}"),
                _ => format!("{stem} {number}.{extension}"),
            });
            if self.find_by_path(&path)?.is_none() && !path.exists() {
                return Ok(path);
            }
            number += 1;
        }
    }

    /// Photos that are directly in one of these folders.
    pub(crate) fn photos_in(&self, folders: &[i64]) -> Result<Vec<ImageId>, CatalogError> {
        let sql = "SELECT image_id FROM folder_images WHERE folder_id = ?1";
        let mut statement = self.conn.prepare_cached(sql)?;
        let mut found = std::collections::BTreeSet::new();
        for folder in folders {
            let images = statement.query_map([folder], |row| row.get::<_, String>(0))?;
            for image in images {
                found.insert(image?);
            }
        }
        Ok(found
            .iter()
            .map(|id| image_id(id))
            .collect::<Result<_, _>>()?)
    }
}

fn shared_file(photo: &ImageRef) -> SharedFile {
    SharedFile {
        name: photo.filename.clone(),
        hash: photo.file_hash.clone(),
        format: photo.format.as_str().to_string(),
        width: photo.width,
        height: photo.height,
        camera: photo.camera.clone(),
        time: photo.captured_at,
    }
}

/// Only if the photo says when it was taken. The time of its file can be different on each computer.
fn time_value(photo: &ImageRef) -> Result<Option<SharedValue>, CatalogError> {
    let Some(local) = photo.captured_at.filter(|_| photo.has_capture_time) else {
        return Ok(None);
    };
    let details: Option<&CaptureTimeDetails> = photo.capture_time_details.as_ref();
    let value = SharedValue::new(serde_json::to_value(TimeValue {
        local,
        offset: details.and_then(|details| details.offset_seconds),
        zone: details.and_then(|details| details.zone_name.clone()),
    })?);
    Ok(Some(match details {
        Some(details) => value.with_details(serde_json::to_value(details)?),
        None => value,
    }))
}

/// A name that is a single file in a folder on all systems.
fn safe_name(name: &str) -> String {
    let is_unsafe = |c: char| c.is_control() || r#"/\:*?"<>|"#.contains(c);
    let name = name.replace(is_unsafe, "_");
    let name = name.trim_matches(|c: char| c == '.' || c.is_whitespace());
    let stem = name.split('.').next().unwrap_or_default().to_uppercase();
    let is_device = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str())
        || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")));
    match name {
        "" => "Photo".to_string(),
        name if is_device => format!("_{name}"),
        name => name.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_names_of_others_stay_in_the_folder() {
        for (name, expected) in [
            ("a.cr3", "a.cr3"),
            ("../../etc/passwd", "_.._etc_passwd"),
            ("C:\\x.jpg", "C__x.jpg"),
            ("nul.jpg", "_nul.jpg"),
            (" .. ", "Photo"),
        ] {
            assert_eq!(safe_name(name), expected);
        }
        let catalog = Catalog::in_memory().unwrap();
        let folder = std::path::Path::new("/shared");
        let path = |name| catalog.free_path(folder, name, ImageFormat::Jpeg).unwrap();
        assert_eq!(path("a.JPG"), folder.join("a.JPG"));
        assert_eq!(path("a.exe"), folder.join("a.exe.jpeg"));
        assert!(path(&"é".repeat(500)).file_name().unwrap().len() < 200);
    }
}
