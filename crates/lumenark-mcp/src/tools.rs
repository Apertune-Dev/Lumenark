//! `rmcp` tool handlers for the headless MCP surface.

use chrono::NaiveDate;
use lumenark_catalog::{AuditOutcome, Catalog, bounded_audit_text};
use lumenark_core::{
    Adjustments, BlendMode, ColorLabel, CustomFieldDefinition, CustomFieldId,
    CustomFieldValueUpdate, Flag, FolderId, ImageId, ImageRef, ImportJobId, KeywordId, Layer,
    LayerType, Mask, Place, SmartRule,
};
use lumenark_services::{
    DevelopCommand, ImportJobState, ImportJobStore, LayerParameter, NewLayer, StoredImportJob,
    apply_develop_command_detailed, apply_develop_preset_detailed, custom_field_definitions,
    custom_metadata_projection, parse_library_query, set_custom_field_values,
};
use rmcp::{
    ErrorData,
    handler::server::wrapper::{Json, Parameters},
    model::CallToolResult,
    tool, tool_router,
};
use serde_json::Value;

use crate::dto::*;
use crate::render::{search_item_error, search_preview_job};
use crate::server::{
    AUDIT_COLLECTION_FIELD_CHARS, AUDIT_RAW_FIELD_CHARS, LumenarkMcp, WriteSuccess, audit_info,
    catalog_error, flag_name, folder_info, internal, invalid, keyword_info, record_session_success,
    retry_pending_audits, service_error, track_service,
};
use crate::settings::MAX_AUDIT_LIMIT;

const DEFAULT_IMPORTS: u32 = 10;
const MAX_IMPORTS: u32 = 50;
/// How many failed files of an import are listed.
const MAX_FAILED_FILES: usize = 100;

fn parse_import_id(id: &str) -> Result<ImportJobId, ErrorData> {
    let id = uuid::Uuid::parse_str(id).map_err(|_| invalid("invalid import UUID"))?;
    Ok(ImportJobId(id))
}

fn import_status(job: &StoredImportJob, with_files: bool) -> ImportStatus {
    let report = job.report();
    let state = match job.state {
        ImportJobState::Pending => "pending",
        ImportJobState::Running => "running",
        ImportJobState::Interrupted => "interrupted",
        ImportJobState::Completed => "completed",
        ImportJobState::Failed => "failed",
        ImportJobState::Cancelled => "cancelled",
    };
    let destination = job.options.destination.as_ref();
    let failed_files = with_files.then(|| {
        let files = report.failed.iter().take(MAX_FAILED_FILES);
        files
            .map(|file| ImportFileProblem {
                path: file.path.display().to_string(),
                reason: file.reason.chars().take(1024).collect(),
            })
            .collect()
    });
    let (done_files, total) = job.progress();
    ImportStatus {
        id: job.id.to_string(),
        state: state.into(),
        source: job.options.source.to_string(),
        destination: destination.map(|to| to.path.0.display().to_string()),
        created_at: job.created_at.to_rfc3339(),
        started_at: job.started_at.map(|time| time.to_rfc3339()),
        ended_at: job.ended_at.map(|time| time.to_rfc3339()),
        attempts: job.attempts,
        total_files: job.files.is_some().then_some(total),
        done_files,
        added: report.added,
        combined: report.combined,
        duplicates: report.duplicates,
        found_again: report.found_again,
        replaced: report.replaced,
        failed: report.failed.len(),
        not_removed: report.not_removed.len(),
        problem: job.problem.clone(),
        failed_files,
    }
}

#[tool_router(vis = "pub(crate)")]
impl LumenarkMcp {
    /// Search the library with text, rating, label, flag, date, camera/lens, and place filters.
    #[tool(
        name = "library_search",
        description = "Search photos with text and supported structured filters, including camera/lens. Returns bounded inline JPEG thumbnails for the first results on the page; rendering does not write files, history, or audit entries."
    )]
    async fn library_search(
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
    fn library_get_image(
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
    fn library_list_custom_fields(&self) -> Result<Json<ListCustomFieldsResponse>, ErrorData> {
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
    fn library_get_custom_metadata(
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
    fn library_set_custom_metadata(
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
    fn library_list_folders(&self) -> Result<Json<ListFoldersResponse>, ErrorData> {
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
    fn library_list_keywords(&self) -> Result<Json<ListKeywordsResponse>, ErrorData> {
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
    fn library_create_folder(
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
    fn library_add_tags(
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
    fn library_set_rating(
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
    fn library_set_label(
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
    fn library_flag(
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

    /// Retrieve the complete current edit graph.
    #[tool(
        name = "develop_get_edit_graph",
        description = "Retrieve the full versioned non-destructive edit graph for an image."
    )]
    fn develop_get_edit_graph(
        &self,
        Parameters(request): Parameters<GetImageRequest>,
    ) -> Result<Json<EditGraphResponse>, ErrorData> {
        let id = Self::parse_id(&request.id)?;
        let state = self.lock_state()?;
        let (_, graph) = state.catalog.get_image(id).map_err(catalog_error)?;
        let graph = serde_json::to_value(&graph)
            .map_err(|error| internal(format!("cannot serialize edit graph: {error}")))?;
        Ok(Json(EditGraphResponse {
            id: id.to_string(),
            graph,
        }))
    }

    /// Apply a named develop preset to a batch, preserving per-image history.
    #[tool(
        name = "develop_apply_preset",
        description = "Apply a configured develop preset to images. Returns per-image results; batches are not atomic."
    )]
    fn develop_apply_preset(
        &self,
        Parameters(request): Parameters<ApplyPresetRequest>,
    ) -> Result<Json<ApplyPresetResponse>, ErrorData> {
        let audit_targets = request.ids.clone();
        let response = self.write("develop_apply_preset", &audit_targets, move |state| {
            let ids = Self::parse_ids(&request.ids)?;
            let preset_name = request.preset.trim().to_string();
            if preset_name.is_empty() {
                return Err(invalid("preset name cannot be empty"));
            }
            Self::ensure_images(state, &ids)?;
            let preset = state
                .develop_presets
                .find(&preset_name)
                .cloned()
                .ok_or_else(|| invalid(format!("develop preset not found: {preset_name}")))?;
            let mut results = Vec::with_capacity(ids.len());
            let mut failures = 0;
            for id in &ids {
                let result = apply_develop_preset_detailed(&state.catalog, *id, &preset);
                match track_service(state, result, |outcome| outcome.catalog_changed) {
                    Ok(outcome) => results.push(ImageEditResult {
                        id: id.to_string(),
                        changed: outcome.changed,
                        error: None,
                    }),
                    Err(error) => {
                        failures += 1;
                        results.push(ImageEditResult {
                            id: id.to_string(),
                            changed: false,
                            error: Some(error.message.to_string()),
                        });
                    }
                }
            }
            let changed = results.iter().filter(|result| result.changed).count();
            let response = ApplyPresetResponse { results };
            let detail = format!(
                "requested={} images; changed={changed}; failed={failures}; {}",
                ids.len(),
                raw_audit_field(format!("preset={preset_name:?}")),
            );
            if failures == 0 {
                Ok(WriteSuccess::with_detail(response, detail))
            } else {
                let outcome = if failures == ids.len() {
                    AuditOutcome::Error
                } else {
                    AuditOutcome::Partial
                };
                Ok(WriteSuccess::with_outcome(response, outcome, Some(detail)))
            }
        })?;
        Ok(Json(response))
    }

    /// Add an adjustment layer with an optional validated non-AI mask.
    #[tool(
        name = "develop_create_layer",
        description = "Create an adjustment layer with optional non-AI mask and save one history step."
    )]
    fn develop_create_layer(
        &self,
        Parameters(request): Parameters<CreateLayerRequest>,
    ) -> Result<Json<CreateLayerResponse>, ErrorData> {
        let audit_target = request.id.clone();
        let response = self.write("develop_create_layer", &[audit_target], move |state| {
            let image_id = Self::parse_id(&request.id)?;
            let adjustments = request
                .adjustments
                .clone()
                .map(parse_adjustments)
                .transpose()?
                .unwrap_or_default();
            let mask = match request.mask.clone() {
                None | Some(Value::Null) => None,
                Some(value) => Some(parse_mask(value)?),
            };
            let blend_mode = request
                .blend_mode
                .clone()
                .map(|mode| parse_blend_mode(&Value::String(mode)))
                .transpose()?
                .unwrap_or_default();
            let layer_name = request.name.clone();
            let new_layer = NewLayer {
                name: layer_name.clone(),
                adjustments,
                mask,
                enabled: request.enabled.unwrap_or(true),
                opacity: request.opacity.unwrap_or(1.0),
                blend_mode,
            };
            Self::ensure_images(state, &[image_id])?;
            let result = apply_develop_command_detailed(
                &state.catalog,
                image_id,
                DevelopCommand::AddLayer(Box::new(new_layer)),
            );
            let outcome = track_service(state, result, |outcome| outcome.catalog_changed)?;
            let layer_id = outcome
                .layer_id
                .ok_or_else(|| internal("created layer ID is missing from the service outcome"))?;
            let changed = outcome.changed;
            Ok(WriteSuccess::with_detail(
                CreateLayerResponse {
                    id: image_id.to_string(),
                    layer_id: layer_id.0.to_string(),
                    changed,
                },
                format!(
                    "created layer id={} changed={changed}; {}",
                    layer_id.0,
                    raw_audit_field(format!("name={layer_name:?}")),
                ),
            ))
        })?;
        Ok(Json(response))
    }

    /// Change a typed property on an existing layer.
    #[tool(
        name = "develop_set_layer_param",
        description = "Set layer name, enabled, opacity, blend_mode, or adjustments; adjustments accepts a JSON merge patch."
    )]
    fn develop_set_layer_param(
        &self,
        Parameters(request): Parameters<SetLayerParamRequest>,
    ) -> Result<Json<LayerEditResponse>, ErrorData> {
        let audit_target = request.id.clone();
        let response = self.write("develop_set_layer_param", &[audit_target], move |state| {
            let image_id = Self::parse_id(&request.id)?;
            let layer_id = Self::parse_layer_id(&request.layer_id)?;
            let parameter_name = request.parameter.clone();
            let value = request.value.clone();
            Self::ensure_images(state, &[image_id])?;
            let parameter = match parameter_name.as_str() {
                "name" => LayerParameter::Name(
                    value
                        .as_str()
                        .ok_or_else(|| invalid("name must be a string"))?
                        .to_string(),
                ),
                "enabled" => LayerParameter::Enabled(
                    value
                        .as_bool()
                        .ok_or_else(|| invalid("enabled must be a boolean"))?,
                ),
                "opacity" => LayerParameter::Opacity(
                    value
                        .as_f64()
                        .ok_or_else(|| invalid("opacity must be a number"))?
                        as f32,
                ),
                "blend_mode" => LayerParameter::BlendMode(parse_blend_mode(&value)?),
                "adjustments" => {
                    let (_, graph) = state.catalog.get_image(image_id).map_err(catalog_error)?;
                    let layer = graph
                        .layer(layer_id)
                        .ok_or_else(|| invalid(format!("layer not found: {}", layer_id.0)))?;
                    let LayerType::Adjustments(current) = &layer.layer_type else {
                        return Err(invalid(
                            "adjustments can only be changed on an adjustment layer",
                        ));
                    };
                    LayerParameter::Adjustments(Box::new(merge_adjustments(current, &value)?))
                }
                _ => {
                    return Err(invalid(format!(
                        "unsupported layer parameter '{parameter_name}'"
                    )));
                }
            };
            let result = apply_develop_command_detailed(
                &state.catalog,
                image_id,
                DevelopCommand::SetLayerParameter {
                    layer_id,
                    parameter,
                },
            );
            let outcome = track_service(state, result, |outcome| outcome.catalog_changed)?;
            let changed = outcome.changed;
            Ok(WriteSuccess::with_detail(
                LayerEditResponse {
                    id: image_id.to_string(),
                    layer_id: layer_id.0.to_string(),
                    changed,
                },
                format!(
                    "layer={} changed={changed}; parameter={parameter_name}; {}",
                    layer_id.0,
                    raw_audit_field(format!("value={value}")),
                ),
            ))
        })?;
        Ok(Json(response))
    }

    /// Render an in-memory preview without writing an export or changing the catalog.
    #[tool(
        name = "develop_export_render",
        description = "Render a bounded JPEG or PNG preview from the stored edit graph. Returns native MCP image content; does not write files, history, or audit entries."
    )]
    async fn develop_export_render(
        &self,
        Parameters(request): Parameters<DevelopRenderRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        self.render_tool(request).await
    }

    /// Show what the imports of the desktop application do.
    #[tool(
        name = "import_status",
        description = "Show the state, progress, and result of recorded imports, newest first, or of one import with its failed files. Read-only: it cannot start, continue, or stop an import."
    )]
    fn import_status(
        &self,
        Parameters(request): Parameters<ImportStatusRequest>,
    ) -> Result<Json<ImportStatusResponse>, ErrorData> {
        let limit = request.limit.unwrap_or(DEFAULT_IMPORTS);
        if !(1..=MAX_IMPORTS).contains(&limit) {
            return Err(invalid(format!(
                "limit must be between 1 and {MAX_IMPORTS}"
            )));
        }
        let id = request.id.as_deref().map(parse_import_id).transpose()?;
        // Reading many jobs can take a moment, and does not need the catalog.
        let store = ImportJobStore::next_to(self.lock_state()?.catalog.path());
        let loaded = store.read().map_err(service_error)?;
        let unreadable = loaded.unreadable.len();
        let jobs = loaded.jobs.iter();
        let imports: Vec<_> = match id {
            Some(id) => jobs
                .filter(|job| job.id == id)
                .map(|job| import_status(job, true))
                .collect(),
            None => jobs
                .take(limit as usize)
                .map(|job| import_status(job, false))
                .collect(),
        };
        if id.is_some() && imports.is_empty() {
            return Err(invalid("import not found"));
        }
        Ok(Json(ImportStatusResponse {
            imports,
            unreadable,
        }))
    }

    /// List persistent MCP write audit records.
    #[tool(
        name = "mcp_audit_list",
        description = "List recent MCP write attempts and outcomes, newest first."
    )]
    fn mcp_audit_list(
        &self,
        Parameters(request): Parameters<AuditListRequest>,
    ) -> Result<Json<AuditListResponse>, ErrorData> {
        let mut state = self.lock_state_for_audit()?;
        let default_limit = self.lock_settings()?.audit_limit;
        retry_pending_audits(&mut state)?;
        let limit = request
            .limit
            .unwrap_or(default_limit)
            .clamp(1, MAX_AUDIT_LIMIT);
        let entries = state
            .catalog
            .list_audit(limit as usize)
            .map_err(catalog_error)?
            .into_iter()
            .map(audit_info)
            .collect();
        Ok(Json(AuditListResponse { entries }))
    }

    /// List effective headless settings and their mutability.
    #[tool(
        name = "settings_list",
        description = "List allowlisted headless MCP settings, values, and mutability."
    )]
    fn settings_list(&self) -> Result<Json<SettingsListResponse>, ErrorData> {
        let settings = [
            "read_only",
            "audit_limit",
            "transport",
            "develop_presets_path",
            "export_presets_path",
            "settings_path",
        ]
        .into_iter()
        .map(|key| self.setting_info(key))
        .collect::<Result<Vec<_>, _>>()?;
        Ok(Json(SettingsListResponse { settings }))
    }

    /// Get one allowlisted headless setting.
    #[tool(
        name = "settings_get",
        description = "Get one allowlisted headless MCP setting."
    )]
    fn settings_get(
        &self,
        Parameters(request): Parameters<SettingsGetRequest>,
    ) -> Result<Json<SettingInfo>, ErrorData> {
        Ok(Json(self.setting_info(&request.key)?))
    }

    /// Tighten read-only safety for this server session.
    #[tool(
        name = "settings_set",
        description = "Enable read_only for this session only. File-backed settings, audit_limit, paths, transport, and disabling read_only are operator-only or rejected."
    )]
    fn settings_set(
        &self,
        Parameters(request): Parameters<SettingsSetRequest>,
    ) -> Result<Json<SettingInfo>, ErrorData> {
        let key = request.key.clone();
        let value = request.value.clone();
        let audit_target = format!("setting:{key}");
        let response = self.write_inner("settings_set", &[audit_target], false, move |state| {
            if key != "read_only" {
                return Err(invalid(format!(
                    "setting '{key}' is operator-only and not client-writable"
                )));
            }
            let enabled = value
                .as_bool()
                .ok_or_else(|| invalid("read_only must be a boolean"))?;
            if !enabled {
                return Err(invalid("a client cannot disable read-only mode"));
            }
            let previous = {
                let settings = self.lock_settings()?;
                self.is_read_only(&settings)
            };
            let previous_session = self
                .session_read_only
                .swap(true, std::sync::atomic::Ordering::AcqRel);
            if !previous_session {
                record_session_success(state);
            }
            let info = self.setting_info(&key)?;
            Ok(WriteSuccess::with_outcome(
                info,
                AuditOutcome::Success,
                Some(format!(
                    "setting 'read_only': {previous} -> true (session only; settings file unchanged)"
                )),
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

fn count_layers(layers: &[Layer]) -> usize {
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

fn parse_blend_mode(value: &Value) -> Result<BlendMode, ErrorData> {
    serde_json::from_value(value.clone())
        .map_err(|error| invalid(format!("invalid blend mode: {error}")))
}

fn parse_adjustments(value: Value) -> Result<Adjustments, ErrorData> {
    let parsed: Adjustments = serde_json::from_value(value.clone())
        .map_err(|error| invalid(format!("invalid adjustments: {error}")))?;
    let normalized = serde_json::to_value(&parsed)
        .map_err(|error| internal(format!("cannot serialize adjustments: {error}")))?;
    ensure_known_keys(&normalized, &value, "adjustments")?;
    Ok(parsed)
}

fn parse_mask(value: Value) -> Result<Mask, ErrorData> {
    let parsed: Mask = serde_json::from_value(value.clone())
        .map_err(|error| invalid(format!("invalid mask: {error}")))?;
    let normalized = serde_json::to_value(&parsed)
        .map_err(|error| internal(format!("cannot serialize mask: {error}")))?;
    ensure_known_keys(&normalized, &value, "mask")?;
    Ok(parsed)
}

fn parse_smart_rule(value: Value) -> Result<SmartRule, ErrorData> {
    let parsed: SmartRule = serde_json::from_value(value.clone())
        .map_err(|error| invalid(format!("invalid smart folder rule: {error}")))?;
    let normalized = serde_json::to_value(&parsed)
        .map_err(|error| internal(format!("cannot serialize smart folder rule: {error}")))?;
    ensure_known_keys(&normalized, &value, "rule")?;
    Ok(parsed)
}

fn merge_adjustments(current: &Adjustments, patch: &Value) -> Result<Adjustments, ErrorData> {
    let mut value = serde_json::to_value(current)
        .map_err(|error| internal(format!("cannot serialize current adjustments: {error}")))?;
    ensure_known_keys(&value, patch, "adjustments")?;
    merge_json(&mut value, patch);
    serde_json::from_value(value)
        .map_err(|error| invalid(format!("invalid adjustments patch: {error}")))
}

/// Serde ignores unknown struct fields by default. Compare the input with the
/// normalized value recursively so a typo is an error rather than a no-op.
fn ensure_known_keys(current: &Value, patch: &Value, path: &str) -> Result<(), ErrorData> {
    match (current, patch) {
        (Value::Object(current), Value::Object(patch)) => {
            for (key, value) in patch {
                let Some(existing) = current.get(key) else {
                    return Err(invalid(format!("unknown field '{path}.{key}'")));
                };
                ensure_known_keys(existing, value, &format!("{path}.{key}"))?;
            }
        }
        (Value::Array(current), Value::Array(patch)) => {
            for (index, (existing, value)) in current.iter().zip(patch).enumerate() {
                ensure_known_keys(existing, value, &format!("{path}[{index}]"))?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn merge_json(current: &mut Value, patch: &Value) {
    match (current, patch) {
        (Value::Object(current), Value::Object(patch)) => {
            for (key, value) in patch {
                if value.is_null() {
                    current.remove(key);
                } else if let Some(existing) = current.get_mut(key) {
                    merge_json(existing, value);
                } else {
                    current.insert(key.clone(), value.clone());
                }
            }
        }
        (current, patch) => *current = patch.clone(),
    }
}

fn raw_audit_field(value: String) -> String {
    bounded_audit_text(&value, AUDIT_RAW_FIELD_CHARS)
}

fn collection_audit_field(value: String) -> String {
    bounded_audit_text(&value, AUDIT_COLLECTION_FIELD_CHARS)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use base64::{Engine as _, engine::general_purpose::STANDARD};
    use image::{Rgba, RgbaImage};
    use lumenark_core::{CameraInfo, EditGraph, ImageFormat, ImageId, compute_file_hash};
    use lumenark_services::{DevelopPreset, PresetStore};

    use super::*;
    use crate::render::SEARCH_THUMBNAIL_BYTES;
    use crate::server::PostCommitFailure;
    use crate::settings::McpOptions;

    fn test_server(names: &[&str]) -> (LumenarkMcp, Vec<ImageId>) {
        let (catalog, ids) = test_catalog(names);
        let server = LumenarkMcp::new(catalog).unwrap();
        server.use_cpu_renderer();
        (server, ids)
    }

    fn test_server_with_options(
        names: &[&str],
        options: McpOptions,
    ) -> (LumenarkMcp, Vec<ImageId>) {
        let (catalog, ids) = test_catalog(names);
        let server = LumenarkMcp::with_options(catalog, options).unwrap();
        server.use_cpu_renderer();
        (server, ids)
    }

    fn test_catalog(names: &[&str]) -> (lumenark_catalog::Catalog, Vec<ImageId>) {
        let catalog = lumenark_catalog::Catalog::in_memory().unwrap();
        let mut ids = Vec::new();
        for name in names {
            let image = ImageRef::new(
                format!("/photos/{name}").into(),
                60,
                40,
                ImageFormat::Jpeg,
                String::new(),
            );
            catalog.insert_image(&image).unwrap();
            ids.push(image.id);
        }
        (catalog, ids)
    }

    fn real_server(
        read_only: bool,
        change_second: bool,
    ) -> (tempfile::TempDir, LumenarkMcp, Vec<ImageId>, Vec<PathBuf>) {
        let dir = tempfile::tempdir().unwrap();
        let catalog = lumenark_catalog::Catalog::in_memory().unwrap();
        let mut ids = Vec::new();
        let mut paths = Vec::new();
        for (index, name) in ["a.png", "b.png"].into_iter().enumerate() {
            let path = dir.path().join(name);
            let shade = 80 + index as u8 * 40;
            RgbaImage::from_pixel(1000, 500, Rgba([shade, 120, 140, 255]))
                .save(&path)
                .unwrap();
            let hash = compute_file_hash(&path).unwrap();
            let mut image = ImageRef::new(path.clone(), 1000, 500, ImageFormat::Png, hash);
            if index == 0 {
                image.camera = Some(CameraInfo {
                    maker: Some("Canon".into()),
                    model: Some("EOS R5".into()),
                    lens: Some("RF 50mm f/1.2L".into()),
                });
            }
            let id = image.id;
            let mut graph = EditGraph::new(id);
            if index == 0 {
                graph.base.light.exposure = 0.5;
            }
            catalog.insert_image_with_graph(&image, &graph).unwrap();
            ids.push(id);
            paths.push(path);
        }
        if change_second {
            RgbaImage::from_pixel(1000, 500, Rgba([1, 2, 3, 255]))
                .save(&paths[1])
                .unwrap();
        }
        let server = LumenarkMcp::with_options(
            catalog,
            McpOptions {
                read_only,
                ..McpOptions::default()
            },
        )
        .unwrap();
        server.use_cpu_renderer();
        (dir, server, ids, paths)
    }

    fn string_ids(ids: &[ImageId]) -> Vec<String> {
        ids.iter().map(ToString::to_string).collect()
    }

    fn set_rating(
        server: &LumenarkMcp,
        id: ImageId,
        rating: u8,
    ) -> Result<Json<MutationResponse>, ErrorData> {
        server.library_set_rating(Parameters(SetRatingRequest {
            ids: vec![id.to_string()],
            rating,
        }))
    }

    fn expect_error<T>(result: Result<T, ErrorData>) -> ErrorData {
        match result {
            Err(error) => error,
            Ok(_) => panic!("operation must fail"),
        }
    }

    fn assert_in_order(detail: &str, fields: &[&str]) {
        let mut offset = 0;
        for field in fields {
            let Some(relative) = detail[offset..].find(field) else {
                panic!("{field:?} is missing or out of order in {detail}");
            };
            offset += relative + field.len();
        }
    }

    #[tokio::test]
    async fn search_filters_camera_metadata_and_validates_options() {
        let (catalog, ids) = test_catalog(&["a.jpg", "b.jpg", "c.jpg"]);
        for (id, camera) in [
            (
                ids[0],
                CameraInfo {
                    maker: Some("Canon".into()),
                    model: Some("EOS R5".into()),
                    lens: Some("RF 50mm f/1.2L".into()),
                },
            ),
            (
                ids[1],
                CameraInfo {
                    maker: Some("Nikon".into()),
                    model: Some("Z6".into()),
                    lens: None,
                },
            ),
        ] {
            let (image, _) = catalog.get_image(id).unwrap();
            catalog
                .update_file_info(
                    &image.path,
                    [image.width, image.height],
                    lumenark_catalog::FileCaptureTime {
                        captured_at: image.captured_at,
                        has_capture_time: image.has_capture_time,
                        details: image.capture_time_details.as_ref(),
                        file_hash: &image.file_hash,
                    },
                    Some(&camera),
                )
                .unwrap();
        }
        let server = LumenarkMcp::new(catalog).unwrap();
        server.use_cpu_renderer();

        let Json(response) = server
            .library_search(Parameters(SearchRequest {
                camera: Some("eos r5".into()),
                lens: Some("50MM".into()),
                thumbnails: 0.into(),
                ..SearchRequest::default()
            }))
            .await
            .unwrap();
        assert_eq!((response.total, response.thumbnail_limit), (1, 0));
        assert_eq!(response.thumbnails_returned, 0);
        assert_eq!(response.images.len(), 1);
        assert_eq!(response.images[0].id, ids[0].to_string());
        let camera = response.images[0].camera.as_ref().unwrap();
        assert_eq!(camera.maker.as_deref(), Some("Canon"));
        assert_eq!(camera.lens.as_deref(), Some("RF 50mm f/1.2L"));
        assert!(response.images[0].thumbnail.is_none());
        assert!(response.images[0].thumbnail_error.is_none());

        // A structured value overrides the query term and supports a multiword model.
        let Json(response) = server
            .library_search(Parameters(SearchRequest {
                query: Some("camera:Canon".into()),
                camera: Some("Nikon".into()),
                thumbnails: 0.into(),
                ..SearchRequest::default()
            }))
            .await
            .unwrap();
        assert_eq!(response.total, 1);
        assert_eq!(response.images[0].id, ids[1].to_string());

        let Json(detail) = server
            .library_get_image(Parameters(GetImageRequest {
                id: ids[1].to_string(),
            }))
            .unwrap();
        let camera = detail.camera.unwrap();
        assert_eq!(camera.maker.as_deref(), Some("Nikon"));
        assert_eq!(camera.lens, None);
        let Json(legacy) = server
            .library_get_image(Parameters(GetImageRequest {
                id: ids[2].to_string(),
            }))
            .unwrap();
        assert!(legacy.camera.is_none());

        let error = expect_error(
            server
                .library_search(Parameters(SearchRequest {
                    camera: Some("  ".into()),
                    thumbnails: 0.into(),
                    ..SearchRequest::default()
                }))
                .await,
        );
        assert_eq!(error.code, rmcp::model::ErrorCode::INVALID_PARAMS);
        let error = expect_error(
            server
                .library_search(Parameters(SearchRequest {
                    thumbnails: (MAX_SEARCH_THUMBNAILS + 1).into(),
                    ..SearchRequest::default()
                }))
                .await,
        );
        assert_eq!(error.code, rmcp::model::ErrorCode::INVALID_PARAMS);
    }

    #[tokio::test]
    async fn search_thumbnails_succeed_and_isolate_source_changes() {
        let (_dir, server, ids, paths) = real_server(true, true);
        let originals: Vec<Vec<u8>> = paths
            .iter()
            .map(|path| std::fs::read(path).unwrap())
            .collect();
        let Json(response) = server
            .library_search(Parameters(SearchRequest::default()))
            .await
            .unwrap();
        assert_eq!(response.total, 2);
        assert_eq!(response.thumbnail_limit, DEFAULT_SEARCH_THUMBNAILS as usize);
        assert_eq!(response.thumbnails_returned, 1);
        let good = response
            .images
            .iter()
            .find(|image| image.id == ids[0].to_string())
            .unwrap();
        let changed = response
            .images
            .iter()
            .find(|image| image.id == ids[1].to_string())
            .unwrap();
        let thumbnail = good.thumbnail.as_ref().unwrap();
        assert_eq!(thumbnail.mime_type, "image/jpeg");
        assert_eq!((thumbnail.width, thumbnail.height), (384, 192));
        assert!(good.thumbnail_error.is_none());
        assert!(good.camera.is_some());
        let bytes = STANDARD.decode(&thumbnail.data).unwrap();
        assert!(bytes.len() <= SEARCH_THUMBNAIL_BYTES);
        assert_eq!(STANDARD.encode(&bytes), thumbnail.data);
        assert_eq!(
            image::guess_format(&bytes).unwrap(),
            image::ImageFormat::Jpeg
        );
        assert!(changed.thumbnail.is_none());
        assert!(changed.camera.is_none());
        let error = changed.thumbnail_error.as_ref().unwrap();
        assert_eq!(error.kind, "source_changed");
        assert!(error.message.chars().count() <= 1024);

        {
            let state = server.lock_state().unwrap();
            assert!(state.catalog.list_audit(10).unwrap().is_empty());
            let (_, graph) = state.catalog.get_image(ids[0]).unwrap();
            assert_eq!(graph.base.light.exposure, 0.5);
        }
        for (path, original) in paths.iter().zip(originals) {
            assert_eq!(std::fs::read(path).unwrap(), original);
        }

        let Json(zero) = server
            .library_search(Parameters(SearchRequest {
                thumbnails: 0.into(),
                ..SearchRequest::default()
            }))
            .await
            .unwrap();
        assert_eq!((zero.thumbnail_limit, zero.thumbnails_returned), (0, 0));
        assert!(
            zero.images
                .iter()
                .all(|image| image.thumbnail.is_none() && image.thumbnail_error.is_none())
        );

        let Json(one) = server
            .library_search(Parameters(SearchRequest {
                thumbnails: 1.into(),
                ..SearchRequest::default()
            }))
            .await
            .unwrap();
        assert_eq!(one.thumbnail_limit, 1);
        assert!(
            one.images[0].thumbnail.is_some() || one.images[0].thumbnail_error.is_some(),
            "the first page item must be selected"
        );
        assert!(
            one.images[1].thumbnail.is_none() && one.images[1].thumbnail_error.is_none(),
            "the second page item must not be rendered"
        );
        assert_eq!(
            one.thumbnails_returned,
            usize::from(one.images[0].thumbnail.is_some())
        );
    }

    #[test]
    fn import_status_shows_progress_and_changes_nothing() {
        use lumenark_services::{ImportOptions, ImportProgress, ImportSource};

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.lumcat");
        let catalog = lumenark_catalog::Catalog::create(&path).unwrap();
        let source = dir.path().join("card");
        std::fs::create_dir(&source).unwrap();
        std::fs::write(source.join("damaged.png"), "").unwrap();
        let options = ImportOptions {
            source: ImportSource::Folder(source.clone()),
            include_subfolders: true,
            selection: None,
            destination: None,
            folder: None,
            new_folder: None,
            recreate_folders: false,
            template: Default::default(),
            combines_pairs: true,
            adjustments: None,
            keywords: Vec::new(),
            duplicates: Default::default(),
            comparison: Default::default(),
        };
        let store = ImportJobStore::next_to(&path);
        let first = store.create(&options).unwrap().id;
        let run = store.start(&catalog, first).unwrap();
        run.run(&ImportProgress::default()).unwrap();
        let second = store.create(&options).unwrap().id;
        let _running = store.start(&catalog, second).unwrap();

        drop(catalog);

        let options = McpOptions {
            read_only: true,
            ..Default::default()
        };
        let server = LumenarkMcp::open(&path, options).unwrap();
        let status = |id: Option<String>, limit| {
            server.import_status(Parameters(ImportStatusRequest { id, limit }))
        };
        let Json(all) = status(None, None).unwrap();
        let states: Vec<_> = all.imports.iter().map(|job| job.state.as_str()).collect();
        assert_eq!(states, ["running", "completed"]);
        assert_eq!(all.imports[0].total_files, None);
        assert_eq!(all.imports[1].source, source.display().to_string());
        assert!(all.imports[1].failed_files.is_none());
        assert_eq!(status(None, Some(1)).unwrap().0.imports.len(), 1);

        let Json(one) = status(Some(first.to_string()), None).unwrap();
        let job = &one.imports[0];
        assert_eq!((job.done_files, job.total_files), (1, Some(1)));
        assert_eq!((job.added, job.failed), (0, 1));
        let failed = job.failed_files.as_ref().unwrap();
        assert!(failed[0].path.ends_with("damaged.png"));

        for (id, limit) in [
            (Some("x".to_string()), None),
            (Some(uuid::Uuid::new_v4().to_string()), None),
            (None, Some(0)),
            (None, Some(51)),
        ] {
            assert!(status(id, limit).is_err());
        }
    }

    #[tokio::test]
    async fn search_render_releases_state_and_shares_one_permit() {
        let (_dir, mut server, _ids, _paths) = real_server(false, false);
        let (events, mut received) = tokio::sync::mpsc::unbounded_channel();
        server.render_waiting = Some(Arc::new(events));
        let server = Arc::new(server);
        let permit = server.render_permit.clone().acquire_owned().await.unwrap();
        let search_server = Arc::clone(&server);
        let task = tokio::spawn(async move {
            search_server
                .library_search(Parameters(SearchRequest {
                    limit: Some(1),
                    ..SearchRequest::default()
                }))
                .await
        });
        tokio::time::timeout(std::time::Duration::from_secs(5), received.recv())
            .await
            .unwrap()
            .unwrap();
        assert!(server.lock_state().is_ok());
        assert!(!task.is_finished());

        drop(permit);
        let Json(response) = tokio::time::timeout(std::time::Duration::from_secs(10), task)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert_eq!(response.images.len(), 1);
        assert_eq!(response.thumbnails_returned, 1);
    }

    #[test]
    fn adjustment_patch_preserves_unspecified_values() {
        let mut current = Adjustments::default();
        current.light.exposure = 1.0;
        current.light.contrast = 20.0;
        let merged =
            merge_adjustments(&current, &serde_json::json!({"light": {"exposure": 2.0}})).unwrap();
        assert_eq!(merged.light.exposure, 2.0);
        assert_eq!(merged.light.contrast, 20.0);
    }

    #[test]
    fn adjustment_json_rejects_unknown_keys() {
        let current = Adjustments::default();
        let result = merge_adjustments(&current, &serde_json::json!({"light": {"contrst": 15.0}}));
        assert!(result.is_err());
        let mut full = serde_json::to_value(Adjustments::default()).unwrap();
        full["light"]
            .as_object_mut()
            .unwrap()
            .insert("contrst".into(), serde_json::json!(15.0));
        assert!(parse_adjustments(full).is_err());
    }

    #[test]
    fn strict_headless_preset_loading_rejects_nested_unknown_fields() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("presets.json");
        let mut source = EditGraph::new(ImageId::new());
        source.base.light.exposure = 1.0;
        let preset = DevelopPreset::from_graph("Portrait".into(), &source).unwrap();
        let mut value = serde_json::to_value(vec![preset]).unwrap();
        value[0]["adjustments"]["light"]
            .as_object_mut()
            .unwrap()
            .insert("contrst".into(), serde_json::json!(10.0));
        std::fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
        let catalog = lumenark_catalog::Catalog::in_memory().unwrap();
        let result = LumenarkMcp::with_options(
            catalog,
            McpOptions {
                develop_presets_path: Some(path),
                ..McpOptions::default()
            },
        );
        assert!(result.is_err());
    }

    #[test]
    fn recursive_layer_count_includes_groups() {
        let group = Layer::group("group", vec![Layer::exposure(1.0)]);
        assert_eq!(count_layers(&[group, Layer::exposure(0.5)]), 3);
    }

    #[test]
    fn library_writes_update_memory_and_audit() {
        let (server, ids) = test_server(&["a.jpg", "b.jpg"]);
        let targets = string_ids(&ids[..1]);
        let Json(rating) = server
            .library_set_rating(Parameters(SetRatingRequest {
                ids: targets.clone(),
                rating: 4,
            }))
            .unwrap();
        assert_eq!(rating.affected, 1);
        server
            .library_set_label(Parameters(SetLabelRequest {
                ids: targets.clone(),
                label: "green".into(),
            }))
            .unwrap();
        server
            .library_flag(Parameters(FlagRequest {
                ids: targets.clone(),
                flag: "pick".into(),
            }))
            .unwrap();
        let Json(tags) = server
            .library_add_tags(Parameters(AddTagsRequest {
                ids: targets.clone(),
                tags: vec!["Places/Paris".into()],
            }))
            .unwrap();
        assert_eq!(tags.results[0].error, None);

        let Json(detail) = server
            .library_get_image(Parameters(GetImageRequest {
                id: targets[0].clone(),
            }))
            .unwrap();
        assert_eq!(detail.rating, 4);
        assert_eq!(detail.label.as_deref(), Some("green"));
        assert_eq!(detail.flag, "pick");
        assert!(detail.keywords.iter().any(|keyword| keyword == "Paris"));
        let Json(keywords) = server.library_list_keywords().unwrap();
        assert!(
            keywords
                .keywords
                .iter()
                .any(|keyword| keyword.name == "Places")
        );

        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        assert_eq!(audit.entries.len(), 4);
        assert!(audit.entries.iter().all(|entry| entry.outcome == "success"));
        assert_eq!(audit.entries[0].tool, "library_add_tags");
        assert_eq!(audit.entries[0].target_ids, targets);
        assert!(
            audit.entries[0]
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains("Places/Paris"))
        );
        assert!(
            audit.entries[1]
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains("flag=pick"))
        );
        assert!(
            audit.entries[2]
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains("label=green"))
        );
        assert!(
            audit.entries[3]
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains("rating=4"))
        );
    }

    #[test]
    fn read_only_rejects_write_and_settings_cannot_loosen_it() {
        let catalog = lumenark_catalog::Catalog::in_memory().unwrap();
        let image = ImageRef::new(
            "/photos/a.jpg".into(),
            60,
            40,
            ImageFormat::Jpeg,
            String::new(),
        );
        let id = image.id;
        catalog.insert_image(&image).unwrap();
        let server = LumenarkMcp::with_options(
            catalog,
            McpOptions {
                read_only: true,
                ..McpOptions::default()
            },
        )
        .unwrap();
        let target = id.to_string();
        let result = server.library_set_rating(Parameters(SetRatingRequest {
            ids: vec![target.clone()],
            rating: 5,
        }));
        assert!(result.is_err());
        let Json(detail) = server
            .library_get_image(Parameters(GetImageRequest { id: target.clone() }))
            .unwrap();
        assert_eq!(detail.rating, 0);
        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: None }))
            .unwrap();
        assert_eq!(audit.entries[0].outcome, "rejected");

        let result = server.settings_set(Parameters(SettingsSetRequest {
            key: "read_only".into(),
            value: Value::Bool(false),
        }));
        assert!(result.is_err());
        let result = server.settings_set(Parameters(SettingsSetRequest {
            key: "audit_limit".into(),
            value: serde_json::json!(42),
        }));
        assert!(result.is_err());
        let Json(info) = server
            .settings_get(Parameters(SettingsGetRequest {
                key: "read_only".into(),
            }))
            .unwrap();
        assert_eq!(info.value, Value::Bool(true));
        assert_eq!(info.source, "startup-override");
        assert!(!info.persisted);
    }

    #[test]
    fn settings_provenance_distinguishes_default_file_and_cli_values() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let (server, _) = test_server_with_options(
            &[],
            McpOptions {
                settings_path: Some(path.clone()),
                ..McpOptions::default()
            },
        );
        let Json(info) = server
            .settings_get(Parameters(SettingsGetRequest {
                key: "audit_limit".into(),
            }))
            .unwrap();
        assert_eq!(info.source, "default");
        assert!(!info.persisted);
        drop(server);

        std::fs::write(&path, "{\"read_only\":true}").unwrap();
        let (server, _) = test_server_with_options(
            &[],
            McpOptions {
                settings_path: Some(path.clone()),
                ..McpOptions::default()
            },
        );
        let Json(info) = server
            .settings_get(Parameters(SettingsGetRequest {
                key: "read_only".into(),
            }))
            .unwrap();
        assert_eq!(info.source, "file");
        assert!(info.persisted);
        let Json(info) = server
            .settings_get(Parameters(SettingsGetRequest {
                key: "audit_limit".into(),
            }))
            .unwrap();
        assert_eq!(info.source, "default");
        assert!(!info.persisted);
        drop(server);

        let (server, _) = test_server_with_options(
            &[],
            McpOptions {
                settings_path: Some(path),
                read_only: true,
                ..McpOptions::default()
            },
        );
        let Json(info) = server
            .settings_get(Parameters(SettingsGetRequest {
                key: "read_only".into(),
            }))
            .unwrap();
        assert_eq!(info.source, "startup-override");
        assert!(!info.persisted);
    }

    #[test]
    fn session_read_only_does_not_persist_or_cap_audit_visibility() {
        let dir = tempfile::tempdir().unwrap();
        let settings_path = dir.path().join("settings.json");
        let original = "{\"read_only\":false,\"audit_limit\":7}\n";
        std::fs::write(&settings_path, original).unwrap();
        let (server, ids) = test_server_with_options(
            &["a.jpg"],
            McpOptions {
                settings_path: Some(settings_path.clone()),
                ..McpOptions::default()
            },
        );
        let target = ids[0].to_string();
        let Json(info) = server
            .settings_set(Parameters(SettingsSetRequest {
                key: "read_only".into(),
                value: Value::Bool(true),
            }))
            .unwrap();
        assert_eq!(info.source, "session");
        assert!(!info.persisted);
        assert_eq!(std::fs::read_to_string(&settings_path).unwrap(), original);

        for _ in 0..8 {
            assert!(
                server
                    .library_flag(Parameters(FlagRequest {
                        ids: vec![target.clone()],
                        flag: "pick".into(),
                    }))
                    .is_err()
            );
        }
        assert!(
            server
                .settings_set(Parameters(SettingsSetRequest {
                    key: "read_only".into(),
                    value: Value::Bool(false),
                }))
                .is_err()
        );
        let Json(default_page) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: None }))
            .unwrap();
        assert_eq!(default_page.entries.len(), 7);
        let Json(requested_page) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(20) }))
            .unwrap();
        assert_eq!(requested_page.entries.len(), 10);
        assert!(
            requested_page
                .entries
                .iter()
                .any(|entry| entry.tool == "settings_set"
                    && entry.target_ids == ["setting:read_only"]
                    && entry.detail.as_deref().is_some_and(|detail| {
                        detail.contains("session only") && detail.contains("false -> true")
                    }))
        );
    }

    #[test]
    fn repeated_session_read_only_noop_audit_failure_is_clean() {
        let (server, _) = test_server(&[]);
        let request = || {
            Parameters(SettingsSetRequest {
                key: "read_only".into(),
                value: Value::Bool(true),
            })
        };
        server.settings_set(request()).unwrap();
        server.lock_state().unwrap().fail_audit_finishes = true;

        let error = expect_error(server.settings_set(request()));
        assert!(error.message.contains("without a catalog mutation"));
        assert!(!error.message.contains("operation committed"));
        let data = error.data.as_ref().unwrap();
        assert_eq!(data["commit_status"], serde_json::json!("clean"));
        assert_eq!(data["result"]["value"], Value::Bool(true));
        assert_eq!(data["result"]["source"], serde_json::json!("session"));
        assert_eq!(server.lock_state().unwrap().pending_audits.len(), 1);

        server.lock_state().unwrap().fail_audit_finishes = false;
        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        assert_eq!(audit.entries.len(), 2);
        assert_eq!(audit.entries[0].tool, "settings_set");
        assert_eq!(audit.entries[0].outcome, "success");
        assert!(
            audit.entries[0]
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains("true -> true"))
        );
    }

    #[test]
    fn read_only_change_cannot_overtake_a_paused_write() {
        use std::sync::{Arc, Barrier, mpsc};
        use std::time::Duration;

        let (mut server, ids) = test_server(&["a.jpg"]);
        let write_started = Arc::new(Barrier::new(2));
        let write_release = Arc::new(Barrier::new(2));
        server.write_started = Some(write_started.clone());
        server.write_release = Some(write_release.clone());
        let server = Arc::new(server);
        let target = ids[0].to_string();

        let writer_server = server.clone();
        let writer_target = target.clone();
        let writer = std::thread::spawn(move || {
            writer_server.library_set_rating(Parameters(SetRatingRequest {
                ids: vec![writer_target],
                rating: 5,
            }))
        });
        write_started.wait();

        let settings_started = Arc::new(Barrier::new(2));
        let (settings_tx, settings_rx) = mpsc::channel();
        let settings_server = server.clone();
        let thread_started = settings_started.clone();
        std::thread::spawn(move || {
            thread_started.wait();
            let result = settings_server.settings_set(Parameters(SettingsSetRequest {
                key: "read_only".into(),
                value: Value::Bool(true),
            }));
            settings_tx.send(result).unwrap();
        });
        settings_started.wait();
        assert!(matches!(
            settings_rx.recv_timeout(Duration::from_millis(150)),
            Err(mpsc::RecvTimeoutError::Timeout)
        ));

        write_release.wait();
        writer.join().unwrap().unwrap();
        let Json(info) = settings_rx
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
            .unwrap();
        assert_eq!(info.source, "session");
        assert!(
            server
                .library_flag(Parameters(FlagRequest {
                    ids: vec![target.clone()],
                    flag: "pick".into(),
                }))
                .is_err()
        );
        let Json(detail) = server
            .library_get_image(Parameters(GetImageRequest { id: target }))
            .unwrap();
        assert_eq!(detail.rating, 5);
        assert_eq!(detail.flag, "none");
    }

    #[test]
    fn restart_marks_interrupted_audit_outcome_unknown() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("restart.lumcat");
        {
            let catalog = lumenark_catalog::Catalog::create(&path).unwrap();
            catalog
                .begin_audit(lumenark_catalog::AuditRecord {
                    transport: "stdio",
                    actor: "local",
                    tool: "library_set_rating",
                    target_ids: &[],
                    detail: Some("rating=5"),
                })
                .unwrap();
        }

        let server = LumenarkMcp::open(&path, McpOptions::default()).unwrap();
        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        assert_eq!(audit.entries.len(), 1);
        assert_eq!(audit.entries[0].outcome, "unknown");
        assert!(
            audit.entries[0]
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains("may have committed"))
        );
        drop(server);

        let server = LumenarkMcp::open(&path, McpOptions::default()).unwrap();
        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        assert_eq!(audit.entries.len(), 1);
        assert_eq!(audit.entries[0].outcome, "unknown");
    }

    #[test]
    fn committed_write_reports_and_retries_audit_finalization_failure() {
        let (server, ids) = test_server(&["a.jpg"]);
        server.lock_state().unwrap().fail_audit_finishes = true;
        let error = match server.library_set_rating(Parameters(SetRatingRequest {
            ids: vec![ids[0].to_string()],
            rating: 5,
        })) {
            Err(error) => error,
            Ok(_) => panic!("injected audit failure must be returned"),
        };
        assert!(error.message.contains("operation committed"));
        assert!(error.message.contains("do not retry"));

        {
            let mut state = server.lock_state().unwrap();
            assert_eq!(state.pending_audits.len(), 1);
            state.fail_audit_finishes = false;
        }
        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        assert_eq!(audit.entries.len(), 1);
        assert_eq!(audit.entries[0].outcome, "success");
        assert!(
            audit.entries[0]
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains("rating=5"))
        );
        assert!(server.lock_state().unwrap().pending_audits.is_empty());
        let Json(detail) = server
            .library_get_image(Parameters(GetImageRequest {
                id: ids[0].to_string(),
            }))
            .unwrap();
        assert_eq!(detail.rating, 5);
    }

    #[test]
    fn persisted_audit_outcome_recovers_from_ambiguous_finish_error() {
        let (server, ids) = test_server(&["a.jpg"]);
        server.lock_state().unwrap().fail_audit_after_finish = true;
        let error = expect_error(set_rating(&server, ids[0], 5));
        assert!(error.message.contains("audit finalization failed"));
        assert!(error.message.contains("after the outcome was persisted"));
        assert_eq!(
            error.data.as_ref().unwrap()["commit_status"],
            serde_json::json!("committed")
        );
        {
            let state = server.lock_state().unwrap();
            assert_eq!(state.pending_audits.len(), 1);
            let pending = &state.pending_audits[0];
            let persisted = state.catalog.get_audit(pending.id).unwrap().unwrap();
            assert_eq!(persisted.outcome, AuditOutcome::Success);
            assert!(persisted.finished_at.is_some());
            assert_eq!(persisted.detail, pending.detail);
        }

        // Keep the post-finish fault enabled. Reconciliation must recognize the
        // exact persisted row instead of calling the single-use finish again.
        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        assert_eq!(audit.entries.len(), 1);
        assert_eq!(audit.entries[0].outcome, "success");
        assert!(server.lock_state().unwrap().pending_audits.is_empty());
        let Json(detail) = server
            .library_get_image(Parameters(GetImageRequest {
                id: ids[0].to_string(),
            }))
            .unwrap();
        assert_eq!(detail.rating, 5);
    }

    #[test]
    fn mismatched_finished_audit_outcome_remains_blocked() {
        let (server, ids) = test_server(&["a.jpg"]);
        server.lock_state().unwrap().fail_audit_finishes = true;
        assert!(set_rating(&server, ids[0], 5).is_err());
        {
            let mut state = server.lock_state().unwrap();
            state.fail_audit_finishes = false;
            let pending = state.pending_audits[0].clone();
            state
                .catalog
                .finish_audit(pending.id, AuditOutcome::Error, Some("different outcome"))
                .unwrap();
        }

        let error =
            expect_error(server.mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) })));
        assert!(error.message.contains("still failing"));
        assert!(error.message.contains("already finished"));
        assert_eq!(server.lock_state().unwrap().pending_audits.len(), 1);
    }

    #[test]
    fn rejected_write_reports_and_retries_audit_finalization_failure() {
        let (server, ids) = test_server(&["a.jpg"]);
        server.lock_state().unwrap().fail_audit_finishes = true;
        let error = match server.library_set_rating(Parameters(SetRatingRequest {
            ids: vec![ids[0].to_string()],
            rating: 6,
        })) {
            Err(error) => error,
            Ok(_) => panic!("invalid rating must be rejected"),
        };
        assert!(error.message.contains("operation failed"));
        assert!(error.message.contains("audit finalization"));

        {
            let mut state = server.lock_state().unwrap();
            assert_eq!(state.pending_audits.len(), 1);
            state.fail_audit_finishes = false;
        }
        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        assert_eq!(audit.entries.len(), 1);
        assert_eq!(audit.entries[0].outcome, "rejected");
        let Json(detail) = server
            .library_get_image(Parameters(GetImageRequest {
                id: ids[0].to_string(),
            }))
            .unwrap();
        assert_eq!(detail.rating, 0);
    }

    #[test]
    fn read_only_audit_failure_reports_clean_and_eventually_rejected() {
        let (server, ids) = test_server_with_options(
            &["a.jpg"],
            McpOptions {
                read_only: true,
                ..McpOptions::default()
            },
        );
        server.lock_state().unwrap().fail_audit_finishes = true;
        let error = expect_error(set_rating(&server, ids[0], 5));
        assert!(error.message.contains("write was rejected"));
        assert!(error.message.contains("no mutation occurred"));
        assert!(error.message.contains("audit finalization failed"));
        let data = error.data.as_ref().unwrap();
        assert_eq!(data["commit_status"], serde_json::json!("clean"));
        assert!(
            data["original_error"]
                .as_str()
                .is_some_and(|message| message.contains("read-only"))
        );
        assert_eq!(server.lock_state().unwrap().pending_audits.len(), 1);

        server.lock_state().unwrap().fail_audit_finishes = false;
        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        assert_eq!(audit.entries.len(), 1);
        assert_eq!(audit.entries[0].outcome, "rejected");
        assert!(server.lock_state().unwrap().pending_audits.is_empty());
        let Json(detail) = server
            .library_get_image(Parameters(GetImageRequest {
                id: ids[0].to_string(),
            }))
            .unwrap();
        assert_eq!(detail.rating, 0);
    }

    #[test]
    fn definite_post_commit_error_does_not_advise_retry() {
        let (server, ids) = test_server(&["a.jpg"]);
        server.lock_state().unwrap().post_commit_failure = Some(PostCommitFailure::Committed);
        let error = expect_error(set_rating(&server, ids[0], 5));
        assert!(error.message.contains("operation committed"));
        assert!(error.message.contains("do not retry"));
        assert_eq!(
            error.data.as_ref().unwrap()["commit_status"],
            serde_json::json!("committed")
        );
        let Json(detail) = server
            .library_get_image(Parameters(GetImageRequest {
                id: ids[0].to_string(),
            }))
            .unwrap();
        assert_eq!(detail.rating, 5);
        assert!(set_rating(&server, ids[0], 4).is_ok());
        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        assert!(audit.entries.iter().any(|entry| {
            entry
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains("commit_status=committed"))
        }));
    }

    #[test]
    fn uncertain_post_commit_error_reloads_or_poisons_state() {
        let (server, ids) = test_server(&["a.jpg"]);
        server.lock_state().unwrap().post_commit_failure = Some(PostCommitFailure::Unknown);
        let error = expect_error(set_rating(&server, ids[0], 5));
        assert!(error.message.contains("outcome is unknown"));
        assert!(error.message.contains("library was reloaded"));
        let Json(detail) = server
            .library_get_image(Parameters(GetImageRequest {
                id: ids[0].to_string(),
            }))
            .unwrap();
        assert_eq!(detail.rating, 5);

        {
            let mut state = server.lock_state().unwrap();
            state.post_commit_failure = Some(PostCommitFailure::Unknown);
            state.fail_library_reload = true;
        }
        let error = expect_error(set_rating(&server, ids[0], 4));
        assert!(error.message.contains("reconciliation failed"));
        assert!(error.message.contains("restart"));
        assert!(server.lock_state().is_err());
        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        assert_eq!(audit.entries.len(), 2);
    }

    #[test]
    fn all_failed_batch_preserves_results_when_audit_finalization_fails() {
        let (server, ids) = test_server(&["a.jpg"]);
        server.lock_state().unwrap().fail_audit_finishes = true;
        let error = expect_error(server.library_add_tags(Parameters(AddTagsRequest {
            ids: vec![ids[0].to_string()],
            tags: vec!["/".into(), "/".into()],
        })));
        assert!(error.message.contains("without a catalog mutation"));
        let data = error.data.as_ref().unwrap();
        assert_eq!(data["commit_status"], serde_json::json!("clean"));
        assert_eq!(data["result"]["results"].as_array().unwrap().len(), 2);
        assert!(
            data["result"]["results"]
                .as_array()
                .unwrap()
                .iter()
                .all(|result| result["error"].is_string())
        );
        server.lock_state().unwrap().fail_audit_finishes = false;
        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        assert_eq!(audit.entries.len(), 1);
        assert_eq!(audit.entries[0].outcome, "error");
        let Json(keywords) = server.library_list_keywords().unwrap();
        assert!(keywords.keywords.is_empty());
    }

    #[test]
    fn deferred_batch_errors_preserve_results_status_and_audit() {
        for (failure, expected_status) in [
            (PostCommitFailure::Committed, "committed"),
            (PostCommitFailure::Unknown, "unknown"),
        ] {
            for fail_audit in [false, true] {
                let (server, ids) = test_server(&["a.jpg"]);
                {
                    let mut state = server.lock_state().unwrap();
                    state.post_commit_failure_on_call = Some((2, failure));
                    state.fail_audit_finishes = fail_audit;
                }
                let error = expect_error(server.library_add_tags(Parameters(AddTagsRequest {
                    ids: vec![ids[0].to_string()],
                    tags: vec!["first".into(), "second".into()],
                })));
                assert!(error.message.contains("deferred"));
                assert!(error.message.contains("Item results are included"));
                assert_eq!(
                    error.message.contains("audit finalization also failed"),
                    fail_audit
                );
                let data = error.data.as_ref().unwrap();
                assert_eq!(data["commit_status"], serde_json::json!(expected_status));
                let results = data["result"]["results"].as_array().unwrap();
                assert_eq!(results.len(), 2);
                assert!(results[0]["error"].is_null());
                assert!(results[0]["keyword_id"].is_i64());
                assert!(results[1]["error"].is_string());
                assert!(results[1]["keyword_id"].is_null());
                assert_eq!(
                    server.lock_state().unwrap().pending_audits.len(),
                    usize::from(fail_audit)
                );

                server.lock_state().unwrap().fail_audit_finishes = false;
                let Json(audit) = server
                    .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
                    .unwrap();
                assert_eq!(audit.entries.len(), 1);
                assert_eq!(audit.entries[0].outcome, "partial");
                let detail = audit.entries[0].detail.as_deref().unwrap();
                assert!(detail.contains(&format!("commit_status={expected_status}")));
                assert!(detail.contains("deferred_error=injected"));
                assert!(server.lock_state().unwrap().pending_audits.is_empty());

                // The injected failure happens after the service call. Especially for
                // an unknown outcome, verify the reloaded catalog instead of trusting
                // the per-item error to describe whether the second tag was written.
                let Json(detail) = server
                    .library_get_image(Parameters(GetImageRequest {
                        id: ids[0].to_string(),
                    }))
                    .unwrap();
                assert!(detail.keywords.iter().any(|keyword| keyword == "first"));
                assert!(detail.keywords.iter().any(|keyword| keyword == "second"));
            }
        }
    }

    #[test]
    fn ordinary_audit_detail_preserves_counts_and_ids_before_oversized_tags() {
        let (server, ids) = test_server(&["a.jpg"]);
        let Json(response) = server
            .library_add_tags(Parameters(AddTagsRequest {
                ids: vec![ids[0].to_string()],
                tags: vec!["x".repeat(5_000)],
            }))
            .unwrap();
        assert!(response.results[0].keyword_id.is_some());

        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        let detail = audit.entries[0].detail.as_deref().unwrap();
        assert_in_order(
            detail,
            &[
                "requested=1 images",
                "failed=0 tags",
                "created_count=1",
                "created_keyword_ids=[",
                "tags=",
            ],
        );
        assert!(detail.contains('…'), "{detail}");
        assert!(!detail.contains(&"x".repeat(513)));
        assert!(detail.chars().count() <= 4_096);
    }

    #[test]
    fn deferred_error_survives_oversized_operation_detail() {
        let (server, ids) = test_server(&["a.jpg"]);
        server.lock_state().unwrap().post_commit_failure_on_call =
            Some((2, PostCommitFailure::Committed));
        let error = expect_error(server.library_add_tags(Parameters(AddTagsRequest {
            ids: vec![ids[0].to_string()],
            tags: vec!["x".repeat(5_000), "second".into()],
        })));
        assert_eq!(
            error.data.as_ref().unwrap()["commit_status"],
            serde_json::json!("committed")
        );

        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        let detail = audit.entries[0].detail.as_deref().unwrap();
        assert!(
            detail.starts_with(
                "commit_status=committed; deferred_error=injected definite post-commit failure"
            ),
            "{detail}"
        );
        assert_in_order(
            detail,
            &[
                "commit_status=committed",
                "deferred_error=injected",
                "requested=1 images",
                "failed=1 tags",
                "created_count=1",
                "created_keyword_ids=[",
                "tags=",
            ],
        );
        assert!(detail.contains('…'), "{detail}");
        assert!(!detail.contains(&"x".repeat(513)));
        assert!(detail.chars().count() <= 4_096);
    }

    #[test]
    fn deferred_error_survives_reconciliation_failure_in_audit() {
        let (server, ids) = test_server(&["a.jpg"]);
        {
            let mut state = server.lock_state().unwrap();
            state.post_commit_failure_on_call = Some((1, PostCommitFailure::Unknown));
            state.fail_library_reload = true;
        }
        let error = expect_error(server.library_add_tags(Parameters(AddTagsRequest {
            ids: vec![ids[0].to_string()],
            tags: vec!["x".repeat(5_000)],
        })));
        assert!(error.message.contains("reconciliation"));
        assert!(server.lock_state().is_err());

        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        assert_eq!(audit.entries[0].outcome, "error");
        let detail = audit.entries[0].detail.as_deref().unwrap();
        assert!(
            detail.starts_with(
                "commit_status=unknown; deferred_error=injected uncertain post-commit failure"
            ),
            "{detail}"
        );
        assert_in_order(
            detail,
            &[
                "commit_status=unknown",
                "deferred_error=injected",
                "reconciliation failed: injected library reconciliation failure",
                "requested=1 images",
                "failed=1 tags",
                "created_count=0",
                "created_keyword_ids=[]",
                "tags=",
            ],
        );
        assert!(detail.contains('…'), "{detail}");
        assert!(!detail.contains(&"x".repeat(513)));
        assert!(detail.chars().count() <= 4_096);
    }

    #[test]
    fn audit_metadata_is_bounded_and_duplicate_ids_are_rejected() {
        let (server, ids) = test_server(&["a.jpg"]);
        let oversized = vec!["x".repeat(10_000); 201];
        assert!(
            server
                .library_set_rating(Parameters(SetRatingRequest {
                    ids: oversized,
                    rating: 4,
                }))
                .is_err()
        );
        let target = ids[0].to_string();
        assert!(
            server
                .library_set_rating(Parameters(SetRatingRequest {
                    ids: vec![target.clone(), target.clone()],
                    rating: 4,
                }))
                .is_err()
        );
        assert!(
            server
                .library_set_label(Parameters(SetLabelRequest {
                    ids: vec![target.clone()],
                    label: String::new(),
                }))
                .is_err()
        );
        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        assert_eq!(audit.entries.len(), 3);
        let bounded = audit
            .entries
            .iter()
            .find(|entry| entry.target_ids.len() == 200)
            .unwrap();
        assert!(bounded.target_ids.iter().all(|id| id.len() == 128));
        assert!(
            bounded
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains("audit targets bounded"))
        );
        assert!(bounded.detail.as_ref().unwrap().chars().count() <= 4_096);
        let Json(detail) = server
            .library_get_image(Parameters(GetImageRequest { id: target }))
            .unwrap();
        assert_eq!(detail.rating, 0);
        assert_eq!(detail.label, None);
    }

    #[test]
    fn preset_audit_counts_survive_an_oversized_preset_name() {
        let dir = tempfile::tempdir().unwrap();
        let preset_path = dir.path().join("presets.json");
        let catalog = lumenark_catalog::Catalog::in_memory().unwrap();
        let image = ImageRef::new(
            "/photos/a.jpg".into(),
            60,
            40,
            ImageFormat::Jpeg,
            String::new(),
        );
        let id = image.id;
        catalog.insert_image(&image).unwrap();
        let mut source = EditGraph::new(ImageId::new());
        source.base.light.exposure = 1.5;
        let preset_name = "P".repeat(5_000);
        let mut store = PresetStore::load(preset_path.clone());
        store.upsert(DevelopPreset::from_graph(preset_name.clone(), &source).unwrap());
        store.save().unwrap();
        let server = LumenarkMcp::with_options(
            catalog,
            McpOptions {
                develop_presets_path: Some(preset_path),
                ..McpOptions::default()
            },
        )
        .unwrap();

        let Json(applied) = server
            .develop_apply_preset(Parameters(ApplyPresetRequest {
                ids: vec![id.to_string()],
                preset: preset_name,
            }))
            .unwrap();
        assert!(applied.results[0].changed);
        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        let detail = audit.entries[0].detail.as_deref().unwrap();
        assert_in_order(
            detail,
            &["requested=1 images", "changed=1", "failed=0", "preset="],
        );
        assert!(detail.contains('…'), "{detail}");
        assert!(!detail.contains(&"P".repeat(513)));
        assert!(detail.chars().count() <= 4_096);
    }

    #[test]
    fn develop_presets_and_layers_use_history() {
        let dir = tempfile::tempdir().unwrap();
        let preset_path = dir.path().join("presets.json");
        let catalog = lumenark_catalog::Catalog::in_memory().unwrap();
        let image = ImageRef::new(
            "/photos/a.jpg".into(),
            60,
            40,
            ImageFormat::Jpeg,
            String::new(),
        );
        let id = image.id;
        catalog.insert_image(&image).unwrap();
        let mut source = EditGraph::new(ImageId::new());
        source.base.light.exposure = 1.5;
        let mut store = PresetStore::load(preset_path.clone());
        store.upsert(DevelopPreset::from_graph("Portrait".into(), &source).unwrap());
        store.save().unwrap();
        let server = LumenarkMcp::with_options(
            catalog,
            McpOptions {
                develop_presets_path: Some(preset_path),
                ..McpOptions::default()
            },
        )
        .unwrap();
        let target = id.to_string();
        let Json(applied) = server
            .develop_apply_preset(Parameters(ApplyPresetRequest {
                ids: vec![target.clone()],
                preset: "Portrait".into(),
            }))
            .unwrap();
        assert!(applied.results[0].changed);
        let Json(graph) = server
            .develop_get_edit_graph(Parameters(GetImageRequest { id: target.clone() }))
            .unwrap();
        assert_eq!(
            graph.graph["base"]["light"]["exposure"],
            serde_json::json!(1.5)
        );

        let adjustments = serde_json::to_value(Adjustments::with_exposure(0.5)).unwrap();
        let Json(created) = server
            .develop_create_layer(Parameters(CreateLayerRequest {
                id: target.clone(),
                name: "Local contrast".into(),
                adjustments: Some(adjustments),
                mask: None,
                enabled: None,
                opacity: Some(0.8),
                blend_mode: None,
            }))
            .unwrap();
        assert!(created.changed);
        let Json(changed) = server
            .develop_set_layer_param(Parameters(SetLayerParamRequest {
                id: target.clone(),
                layer_id: created.layer_id.clone(),
                parameter: "adjustments".into(),
                value: serde_json::json!({"light": {"contrast": 15.0}}),
            }))
            .unwrap();
        assert!(changed.changed);
        let Json(graph) = server
            .develop_get_edit_graph(Parameters(GetImageRequest { id: target.clone() }))
            .unwrap();
        assert!((graph.graph["layers"][0]["opacity"].as_f64().unwrap() - 0.8).abs() < 0.0001);
        assert_eq!(
            graph.graph["layers"][0]["layer_type"]["light"]["contrast"],
            serde_json::json!(15.0)
        );
        let state = server.lock_state().unwrap();
        let (_, graph) = state.catalog.get_image(id).unwrap();
        assert_eq!(state.catalog.list_history(id).unwrap().len(), 4);
        assert_eq!(graph.layers.len(), 1);
        drop(state);

        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        assert_eq!(audit.entries.len(), 3);
        assert!(audit.entries.iter().any(|entry| {
            entry.tool == "develop_apply_preset"
                && entry.detail.as_deref().is_some_and(|detail| {
                    detail.contains("Portrait")
                        && detail.contains("requested=1")
                        && detail.contains("changed=1")
                })
        }));
        assert!(audit.entries.iter().any(|entry| {
            entry.tool == "develop_create_layer"
                && entry.detail.as_deref().is_some_and(|detail| {
                    detail.contains(&created.layer_id) && detail.contains("Local contrast")
                })
        }));
        assert!(audit.entries.iter().any(|entry| {
            entry.tool == "develop_set_layer_param"
                && entry.detail.as_deref().is_some_and(|detail| {
                    detail.contains("parameter=adjustments") && detail.contains("contrast")
                })
        }));
    }

    #[test]
    fn identical_preset_audit_failure_reports_clean_not_committed() {
        let dir = tempfile::tempdir().unwrap();
        let preset_path = dir.path().join("presets.json");
        let catalog = lumenark_catalog::Catalog::in_memory().unwrap();
        let image = ImageRef::new(
            "/photos/a.jpg".into(),
            60,
            40,
            ImageFormat::Jpeg,
            String::new(),
        );
        let id = image.id;
        catalog.insert_image(&image).unwrap();
        let mut source = EditGraph::new(ImageId::new());
        source.base.light.exposure = 1.5;
        let mut store = PresetStore::load(preset_path.clone());
        store.upsert(DevelopPreset::from_graph("Portrait".into(), &source).unwrap());
        store.save().unwrap();
        let server = LumenarkMcp::with_options(
            catalog,
            McpOptions {
                develop_presets_path: Some(preset_path),
                ..McpOptions::default()
            },
        )
        .unwrap();
        let request = || {
            Parameters(ApplyPresetRequest {
                ids: vec![id.to_string()],
                preset: "Portrait".into(),
            })
        };
        let Json(first) = server.develop_apply_preset(request()).unwrap();
        assert!(first.results[0].changed);
        assert_eq!(
            server
                .lock_state()
                .unwrap()
                .catalog
                .list_history(id)
                .unwrap()
                .len(),
            2
        );

        server.lock_state().unwrap().fail_audit_finishes = true;
        let error = expect_error(server.develop_apply_preset(request()));
        assert!(error.message.contains("without a catalog mutation"));
        assert!(!error.message.contains("operation committed"));
        let data = error.data.as_ref().unwrap();
        assert_eq!(data["commit_status"], serde_json::json!("clean"));
        assert_eq!(data["result"]["results"][0]["changed"], false);
        assert!(data["result"]["results"][0]["error"].is_null());
        assert_eq!(
            server
                .lock_state()
                .unwrap()
                .catalog
                .list_history(id)
                .unwrap()
                .len(),
            2
        );

        server.lock_state().unwrap().fail_audit_finishes = false;
        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        assert_eq!(audit.entries.len(), 2);
        assert_eq!(audit.entries[0].outcome, "success");
        assert!(
            audit.entries[0]
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains("changed=0"))
        );
    }

    #[test]
    fn invalid_write_is_audited_without_mutating() {
        let (server, ids) = test_server(&["a.jpg"]);
        let target = ids[0].to_string();
        let result = server.library_set_rating(Parameters(SetRatingRequest {
            ids: vec![target.clone()],
            rating: 6,
        }));
        assert!(result.is_err());
        let Json(detail) = server
            .library_get_image(Parameters(GetImageRequest { id: target }))
            .unwrap();
        assert_eq!(detail.rating, 0);
        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: None }))
            .unwrap();
        assert_eq!(audit.entries.len(), 1);
        assert_eq!(audit.entries[0].outcome, "rejected");
        assert!(
            audit.entries[0]
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains("rating"))
        );
    }

    #[test]
    fn smart_folder_client_errors_are_rejected_not_internal() {
        let (server, _) = test_server(&[]);
        let Json(smart) = server
            .library_create_folder(Parameters(CreateFolderRequest {
                name: "Smart".into(),
                parent_id: None,
                rule: Some(serde_json::json!({
                    "place": "AllPhotos",
                    "filter": {"min_rating": 4}
                })),
            }))
            .unwrap();
        let child = server.library_create_folder(Parameters(CreateFolderRequest {
            name: "Child".into(),
            parent_id: Some(smart.folder.id),
            rule: None,
        }));
        let nested = server.library_create_folder(Parameters(CreateFolderRequest {
            name: "Nested".into(),
            parent_id: None,
            rule: Some(serde_json::json!({
                "place": {"Folder": smart.folder.id},
                "filter": {}
            })),
        }));
        for result in [child, nested] {
            match result {
                Err(error) => assert_eq!(error.code, rmcp::model::ErrorCode::INVALID_PARAMS),
                Ok(_) => panic!("invalid smart-folder nesting must fail"),
            }
        }
        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        assert_eq!(audit.entries.len(), 3);
        assert!(
            audit.entries[..2]
                .iter()
                .all(|entry| entry.outcome == "rejected")
        );
    }

    #[test]
    fn smart_rule_unknown_nested_fields_are_rejected() {
        let (server, _) = test_server(&[]);
        let result = server.library_create_folder(Parameters(CreateFolderRequest {
            name: "Typo".into(),
            parent_id: None,
            rule: Some(serde_json::json!({
                "place": "AllPhotos",
                "filter": {"min_ratin": 4}
            })),
        }));
        assert!(result.is_err());
        let Json(folders) = server.library_list_folders().unwrap();
        assert!(folders.folders.is_empty());
        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        assert_eq!(audit.entries.len(), 1);
        assert_eq!(audit.entries[0].outcome, "rejected");
    }

    #[test]
    fn create_folder_returns_actual_folder_and_rejects_nested_smart_rules() {
        let (server, _) = test_server(&[]);
        let Json(created) = server
            .library_create_folder(Parameters(CreateFolderRequest {
                name: "Trips".into(),
                parent_id: None,
                rule: None,
            }))
            .unwrap();
        assert_eq!(created.folder.name, "Trips");
        assert!(!created.folder.is_smart);
        let result = server.library_create_folder(Parameters(CreateFolderRequest {
            name: "Smart".into(),
            parent_id: Some(created.folder.id),
            rule: Some(serde_json::json!({
                "place": "AllPhotos",
                "filter": {"min_rating": 4}
            })),
        }));
        assert!(result.is_err());
        let Json(audit) = server
            .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
            .unwrap();
        assert_eq!(audit.entries.len(), 2);
        assert!(audit.entries.iter().any(|entry| {
            entry.outcome == "success"
                && entry.detail.as_deref().is_some_and(|detail| {
                    detail.contains(&format!("id={}", created.folder.id))
                        && detail.contains("Trips")
                })
        }));
    }

    #[test]
    fn custom_metadata_tools_round_trip_and_audit_partial_failures() {
        let (server, ids) = test_server(&["a.jpg"]);
        let image_id = ids[0];
        let definition = {
            let state = server.lock_state().unwrap();
            state
                .catalog
                .create_custom_field(&CustomFieldDefinition::new("Client", "com.example"))
                .unwrap()
        };
        let Json(listed) = server.library_list_custom_fields().unwrap();
        assert_eq!(listed.fields.len(), 1);
        assert_eq!(listed.fields[0].id, definition.id.to_string());

        let missing = CustomFieldId::new();
        let Json(response) = server
            .library_set_custom_metadata(Parameters(SetCustomMetadataRequest {
                id: image_id.to_string(),
                values: vec![
                    CustomMetadataUpdate {
                        field_id: definition.id.to_string(),
                        value: Value::String("Acme".into()),
                    },
                    CustomMetadataUpdate {
                        field_id: missing.to_string(),
                        value: Value::String("rejected".into()),
                    },
                ],
            }))
            .unwrap();
        assert_eq!(response.changes.len(), 1);
        assert_eq!(response.changes[0].after.as_deref(), Some("Acme"));
        assert_eq!(response.failures.len(), 1);
        assert_eq!(response.failures[0].kind, "field_not_found");
        {
            let state = server.lock_state().unwrap();
            let audit = state.catalog.list_audit(1).unwrap();
            assert_eq!(audit[0].outcome, AuditOutcome::Partial);
            assert!(
                !audit[0]
                    .detail
                    .as_deref()
                    .unwrap_or_default()
                    .contains("Acme")
            );
        }

        let Json(noop) = server
            .library_set_custom_metadata(Parameters(SetCustomMetadataRequest {
                id: image_id.to_string(),
                values: vec![
                    CustomMetadataUpdate {
                        field_id: definition.id.to_string(),
                        value: Value::String("Acme".into()),
                    },
                    CustomMetadataUpdate {
                        field_id: CustomFieldId::new().to_string(),
                        value: Value::String("rejected".into()),
                    },
                ],
            }))
            .unwrap();
        assert!(noop.changes.is_empty());
        assert_eq!(noop.failures.len(), 1);
        {
            let state = server.lock_state().unwrap();
            let audit = state.catalog.list_audit(1).unwrap();
            assert_eq!(audit[0].outcome, AuditOutcome::Partial);
            assert!(
                audit[0]
                    .detail
                    .as_deref()
                    .unwrap_or_default()
                    .contains("accepted=1 changed=0 failed=1")
            );
        }

        let Json(values) = server
            .library_get_custom_metadata(Parameters(GetImageRequest {
                id: image_id.to_string(),
            }))
            .unwrap();
        assert_eq!(values.fields.len(), 1);
        assert_eq!(values.fields[0].value.as_deref(), Some("Acme"));
        let Json(detail) = server
            .library_get_image(Parameters(GetImageRequest {
                id: image_id.to_string(),
            }))
            .unwrap();
        assert_eq!(detail.custom_metadata.len(), 1);

        let Json(cleared) = server
            .library_set_custom_metadata(Parameters(SetCustomMetadataRequest {
                id: image_id.to_string(),
                values: vec![CustomMetadataUpdate {
                    field_id: definition.id.to_string(),
                    value: Value::Null,
                }],
            }))
            .unwrap();
        assert_eq!(cleared.changes[0].after, None);
        let Json(values) = server
            .library_get_custom_metadata(Parameters(GetImageRequest {
                id: image_id.to_string(),
            }))
            .unwrap();
        assert_eq!(values.fields[0].value, None);

        assert!(
            server
                .library_set_custom_metadata(Parameters(SetCustomMetadataRequest {
                    id: image_id.to_string(),
                    values: vec![CustomMetadataUpdate {
                        field_id: definition.id.to_string(),
                        value: Value::from(42),
                    }],
                }))
                .is_err()
        );
    }
}
