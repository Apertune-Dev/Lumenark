//! The list of custom metadata fields on the Metadata page of the settings.

use std::collections::HashSet;

use eframe::egui;
use lumenark_core::CustomFieldId;
use lumenark_services::{Library, ServiceError};

use crate::app::LumenarkApp;
use crate::library::view::photo_count;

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
    /// Why the last change failed.
    error: Option<String>,
}

impl CustomFieldEditor {
    /// The library changed. What the user is typing stays.
    pub fn invalidate(&mut self) {
        self.is_outdated = true;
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

    fn ui(&mut self, ui: &mut egui::Ui) -> Option<Action> {
        let mut action = None;
        let rows = self.rows.as_deref_mut().unwrap_or_default();
        for row in rows {
            action = ui.horizontal(|ui| ui_row(ui, row)).inner.or(action);
        }
        ui.horizontal(|ui| {
            let field = egui::TextEdit::singleline(&mut self.new_name)
                .id_salt("new custom field")
                .hint_text("Name of a new field")
                .desired_width(200.0);
            let field = ui.add(field);
            let is_entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let name = self.new_name.trim();
            let add = ui.add_enabled(!name.is_empty(), egui::Button::new("Add"));
            if (add.clicked() || is_entered) && !name.is_empty() {
                action = Some(Action::Create(name.to_string()));
                // For the next field.
                field.request_focus();
            }
        });
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        action
    }
}

fn ui_row(ui: &mut egui::Ui, row: &mut Row) -> Option<Action> {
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
        "Delete this field"
    } else {
        "Photos or templates use this field, or did once. You can only rename it."
    };
    let delete = ui.add_enabled(row.is_deletable, egui::Button::new("✖").small());
    let delete = delete.on_hover_text(hint).on_disabled_hover_text(hint);
    if delete.clicked() {
        action = Some(Action::Delete(row.id));
    }
    let used = match row.photos {
        0 => "Not used".into(),
        count => photo_count(count),
    };
    match &row.source {
        Some(source) => ui.weak(format!("{used}, from {source}")),
        None => ui.weak(used),
    };
    action
}

impl LumenarkApp {
    pub(crate) fn ui_custom_fields(&mut self, ui: &mut egui::Ui) {
        ui.weak(
            "Fields for information that has no other place, such as a client or a job number. Fill \
             them in next to the photos in the Library. They are also part of XMP sidecars, and of \
             exports with all metadata.",
        );
        ui.add_space(4.0);
        // Another module may be open since the start.
        self.reload_library();
        let Some(catalog) = &self.catalog else {
            ui.weak("The library is not available.");
            return;
        };
        let editor = &mut self.library.custom_field_editor;
        if editor.needs_reading() {
            match catalog.deletable_custom_fields() {
                Ok(deletable) => editor.load(&self.library.library, &deletable),
                Err(e) => editor.error = Some(e.to_string()),
            }
        }
        if let Some(action) = editor.ui(ui) {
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
                self.show_status(error);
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
        let editor = &mut self.library.custom_field_editor;
        editor.error = result.as_ref().err().map(ServiceError::to_string);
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
