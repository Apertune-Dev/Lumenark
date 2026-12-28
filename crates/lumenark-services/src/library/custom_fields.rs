//! Custom metadata fields of photos, their definitions, and templates that fill them in.

use std::collections::{HashMap, HashSet};

use chrono::Datelike;
use lumenark_catalog::{Catalog, LibraryChange, PhotoValue};
use lumenark_core::{
    CustomFieldDefinition, CustomFieldId, CustomFieldValueChange, CustomFieldValueUpdate,
    CustomFieldValues, CustomMetadataTemplate, CustomTemplateId, ImageId, USER_NAMESPACE,
};

use super::{Library, LibraryStepKind};
use crate::error::ServiceError;
use crate::metadata::{CustomMetadataBatchReport, set_custom_field_values};

/// The kind of step that can be undone.
const STEP: LibraryStepKind = LibraryStepKind::CustomField;

/// The definitions, the templates, and the values of all photos that have any.
#[derive(Debug, Clone, Default)]
pub(super) struct CustomFields {
    definitions: Vec<CustomFieldDefinition>,
    templates: Vec<CustomMetadataTemplate>,
    values: HashMap<ImageId, CustomFieldValues>,
}

impl CustomFields {
    pub fn read(catalog: &Catalog) -> Result<Self, ServiceError> {
        Ok(Self {
            definitions: catalog.custom_field_definitions()?,
            templates: catalog.custom_metadata_templates()?,
            values: catalog.all_custom_field_values()?,
        })
    }

    /// Read what these photos have again.
    pub fn read_photos(&mut self, catalog: &Catalog, ids: &[ImageId]) -> Result<(), ServiceError> {
        for id in ids {
            self.values.insert(*id, catalog.custom_field_values(*id)?);
        }
        Ok(())
    }

    /// The values that a photo has.
    pub fn texts(&self, id: ImageId) -> impl Iterator<Item = &str> {
        let values = self.values.get(&id).into_iter().flat_map(|v| v.values());
        values.map(String::as_str)
    }

    /// Photos with a value in a field whose name contains `word`, which is in lower case.
    pub fn photos_with_name(&self, word: &str) -> HashSet<ImageId> {
        let definitions = self.definitions.iter();
        let fields: Vec<_> = definitions
            .filter(|field| field.name.to_lowercase().contains(word))
            .map(|field| field.id)
            .collect();
        if fields.is_empty() {
            return HashSet::new();
        }
        let photos = self.values.iter().filter(|(_, values)| {
            let mut found = fields.iter().filter_map(|field| values.get(field));
            found.any(|value| !value.is_empty())
        });
        photos.map(|(id, _)| *id).collect()
    }

    fn update(&mut self, changes: &[CustomFieldValueChange]) {
        for change in changes {
            let values = self.values.entry(change.image_id).or_default();
            match &change.after {
                Some(value) => values.insert(change.field_id, value.clone()),
                None => values.remove(&change.field_id),
            };
        }
    }
}

impl Library {
    /// All custom fields, sorted by name within their namespaces.
    pub fn custom_fields(&self) -> &[CustomFieldDefinition] {
        &self.custom_fields.definitions
    }

    /// The value of a photo. Empty if it is unknown or was removed.
    pub fn custom_value(&self, id: ImageId, field: CustomFieldId) -> &str {
        let values = self.custom_fields.values.get(&id);
        let value = values.and_then(|values| values.get(&field));
        value.map(String::as_str).unwrap_or_default()
    }

    /// The number of photos that have a value.
    pub fn count_with_custom_field(&self, field: CustomFieldId) -> usize {
        let values = self.custom_fields.values.values();
        let values = values.filter_map(|values| values.get(&field));
        values.filter(|value| !value.is_empty()).count()
    }

    /// Create a field for texts of the user.
    pub fn create_custom_field(
        &mut self,
        catalog: &Catalog,
        name: &str,
    ) -> Result<CustomFieldDefinition, ServiceError> {
        let definition = CustomFieldDefinition::new(name, USER_NAMESPACE);
        let definition = catalog.create_custom_field(&definition)?;
        self.custom_fields.definitions = catalog.custom_field_definitions()?;
        Ok(definition)
    }

    /// Rename a field. Photos and templates keep their values.
    pub fn rename_custom_field(
        &mut self,
        catalog: &Catalog,
        id: CustomFieldId,
        name: &str,
    ) -> Result<(), ServiceError> {
        // The memory can be older than a change by another program.
        if let Some(definition) = catalog.custom_field(id)? {
            catalog.rename_custom_field(id, name, &definition.namespace)?;
        }
        self.custom_fields.definitions = catalog.custom_field_definitions()?;
        Ok(())
    }

    /// Delete a field that nothing ever used. Others would be missing in what can be undone.
    pub fn delete_custom_field(
        &mut self,
        catalog: &Catalog,
        id: CustomFieldId,
    ) -> Result<(), ServiceError> {
        catalog.delete_custom_field(id)?;
        self.custom_fields.definitions = catalog.custom_field_definitions()?;
        Ok(())
    }

    /// Change a field of photos, or remove its text if `value` is empty.
    ///
    /// Photos remember that a text was removed. Those that never had one do not change then.
    pub fn set_custom_value(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
        field: CustomFieldId,
        value: &str,
    ) -> Result<(), ServiceError> {
        let value = value.trim();
        let changed = ids
            .iter()
            .filter(|id| self.custom_value(**id, field) != value);
        let updates: Vec<_> = changed
            .map(|id| CustomFieldValueUpdate {
                image_id: *id,
                field_id: field,
                value: Some(value.to_string()),
            })
            .collect();
        if !updates.is_empty() {
            let changes = catalog.set_custom_field_values(&updates)?;
            self.add_custom_changes(catalog, STEP, &changes);
        }
        Ok(())
    }

    /// Set several values, and report those that are not possible.
    pub fn set_custom_values(
        &mut self,
        catalog: &Catalog,
        updates: &[CustomFieldValueUpdate],
    ) -> Result<CustomMetadataBatchReport, ServiceError> {
        let report = set_custom_field_values(catalog, updates)?;
        self.add_custom_changes(catalog, STEP, &report.changes);
        Ok(report)
    }

    /// All templates, sorted by name.
    pub fn custom_templates(&self) -> &[CustomMetadataTemplate] {
        &self.custom_fields.templates
    }

    /// Store a new template, or replace the one with the same ID. Photos do not change.
    pub fn save_custom_template(
        &mut self,
        catalog: &Catalog,
        template: &CustomMetadataTemplate,
    ) -> Result<(), ServiceError> {
        if catalog.custom_template(template.id)?.is_some() {
            catalog.replace_custom_template(template)?;
        } else {
            catalog.create_custom_template(template)?;
        }
        self.custom_fields.templates = catalog.custom_metadata_templates()?;
        Ok(())
    }

    /// Delete a template. Photos keep their values.
    pub fn delete_custom_template(
        &mut self,
        catalog: &Catalog,
        id: CustomTemplateId,
    ) -> Result<(), ServiceError> {
        catalog.delete_custom_template(id)?;
        self.custom_fields.templates = catalog.custom_metadata_templates()?;
        Ok(())
    }

    /// Fill in the values of a template where photos have none, and none was removed. Returns the
    /// number of photos that changed.
    pub fn apply_custom_template(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
        id: CustomTemplateId,
    ) -> Result<usize, ServiceError> {
        let templates = self.custom_templates().iter();
        let Some(template) = templates.into_iter().find(|template| template.id == id) else {
            return Ok(0);
        };
        let mut updates = Vec::new();
        for image in ids.iter().filter_map(|id| self.image(*id)) {
            let known = self.custom_fields.values.get(&image.id);
            let year = image.captured_at.map(|time| time.year());
            let missing = template
                .render(year)
                .filter(|(field, _)| known.is_none_or(|known| !known.contains_key(field)));
            updates.extend(missing.map(|(field_id, value)| CustomFieldValueUpdate {
                image_id: image.id,
                field_id,
                value: Some(value),
            }));
        }
        if updates.is_empty() {
            return Ok(0);
        }
        let changes = catalog.fill_custom_field_values(&updates)?;
        self.add_custom_changes(catalog, LibraryStepKind::MetadataTemplate, &changes);
        let changed: HashSet<_> = changes.iter().map(|change| change.image_id).collect();
        Ok(changed.len())
    }

    /// Remember changes that are in the catalog already, as one step that can be undone.
    fn add_custom_changes(
        &mut self,
        catalog: &Catalog,
        kind: LibraryStepKind,
        changes: &[CustomFieldValueChange],
    ) {
        self.custom_fields.update(changes);
        let value =
            |change: &CustomFieldValueChange, value: &Option<String>| PhotoValue::CustomField {
                field_id: change.field_id,
                value: value.clone(),
            };
        let changes = changes.iter().map(|change| LibraryChange::Value {
            image: change.image_id,
            before: value(change, &change.before),
            after: value(change, &change.after),
        });
        self.steps.record(catalog, kind, changes.collect(), false);
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::{CustomTemplateValue, ImageFormat, ImageRef, PhotoFilter, Place};

    use super::*;

    fn library() -> (Catalog, Library, Vec<ImageId>) {
        let catalog = Catalog::in_memory().unwrap();
        let mut ids = Vec::new();
        for name in ["a.jpg", "b.jpg", "c.jpg"] {
            let path = format!("/photos/{name}").into();
            let image = ImageRef::new(path, 60, 40, ImageFormat::Jpeg, String::new());
            catalog.insert_image(&image).unwrap();
            ids.push(image.id);
        }
        let library = Library::load(&catalog).unwrap();
        (catalog, library, ids)
    }

    fn found(library: &Library, text: &str) -> HashSet<ImageId> {
        let filter = PhotoFilter {
            text: text.into(),
            ..PhotoFilter::default()
        };
        library
            .photos(Place::AllPhotos, &filter)
            .into_iter()
            .collect()
    }

    #[test]
    fn test_values_are_undone_together() {
        let (catalog, mut library, ids) = library();
        let field = library.create_custom_field(&catalog, " Client ").unwrap();
        assert_eq!((&*field.name, &*field.label()), ("Client", "Client"));
        let set = |library: &mut Library, ids: &[ImageId], value| {
            library
                .set_custom_value(&catalog, ids, field.id, value)
                .unwrap();
        };
        set(&mut library, &ids[..1], "Müller");
        set(&mut library, &ids[..2], " Årets jul ");
        assert_eq!(library.custom_value(ids[1], field.id), "Årets jul");
        assert_eq!(library.count_with_custom_field(field.id), 2);

        library.undo(&catalog).unwrap();
        assert_eq!(library.custom_value(ids[0], field.id), "Müller");
        assert_eq!(library.custom_value(ids[1], field.id), "");
        library.redo(&catalog).unwrap();
        assert_eq!(library.custom_value(ids[0], field.id), "Årets jul");

        // The third photo never had a text, so a template may still fill it in.
        set(&mut library, &ids, "");
        let stored = catalog.all_custom_field_values().unwrap();
        assert_eq!(stored[&ids[0]][&field.id], "");
        assert!(!stored.contains_key(&ids[2]));
        assert_eq!(library.count_with_custom_field(field.id), 0);
        // The memory contains the same as the catalog.
        library.undo(&catalog).unwrap();
        let reloaded = Library::load(&catalog).unwrap();
        for id in ids {
            let value = library.custom_value(id, field.id);
            assert_eq!(reloaded.custom_value(id, field.id), value);
        }
    }

    #[test]
    fn test_search() {
        let (catalog, mut library, ids) = library();
        let client = library.create_custom_field(&catalog, "Client").unwrap().id;
        let job = library.create_custom_field(&catalog, "Job").unwrap().id;
        library
            .set_custom_value(&catalog, &ids[..2], client, "ÅRETS Jul")
            .unwrap();
        library
            .set_custom_value(&catalog, &ids[1..], job, "42")
            .unwrap();
        library
            .set_custom_value(&catalog, &ids[2..], job, "")
            .unwrap();
        assert_eq!(found(&library, "årets"), HashSet::from([ids[0], ids[1]]));
        assert_eq!(found(&library, "jul 42"), HashSet::from([ids[1]]));
        // The name of a field finds photos that have a text in it.
        assert_eq!(found(&library, "job"), HashSet::from([ids[1]]));
        assert!(found(&library, "client 43").is_empty());
    }

    #[test]
    fn test_templates_only_fill_in() {
        let (catalog, mut library, ids) = library();
        let client = library.create_custom_field(&catalog, "Client").unwrap().id;
        let rights = library.create_custom_field(&catalog, "Rights").unwrap().id;
        let set = |library: &mut Library, id: ImageId, value| {
            library
                .set_custom_value(&catalog, &[id], client, value)
                .unwrap();
        };
        set(&mut library, ids[0], "Known");
        set(&mut library, ids[1], "Removed");
        set(&mut library, ids[1], "");

        let value = |field_id, value: &str| CustomTemplateValue {
            field_id,
            value: value.into(),
        };
        let mut template = CustomMetadataTemplate::new("Studio");
        template.values = vec![value(client, "Acme"), value(rights, "{year}")];
        library.save_custom_template(&catalog, &template).unwrap();
        // None of the photos has a date, so there is no year.
        let apply = |library: &mut Library| {
            library
                .apply_custom_template(&catalog, &ids, template.id)
                .unwrap()
        };
        assert_eq!(apply(&mut library), 1);
        let clients = |library: &Library| -> Vec<String> {
            let values = ids.iter().map(|id| library.custom_value(*id, client));
            values.map(String::from).collect()
        };
        assert_eq!(clients(&library), ["Known", "", "Acme"]);
        assert_eq!(
            library.kind_of_undo(),
            Some(LibraryStepKind::MetadataTemplate)
        );

        template.name = "Office".into();
        template.values = vec![value(rights, "© {year} Acme")];
        library.save_custom_template(&catalog, &template).unwrap();
        assert_eq!(library.custom_templates(), [template.clone()]);
        assert_eq!(apply(&mut library), 3);
        assert_eq!(library.custom_value(ids[1], rights), "© Acme");
        library.undo(&catalog).unwrap();
        assert_eq!(library.custom_value(ids[1], rights), "");

        library
            .delete_custom_template(&catalog, template.id)
            .unwrap();
        assert_eq!(apply(&mut library), 0);
        assert_eq!(clients(&library), ["Known", "", "Acme"]);
    }

    #[test]
    fn test_only_unused_fields_can_be_deleted() {
        let (catalog, mut library, ids) = library();
        let used = library.create_custom_field(&catalog, "Client").unwrap().id;
        let unused = library.create_custom_field(&catalog, "Job").unwrap().id;
        assert!(library.create_custom_field(&catalog, "CLIENT").is_err());
        library
            .set_custom_value(&catalog, &ids, used, "Me")
            .unwrap();
        library.undo(&catalog).unwrap();

        let deletable = catalog.deletable_custom_fields().unwrap();
        assert_eq!(deletable, HashSet::from([unused]));
        assert!(library.delete_custom_field(&catalog, used).is_err());
        library.delete_custom_field(&catalog, unused).unwrap();
        library
            .rename_custom_field(&catalog, used, "Customer")
            .unwrap();
        let names = library.custom_fields().iter().map(|field| &*field.name);
        assert_eq!(names.collect::<Vec<_>>(), ["Customer"]);
        library.redo(&catalog).unwrap();
        assert_eq!(library.custom_value(ids[2], used), "Me");
    }
}
