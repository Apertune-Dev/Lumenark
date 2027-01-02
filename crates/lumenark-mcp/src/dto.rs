//! Serde and JSON-schema types at the MCP boundary.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Number, Value};

pub(crate) const DEFAULT_SEARCH_THUMBNAILS: u32 = 12;
pub(crate) const MAX_SEARCH_THUMBNAILS: u32 = 20;

/// A missing count uses the default. Numeric values outside the accepted range
/// reach the handler so they receive `invalid_params`; other JSON types are
/// deserialization errors.
#[derive(Debug, Clone, Copy, Default)]
pub struct ThumbnailCount {
    pub value: Option<u32>,
    pub outside_range: bool,
}

impl ThumbnailCount {
    fn outside_range() -> Self {
        Self {
            value: None,
            outside_range: true,
        }
    }

    fn from_u64(value: u64) -> Self {
        if value > u64::from(MAX_SEARCH_THUMBNAILS) {
            return Self::outside_range();
        }
        Self {
            value: Some(value as u32),
            outside_range: false,
        }
    }

    fn from_value(value: Value) -> Result<Self, String> {
        let Value::Number(number) = value else {
            return Err("thumbnails must be an integer between 0 and 20".into());
        };
        if let Some(value) = number.as_u64() {
            return Ok(Self::from_u64(value));
        }
        if let Some(value) = number.as_i64() {
            return Ok(if value < 0 {
                Self::outside_range()
            } else {
                Self::from_u64(value as u64)
            });
        }
        let value = number
            .as_f64()
            .ok_or_else(|| "thumbnails must be an integer between 0 and 20".to_string())?;
        if !value.is_finite() {
            return Ok(Self::outside_range());
        }
        if value.fract() != 0.0 {
            return Err("thumbnails must be an integer".into());
        }
        if value < 0.0 || value > f64::from(MAX_SEARCH_THUMBNAILS) {
            return Ok(Self::outside_range());
        }
        Ok(Self::from(value as u32))
    }
}

impl From<u32> for ThumbnailCount {
    fn from(value: u32) -> Self {
        Self::from_u64(u64::from(value))
    }
}

impl<'de> Deserialize<'de> for ThumbnailCount {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Value::deserialize(deserializer)
            .and_then(|value| Self::from_value(value).map_err(serde::de::Error::custom))
    }
}

fn thumbnail_count_schema(_generator: &mut SchemaGenerator) -> Schema {
    schemars::json_schema!({
        "type": "integer",
        "minimum": 0,
        "maximum": MAX_SEARCH_THUMBNAILS,
        "default": DEFAULT_SEARCH_THUMBNAILS
    })
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchRequest {
    /// Text and supported terms such as `sunset rating>=4 label:green`.
    pub query: Option<String>,
    /// Minimum star rating, 0–5. Overrides a rating term in `query`.
    pub min_rating: Option<u8>,
    /// Any of these color labels matches when `match_any` is false only in
    /// combination with the other active filters, as in the desktop filter.
    pub labels: Option<Vec<String>>,
    /// `pick`, `reject`, or `none`.
    pub flag: Option<String>,
    /// Case-insensitive substring of the camera maker or model.
    pub camera: Option<String>,
    /// Case-insensitive substring of the lens name.
    pub lens: Option<String>,
    /// Maximum inline thumbnails on the returned page (default 12, range 0–20).
    #[serde(default)]
    #[schemars(schema_with = "thumbnail_count_schema")]
    pub thumbnails: ThumbnailCount,
    /// First capture date, YYYY-MM-DD.
    pub from: Option<String>,
    /// Last capture date, YYYY-MM-DD.
    pub to: Option<String>,
    /// Only photos captured within this many days before today.
    pub last_days: Option<u32>,
    /// Combine active filter conditions with OR instead of AND.
    pub match_any: Option<bool>,
    /// Restrict results to a virtual/smart folder and its descendants.
    pub folder_id: Option<i64>,
    /// Restrict results to a keyword and its descendants. Mutually exclusive
    /// with `folder_id`.
    pub keyword_id: Option<i64>,
    /// Maximum number of results (default 50, capped at 200).
    pub limit: Option<u32>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct CameraSummary {
    pub maker: Option<String>,
    pub model: Option<String>,
    pub lens: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct SearchThumbnail {
    /// Standard base64 without a `data:` prefix.
    pub data: String,
    pub mime_type: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct SearchItemError {
    pub kind: String,
    pub message: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ImageSummary {
    pub id: String,
    pub filename: String,
    pub path: String,
    pub rating: u8,
    pub label: Option<String>,
    pub flag: String,
    pub captured_at: Option<String>,
    pub width: u32,
    pub height: u32,
    /// Null when file metadata has not been read; fields can be null after a read.
    pub camera: Option<CameraSummary>,
    /// Present only for a selected, successfully rendered thumbnail.
    pub thumbnail: Option<SearchThumbnail>,
    /// Present only when a selected thumbnail failed.
    pub thumbnail_error: Option<SearchItemError>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct SearchResponse {
    pub images: Vec<ImageSummary>,
    /// Total matches before `limit`.
    pub total: usize,
    pub thumbnail_limit: usize,
    pub thumbnails_returned: usize,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GetImageRequest {
    #[serde(alias = "image_id")]
    pub id: String,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RenderRequestError {
    ImageId(String),
    Options(String),
}

#[derive(Debug)]
pub struct DevelopRenderRequest {
    pub id: String,
    /// Longest output side. Defaults to 1,024 and accepts 1–2,048.
    pub max_edge: Option<u32>,
    /// `jpeg`, `jpg`, or `png`. Defaults to `jpeg`.
    pub format: Option<String>,
    /// JPEG quality, 1–100. Defaults to 85 and is rejected for PNG.
    pub quality: Option<u8>,
    /// Deserialization keeps raw JSON errors inside the handler's structured boundary.
    pub(crate) validation_error: Option<RenderRequestError>,
}

impl JsonSchema for DevelopRenderRequest {
    fn schema_name() -> Cow<'static, str> {
        "DevelopRenderRequest".into()
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        schemars::json_schema!({
            "type": "object",
            "properties": {
                "id": {
                    "type": "string",
                    "format": "uuid",
                    "minLength": 1,
                    "maxLength": 128
                },
                "image_id": {
                    "type": "string",
                    "format": "uuid",
                    "minLength": 1,
                    "maxLength": 128
                },
                "max_edge": {
                    "type": "integer",
                    "minimum": 1,
                    "maximum": 2048,
                    "default": 1024
                },
                "format": {
                    "type": "string",
                    "enum": ["jpeg", "jpg", "png"],
                    "default": "jpeg"
                },
                "quality": {
                    "type": "integer",
                    "minimum": 1,
                    "maximum": 100,
                    "default": 85
                }
            },
            "additionalProperties": false,
            "oneOf": [
                {"required": ["id"], "not": {"required": ["image_id"]}},
                {"required": ["image_id"], "not": {"required": ["id"]}}
            ],
            "allOf": [{
                "if": {
                    "properties": {"format": {"const": "png"}},
                    "required": ["format"]
                },
                "then": {"not": {"required": ["quality"]}}
            }]
        })
    }
}

/// `normalize_render_input` has already checked the exact lexeme and replaced
/// every invalid number. Valid zero-fraction forms within these small ranges
/// therefore convert exactly even when serde_json represents them as `f64`.
fn json_integer(number: &Number, maximum: u32) -> Option<u32> {
    if let Some(value) = number.as_u64() {
        return u32::try_from(value).ok().filter(|value| *value <= maximum);
    }
    let value = number.as_f64()?;
    if !value.is_finite() || value.fract() != 0.0 || value < 0.0 || value > f64::from(maximum) {
        return None;
    }
    // The finite, integral, nonnegative range check above makes this lossless.
    Some(value as u32)
}

impl DevelopRenderRequest {
    fn from_value(value: Value) -> Self {
        let mut request = Self {
            id: String::new(),
            max_edge: None,
            format: None,
            quality: None,
            validation_error: None,
        };
        let Value::Object(mut object) = value else {
            request.reject(RenderRequestError::Options(
                "render arguments must be an object".to_string(),
            ));
            return request;
        };

        match (object.remove("id"), object.remove("image_id")) {
            (Some(_), Some(_)) => request.reject(RenderRequestError::ImageId(
                "use only one of id or image_id".to_string(),
            )),
            (Some(value), None) | (None, Some(value)) => match value {
                Value::String(id) => request.id = id,
                _ => request.reject(RenderRequestError::ImageId(
                    "id must be a string".to_string(),
                )),
            },
            (None, None) => {
                request.reject(RenderRequestError::ImageId("id is required".to_string()))
            }
        }
        match object.remove("max_edge") {
            None => {}
            Some(Value::Number(number)) => match json_integer(&number, u32::MAX) {
                Some(value) => request.max_edge = Some(value),
                None => request.reject(RenderRequestError::Options(
                    "max_edge must be an integer between 1 and 2048".to_string(),
                )),
            },
            Some(_) => request.reject(RenderRequestError::Options(
                "max_edge must be an integer between 1 and 2048, not null or another type"
                    .to_string(),
            )),
        }
        match object.remove("format") {
            None => {}
            Some(Value::String(format)) => request.format = Some(format),
            Some(_) => request.reject(RenderRequestError::Options(
                "format must be a string, not null or another type".to_string(),
            )),
        }
        match object.remove("quality") {
            None => {}
            Some(Value::Number(number)) => {
                match json_integer(&number, u32::from(u8::MAX))
                    .and_then(|value| u8::try_from(value).ok())
                {
                    Some(value) => request.quality = Some(value),
                    None => request.reject(RenderRequestError::Options(
                        "quality must be an integer between 1 and 100".to_string(),
                    )),
                }
            }
            Some(_) => request.reject(RenderRequestError::Options(
                "quality must be an integer between 1 and 100, not null or another type"
                    .to_string(),
            )),
        }
        if let Some(field) = object.keys().next() {
            request.reject(RenderRequestError::Options(format!(
                "unknown field '{field}'"
            )));
        }
        request
    }

    fn reject(&mut self, error: RenderRequestError) {
        if self.validation_error.is_none() {
            self.validation_error = Some(error);
        }
    }
}

impl<'de> Deserialize<'de> for DevelopRenderRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Value::deserialize(deserializer).map(Self::from_value)
    }
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ImageDetail {
    pub id: String,
    pub filename: String,
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub format: String,
    pub rating: u8,
    pub label: Option<String>,
    pub flag: String,
    pub captured_at: Option<String>,
    /// Null when file metadata has not been read; fields can be null after a read.
    pub camera: Option<CameraSummary>,
    pub keywords: Vec<String>,
    /// Custom definitions and this variant's values, keyed by stable field IDs.
    pub custom_metadata: Vec<CustomMetadataValueInfo>,
    /// 0 for the first catalog entry of a file, 1+ for virtual copies.
    pub variant: u32,
    /// Number of top-level layers, including groups and effects.
    pub layer_count: usize,
    /// Number of layers recursively, including layers inside groups.
    pub total_layer_count: usize,
    pub repair_count: usize,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct CustomFieldInfo {
    pub id: String,
    pub name: String,
    pub namespace: String,
    pub field_type: String,
    pub scope: String,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct CustomMetadataValueInfo {
    pub definition: CustomFieldInfo,
    /// Null means unknown; an empty string is an intentional clearing.
    pub value: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ListCustomFieldsResponse {
    pub fields: Vec<CustomFieldInfo>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct CustomMetadataResponse {
    pub image_id: String,
    pub fields: Vec<CustomMetadataValueInfo>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetCustomMetadataRequest {
    #[serde(alias = "image_id")]
    pub id: String,
    /// At most 100 updates. Each value must be a JSON string or null.
    pub values: Vec<CustomMetadataUpdate>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CustomMetadataUpdate {
    pub field_id: String,
    /// A string stores a value (including an intentional empty string); null clears it.
    pub value: Value,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct CustomMetadataChangeInfo {
    pub image_id: String,
    pub field_id: String,
    pub before: Option<String>,
    pub after: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct CustomMetadataFailureInfo {
    pub kind: String,
    pub image_id: Option<String>,
    pub field_id: Option<String>,
    pub message: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct SetCustomMetadataResponse {
    pub changes: Vec<CustomMetadataChangeInfo>,
    pub failures: Vec<CustomMetadataFailureInfo>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct FolderInfo {
    pub id: i64,
    pub name: String,
    pub parent_id: Option<i64>,
    pub is_smart: bool,
    pub is_project: bool,
    /// Whether this is a project with a folder on disk for new files. Only the user can choose it.
    pub has_disk_folder: bool,
    pub rule: Option<Value>,
    pub photo_count: usize,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ListFoldersResponse {
    pub folders: Vec<FolderInfo>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct KeywordInfo {
    pub id: i64,
    pub name: String,
    pub parent_id: Option<i64>,
    pub photo_count: usize,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ListKeywordsResponse {
    pub keywords: Vec<KeywordInfo>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateFolderRequest {
    pub name: String,
    pub parent_id: Option<i64>,
    /// A serialized `SmartRule`. Smart folders are top-level in this phase.
    pub rule: Option<Value>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct CreateFolderResponse {
    pub folder: FolderInfo,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AddTagsRequest {
    #[serde(alias = "image_ids")]
    pub ids: Vec<String>,
    /// Hierarchical keyword paths, for example `Places/Europe/Paris`.
    pub tags: Vec<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct TagResult {
    pub tag: String,
    pub keyword_id: Option<i64>,
    /// Every hierarchy level created by this path, including the final keyword.
    pub created_keyword_ids: Vec<i64>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct AddTagsResponse {
    pub results: Vec<TagResult>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetRatingRequest {
    #[serde(alias = "image_ids")]
    pub ids: Vec<String>,
    pub rating: u8,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetLabelRequest {
    #[serde(alias = "image_ids")]
    pub ids: Vec<String>,
    /// A color name, or `none` to clear the label.
    pub label: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FlagRequest {
    #[serde(alias = "image_ids")]
    pub ids: Vec<String>,
    /// `pick`, `reject`, or `none`.
    pub flag: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct MutationResponse {
    /// Number of image IDs accepted by the operation.
    pub affected: usize,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct EditGraphResponse {
    pub id: String,
    pub graph: Value,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ApplyPresetRequest {
    #[serde(alias = "image_ids")]
    pub ids: Vec<String>,
    pub preset: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ImageEditResult {
    pub id: String,
    pub changed: bool,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ApplyPresetResponse {
    pub results: Vec<ImageEditResult>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateLayerRequest {
    #[serde(alias = "image_id")]
    pub id: String,
    pub name: String,
    /// A complete serialized `Adjustments` value. Defaults to neutral values.
    pub adjustments: Option<Value>,
    /// A serialized non-AI `Mask`, or null for no mask.
    pub mask: Option<Value>,
    pub enabled: Option<bool>,
    pub opacity: Option<f32>,
    /// A serialized `BlendMode` name, such as `normal` or `multiply`.
    pub blend_mode: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct CreateLayerResponse {
    pub id: String,
    pub layer_id: String,
    pub changed: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetLayerParamRequest {
    #[serde(alias = "image_id")]
    pub id: String,
    pub layer_id: String,
    /// `name`, `enabled`, `opacity`, `blend_mode`, or `adjustments`.
    pub parameter: String,
    /// The new value. `adjustments` is a JSON merge patch against the current
    /// adjustment object; other parameters use their natural JSON type.
    pub value: Value,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct LayerEditResponse {
    pub id: String,
    pub layer_id: String,
    pub changed: bool,
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImportStatusRequest {
    /// UUID of one import, which is returned with its failed files. Lists the latest imports if
    /// it is missing.
    pub id: Option<String>,
    /// Maximum imports to list, 1-50. Defaults to 10.
    pub limit: Option<u32>,
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImportFolderRequest {
    /// Absolute path of the folder with the photos.
    pub folder: String,
    /// Defaults to true.
    pub include_subfolders: Option<bool>,
    /// Copy the files, which memory cards need, instead of leaving them where they are. They go to the folder of the
    /// project if `library_folder_id` is in one that has a folder on disk, and to the folder that the user chose for
    /// imports in the application otherwise. Defaults to true for such a project, and to false for others.
    pub copy: Option<bool>,
    /// Virtual folder of the library to add the photos to, from library_list_folders.
    pub library_folder_id: Option<i64>,
    /// Up to 50 keywords for new photos. `Places/Italy` is Italy inside of Places.
    pub keywords: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImportStopRequest {
    /// UUID of the import.
    pub id: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ImportStartedResponse {
    /// UUID of the import, for `import_status` and `import_stop`.
    pub id: String,
    /// Folders with exports of projects inside of the imported one. Their files are not imported.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub left_out_folders: Vec<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ImportStoppedResponse {
    /// UUID of the import.
    pub id: String,
}

/// The layer that an AI mask is for.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MaskLayer {
    /// Defaults to what is selected, such as `Sky`.
    pub name: Option<String>,
    /// The adjustments that are not neutral, such as `{"light": {"exposure": -0.5}}`. The names are those of the edit
    /// graph.
    pub adjustments: Option<Value>,
    pub opacity: Option<f32>,
    /// A serialized `BlendMode` name, such as `normal` or `multiply`.
    pub blend_mode: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MaskSkyRequest {
    #[serde(alias = "image_id")]
    pub id: String,
    #[serde(default)]
    pub layer: MaskLayer,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MaskSubjectRequest {
    #[serde(alias = "image_id")]
    pub id: String,
    /// A box around the subject as [[left, top], [right, bottom]], in fractions from 0 to 1 of the photo as
    /// develop_export_render shows it.
    pub area: [[f32; 2]; 2],
    #[serde(default)]
    pub layer: MaskLayer,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MaskPeopleRequest {
    #[serde(alias = "image_id")]
    pub id: String,
    /// One or more of `person`, `head`, `hair`, `face_skin`, `body_skin`, `clothes`, `eyes`, `irises`, `eyebrows`,
    /// `lips`, `teeth`, `under_eyes`, `face_highlights`, and `face_shadows`. `person` is everything.
    pub parts: Vec<String>,
    #[serde(default)]
    pub layer: MaskLayer,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AiDenoiseRequest {
    #[serde(alias = "image_ids")]
    pub ids: Vec<String>,
    /// How much of the noise disappears, from 0 to 100. Defaults to 85, and 0 turns it off.
    pub amount: Option<f32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AiSharpenRequest {
    #[serde(alias = "image_ids")]
    pub ids: Vec<String>,
    /// How much of what the network finds is used, from 0 to 100. Defaults to 100, and 0 turns it off.
    pub amount: Option<f32>,
    /// An adjustment layer of the photo, to sharpen only what its mask selects. Without it, the whole photo becomes sharper.
    pub layer_id: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AiEnlargeRequest {
    #[serde(alias = "image_ids")]
    pub ids: Vec<String>,
    /// How many times larger the width and height become, from 2 to 4. Defaults to 2, and 1 turns it off.
    pub times: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AutoTagRequest {
    /// 1-20 photos.
    #[serde(alias = "image_ids")]
    pub ids: Vec<String>,
    /// Add the keywords to the photos. Defaults to false, which only returns them.
    pub apply: Option<bool>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct SuggestedKeywords {
    pub id: String,
    pub keywords: Vec<String>,
    /// Whether the photo has all of them now.
    pub applied: bool,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct AutoTagResponse {
    /// What found the keywords.
    pub provider: String,
    /// The server that got reduced copies of the photos. Null if they stayed on this computer.
    pub server: Option<String>,
    pub results: Vec<SuggestedKeywords>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ImportFileProblem {
    pub path: String,
    pub reason: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ImportStatus {
    pub id: String,
    /// `pending`, `running`, `interrupted`, `completed`, `failed`, or `cancelled`.
    pub state: String,
    /// The folder, or the name of the camera.
    pub source: String,
    /// Null if the photos stay where they are.
    pub destination: Option<String>,
    pub created_at: String,
    pub started_at: Option<String>,
    pub ended_at: Option<String>,
    pub attempts: u32,
    /// Null until the source was searched.
    pub total_files: Option<usize>,
    /// Handled files, including failed ones.
    pub done_files: usize,
    pub added: usize,
    pub combined: usize,
    pub duplicates: usize,
    pub found_again: usize,
    pub replaced: usize,
    pub failed: usize,
    /// Imported files that should have been deleted from the source, but are still there.
    pub not_removed: usize,
    /// Why the import as a whole stopped.
    pub problem: Option<String>,
    /// The first 200 photos that the import added or that the library had already. Only if one import was requested.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_ids: Option<Vec<String>>,
    /// The first 100 failed files. Only if one import was requested.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed_files: Option<Vec<ImportFileProblem>>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ImportStatusResponse {
    /// The newest import is the first one.
    pub imports: Vec<ImportStatus>,
    /// Records that are damaged or from another version.
    pub unreadable: usize,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AuditListRequest {
    /// Maximum records for this request. Defaults to the operator-configured
    /// audit_limit and is independently capped at 10,000.
    pub limit: Option<u32>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct AuditEntryInfo {
    pub id: i64,
    pub created_at: String,
    pub finished_at: Option<String>,
    pub transport: String,
    pub actor: String,
    pub tool: String,
    pub target_ids: Vec<String>,
    pub outcome: String,
    pub detail: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct AuditListResponse {
    pub entries: Vec<AuditEntryInfo>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct SettingInfo {
    pub key: String,
    pub value: Value,
    /// Whether this client may change the value. Read-only mode can only be
    /// tightened, never loosened.
    pub mutable: bool,
    /// Whether the effective value is backed by the operator's settings file.
    pub persisted: bool,
    /// `default`, `file`, `session`, `startup-override`, `startup`, or `fixed`.
    pub source: String,
    pub description: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct SettingsListResponse {
    pub settings: Vec<SettingInfo>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SettingsGetRequest {
    pub key: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SettingsSetRequest {
    pub key: String,
    pub value: Value,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::normalize::decode_normalized_arguments;

    fn decode(value: Value) -> DevelopRenderRequest {
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn search_thumbnail_count_schema_and_deserialization_are_consistent() {
        let schema = serde_json::to_value(schemars::schema_for!(SearchRequest)).unwrap();
        let rules = &schema["properties"]["thumbnails"];
        assert_eq!(rules["type"], json!("integer"));
        assert_eq!(rules["minimum"], json!(0));
        assert_eq!(rules["maximum"], json!(MAX_SEARCH_THUMBNAILS));
        assert_eq!(rules["default"], json!(DEFAULT_SEARCH_THUMBNAILS));

        let missing: SearchRequest = serde_json::from_value(json!({})).unwrap();
        assert!(!missing.thumbnails.outside_range);
        assert_eq!(missing.thumbnails.value, None);
        for (value, expected) in [
            (json!(0), Some(0)),
            (json!(-0.0), Some(0)),
            (json!(20), Some(20)),
            (json!(12.0), Some(12)),
            (json!(1e1), Some(10)),
        ] {
            let request: SearchRequest =
                serde_json::from_value(json!({"thumbnails": value})).unwrap();
            assert!(!request.thumbnails.outside_range);
            assert_eq!(request.thumbnails.value, expected);
        }
        for value in [json!(-1), json!(21), json!(4_294_967_296u64)] {
            let request: SearchRequest =
                serde_json::from_value(json!({"thumbnails": value})).unwrap();
            assert!(request.thumbnails.outside_range, "{value}");
        }
        for value in [
            json!(null),
            json!("many"),
            json!(1.5),
            json!(-1.5),
            json!(21.5),
            json!(true),
            json!([]),
        ] {
            assert!(
                serde_json::from_value::<SearchRequest>(json!({"thumbnails": value})).is_err(),
                "{value}"
            );
        }
    }

    #[test]
    fn render_deserialization_preserves_structured_errors() {
        let options = |message: &str| Some(RenderRequestError::Options(message.to_string()));
        for (value, expected) in [
            (
                json!({"id": "photo", "quality": 256}),
                options("quality must be an integer between 1 and 100"),
            ),
            (
                json!({"id": "photo", "max_edge": -1}),
                options("max_edge must be an integer between 1 and 2048"),
            ),
            (
                json!({"id": "photo", "max_edge": 4_294_967_296u64}),
                options("max_edge must be an integer between 1 and 2048"),
            ),
            (
                json!({"id": "photo", "max_edge": 1024.5}),
                options("max_edge must be an integer between 1 and 2048"),
            ),
            (
                json!({"id": "photo", "quality": 85.5}),
                options("quality must be an integer between 1 and 100"),
            ),
            (
                json!({"id": "photo", "max_edge": null}),
                options("max_edge must be an integer between 1 and 2048, not null or another type"),
            ),
            (
                json!({"id": "photo", "format": null}),
                options("format must be a string, not null or another type"),
            ),
            (
                json!({"id": "photo", "format": "png", "quality": null}),
                options("quality must be an integer between 1 and 100, not null or another type"),
            ),
            (
                json!({"id": "photo", "quality": "high"}),
                options("quality must be an integer between 1 and 100, not null or another type"),
            ),
            (
                json!({"quality": 80}),
                Some(RenderRequestError::ImageId("id is required".to_string())),
            ),
            (
                json!({"id": 42}),
                Some(RenderRequestError::ImageId(
                    "id must be a string".to_string(),
                )),
            ),
            (
                json!({"id": "a", "image_id": "b"}),
                Some(RenderRequestError::ImageId(
                    "use only one of id or image_id".to_string(),
                )),
            ),
            (json!(null), options("render arguments must be an object")),
        ] {
            assert_eq!(decode(value).validation_error, expected);
        }
    }

    #[test]
    fn render_schema_and_handler_accept_integral_json_number_forms() {
        let schema = serde_json::to_value(schemars::schema_for!(DevelopRenderRequest)).unwrap();
        for (literal, expected_edge, expected_quality) in [
            (
                r#"{"id":"00000000-0000-0000-0000-000000000000","max_edge":1024.0,"quality":85.0}"#,
                1024,
                85,
            ),
            (
                r#"{"id":"00000000-0000-0000-0000-000000000000","max_edge":1e3,"quality":8.5e1}"#,
                1000,
                85,
            ),
            (
                r#"{"id":"00000000-0000-0000-0000-000000000000","max_edge":1.0000000000000000,"quality":100.0000000000000000}"#,
                1,
                100,
            ),
            (
                r#"{"id":"00000000-0000-0000-0000-000000000000","max_edge":1000e-3,"quality":85e0}"#,
                1,
                85,
            ),
        ] {
            let value: Value = serde_json::from_str(literal).unwrap();
            for field in ["max_edge", "quality"] {
                let rules = &schema["properties"][field];
                let number = value[field].as_f64().unwrap();
                assert_eq!(rules["type"], json!("integer"));
                assert!(number.is_finite());
                assert_eq!(number.fract(), 0.0);
                assert!(number >= rules["minimum"].as_f64().unwrap());
                assert!(number <= rules["maximum"].as_f64().unwrap());
            }

            let request = decode(decode_normalized_arguments(literal));
            assert_eq!(request.validation_error, None);
            assert_eq!(request.max_edge, Some(expected_edge));
            assert_eq!(request.quality, Some(expected_quality));
        }
    }

    #[test]
    fn render_deserialization_rejects_fractions_hidden_by_f64_rounding() {
        for (literal, field, message) in [
            (
                r#"{"id":"photo","max_edge":1.0000000000000001}"#,
                "max_edge",
                "max_edge must be an integer between 1 and 2048",
            ),
            (
                r#"{"id":"photo","max_edge":2048.0000000000000001}"#,
                "max_edge",
                "max_edge must be an integer between 1 and 2048",
            ),
            (
                r#"{"id":"photo","quality":100.0000000000000001}"#,
                "quality",
                "quality must be an integer between 1 and 100",
            ),
        ] {
            let value: Value = serde_json::from_str(literal).unwrap();
            assert_eq!(value[field].as_f64().unwrap().fract(), 0.0);
            assert_eq!(
                decode(decode_normalized_arguments(literal)).validation_error,
                Some(RenderRequestError::Options(message.to_string()))
            );
        }
    }

    #[test]
    fn render_schema_contains_only_public_arguments() {
        let schema = serde_json::to_value(schemars::schema_for!(DevelopRenderRequest)).unwrap();
        for field in ["id", "image_id", "max_edge", "format", "quality"] {
            assert!(
                schema.pointer(&format!("/properties/{field}")).is_some(),
                "missing {field}: {schema}"
            );
        }
        assert!(schema.pointer("/properties/validation_error").is_none());
        assert_eq!(schema["additionalProperties"], json!(false));
        assert_eq!(
            schema.pointer("/properties/max_edge/minimum"),
            Some(&json!(1))
        );
        assert_eq!(
            schema.pointer("/properties/max_edge/maximum"),
            Some(&json!(2048))
        );
        assert_eq!(
            schema.pointer("/properties/quality/maximum"),
            Some(&json!(100))
        );
        assert_eq!(
            schema.pointer("/properties/format/enum"),
            Some(&json!(["jpeg", "jpg", "png"]))
        );
        assert_eq!(schema.pointer("/oneOf/0/required"), Some(&json!(["id"])));
        assert_eq!(
            schema.pointer("/oneOf/1/required"),
            Some(&json!(["image_id"]))
        );
        assert_eq!(
            schema.pointer("/allOf/0/if/properties/format/const"),
            Some(&json!("png"))
        );
        assert_eq!(
            schema.pointer("/allOf/0/then/not/required"),
            Some(&json!(["quality"]))
        );
    }

    #[test]
    fn render_deserialization_accepts_valid_fields_and_alias() {
        let request = decode(json!({
            "image_id": "photo",
            "max_edge": 32,
            "format": "jpeg",
            "quality": 80
        }));
        assert_eq!(request.validation_error, None);
        assert_eq!(request.id, "photo");
        assert_eq!(request.max_edge, Some(32));
        assert_eq!(request.format.as_deref(), Some("jpeg"));
        assert_eq!(request.quality, Some(80));
    }
}
