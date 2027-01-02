//! The window that lists what assistants did, from the audit log of the catalog (ADR-055).

use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui;
use lumenark_catalog::{AuditEntry, AuditOutcome};
use lumenark_core::{ImageId, PhotoFilter};
use lumenark_services::Place;

use crate::app::{LumenarkApp, Module};
use crate::backup_window::local_time;
use crate::localization::{Localizer, MessageArgs, MessageId, TECHNICAL_DETAILS};
use crate::settings::window::centered;

/// How many entries are shown.
const SHOWN: usize = 500;
/// The server shortens the list of photos of an entry to this many.
const MAX_TARGETS: usize = 200;
/// How often to look for new entries while the window is open.
const INTERVAL: Duration = Duration::from_secs(1);

#[derive(Default)]
pub(crate) struct AssistantLog {
    is_open: bool,
    /// The latest first.
    entries: Vec<Entry>,
    checked: Option<Instant>,
    /// Raw catalog read diagnostic; its wrapper is formatted at render time.
    problem: Option<String>,
}

impl AssistantLog {
    pub fn open(&mut self) {
        self.is_open = true;
        self.checked = None;
    }
}

/// A known MCP tool whose display name is owned by the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KnownTool {
    Rating,
    ColorLabel,
    Flag,
    Keywords,
    NewFolder,
    CustomFields,
    Preset,
    NewLayer,
    Layer,
    ImportStarted,
    ImportStopped,
    ImportEnded,
    AskedForKeywords,
    AiKeywords,
    AiDenoise,
    ServerSettings,
}

impl KnownTool {
    fn key(self) -> &'static str {
        match self {
            Self::Rating => "rating",
            Self::ColorLabel => "color-label",
            Self::Flag => "flag",
            Self::Keywords => "keywords",
            Self::NewFolder => "new-folder",
            Self::CustomFields => "custom-fields",
            Self::Preset => "preset",
            Self::NewLayer => "new-layer",
            Self::Layer => "layer",
            Self::ImportStarted => "import-started",
            Self::ImportStopped => "import-stopped",
            Self::ImportEnded => "import-ended",
            Self::AskedForKeywords => "asked-for-keywords",
            Self::AiKeywords => "ai-keywords",
            Self::AiDenoise => "ai-denoise",
            Self::ServerSettings => "server-settings",
        }
    }

    fn detail_field(self) -> Option<&'static str> {
        match self {
            Self::Rating => Some("rating"),
            Self::ColorLabel => Some("label"),
            Self::Flag => Some("flag"),
            Self::Keywords => Some("tags"),
            Self::NewFolder => Some("name"),
            Self::CustomFields | Self::ImportStopped | Self::ServerSettings => None,
            Self::Preset => Some("preset"),
            Self::NewLayer => Some("name"),
            Self::Layer => Some("parameter"),
            Self::ImportStarted => Some("folder"),
            Self::ImportEnded => Some("state"),
            Self::AskedForKeywords => Some("provider"),
            Self::AiKeywords => Some("tags"),
            Self::AiDenoise => Some("amount"),
        }
    }
}

/// Neutral title data. Unknown tools remain raw newer-server contract values.
#[derive(Debug, PartialEq)]
enum EntryTitle {
    Known {
        tool: KnownTool,
        value: Option<String>,
    },
    /// How many times larger. Languages that do not know it yet would show the wrong entry of the list of tools.
    Enlargement(String),
    /// The amount, for the same reason.
    Sharpening(String),
    Unknown(String),
}

impl EntryTitle {
    fn render(&self, localization: &Localizer) -> String {
        match self {
            Self::Unknown(tool) => tool.clone(),
            Self::Enlargement(times) => {
                let args = MessageArgs::new().with("times", times.as_str());
                localization.format(MessageId::AssistantLogEnlargement, &args)
            }
            Self::Sharpening(amount) => {
                let args = MessageArgs::new().with("amount", amount.as_str());
                localization.format(MessageId::AssistantLogSharpening, &args)
            }
            Self::Known {
                tool,
                value: Some(value),
            } => {
                let args = MessageArgs::new()
                    .with("tool", tool.key())
                    .with("value", value.as_str());
                localization.format(MessageId::AssistantLogTitleValue, &args)
            }
            Self::Known { tool, value: None } => {
                let args = MessageArgs::new().with("tool", tool.key());
                localization.format(MessageId::AssistantLogTitle, &args)
            }
        }
    }
}

/// Something that an assistant did, with neutral data for the user interface.
#[derive(Debug, PartialEq)]
struct Entry {
    id: i64,
    time: String,
    title: EntryTitle,
    outcome: AuditOutcome,
    photos: Vec<ImageId>,
    tool: String,
    /// What the server wrote about it, for people who need everything.
    detail: String,
}

impl Entry {
    fn new(entry: AuditEntry) -> Self {
        let detail = entry.detail.unwrap_or_default();
        let targets = entry.target_ids.iter();
        Self {
            id: entry.id,
            time: local_time(entry.created_at),
            title: title(&entry.tool, &detail),
            outcome: entry.outcome,
            photos: targets
                .filter_map(|id| id.parse().ok().map(ImageId))
                .collect(),
            tool: entry.tool,
            detail,
        }
    }

    /// Format the current photo count without retaining a localized cache.
    fn photo_text(&self, localization: &Localizer) -> Option<String> {
        match self.photos.len() {
            0 => None,
            MAX_TARGETS.. => {
                let args = MessageArgs::new().with("count", MAX_TARGETS);
                Some(localization.format(MessageId::AssistantLogPhotosMore, &args))
            }
            count => {
                let args = MessageArgs::new().with("count", count);
                Some(localization.format(MessageId::StatusPhotoCount, &args))
            }
        }
    }
}

/// What the assistant did or tried, for example `Rating: 4`, as neutral data.
fn title(tool: &str, detail: &str) -> EntryTitle {
    let known = match tool {
        "library_set_rating" => KnownTool::Rating,
        "library_set_label" => KnownTool::ColorLabel,
        "library_flag" => KnownTool::Flag,
        "library_add_tags" => KnownTool::Keywords,
        "library_create_folder" => KnownTool::NewFolder,
        "library_set_custom_metadata" => KnownTool::CustomFields,
        "develop_apply_preset" => KnownTool::Preset,
        "develop_create_layer" => KnownTool::NewLayer,
        "develop_set_layer_param" => KnownTool::Layer,
        "import_folder" => KnownTool::ImportStarted,
        "import_stop" => KnownTool::ImportStopped,
        "import_finished" => KnownTool::ImportEnded,
        "ai_auto_tag" => KnownTool::AskedForKeywords,
        "ai_keywords_added" => KnownTool::AiKeywords,
        "ai_denoise" => KnownTool::AiDenoise,
        "ai_sharpen" => {
            return EntryTitle::Sharpening(value(detail, "amount").unwrap_or_default());
        }
        "ai_enlarge" => {
            return EntryTitle::Enlargement(value(detail, "times").unwrap_or_default());
        }
        "ai_mask_subject" | "ai_mask_sky" | "ai_mask_people" => KnownTool::NewLayer,
        "settings_set" => KnownTool::ServerSettings,
        // A newer server can have other tools; its name is raw contract data.
        _ => return EntryTitle::Unknown(tool.to_string()),
    };
    let value = known.detail_field().and_then(|field| value(detail, field));
    EntryTitle::Known { tool: known, value }
}

/// The value of a field of a detail like `affected=2 images; rating=4`.
fn value(detail: &str, field: &str) -> Option<String> {
    let start = format!("{field}=");
    let position = if detail.starts_with(&start) {
        0
    } else {
        detail.find(&format!("; {start}"))? + 2
    };
    let text = &detail[position + start.len()..];
    // Texts of the user are quoted, and can contain anything. They are not if they were shortened.
    if let Some(Ok(text)) = serde_json::Deserializer::from_str(text)
        .into_iter::<String>()
        .next()
    {
        return Some(text);
    }
    if let Some(Ok(texts)) = serde_json::Deserializer::from_str(text)
        .into_iter::<Vec<String>>()
        .next()
    {
        return Some(texts.join(", "));
    }
    let end = if text.starts_with(['"', '[']) {
        text.len()
    } else {
        text.find("; ").unwrap_or(text.len())
    };
    Some(text[..end].to_string())
}

fn outcome_key(outcome: AuditOutcome) -> &'static str {
    match outcome {
        AuditOutcome::Success => "success",
        AuditOutcome::Started => "started",
        AuditOutcome::Partial => "partial",
        AuditOutcome::Error => "error",
        AuditOutcome::Rejected => "rejected",
        AuditOutcome::Unknown => "unknown",
    }
}

/// Format an app-owned outcome label, or None for a successful operation.
fn outcome_text(outcome: AuditOutcome, localization: &Localizer) -> Option<String> {
    if outcome == AuditOutcome::Success {
        return None;
    }
    let args = MessageArgs::new().with("outcome", outcome_key(outcome));
    Some(localization.format(MessageId::AssistantLogOutcome, &args))
}

impl LumenarkApp {
    /// Read the entries if there may be new ones.
    fn update_assistant_log(&mut self, ctx: &egui::Context) {
        ctx.request_repaint_after(INTERVAL);
        let log = &mut self.assistants.log;
        if log.checked.is_some_and(|time| time.elapsed() < INTERVAL) {
            return;
        }
        log.checked = Some(Instant::now());
        let Some(catalog) = &self.catalog else {
            log.entries.clear();
            return;
        };
        match catalog.list_audit(SHOWN) {
            Ok(entries) => {
                log.entries = entries.into_iter().map(Entry::new).collect();
                log.problem = None;
            }
            Err(e) => log.problem = Some(e.to_string()),
        }
    }

    /// Render the window with what assistants did if it is open.
    pub(crate) fn ui_assistant_log(&mut self, ctx: &egui::Context) {
        if !self.assistants.log.is_open {
            return;
        }
        self.update_assistant_log(ctx);
        let localization = Arc::clone(&self.localization);
        let log = &self.assistants.log;
        let library = &self.library.library;
        let can_show = !self.import.is_choosing() && self.similar.review.is_none();
        let (mut is_open, mut shown) = (true, None);
        let window = egui::Window::new(localization.text(MessageId::AssistantLogWindowTitle))
            // The title is display-only; this permanent legacy English salt
            // preserves window position and state when its translation changes.
            .id(egui::Id::unique("Changes by assistants"))
            .open(&mut is_open)
            .collapsible(false)
            .default_width(520.0);
        centered(window, ctx).show(ctx, |ui| {
            ui.weak(localization.text(MessageId::AssistantLogDescription));
            if let Some(problem) = &log.problem {
                let args = MessageArgs::new().with(TECHNICAL_DETAILS, problem.as_str());
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    localization.format(MessageId::AssistantLogReadError, &args),
                );
            }
            ui.separator();
            if log.entries.is_empty() && log.problem.is_none() {
                ui.label(localization.text(MessageId::AssistantLogEmpty));
            }
            let row = 2.0 * ui.spacing().interact_size.y + 3.0 * ui.spacing().item_spacing.y;
            egui::ScrollArea::vertical()
                .max_height(420.0)
                .auto_shrink([false, true])
                .show_rows(ui, row, log.entries.len(), |ui, rows| {
                    for entry in &log.entries[rows] {
                        let size = egui::vec2(ui.available_width(), row);
                        let layout = egui::Layout::top_down(egui::Align::Min);
                        let clicked = ui.allocate_ui_with_layout(size, layout, |ui| {
                            ui.set_min_height(row);
                            let known = entry.photos.iter();
                            let is_known = known.into_iter().any(|id| library.image(*id).is_some());
                            ui.push_id(entry.id, |ui| {
                                ui_entry(ui, entry, is_known, can_show, &localization)
                            })
                            .inner
                        });
                        if clicked.inner {
                            shown = Some(entry.photos.clone());
                        }
                    }
                });
            if log.entries.len() == SHOWN {
                let count = SHOWN.to_string();
                let args = MessageArgs::new().with("count", count.as_str());
                ui.weak(localization.format(MessageId::AssistantLogOnlyLast, &args));
            }
        });
        self.assistants.log.is_open = is_open;
        if let Some(photos) = shown {
            self.show_in_library(ctx, &photos);
        }
    }

    /// Select photos in the Library, where all photos are shown.
    fn show_in_library(&mut self, ctx: &egui::Context, photos: &[ImageId]) {
        self.settings_window.close();
        self.set_module(Module::Library);
        if self.is_focused() {
            self.leave_focus_mode(ctx);
        }
        let view = &mut self.library;
        view.place = Place::AllPhotos;
        view.filter = PhotoFilter::default();
        view.dates = Default::default();
        view.shows_only_missing = false;
        view.elsewhere = None;
        view.refresh();
        let shown = view.visible.iter().filter(|id| photos.contains(id));
        let shown: Vec<_> = shown.copied().collect();
        if let Some(first) = shown.first() {
            view.select_photo(*first);
        }
        view.selection.ids = shown.into_iter().collect();
    }
}

/// Returns whether the user wants to see the photos.
fn ui_entry(
    ui: &mut egui::Ui,
    entry: &Entry,
    is_known: bool,
    can_show: bool,
    localization: &Localizer,
) -> bool {
    ui.horizontal(|ui| {
        ui.weak(&entry.time);
        let title = egui::RichText::new(entry.title.render(localization)).strong();
        let title = ui.add(egui::Label::new(title).truncate());
        let args = MessageArgs::new()
            .with("tool", entry.tool.as_str())
            .with("detail", entry.detail.as_str());
        title.on_hover_text(localization.format(MessageId::AssistantLogDetails, &args));
    });
    let mut is_clicked = false;
    ui.horizontal(|ui| {
        if let Some(text) = entry.photo_text(localization) {
            let button = egui::Button::new(localization.text(MessageId::AssistantLogShow)).small();
            let button = ui.add_enabled(is_known && can_show, button);
            let reason = if is_known {
                localization.text(MessageId::AssistantLogDisabledImport)
            } else {
                localization.text(MessageId::AssistantLogDisabledMissing)
            };
            is_clicked = button
                .on_hover_text(localization.text(MessageId::AssistantLogShowHint))
                .on_disabled_hover_text(reason)
                .clicked();
            ui.label(text);
        } else {
            ui.weak(localization.text(MessageId::AssistantLogNoPhotos));
        }
        if let Some(problem) = outcome_text(entry.outcome, localization) {
            ui.colored_label(ui.visuals().warn_fg_color, problem);
        }
    });
    is_clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_titles() {
        let localization = Localizer::bootstrap();
        for (tool, detail, expected) in [
            (
                "library_set_rating",
                "commit_status=committed; affected=2 images; rating=4",
                "Rating: 4",
            ),
            ("library_flag", "flag=pick; other", "Flag: pick"),
            (
                "library_add_tags",
                r#"requested=1 images; created_keyword_ids=["x"]; tags=["a; b", "c"]"#,
                "Keywords: a; b, c",
            ),
            // Not the field of the name inside of another text.
            (
                "develop_create_layer",
                r#"created layer id=1 changed=true; name="Sky; name=\"x\"""#,
                r#"New layer: Sky; name="x""#,
            ),
            // Shortened.
            (
                "develop_apply_preset",
                r#"preset="A; b…"#,
                r#"Preset: "A; b…"#,
            ),
            (
                "develop_set_layer_param",
                "layer=1 changed=true; parameter=light.exposure; value=1",
                "Layer: light.exposure",
            ),
            ("library_set_label", "commit_status=clean", "Color label"),
            ("library_set_custom_metadata", "image=1", "Custom fields"),
            (
                "import_folder",
                r#"id=1; copies=false; folder="/a; b""#,
                "Import started: /a; b",
            ),
            (
                "import_finished",
                "id=1; state=completed; added=2",
                "Import ended: completed",
            ),
            ("settings_set", "setting=theme", "Settings of the server"),
            ("import_stop", "id=1", "Import stopped"),
            (
                "ai_auto_tag",
                "provider=ollama-local",
                "Asked for keywords: ollama-local",
            ),
            (
                "ai_keywords_added",
                r#"tags=["a", "b"]"#,
                "AI keywords: a, b",
            ),
            ("ai_denoise", "amount=50", "AI noise removal: 50"),
            ("ai_enlarge", "times=3", "AI enlargement: 3"),
            ("ai_sharpen", "amount=60", "AI sharpening: 60"),
            ("ai_mask_sky", r#"name="Sky""#, "New layer: Sky"),
            ("new_tool", "", "new_tool"),
        ] {
            assert_eq!(title(tool, detail).render(&localization), expected);
        }
    }

    #[test]
    fn test_outcomes_and_photo_counts_are_rendered_from_neutral_data() {
        let localization = Localizer::bootstrap();
        for (outcome, expected) in [
            (AuditOutcome::Started, "Not finished yet"),
            (AuditOutcome::Partial, "Only a part of it worked"),
            (AuditOutcome::Error, "Failed"),
            (AuditOutcome::Rejected, "Refused, nothing changed"),
            (
                AuditOutcome::Unknown,
                "Interrupted, it may have changed something",
            ),
        ] {
            assert_eq!(
                outcome_text(outcome, &localization).as_deref(),
                Some(expected)
            );
        }
        assert_eq!(outcome_text(AuditOutcome::Success, &localization), None);

        let mut entry = Entry {
            id: 1,
            time: String::new(),
            title: EntryTitle::Unknown("raw_tool".into()),
            outcome: AuditOutcome::Success,
            photos: vec![ImageId::new()],
            tool: "raw_tool".into(),
            detail: String::new(),
        };
        assert_eq!(entry.photo_text(&localization).as_deref(), Some("1 photo"));
        entry.photos.push(ImageId::new());
        assert_eq!(entry.photo_text(&localization).as_deref(), Some("2 photos"));
        entry.photos = (0..MAX_TARGETS).map(|_| ImageId::new()).collect();
        assert_eq!(
            entry.photo_text(&localization).as_deref(),
            Some("200 photos or more")
        );
    }

    #[test]
    fn test_raw_audit_details_keep_their_exact_newline_and_values() {
        let localization = Localizer::bootstrap();
        let args = MessageArgs::new()
            .with("tool", "new_tool")
            .with("detail", "raw=value; other");
        assert_eq!(
            localization.format(MessageId::AssistantLogDetails, &args),
            "new_tool\nraw=value; other"
        );
        assert_eq!(
            title("new_tool", "rating=4").render(&localization),
            "new_tool"
        );
    }

    #[test]
    fn test_entries_of_the_audit_log() {
        let localization = Localizer::bootstrap();
        let catalog = lumenark_catalog::Catalog::in_memory().unwrap();
        let photo = ImageId::new();
        let record = |target: String| {
            let record = lumenark_catalog::AuditRecord {
                transport: "stdio",
                actor: "local",
                tool: "library_set_rating",
                target_ids: &[target],
                detail: None,
            };
            catalog.begin_audit(record).unwrap()
        };
        let id = record(photo.to_string());
        catalog
            .finish_audit(id, AuditOutcome::Success, Some("rating=3"))
            .unwrap();
        record("no ID".into());
        let entries = catalog.list_audit(SHOWN).unwrap();
        let entries: Vec<_> = entries.into_iter().map(Entry::new).collect();
        assert_eq!(entries[0].outcome, AuditOutcome::Started);
        assert_eq!(entries[0].photo_text(&localization), None);
        assert_eq!(entries[1].outcome, AuditOutcome::Success);
        assert_eq!(entries[1].title.render(&localization), "Rating: 3");
        assert_eq!(entries[1].photos, [photo]);
        assert_eq!(
            entries[1].photo_text(&localization).as_deref(),
            Some("1 photo")
        );
    }
}
