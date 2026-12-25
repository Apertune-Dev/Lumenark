//! Serde and JSON-schema types at the MCP boundary.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Deserialize, JsonSchema)]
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
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct SearchResponse {
    pub images: Vec<ImageSummary>,
    /// Total matches before `limit`.
    pub total: usize,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GetImageRequest {
    #[serde(alias = "image_id")]
    pub id: String,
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
    pub keywords: Vec<String>,
    /// 0 for the first catalog entry of a file, 1+ for virtual copies.
    pub variant: u32,
    /// Number of top-level layers, including groups and effects.
    pub layer_count: usize,
    /// Number of layers recursively, including layers inside groups.
    pub total_layer_count: usize,
    pub repair_count: usize,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct FolderInfo {
    pub id: i64,
    pub name: String,
    pub parent_id: Option<i64>,
    pub is_smart: bool,
    pub is_project: bool,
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
