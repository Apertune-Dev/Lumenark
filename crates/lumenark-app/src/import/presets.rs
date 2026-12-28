//! Choosing the edits and keywords of photos that will be imported.

use eframe::egui;
use lumenark_core::{CustomMetadataTemplate, CustomTemplateId};
#[cfg(not(windows))]
use lumenark_services::NewPhotoOptions;
use lumenark_services::{
    CopiedAdjustments, DevelopPreset, ImportPreset, PresetStore, ServiceError, StartingEdits,
    parse_keywords,
};

use crate::import::view::{import_error, with_english_localizer};
use crate::localization::{Localizer, MessageId, StatusMessage};

/// What new photos get. Not remembered, because keywords of another client would be easy to miss.
#[derive(Default, Clone)]
pub(crate) struct NewPhotoChoice {
    pub edits: StartingEdits,
    keywords: String,
    /// Fills in custom fields.
    pub custom_template: Option<CustomTemplateId>,
    /// The name for a new import preset, while the user enters it.
    preset_name: Option<String>,
    /// Why the presets could not be saved, retained for re-rendering.
    error: Option<StatusMessage>,
}

impl NewPhotoChoice {
    pub fn keywords(&self) -> Vec<Vec<String>> {
        parse_keywords(&self.keywords)
    }

    pub fn adjustments(
        &self,
        presets: &PresetStore<DevelopPreset>,
    ) -> Result<Option<CopiedAdjustments>, ServiceError> {
        self.edits.adjustments(presets)
    }

    /// The choices for a folder that is watched already.
    #[cfg(not(windows))]
    pub fn options(
        &self,
        presets: &PresetStore<DevelopPreset>,
    ) -> Result<NewPhotoOptions, ServiceError> {
        Ok(NewPhotoOptions {
            adjustments: self.adjustments(presets)?,
            keywords: self.keywords(),
            custom_template: self.custom_template,
            copies_previous: self.edits == StartingEdits::Previous,
        })
    }

    fn is_empty(&self) -> bool {
        self.edits == StartingEdits::None
            && self.keywords().is_empty()
            && self.custom_template.is_none()
    }

    fn apply(&mut self, preset: &ImportPreset) {
        self.edits = preset.edits.clone();
        self.keywords.clone_from(&preset.keywords);
        self.custom_template = preset.custom_template;
    }

    /// Name of the preset with the current choices.
    fn current_preset(&self, presets: &PresetStore<ImportPreset>) -> Option<String> {
        let is_current = |preset: &&ImportPreset| {
            preset.edits == self.edits
                && parse_keywords(&preset.keywords) == self.keywords()
                && preset.custom_template == self.custom_template
        };
        let preset = presets.presets().iter().find(is_current)?;
        Some(preset.name.clone())
    }

    /// Compatibility entry point for the not-yet-migrated Tether view.
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        develop_presets: &PresetStore<DevelopPreset>,
        import_presets: &mut PresetStore<ImportPreset>,
        templates: &[CustomMetadataTemplate],
        is_watched: bool,
    ) {
        with_english_localizer(|localization| {
            self.ui_localized(
                ui,
                develop_presets,
                import_presets,
                templates,
                is_watched,
                localization,
            );
        });
    }

    /// `is_watched` is whether there can be a previous photo.
    pub fn ui_localized(
        &mut self,
        ui: &mut egui::Ui,
        develop_presets: &PresetStore<DevelopPreset>,
        import_presets: &mut PresetStore<ImportPreset>,
        templates: &[CustomMetadataTemplate],
        is_watched: bool,
        localization: &Localizer,
    ) {
        if let Some(error) = &mut self.error {
            error.reload(localization);
        }
        ui.strong(localization.text(MessageId::ImportNewPhotos));
        egui::Grid::new("new photos")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                ui.label(localization.text(MessageId::ImportPreset));
                self.ui_import_presets(ui, import_presets, is_watched, localization);
                ui.end_row();
                ui.label(localization.text(MessageId::ImportEdits));
                self.ui_edits(ui, develop_presets, is_watched, localization);
                ui.end_row();
                ui.label(localization.text(MessageId::ImportKeywords));
                let field = egui::TextEdit::singleline(&mut self.keywords)
                    .hint_text(localization.text(MessageId::ImportKeywordsExampleHint))
                    .desired_width(f32::INFINITY);
                ui.add(field)
                    .on_hover_text(localization.text(MessageId::ImportKeywordsSeparatorHint));
                ui.end_row();
                if !templates.is_empty() || self.custom_template.is_some() {
                    ui.label(localization.text(MessageId::ImportMetadata));
                    self.ui_custom_template(ui, templates, localization);
                    ui.end_row();
                }
            });
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error.text());
        }
    }

    fn ui_custom_template(
        &mut self,
        ui: &mut egui::Ui,
        templates: &[CustomMetadataTemplate],
        localization: &Localizer,
    ) {
        let selected = self.custom_template.map(|id| {
            let template = templates.iter().find(|template| template.id == id);
            template.map_or_else(
                || localization.text(MessageId::ImportTemplateDeleted),
                |template| template.name.clone(),
            )
        });
        egui::ComboBox::from_id_salt("custom template")
            .selected_text(selected.unwrap_or_else(|| localization.text(MessageId::ImportNone)))
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut self.custom_template,
                    None,
                    localization.text(MessageId::ImportNone),
                );
                for template in templates {
                    let value = Some(template.id);
                    ui.selectable_value(&mut self.custom_template, value, &template.name);
                }
            })
            .response
            .on_hover_text(localization.text(MessageId::ImportCustomTemplateHint));
    }

    fn ui_edits(
        &mut self,
        ui: &mut egui::Ui,
        presets: &PresetStore<DevelopPreset>,
        is_watched: bool,
        localization: &Localizer,
    ) {
        let selected = match &self.edits {
            StartingEdits::None => localization.text(MessageId::ImportNone),
            StartingEdits::Previous => localization.text(MessageId::ImportSameAsPrevious),
            StartingEdits::Preset(name) => name.clone(),
        };
        egui::ComboBox::from_id_salt("starting edits")
            .selected_text(selected)
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut self.edits,
                    StartingEdits::None,
                    localization.text(MessageId::ImportNone),
                );
                if is_watched {
                    let text = localization.text(MessageId::ImportSameAsPrevious);
                    ui.selectable_value(&mut self.edits, StartingEdits::Previous, text)
                        .on_hover_text(localization.text(MessageId::ImportPreviousEditsHint));
                }
                if presets.presets().is_empty() {
                    ui.weak(localization.text(MessageId::ImportNoDevelopPresets));
                }
                for preset in presets.presets() {
                    let edits = StartingEdits::Preset(preset.name.clone());
                    ui.selectable_value(&mut self.edits, edits, &preset.name);
                }
            });
    }

    fn ui_import_presets(
        &mut self,
        ui: &mut egui::Ui,
        presets: &mut PresetStore<ImportPreset>,
        is_watched: bool,
        localization: &Localizer,
    ) {
        ui.horizontal(|ui| {
            if self.preset_name.is_some() {
                return self.ui_save(ui, presets, localization);
            }
            let current = self.current_preset(presets);
            egui::ComboBox::from_id_salt("import preset")
                .selected_text(
                    current
                        .clone()
                        .unwrap_or_else(|| localization.text(MessageId::ImportNone)),
                )
                .width((ui.available_width() - 110.0).max(80.0))
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(self.is_empty(), localization.text(MessageId::ImportNone))
                        .clicked()
                    {
                        *self = Self::default();
                    }
                    for preset in presets.presets() {
                        let is_usable = is_watched || preset.edits != StartingEdits::Previous;
                        let is_current = current.as_ref() == Some(&preset.name);
                        let button = egui::Button::selectable(is_current, &preset.name);
                        let button = ui.add_enabled(is_usable, button).on_disabled_hover_text(
                            localization.text(MessageId::ImportOnlyWatchedFolder),
                        );
                        if button.clicked() {
                            self.apply(preset);
                        }
                    }
                });
            match current {
                Some(name) => {
                    if ui
                        .button(localization.text(MessageId::ImportDelete))
                        .on_hover_text(localization.text(MessageId::ImportDeletePresetHint))
                        .clicked()
                    {
                        presets.remove(&name);
                        self.save(presets, localization);
                    }
                }
                None => {
                    let button =
                        egui::Button::new(localization.text(MessageId::ImportSaveEllipsis));
                    let button = ui.add_enabled(!self.is_empty(), button);
                    if button
                        .on_hover_text(localization.text(MessageId::ImportSavePresetHint))
                        .clicked()
                    {
                        self.preset_name = Some(String::new());
                    }
                }
            }
        });
    }

    /// Ask for the name of a new preset.
    fn ui_save(
        &mut self,
        ui: &mut egui::Ui,
        presets: &mut PresetStore<ImportPreset>,
        localization: &Localizer,
    ) {
        let Some(name) = &mut self.preset_name else {
            return;
        };
        let width = (ui.available_width() - 130.0).max(80.0);
        let field = egui::TextEdit::singleline(name)
            .hint_text(localization.text(MessageId::ImportPresetNameHint));
        let field = ui.add(field.desired_width(width));
        let is_confirmed = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let name = name.trim().to_string();
        let text = localization.text(if presets.find(&name).is_some() {
            MessageId::ImportActionReplace
        } else {
            MessageId::ImportActionSave
        });
        let button = ui.add_enabled(!name.is_empty(), egui::Button::new(text));
        if button.clicked() || (is_confirmed && !name.is_empty()) {
            presets.upsert(ImportPreset {
                name,
                edits: self.edits.clone(),
                keywords: self.keywords.trim().to_string(),
                custom_template: self.custom_template,
            });
            self.save(presets, localization);
            self.preset_name = None;
        } else if ui
            .button(localization.text(MessageId::DialogCancel))
            .clicked()
        {
            self.preset_name = None;
        }
    }

    fn save(&mut self, presets: &PresetStore<ImportPreset>, localization: &Localizer) {
        let result = presets.save();
        self.error = result
            .err()
            .map(|e| import_error(localization, MessageId::ImportSavePresetsError, &e));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_current_preset() {
        let mut presets = PresetStore::load("/missing/import-presets.json".into());
        let preset = ImportPreset {
            name: "Studio".into(),
            edits: StartingEdits::Previous,
            keywords: "a, b".into(),
            custom_template: None,
        };
        presets.upsert(preset.clone());
        let mut choice = NewPhotoChoice::default();
        assert!(choice.is_empty());
        assert_eq!(choice.current_preset(&presets), None);
        choice.apply(&preset);
        choice.keywords = "a,b,".into();
        assert_eq!(choice.current_preset(&presets).as_deref(), Some("Studio"));
        choice.edits = StartingEdits::None;
        assert_eq!(choice.current_preset(&presets), None);
    }

    #[test]
    fn save_error_uses_the_localized_wrapper_and_owned_details() {
        let localization = Localizer::bootstrap();
        let presets = PresetStore::<ImportPreset>::empty();
        let mut choice = NewPhotoChoice::default();
        choice.save(&presets, &localization);
        let error = choice.error.as_ref().unwrap();
        assert_eq!(
            error.text(),
            "Failed to save presets: an in-memory preset store has no output path"
        );
    }
}
