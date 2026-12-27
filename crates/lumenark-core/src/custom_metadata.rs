//! Stable, queryable custom metadata definitions, values, and templates.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::CoreError;
use crate::image_ref::ImageId;
use crate::library::FolderId;

/// The namespace of fields that the user creates in the application.
pub const USER_NAMESPACE: &str = "user";
pub const MAX_CUSTOM_FIELD_NAME_CHARS: usize = 128;
pub const MAX_CUSTOM_FIELD_NAMESPACE_CHARS: usize = 64;
pub const MAX_CUSTOM_FIELD_VALUE_CHARS: usize = 4096;

/// Stable identity of a custom field. Names and namespaces are deliberately not identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CustomFieldId(pub Uuid);

impl CustomFieldId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn parse(text: &str) -> Option<Self> {
        Uuid::parse_str(text).ok().map(Self)
    }
}

impl Default for CustomFieldId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for CustomFieldId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

/// Stable identity of a metadata template.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CustomTemplateId(pub Uuid);

impl CustomTemplateId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for CustomTemplateId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for CustomTemplateId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

/// The representation of a custom value. More types can be added without changing field IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CustomFieldType {
    Text,
}

impl CustomFieldType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
        }
    }

    pub fn from_stored(text: &str) -> Option<Self> {
        match text {
            "text" => Some(Self::Text),
            _ => None,
        }
    }
}

/// The catalog or project in which a definition is visible.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CustomFieldScope {
    Catalog,
    Project,
}

impl CustomFieldScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Catalog => "catalog",
            Self::Project => "project",
        }
    }

    pub fn from_stored(text: &str) -> Option<Self> {
        match text {
            "catalog" => Some(Self::Catalog),
            "project" => Some(Self::Project),
            _ => None,
        }
    }
}

/// A stable custom-field definition. `project_id` is reserved for the project-scope increment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomFieldDefinition {
    pub id: CustomFieldId,
    pub name: String,
    pub namespace: String,
    pub field_type: CustomFieldType,
    pub scope: CustomFieldScope,
    pub project_id: Option<FolderId>,
}

impl CustomFieldDefinition {
    pub fn new(name: impl Into<String>, namespace: impl Into<String>) -> Self {
        Self {
            id: CustomFieldId::new(),
            name: name.into(),
            namespace: namespace.into(),
            field_type: CustomFieldType::Text,
            scope: CustomFieldScope::Catalog,
            project_id: None,
        }
    }

    /// Return the representation that is valid for the current catalog-scoped text increment.
    pub fn normalized(&self) -> Result<Self, CoreError> {
        let mut normalized = self.clone();
        normalized.name = normalize_name(&self.name)?;
        normalized.namespace = normalize_namespace(&self.namespace)?;
        if normalized.id.0.is_nil() {
            return Err(invalid("a custom field needs a non-nil stable ID"));
        }
        match (normalized.scope, normalized.project_id) {
            (CustomFieldScope::Catalog, None) => {}
            (CustomFieldScope::Catalog, Some(_)) => {
                return Err(invalid("a catalog-scoped field cannot have a project ID"));
            }
            (CustomFieldScope::Project, _) => {
                return Err(invalid(
                    "project-scoped custom fields are not supported yet",
                ));
            }
        }
        if normalized.field_type != CustomFieldType::Text {
            return Err(invalid("only text custom fields are supported yet"));
        }
        Ok(normalized)
    }

    /// The name as it is shown. Fields from elsewhere can have the same name as one of the user, so
    /// it contains their namespace.
    pub fn label(&self) -> String {
        if self.namespace_key() == USER_NAMESPACE {
            self.name.clone()
        } else {
            format!("{} ({})", self.name, self.namespace)
        }
    }

    pub fn name_key(&self) -> String {
        normalized_key(&self.name)
    }

    pub fn namespace_key(&self) -> String {
        normalized_key(&self.namespace)
    }

    pub fn project_key(&self) -> String {
        self.project_id
            .map(|id| id.0.to_string())
            .unwrap_or_default()
    }
}

/// A value write. `None` removes the row (unknown); `Some("")` stores an intentional clearing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomFieldValueUpdate {
    pub image_id: ImageId,
    pub field_id: CustomFieldId,
    pub value: Option<String>,
}

/// The complete before/after value of one successful custom-value write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomFieldValueChange {
    pub image_id: ImageId,
    pub field_id: CustomFieldId,
    pub before: Option<String>,
    pub after: Option<String>,
}

/// Values keyed by stable field ID. Empty strings are retained as intentional clearings.
pub type CustomFieldValues = BTreeMap<CustomFieldId, String>;

/// One field assignment in a metadata template.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomTemplateValue {
    pub field_id: CustomFieldId,
    pub value: String,
}

/// A reusable metadata template. Assignments use field IDs, never mutable field names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomMetadataTemplate {
    pub id: CustomTemplateId,
    pub name: String,
    pub values: Vec<CustomTemplateValue>,
}

impl CustomMetadataTemplate {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: CustomTemplateId::new(),
            name: name.into(),
            values: Vec::new(),
        }
    }

    pub fn normalized(&self) -> Result<Self, CoreError> {
        if self.id.0.is_nil() {
            return Err(invalid("a custom template needs a non-nil stable ID"));
        }
        let normalized = Self {
            id: self.id,
            name: normalize_name(&self.name)?,
            values: self
                .values
                .iter()
                .map(|value| {
                    Ok(CustomTemplateValue {
                        field_id: value.field_id,
                        value: normalize_custom_field_value(&value.value)?,
                    })
                })
                .collect::<Result<Vec<_>, CoreError>>()?,
        };
        let mut ids = std::collections::HashSet::new();
        for value in &normalized.values {
            if value.field_id.0.is_nil() {
                return Err(invalid("a template value needs a non-nil field ID"));
            }
            if !ids.insert(value.field_id) {
                return Err(invalid("a template cannot contain the same field twice"));
            }
        }
        Ok(normalized)
    }

    /// The values for a photo that was taken in `year`. Those that are empty then are left out.
    pub fn render(&self, year: Option<i32>) -> impl Iterator<Item = (CustomFieldId, String)> {
        let values = self.values.iter().map(move |value| {
            let text = render_custom_template_value(&value.value, year);
            (value.field_id, text)
        });
        values.filter(|(_, text)| !text.is_empty())
    }

    pub fn name_key(&self) -> String {
        normalized_key(&self.name)
    }
}

/// One definition and its variant-scoped value in an interchange envelope.
///
/// The definition is flattened into the JSON object so the stable ID, mutable display metadata,
/// and value remain explicit and versionable. `None` is unknown; `Some("")` is intentionally
/// cleared.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomMetadataField {
    #[serde(flatten)]
    pub definition: CustomFieldDefinition,
    #[serde(default)]
    pub value: Option<String>,
}

impl CustomMetadataField {
    pub fn new(definition: CustomFieldDefinition, value: Option<String>) -> Self {
        Self { definition, value }
    }

    pub fn normalized(&self) -> Result<Self, CoreError> {
        Ok(Self {
            definition: self.definition.normalized()?,
            value: self
                .value
                .as_deref()
                .map(normalize_custom_field_value)
                .transpose()?,
        })
    }
}

/// Why one interchange field was not applied exactly as written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CustomMetadataIssueKind {
    InvalidEnvelope,
    UnsupportedVersion,
    InvalidDefinition,
    UnsupportedDefinition,
    DefinitionConflict,
    DuplicateField,
    InvalidValue,
}

/// A per-field compatibility report. Malformed input can lack an ID or display name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomMetadataIssue {
    pub kind: CustomMetadataIssueKind,
    pub field_id: Option<CustomFieldId>,
    pub field_name: Option<String>,
    pub message: String,
}

impl CustomMetadataIssue {
    pub fn new(
        kind: CustomMetadataIssueKind,
        field: Option<&CustomMetadataField>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            field_id: field.map(|field| field.definition.id),
            field_name: field.map(|field| field.definition.name.clone()),
            message: message.into(),
        }
    }
}

/// Compatibility reports from an atomic custom-metadata import.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomMetadataImportReport {
    pub issues: Vec<CustomMetadataIssue>,
}

/// Normalize a custom text value without changing its internal Unicode text.
pub fn normalize_custom_field_value(value: &str) -> Result<String, CoreError> {
    let value = value.trim();
    if value.chars().count() > MAX_CUSTOM_FIELD_VALUE_CHARS {
        return Err(invalid(format!(
            "a custom value cannot exceed {MAX_CUSTOM_FIELD_VALUE_CHARS} characters"
        )));
    }
    if value.chars().any(|character| {
        character == '\0' || (character.is_control() && !matches!(character, '\n' | '\r' | '\t'))
    }) {
        return Err(invalid(
            "a custom value contains an unsupported control character",
        ));
    }
    Ok(value.to_string())
}

/// Render the same `{year}` placeholder convention used by `DescriptionTemplate`.
pub fn render_custom_template_value(value: &str, year: Option<i32>) -> String {
    let year = year.map(|year| year.to_string()).unwrap_or_default();
    value
        .replace("{year}", &year)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn normalize_name(value: &str) -> Result<String, CoreError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(invalid("a custom field or template name cannot be empty"));
    }
    if value.chars().count() > MAX_CUSTOM_FIELD_NAME_CHARS {
        return Err(invalid(format!(
            "a custom name cannot exceed {MAX_CUSTOM_FIELD_NAME_CHARS} characters"
        )));
    }
    if value.chars().any(char::is_control) {
        return Err(invalid("a custom name contains a control character"));
    }
    Ok(value.to_string())
}

fn normalize_namespace(value: &str) -> Result<String, CoreError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(invalid("a custom field namespace cannot be empty"));
    }
    if value.chars().count() > MAX_CUSTOM_FIELD_NAMESPACE_CHARS {
        return Err(invalid(format!(
            "a custom namespace cannot exceed {MAX_CUSTOM_FIELD_NAMESPACE_CHARS} characters"
        )));
    }
    let mut characters = value.chars();
    if !characters
        .next()
        .is_some_and(|character| character.is_ascii_alphabetic())
        || !characters.all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
        })
    {
        return Err(invalid(
            "a custom namespace must start with an ASCII letter and contain only ASCII letters, digits, '.', '_', or '-'",
        ));
    }
    Ok(value.to_string())
}

fn normalized_key(value: &str) -> String {
    value.trim().to_lowercase()
}

fn invalid(message: impl Into<String>) -> CoreError {
    CoreError::InvalidCustomMetadata(message.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definitions_are_normalized_and_scoped() {
        let definition = CustomFieldDefinition::new("  Client ©  ", "  com.example  ");
        let normalized = definition.normalized().unwrap();
        assert_eq!(normalized.name, "Client ©");
        assert_eq!(normalized.namespace, "com.example");
        assert_eq!(normalized.name_key(), "client ©");
        assert_eq!(normalized.scope, CustomFieldScope::Catalog);
        assert!(
            CustomFieldDefinition::new("", "com.example")
                .normalized()
                .is_err()
        );
        assert!(
            CustomFieldDefinition::new("Name", "not valid")
                .normalized()
                .is_err()
        );
        let mut project = CustomFieldDefinition::new("Name", "com.example");
        project.scope = CustomFieldScope::Project;
        assert!(project.normalized().is_err());
    }

    #[test]
    fn values_keep_unicode_and_distinguish_clearing() {
        assert_eq!(
            normalize_custom_field_value("  Ψυχρ ός\n").unwrap(),
            "Ψυχρ ός"
        );
        assert_eq!(normalize_custom_field_value("").unwrap(), "");
        assert!(normalize_custom_field_value("bad\0value").is_err());
        assert_eq!(
            render_custom_template_value("© {year}  Example", Some(2025)),
            "© 2025 Example"
        );
        assert_eq!(render_custom_template_value("© {year}", None), "©");
    }

    #[test]
    fn templates_reject_duplicate_field_ids() {
        let field = CustomFieldId::new();
        let mut template = CustomMetadataTemplate::new("  Client  ");
        template.values = vec![
            CustomTemplateValue {
                field_id: field,
                value: " One ".into(),
            },
            CustomTemplateValue {
                field_id: field,
                value: "Two".into(),
            },
        ];
        assert!(template.normalized().is_err());
        template.values.pop();
        let normalized = template.normalized().unwrap();
        assert_eq!(normalized.name, "Client");
        assert_eq!(normalized.values[0].value, "One");
    }
}
