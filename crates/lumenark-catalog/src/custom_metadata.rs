//! Stable custom-field definitions, normalized variant values, and metadata templates.

use std::collections::{HashMap, HashSet};

use lumenark_core::{
    CustomFieldDefinition, CustomFieldId, CustomFieldScope, CustomFieldType,
    CustomFieldValueChange, CustomFieldValueUpdate, CustomFieldValues, CustomMetadataField,
    CustomMetadataImportReport, CustomMetadataIssue, CustomMetadataIssueKind,
    CustomMetadataTemplate, CustomTemplateId, CustomTemplateValue, FolderId, ImageId, SharedKind,
    normalize_custom_field_value,
};
use rusqlite::{Connection, OptionalExtension, Row, params};
use uuid::Uuid;

use crate::error::CatalogError;
use crate::store::{Catalog, invalid_text};

impl Catalog {
    /// Create a definition after normalizing and validating it. The returned value is what was stored.
    pub fn create_custom_field(
        &self,
        definition: &CustomFieldDefinition,
    ) -> Result<CustomFieldDefinition, CatalogError> {
        let definition = definition.normalized().map_err(invalid_custom)?;
        let tx = self.write_transaction()?;
        if definition_name_exists(&tx, &definition, None)? {
            return Err(CatalogError::CustomMetadataNameExists(definition.name));
        }
        insert_custom_field(&tx, &definition)?;
        tx.commit()?;
        Ok(definition)
    }

    pub fn custom_field(
        &self,
        id: CustomFieldId,
    ) -> Result<Option<CustomFieldDefinition>, CatalogError> {
        custom_field_in_connection(&self.conn, id)
    }

    pub fn custom_field_definitions(&self) -> Result<Vec<CustomFieldDefinition>, CatalogError> {
        let mut statement = self.conn.prepare(
            "SELECT id, name, namespace, field_type, scope, project_id
             FROM custom_field_definitions
             ORDER BY namespace_key, name_key, id",
        )?;
        let rows = statement.query_map([], definition_from_row)?;
        let mut definitions = Vec::new();
        for row in rows {
            definitions.push(row?.normalized().map_err(invalid_custom)?);
        }
        Ok(definitions)
    }

    /// Rename display metadata without changing the stable ID or any assignment.
    pub fn rename_custom_field(
        &self,
        id: CustomFieldId,
        name: &str,
        namespace: &str,
    ) -> Result<CustomFieldDefinition, CatalogError> {
        let tx = self.write_transaction()?;
        let Some(mut definition) = custom_field_in_connection(&tx, id)? else {
            return Err(CatalogError::CustomFieldNotFound(id.to_string()));
        };
        definition.name = name.to_string();
        definition.namespace = namespace.to_string();
        let definition = definition.normalized().map_err(invalid_custom)?;
        if definition_name_exists(&tx, &definition, Some(id))? {
            return Err(CatalogError::CustomMetadataNameExists(definition.name));
        }
        tx.execute(
            "UPDATE custom_field_definitions
             SET name = ?2, namespace = ?3, namespace_key = ?4, name_key = ?5
             WHERE id = ?1",
            params![
                id.to_string(),
                definition.name,
                definition.namespace,
                definition.namespace_key(),
                definition.name_key(),
            ],
        )?;
        tx.commit()?;
        Ok(definition)
    }

    /// Delete a never-referenced definition. The database-visible guard also protects values in
    /// other connections' removal journals and in session-only undo history. For this phase the
    /// guard is permanent once set, favoring recoverability and stable IDs over name reuse.
    pub fn delete_custom_field(&self, id: CustomFieldId) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        if custom_field_in_connection(&tx, id)?.is_none() {
            return Err(CatalogError::CustomFieldNotFound(id.to_string()));
        }
        let key = id.to_string();
        let guarded: bool = tx.query_row(
            "SELECT reference_guard FROM custom_field_definitions WHERE id = ?1",
            [&key],
            |row| row.get(0),
        )?;
        let values: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM custom_field_values WHERE field_id = ?1)",
            [&key],
            |row| row.get(0),
        )?;
        let templates: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM custom_metadata_template_values WHERE field_id = ?1)",
            [&key],
            |row| row.get(0),
        )?;
        if guarded || values || templates || removed_values_exist(&tx, id)? {
            return Err(CatalogError::CustomFieldInUse(key));
        }
        tx.execute("DELETE FROM custom_field_definitions WHERE id = ?1", [&key])?;
        tx.commit()?;
        Ok(())
    }

    /// Atomically write a batch and return complete before/after values for undo integration.
    /// `None` removes a row; `Some("")` stores an intentional clearing.
    pub fn set_custom_field_values(
        &self,
        updates: &[CustomFieldValueUpdate],
    ) -> Result<Vec<CustomFieldValueChange>, CatalogError> {
        let normalized = normalize_custom_updates(updates, false)?;
        self.write_custom_field_values(normalized, false)
    }

    /// Fill only values that are still absent inside the write transaction. This is the
    /// compare-and-swap primitive for templates and other fill-only workflows.
    pub fn fill_custom_field_values(
        &self,
        updates: &[CustomFieldValueUpdate],
    ) -> Result<Vec<CustomFieldValueChange>, CatalogError> {
        let normalized = normalize_custom_updates(updates, true)?;
        self.write_custom_field_values(normalized, true)
    }

    /// Apply fields from an explicit sidecar re-import. Only present entries change; a present
    /// null value clears the catalog value, while absent fields remain untouched.
    pub fn reimport_custom_metadata(
        &self,
        image_id: ImageId,
        fields: &[CustomMetadataField],
    ) -> Result<CustomMetadataImportReport, CatalogError> {
        let tx = self.write_transaction()?;
        self.check_may_change(&[image_id], SharedKind::MetadataField)?;
        let mut report = CustomMetadataImportReport::default();
        self.import_custom_metadata(image_id, fields, &mut report)?;
        tx.commit()?;
        Ok(report)
    }

    /// Import inside the caller's transaction, which also creates the photo for initial imports.
    pub(crate) fn import_custom_metadata(
        &self,
        image_id: ImageId,
        fields: &[CustomMetadataField],
        report: &mut CustomMetadataImportReport,
    ) -> Result<(), CatalogError> {
        ensure_image_in_connection(&self.conn, image_id)?;
        let mut seen = HashSet::new();
        for field in fields {
            if !seen.insert(field.definition.id) {
                report.issues.push(CustomMetadataIssue::new(
                    CustomMetadataIssueKind::DuplicateField,
                    Some(field),
                    "the envelope contains this stable field ID more than once; the duplicate was not applied",
                ));
                continue;
            }
            let definition = match field.definition.normalized() {
                Ok(definition) => definition,
                Err(error) => {
                    let kind = if field.definition.scope != CustomFieldScope::Catalog
                        || field.definition.field_type != CustomFieldType::Text
                        || field.definition.project_id.is_some()
                    {
                        CustomMetadataIssueKind::UnsupportedDefinition
                    } else {
                        CustomMetadataIssueKind::InvalidDefinition
                    };
                    report.issues.push(CustomMetadataIssue::new(
                        kind,
                        Some(field),
                        error.to_string(),
                    ));
                    continue;
                }
            };
            let value = match field
                .value
                .as_deref()
                .map(normalize_custom_field_value)
                .transpose()
            {
                Ok(value) => value,
                Err(error) => {
                    report.issues.push(CustomMetadataIssue::new(
                        CustomMetadataIssueKind::InvalidValue,
                        Some(field),
                        error.to_string(),
                    ));
                    continue;
                }
            };
            let normalized = CustomMetadataField::new(definition.clone(), value.clone());
            let existing = custom_field_in_connection(&self.conn, definition.id)?;
            if let Some(existing) = &existing {
                if existing.scope != definition.scope
                    || existing.field_type != definition.field_type
                    || existing.project_id != definition.project_id
                {
                    report.issues.push(CustomMetadataIssue::new(
                        CustomMetadataIssueKind::UnsupportedDefinition,
                        Some(&normalized),
                        "the stable ID belongs to an incompatible catalog definition; its value was not applied",
                    ));
                    continue;
                }
                if existing.name_key() != definition.name_key()
                    || existing.namespace_key() != definition.namespace_key()
                {
                    report.issues.push(CustomMetadataIssue::new(
                        CustomMetadataIssueKind::DefinitionConflict,
                        Some(&normalized),
                        "the catalog definition and display metadata win for this stable ID; its compatible value was applied",
                    ));
                }
            } else {
                if definition_name_exists(&self.conn, &definition, None)? {
                    report.issues.push(CustomMetadataIssue::new(
                        CustomMetadataIssueKind::DefinitionConflict,
                        Some(&normalized),
                        "another stable ID already uses this normalized name, namespace, and scope; the incoming entry was not applied",
                    ));
                    continue;
                }
                insert_custom_field(&self.conn, &definition)?;
            }

            let before = custom_value_in_connection(&self.conn, image_id, definition.id)?;
            if before.is_some() || value.is_some() {
                mark_custom_field_referenced(&self.conn, definition.id)?;
            }
            match value {
                Some(value) => {
                    self.conn.execute(
                        "INSERT INTO custom_field_values (image_id, field_id, value)
                         VALUES (?1, ?2, ?3)
                         ON CONFLICT (image_id, field_id) DO UPDATE SET value = excluded.value",
                        params![image_id.to_string(), definition.id.to_string(), value],
                    )?;
                }
                None => {
                    self.conn.execute(
                        "DELETE FROM custom_field_values WHERE image_id = ?1 AND field_id = ?2",
                        params![image_id.to_string(), definition.id.to_string()],
                    )?;
                }
            }
        }
        Ok(())
    }

    fn write_custom_field_values(
        &self,
        normalized: Vec<CustomFieldValueUpdate>,
        fill_only: bool,
    ) -> Result<Vec<CustomFieldValueChange>, CatalogError> {
        let tx = self.write_transaction()?;
        let mut changes = Vec::new();
        for update in normalized {
            ensure_image_in_connection(&tx, update.image_id)?;
            if custom_field_in_connection(&tx, update.field_id)?.is_none() {
                return Err(CatalogError::CustomFieldNotFound(
                    update.field_id.to_string(),
                ));
            }
            self.check_may_change(&[update.image_id], SharedKind::MetadataField)?;
            let before = custom_value_in_connection(&tx, update.image_id, update.field_id)?;
            if before.is_some() || update.value.is_some() {
                mark_custom_field_referenced(&tx, update.field_id)?;
            }
            if (fill_only && before.is_some()) || (!fill_only && before == update.value) {
                continue;
            }
            match &update.value {
                Some(value) => {
                    tx.execute(
                        "INSERT INTO custom_field_values (image_id, field_id, value)
                         VALUES (?1, ?2, ?3)
                         ON CONFLICT (image_id, field_id) DO UPDATE SET value = excluded.value",
                        params![
                            update.image_id.to_string(),
                            update.field_id.to_string(),
                            value
                        ],
                    )?;
                }
                None => {
                    tx.execute(
                        "DELETE FROM custom_field_values WHERE image_id = ?1 AND field_id = ?2",
                        params![update.image_id.to_string(), update.field_id.to_string()],
                    )?;
                }
            }
            changes.push(CustomFieldValueChange {
                image_id: update.image_id,
                field_id: update.field_id,
                before,
                after: update.value,
            });
        }
        tx.commit()?;
        Ok(changes)
    }

    /// Read one variant's values, keyed by stable field ID.
    pub fn custom_field_values(
        &self,
        image_id: ImageId,
    ) -> Result<CustomFieldValues, CatalogError> {
        ensure_image_in_connection(&self.conn, image_id)?;
        let mut statement = self.conn.prepare(
            "SELECT field_id, value FROM custom_field_values WHERE image_id = ?1 ORDER BY field_id",
        )?;
        let rows = statement.query_map([image_id.to_string()], |row| {
            let id: String = row.get(0)?;
            let value: String = row.get(1)?;
            Ok((id, value))
        })?;
        let mut values = CustomFieldValues::new();
        for row in rows {
            let (id, value) = row?;
            let id = Uuid::parse_str(&id).map_err(invalid_text)?;
            values.insert(CustomFieldId(id), value);
        }
        Ok(values)
    }

    /// Read the values of all variants that have any.
    pub fn all_custom_field_values(
        &self,
    ) -> Result<HashMap<ImageId, CustomFieldValues>, CatalogError> {
        let mut statement = self
            .conn
            .prepare("SELECT image_id, field_id, value FROM custom_field_values")?;
        let mut rows = statement.query([])?;
        let mut values: HashMap<ImageId, CustomFieldValues> = HashMap::new();
        while let Some(row) = rows.next()? {
            let parse = |text: &str| Uuid::parse_str(text).map_err(invalid_text);
            let image = ImageId(parse(row.get_ref(0)?.as_str().map_err(invalid_text)?)?);
            let field = CustomFieldId(parse(row.get_ref(1)?.as_str().map_err(invalid_text)?)?);
            values.entry(image).or_default().insert(field, row.get(2)?);
        }
        Ok(values)
    }

    /// The fields that [`Self::delete_custom_field`] can delete, because nothing ever used them.
    pub fn deletable_custom_fields(&self) -> Result<HashSet<CustomFieldId>, CatalogError> {
        let mut statement = self.conn.prepare(
            "SELECT id FROM custom_field_definitions AS field
             WHERE reference_guard = 0
                 AND NOT EXISTS
                     (SELECT 1 FROM custom_field_values WHERE field_id = field.id)
                 AND NOT EXISTS
                     (SELECT 1 FROM custom_metadata_template_values WHERE field_id = field.id)",
        )?;
        let ids = statement.query_map([], |row| row.get::<_, String>(0))?;
        ids.map(|id| {
            let id = Uuid::parse_str(&id?).map_err(invalid_text)?;
            Ok(CustomFieldId(id))
        })
        .collect()
    }

    pub fn create_custom_template(
        &self,
        template: &CustomMetadataTemplate,
    ) -> Result<CustomMetadataTemplate, CatalogError> {
        let template = template.normalized().map_err(invalid_custom)?;
        let tx = self.write_transaction()?;
        if template_name_exists(&tx, &template.name_key(), None)? {
            return Err(CatalogError::CustomMetadataNameExists(template.name));
        }
        tx.execute(
            "INSERT INTO custom_metadata_templates (id, name, name_key) VALUES (?1, ?2, ?3)",
            params![template.id.to_string(), template.name, template.name_key()],
        )?;
        insert_template_values(&tx, &template)?;
        tx.commit()?;
        Ok(template)
    }

    /// Replace the name and the values of a template with the same ID. Photos do not change.
    pub fn replace_custom_template(
        &self,
        template: &CustomMetadataTemplate,
    ) -> Result<CustomMetadataTemplate, CatalogError> {
        let template = template.normalized().map_err(invalid_custom)?;
        let id = template.id.to_string();
        let tx = self.write_transaction()?;
        if template_name_exists(&tx, &template.name_key(), Some(template.id))? {
            return Err(CatalogError::CustomMetadataNameExists(template.name));
        }
        let changed = tx.execute(
            "UPDATE custom_metadata_templates SET name = ?2, name_key = ?3 WHERE id = ?1",
            params![id, template.name, template.name_key()],
        )?;
        if changed == 0 {
            return Err(CatalogError::CustomTemplateNotFound(id));
        }
        tx.execute(
            "DELETE FROM custom_metadata_template_values WHERE template_id = ?1",
            [id],
        )?;
        insert_template_values(&tx, &template)?;
        tx.commit()?;
        Ok(template)
    }

    /// Fill in values of a new photo that its metadata does not have. Fields that were deleted
    /// since the import started are left out. Needs a transaction.
    pub(crate) fn fill_new_photo(
        &self,
        id: ImageId,
        values: &[(CustomFieldId, String)],
    ) -> Result<(), CatalogError> {
        for (field, value) in values {
            if custom_field_in_connection(&self.conn, *field)?.is_none() {
                continue;
            }
            let value = normalize_custom_field_value(value).map_err(invalid_custom)?;
            mark_custom_field_referenced(&self.conn, *field)?;
            self.conn.execute(
                "INSERT INTO custom_field_values (image_id, field_id, value) VALUES (?1, ?2, ?3)
                 ON CONFLICT (image_id, field_id) DO NOTHING",
                params![id.to_string(), field.to_string(), value],
            )?;
        }
        Ok(())
    }

    pub fn custom_template(
        &self,
        id: CustomTemplateId,
    ) -> Result<Option<CustomMetadataTemplate>, CatalogError> {
        custom_template_in_connection(&self.conn, id)
    }

    pub fn custom_metadata_templates(&self) -> Result<Vec<CustomMetadataTemplate>, CatalogError> {
        let mut statement = self
            .conn
            .prepare("SELECT id FROM custom_metadata_templates ORDER BY name_key, id")?;
        let ids = statement.query_map([], |row| row.get::<_, String>(0))?;
        let mut templates = Vec::new();
        for id in ids {
            let id = Uuid::parse_str(&id?).map_err(invalid_text)?;
            if let Some(template) = custom_template_in_connection(&self.conn, CustomTemplateId(id))?
            {
                templates.push(template);
            }
        }
        Ok(templates)
    }

    pub fn rename_custom_template(
        &self,
        id: CustomTemplateId,
        name: &str,
    ) -> Result<CustomMetadataTemplate, CatalogError> {
        let tx = self.write_transaction()?;
        let Some(mut template) = custom_template_in_connection(&tx, id)? else {
            return Err(CatalogError::CustomTemplateNotFound(id.to_string()));
        };
        template.name = name.to_string();
        let template = template.normalized().map_err(invalid_custom)?;
        if template_name_exists(&tx, &template.name_key(), Some(id))? {
            return Err(CatalogError::CustomMetadataNameExists(template.name));
        }
        tx.execute(
            "UPDATE custom_metadata_templates SET name = ?2, name_key = ?3 WHERE id = ?1",
            params![id.to_string(), template.name, template.name_key()],
        )?;
        tx.commit()?;
        Ok(template)
    }

    /// Delete only the template and its assignments; photo values are independent and remain.
    pub fn delete_custom_template(&self, id: CustomTemplateId) -> Result<(), CatalogError> {
        let changed = self.conn.execute(
            "DELETE FROM custom_metadata_templates WHERE id = ?1",
            [id.to_string()],
        )?;
        if changed == 0 {
            return Err(CatalogError::CustomTemplateNotFound(id.to_string()));
        }
        Ok(())
    }

    /// Conditional write used by catalog undo/redo. It never overwrites a newer different value.
    pub(crate) fn replace_custom_field_value(
        &self,
        image_id: ImageId,
        field_id: CustomFieldId,
        from: &Option<String>,
        to: &Option<String>,
    ) -> Result<bool, CatalogError> {
        let to = to
            .as_deref()
            .map(normalize_custom_field_value)
            .transpose()
            .map_err(invalid_custom)?;
        if custom_field_in_connection(&self.conn, field_id)?.is_none() {
            return Err(CatalogError::CustomFieldNotFound(field_id.to_string()));
        }
        if from.is_some() || to.is_some() {
            mark_custom_field_referenced(&self.conn, field_id)?;
        }
        let image = image_id.to_string();
        let field = field_id.to_string();
        let changed = match (from, &to) {
            (None, None) => 0,
            (None, Some(value)) => self.conn.execute(
                "INSERT INTO custom_field_values (image_id, field_id, value)
                 SELECT ?1, ?2, ?3
                 WHERE EXISTS (SELECT 1 FROM images WHERE id = ?1)
                   AND EXISTS (SELECT 1 FROM custom_field_definitions WHERE id = ?2)
                   AND NOT EXISTS (
                       SELECT 1 FROM custom_field_values WHERE image_id = ?1 AND field_id = ?2
                   )",
                params![image, field, value],
            )?,
            (Some(previous), None) => self.conn.execute(
                "DELETE FROM custom_field_values
                 WHERE image_id = ?1 AND field_id = ?2 AND value = ?3",
                params![image, field, previous],
            )?,
            (Some(previous), Some(value)) => self.conn.execute(
                "UPDATE custom_field_values SET value = ?3
                 WHERE image_id = ?1 AND field_id = ?2 AND value = ?4",
                params![image, field, value, previous],
            )?,
        };
        Ok(changed > 0)
    }
}

fn normalize_custom_updates(
    updates: &[CustomFieldValueUpdate],
    fill_only: bool,
) -> Result<Vec<CustomFieldValueUpdate>, CatalogError> {
    let mut normalized = Vec::with_capacity(updates.len());
    let mut seen = HashSet::new();
    for update in updates {
        if !seen.insert((update.image_id, update.field_id)) {
            return Err(CatalogError::InvalidCustomMetadata(format!(
                "duplicate custom-value update for image {} and field {}",
                update.image_id, update.field_id
            )));
        }
        let value = update
            .value
            .as_deref()
            .map(normalize_custom_field_value)
            .transpose()
            .map_err(invalid_custom)?;
        if fill_only && value.is_none() {
            return Err(CatalogError::InvalidCustomMetadata(
                "a fill-only custom-value update needs a value".into(),
            ));
        }
        normalized.push(CustomFieldValueUpdate {
            image_id: update.image_id,
            field_id: update.field_id,
            value,
        });
    }
    Ok(normalized)
}

fn insert_custom_field(
    connection: &Connection,
    definition: &CustomFieldDefinition,
) -> Result<(), CatalogError> {
    connection.execute(
        "INSERT INTO custom_field_definitions
             (id, name, namespace, field_type, scope, project_id, project_key,
              namespace_key, name_key)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            definition.id.to_string(),
            definition.name,
            definition.namespace,
            definition.field_type.as_str(),
            definition.scope.as_str(),
            definition.project_id.map(|id| id.0.to_string()),
            definition.project_key(),
            definition.namespace_key(),
            definition.name_key(),
        ],
    )?;
    Ok(())
}

fn insert_template_values(
    connection: &Connection,
    template: &CustomMetadataTemplate,
) -> Result<(), CatalogError> {
    for value in &template.values {
        let field = value.field_id;
        if custom_field_in_connection(connection, field)?.is_none() {
            return Err(CatalogError::CustomFieldNotFound(field.to_string()));
        }
        mark_custom_field_referenced(connection, field)?;
        connection.execute(
            "INSERT INTO custom_metadata_template_values (template_id, field_id, value)
             VALUES (?1, ?2, ?3)",
            params![template.id.to_string(), field.to_string(), value.value],
        )?;
    }
    Ok(())
}

fn mark_custom_field_referenced(
    connection: &Connection,
    field_id: CustomFieldId,
) -> Result<(), CatalogError> {
    connection.execute(
        "UPDATE custom_field_definitions
         SET reference_guard = 1 WHERE id = ?1 AND reference_guard = 0",
        [field_id.to_string()],
    )?;
    Ok(())
}

fn custom_field_in_connection(
    connection: &Connection,
    id: CustomFieldId,
) -> Result<Option<CustomFieldDefinition>, CatalogError> {
    let mut statement = connection.prepare(
        "SELECT id, name, namespace, field_type, scope, project_id
         FROM custom_field_definitions WHERE id = ?1",
    )?;
    let definition = statement
        .query_row([id.to_string()], definition_from_row)
        .optional()?;
    definition
        .map(|definition| definition.normalized().map_err(invalid_custom))
        .transpose()
}

fn definition_from_row(row: &Row<'_>) -> rusqlite::Result<CustomFieldDefinition> {
    let id: String = row.get(0)?;
    let field_type: String = row.get(3)?;
    let scope: String = row.get(4)?;
    let project_id: Option<String> = row.get(5)?;
    let project_id = project_id
        .map(|id| id.parse::<i64>().map(FolderId).map_err(invalid_text))
        .transpose()?;
    Ok(CustomFieldDefinition {
        id: CustomFieldId(Uuid::parse_str(&id).map_err(invalid_text)?),
        name: row.get(1)?,
        namespace: row.get(2)?,
        field_type: CustomFieldType::from_stored(&field_type)
            .ok_or_else(|| invalid_text(format!("Unknown custom field type: {field_type}")))?,
        scope: CustomFieldScope::from_stored(&scope)
            .ok_or_else(|| invalid_text(format!("Unknown custom field scope: {scope}")))?,
        project_id,
    })
}

fn definition_name_exists(
    connection: &Connection,
    definition: &CustomFieldDefinition,
    except: Option<CustomFieldId>,
) -> Result<bool, CatalogError> {
    if let Some(except) = except {
        connection.query_row(
            "SELECT EXISTS (SELECT 1 FROM custom_field_definitions
             WHERE scope = ?1 AND project_key = ?2 AND namespace_key = ?3 AND name_key = ?4
               AND id <> ?5)",
            params![
                definition.scope.as_str(),
                definition.project_key(),
                definition.namespace_key(),
                definition.name_key(),
                except.to_string(),
            ],
            |row| row.get(0),
        )
    } else {
        connection.query_row(
            "SELECT EXISTS (SELECT 1 FROM custom_field_definitions
             WHERE scope = ?1 AND project_key = ?2 AND namespace_key = ?3 AND name_key = ?4)",
            params![
                definition.scope.as_str(),
                definition.project_key(),
                definition.namespace_key(),
                definition.name_key(),
            ],
            |row| row.get(0),
        )
    }
    .map_err(CatalogError::from)
}

fn template_name_exists(
    connection: &Connection,
    name_key: &str,
    except: Option<CustomTemplateId>,
) -> Result<bool, CatalogError> {
    if let Some(except) = except {
        connection.query_row(
            "SELECT EXISTS (SELECT 1 FROM custom_metadata_templates
             WHERE name_key = ?1 AND id <> ?2)",
            params![name_key, except.to_string()],
            |row| row.get(0),
        )
    } else {
        connection.query_row(
            "SELECT EXISTS (SELECT 1 FROM custom_metadata_templates WHERE name_key = ?1)",
            [name_key],
            |row| row.get(0),
        )
    }
    .map_err(CatalogError::from)
}

fn custom_template_in_connection(
    connection: &Connection,
    id: CustomTemplateId,
) -> Result<Option<CustomMetadataTemplate>, CatalogError> {
    let mut statement =
        connection.prepare("SELECT id, name FROM custom_metadata_templates WHERE id = ?1")?;
    let row = statement
        .query_row([id.to_string()], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .optional()?;
    let Some((id, name)) = row else {
        return Ok(None);
    };
    let mut values_statement = connection.prepare(
        "SELECT field_id, value FROM custom_metadata_template_values
         WHERE template_id = ?1 ORDER BY field_id",
    )?;
    let rows = values_statement.query_map([id.clone()], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut values = Vec::new();
    for row in rows {
        let (field_id, value) = row?;
        values.push(CustomTemplateValue {
            field_id: CustomFieldId(Uuid::parse_str(&field_id).map_err(invalid_text)?),
            value,
        });
    }
    let template = CustomMetadataTemplate {
        id: CustomTemplateId(Uuid::parse_str(&id).map_err(invalid_text)?),
        name,
        values,
    };
    Ok(Some(template.normalized().map_err(invalid_custom)?))
}

fn custom_value_in_connection(
    connection: &Connection,
    image_id: ImageId,
    field_id: CustomFieldId,
) -> Result<Option<String>, CatalogError> {
    Ok(connection
        .query_row(
            "SELECT value FROM custom_field_values WHERE image_id = ?1 AND field_id = ?2",
            params![image_id.to_string(), field_id.to_string()],
            |row| row.get(0),
        )
        .optional()?)
}

fn ensure_image_in_connection(connection: &Connection, id: ImageId) -> Result<(), CatalogError> {
    let exists: bool = connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM images WHERE id = ?1)",
        [id.to_string()],
        |row| row.get(0),
    )?;
    if exists {
        Ok(())
    } else {
        Err(CatalogError::ImageNotFound(id.to_string()))
    }
}

fn removed_values_exist(
    connection: &Connection,
    field_id: CustomFieldId,
) -> Result<bool, CatalogError> {
    let present: bool = connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_temp_master
         WHERE type = 'table' AND name = 'removed_custom_field_values')",
        [],
        |row| row.get(0),
    )?;
    if !present {
        return Ok(false);
    }
    Ok(connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM temp.removed_custom_field_values WHERE field_id = ?1)",
        [field_id.to_string()],
        |row| row.get(0),
    )?)
}

fn invalid_custom(error: lumenark_core::CoreError) -> CatalogError {
    match error {
        lumenark_core::CoreError::InvalidCustomMetadata(message) => {
            CatalogError::InvalidCustomMetadata(message)
        }
        other => CatalogError::InvalidCustomMetadata(other.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::{ImageFormat, ImageRef};

    use super::*;
    use crate::undo::{LibraryChange, PhotoValue};

    fn image(catalog: &Catalog, path: &str) -> ImageId {
        let image = ImageRef::new(path.into(), 6, 4, ImageFormat::Jpeg, "hash".into());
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

    fn setup() -> (Catalog, ImageId, CustomFieldDefinition) {
        let catalog = Catalog::in_memory().unwrap();
        let image_id = image(&catalog, "/a.jpg");
        let definition = field(&catalog, "Client");
        (catalog, image_id, definition)
    }

    #[test]
    fn values_are_normalized_and_batch_errors_roll_back() {
        let (catalog, image_id, definition) = setup();
        let duplicate = CustomFieldDefinition::new("client", "COM.EXAMPLE");
        assert!(matches!(
            catalog.create_custom_field(&duplicate),
            Err(CatalogError::CustomMetadataNameExists(_))
        ));

        let changes = catalog
            .set_custom_field_values(&[update(image_id, definition.id, Some("  Ψυχρ ός  "))])
            .unwrap();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].before, None);
        assert_eq!(changes[0].after.as_deref(), Some("Ψυχρ ός"));
        assert_eq!(
            catalog.custom_field_values(image_id).unwrap()[&definition.id],
            "Ψυχρ ός"
        );
        assert!(
            catalog
                .set_custom_field_values(&[update(image_id, definition.id, Some("Ψυχρ ός"))])
                .unwrap()
                .is_empty()
        );

        let error = catalog.set_custom_field_values(&[
            update(image_id, definition.id, Some("changed")),
            update(ImageId::new(), definition.id, Some("invalid")),
        ]);
        assert!(matches!(error, Err(CatalogError::ImageNotFound(_))));
        assert_eq!(
            catalog.custom_field_values(image_id).unwrap()[&definition.id],
            "Ψυχρ ός"
        );
        let error = catalog.set_custom_field_values(&[
            update(image_id, definition.id, Some("first")),
            update(image_id, definition.id, Some("second")),
        ]);
        assert!(matches!(error, Err(CatalogError::InvalidCustomMetadata(_))));
        assert_eq!(
            catalog.custom_field_values(image_id).unwrap()[&definition.id],
            "Ψυχρ ός"
        );

        catalog
            .set_custom_field_values(&[update(image_id, definition.id, Some(""))])
            .unwrap();
        assert_eq!(
            catalog.custom_field_values(image_id).unwrap()[&definition.id],
            ""
        );
        catalog
            .set_custom_field_values(&[update(image_id, definition.id, None)])
            .unwrap();
        assert!(catalog.custom_field_values(image_id).unwrap().is_empty());
    }

    #[test]
    fn fill_only_never_overwrites_an_existing_or_cleared_value() {
        let (catalog, image_id, definition) = setup();
        catalog
            .set_custom_field_values(&[update(image_id, definition.id, Some("keep"))])
            .unwrap();
        assert!(
            catalog
                .fill_custom_field_values(&[update(image_id, definition.id, Some("replace"))])
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            catalog.custom_field_values(image_id).unwrap()[&definition.id],
            "keep"
        );
        catalog
            .set_custom_field_values(&[update(image_id, definition.id, Some(""))])
            .unwrap();
        assert!(
            catalog
                .fill_custom_field_values(&[update(image_id, definition.id, Some("replace"))])
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            catalog.custom_field_values(image_id).unwrap()[&definition.id],
            ""
        );
        catalog
            .set_custom_field_values(&[update(image_id, definition.id, None)])
            .unwrap();
        let changes = catalog
            .fill_custom_field_values(&[update(image_id, definition.id, Some("filled"))])
            .unwrap();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].before, None);
        assert_eq!(
            catalog.custom_field_values(image_id).unwrap()[&definition.id],
            "filled"
        );
        assert!(
            catalog
                .fill_custom_field_values(&[update(image_id, definition.id, None)])
                .is_err()
        );
    }

    #[test]
    fn renames_keep_ids_and_delete_protects_references() {
        let (catalog, image_id, definition) = setup();
        catalog
            .set_custom_field_values(&[update(image_id, definition.id, Some("Acme"))])
            .unwrap();
        let mut template = CustomMetadataTemplate::new("  Client template  ");
        template.values.push(CustomTemplateValue {
            field_id: definition.id,
            value: "Template © {year}".into(),
        });
        let template = catalog.create_custom_template(&template).unwrap();
        assert_eq!(template.name, "Client template");

        let renamed = catalog
            .rename_custom_field(definition.id, "Customer ©", "org.example")
            .unwrap();
        assert_eq!(renamed.id, definition.id);
        assert_eq!(renamed.name, "Customer ©");
        assert_eq!(
            catalog.custom_field_values(image_id).unwrap()[&definition.id],
            "Acme"
        );
        let referenced = catalog.custom_template(template.id).unwrap().unwrap();
        assert_eq!(referenced.values[0].field_id, definition.id);
        let renamed_template = catalog
            .rename_custom_template(template.id, "Renamed template")
            .unwrap();
        assert_eq!(renamed_template.id, template.id);
        assert_eq!(renamed_template.name, "Renamed template");

        assert!(matches!(
            catalog.delete_custom_field(definition.id),
            Err(CatalogError::CustomFieldInUse(_))
        ));
        catalog.delete_custom_template(template.id).unwrap();
        assert_eq!(
            catalog.custom_field_values(image_id).unwrap()[&definition.id],
            "Acme"
        );
        assert!(matches!(
            catalog.delete_custom_field(definition.id),
            Err(CatalogError::CustomFieldInUse(_))
        ));
        catalog
            .set_custom_field_values(&[update(image_id, definition.id, None)])
            .unwrap();
        assert!(matches!(
            catalog.delete_custom_field(definition.id),
            Err(CatalogError::CustomFieldInUse(_))
        ));
        assert!(catalog.custom_field(definition.id).unwrap().is_some());
    }

    #[test]
    fn never_referenced_definition_can_be_deleted() {
        let (catalog, _, definition) = setup();
        catalog.delete_custom_field(definition.id).unwrap();
        assert!(catalog.custom_field(definition.id).unwrap().is_none());
    }

    #[test]
    fn variants_and_removed_photos_keep_independent_values() {
        let (catalog, source, first) = setup();
        let second = field(&catalog, "Cleared");
        catalog
            .set_custom_field_values(&[
                update(source, first.id, Some("source")),
                update(source, second.id, Some("")),
            ])
            .unwrap();
        let copy = catalog.create_variant(source).unwrap();
        assert_eq!(
            catalog.custom_field_values(source).unwrap(),
            catalog.custom_field_values(copy.id).unwrap()
        );
        catalog
            .set_custom_field_values(&[update(source, first.id, Some("changed"))])
            .unwrap();
        assert_eq!(
            catalog.custom_field_values(copy.id).unwrap()[&first.id],
            "source"
        );

        catalog.remove_images(&[source, copy.id]).unwrap();
        assert!(matches!(
            catalog.delete_custom_field(first.id),
            Err(CatalogError::CustomFieldInUse(_))
        ));
        let removal = [LibraryChange::Removed(vec![source, copy.id])];
        catalog.undo(&removal).unwrap();
        assert_eq!(
            catalog.custom_field_values(source).unwrap()[&first.id],
            "changed"
        );
        assert_eq!(
            catalog.custom_field_values(copy.id).unwrap()[&first.id],
            "source"
        );
        assert_eq!(
            catalog.custom_field_values(copy.id).unwrap()[&second.id],
            ""
        );
        catalog.redo(&removal).unwrap();
        assert!(catalog.custom_field_values(source).is_err());
        catalog.undo(&removal).unwrap();
        assert_eq!(
            catalog.custom_field_values(source).unwrap()[&first.id],
            "changed"
        );
    }

    #[test]
    fn another_connection_cannot_delete_values_in_a_removal_journal() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("catalog.lumcat");
        let catalog = Catalog::create(&path).unwrap();
        let image_id = image(&catalog, "/a.jpg");
        let definition = field(&catalog, "Client");
        catalog
            .set_custom_field_values(&[update(image_id, definition.id, Some("Acme"))])
            .unwrap();
        let other = Catalog::open(&path).unwrap();

        catalog.remove_images(&[image_id]).unwrap();
        assert!(matches!(
            other.delete_custom_field(definition.id),
            Err(CatalogError::CustomFieldInUse(_))
        ));

        let removal = [LibraryChange::Removed(vec![image_id])];
        catalog.undo(&removal).unwrap();
        assert_eq!(
            catalog.custom_field_values(image_id).unwrap()[&definition.id],
            "Acme"
        );
        assert!(other.custom_field(definition.id).unwrap().is_some());
    }

    #[test]
    fn custom_value_undo_is_conditional_and_values_survive_reopen() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("catalog.lumcat");
        let (image_id, field_id) = {
            let catalog = Catalog::create(&path).unwrap();
            let image_id = image(&catalog, "/a.jpg");
            let definition = field(&catalog, "Client");
            catalog
                .set_custom_field_values(&[update(image_id, definition.id, Some("one"))])
                .unwrap();
            (image_id, definition.id)
        };
        let catalog = Catalog::open(&path).unwrap();
        assert_eq!(
            catalog.custom_field_values(image_id).unwrap()[&field_id],
            "one"
        );
        let change = [LibraryChange::Value {
            image: image_id,
            before: PhotoValue::CustomField {
                field_id,
                value: None,
            },
            after: PhotoValue::CustomField {
                field_id,
                value: Some("one".into()),
            },
        }];
        catalog.undo(&change).unwrap();
        assert!(catalog.custom_field_values(image_id).unwrap().is_empty());
        catalog.redo(&change).unwrap();
        assert_eq!(
            catalog.custom_field_values(image_id).unwrap()[&field_id],
            "one"
        );

        // A newer value is not overwritten by an old undo snapshot.
        catalog
            .set_custom_field_values(&[update(image_id, field_id, Some("new"))])
            .unwrap();
        assert!(catalog.undo(&change).unwrap().images.is_empty());
        assert_eq!(
            catalog.custom_field_values(image_id).unwrap()[&field_id],
            "new"
        );
    }

    #[test]
    fn historical_guard_preserves_clear_delete_undo_and_redo() {
        for cleared in [None, Some(String::new())] {
            let (catalog, image_id, definition) = setup();
            catalog
                .set_custom_field_values(&[update(image_id, definition.id, Some("value"))])
                .unwrap();
            catalog
                .set_custom_field_values(&[CustomFieldValueUpdate {
                    image_id,
                    field_id: definition.id,
                    value: cleared.clone(),
                }])
                .unwrap();
            assert!(matches!(
                catalog.delete_custom_field(definition.id),
                Err(CatalogError::CustomFieldInUse(_))
            ));

            let change = [LibraryChange::Value {
                image: image_id,
                before: PhotoValue::CustomField {
                    field_id: definition.id,
                    value: Some("value".into()),
                },
                after: PhotoValue::CustomField {
                    field_id: definition.id,
                    value: cleared.clone(),
                },
            }];
            catalog.undo(&change).unwrap();
            assert_eq!(
                catalog.custom_field_values(image_id).unwrap()[&definition.id],
                "value"
            );
            catalog.redo(&change).unwrap();
            assert_eq!(
                catalog
                    .custom_field_values(image_id)
                    .unwrap()
                    .get(&definition.id),
                cleared.as_ref()
            );
        }
    }

    #[test]
    fn missing_definition_is_not_a_conditional_undo_conflict() {
        let (catalog, image_id, _) = setup();
        let missing = CustomFieldId::new();
        let change = [LibraryChange::Value {
            image: image_id,
            before: PhotoValue::CustomField {
                field_id: missing,
                value: None,
            },
            after: PhotoValue::CustomField {
                field_id: missing,
                value: Some("value".into()),
            },
        }];
        assert!(matches!(
            catalog.undo(&change),
            Err(CatalogError::CustomFieldNotFound(_))
        ));
    }

    #[test]
    fn reimport_reports_conflicts_and_only_changes_present_fields() {
        let (catalog, image_id, existing) = setup();
        catalog
            .set_custom_field_values(&[update(image_id, existing.id, Some("old"))])
            .unwrap();
        let other = field(&catalog, "Other");
        catalog
            .set_custom_field_values(&[update(image_id, other.id, Some("untouched"))])
            .unwrap();

        let mut same_id = existing.clone();
        same_id.name = "Foreign name".into();
        let mut same_name = CustomFieldDefinition::new("client", "COM.EXAMPLE");
        same_name.id = CustomFieldId::new();
        let mut unsupported = CustomFieldDefinition::new("Project", "com.example");
        unsupported.scope = CustomFieldScope::Project;
        let fields = [
            CustomMetadataField::new(same_id, Some(" new ".into())),
            CustomMetadataField::new(same_name, Some("conflict".into())),
            CustomMetadataField::new(unsupported, Some("skip".into())),
            CustomMetadataField::new(existing.clone(), None),
        ];
        // The duplicate stable ID is reported and cannot clear the value applied by the first entry.
        let report = catalog.reimport_custom_metadata(image_id, &fields).unwrap();
        assert_eq!(
            report
                .issues
                .iter()
                .map(|issue| issue.kind)
                .collect::<Vec<_>>(),
            [
                CustomMetadataIssueKind::DefinitionConflict,
                CustomMetadataIssueKind::DefinitionConflict,
                CustomMetadataIssueKind::UnsupportedDefinition,
                CustomMetadataIssueKind::DuplicateField,
            ]
        );
        assert_eq!(
            catalog.custom_field(existing.id).unwrap().unwrap().name,
            "Client"
        );
        assert_eq!(
            catalog.custom_field_values(image_id).unwrap()[&existing.id],
            "new"
        );
        assert_eq!(
            catalog.custom_field_values(image_id).unwrap()[&other.id],
            "untouched"
        );

        let cleared = catalog
            .reimport_custom_metadata(
                image_id,
                &[CustomMetadataField::new(existing.clone(), None)],
            )
            .unwrap();
        assert!(cleared.issues.is_empty());
        assert!(
            !catalog
                .custom_field_values(image_id)
                .unwrap()
                .contains_key(&existing.id)
        );
        assert_eq!(
            catalog.custom_field_values(image_id).unwrap()[&other.id],
            "untouched"
        );
    }

    #[test]
    fn photo_and_custom_import_share_a_transaction_and_mark_sidecars() {
        let catalog = Catalog::in_memory().unwrap();
        let image = ImageRef::new("/import.jpg".into(), 6, 4, ImageFormat::Jpeg, "hash".into());
        let id = image.id;
        let definition = CustomFieldDefinition::new("Client", "com.example");
        let photo = crate::NewPhoto {
            image,
            subfolders: Vec::new(),
            metadata: crate::PhotoMetadata::default(),
            has_sidecar: true,
            has_own_description: false,
            added_custom_values: Vec::new(),
            added_keywords: Vec::new(),
            added_edits: None,
            start: lumenark_core::StartingDetail::default(),
            start_lens: None,
            custom_metadata: vec![CustomMetadataField::new(
                definition.clone(),
                Some("Acme".into()),
            )],
        };
        let report = catalog
            .add_photos_with_custom_metadata(&[photo], None)
            .unwrap();
        assert!(report.issues.is_empty());
        assert_eq!(
            catalog.custom_field_values(id).unwrap()[&definition.id],
            "Acme"
        );

        let state = catalog.sidecar_states(&[id]).unwrap().remove(0);
        catalog.finish_sidecars(&[state], &[]).unwrap();
        assert!(catalog.pending_sidecars(10).unwrap().is_empty());
        let other = ImageRef::new(
            "/other.jpg".into(),
            6,
            4,
            ImageFormat::Jpeg,
            "other hash".into(),
        );
        let other_id = other.id;
        catalog.insert_image(&other).unwrap();
        let other_state = catalog.sidecar_states(&[other_id]).unwrap().remove(0);
        catalog.finish_sidecars(&[other_state], &[]).unwrap();
        catalog
            .set_custom_field_values(&[update(id, definition.id, Some("Changed"))])
            .unwrap();
        let pending = catalog.pending_sidecars(10).unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].image, id);

        let state = catalog.sidecar_states(&[id]).unwrap().remove(0);
        catalog.finish_sidecars(&[state], &[]).unwrap();
        catalog
            .rename_custom_field(definition.id, "Customer", "org.example")
            .unwrap();
        assert_eq!(catalog.pending_sidecars(10).unwrap().len(), 2);
    }
}
