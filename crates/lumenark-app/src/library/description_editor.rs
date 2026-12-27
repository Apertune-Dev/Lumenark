//! Fields for the title, caption, creator, copyright, location, and custom metadata of the selected
//! photos.
//!
//! A change is stored when the user leaves the field, for the photos it was made for.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui;
use lumenark_catalog::Catalog;
use lumenark_core::{CustomFieldId, DescriptionText, ImageId, format_location, parse_location};
use lumenark_services::{Library, read_missing_descriptions};

use crate::app::LumenarkApp;
use crate::library::sidebar::ui_confirm;
use crate::library::view::photo_count;
use crate::settings::window::SettingsPage;
use crate::tasks::{TaskError, TaskResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Field {
    Text(DescriptionText),
    Location,
    Custom(CustomFieldId),
}

impl Field {
    /// Those that all libraries have.
    const FIXED: [Self; 5] = [
        Self::Text(DescriptionText::Title),
        Self::Text(DescriptionText::Caption),
        Self::Text(DescriptionText::Creator),
        Self::Text(DescriptionText::Copyright),
        Self::Location,
    ];

    fn name(self, library: &Library) -> String {
        match self {
            Self::Text(text) => text.name().into(),
            Self::Location => "GPS".into(),
            Self::Custom(id) => {
                let field = library.custom_fields().iter().find(|field| field.id == id);
                field.map_or_else(|| "Custom field".into(), |field| field.label())
            }
        }
    }

    /// The name inside of a sentence.
    fn name_in_text(self, library: &Library) -> String {
        match self {
            Self::Text(text) => text.name().to_lowercase(),
            Self::Location => "GPS location".into(),
            Self::Custom(_) => format!("“{}”", self.name(library)),
        }
    }
}

struct Entry {
    field: Field,
    name: String,
    name_in_text: String,
    /// What the user sees and types.
    text: String,
    /// What the photos have. Empty if they differ.
    stored: String,
    is_mixed: bool,
}

/// A new value for some photos.
struct Change {
    ids: Vec<ImageId>,
    field: Field,
    /// Empty to remove it.
    value: String,
}

#[derive(Default)]
pub(crate) struct DescriptionEditor {
    photos: Vec<ImageId>,
    entries: Vec<Entry>,
    is_outdated: bool,
    /// Waits for the answer of the user.
    question: Option<Change>,
}

impl DescriptionEditor {
    /// The library changed. What the user is typing stays.
    pub fn invalidate(&mut self) {
        self.is_outdated = true;
    }

    fn load(&mut self, library: &Library, ids: &[ImageId]) {
        let is_same = self.photos == ids;
        if is_same && !self.is_outdated {
            return;
        }
        let old = std::mem::take(&mut self.entries);
        let custom = library.custom_fields().iter();
        self.entries = Field::FIXED
            .into_iter()
            .chain(custom.map(|field| Field::Custom(field.id)))
            .map(|field| {
                let (stored, is_mixed) = stored_value(library, ids, field);
                let typed = old.iter().find(|entry| is_same && entry.field == field);
                let typed = typed.filter(|entry| entry.text != entry.stored);
                Entry {
                    field,
                    name: field.name(library),
                    name_in_text: field.name_in_text(library),
                    text: typed.map_or_else(|| stored.clone(), |entry| entry.text.clone()),
                    stored,
                    is_mixed,
                }
            })
            .collect();
        self.photos = ids.to_vec();
        self.is_outdated = false;
    }

    /// Take what the user typed and did not leave yet.
    fn take_changes(&mut self) -> Vec<Change> {
        let mut changes = Vec::new();
        for entry in &mut self.entries {
            if entry.text != entry.stored {
                changes.push(Change {
                    ids: self.photos.clone(),
                    field: entry.field,
                    value: std::mem::replace(&mut entry.text, entry.stored.clone()),
                });
            }
        }
        changes
    }

    fn ui(&mut self, ui: &mut egui::Ui) -> Option<Change> {
        let mut change = None;
        for entry in &mut self.entries {
            let name = entry.name.as_str();
            ui.horizontal(|ui| {
                ui.weak(name);
                if (entry.is_mixed || !entry.stored.is_empty())
                    && ui
                        .small_button("✖")
                        .on_hover_text(format!("Remove the {}", entry.name_in_text))
                        .clicked()
                {
                    entry.text.clone_from(&entry.stored);
                    change = Some(Change {
                        ids: self.photos.clone(),
                        field: entry.field,
                        value: String::new(),
                    });
                }
            });
            let is_caption = entry.field == Field::Text(DescriptionText::Caption);
            // Other programs can write more than one line into custom fields.
            let field = if is_caption || entry.stored.contains('\n') {
                egui::TextEdit::multiline(&mut entry.text).desired_rows(2)
            } else {
                egui::TextEdit::singleline(&mut entry.text)
            };
            let hint = match (entry.is_mixed, entry.field) {
                (true, _) => "Different values",
                (false, Field::Location) => "Like 48.505, 2.26",
                (false, Field::Text(_) | Field::Custom(_)) => "",
            };
            let field = field
                .id_salt(entry.field)
                .hint_text(hint)
                .desired_width(f32::INFINITY);
            let response = ui.add(field);
            if response.lost_focus() && entry.text != entry.stored {
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    entry.text.clone_from(&entry.stored);
                } else {
                    change = Some(Change {
                        ids: self.photos.clone(),
                        field: entry.field,
                        value: entry.text.clone(),
                    });
                }
            }
        }
        change
    }
}

/// The value of all photos, and whether they have different ones.
fn stored_value(library: &Library, ids: &[ImageId], field: Field) -> (String, bool) {
    let mut values = ids.iter().filter_map(|id| {
        let description = &library.image(*id)?.description;
        Some(match field {
            Field::Custom(field) => library.custom_value(*id, field).to_string(),
            Field::Text(text) => description.text(text).to_string(),
            Field::Location => description
                .location
                .map(format_location)
                .unwrap_or_default(),
        })
    });
    let first = values.next().unwrap_or_default();
    if values.all(|value| value == first) {
        (first, false)
    } else {
        (String::new(), true)
    }
}

impl LumenarkApp {
    /// Render the fields for the selected photos.
    pub(crate) fn ui_descriptions(&mut self, ui: &mut egui::Ui, ids: &[ImageId]) {
        let library = &mut self.library;
        library.descriptions.load(&library.library, ids);
        if let Some(change) = library.descriptions.ui(ui) {
            self.ask_or_change_description(change);
        }
        self.ui_custom_actions(ui, ids);

        let template = &self.settings.description_template;
        if !template.is_empty()
            && ui
                .button("Fill in creator and copyright")
                .on_hover_text("Use the texts of the settings where they are missing")
                .clicked()
        {
            let template = template.clone();
            let count = self
                .change_library(|library, catalog| library.apply_template(catalog, ids, &template));
            if let Some(count) = count {
                self.show_status(format!(
                    "Creator and copyright: {} changed",
                    photo_count(count)
                ));
            }
        }
    }

    /// Render what the user can do with custom fields.
    fn ui_custom_actions(&mut self, ui: &mut egui::Ui, ids: &[ImageId]) {
        let mut template = None;
        ui.horizontal(|ui| {
            let hint = "Add fields for other information, such as a client or a job number";
            let button = ui.button("Custom fields…").on_hover_text(hint);
            if button.clicked() {
                self.settings_window.open(Some(SettingsPage::Metadata));
            }
            let templates = self.library.library.custom_templates();
            if templates.is_empty() {
                return;
            }
            let menu = ui.menu_button("Fill in ⏷", |ui| {
                for choice in templates {
                    if ui.button(&choice.name).clicked() {
                        template = Some((choice.id, choice.name.clone()));
                        ui.close();
                    }
                }
            });
            let hint = "Use a template for custom fields that have no value yet";
            menu.response.on_hover_text(hint);
        });
        let Some((id, name)) = template else { return };
        let count =
            self.change_library(|library, catalog| library.apply_custom_template(catalog, ids, id));
        match count {
            Some(0) => self.show_status(format!("{name}: there was nothing to fill in")),
            Some(count) => self.show_status(format!("{name}: {} changed", photo_count(count))),
            None => {}
        }
    }

    /// Store what the user typed for photos that are not selected any more.
    pub(crate) fn finish_descriptions(&mut self, ids: &[ImageId]) {
        if self.library.descriptions.photos == ids {
            return;
        }
        for change in self.library.descriptions.take_changes() {
            self.ask_or_change_description(change);
        }
    }

    fn ask_or_change_description(&mut self, change: Change) {
        let text = change.value.trim();
        if change.field == Field::Location && !text.is_empty() && parse_location(text).is_none() {
            let reason = std::io::Error::other("use degrees like 48.505, 2.26");
            return self.show_error("This is not a GPS location", &reason);
        }
        // A click must not delete the work of hours. The user may notice it too late to undo it.
        let library = &self.library.library;
        let has_other = |id: &&ImageId| {
            let (value, _) = stored_value(library, &[**id], change.field);
            !value.is_empty() && value != change.value
        };
        if change.ids.iter().filter(has_other).count() > 1 {
            self.library.descriptions.question = Some(change);
        } else {
            self.change_description(&change);
        }
    }

    fn change_description(&mut self, change: &Change) {
        let Change { ids, field, value } = change;
        let result = match field {
            Field::Text(text) => {
                self.change_library(|library, catalog| library.set_text(catalog, ids, *text, value))
            }
            Field::Location => {
                let location = parse_location(value);
                self.change_library(|library, catalog| library.set_location(catalog, ids, location))
            }
            Field::Custom(field) => self.change_library(|library, catalog| {
                library.set_custom_value(catalog, ids, *field, value)
            }),
        };
        if result.is_some() {
            for entry in &mut self.library.descriptions.entries {
                if entry.field == *field {
                    // Until it is read again.
                    entry.text.clone_from(value);
                    entry.stored.clone_from(value);
                }
            }
            let name = field.name(&self.library.library);
            self.show_status(format!("{name} changed: {}", photo_count(ids.len())));
        }
    }

    /// Ask before the texts of several photos are replaced.
    pub(crate) fn ui_description_question(&mut self, ctx: &egui::Context) {
        let Some(change) = &self.library.descriptions.question else {
            return;
        };
        let name = change.field.name_in_text(&self.library.library);
        let count = photo_count(change.ids.len());
        let (verb, title) = if change.value.trim().is_empty() {
            ("Remove", format!("Remove the {name} of {count}?"))
        } else {
            ("Replace", format!("Replace the {name} of {count}?"))
        };
        let text = "Some of them have one already.";
        let Some(answer) = ui_confirm(ctx, &title, text, verb) else {
            return;
        };
        let question = self.library.descriptions.question.take();
        let Some(change) = question else { return };
        if answer {
            self.change_description(&change);
        } else {
            self.library.descriptions.take_changes();
        }
    }

    /// Render the texts for new photos.
    pub(crate) fn ui_template_settings(&mut self, ui: &mut egui::Ui) {
        let template = &mut self.settings.description_template;
        let mut is_changed = false;
        ui.weak("Added to imported photos that have no creator or copyright.");
        egui::Grid::new("template").num_columns(2).show(ui, |ui| {
            for (name, text, hint) in [
                ("Creator", &mut template.creator, "Your name"),
                ("Copyright", &mut template.copyright, "© {year} Your name"),
            ] {
                ui.label(name);
                let field = egui::TextEdit::singleline(text).hint_text(hint);
                is_changed |= ui.add(field.id_salt(name)).lost_focus();
                ui.end_row();
            }
        });
        ui.weak("{year} is the year in which a photo was taken.");
        if is_changed {
            self.save_settings();
        }
    }
}

/// Reads descriptions of photos from versions that had none.
#[derive(Default)]
pub(crate) struct DescriptionReader {
    /// Stops the running task when set to `true`.
    running: Option<Arc<AtomicBool>>,
    is_finished: bool,
}

impl DescriptionReader {
    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    pub fn cancel(&self) {
        if let Some(running) = &self.running {
            running.store(true, Ordering::Relaxed);
        }
    }
}

impl LumenarkApp {
    /// Read missing descriptions once, and not while the catalog could be replaced.
    pub(crate) fn read_descriptions_automatically(&mut self, ctx: &egui::Context) {
        if self.backup_window.uses_catalog() {
            // It starts again when the window is closed.
            return self.description_reader.cancel();
        }
        let reader = &mut self.description_reader;
        let Some(catalog) = &self.catalog else { return };
        if reader.is_finished || reader.is_running() {
            return;
        }
        match catalog.photos_without_description(None, 1) {
            Ok(photos) if photos.is_empty() => {
                reader.is_finished = true;
                return;
            }
            Ok(_) => {}
            Err(e) => {
                reader.is_finished = true;
                return self.show_error("Failed to find photos without metadata", &e);
            }
        }
        let is_cancelled = Arc::new(AtomicBool::new(false));
        reader.running = Some(Arc::clone(&is_cancelled));
        let path = catalog.path().to_path_buf();
        let work = move || {
            let catalog = Catalog::open(&path)?;
            read_missing_descriptions(&catalog, &is_cancelled)
        };
        self.tasks.run(ctx, work, TaskResult::DescriptionsRead);
    }

    pub(crate) fn finish_reading_descriptions(&mut self, result: Result<usize, TaskError>) {
        let running = self.description_reader.running.take();
        let was_cancelled = running.is_some_and(|running| running.load(Ordering::Relaxed));
        self.description_reader.is_finished = !was_cancelled;
        match result {
            Ok(0) => {}
            Ok(_) => self.library.is_outdated = true,
            Err(e) => self.show_error("Failed to read metadata of photos", e.as_ref()),
        }
    }
}
