use std::collections::{BTreeMap, BTreeSet};

use lumenark_core::{
    CustomFieldId, CustomFieldScope, CustomFieldType, CustomMetadataField, CustomMetadataIssue,
    CustomMetadataIssueKind, normalize_custom_field_value,
};
use serde_json::{Map, Value};

use super::document::{NewProperties, Properties, Property};
use super::{LUMENARK, XmpError};

pub(super) const PROPERTY: Property = (LUMENARK, "CustomMetadata");
pub(super) const VERSION: u32 = 1;

/// The supported custom-field envelope and any entries that could not be interpreted.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CustomMetadata {
    pub(crate) fields: Vec<CustomMetadataField>,
    pub(crate) issues: Vec<CustomMetadataIssue>,
    raw: Option<Value>,
    supported: bool,
}

impl Default for CustomMetadata {
    fn default() -> Self {
        Self {
            fields: Vec::new(),
            issues: Vec::new(),
            raw: None,
            supported: true,
        }
    }
}

impl CustomMetadata {
    pub(crate) fn is_present(&self) -> bool {
        self.raw.is_some()
    }
}

pub(super) fn read(properties: &Properties) -> CustomMetadata {
    let Some(text) = properties.raw_value(PROPERTY) else {
        return CustomMetadata::default();
    };
    let mut result = CustomMetadata {
        supported: true,
        ..CustomMetadata::default()
    };
    let raw = match serde_json::from_str::<Value>(text) {
        Ok(raw) => raw,
        Err(error) => {
            result.issues.push(issue(
                CustomMetadataIssueKind::InvalidEnvelope,
                None,
                format!("the custom-metadata envelope is not valid JSON: {error}"),
            ));
            result.raw = Some(Value::String(text.to_string()));
            result.supported = false;
            return result;
        }
    };
    result.raw = Some(raw.clone());
    let Some(object) = raw.as_object() else {
        result.issues.push(issue(
            CustomMetadataIssueKind::InvalidEnvelope,
            None,
            "the custom-metadata envelope must be a JSON object",
        ));
        result.supported = false;
        return result;
    };
    if object.get("version").and_then(Value::as_u64) != Some(u64::from(VERSION)) {
        result.issues.push(issue(
            CustomMetadataIssueKind::UnsupportedVersion,
            None,
            format!("only custom-metadata envelope version {VERSION} is supported"),
        ));
        result.supported = false;
        return result;
    }
    let Some(entries) = object.get("fields").and_then(Value::as_array) else {
        result.issues.push(issue(
            CustomMetadataIssueKind::InvalidEnvelope,
            None,
            "the custom-metadata envelope needs a fields array",
        ));
        result.supported = false;
        return result;
    };
    for raw in entries {
        match parse_field(raw) {
            Ok(field) => result.fields.push(field),
            Err(issue) => result.issues.push(issue),
        }
    }
    result
}

fn parse_field(raw: &Value) -> Result<CustomMetadataField, CustomMetadataIssue> {
    let identity = Identity::from_raw(raw);
    let Some(object) = raw.as_object() else {
        return Err(identity.issue(
            CustomMetadataIssueKind::InvalidEnvelope,
            "each custom-metadata field must be a JSON object",
        ));
    };
    if !object.contains_key("value") {
        return Err(identity.issue(
            CustomMetadataIssueKind::InvalidEnvelope,
            "each custom-metadata field needs an explicit value string or null",
        ));
    }
    if object
        .get("field_type")
        .and_then(Value::as_str)
        .is_some_and(|field_type| field_type != "text")
        || object
            .get("scope")
            .and_then(Value::as_str)
            .is_some_and(|scope| scope != "catalog")
    {
        return Err(identity.issue(
            CustomMetadataIssueKind::UnsupportedDefinition,
            "the field type or scope is not supported by this version",
        ));
    }
    let field: CustomMetadataField = serde_json::from_value(raw.clone()).map_err(|error| {
        identity.issue(
            CustomMetadataIssueKind::InvalidDefinition,
            format!("the custom-field definition is invalid: {error}"),
        )
    })?;
    let definition = field.definition.normalized().map_err(|error| {
        let kind = if field.definition.scope != CustomFieldScope::Catalog
            || field.definition.field_type != CustomFieldType::Text
            || field.definition.project_id.is_some()
        {
            CustomMetadataIssueKind::UnsupportedDefinition
        } else {
            CustomMetadataIssueKind::InvalidDefinition
        };
        identity.issue(kind, error.to_string())
    })?;
    let value = field
        .value
        .as_deref()
        .map(normalize_custom_field_value)
        .transpose()
        .map_err(|error| {
            identity.issue(CustomMetadataIssueKind::InvalidValue, error.to_string())
        })?;
    Ok(CustomMetadataField::new(definition, value))
}

#[derive(Default)]
struct Identity {
    id: Option<CustomFieldId>,
    name: Option<String>,
}

impl Identity {
    fn from_raw(raw: &Value) -> Self {
        let object = raw.as_object();
        let id = object
            .and_then(|object| object.get("id"))
            .and_then(Value::as_str)
            .and_then(CustomFieldId::parse);
        let name = object
            .and_then(|object| object.get("name"))
            .and_then(Value::as_str)
            .map(String::from);
        Self { id, name }
    }

    fn issue(
        &self,
        kind: CustomMetadataIssueKind,
        message: impl Into<String>,
    ) -> CustomMetadataIssue {
        CustomMetadataIssue {
            kind,
            field_id: self.id,
            field_name: self.name.clone(),
            message: message.into(),
        }
    }
}

fn issue(
    kind: CustomMetadataIssueKind,
    field: Option<&CustomMetadataField>,
    message: impl Into<String>,
) -> CustomMetadataIssue {
    CustomMetadataIssue::new(kind, field, message)
}

/// Serialize a new envelope, as used by newly generated embedded exports.
pub(super) fn serialize(fields: &[CustomMetadataField]) -> Result<Option<String>, XmpError> {
    if fields.is_empty() {
        return Ok(None);
    }
    let value = envelope(fields, None)?;
    Ok(Some(
        serde_json::to_string(&value).map_err(|error| custom_error(error.to_string()))?,
    ))
}

/// Merge a sidecar projection into an existing supported envelope. Entries that are not in the
/// current catalog projection are retained verbatim, including entries this version cannot read.
pub(super) fn merge(
    existing: &CustomMetadata,
    fields: &[CustomMetadataField],
) -> Result<Option<String>, XmpError> {
    let Some(raw) = &existing.raw else {
        return serialize(fields);
    };
    if !existing.supported {
        return Err(custom_error(
            "the existing custom-metadata envelope has an unsupported version or structure; the sidecar was not changed",
        ));
    }
    let current = normalized_fields(fields)?;
    let current: BTreeMap<_, _> = current
        .into_iter()
        .map(|field| (field.definition.id, field))
        .collect();
    if current.len() != fields.len() {
        return Err(custom_error(
            "the catalog projection contains a duplicate stable field ID",
        ));
    }
    let valid_existing: BTreeSet<_> = existing
        .fields
        .iter()
        .map(|field| field.definition.id)
        .collect();
    let mut root = raw.clone();
    let object = root.as_object_mut().ok_or_else(|| {
        custom_error("the existing custom-metadata envelope is not a JSON object")
    })?;
    let empty = Vec::new();
    let entries = object
        .get("fields")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let mut existing_ids = BTreeMap::new();
    for raw in entries {
        if let Some(id) = Identity::from_raw(raw).id {
            *existing_ids.entry(id).or_insert(0usize) += 1;
        }
    }
    for (id, count) in &existing_ids {
        if *count > 1 && current.contains_key(id) {
            return Err(custom_error(format!(
                "the existing envelope contains duplicate entries for current field {id}; the sidecar was not changed"
            )));
        }
    }
    let mut merged = Vec::with_capacity(entries.len() + current.len());
    let mut handled = BTreeSet::new();
    for raw in entries {
        let id = Identity::from_raw(raw).id;
        match id.filter(|id| current.contains_key(id)) {
            Some(id) if valid_existing.contains(&id) => {
                let field = &current[&id];
                merged.push(to_value(field)?);
                handled.insert(id);
            }
            Some(id) => {
                // A damaged or unsupported entry with a current ID is preserved and not replaced.
                merged.push(raw.clone());
                handled.insert(id);
            }
            None => merged.push(raw.clone()),
        }
    }
    for (id, field) in &current {
        if !handled.contains(id) {
            merged.push(to_value(field)?);
        }
    }
    object.insert("version".into(), Value::from(VERSION));
    object.insert("fields".into(), Value::Array(merged));
    Ok(Some(
        serde_json::to_string(&root).map_err(|error| custom_error(error.to_string()))?,
    ))
}

fn normalized_fields(fields: &[CustomMetadataField]) -> Result<Vec<CustomMetadataField>, XmpError> {
    fields
        .iter()
        .map(|field| {
            field
                .normalized()
                .map_err(|error| custom_error(error.to_string()))
        })
        .collect()
}

fn envelope(
    fields: &[CustomMetadataField],
    existing: Option<&Map<String, Value>>,
) -> Result<Value, XmpError> {
    let fields = normalized_fields(fields)?;
    let mut object = existing.cloned().unwrap_or_default();
    object.insert("version".into(), Value::from(VERSION));
    let fields = fields.iter().map(to_value).collect::<Result<Vec<_>, _>>()?;
    object.insert("fields".into(), Value::Array(fields));
    Ok(Value::Object(object))
}

fn to_value(field: &CustomMetadataField) -> Result<Value, XmpError> {
    serde_json::to_value(field).map_err(|error| custom_error(error.to_string()))
}

pub(super) fn add_properties(new: &mut NewProperties, json: Option<String>) {
    if let Some(json) = json {
        new.add_namespace("lumenark", LUMENARK);
        new.texts.push(("lumenark:CustomMetadata", json));
    }
}

fn custom_error(message: impl Into<String>) -> XmpError {
    XmpError::CustomMetadata(message.into())
}

#[cfg(test)]
mod tests {
    use lumenark_catalog::PhotoMetadata;
    use lumenark_core::{CustomFieldDefinition, ImageId, MetadataParts};
    use roxmltree::Document;
    use serde_json::json;

    use super::*;
    use crate::metadata::xmp::{for_export_with_custom, read as read_xmp, update_with_custom};

    fn properties(text: &str) -> CustomMetadata {
        let document = Document::parse(text).unwrap();
        read(&Properties::new(&document).unwrap())
    }

    fn field(name: &str, value: Option<&str>) -> CustomMetadataField {
        CustomMetadataField::new(
            CustomFieldDefinition::new(name, "com.example"),
            value.map(String::from),
        )
    }

    fn xml(json: &Value) -> String {
        format!(
            r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description xmlns:lumenark="{LUMENARK}"><lumenark:CustomMetadata>{}</lumenark:CustomMetadata></rdf:Description></rdf:RDF></x:xmpmeta>"#,
            json.to_string()
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
        )
    }

    #[test]
    fn reads_versioned_fields_and_distinguishes_unknown_from_cleared() {
        let first = field("Client", Some("Acme"));
        let second = field("Empty", Some(""));
        let third = field("Unknown", None);
        let json = json!({"version": 1, "fields": [first, second, third]});
        let parsed = properties(&xml(&json));
        assert!(parsed.issues.is_empty(), "{:?}", parsed.issues);
        assert_eq!(parsed.fields.len(), 3);
        assert_eq!(parsed.fields[0].value.as_deref(), Some("Acme"));
        assert_eq!(parsed.fields[1].value.as_deref(), Some(""));
        assert_eq!(parsed.fields[2].value, None);
    }

    #[test]
    fn reports_bad_fields_and_unsupported_versions_without_losing_raw_text() {
        let parsed = properties(&xml(&json!({
            "version": 1,
            "fields": [
                {"id": "not-a-uuid", "name": "Bad"},
                {"id": CustomFieldId::new(), "name": "Missing value", "namespace": "com.example", "field_type": "text", "scope": "catalog", "project_id": null}
            ]
        })));
        assert_eq!(parsed.issues.len(), 2);
        assert!(parsed.raw.is_some());
        assert!(parsed.supported);

        let unsupported = properties(&xml(&json!({"version": 2, "fields": []})));
        assert_eq!(
            unsupported.issues[0].kind,
            CustomMetadataIssueKind::UnsupportedVersion
        );
        assert!(!unsupported.supported);
        assert!(merge(&unsupported, &[]).is_err());
    }

    #[test]
    fn merge_preserves_unknown_entries_and_replaces_current_ids() {
        let current = field("Current", Some("new"));
        let unknown = json!({
            "id": CustomFieldId::new(),
            "name": "Foreign",
            "namespace": "org.foreign",
            "field_type": "future-type",
            "scope": "catalog",
            "project_id": null,
            "value": "keep",
            "unknown": {"nested": true}
        });
        let old = field("Current", Some("old"));
        let existing = properties(&xml(&json!({
            "version": 1,
            "future_top_level": "keep",
            "fields": [old, unknown.clone()]
        })));
        let merged = merge(&existing, std::slice::from_ref(&current))
            .unwrap()
            .unwrap();
        let value: Value = serde_json::from_str(&merged).unwrap();
        assert_eq!(value["future_top_level"], "keep");
        assert!(value["fields"].as_array().unwrap().contains(&unknown));
        let written = value["fields"]
            .as_array()
            .unwrap()
            .iter()
            .find(|field| field["id"] == json!(current.definition.id))
            .unwrap();
        assert_eq!(written["value"], "new");
    }

    #[test]
    fn duplicate_current_ids_fail_closed_without_replacing_raw_entries() {
        let current = field("Current", Some("new"));
        let mut old = current.clone();
        old.value = Some("old".into());
        let malformed = json!({
            "id": current.definition.id,
            "name": "Current",
            "namespace": "com.example",
            "field_type": "future-type",
            "scope": "catalog",
            "project_id": null,
            "value": "keep"
        });
        let existing = properties(&xml(&json!({
            "version": 1,
            "fields": [old, malformed]
        })));
        let before = existing.raw.clone();
        assert!(matches!(
            merge(&existing, std::slice::from_ref(&current)),
            Err(XmpError::CustomMetadata(_))
        ));
        assert_eq!(existing.raw, before);
    }

    #[test]
    fn sidecar_writer_preserves_foreign_xml_and_refuses_unknown_versions() {
        let variant = ImageId::new();
        let old = field("Client", Some("old"));
        let envelope = serialize(std::slice::from_ref(&old)).unwrap().unwrap();
        let existing = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description xmlns:lumenark="{LUMENARK}" xmlns:foreign="urn:foreign"
      lumenark:Future="keep" foreign:Keep="yes">
   <lumenark:CustomMetadata>{envelope}</lumenark:CustomMetadata>
   <foreign:Nested>keep</foreign:Nested>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>"#
        );
        let mut current = old;
        current.value = Some(String::new());
        let written = update_with_custom(
            Some(&existing),
            &PhotoMetadata::default(),
            variant,
            &[current],
        )
        .unwrap();
        assert!(written.contains("foreign:Keep=\"yes\""));
        assert!(written.contains("lumenark:Future=\"keep\""));
        assert!(written.contains("<foreign:Nested>keep</foreign:Nested>"));
        assert!(existing.contains("\"value\":\"old\""));
        let parsed = read_xmp(&written).unwrap();
        assert_eq!(parsed.custom.fields.len(), 1);
        assert_eq!(parsed.custom.fields[0].value.as_deref(), Some(""));
        assert_eq!(
            parsed.variant.as_deref(),
            Some(variant.to_string().as_str())
        );

        let unsupported = written.replace("&quot;version&quot;:1", "&quot;version&quot;:2");
        assert_ne!(unsupported, written);
        assert!(matches!(
            update_with_custom(
                Some(&unsupported),
                &PhotoMetadata::default(),
                variant,
                &parsed.custom.fields,
            ),
            Err(XmpError::CustomMetadata(_))
        ));
        assert!(unsupported.contains("&quot;version&quot;:2"));
    }

    #[test]
    fn empty_envelopes_fail_closed_and_absent_envelopes_are_defaults() {
        assert_eq!(
            CustomMetadata::default(),
            properties(crate::metadata::xmp::EMPTY)
        );
        let empty = format!(
            r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description xmlns:lumenark="{LUMENARK}"><lumenark:CustomMetadata></lumenark:CustomMetadata></rdf:Description></rdf:RDF></x:xmpmeta>"#
        );
        let parsed = properties(&empty);
        assert!(!parsed.supported);
        assert_eq!(
            parsed.issues[0].kind,
            CustomMetadataIssueKind::InvalidEnvelope
        );
        assert!(merge(&parsed, &[]).is_err());

        let written = update_with_custom(
            Some(crate::metadata::xmp::EMPTY),
            &PhotoMetadata::default(),
            ImageId::new(),
            &[],
        )
        .unwrap();
        assert_eq!(written.matches("<rdf:Description").count(), 1);
        assert!(!written.contains("CustomMetadata"));
    }

    #[test]
    fn custom_only_export_keeps_variant_and_intentional_empty_values() {
        let variant = ImageId::new();
        let present = field("Present", Some(""));
        let unknown = field("Unknown", None);
        let text = for_export_with_custom(
            &PhotoMetadata::default(),
            MetadataParts::NONE,
            variant,
            &[present, unknown],
        )
        .unwrap()
        .unwrap();
        let parsed = read_xmp(&text).unwrap();
        assert_eq!(parsed.custom.fields.len(), 1);
        assert_eq!(parsed.custom.fields[0].definition.name, "Present");
        assert_eq!(parsed.custom.fields[0].value.as_deref(), Some(""));
        assert_eq!(
            parsed.variant.as_deref(),
            Some(variant.to_string().as_str())
        );
        assert!(!text.contains("Unknown"));
        assert!(
            for_export_with_custom(&PhotoMetadata::default(), MetadataParts::NONE, variant, &[],)
                .unwrap()
                .is_none()
        );
    }
}
