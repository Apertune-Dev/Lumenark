//! Projects that several computers share through a Lumenark Hub (ADR-056).
//!
//! The Hub stores changes of single values, and does not look into them. A value belongs to a record
//! (a photo, a folder, or the project) and has a [`SharedField`]. The Hub finds conflicts by record and
//! field only, so every value of a photo has a field of its own.

use chrono::{DateTime, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::{CameraInfo, CommentId, CustomFieldId};

/// Longest name of a field that the Hub accepts, in characters.
const MAX_FIELD: usize = 200;
/// Version of all values except for edits, which have their own.
pub const SHARED_VALUE_VERSION: u32 = 1;

/// What a value is about. The Hub checks the rights of members with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SharedKind {
    Project,
    Photo,
    EditGraph,
    Rating,
    ColorTag,
    Keyword,
    MetadataField,
    Comment,
}

/// A file of a photo that others can ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SharedFileKind {
    #[serde(rename = "original")]
    Original,
    /// A smaller picture with the edits.
    #[serde(rename = "rendition")]
    Preview,
}

/// A value of a record.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SharedField {
    /// Whether the record exists. For photos also what is known about the file.
    Record,
    /// Name of the project.
    Name,
    /// Name and parent of a virtual folder.
    Folder,
    Edits,
    Rating,
    Color,
    Flag,
    Title,
    Caption,
    Creator,
    Copyright,
    Location,
    CaptureTime,
    /// The names in the keyword, in lower case.
    Keyword(String),
    Custom(CustomFieldId),
    Comment(CommentId),
    /// Whether the photo is in the virtual folder with this record, or directly in the project.
    InFolder(Uuid),
}

impl SharedField {
    const PLAIN: [(&'static str, Self); 12] = [
        ("name", Self::Name),
        ("folder", Self::Folder),
        ("edits", Self::Edits),
        ("rating", Self::Rating),
        ("color", Self::Color),
        ("flag", Self::Flag),
        ("title", Self::Title),
        ("caption", Self::Caption),
        ("creator", Self::Creator),
        ("copyright", Self::Copyright),
        ("location", Self::Location),
        ("capture_time", Self::CaptureTime),
    ];

    /// The field of a keyword with these names, starting at the top level.
    pub fn keyword(names: &[String]) -> Self {
        let names: Vec<_> = names.iter().map(|name| name.to_ascii_lowercase()).collect();
        let mut text = Value::from(names).to_string();
        let most = MAX_FIELD - "keyword:".len();
        if text.chars().count() > most {
            let hash = blake3::hash(text.as_bytes()).to_hex();
            let start: String = text.chars().take(most - hash.len()).collect();
            text = format!("{start}{hash}");
        }
        Self::Keyword(text)
    }

    /// The name for the Hub. Empty for [`Self::Record`], which has none there.
    pub fn name(&self) -> String {
        match self {
            Self::Record => String::new(),
            Self::Keyword(names) => format!("keyword:{names}"),
            Self::Custom(id) => format!("custom:{id}"),
            Self::Comment(id) => format!("comment:{id}"),
            Self::InFolder(id) => format!("in:{id}"),
            plain => {
                let mut all = Self::PLAIN.iter();
                let found = all.find(|(_, field)| field == plain);
                found.map_or_else(String::new, |(name, _)| (*name).to_string())
            }
        }
    }

    /// `None` if this version does not know it.
    pub fn from_name(name: &str) -> Option<Self> {
        if name.is_empty() {
            return Some(Self::Record);
        }
        match name.split_once(':') {
            Some(("keyword", names)) => Some(Self::Keyword(names.to_string())),
            Some(("custom", id)) => CustomFieldId::parse(id).map(Self::Custom),
            Some(("comment", id)) => CommentId::parse(id).map(Self::Comment),
            Some(("in", id)) => Uuid::parse_str(id).ok().map(Self::InFolder),
            _ => {
                let mut all = Self::PLAIN.into_iter();
                all.find(|(plain, _)| *plain == name)
                    .map(|(_, field)| field)
            }
        }
    }

    /// The kind for the Hub. Records can be photos or projects, so this is for photos.
    pub fn kind(&self) -> SharedKind {
        match self {
            Self::Name | Self::Folder => SharedKind::Project,
            Self::Record | Self::InFolder(_) | Self::Flag => SharedKind::Photo,
            Self::Edits => SharedKind::EditGraph,
            Self::Rating => SharedKind::Rating,
            Self::Color => SharedKind::ColorTag,
            Self::Keyword(_) => SharedKind::Keyword,
            Self::Comment(_) => SharedKind::Comment,
            Self::Title
            | Self::Caption
            | Self::Creator
            | Self::Copyright
            | Self::Location
            | Self::CaptureTime
            | Self::Custom(_) => SharedKind::MetadataField,
        }
    }

    /// Whether the value is only there or not. Two people cannot disagree about it then.
    pub fn is_presence(&self) -> bool {
        matches!(self, Self::Record | Self::Keyword(_) | Self::InFolder(_))
    }

    /// Identifies a value of this field, so that two are equal if and only if their digests are.
    /// `None` stands for no value.
    pub fn digest(&self, value: Option<&SharedValue>) -> Option<String> {
        let value = value?;
        let mut hasher = blake3::Hasher::new();
        if !self.is_presence() {
            add_to_digest(&value.value, &mut hasher);
        }
        Some(hasher.finalize().to_hex().to_string())
    }
}

/// The database of the Hub can write numbers in another way, and keys in another order.
fn add_to_digest(value: &Value, hasher: &mut blake3::Hasher) {
    match value {
        Value::Null => {
            hasher.update(b"n");
        }
        Value::Bool(value) => {
            hasher.update(if *value { b"t" } else { b"f" });
        }
        Value::Number(number) => {
            hasher.update(b"d");
            // The same number, not only zero with another sign.
            let number = number.as_f64().unwrap_or(f64::NAN) + 0.0;
            hasher.update(&number.to_le_bytes());
        }
        Value::String(text) => {
            hasher.update(b"s");
            hasher.update(&(text.len() as u64).to_le_bytes());
            hasher.update(text.as_bytes());
        }
        Value::Array(values) => {
            hasher.update(b"a");
            hasher.update(&(values.len() as u64).to_le_bytes());
            for value in values {
                add_to_digest(value, hasher);
            }
        }
        Value::Object(values) => {
            hasher.update(b"o");
            hasher.update(&(values.len() as u64).to_le_bytes());
            let sorted: std::collections::BTreeMap<_, _> = values.iter().collect();
            for (key, value) in sorted {
                hasher.update(&(key.len() as u64).to_le_bytes());
                hasher.update(key.as_bytes());
                add_to_digest(value, hasher);
            }
        }
    }
}

/// The value of a field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SharedValue {
    /// Of the format of `value`.
    pub version: u32,
    pub value: Value,
    /// Something that is sent as well, but is no reason to send the value again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<Value>,
}

impl SharedValue {
    pub fn new(value: impl Into<Value>) -> Self {
        Self {
            version: SHARED_VALUE_VERSION,
            value: value.into(),
            details: None,
        }
    }

    pub fn with_details(mut self, details: Value) -> Self {
        self.details = Some(details);
        self
    }
}

/// What others have to know about the file of a photo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SharedFile {
    pub name: String,
    pub hash: String,
    /// As in [`ImageFormat::as_str`](crate::ImageFormat::as_str).
    pub format: String,
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub camera: Option<CameraInfo>,
    /// The time of the file, if the photo does not say when it was taken.
    #[serde(default)]
    pub time: Option<NaiveDateTime>,
}

/// A change by anybody, as the Hub stored it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SharedChange {
    pub id: Uuid,
    /// Its number. Later changes have higher ones, which are not consecutive.
    pub seq: i64,
    pub record: Uuid,
    /// `None` if this version does not know it.
    pub kind: Option<SharedKind>,
    /// See [`SharedField::name`].
    pub field: String,
    /// `None` if it was removed.
    pub value: Option<SharedValue>,
    /// Name of the person. It can be empty.
    pub author: String,
    pub time: DateTime<Utc>,
    /// Whether files that others received have to be deleted together with the photo.
    pub deletes_files: bool,
}

/// A change by this computer that the Hub does not have yet.
#[derive(Debug, Clone, PartialEq)]
pub struct NewSharedChange {
    pub id: Uuid,
    pub record: Uuid,
    pub kind: SharedKind,
    pub field: String,
    pub revision: u32,
    pub value: Option<SharedValue>,
    pub time: DateTime<Utc>,
}

/// What the Hub did with a [`NewSharedChange`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SharedOutcome {
    /// `None` if the Hub had it already.
    Accepted(Option<i64>),
    /// Somebody else changed the value, and this computer does not know it yet.
    Conflict,
    /// The Hub will never accept it.
    Refused(String),
}

/// What the user can do in a shared project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemberRights {
    View,
    CommentAndRate,
    Edit,
    /// Also invite others and stop sharing.
    Owner,
}

impl MemberRights {
    /// Whether the Hub accepts changes of this kind.
    pub fn may_change(self, kind: SharedKind) -> bool {
        match self {
            Self::Owner | Self::Edit => true,
            Self::CommentAndRate => matches!(
                kind,
                SharedKind::Comment | SharedKind::Rating | SharedKind::ColorTag
            ),
            Self::View => false,
        }
    }

    /// Whether there is nothing in the project that the user cannot change.
    pub fn may_change_all(self) -> bool {
        matches!(self, Self::Owner | Self::Edit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_every_field_has_its_own_name() {
        let mut fields: Vec<_> = SharedField::PLAIN.into_iter().map(|(_, f)| f).collect();
        fields.extend([
            SharedField::Record,
            SharedField::keyword(&["Places".into(), "Rome: old, \"new\"".into()]),
            SharedField::Custom(CustomFieldId::new()),
            SharedField::Comment(CommentId::new()),
            SharedField::InFolder(Uuid::new_v4()),
        ]);
        let names: std::collections::HashSet<_> = fields.iter().map(SharedField::name).collect();
        assert_eq!(names.len(), fields.len());
        for field in fields {
            assert_eq!(SharedField::from_name(&field.name()), Some(field));
        }
        assert_eq!(SharedField::from_name("mood"), None);
        assert_eq!(SharedField::from_name("comment:1"), None);
    }

    #[test]
    fn test_long_keywords_stay_different() {
        let keyword = |end: &str| SharedField::keyword(&[format!("{}{end}", "é".repeat(300))]);
        assert_ne!(keyword("a"), keyword("b"));
        assert_eq!(keyword("a"), keyword("A"));
        assert!(keyword("a").name().chars().count() <= MAX_FIELD);
    }

    #[test]
    fn test_digest() {
        let digest = |field: &SharedField, json: &str| {
            let value: Value = serde_json::from_str(json).unwrap();
            field.digest(Some(&SharedValue::new(value)))
        };
        let field = SharedField::Title;
        assert_ne!(digest(&field, r#""a""#), digest(&field, r#""""#));
        assert_ne!(digest(&field, r#""""#), field.digest(None));
        assert_ne!(digest(&field, "[[1], 2]"), digest(&field, "[[1, 2]]"));
        assert_eq!(
            digest(&field, r#"{"a": 1e2, "b": -0.0}"#),
            digest(&field, r#"{"b": 0, "a": 100}"#)
        );
        let keyword = SharedField::keyword(&["Sea".into()]);
        assert_eq!(
            digest(&keyword, r#"["Sea"]"#),
            digest(&keyword, r#"["sea"]"#)
        );
    }
}
