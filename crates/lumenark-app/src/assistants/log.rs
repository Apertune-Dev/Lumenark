//! The window that lists what assistants did, from the audit log of the catalog (ADR-055).

use std::time::{Duration, Instant};

use eframe::egui;
use lumenark_catalog::{AuditEntry, AuditOutcome};
use lumenark_core::{ImageId, PhotoFilter};
use lumenark_services::Place;

use crate::app::{LumenarkApp, Module};
use crate::backup_window::local_time;
use crate::library::view::photo_count;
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
    /// Why the entries cannot be read.
    problem: Option<String>,
}

impl AssistantLog {
    pub fn open(&mut self) {
        self.is_open = true;
        self.checked = None;
    }
}

/// Something that an assistant did, with texts for the user.
#[derive(Debug, PartialEq)]
struct Entry {
    id: i64,
    time: String,
    title: String,
    /// Why it may be different from what the assistant wanted.
    problem: Option<&'static str>,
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
            problem: problem(entry.outcome),
            photos: targets
                .filter_map(|id| id.parse().ok().map(ImageId))
                .collect(),
            tool: entry.tool,
            detail,
        }
    }

    fn photo_text(&self) -> Option<String> {
        match self.photos.len() {
            0 => None,
            MAX_TARGETS.. => Some(format!("{MAX_TARGETS} photos or more")),
            count => Some(photo_count(count)),
        }
    }
}

/// What the assistant did or tried, for example "Rating: 4".
fn title(tool: &str, detail: &str) -> String {
    let (name, field) = match tool {
        "library_set_rating" => ("Rating", "rating"),
        "library_set_label" => ("Color label", "label"),
        "library_flag" => ("Flag", "flag"),
        "library_add_tags" => ("Keywords", "tags"),
        "library_create_folder" => ("New folder", "name"),
        "library_set_custom_metadata" => return "Custom fields".to_string(),
        "develop_apply_preset" => ("Preset", "preset"),
        "develop_create_layer" => ("New layer", "name"),
        "develop_set_layer_param" => ("Layer", "parameter"),
        "import_folder" => ("Import started", "folder"),
        "import_stop" => return "Import stopped".to_string(),
        "import_finished" => ("Import ended", "state"),
        "ai_auto_tag" => ("Asked for keywords", "provider"),
        "ai_keywords_added" => ("AI keywords", "tags"),
        "ai_denoise" => ("AI noise removal", "amount"),
        "ai_mask_subject" | "ai_mask_sky" | "ai_mask_people" => ("New layer", "name"),
        "settings_set" => return "Settings of the server".to_string(),
        // A newer server can have other tools.
        _ => return tool.to_string(),
    };
    match value(detail, field) {
        Some(value) => format!("{name}: {value}"),
        None => name.to_string(),
    }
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

fn problem(outcome: AuditOutcome) -> Option<&'static str> {
    match outcome {
        AuditOutcome::Success => None,
        AuditOutcome::Started => Some("Not finished yet"),
        AuditOutcome::Partial => Some("Only a part of it worked"),
        AuditOutcome::Error => Some("Failed"),
        AuditOutcome::Rejected => Some("Refused, nothing changed"),
        AuditOutcome::Unknown => Some("Interrupted, it may have changed something"),
    }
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
            Err(e) => log.problem = Some(format!("Failed to read the changes: {e}")),
        }
    }

    /// Render the window with what assistants did if it is open.
    pub(crate) fn ui_assistant_log(&mut self, ctx: &egui::Context) {
        if !self.assistants.log.is_open {
            return;
        }
        self.update_assistant_log(ctx);
        let log = &self.assistants.log;
        let library = &self.library.library;
        let can_show = !self.import.is_choosing() && self.similar.review.is_none();
        let (mut is_open, mut shown) = (true, None);
        let window = egui::Window::new("Changes by assistants")
            .open(&mut is_open)
            .collapsible(false)
            .default_width(520.0);
        centered(window, ctx).show(ctx, |ui| {
            ui.weak(
                "What assistants did in this library, the latest first. Edits of a photo can be \
                 undone in Develop.",
            );
            if let Some(problem) = &log.problem {
                ui.colored_label(ui.visuals().error_fg_color, problem);
            }
            ui.separator();
            if log.entries.is_empty() && log.problem.is_none() {
                ui.label("Assistants did not change anything yet");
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
                            ui.push_id(entry.id, |ui| ui_entry(ui, entry, is_known, can_show))
                                .inner
                        });
                        if clicked.inner {
                            shown = Some(entry.photos.clone());
                        }
                    }
                });
            if log.entries.len() == SHOWN {
                ui.weak(format!("Only the last {SHOWN} are shown."));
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
fn ui_entry(ui: &mut egui::Ui, entry: &Entry, is_known: bool, can_show: bool) -> bool {
    ui.horizontal(|ui| {
        ui.weak(&entry.time);
        let title = egui::RichText::new(&entry.title).strong();
        let title = ui.add(egui::Label::new(title).truncate());
        title.on_hover_text(format!("{}\n{}", entry.tool, entry.detail));
    });
    let mut is_clicked = false;
    ui.horizontal(|ui| {
        if let Some(text) = entry.photo_text() {
            let button = egui::Button::new("Show").small();
            let button = ui.add_enabled(is_known && can_show, button);
            let reason = if is_known {
                "Finish the import or the comparison first"
            } else {
                "The library does not have these photos any more"
            };
            is_clicked = button
                .on_hover_text("Select these photos in the Library")
                .on_disabled_hover_text(reason)
                .clicked();
            ui.label(text);
        } else {
            ui.weak("No photos");
        }
        if let Some(problem) = entry.problem {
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
            ("new_tool", "", "new_tool"),
        ] {
            assert_eq!(title(tool, detail), expected);
        }
    }

    #[test]
    fn test_entries_of_the_audit_log() {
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
        assert_eq!(entries[0].problem, Some("Not finished yet"));
        assert_eq!(entries[0].photo_text(), None);
        assert_eq!(entries[1].problem, None);
        assert_eq!(entries[1].title, "Rating: 3");
        assert_eq!(entries[1].photos, [photo]);
        assert_eq!(entries[1].photo_text().as_deref(), Some("1 photo"));
    }
}
