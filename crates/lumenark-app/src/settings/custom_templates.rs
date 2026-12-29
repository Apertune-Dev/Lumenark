//! Templates for custom metadata fields, on the Metadata page of the settings.

use eframe::egui;
use lumenark_core::{
    CustomFieldDefinition, CustomFieldId, CustomMetadataTemplate, CustomTemplateId,
    CustomTemplateValue,
};

use crate::app::{LumenarkApp, custom_metadata_error_status};
use crate::localization::{Localizer, MessageId, StatusMessage};

/// A template while the user changes it.
struct Draft {
    id: CustomTemplateId,
    is_new: bool,
    name: String,
    /// Empty if the template does not fill in the field.
    values: Vec<(CustomFieldId, String)>,
}

impl Draft {
    fn new(template: &CustomMetadataTemplate, is_new: bool) -> Self {
        let values = template.values.iter();
        Self {
            id: template.id,
            is_new,
            name: template.name.clone(),
            values: values.map(|v| (v.field_id, v.value.clone())).collect(),
        }
    }

    fn template(&self) -> CustomMetadataTemplate {
        let values = self.values.iter().filter(|(_, v)| !v.trim().is_empty());
        CustomMetadataTemplate {
            id: self.id,
            name: self.name.clone(),
            values: values
                .map(|(field_id, value)| CustomTemplateValue {
                    field_id: *field_id,
                    value: value.clone(),
                })
                .collect(),
        }
    }

    /// The text for a field, which can be newer than the draft.
    fn value(&mut self, field: CustomFieldId) -> &mut String {
        let position = self.values.iter().position(|(id, _)| *id == field);
        let position = position.unwrap_or_else(|| {
            self.values.push((field, String::new()));
            self.values.len() - 1
        });
        &mut self.values[position].1
    }

    fn ui(
        &mut self,
        ui: &mut egui::Ui,
        fields: &[CustomFieldDefinition],
        localization: &Localizer,
    ) -> Option<Action> {
        let mut action = None;
        egui::Grid::new("custom template")
            .num_columns(2)
            .show(ui, |ui| {
                ui.label(localization.text(MessageId::SettingsNameLabel));
                let name = egui::TextEdit::singleline(&mut self.name)
                    .hint_text(localization.text(MessageId::CustomTemplateNameHint));
                ui.add(name.id_salt("template name").desired_width(f32::INFINITY));
                ui.end_row();
                for field in fields {
                    // The field name and namespace are raw user/domain data.
                    ui.label(field.label());
                    let value = egui::TextEdit::singleline(self.value(field.id));
                    let value = value
                        .id_salt(field.id)
                        .hint_text(localization.text(MessageId::CustomTemplateValueHint));
                    ui.add(value.desired_width(f32::INFINITY));
                    ui.end_row();
                }
            });
        // This reuses the exact existing literal-{year} source message. Stored
        // template values never pass through Fluent.
        ui.weak(localization.text(MessageId::LibraryYearHint));
        ui.horizontal(|ui| {
            let has_values = self.values.iter().any(|(_, v)| !v.trim().is_empty());
            let is_complete = has_values && !self.name.trim().is_empty();
            let save = ui.add_enabled(
                is_complete,
                egui::Button::new(localization.text(MessageId::CustomTemplateSave)),
            );
            let hint = localization.text(MessageId::CustomTemplateSaveDisabledHint);
            if save.on_disabled_hover_text(hint).clicked() {
                action = Some(Action::Save);
            }
            if ui
                .button(localization.text(MessageId::DialogCancel))
                .clicked()
            {
                action = Some(Action::Cancel);
            }
        });
        action
    }
}

enum Action {
    Edit(Draft),
    Save,
    Cancel,
    Delete(CustomTemplateId),
}

#[derive(Default)]
pub(crate) struct CustomTemplateEditor {
    draft: Option<Draft>,
    /// Why the last change failed, with its stable source for re-rendering.
    error: Option<StatusMessage>,
}

impl CustomTemplateEditor {
    /// Re-render only the owned problem cache. The open draft is untouched.
    pub fn reload_localization(&mut self, localization: &Localizer) {
        if let Some(error) = &mut self.error {
            error.reload(localization);
        }
    }
}

impl LumenarkApp {
    pub(crate) fn ui_custom_templates(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        ui.weak(localization.text(MessageId::CustomTemplatesDescription));
        ui.add_space(4.0);
        let library = &self.library.library;
        let editor = &mut self.library.custom_template_editor;
        if library.custom_fields().is_empty() {
            ui.weak(localization.text(MessageId::CustomTemplatesAddFieldFirst));
            return;
        }
        let mut action = None;
        for template in library.custom_templates() {
            let draft = editor.draft.as_mut();
            if let Some(draft) = draft.filter(|draft| draft.id == template.id) {
                let frame = egui::Frame::group(ui.style());
                let clicked = frame.show(ui, |ui| {
                    draft.ui(ui, library.custom_fields(), &localization)
                });
                action = clicked.inner.or(action);
                continue;
            }
            ui.horizontal(|ui| {
                let hint = localization.text(MessageId::CustomTemplateEditHint);
                if ui
                    .button(localization.text(MessageId::CustomTemplateEdit))
                    .on_hover_text(hint)
                    .clicked()
                {
                    action = Some(Action::Edit(Draft::new(template, false)));
                }
                let hint = localization.text(MessageId::CustomTemplateDeleteHint);
                if ui.small_button("✖").on_hover_text(hint).clicked() {
                    action = Some(Action::Delete(template.id));
                }
                // Template names are raw user data, not translated labels.
                ui.label(&template.name);
            });
        }
        match &mut editor.draft {
            Some(draft) if draft.is_new => {
                let frame = egui::Frame::group(ui.style());
                let clicked = frame.show(ui, |ui| {
                    draft.ui(ui, library.custom_fields(), &localization)
                });
                action = clicked.inner.or(action);
            }
            Some(_) => {}
            None => {
                if ui
                    .button(localization.text(MessageId::CustomTemplateNew))
                    .clicked()
                {
                    let template = CustomMetadataTemplate::new("");
                    action = Some(Action::Edit(Draft::new(&template, true)));
                }
            }
        }
        if let Some(error) = &editor.error {
            ui.colored_label(ui.visuals().error_fg_color, error.text());
        }
        if let Some(action) = action {
            self.change_custom_template(action);
        }
    }

    fn change_custom_template(&mut self, action: Action) {
        let Some(catalog) = &self.catalog else { return };
        let library = &mut self.library.library;
        let localization = self.localization.clone();
        let editor = &mut self.library.custom_template_editor;
        let result = match action {
            Action::Edit(draft) => {
                editor.draft = Some(draft);
                Ok(())
            }
            Action::Cancel => {
                editor.draft = None;
                Ok(())
            }
            Action::Save => match &editor.draft {
                Some(draft) => library.save_custom_template(catalog, &draft.template()),
                None => Ok(()),
            }
            .map(|()| editor.draft = None),
            Action::Delete(id) => library.delete_custom_template(catalog, id),
        };
        editor.error = result
            .as_ref()
            .err()
            .map(|error| custom_metadata_error_status(&localization, error));
        // Fields of templates cannot be deleted.
        self.library.custom_field_editor.invalidate();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_draft_contains_only_filled_fields() {
        let [client, job] = [CustomFieldId::new(), CustomFieldId::new()];
        let mut template = CustomMetadataTemplate::new("Studio");
        template.values.push(CustomTemplateValue {
            field_id: client,
            value: "Acme".into(),
        });
        let mut draft = Draft::new(&template, false);
        assert_eq!(draft.value(job), "");
        assert_eq!(draft.template(), template);
        draft.value(client).clear();
        *draft.value(job) = "42".into();
        let changed = draft.template();
        assert_eq!(changed.id, template.id);
        assert_eq!(changed.values.len(), 1);
        assert_eq!(changed.values[0].field_id, job);
    }

    #[test]
    fn year_hint_and_raw_template_syntax_stay_distinct() {
        let localization = Localizer::bootstrap();
        assert_eq!(
            localization.text(MessageId::LibraryYearHint),
            "{year} is the year in which a photo was taken."
        );
        let template = CustomMetadataTemplate {
            id: CustomTemplateId::new(),
            name: "Raw {year} name".into(),
            values: vec![CustomTemplateValue {
                field_id: CustomFieldId::new(),
                value: "© {year}  Example".into(),
            }],
        };
        let draft = Draft::new(&template, false);
        assert_eq!(draft.template(), template);
        assert_eq!(
            template.render(Some(2026)).next().unwrap().1,
            "© 2026 Example"
        );
    }
}
