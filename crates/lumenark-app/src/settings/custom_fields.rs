//! The list of custom metadata fields on the Metadata page of the settings.

use std::collections::HashSet;

use eframe::egui;
use lumenark_core::CustomFieldId;
use lumenark_services::{Library, ServiceError};

use crate::app::{LumenarkApp, custom_metadata_error_status};
use crate::library::view::photo_count_localized;
use crate::localization::{Localizer, MessageArgs, MessageId, StatusMessage};

struct Row {
    id: CustomFieldId,
    /// What the user sees and types.
    text: String,
    stored: String,
    /// Where the field comes from, if the user did not create it here.
    source: Option<String>,
    /// How many photos have a value.
    photos: usize,
    is_deletable: bool,
}

/// What the user is about to change.
enum Action {
    Create(String),
    Rename(CustomFieldId, String),
    Delete(CustomFieldId),
}

/// The fields as they are shown. A new name is stored when the user leaves it.
#[derive(Default)]
pub(crate) struct CustomFieldEditor {
    /// `None` until the page is open.
    rows: Option<Vec<Row>>,
    is_outdated: bool,
    new_name: String,
    /// Why the last change failed, with its stable source for re-rendering.
    error: Option<StatusMessage>,
}

impl CustomFieldEditor {
    /// The library changed. What the user is typing stays.
    pub fn invalidate(&mut self) {
        self.is_outdated = true;
    }

    /// Re-render only the owned problem cache. Rows and drafts are untouched.
    pub fn reload_localization(&mut self, localization: &Localizer) {
        if let Some(error) = &mut self.error {
            error.reload(localization);
        }
    }

    fn needs_reading(&self) -> bool {
        let is_typing = |rows: &Vec<Row>| rows.iter().any(|row| row.text != row.stored);
        match &self.rows {
            Some(rows) => self.is_outdated && !is_typing(rows),
            None => true,
        }
    }

    fn load(&mut self, library: &Library, deletable: &HashSet<CustomFieldId>) {
        let rows = library.custom_fields().iter().map(|field| Row {
            id: field.id,
            text: field.name.clone(),
            stored: field.name.clone(),
            source: (field.label() != field.name).then(|| field.namespace.clone()),
            photos: library.count_with_custom_field(field.id),
            is_deletable: deletable.contains(&field.id),
        });
        self.rows = Some(rows.collect());
        self.is_outdated = false;
    }

    fn ui(&mut self, ui: &mut egui::Ui, localization: &Localizer) -> Option<Action> {
        let mut action = None;
        let rows = self.rows.as_deref_mut().unwrap_or_default();
        for row in rows {
            action = ui
                .horizontal(|ui| ui_row(ui, row, localization))
                .inner
                .or(action);
        }
        ui.horizontal(|ui| {
            let field = egui::TextEdit::singleline(&mut self.new_name)
                .id_salt("new custom field")
                .hint_text(localization.text(MessageId::CustomFieldNewNameHint))
                .desired_width(200.0);
            let field = ui.add(field);
            let is_entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let name = self.new_name.trim();
            let add = ui.add_enabled(
                !name.is_empty(),
                egui::Button::new(localization.text(MessageId::ActionAdd)),
            );
            if (add.clicked() || is_entered) && !name.is_empty() {
                action = Some(Action::Create(name.to_string()));
                // For the next field.
                field.request_focus();
            }
        });
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error.text());
        }
        action
    }
}

/// Complete count/source presentation, including the distinct zero wording.
fn usage_text(localization: &Localizer, photos: usize, source: Option<&str>) -> String {
    match (photos, source) {
        (0, None) => localization.text(MessageId::CustomFieldNotUsed),
        (0, Some(source)) => {
            let args = MessageArgs::new().with("source", source);
            localization.format(MessageId::CustomFieldNotUsedFromSource, &args)
        }
        (count, None) => photo_count_localized(localization, count),
        (count, Some(source)) => {
            let args = MessageArgs::new()
                .with("count", count)
                .with("source", source);
            localization.format(MessageId::CustomFieldUsedFromSource, &args)
        }
    }
}

fn ui_row(ui: &mut egui::Ui, row: &mut Row, localization: &Localizer) -> Option<Action> {
    let mut action = None;
    let field = egui::TextEdit::singleline(&mut row.text)
        .id_salt(row.id)
        .desired_width(200.0);
    if ui.add(field).lost_focus() && row.text != row.stored {
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            row.text.clone_from(&row.stored);
        } else {
            action = Some(Action::Rename(row.id, row.text.clone()));
        }
    }
    let hint = if row.is_deletable {
        localization.text(MessageId::CustomFieldDeleteHint)
    } else {
        localization.text(MessageId::CustomFieldDeleteDisabledHint)
    };
    let delete = ui.add_enabled(row.is_deletable, egui::Button::new("✖").small());
    let delete = delete
        .on_hover_text(hint.clone())
        .on_disabled_hover_text(hint);
    if delete.clicked() {
        action = Some(Action::Delete(row.id));
    }
    ui.weak(usage_text(localization, row.photos, row.source.as_deref()));
    action
}

impl LumenarkApp {
    pub(crate) fn ui_custom_fields(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        ui.weak(localization.text(MessageId::CustomFieldsDescription));
        ui.add_space(4.0);
        // Another module may be open since the start.
        self.reload_library();
        let Some(catalog) = &self.catalog else {
            ui.weak(localization.text(MessageId::CustomFieldsLibraryUnavailable));
            return;
        };
        let editor = &mut self.library.custom_field_editor;
        if editor.needs_reading() {
            match catalog.deletable_custom_fields() {
                Ok(deletable) => editor.load(&self.library.library, &deletable),
                Err(e) => {
                    let error = ServiceError::Catalog(e);
                    editor.error = Some(custom_metadata_error_status(&localization, &error));
                }
            }
        }
        if let Some(action) = editor.ui(ui, &localization) {
            self.change_custom_field(action);
        }
    }

    /// Store a new name that the user typed before the page was closed.
    pub(crate) fn finish_custom_fields(&mut self) {
        let editor = &mut self.library.custom_field_editor;
        editor.error = None;
        let Some(rows) = editor.rows.take() else {
            return;
        };
        for row in rows.into_iter().filter(|row| row.text != row.stored) {
            self.change_custom_field(Action::Rename(row.id, row.text));
            if let Some(error) = self.library.custom_field_editor.error.take() {
                // The legacy page-exit path presented this as a non-error
                // status. Keep that kind without flattening the localized source.
                self.show_status_message(error.with_error_kind(false));
            }
        }
    }

    fn change_custom_field(&mut self, action: Action) {
        let Some(catalog) = &self.catalog else { return };
        let library = &mut self.library.library;
        let is_new = matches!(action, Action::Create(_));
        let result = match action {
            Action::Create(name) => library.create_custom_field(catalog, &name).map(|_| ()),
            Action::Rename(id, name) => library.rename_custom_field(catalog, id, &name),
            Action::Delete(id) => library.delete_custom_field(catalog, id),
        };
        let localization = self.localization.clone();
        let editor = &mut self.library.custom_field_editor;
        editor.error = result
            .as_ref()
            .err()
            .map(|error| custom_metadata_error_status(&localization, error));
        if result.is_ok() {
            if is_new {
                editor.new_name.clear();
            }
            // Also shows the names next to the photos.
            editor.rows = None;
            self.library.refresh();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_messages_preserve_exact_counts_sources_and_raw_namespaces() {
        let localization = Localizer::bootstrap();
        assert_eq!(usage_text(&localization, 0, None), "Not used");
        assert_eq!(usage_text(&localization, 1, None), "1 photo");
        assert_eq!(usage_text(&localization, 2, None), "2 photos");
        assert_eq!(usage_text(&localization, 1000, None), "1000 photos");
        assert_eq!(
            usage_text(&localization, 0, Some("com.example")),
            "Not used, from com.example"
        );
        assert_eq!(
            usage_text(&localization, 1, Some("com.example")),
            "1 photo, from com.example"
        );
        assert_eq!(
            usage_text(&localization, 2, Some("com.example")),
            "2 photos, from com.example"
        );
        assert_eq!(
            usage_text(&localization, 1000, Some("raw Namespace")),
            "1000 photos, from raw Namespace"
        );
    }
}
