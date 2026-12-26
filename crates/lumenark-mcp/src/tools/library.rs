//! Tools for searching and organizing photos, and for their metadata.

use chrono::NaiveDate;
use lumenark_catalog::{AuditOutcome, Catalog};
use lumenark_core::{
    ColorLabel, CustomFieldDefinition, CustomFieldId, CustomFieldValueUpdate, Flag, FolderId,
    ImageId, ImageRef, KeywordId, Layer, Place, SmartRule,
};
use lumenark_services::{
    custom_field_definitions, custom_metadata_projection, parse_library_query,
    set_custom_field_values,
};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{ErrorData, tool, tool_router};
use serde_json::Value;

use super::{collection_audit_field, ensure_known_keys, raw_audit_field};
use crate::dto::{
    AddTagsRequest, AddTagsResponse, CameraSummary, CreateFolderRequest, CreateFolderResponse,
    CustomFieldInfo, CustomMetadataChangeInfo, CustomMetadataFailureInfo, CustomMetadataResponse,
    CustomMetadataValueInfo, DEFAULT_SEARCH_THUMBNAILS, FlagRequest, GetImageRequest, ImageDetail,
    ImageSummary, ListCustomFieldsResponse, ListFoldersResponse, ListKeywordsResponse,
    MAX_SEARCH_THUMBNAILS, MutationResponse, SearchRequest, SearchResponse,
    SetCustomMetadataRequest, SetCustomMetadataResponse, SetLabelRequest, SetRatingRequest,
    TagResult,
};
use crate::render::{search_item_error, search_preview_job};
use crate::server::{
    LumenarkMcp, WriteSuccess, catalog_error, flag_name, folder_info, internal, invalid,
    keyword_info, service_error, track_service,
};

#[tool_router(router = library_tools, vis = "pub(super)")]
impl LumenarkMcp {
    /// Search the library with text, rating, label, flag, date, camera/lens, and place filters.
    #[tool(
        name = "library_search",
        description = "Search photos with text and supported structured filters, including camera/lens. Returns bounded inline JPEG thumbnails for the first results on the page; rendering does not write files, history, or audit entries."
    )]
    pub(super) async fn library_search(
        &self,
        Parameters(request): Parameters<SearchRequest>,
    ) -> Result<Json<SearchResponse>, ErrorData> {
        if request.thumbnails.outside_range {
            return Err(invalid(format!(
                "thumbnails must be between 0 and {MAX_SEARCH_THUMBNAILS}"
            )));
        }
        let thumbnail_limit = match request.thumbnails.value {
            Some(value) if value > MAX_SEARCH_THUMBNAILS => {
                return Err(invalid(format!(
                    "thumbnails must be between 0 and {MAX_SEARCH_THUMBNAILS}"
                )));
            }
            Some(value) => value as usize,
            None => DEFAULT_SEARCH_THUMBNAILS as usize,
        };
        let (mut images, jobs, total) = {
            let state = self.lock_state()?;
            let mut filter = match &request.query {
                Some(query) => parse_library_query(query).map_err(service_error)?,
                None => Default::default(),
            };
            if let Some(rating) = request.min_rating {
                if rating > 5 {
                    return Err(invalid("min_rating must be between 0 and 5"));
                }
                filter.min_rating = rating;
            }
            if let Some(labels) = &request.labels {
                for label in labels {
                    let label = parse_label(label)?.ok_or_else(|| {
                        invalid("use the labels filter with a color name, not 'none'")
                    })?;
                    if !filter.labels.contains(&label) {
                        filter.labels.push(label);
                    }
                }
            }
            if let Some(flag) = &request.flag {
                filter.flag = Some(parse_flag(flag)?);
            }
            if let Some(camera) = &request.camera {
                filter.camera = parse_filter_text(camera, "camera")?;
            }
            if let Some(lens) = &request.lens {
                filter.lens = parse_filter_text(lens, "lens")?;
            }
            if let Some(from) = &request.from {
                filter.from = Some(parse_date(from)?);
            }
            if let Some(to) = &request.to {
                filter.to = Some(parse_date(to)?);
            }
            filter.last_days = request.last_days;
            if let Some(match_any) = request.match_any {
                filter.match_any = match_any;
            }
            let place = match (request.folder_id, request.keyword_id) {
                (Some(_), Some(_)) => {
                    return Err(invalid("folder_id and keyword_id are mutually exclusive"));
                }
                (Some(id), None) => Place::Folder(FolderId(id)),
                (None, Some(id)) => Place::Keyword(KeywordId(id)),
                (None, None) => Place::AllPhotos,
            };
            if !state.library.has_place(place) {
                return Err(invalid("the requested folder or keyword does not exist"));
            }
            let ids = state.library.photos(place, &filter);
            let total = ids.len();
            let limit = request.limit.unwrap_or(50).clamp(1, 200) as usize;
            let page: Vec<ImageRef> = ids
                .iter()
                .take(limit)
                .filter_map(|id| state.library.image(*id).cloned())
                .collect();
            let images: Vec<ImageSummary> = page.iter().map(image_summary).collect();
            let jobs = page
                .iter()
                .take(thumbnail_limit)
                .enumerate()
                .map(|(index, image)| search_preview_job(&state, image.id).map(|job| (index, job)))
                .collect::<Result<Vec<_>, _>>()?;
            (images, jobs, total)
        };

        let mut thumbnails_returned = 0;
        for (index, job) in jobs {
            match self.render_search_thumbnail(job).await {
                Ok(thumbnail) => {
                    images[index].thumbnail = Some(thumbnail);
                    thumbnails_returned += 1;
                }
                Err(error) => {
                    images[index].thumbnail_error = Some(search_item_error(error));
                }
            }
        }
        Ok(Json(SearchResponse {
            images,
            total,
            thumbnail_limit,
            thumbnails_returned,
        }))
    }

    /// Get metadata, keywords, and an edit-graph summary for one image.
    #[tool(
        name = "library_get_image",
        description = "Get metadata, keywords, and layer/repair counts for one image UUID."
    )]
    pub(super) fn library_get_image(
        &self,
        Parameters(request): Parameters<GetImageRequest>,
    ) -> Result<Json<ImageDetail>, ErrorData> {
        let id = Self::parse_id(&request.id)?;
        let state = self.lock_state()?;
        let (image, graph) = state.catalog.get_image(id).map_err(catalog_error)?;
        let keywords = state
            .library
            .keywords()
            .iter()
            .filter(|keyword| state.library.count_with_keyword(keyword.id, &[id]) > 0)
            .map(|keyword| keyword.name.clone())
            .collect();
        let camera = camera_summary(&image);
        let custom_metadata = custom_values(&state.catalog, image.id)?;
        Ok(Json(ImageDetail {
            id: image.id.to_string(),
            filename: image.filename.clone(),
            path: image.path.display().to_string(),
            width: image.width,
            height: image.height,
            format: image.format.as_str().to_string(),
            rating: image.rating,
            label: image.label.map(|label| label.as_str().to_string()),
            flag: flag_name(image.flag).to_string(),
            captured_at: image.captured_at.map(|time| time.to_string()),
            camera,
            keywords,
            custom_metadata,
            variant: image.variant,
            layer_count: graph.layers.len(),
            total_layer_count: count_layers(&graph.layers),
            repair_count: graph.repairs.len(),
        }))
    }

    /// List stable custom-field definitions.
    #[tool(
        name = "library_list_custom_fields",
        description = "List custom metadata definitions with stable UUIDs, names, namespaces, types, and scopes. Read-only."
    )]
    pub(super) fn library_list_custom_fields(
        &self,
    ) -> Result<Json<ListCustomFieldsResponse>, ErrorData> {
        let state = self.lock_state()?;
        let fields = custom_field_definitions(&state.catalog).map_err(service_error)?;
        Ok(Json(ListCustomFieldsResponse {
            fields: fields.iter().map(custom_field_info).collect(),
        }))
    }

    /// Get custom values for one image variant.
    #[tool(
        name = "library_get_custom_metadata",
        description = "Get custom definitions and variant-scoped values for one image UUID. Null is unknown; an empty string is intentional clearing. Read-only."
    )]
    pub(super) fn library_get_custom_metadata(
        &self,
        Parameters(request): Parameters<GetImageRequest>,
    ) -> Result<Json<CustomMetadataResponse>, ErrorData> {
        let id = Self::parse_id(&request.id)?;
        let state = self.lock_state()?;
        Self::ensure_images(&state, &[id])?;
        Ok(Json(CustomMetadataResponse {
            image_id: id.to_string(),
            fields: custom_values(&state.catalog, id)?,
        }))
    }

    /// Set custom values with per-item validation and an audit record.
    #[tool(
        name = "library_set_custom_metadata",
        description = "Set 1–100 custom values for one image UUID. Each value is a string or null; null clears the value. Returns before/after changes and per-item failures."
    )]
    pub(super) fn library_set_custom_metadata(
        &self,
        Parameters(request): Parameters<SetCustomMetadataRequest>,
    ) -> Result<Json<SetCustomMetadataResponse>, ErrorData> {
        let audit_target = request.id.clone();
        let response = self.write(
            "library_set_custom_metadata",
            &[audit_target],
            move |state| {
                let image_id = Self::parse_id(&request.id)?;
                Self::ensure_images(state, &[image_id])?;
                if request.values.is_empty() || request.values.len() > 100 {
                    return Err(invalid("between 1 and 100 custom values are required"));
                }
                let mut updates = Vec::with_capacity(request.values.len());
                for update in &request.values {
                    let field_id = CustomFieldId::parse(&update.field_id)
                        .ok_or_else(|| invalid("invalid custom field UUID"))?;
                    let value = match &update.value {
                        Value::Null => None,
                        Value::String(value) => Some(value.clone()),
                        _ => {
                            return Err(invalid("custom values must be JSON strings or null"));
                        }
                    };
                    updates.push(CustomFieldValueUpdate {
                        image_id,
                        field_id,
                        value,
                    });
                }
                let result = {
                    let catalog = &state.catalog;
                    set_custom_field_values(catalog, &updates)
                };
                let report = track_service(state, result, |report| !report.changes.is_empty())?;
                let changed = report.changes.len();
                let failed = report.failures.len();
                let accepted = updates.len().saturating_sub(failed);
                let response = SetCustomMetadataResponse {
                    changes: report
                        .changes
                        .iter()
                        .map(|change| CustomMetadataChangeInfo {
                            image_id: change.image_id.to_string(),
                            field_id: change.field_id.to_string(),
                            before: change.before.clone(),
                            after: change.after.clone(),
                        })
                        .collect(),
                    failures: report
                        .failures
                        .iter()
                        .map(|failure| CustomMetadataFailureInfo {
                            kind: failure.kind.as_str().to_string(),
                            image_id: failure.image_id.map(|id| id.to_string()),
                            field_id: failure.field_id.map(|id| id.to_string()),
                            message: failure.message.clone(),
                        })
                        .collect(),
                };
                let field_ids = collection_audit_field(format!(
                    "field_ids={:?}",
                    updates
                        .iter()
                        .map(|update| update.field_id.to_string())
                        .collect::<Vec<_>>()
                ));
                let detail = format!(
                    "image={image_id} accepted={accepted} changed={changed} failed={failed}; {field_ids}"
                );
                let outcome = if failed == 0 {
                    AuditOutcome::Success
                } else if accepted == 0 {
                    AuditOutcome::Error
                } else {
                    AuditOutcome::Partial
                };
                Ok(WriteSuccess::with_outcome(response, outcome, Some(detail)))
            },
        )?;
        Ok(Json(response))
    }

    /// List virtual folders, smart folders, and projects.
    #[tool(
        name = "library_list_folders",
        description = "List virtual folders, smart folders, projects, rules, and photo counts."
    )]
    pub(super) fn library_list_folders(&self) -> Result<Json<ListFoldersResponse>, ErrorData> {
        let state = self.lock_state()?;
        let folders = state
            .library
            .folders()
            .iter()
            .map(|folder| folder_info(&state, folder))
            .collect();
        Ok(Json(ListFoldersResponse { folders }))
    }

    /// List the hierarchical keyword tree.
    #[tool(
        name = "library_list_keywords",
        description = "List keywords and their parent relationships and photo counts."
    )]
    pub(super) fn library_list_keywords(&self) -> Result<Json<ListKeywordsResponse>, ErrorData> {
        let state = self.lock_state()?;
        let keywords = state
            .library
            .keywords()
            .iter()
            .map(|keyword| keyword_info(&state, keyword))
            .collect();
        Ok(Json(ListKeywordsResponse { keywords }))
    }

    /// Create a regular virtual folder or a top-level smart folder.
    #[tool(
        name = "library_create_folder",
        description = "Create a virtual folder, or a top-level smart folder when rule is supplied."
    )]
    pub(super) fn library_create_folder(
        &self,
        Parameters(request): Parameters<CreateFolderRequest>,
    ) -> Result<Json<CreateFolderResponse>, ErrorData> {
        let response = self.write("library_create_folder", &[], move |state| {
            let CreateFolderRequest {
                name,
                parent_id,
                rule,
            } = request;
            let name = name.trim().to_string();
            if name.is_empty() {
                return Err(invalid("folder name cannot be empty"));
            }
            let parent = parent_id.map(FolderId);
            let rule = rule.map(parse_smart_rule).transpose()?;
            if rule.is_some() && parent.is_some() {
                return Err(invalid("smart folders must be top-level in Phase 2"));
            }
            let result = {
                let catalog = &state.catalog;
                let library = &mut state.library;
                match &rule {
                    Some(rule) => library.create_smart_folder(catalog, &name, rule),
                    None => library.create_folder(catalog, parent, &name),
                }
            };
            let id = track_service(state, result, |_| true)?;
            let folder = state
                .library
                .folders()
                .iter()
                .find(|folder| folder.id == id)
                .ok_or_else(|| internal("created folder is missing from library state"))?;
            let info = folder_info(state, folder);
            let detail = format!(
                "created folder id={} parent={:?} smart={}; {}",
                info.id,
                info.parent_id,
                info.is_smart,
                raw_audit_field(format!("name={:?}", info.name)),
            );
            Ok(WriteSuccess::with_detail(
                CreateFolderResponse { folder: info },
                detail,
            ))
        })?;
        Ok(Json(response))
    }

    /// Add hierarchical keywords to one or more images.
    #[tool(
        name = "library_add_tags",
        description = "Add keyword paths to images. Returns per-tag results; batches are not atomic."
    )]
    pub(super) fn library_add_tags(
        &self,
        Parameters(request): Parameters<AddTagsRequest>,
    ) -> Result<Json<AddTagsResponse>, ErrorData> {
        let audit_targets = request.ids.clone();
        let response = self.write("library_add_tags", &audit_targets, move |state| {
            let ids = Self::parse_ids(&request.ids)?;
            if request.tags.is_empty() || request.tags.len() > 50 {
                return Err(invalid("between 1 and 50 tags are required"));
            }
            if request.tags.iter().any(|tag| tag.trim().is_empty()) {
                return Err(invalid("tags cannot be empty"));
            }
            let tags = request.tags.clone();
            Self::ensure_images(state, &ids)?;
            let mut results = Vec::with_capacity(tags.len());
            let mut failures = 0;
            for tag in &tags {
                let result = {
                    let catalog = &state.catalog;
                    let library = &mut state.library;
                    library.add_keyword_path_detailed(catalog, tag, &ids)
                };
                match track_service(state, result, |outcome| outcome.catalog_changed) {
                    Ok(outcome) => results.push(TagResult {
                        tag: tag.clone(),
                        keyword_id: Some(outcome.id.0),
                        created_keyword_ids: outcome.created_ids.iter().map(|id| id.0).collect(),
                        error: None,
                    }),
                    Err(error) => {
                        failures += 1;
                        results.push(TagResult {
                            tag: tag.clone(),
                            keyword_id: None,
                            created_keyword_ids: Vec::new(),
                            error: Some(error.message.to_string()),
                        });
                    }
                }
            }
            let created_ids = results
                .iter()
                .flat_map(|result| result.created_keyword_ids.iter().copied())
                .collect::<Vec<_>>();
            let response = AddTagsResponse { results };
            let detail = format!(
                "requested={} images; failed={failures} tags; created_count={}; {}; {}",
                ids.len(),
                created_ids.len(),
                collection_audit_field(format!("created_keyword_ids={created_ids:?}")),
                raw_audit_field(format!("tags={tags:?}")),
            );
            if failures == 0 {
                Ok(WriteSuccess::with_detail(response, detail))
            } else {
                let outcome = if failures == tags.len() {
                    AuditOutcome::Error
                } else {
                    AuditOutcome::Partial
                };
                Ok(WriteSuccess::with_outcome(response, outcome, Some(detail)))
            }
        })?;
        Ok(Json(response))
    }

    /// Set star ratings on images.
    #[tool(
        name = "library_set_rating",
        description = "Set a 0–5 star rating on images."
    )]
    pub(super) fn library_set_rating(
        &self,
        Parameters(request): Parameters<SetRatingRequest>,
    ) -> Result<Json<MutationResponse>, ErrorData> {
        let audit_targets = request.ids.clone();
        let response = self.write("library_set_rating", &audit_targets, move |state| {
            if request.rating > 5 {
                return Err(invalid("rating must be between 0 and 5"));
            }
            let ids = Self::parse_ids(&request.ids)?;
            let affected = ids.len();
            Self::ensure_images(state, &ids)?;
            let result = {
                let catalog = &state.catalog;
                let library = &mut state.library;
                library.set_rating_detailed(catalog, &ids, request.rating)
            };
            track_service(state, result, |changed| *changed)?;
            Ok(WriteSuccess::with_detail(
                MutationResponse { affected },
                format!("affected={affected} images; rating={}", request.rating),
            ))
        })?;
        Ok(Json(response))
    }

    /// Set or clear color labels on images.
    #[tool(
        name = "library_set_label",
        description = "Set a color label on images; use 'none' to clear it."
    )]
    pub(super) fn library_set_label(
        &self,
        Parameters(request): Parameters<SetLabelRequest>,
    ) -> Result<Json<MutationResponse>, ErrorData> {
        let audit_targets = request.ids.clone();
        let response = self.write("library_set_label", &audit_targets, move |state| {
            let label = parse_label(&request.label)?;
            let ids = Self::parse_ids(&request.ids)?;
            let affected = ids.len();
            Self::ensure_images(state, &ids)?;
            let result = {
                let catalog = &state.catalog;
                let library = &mut state.library;
                library.set_label_detailed(catalog, &ids, label)
            };
            track_service(state, result, |changed| *changed)?;
            Ok(WriteSuccess::with_detail(
                MutationResponse { affected },
                format!(
                    "affected={affected} images; {}",
                    raw_audit_field(format!("label={}", request.label))
                ),
            ))
        })?;
        Ok(Json(response))
    }

    /// Set pick/reject flags on images.
    #[tool(
        name = "library_flag",
        description = "Set pick, reject, or none flags on images."
    )]
    pub(super) fn library_flag(
        &self,
        Parameters(request): Parameters<FlagRequest>,
    ) -> Result<Json<MutationResponse>, ErrorData> {
        let audit_targets = request.ids.clone();
        let response = self.write("library_flag", &audit_targets, move |state| {
            let flag = parse_flag(&request.flag)?;
            let ids = Self::parse_ids(&request.ids)?;
            let affected = ids.len();
            Self::ensure_images(state, &ids)?;
            let result = {
                let catalog = &state.catalog;
                let library = &mut state.library;
                library.set_flag_detailed(catalog, &ids, flag)
            };
            track_service(state, result, |changed| *changed)?;
            Ok(WriteSuccess::with_detail(
                MutationResponse { affected },
                format!("affected={affected} images; flag={}", flag_name(flag)),
            ))
        })?;
        Ok(Json(response))
    }
}

fn custom_field_info(definition: &CustomFieldDefinition) -> CustomFieldInfo {
    CustomFieldInfo {
        id: definition.id.to_string(),
        name: definition.name.clone(),
        namespace: definition.namespace.clone(),
        field_type: definition.field_type.as_str().to_string(),
        scope: definition.scope.as_str().to_string(),
    }
}

fn custom_values(
    catalog: &Catalog,
    image_id: ImageId,
) -> Result<Vec<CustomMetadataValueInfo>, ErrorData> {
    let fields = custom_metadata_projection(catalog, image_id).map_err(service_error)?;
    Ok(fields
        .iter()
        .map(|field| CustomMetadataValueInfo {
            definition: custom_field_info(&field.definition),
            value: field.value.clone(),
        })
        .collect())
}

fn image_summary(image: &ImageRef) -> ImageSummary {
    ImageSummary {
        id: image.id.to_string(),
        filename: image.filename.clone(),
        path: image.path.display().to_string(),
        rating: image.rating,
        label: image.label.map(|label| label.as_str().to_string()),
        flag: flag_name(image.flag).to_string(),
        captured_at: image.captured_at.map(|time| time.to_string()),
        width: image.width,
        height: image.height,
        camera: camera_summary(image),
        thumbnail: None,
        thumbnail_error: None,
    }
}

fn camera_summary(image: &ImageRef) -> Option<CameraSummary> {
    image.camera.as_ref().map(|camera| CameraSummary {
        maker: camera.maker.clone(),
        model: camera.model.clone(),
        lens: camera.lens.clone(),
    })
}

pub(super) fn count_layers(layers: &[Layer]) -> usize {
    layers
        .iter()
        .map(|layer| 1 + count_layers(layer.children()))
        .sum()
}

fn parse_filter_text(value: &str, name: &str) -> Result<String, ErrorData> {
    let value = value.trim();
    if value.is_empty() {
        return Err(invalid(format!("{name} cannot be empty")));
    }
    Ok(value.to_string())
}

fn parse_label(value: &str) -> Result<Option<ColorLabel>, ErrorData> {
    if value == "none" {
        return Ok(None);
    }
    if value.is_empty() {
        return Err(invalid("label cannot be empty; use 'none' to clear it"));
    }
    ColorLabel::from_name(value)
        .map(Some)
        .ok_or_else(|| invalid(format!("unknown color label '{value}'")))
}

fn parse_flag(value: &str) -> Result<Flag, ErrorData> {
    match value {
        "pick" => Ok(Flag::Pick),
        "reject" => Ok(Flag::Reject),
        "none" => Ok(Flag::None),
        _ => Err(invalid(format!("unknown flag '{value}'"))),
    }
}

fn parse_date(value: &str) -> Result<NaiveDate, ErrorData> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| invalid(format!("date '{value}' must use YYYY-MM-DD")))
}

fn parse_smart_rule(value: Value) -> Result<SmartRule, ErrorData> {
    let parsed: SmartRule = serde_json::from_value(value.clone())
        .map_err(|error| invalid(format!("invalid smart folder rule: {error}")))?;
    let normalized = serde_json::to_value(&parsed)
        .map_err(|error| internal(format!("cannot serialize smart folder rule: {error}")))?;
    ensure_known_keys(&normalized, &value, "rule")?;
    Ok(parsed)
}
