//! Tools for AI features: networks that are part of the app, and the provider that the user chose.

use std::path::PathBuf;
use std::sync::Arc;

use lumenark_ai::{AiCapability, AiError, AiProvider};
use lumenark_catalog::AuditOutcome;
use lumenark_core::{Adjustments, AiDenoise, AiSharpening, Enlargement, ImageId, PersonPart};
use lumenark_services::{
    ApiKeyStore, DevelopCommand, MAX_AI_FAILURES, MaskSearch, NewLayer, WantedMask, add_found_mask,
    apply_develop_command_detailed, photo_for_ai, suggest_keywords,
};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{ErrorData, tool, tool_router};
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use super::develop::{merge_adjustments, parse_blend_mode};
use super::{collection_audit_field, edit_each, raw_audit_field};
use crate::dto::{
    AiDenoiseRequest, AiEnlargeRequest, AiSharpenRequest, ApplyPresetResponse, AutoTagRequest,
    AutoTagResponse, CreateLayerResponse, MaskLayer, MaskPeopleRequest, MaskSkyRequest,
    MaskSubjectRequest, SuggestedKeywords,
};
use crate::server::{
    LumenarkMcp, McpState, WriteSuccess, catalog_error, internal, invalid, service_error,
    track_service,
};

/// Each photo can take a minute, and clients do not wait forever.
const MAX_TAGGED: usize = 20;

/// What to ask a provider for.
struct TagPlan {
    provider: Arc<dyn AiProvider>,
    photos: Vec<(ImageId, PathBuf)>,
}

#[tool_router(router = ai_tools, vis = "pub(super)")]
impl LumenarkMcp {
    /// Remove noise with the network that is part of the app.
    #[tool(
        name = "ai_denoise",
        description = "Remove noise from photos with a neural network on this computer. Only stores the amount as an edit that can be undone, so it is fast; the network runs when a photo is rendered or exported, which can take a minute without a graphics card. Returns per-image results; batches are not atomic."
    )]
    pub(super) fn ai_denoise(
        &self,
        Parameters(request): Parameters<AiDenoiseRequest>,
    ) -> Result<Json<ApplyPresetResponse>, ErrorData> {
        let targets = request.ids.clone();
        let response = self.write("ai_denoise", &targets, move |state| {
            let ids = Self::parse_ids(&request.ids)?;
            let amount = request.amount.unwrap_or(AiDenoise::DEFAULT_AMOUNT);
            if !(0.0..=100.0).contains(&amount) {
                return Err(invalid("amount must be between 0 and 100"));
            }
            Self::ensure_images(state, &ids)?;
            let wanted = (amount > 0.0).then_some(amount);
            let note = format!("amount={amount}");
            Ok(edit_each(state, &ids, &note, |catalog, id| {
                let command = DevelopCommand::SetAiDenoise(wanted);
                let outcome = apply_develop_command_detailed(catalog, id, command)?;
                Ok((outcome.changed, outcome.catalog_changed))
            }))
        })?;
        Ok(Json(response))
    }

    /// Sharpen with the network that is part of the app.
    #[tool(
        name = "ai_sharpen",
        description = "Sharpen photos that are a little out of focus, moved, or soft, with a neural network on this computer that does not invent details. Changes the whole photo, or only what the mask of an adjustment layer selects if layer_id is given, for example of a layer from ai_mask_subject. Only stores the amount as an edit that can be undone, so it is fast; the network runs when a photo is rendered or exported, which can take a minute without a graphics card. Returns per-image results; batches are not atomic."
    )]
    pub(super) fn ai_sharpen(
        &self,
        Parameters(request): Parameters<AiSharpenRequest>,
    ) -> Result<Json<ApplyPresetResponse>, ErrorData> {
        let targets = request.ids.clone();
        let response = self.write("ai_sharpen", &targets, move |state| {
            let ids = Self::parse_ids(&request.ids)?;
            let amount = request.amount.unwrap_or(AiSharpening::DEFAULT_AMOUNT);
            if !(0.0..=100.0).contains(&amount) {
                return Err(invalid("amount must be between 0 and 100"));
            }
            let layer = request.layer_id.as_deref();
            let layer = layer.map(Self::parse_layer_id).transpose()?;
            if layer.is_some() && ids.len() > 1 {
                return Err(invalid(
                    "layer_id belongs to one photo, so ids must have only that",
                ));
            }
            Self::ensure_images(state, &ids)?;
            let wanted = (amount > 0.0).then_some(amount);
            let note = format!("amount={amount}");
            Ok(edit_each(state, &ids, &note, |catalog, id| {
                let command = DevelopCommand::SetAiSharpening {
                    layer,
                    amount: wanted,
                };
                let outcome = apply_develop_command_detailed(catalog, id, command)?;
                Ok((outcome.changed, outcome.catalog_changed))
            }))
        })?;
        Ok(Json(response))
    }

    /// Enlarge the result of all edits with the network that is part of the app.
    #[tool(
        name = "ai_enlarge",
        description = "Enlarge photos 2 to 4 times in width and height with a neural network on this computer, after all other edits. Only stores the factor as an edit that can be undone, so it is fast; the network runs when a photo is exported or printed, which can take minutes without a graphics card. Rendered previews do not show it. Returns per-image results; batches are not atomic."
    )]
    pub(super) fn ai_enlarge(
        &self,
        Parameters(request): Parameters<AiEnlargeRequest>,
    ) -> Result<Json<ApplyPresetResponse>, ErrorData> {
        let targets = request.ids.clone();
        let response = self.write("ai_enlarge", &targets, move |state| {
            let ids = Self::parse_ids(&request.ids)?;
            let times = request.times.unwrap_or(*Enlargement::TIMES.start());
            if times != 1 && !Enlargement::TIMES.contains(&times) {
                return Err(invalid("times must be between 1 and 4"));
            }
            Self::ensure_images(state, &ids)?;
            let wanted = (times > 1).then_some(times);
            let note = format!("times={times}");
            Ok(edit_each(state, &ids, &note, |catalog, id| {
                let command = DevelopCommand::SetEnlargement(wanted);
                let outcome = apply_develop_command_detailed(catalog, id, command)?;
                Ok((outcome.changed, outcome.catalog_changed))
            }))
        })?;
        Ok(Json(response))
    }

    /// Add a layer for the sky.
    #[tool(
        name = "ai_mask_sky",
        description = "Find the sky in a photo with a neural network on this computer, and add an adjustment layer that only changes it, as one history step. Takes some seconds. Fails if there is no sky."
    )]
    pub(super) async fn ai_mask_sky(
        &self,
        Parameters(request): Parameters<MaskSkyRequest>,
    ) -> Result<Json<CreateLayerResponse>, ErrorData> {
        let new = new_layer(request.layer, "Sky")?;
        self.add_mask("ai_mask_sky", request.id, WantedMask::Sky, new)
            .await
    }

    /// Add a layer for a subject.
    #[tool(
        name = "ai_mask_subject",
        description = "Find what stands out inside of a box in a photo, and add an adjustment layer that only changes it, as one history step. Look at the photo with develop_export_render first to choose the box, and check the result the same way. Runs on this computer."
    )]
    pub(super) async fn ai_mask_subject(
        &self,
        Parameters(request): Parameters<MaskSubjectRequest>,
    ) -> Result<Json<CreateLayerResponse>, ErrorData> {
        let new = new_layer(request.layer, "Subject")?;
        let wanted = WantedMask::Subject(request.area);
        self.add_mask("ai_mask_subject", request.id, wanted, new)
            .await
    }

    /// Add a layer for people.
    #[tool(
        name = "ai_mask_people",
        description = "Find everyone in a photo with neural networks on this computer, and add an adjustment layer that only changes the chosen parts of them, such as face_skin or eyes, as one history step. Takes some seconds. Fails if nobody is found."
    )]
    pub(super) async fn ai_mask_people(
        &self,
        Parameters(request): Parameters<MaskPeopleRequest>,
    ) -> Result<Json<CreateLayerResponse>, ErrorData> {
        let new = new_layer(request.layer, "People")?;
        let mut parts = Vec::new();
        for name in request.parts {
            let part: PersonPart = serde_json::from_value(Value::String(name))
                .map_err(|error| invalid(format!("invalid part of people: {error}")))?;
            if !parts.contains(&part) {
                parts.push(part);
            }
        }
        let wanted = WantedMask::People(parts);
        self.add_mask("ai_mask_people", request.id, wanted, new)
            .await
    }

    /// Ask the provider of the user for keywords.
    #[tool(
        name = "ai_auto_tag",
        description = "Suggest keywords for up to 20 photos with the AI provider that the user chose in the application, and add them to the photos if apply is true. A provider on another computer gets reduced copies of the photos without their metadata and can charge the user for each one; the user has to allow that for assistants in the settings first. Each photo can take from a second to a minute, so use few photos per call."
    )]
    pub(super) async fn ai_auto_tag(
        &self,
        Parameters(request): Parameters<AutoTagRequest>,
        cancellation: CancellationToken,
    ) -> Result<Json<AutoTagResponse>, ErrorData> {
        let applies = request.apply.unwrap_or(false);
        let mut plan = None;
        // Recorded before any photo is sent.
        self.write("ai_auto_tag", &request.ids, |state| {
            let found = self.plan_tags(state, &request.ids)?;
            let detail = format!(
                "images={}; applies={applies}; server={}; provider={}",
                found.photos.len(),
                server_of(&*found.provider).as_deref().unwrap_or("none"),
                found.provider.id(),
            );
            plan = Some(found);
            Ok(WriteSuccess::with_detail((), detail))
        })?;
        let plan = plan.ok_or_else(|| internal("the photos for the provider are missing"))?;
        let mut results = self.find_tags(&plan, &cancellation).await?;
        if applies && results.iter().any(|result| !result.keywords.is_empty()) {
            results = self.apply_tags(results)?;
        }
        Ok(Json(AutoTagResponse {
            provider: plan.provider.display_name().to_string(),
            server: server_of(&*plan.provider),
            results,
        }))
    }

    /// Find a mask without holding the catalog, and add it as a layer.
    async fn add_mask(
        &self,
        tool: &str,
        id: String,
        wanted: WantedMask,
        new: NewLayer,
    ) -> Result<Json<CreateLayerResponse>, ErrorData> {
        let targets = [id];
        self.refuse_if_read_only(tool, &targets)?;
        let id = Self::parse_id(&targets[0])?;
        let name = new.name.clone();
        let search = {
            let state = self.lock_state()?;
            Self::ensure_images(&state, &[id])?;
            let (image, graph) = state.catalog.get_image(id).map_err(catalog_error)?;
            MaskSearch::new(image, graph, wanted, new).map_err(service_error)?
        };
        let found = self.find_mask(search).await?;
        let response = self.write(tool, &targets, move |state| {
            Self::ensure_images(state, &[id])?;
            let result = add_found_mask(&state.catalog, found);
            let outcome = track_service(state, result, |outcome| outcome.catalog_changed)?;
            let layer_id = outcome
                .layer_id
                .ok_or_else(|| internal("the ID of the new layer is missing"))?;
            Ok(WriteSuccess::with_detail(
                CreateLayerResponse {
                    id: id.to_string(),
                    layer_id: layer_id.0.to_string(),
                    changed: outcome.changed,
                },
                format!(
                    "created layer id={}; {}",
                    layer_id.0,
                    raw_audit_field(format!("name={name:?}")),
                ),
            ))
        })?;
        Ok(Json(response))
    }

    /// Check a request for keywords, and whether the user allows it.
    fn plan_tags(&self, state: &McpState, ids: &[String]) -> Result<TagPlan, ErrorData> {
        let ids = Self::parse_ids(ids)?;
        if ids.len() > MAX_TAGGED {
            return Err(invalid(format!("at most {MAX_TAGGED} photos in one call")));
        }
        Self::ensure_images(state, &ids)?;
        let settings = self.app_settings()?.ai;
        let chosen = settings.provider_for(AiCapability::AutoTagging);
        let chosen = chosen.ok_or_else(|| {
            invalid(
                "the user has not chosen a provider for keywords; they can do it in Settings > AI of the application",
            )
        })?;
        // A new one for each call, because the user can change a key in the app.
        let provider = settings
            .provider(chosen, &Arc::new(ApiKeyStore::new()))
            .map_err(|problem| {
                invalid(format!(
                    "the provider for keywords cannot be used: {problem}. The user can change it in Settings > AI of the application"
                ))
            })?;
        if !settings.allows_assistants(&*provider) {
            return Err(invalid(format!(
                "the user has not allowed assistants to send photos to {}; only they can do it, in Settings > AI of the application",
                provider.server().as_deref().unwrap_or("this provider"),
            )));
        }
        let photos = ids.iter().filter_map(|id| {
            let image = state.library.image(*id)?;
            Some((*id, image.path.clone()))
        });
        Ok(TagPlan {
            photos: photos.collect(),
            provider,
        })
    }

    /// Ask for one photo after the other. Stops early if the others would fail as well.
    async fn find_tags(
        &self,
        plan: &TagPlan,
        cancellation: &CancellationToken,
    ) -> Result<Vec<SuggestedKeywords>, ErrorData> {
        let _turn = self
            .ai_permit
            .acquire()
            .await
            .map_err(|error| internal(format!("cannot wait for other photos: {error}")))?;
        let mut results = Vec::with_capacity(plan.photos.len());
        let mut failures = 0;
        let mut stopped = None;
        for (id, path) in &plan.photos {
            let found = match &stopped {
                Some(reason) => Err(format!("not tried: {reason}")),
                None => {
                    let found = tags_of(&*plan.provider, path.clone(), cancellation).await;
                    failures = if found.is_ok() { 0 } else { failures + 1 };
                    found.map_err(|(problem, affects_all)| {
                        if affects_all || failures == MAX_AI_FAILURES {
                            stopped = Some(problem.clone());
                        }
                        problem
                    })
                }
            };
            let (keywords, error) = match found {
                Ok(keywords) => (keywords, None),
                Err(problem) => (Vec::new(), Some(problem)),
            };
            results.push(SuggestedKeywords {
                id: id.to_string(),
                keywords,
                applied: false,
                error,
            });
        }
        Ok(results)
    }

    /// Add the found keywords to their photos.
    fn apply_tags(
        &self,
        mut results: Vec<SuggestedKeywords>,
    ) -> Result<Vec<SuggestedKeywords>, ErrorData> {
        let tagged = results.iter().filter(|result| !result.keywords.is_empty());
        let targets: Vec<_> = tagged.map(|result| result.id.clone()).collect();
        let count = targets.len();
        self.write("ai_keywords_added", &targets, move |state| {
            let mut failures = 0;
            let mut added = Vec::new();
            for result in &mut results {
                if result.keywords.is_empty() {
                    continue;
                }
                let id = Self::parse_id(&result.id)?;
                if state.library.image(id).is_none() {
                    failures += 1;
                    result.error = Some("the photo was removed meanwhile".into());
                    continue;
                }
                for keyword in &result.keywords {
                    let library = &mut state.library;
                    let done = library.add_keyword_path_detailed(&state.catalog, keyword, &[id]);
                    match track_service(state, done, |outcome| outcome.catalog_changed) {
                        Ok(_) if !added.contains(keyword) => added.push(keyword.clone()),
                        Ok(_) => {}
                        Err(error) => result.error = Some(error.message.to_string()),
                    }
                }
                result.applied = result.error.is_none();
                failures += usize::from(!result.applied);
            }
            let detail = format!(
                "images={}; failed={failures}; {}",
                count,
                collection_audit_field(format!("tags={added:?}")),
            );
            let outcome = match failures {
                0 => AuditOutcome::Success,
                _ if failures == count => AuditOutcome::Error,
                _ => AuditOutcome::Partial,
            };
            Ok(WriteSuccess::with_outcome(results, outcome, Some(detail)))
        })
    }
}

/// The server that photos are sent to, if it is not this computer.
fn server_of(provider: &dyn AiProvider) -> Option<String> {
    provider.server().filter(|_| provider.is_remote())
}

/// The keywords for one photo, or the problem and whether other photos would have it as well.
async fn tags_of(
    provider: &dyn AiProvider,
    path: PathBuf,
    cancellation: &CancellationToken,
) -> Result<Vec<String>, (String, bool)> {
    if cancellation.is_cancelled() {
        return Err((AiError::Cancelled.to_string(), true));
    }
    let image = tokio::task::spawn_blocking(move || photo_for_ai(&path))
        .await
        .map_err(|error| (error.to_string(), false))?
        .map_err(|error| (error.to_string(), false))?;
    suggest_keywords(provider, image, cancellation.clone())
        .await
        .map_err(|error| (error.to_string(), error.affects_all()))
}

fn new_layer(layer: MaskLayer, name: &str) -> Result<NewLayer, ErrorData> {
    let neutral = Adjustments::default();
    let adjustments = layer.adjustments;
    let adjustments = adjustments.map(|changes| merge_adjustments(&neutral, &changes));
    let blend_mode = layer.blend_mode.map(Value::String);
    let blend_mode = blend_mode.map(|mode| parse_blend_mode(&mode)).transpose()?;
    Ok(NewLayer {
        name: layer.name.unwrap_or_else(|| name.to_string()),
        adjustments: adjustments.transpose()?.unwrap_or(neutral),
        opacity: layer.opacity.unwrap_or(1.0),
        blend_mode: blend_mode.unwrap_or_default(),
        ..NewLayer::default()
    })
}
