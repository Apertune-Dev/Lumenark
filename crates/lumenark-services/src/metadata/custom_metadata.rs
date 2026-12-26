//! Application workflows for stable custom metadata definitions, values, and templates.

use std::collections::HashSet;

use chrono::Datelike;
use lumenark_catalog::{Catalog, CatalogError};
use lumenark_core::{
    CustomFieldDefinition, CustomFieldId, CustomFieldValueChange, CustomFieldValueUpdate,
    CustomFieldValues, CustomMetadataField, CustomMetadataTemplate, CustomTemplateId, ImageId,
    normalize_custom_field_value, render_custom_template_value,
};

use crate::error::ServiceError;

/// Why one item in a custom-metadata batch was not applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomMetadataFailureKind {
    InvalidValue,
    ImageNotFound,
    FieldNotFound,
    DuplicateUpdate,
}

impl CustomMetadataFailureKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InvalidValue => "invalid_value",
            Self::ImageNotFound => "image_not_found",
            Self::FieldNotFound => "field_not_found",
            Self::DuplicateUpdate => "duplicate_update",
        }
    }
}

/// A rejected item, identified by its stable image/field IDs where applicable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomMetadataFailure {
    pub kind: CustomMetadataFailureKind,
    pub image_id: Option<ImageId>,
    pub field_id: Option<CustomFieldId>,
    pub message: String,
}

/// Successful changes and rejected items from a service batch. Catalog writes for the valid
/// subset are atomic; a database/race error is returned instead of being hidden in this report.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CustomMetadataBatchReport {
    pub changes: Vec<CustomFieldValueChange>,
    pub failures: Vec<CustomMetadataFailure>,
}

impl CustomMetadataBatchReport {
    pub fn is_clean(&self) -> bool {
        self.failures.is_empty()
    }
}

pub fn create_custom_field(
    catalog: &Catalog,
    definition: &CustomFieldDefinition,
) -> Result<CustomFieldDefinition, ServiceError> {
    Ok(catalog.create_custom_field(definition)?)
}

pub fn custom_field_definitions(
    catalog: &Catalog,
) -> Result<Vec<CustomFieldDefinition>, ServiceError> {
    Ok(catalog.custom_field_definitions()?)
}

pub fn rename_custom_field(
    catalog: &Catalog,
    id: CustomFieldId,
    name: &str,
    namespace: &str,
) -> Result<CustomFieldDefinition, ServiceError> {
    Ok(catalog.rename_custom_field(id, name, namespace)?)
}

pub fn delete_custom_field(catalog: &Catalog, id: CustomFieldId) -> Result<(), ServiceError> {
    Ok(catalog.delete_custom_field(id)?)
}

pub fn custom_field_values(
    catalog: &Catalog,
    image_id: ImageId,
) -> Result<CustomFieldValues, ServiceError> {
    Ok(catalog.custom_field_values(image_id)?)
}

/// Join stable definitions to one variant's values for XMP, export, and MCP projections.
pub fn custom_metadata_projection(
    catalog: &Catalog,
    image_id: ImageId,
) -> Result<Vec<CustomMetadataField>, ServiceError> {
    let definitions = catalog.custom_field_definitions()?;
    let values = catalog.custom_field_values(image_id)?;
    Ok(definitions
        .into_iter()
        .map(|definition| {
            let value = values.get(&definition.id).cloned();
            CustomMetadataField::new(definition, value)
        })
        .collect())
}

pub fn create_custom_template(
    catalog: &Catalog,
    template: &CustomMetadataTemplate,
) -> Result<CustomMetadataTemplate, ServiceError> {
    Ok(catalog.create_custom_template(template)?)
}

pub fn custom_metadata_templates(
    catalog: &Catalog,
) -> Result<Vec<CustomMetadataTemplate>, ServiceError> {
    Ok(catalog.custom_metadata_templates()?)
}

pub fn rename_custom_template(
    catalog: &Catalog,
    id: CustomTemplateId,
    name: &str,
) -> Result<CustomMetadataTemplate, ServiceError> {
    Ok(catalog.rename_custom_template(id, name)?)
}

pub fn delete_custom_template(catalog: &Catalog, id: CustomTemplateId) -> Result<(), ServiceError> {
    Ok(catalog.delete_custom_template(id)?)
}

/// Validate items independently, apply the valid subset atomically, and report rejected items.
/// The first occurrence of an image/field pair wins; later duplicates are reported.
pub fn set_custom_field_values(
    catalog: &Catalog,
    updates: &[CustomFieldValueUpdate],
) -> Result<CustomMetadataBatchReport, ServiceError> {
    let (valid, failures) = validate_custom_updates(catalog, updates, false)?;
    let changes = if valid.is_empty() {
        Vec::new()
    } else {
        catalog.set_custom_field_values(&valid)?
    };
    Ok(CustomMetadataBatchReport { changes, failures })
}

/// Fill only values that are absent when the catalog write transaction runs. Validation failures
/// are reported per item, while a database/race failure is returned to the caller.
pub fn fill_custom_field_values(
    catalog: &Catalog,
    updates: &[CustomFieldValueUpdate],
) -> Result<CustomMetadataBatchReport, ServiceError> {
    let (valid, failures) = validate_custom_updates(catalog, updates, true)?;
    let changes = if valid.is_empty() {
        Vec::new()
    } else {
        catalog.fill_custom_field_values(&valid)?
    };
    Ok(CustomMetadataBatchReport { changes, failures })
}

fn validate_custom_updates(
    catalog: &Catalog,
    updates: &[CustomFieldValueUpdate],
    fill_only: bool,
) -> Result<(Vec<CustomFieldValueUpdate>, Vec<CustomMetadataFailure>), ServiceError> {
    let mut valid = Vec::new();
    let mut failures = Vec::new();
    let mut seen = HashSet::new();
    for update in updates {
        let identity = (update.image_id, update.field_id);
        if !seen.insert(identity) {
            failures.push(failure(
                CustomMetadataFailureKind::DuplicateUpdate,
                Some(update.image_id),
                Some(update.field_id),
                "duplicate custom-value update; the first occurrence wins",
            ));
            continue;
        }
        let value = match update
            .value
            .as_deref()
            .map(normalize_custom_field_value)
            .transpose()
        {
            Ok(value) => value,
            Err(error) => {
                failures.push(failure(
                    CustomMetadataFailureKind::InvalidValue,
                    Some(update.image_id),
                    Some(update.field_id),
                    error.to_string(),
                ));
                continue;
            }
        };
        if fill_only && value.is_none() {
            failures.push(failure(
                CustomMetadataFailureKind::InvalidValue,
                Some(update.image_id),
                Some(update.field_id),
                "a fill-only custom-value update needs a value",
            ));
            continue;
        }
        match catalog.image(update.image_id) {
            Ok(_) => {}
            Err(CatalogError::ImageNotFound(_)) => {
                failures.push(failure(
                    CustomMetadataFailureKind::ImageNotFound,
                    Some(update.image_id),
                    Some(update.field_id),
                    "image is not in the catalog",
                ));
                continue;
            }
            Err(error) => return Err(error.into()),
        }
        match catalog.custom_field(update.field_id) {
            Ok(Some(_)) => {}
            Ok(None) => {
                failures.push(failure(
                    CustomMetadataFailureKind::FieldNotFound,
                    Some(update.image_id),
                    Some(update.field_id),
                    "custom field is not in the catalog",
                ));
                continue;
            }
            Err(error) => return Err(error.into()),
        }
        valid.push(CustomFieldValueUpdate {
            image_id: update.image_id,
            field_id: update.field_id,
            value,
        });
    }
    Ok((valid, failures))
}

/// Apply a template to the supplied variants. Existing and intentionally cleared values are
/// left alone. `{year}` is rendered independently from each variant's capture time.
pub fn apply_custom_metadata_template(
    catalog: &Catalog,
    template_id: CustomTemplateId,
    image_ids: &[ImageId],
) -> Result<CustomMetadataBatchReport, ServiceError> {
    let template = catalog
        .custom_template(template_id)?
        .ok_or_else(|| CatalogError::CustomTemplateNotFound(template_id.to_string()))?;
    for value in &template.values {
        if catalog.custom_field(value.field_id)?.is_none() {
            return Err(CatalogError::CustomFieldNotFound(value.field_id.to_string()).into());
        }
    }

    let mut updates = Vec::new();
    let mut failures = Vec::new();
    let mut seen_images = HashSet::new();
    for &image_id in image_ids {
        if !seen_images.insert(image_id) {
            failures.push(failure(
                CustomMetadataFailureKind::DuplicateUpdate,
                Some(image_id),
                None,
                "duplicate image in template application",
            ));
            continue;
        }
        let image = match catalog.image(image_id) {
            Ok(image) => image,
            Err(CatalogError::ImageNotFound(_)) => {
                failures.push(failure(
                    CustomMetadataFailureKind::ImageNotFound,
                    Some(image_id),
                    None,
                    "image is not in the catalog",
                ));
                continue;
            }
            Err(error) => return Err(error.into()),
        };
        let year = image.captured_at.map(|time| time.year());
        let values = catalog.custom_field_values(image_id)?;
        for value in &template.values {
            if values.contains_key(&value.field_id) {
                continue;
            }
            let rendered = render_custom_template_value(&value.value, year);
            if rendered.is_empty() {
                continue;
            }
            updates.push(CustomFieldValueUpdate {
                image_id,
                field_id: value.field_id,
                value: Some(rendered),
            });
        }
    }
    let mut report = fill_custom_field_values(catalog, &updates)?;
    report.failures.extend(failures);
    Ok(report)
}

fn failure(
    kind: CustomMetadataFailureKind,
    image_id: Option<ImageId>,
    field_id: Option<CustomFieldId>,
    message: impl Into<String>,
) -> CustomMetadataFailure {
    CustomMetadataFailure {
        kind,
        image_id,
        field_id,
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::{CustomTemplateValue, ImageFormat, ImageRef};

    use super::*;

    fn image(catalog: &Catalog, path: &str) -> ImageId {
        let image = ImageRef::new(path.into(), 6, 4, ImageFormat::Jpeg, "hash".into());
        catalog.insert_image(&image).unwrap();
        image.id
    }

    fn image_with_year(catalog: &Catalog, path: &str, year: i32) -> ImageId {
        let mut image = ImageRef::new(path.into(), 6, 4, ImageFormat::Jpeg, "hash".into());
        image.captured_at = chrono::NaiveDate::from_ymd_opt(year, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap()
            .into();
        catalog.insert_image(&image).unwrap();
        image.id
    }

    fn field(catalog: &Catalog, name: &str) -> CustomFieldDefinition {
        catalog
            .create_custom_field(&CustomFieldDefinition::new(name, "com.example"))
            .unwrap()
    }

    fn update(
        image_id: ImageId,
        field_id: CustomFieldId,
        value: Option<&str>,
    ) -> CustomFieldValueUpdate {
        CustomFieldValueUpdate {
            image_id,
            field_id,
            value: value.map(str::to_string),
        }
    }

    #[test]
    fn batch_reports_invalid_items_and_applies_valid_ones() {
        let catalog = Catalog::in_memory().unwrap();
        let image_id = image(&catalog, "/a.jpg");
        let definition = field(&catalog, "Client");
        let other = field(&catalog, "Other");
        let missing_field = CustomFieldId::new();
        let report = set_custom_field_values(
            &catalog,
            &[
                update(image_id, definition.id, Some(" Acme ")),
                update(ImageId::new(), definition.id, Some("missing image")),
                update(image_id, missing_field, Some("missing field")),
                update(image_id, other.id, Some("bad\0value")),
                update(image_id, definition.id, Some("duplicate")),
            ],
        )
        .unwrap();
        assert_eq!(report.changes.len(), 1);
        assert_eq!(report.changes[0].after.as_deref(), Some("Acme"));
        assert_eq!(report.failures.len(), 4);
        assert_eq!(
            report.failures[0].kind,
            CustomMetadataFailureKind::ImageNotFound
        );
        assert_eq!(
            report.failures[1].kind,
            CustomMetadataFailureKind::FieldNotFound
        );
        assert_eq!(
            report.failures[2].kind,
            CustomMetadataFailureKind::InvalidValue
        );
        assert_eq!(
            report.failures[3].kind,
            CustomMetadataFailureKind::DuplicateUpdate
        );
        assert_eq!(
            catalog.custom_field_values(image_id).unwrap()[&definition.id],
            "Acme"
        );
        assert!(!report.is_clean());
        let fill_report =
            fill_custom_field_values(&catalog, &[update(image_id, definition.id, None)]).unwrap();
        assert_eq!(fill_report.changes.len(), 0);
        assert_eq!(fill_report.failures.len(), 1);
        assert_eq!(
            fill_report.failures[0].kind,
            CustomMetadataFailureKind::InvalidValue
        );
        assert_eq!(
            catalog.custom_field_values(image_id).unwrap()[&definition.id],
            "Acme"
        );
    }

    #[test]
    fn templates_fill_only_unknown_values_and_report_missing_images() {
        let catalog = Catalog::in_memory().unwrap();
        let image_id = image_with_year(&catalog, "/a.jpg", 2025);
        let existing = field(&catalog, "Existing");
        let cleared = field(&catalog, "Cleared");
        let unknown = field(&catalog, "Unknown");
        catalog
            .set_custom_field_values(&[
                update(image_id, existing.id, Some("keep")),
                update(image_id, cleared.id, Some("")),
            ])
            .unwrap();
        let mut template = CustomMetadataTemplate::new("Client");
        for (field_id, value) in [
            (existing.id, "replace"),
            (cleared.id, "replace"),
            (unknown.id, "© {year} Acme"),
        ] {
            template.values.push(CustomTemplateValue {
                field_id,
                value: value.into(),
            });
        }
        let template = catalog.create_custom_template(&template).unwrap();
        let missing = ImageId::new();
        let report =
            apply_custom_metadata_template(&catalog, template.id, &[image_id, missing]).unwrap();
        assert_eq!(report.changes.len(), 1);
        assert_eq!(report.changes[0].field_id, unknown.id);
        assert_eq!(report.changes[0].after.as_deref(), Some("© 2025 Acme"));
        assert_eq!(report.failures.len(), 1);
        assert_eq!(
            report.failures[0].kind,
            CustomMetadataFailureKind::ImageNotFound
        );
        let values = catalog.custom_field_values(image_id).unwrap();
        assert_eq!(values[&existing.id], "keep");
        assert_eq!(values[&cleared.id], "");
        assert_eq!(values[&unknown.id], "© 2025 Acme");

        let second = apply_custom_metadata_template(&catalog, template.id, &[image_id]).unwrap();
        assert!(second.changes.is_empty());
        assert!(second.is_clean());
    }

    #[test]
    fn template_years_are_computed_per_image() {
        let catalog = Catalog::in_memory().unwrap();
        let first_image = image_with_year(&catalog, "/first.jpg", 2024);
        let second_image = image_with_year(&catalog, "/second.jpg", 2026);
        let definition = field(&catalog, "Year");
        let mut template = CustomMetadataTemplate::new("Year");
        template.values.push(CustomTemplateValue {
            field_id: definition.id,
            value: "Captured in {year}".into(),
        });
        let template = catalog.create_custom_template(&template).unwrap();

        let report =
            apply_custom_metadata_template(&catalog, template.id, &[first_image, second_image])
                .unwrap();
        assert_eq!(report.changes.len(), 2);
        assert!(report.is_clean());
        assert_eq!(
            catalog.custom_field_values(first_image).unwrap()[&definition.id],
            "Captured in 2024"
        );
        assert_eq!(
            catalog.custom_field_values(second_image).unwrap()[&definition.id],
            "Captured in 2026"
        );
    }
}
