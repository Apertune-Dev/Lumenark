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
use crate::library::sidebar::ui_confirm_localized;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::settings::window::SettingsPage;
use crate::tasks::{TaskError, TaskResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Field {
    Text(DescriptionText),
    Location,
    Custom(CustomFieldId),
}

/// The stable app-side key of a description text field.
fn field_key(text: DescriptionText) -> &'static str {
    match text {
        DescriptionText::Title => "title",
        DescriptionText::Caption => "caption",
        DescriptionText::Creator => "creator",
        DescriptionText::Copyright => "copyright",
    }
}

/// Stable arguments for the changed-field status. Only custom names are raw text;
/// fixed names and the missing-custom-field fallback are selected at render time.
fn description_change_args<'a>(
    field: Field,
    custom_name: Option<&'a str>,
    count: usize,
) -> MessageArgs<'a> {
    let (kind, key) = match field {
        Field::Text(text) => ("fixed", field_key(text)),
        Field::Location => ("fixed", "location"),
        Field::Custom(_) if custom_name.is_some() => ("custom", ""),
        Field::Custom(_) => ("custom-missing", ""),
    };
    MessageArgs::new()
        .with("field-kind", kind)
        .with("field", key)
        .with("name", custom_name.unwrap_or(""))
        .with("count", count)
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

    fn name(self, library: &Library, localization: &Localizer) -> String {
        match self {
            Self::Text(text) => {
                let args = MessageArgs::new().with("field", field_key(text));
                localization.format(MessageId::LibraryDescriptionField, &args)
            }
            // GPS is a technical token.
            Self::Location => "GPS".into(),
            Self::Custom(id) => {
                let field = library.custom_fields().iter().find(|field| field.id == id);
                field.map_or_else(
                    || localization.text(MessageId::LibraryCustomField),
                    |field| field.label(),
                )
            }
        }
    }

    /// The name inside of a sentence.
    fn name_in_text(self, library: &Library, localization: &Localizer) -> String {
        match self {
            Self::Text(text) => {
                let args = MessageArgs::new().with("field", field_key(text));
                localization.format(MessageId::LibraryDescriptionFieldInText, &args)
            }
            Self::Location => localization.text(MessageId::LibraryGpsLocationInText),
            Self::Custom(_) => {
                let name = self.name(library, localization);
                let args = MessageArgs::new().with("name", name.as_str());
                localization.format(MessageId::LibraryCustomFieldInText, &args)
            }
        }
    }
}

struct Entry {
    field: Field,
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

    fn ui(
        &mut self,
        ui: &mut egui::Ui,
        library: &Library,
        localization: &Localizer,
    ) -> Option<Change> {
        let mut change = None;
        for entry in &mut self.entries {
            // Names are computed at render from the field descriptor, so a
            // language change re-renders them without invalidating the editor.
            let name = entry.field.name(library, localization);
            let name_in_text = entry.field.name_in_text(library, localization);
            ui.horizontal(|ui| {
                ui.weak(&name);
                if (entry.is_mixed || !entry.stored.is_empty())
                    && ui
                        .small_button("✖")
                        .on_hover_text({
                            let args = MessageArgs::new().with("field", name_in_text.as_str());
                            localization.format(MessageId::LibraryRemoveFieldHint, &args)
                        })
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
                (true, _) => localization.text(MessageId::LibraryDifferentValues),
                (false, Field::Location) => localization.text(MessageId::LibraryLocationHint),
                (false, Field::Text(_) | Field::Custom(_)) => String::new(),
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
        let localization = self.localization.clone();
        let library = &mut self.library;
        library.descriptions.load(&library.library, ids);
        if let Some(change) = library.descriptions.ui(ui, &library.library, &localization) {
            self.ask_or_change_description(change);
        }
        self.ui_custom_actions(ui, ids);

        let template = &self.settings.description_template;
        if !template.is_empty()
            && ui
                .button(localization.text(MessageId::LibraryFillCreatorCopyright))
                .on_hover_text(localization.text(MessageId::LibraryFillCreatorCopyrightHint))
                .clicked()
        {
            let template = template.clone();
            let count = self
                .change_library(|library, catalog| library.apply_template(catalog, ids, &template));
            if let Some(count) = count {
                let args = MessageArgs::new().with("count", count);
                self.show_message(MessageId::StatusCreatorCopyrightChanged, &args);
            }
        }
    }

    /// Render what the user can do with custom fields.
    fn ui_custom_actions(&mut self, ui: &mut egui::Ui, ids: &[ImageId]) {
        let localization = self.localization.clone();
        let mut template = None;
        ui.horizontal(|ui| {
            let hint = localization.text(MessageId::LibraryCustomFieldsHint);
            let button = ui
                .button(localization.text(MessageId::LibraryCustomFieldsButton))
                .on_hover_text(hint);
            if button.clicked() {
                self.settings_window.open(Some(SettingsPage::Metadata));
            }
            let templates = self.library.library.custom_templates();
            if templates.is_empty() {
                return;
            }
            let menu = ui.menu_button(localization.text(MessageId::LibraryFillInMenu), |ui| {
                for choice in templates {
                    if ui.button(&choice.name).clicked() {
                        template = Some((choice.id, choice.name.clone()));
                        ui.close();
                    }
                }
            });
            let hint = localization.text(MessageId::LibraryFillInHint);
            menu.response.on_hover_text(hint);
        });
        let Some((id, name)) = template else { return };
        let count =
            self.change_library(|library, catalog| library.apply_custom_template(catalog, ids, id));
        match count {
            Some(0) => {
                let args = MessageArgs::new().with("name", name.as_str());
                self.show_message(MessageId::StatusTemplateNothingToFill, &args);
            }
            Some(count) => {
                let args = MessageArgs::new()
                    .with("name", name.as_str())
                    .with("count", count);
                self.show_message(MessageId::StatusTemplateChanged, &args);
            }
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
            tracing::error!("This is not a GPS location");
            let status = crate::localization::StatusMessage::localized(
                &self.localization,
                MessageId::ErrorGpsLocation,
                &MessageArgs::new(),
                true,
            );
            return self.show_status_message(status);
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
            self.print_state.reload_photos();
            for entry in &mut self.library.descriptions.entries {
                if entry.field == *field {
                    // Until it is read again.
                    entry.text.clone_from(value);
                    entry.stored.clone_from(value);
                }
            }
            let custom_name = match field {
                Field::Custom(id) => self
                    .library
                    .library
                    .custom_fields()
                    .iter()
                    .find(|field| field.id == *id)
                    .map(|field| field.label()),
                _ => None,
            };
            let args = description_change_args(*field, custom_name.as_deref(), ids.len());
            self.show_message(MessageId::StatusDescriptionChanged, &args);
        }
    }

    /// Ask before the texts of several photos are replaced.
    pub(crate) fn ui_description_question(&mut self, ctx: &egui::Context) {
        let localization = self.localization.clone();
        let Some(change) = &self.library.descriptions.question else {
            return;
        };
        let name = change
            .field
            .name_in_text(&self.library.library, &localization);
        let count = change.ids.len();
        let (verb, title) = if change.value.trim().is_empty() {
            let args = MessageArgs::new()
                .with("field", name.as_str())
                .with("count", count);
            (
                localization.text(MessageId::ActionRemove),
                localization.format(MessageId::LibraryRemoveFieldQuestion, &args),
            )
        } else {
            let args = MessageArgs::new()
                .with("field", name.as_str())
                .with("count", count);
            (
                localization.text(MessageId::ActionReplace),
                localization.format(MessageId::LibraryReplaceFieldQuestion, &args),
            )
        };
        let text = localization.text(MessageId::LibraryDescriptionQuestionText);
        let Some(answer) = ui_confirm_localized(ctx, &localization, &title, &text, &verb) else {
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
        let localization = self.localization.clone();
        let template = &mut self.settings.description_template;
        let mut is_changed = false;
        ui.weak(localization.text(MessageId::LibraryTemplateAddedHint));
        egui::Grid::new("template").num_columns(2).show(ui, |ui| {
            for (key, text, hint) in [
                (
                    "creator",
                    &mut template.creator,
                    MessageId::LibraryYourNameHint,
                ),
                (
                    "copyright",
                    &mut template.copyright,
                    MessageId::LibraryCopyrightHint,
                ),
            ] {
                // The salt is a stable key, not the translated label.
                let args = MessageArgs::new().with("field", key);
                ui.label(localization.format(MessageId::LibraryDescriptionField, &args));
                let field = egui::TextEdit::singleline(text).hint_text(localization.text(hint));
                is_changed |= ui.add(field.id_salt(key)).lost_focus();
                ui.end_row();
            }
        });
        ui.weak(localization.text(MessageId::LibraryYearHint));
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
                return self.show_message_error(MessageId::ErrorFindPhotosWithoutMetadata, &e);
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
            Err(e) => self.show_task_error(MessageId::ErrorReadPhotosMetadata, e.as_ref()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_names_keep_their_english_text() {
        let localization = Localizer::bootstrap();
        let library = Library::default();
        let name = |field: Field| field.name(&library, &localization);
        assert_eq!(name(Field::Text(DescriptionText::Title)), "Title");
        assert_eq!(name(Field::Text(DescriptionText::Caption)), "Caption");
        assert_eq!(name(Field::Text(DescriptionText::Creator)), "Creator");
        assert_eq!(name(Field::Text(DescriptionText::Copyright)), "Copyright");
        // GPS is a technical token.
        assert_eq!(name(Field::Location), "GPS");
        // A custom field without a definition uses the fallback name.
        assert_eq!(name(Field::Custom(CustomFieldId::new())), "Custom field");
    }

    #[test]
    fn changed_field_status_uses_render_time_descriptors() {
        let localization = Localizer::bootstrap();
        let text = |field, name| {
            let args = description_change_args(field, name, 2);
            localization.format(MessageId::StatusDescriptionChanged, &args)
        };
        assert_eq!(
            text(Field::Text(DescriptionText::Title), None),
            "Title changed: 2 photos"
        );
        assert_eq!(text(Field::Location, None), "GPS changed: 2 photos");
        assert_eq!(
            text(Field::Custom(CustomFieldId::new()), Some("Client")),
            "Client changed: 2 photos"
        );
        assert_eq!(
            text(Field::Custom(CustomFieldId::new()), None),
            "Custom field changed: 2 photos"
        );
    }

    #[test]
    fn field_names_in_text_keep_their_english_text() {
        let localization = Localizer::bootstrap();
        let library = Library::default();
        let name = |field: Field| field.name_in_text(&library, &localization);
        assert_eq!(name(Field::Text(DescriptionText::Title)), "title");
        assert_eq!(name(Field::Text(DescriptionText::Caption)), "caption");
        assert_eq!(name(Field::Text(DescriptionText::Creator)), "creator");
        assert_eq!(name(Field::Text(DescriptionText::Copyright)), "copyright");
        assert_eq!(name(Field::Location), "GPS location");
        assert_eq!(name(Field::Custom(CustomFieldId::new())), "“Custom field”");
    }
}
