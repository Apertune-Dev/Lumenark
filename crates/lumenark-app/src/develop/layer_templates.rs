//! Saving layers as templates, and using them in other photos.

use std::collections::HashMap;
use std::path::PathBuf;

use eframe::egui;
use lumenark_core::{ImageId, LayerId};
use lumenark_services::{
    LAYER_TEMPLATE_EXTENSION, LayerTemplate, MaskDoubt, PlacedLayers, PresetStore, TemplateJob,
    TemplateReport, add_placed_layers, export_templates, finish_template, import_templates,
};

use crate::app::{LumenarkApp, layer_templates_path};
use crate::develop::edit_presets::presence;
use crate::develop::preset_dialog::{PresetChange, ui_manage_presets};
use crate::library::view::{LibraryView, PhotoAction};
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::tasks::{TaskError, TaskResult};

pub(crate) struct LayerTemplates {
    store: PresetStore<LayerTemplate>,
    dialog: Option<Dialog>,
    /// Masks from templates that the user has not checked yet, also in photos that are not
    /// open.
    doubts: HashMap<LayerId, MaskDoubt>,
}

enum Dialog {
    Save {
        name: String,
        only_selected: bool,
        has_focus: bool,
    },
    Manage {
        /// The old and the new name of the template that is renamed.
        renamed: Option<(String, String)>,
    },
}

/// What the user chose in a dialog.
enum Choice {
    Save { name: String, only_selected: bool },
    Change(PresetChange),
    File(FileChoice),
}

enum FileChoice {
    Import,
    Export(Vec<String>),
}

impl LayerTemplates {
    pub(crate) fn load() -> Self {
        Self {
            store: PresetStore::load(layer_templates_path()),
            dialog: None,
            doubts: HashMap::new(),
        }
    }

    /// The masks of two layers were exchanged.
    pub(crate) fn exchange_doubts(&mut self, a: LayerId, b: LayerId) {
        let doubts = [a, b].map(|layer| self.doubts.remove(&layer));
        let moved = [b, a].into_iter().zip(doubts);
        self.doubts
            .extend(moved.filter_map(|(layer, doubt)| Some((layer, doubt?))));
    }

    pub(crate) fn names(&self) -> Vec<String> {
        let templates = self.store.presets().iter();
        templates.map(|template| template.name.clone()).collect()
    }
}

/// The stable select key of a mask doubt for the app messages. This is a
/// stable identifier, not display text.
fn doubt_key(doubt: MaskDoubt) -> &'static str {
    match doubt {
        MaskDoubt::Painted => "painted",
        MaskDoubt::FoundSubject => "found-subject",
        MaskDoubt::MissingSubject => "missing-subject",
    }
}

impl LibraryView {
    /// Menu to add a template to the selected photos.
    pub(crate) fn ui_template_choice(
        &self,
        ui: &mut egui::Ui,
        localization: &Localizer,
        action: &mut Option<PhotoAction>,
    ) {
        if self.layer_templates.is_empty() {
            return;
        }
        ui.menu_button(
            localization.text(MessageId::DevelopAddLayerTemplateMenu),
            |ui| {
                for name in &self.layer_templates {
                    if ui.button(name).clicked() {
                        *action = Some(PhotoAction::ApplyTemplate(name.clone()));
                    }
                }
            },
        );
    }
}

impl LumenarkApp {
    /// Render the menu in the toolbar of the Layers panel.
    pub(crate) fn ui_template_menu(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let has_layers = self
            .session
            .as_ref()
            .is_some_and(|session| !session.graph().layers.is_empty());
        let mut file_choice = None;
        let menu = ui.menu_button(localization.text(MessageId::DevelopTemplatesMenu), |ui| {
            let mut chosen = None;
            for template in self.layer_templates.store.presets() {
                let args = MessageArgs::new().with("count", template.layer_count());
                let button = ui
                    .button(&template.name)
                    .on_hover_text(localization.format(MessageId::DevelopTemplateAddHint, &args));
                if button.clicked() {
                    chosen = Some(template.name.clone());
                }
            }
            let is_empty = self.layer_templates.store.presets().is_empty();
            if is_empty {
                ui.weak(localization.text(MessageId::DevelopNoTemplates));
            }
            ui.separator();
            let save = ui
                .add_enabled(
                    has_layers,
                    egui::Button::new(localization.text(MessageId::DevelopSaveAsTemplate)),
                )
                .on_hover_text(localization.text(MessageId::DevelopSaveAsTemplateHint))
                .on_disabled_hover_text(
                    localization.text(MessageId::DevelopSaveAsTemplateDisabledHint),
                );
            if save.clicked() {
                // The last layer is nearly always selected, which says nothing.
                let has_several = self.outermost_selected().len() > 1;
                self.ask_to_save_template(has_several);
            }
            if ui
                .button(localization.text(MessageId::DevelopActionImport))
                .clicked()
            {
                file_choice = Some(FileChoice::Import);
            }
            let export_all = ui.add_enabled(
                !is_empty,
                egui::Button::new(localization.text(MessageId::DevelopActionExportAll)),
            );
            if export_all.clicked() {
                let names = self
                    .layer_templates
                    .store
                    .presets()
                    .iter()
                    .map(|template| template.name.clone())
                    .collect();
                file_choice = Some(FileChoice::Export(names));
            }
            let manage = egui::Button::new(localization.text(MessageId::DevelopManageTemplates));
            if ui.add_enabled(!is_empty, manage).clicked() {
                self.layer_templates.dialog = Some(Dialog::Manage { renamed: None });
            }
            if let Some(name) = chosen {
                self.apply_template(ui.ctx(), &name);
            }
        });
        menu.response
            .on_hover_text(localization.text(MessageId::DevelopTemplatesMenuHint));
        match file_choice {
            Some(FileChoice::Import) => self.import_template_files(),
            Some(FileChoice::Export(names)) => self.export_template_files(&names),
            None => {}
        }
    }

    pub(crate) fn ask_to_save_template(&mut self, only_selected: bool) {
        self.layer_templates.dialog = Some(Dialog::Save {
            name: String::new(),
            only_selected,
            has_focus: false,
        });
    }

    /// Sign that the mask of a layer needs a look.
    pub(crate) fn ui_mask_doubt(&mut self, ui: &mut egui::Ui, layer: LayerId) {
        let Some(doubt) = self.layer_templates.doubts.get(&layer) else {
            return;
        };
        let localization = self.localization.clone();
        let sign = egui::RichText::new("⚠").color(ui.visuals().warn_fg_color);
        let args = MessageArgs::new().with("doubt", doubt_key(*doubt));
        let button = ui
            .add(egui::Button::new(sign).frame(false))
            .on_hover_text(localization.format(MessageId::DevelopMaskDoubtHint, &args));
        if button.clicked() {
            self.layer_templates.doubts.remove(&layer);
            self.select_layers(vec![layer]);
        }
    }

    pub(crate) fn ui_template_dialog(&mut self, ctx: &egui::Context) {
        let selected = self.outermost_selected().len();
        let all = self
            .session
            .as_ref()
            .map_or(0, |session| session.graph().layers.len());
        let Some(dialog) = &mut self.layer_templates.dialog else {
            return;
        };
        let localization = self.localization.clone();
        let store = &self.layer_templates.store;
        let mut choice = None;
        let mut is_done = false;
        let modal = egui::Modal::new(egui::Id::unique("layer templates")).show(ctx, |ui| {
            ui.set_width(380.0);
            match dialog {
                Dialog::Save {
                    name,
                    only_selected,
                    has_focus,
                } => {
                    let is_first = !std::mem::replace(has_focus, true);
                    (choice, is_done) = ui_save(
                        ui,
                        &localization,
                        store,
                        (name, only_selected),
                        (selected, all),
                        is_first,
                    );
                }
                Dialog::Manage { renamed } => {
                    ui.heading(localization.text(MessageId::DevelopLayerTemplatesTitle));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.menu_button(localization.text(MessageId::DevelopActionExport), |ui| {
                            for template in store.presets() {
                                if ui.button(&template.name).clicked() {
                                    choice = Some(Choice::File(FileChoice::Export(vec![
                                        template.name.clone(),
                                    ])));
                                    is_done = true;
                                }
                            }
                        });
                        if ui
                            .button(localization.text(MessageId::DevelopActionExportAll))
                            .clicked()
                        {
                            let names = store
                                .presets()
                                .iter()
                                .map(|template| template.name.clone())
                                .collect();
                            choice = Some(Choice::File(FileChoice::Export(names)));
                            is_done = true;
                        }
                        if ui
                            .button(localization.text(MessageId::DevelopActionImport))
                            .clicked()
                        {
                            choice = Some(Choice::File(FileChoice::Import));
                            is_done = true;
                        }
                    });
                    ui.add_space(8.0);
                    let change = ui_manage_presets(ui, &localization, store, renamed, |template| {
                        // A standalone count label beside the name, formatted for
                        // this widget; it is never embedded in a status sentence.
                        let args = MessageArgs::new().with("count", template.layer_count());
                        localization.format(MessageId::DevelopLayerCount, &args)
                    });
                    if change.is_some() {
                        choice = change.map(Choice::Change);
                    }
                    ui.add_space(8.0);
                    is_done |= ui
                        .button(localization.text(MessageId::DevelopActionClose))
                        .clicked();
                }
            }
        });
        if is_done || modal.should_close() {
            self.layer_templates.dialog = None;
        }
        match choice {
            Some(Choice::Save {
                name,
                only_selected,
            }) => self.save_template(name, only_selected),
            Some(Choice::Change(PresetChange::Rename { from, to })) => {
                if self.layer_templates.store.rename(&from, &to) {
                    let args = MessageArgs::new().with("name", to.as_str());
                    self.save_templates(MessageId::DevelopStatusTemplateRenamed, &args);
                }
            }
            Some(Choice::Change(PresetChange::Delete(name))) => {
                self.layer_templates.store.remove(&name);
                let args = MessageArgs::new().with("name", name.as_str());
                self.save_templates(MessageId::DevelopStatusTemplateDeleted, &args);
            }
            Some(Choice::File(FileChoice::Import)) => self.import_template_files(),
            Some(Choice::File(FileChoice::Export(names))) => {
                self.export_template_files(&names);
            }
            None => {}
        }
    }

    fn save_template(&mut self, name: String, only_selected: bool) {
        let ids = if only_selected {
            self.outermost_selected()
        } else {
            Vec::new()
        };
        let Some(session) = &self.session else { return };
        match LayerTemplate::from_session(name, session, &ids) {
            Ok(Some(template)) => {
                // The raw template name is an owned argument, so the saved
                // status renders again after a language change.
                let args = MessageArgs::new()
                    .with("name", template.name.as_str())
                    .to_owned();
                self.layer_templates.store.upsert(template);
                self.save_templates(MessageId::DevelopStatusTemplateSaved, &args.as_args());
            }
            Ok(None) => {
                self.show_message(MessageId::DevelopStatusNoLayersToSave, &MessageArgs::new());
            }
            Err(e) => self.show_service_error(MessageId::DevelopErrorTemplateSave, &e),
        }
    }

    fn save_templates(&mut self, id: MessageId, args: &MessageArgs) {
        self.library.layer_templates = self.layer_templates.names();
        match self.layer_templates.store.save() {
            Ok(()) => self.show_message(id, args),
            Err(e) => self.show_message_error(MessageId::DevelopErrorTemplatesSave, &e),
        }
    }

    fn import_template_files(&mut self) {
        let localization = self.localization.clone();
        let Some(path) = choose_template_file(&localization) else {
            return;
        };
        let report = match import_templates(&path, &self.layer_templates.store) {
            Ok(report) => report,
            Err(e) => return self.show_service_error(MessageId::DevelopErrorTemplatesImport, &e),
        };
        let names: Vec<String> = report
            .templates
            .iter()
            .map(|template| template.name.clone())
            .collect();
        let renamed = report.renamed;
        let needs_mask_check = report.needs_mask_check;
        for template in report.templates {
            self.layer_templates.store.upsert(template);
        }
        // The raw path and the raw final names are joined only as raw list
        // values here; no translated fragment is embedded in the status.
        let path_text = path.display().to_string();
        let names_text = names.join(", ");
        let args = MessageArgs::new()
            .with("count", names.len())
            .with("path", path_text.as_str())
            .with("renamed-kind", presence(renamed))
            .with("names", names_text.as_str())
            .with("mask-check-kind", presence(usize::from(needs_mask_check)));
        self.save_templates(MessageId::DevelopStatusTemplatesImported, &args);
    }

    fn export_template_files(&mut self, names: &[String]) {
        let templates: Vec<LayerTemplate> = names
            .iter()
            .filter_map(|name| self.layer_templates.store.find(name).cloned())
            .collect();
        if templates.len() != names.len() {
            return self.show_message(MessageId::DevelopStatusTemplateGone, &MessageArgs::new());
        }
        let default_name = if names.len() == 1 {
            names[0].as_str()
        } else {
            "layer-templates"
        };
        let localization = self.localization.clone();
        let Some(path) = choose_new_template_file(&localization, default_name) else {
            return;
        };
        match export_templates(&path, &templates) {
            Ok(()) => {
                let path_text = path.display().to_string();
                let args = MessageArgs::new()
                    .with("count", templates.len())
                    .with("path", path_text.as_str());
                self.show_message(MessageId::DevelopStatusTemplatesExported, &args);
            }
            Err(e) => self.show_service_error(MessageId::DevelopErrorTemplatesExport, &e),
        }
    }

    /// Add the layers of a template to the open photo.
    fn apply_template(&mut self, ctx: &egui::Context, name: &str) {
        let template = self.layer_templates.store.find(name);
        let Some((session, template)) = self.session.as_ref().zip(template) else {
            return;
        };
        let id = session.image_ref().id;
        match session.template_search(template) {
            Ok(search) => {
                let args = MessageArgs::new().with("name", name);
                self.show_message(MessageId::DevelopStatusAddingTemplate, &args);
                self.tasks.run(
                    ctx,
                    move || search.run(),
                    move |result| TaskResult::TemplatePlaced { id, result },
                );
            }
            Err(e) => self.show_service_error(MessageId::DevelopErrorAddLayers, &e),
        }
    }

    /// Use the layers, unless the user opened another photo.
    pub(crate) fn finish_placing_template(
        &mut self,
        id: ImageId,
        result: Result<PlacedLayers, TaskError>,
    ) {
        if self.session.as_ref().map(|s| s.image_ref().id) != Some(id) {
            return;
        }
        match result {
            Ok(placed) => {
                let missing = placed
                    .doubts
                    .iter()
                    .filter(|(_, doubt)| *doubt == MaskDoubt::MissingSubject)
                    .count();
                let check = placed.doubts.len() > missing;
                if let Some(added) = self.add_template_layers(placed) {
                    let args = MessageArgs::new()
                        .with("added", added.len())
                        .with("missing-kind", presence(missing))
                        .with("missing", missing)
                        .with("check-kind", presence(usize::from(check)));
                    self.show_message(MessageId::DevelopStatusLayersAdded, &args);
                    self.select_layers(added);
                }
            }
            Err(e) => self.show_task_error(MessageId::DevelopErrorAddLayers, e.as_ref()),
        }
    }

    /// Add layers to the open photo as a step of its history.
    fn add_template_layers(&mut self, placed: PlacedLayers) -> Option<Vec<LayerId>> {
        let session = self.session.as_mut()?;
        self.layer_templates
            .doubts
            .extend(placed.doubts.iter().copied());
        // Changes until now are a step of their own.
        session.finish_step();
        let added = add_placed_layers(session, placed);
        self.mark_edits_dirty();
        Some(added)
    }

    /// Add the layers of a template to photos of the library, on another thread.
    pub(crate) fn apply_template_to(&mut self, ctx: &egui::Context, name: &str, ids: &[ImageId]) {
        let template = self.layer_templates.store.find(name).cloned();
        let Some((catalog, template)) = self.catalog.as_ref().zip(template) else {
            return;
        };
        match TemplateJob::new(catalog, template, ids) {
            Ok(job) => {
                let args = MessageArgs::new()
                    .with("name", name)
                    .with("count", ids.len());
                self.show_message(MessageId::DevelopStatusAddingTemplateTo, &args);
                self.tasks
                    .run(ctx, move || Ok(job.run()), TaskResult::TemplatesPlaced);
            }
            Err(e) => self.show_service_error(MessageId::DevelopErrorAddLayers, &e),
        }
    }

    /// Save the layers for all photos.
    pub(crate) fn finish_placing_templates(&mut self, result: Result<TemplateReport, TaskError>) {
        let report = match result {
            Ok(report) => report,
            Err(e) => return self.show_task_error(MessageId::DevelopErrorAddLayers, e.as_ref()),
        };
        let mut failed = report.failed;
        let mut changed = 0_usize;
        let mut to_check = 0;
        for (id, placed) in report.photos {
            to_check += usize::from(!placed.doubts.is_empty());
            if self.session.as_ref().map(|s| s.image_ref().id) == Some(id) {
                self.add_template_layers(placed);
            } else {
                let Some(catalog) = &self.catalog else { return };
                let doubts = placed.doubts.clone();
                if let Err(e) = finish_template(catalog, id, placed) {
                    // For example because the photo was removed meanwhile.
                    tracing::warn!(error = %e, "Cannot save the layers of a template");
                    failed += 1;
                    continue;
                }
                self.library.thumbnails.invalidate(id);
                self.layer_templates.doubts.extend(doubts);
            }
            changed += 1;
        }
        let args = MessageArgs::new()
            .with("changed", changed)
            .with("check-kind", presence(to_check))
            .with("check", to_check)
            .with("failed-kind", presence(failed))
            .with("failed", failed);
        self.show_message(MessageId::DevelopStatusTemplatesAdded, &args);
    }
}

fn safe_template_filename(name: &str) -> String {
    let name: String = name
        .chars()
        .filter(|c| c.is_alphanumeric() || " -_".contains(*c))
        .collect();
    let name = name.trim();
    if name.is_empty() {
        "layer-template".into()
    } else {
        name.into()
    }
}

fn choose_template_file(localization: &Localizer) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(
            localization.text(MessageId::DevelopTemplateFileFilter),
            &[LAYER_TEMPLATE_EXTENSION],
        )
        .pick_file()
}

fn choose_new_template_file(localization: &Localizer, name: &str) -> Option<PathBuf> {
    let name = safe_template_filename(name);
    rfd::FileDialog::new()
        .add_filter(
            localization.text(MessageId::DevelopTemplateFileFilter),
            &[LAYER_TEMPLATE_EXTENSION],
        )
        .set_file_name(format!("{name}.{LAYER_TEMPLATE_EXTENSION}"))
        .save_file()
}

/// Returns what to save, and whether the dialog is done.
fn ui_save(
    ui: &mut egui::Ui,
    localization: &Localizer,
    store: &PresetStore<LayerTemplate>,
    (name, only_selected): (&mut String, &mut bool),
    (selected, all): (usize, usize),
    is_first: bool,
) -> (Option<Choice>, bool) {
    ui.heading(localization.text(MessageId::DevelopSaveTemplateTitle));
    ui.add_space(8.0);
    let field = egui::TextEdit::singleline(name)
        .hint_text(localization.text(MessageId::DevelopTemplateNameHint));
    let field = ui.add(field.desired_width(f32::INFINITY));
    if is_first {
        field.request_focus();
    }
    let is_entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    ui.add_space(4.0);
    if selected > 0 {
        let args = MessageArgs::new().with("count", selected);
        let label = localization.format(MessageId::DevelopTemplateOnlySelected, &args);
        ui.radio_value(only_selected, true, label);
        let args = MessageArgs::new().with("count", all);
        let label = localization.format(MessageId::DevelopTemplateWholeStack, &args);
        ui.radio_value(only_selected, false, label);
        ui.add_space(4.0);
    }
    ui.weak(localization.text(MessageId::DevelopTemplateMasksNote));
    let trimmed = name.trim();
    let is_known = store.find(trimmed).is_some();
    if is_known {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            localization.text(MessageId::DevelopTemplateReplaceWarning),
        );
    }
    ui.add_space(8.0);
    let label = if is_known {
        localization.text(MessageId::DevelopActionReplace)
    } else {
        localization.text(MessageId::DevelopActionSave)
    };
    let can_save = !trimmed.is_empty();
    let (is_saved, is_cancelled) = ui
        .horizontal(|ui| {
            let save = ui.add_enabled(can_save, egui::Button::new(label));
            (
                save.clicked(),
                ui.button(localization.text(MessageId::DialogCancel))
                    .clicked(),
            )
        })
        .inner;
    let choice = (can_save && (is_saved || is_entered)).then(|| Choice::Save {
        name: trimmed.to_string(),
        only_selected: *only_selected && selected > 0,
    });
    let is_done = choice.is_some() || is_cancelled;
    (choice, is_done)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::develop::edit_presets::tests_support::synthetic_localizer;

    fn imported(
        count: usize,
        renamed: usize,
        names: &[&str],
        mask_check: bool,
        path: &str,
    ) -> String {
        let localization = Localizer::bootstrap();
        let names_text = names.join(", ");
        let args = MessageArgs::new()
            .with("count", count)
            .with("path", path)
            .with("renamed-kind", presence(renamed))
            .with("names", names_text.as_str())
            .with("mask-check-kind", presence(usize::from(mask_check)));
        localization.format(MessageId::DevelopStatusTemplatesImported, &args)
    }

    fn layers_added(added: usize, missing: usize, check: bool) -> String {
        let localization = Localizer::bootstrap();
        let args = MessageArgs::new()
            .with("added", added)
            .with("missing-kind", presence(missing))
            .with("missing", missing)
            .with("check-kind", presence(usize::from(check)));
        localization.format(MessageId::DevelopStatusLayersAdded, &args)
    }

    fn templates_added(changed: usize, check: usize, failed: usize) -> String {
        let localization = Localizer::bootstrap();
        let args = MessageArgs::new()
            .with("changed", changed)
            .with("check-kind", presence(check))
            .with("check", check)
            .with("failed-kind", presence(failed))
            .with("failed", failed);
        localization.format(MessageId::DevelopStatusTemplatesAdded, &args)
    }

    #[test]
    fn template_filenames_are_safe_and_nonempty() {
        assert_eq!(safe_template_filename("Portrait: Sky"), "Portrait Sky");
        assert_eq!(safe_template_filename("a/b\\c"), "abc");
        assert_eq!(safe_template_filename("!!!"), "layer-template");
        assert_eq!(safe_template_filename("  "), "layer-template");
    }

    #[test]
    fn exact_english_import_report() {
        assert_eq!(
            imported(
                2,
                1,
                &["Test 2", "Second"],
                true,
                "/tmp/templates.lumtemplate"
            ),
            "Imported 2 templates from /tmp/templates.lumtemplate. Conflicts renamed; final names: Test 2, Second. Check masks marked ⚠ after applying them"
        );
        assert_eq!(
            imported(
                2,
                1,
                &["Test 2", "Second"],
                false,
                "/tmp/templates.lumtemplate"
            ),
            "Imported 2 templates from /tmp/templates.lumtemplate. Conflicts renamed; final names: Test 2, Second"
        );
        assert_eq!(
            imported(
                2,
                0,
                &["Test 2", "Second"],
                true,
                "/tmp/templates.lumtemplate"
            ),
            "Imported 2 templates from /tmp/templates.lumtemplate. Check masks marked ⚠ after applying them"
        );
        assert_eq!(
            imported(1, 0, &["One"], false, "one.lumtemplate"),
            "Imported 1 template from one.lumtemplate"
        );
    }

    #[test]
    fn exact_english_layers_added_report() {
        assert_eq!(layers_added(3, 0, false), "Added 3 layers");
        assert_eq!(layers_added(1, 0, false), "Added 1 layer");
        assert_eq!(
            layers_added(3, 1, false),
            "Added 3 layers. 1 layer without a matching area is hidden"
        );
        assert_eq!(
            layers_added(3, 2, false),
            "Added 3 layers. 2 layers without a matching area are hidden"
        );
        assert_eq!(
            layers_added(3, 0, true),
            "Added 3 layers. Check the masks marked with ⚠"
        );
        assert_eq!(
            layers_added(3, 1, true),
            "Added 3 layers. 1 layer without a matching area is hidden. Check the masks marked with ⚠"
        );
    }

    #[test]
    fn exact_english_templates_added_report() {
        assert_eq!(templates_added(3, 0, 0), "Added layers to 3 photos");
        assert_eq!(templates_added(1, 0, 0), "Added layers to 1 photo");
        assert_eq!(
            templates_added(0, 0, 1),
            "Added layers to 0 photos. 1 photo failed"
        );
        assert_eq!(
            templates_added(3, 2, 0),
            "Added layers to 3 photos. Check the masks of 2 photos in Develop, marked with ⚠"
        );
        assert_eq!(
            templates_added(3, 1, 0),
            "Added layers to 3 photos. Check the masks of 1 photo in Develop, marked with ⚠"
        );
        assert_eq!(
            templates_added(3, 0, 2),
            "Added layers to 3 photos. 2 photos failed"
        );
        assert_eq!(
            templates_added(3, 2, 1),
            "Added layers to 3 photos. Check the masks of 2 photos in Develop, marked with ⚠. 1 photo failed"
        );
    }

    #[test]
    fn exact_english_mask_doubt_hints_include_the_click_instruction() {
        let localization = Localizer::bootstrap();
        for (doubt, expected) in [
            (
                MaskDoubt::Painted,
                "This mask was painted for another photo. Check whether it fits.\nClick to remove this sign.",
            ),
            (
                MaskDoubt::FoundSubject,
                "This was searched for again in this photo. Check whether it is the right area.\nClick to remove this sign.",
            ),
            (
                MaskDoubt::MissingSubject,
                "Nothing suitable was found in this photo, so the layer is hidden. Choose its area, then show the layer.\nClick to remove this sign.",
            ),
        ] {
            let args = MessageArgs::new().with("doubt", doubt_key(doubt));
            assert_eq!(
                localization.format(MessageId::DevelopMaskDoubtHint, &args),
                expected,
                "{doubt:?}"
            );
        }
    }

    #[test]
    fn exact_english_template_counts_and_hints() {
        let localization = Localizer::bootstrap();
        let one = MessageArgs::new().with("count", 1_usize);
        let many = MessageArgs::new().with("count", 3_usize);
        assert_eq!(
            localization.format(MessageId::DevelopLayerCount, &one),
            "1 layer"
        );
        assert_eq!(
            localization.format(MessageId::DevelopLayerCount, &many),
            "3 layers"
        );
        assert_eq!(
            localization.format(MessageId::DevelopTemplateAddHint, &one),
            "Add 1 layer"
        );
        assert_eq!(
            localization.format(MessageId::DevelopTemplateAddHint, &many),
            "Add 3 layers"
        );
        assert_eq!(
            localization.format(MessageId::DevelopTemplateOnlySelected, &many),
            "Only the selected ones (3)"
        );
        assert_eq!(
            localization.format(MessageId::DevelopTemplateWholeStack, &many),
            "The whole stack (3)"
        );
        let name = MessageArgs::new().with("name", "Portrait");
        assert_eq!(
            localization.format(MessageId::DevelopStatusAddingTemplate, &name),
            "Adding “Portrait”…"
        );
        let args = MessageArgs::new()
            .with("name", "Portrait")
            .with("count", 2_usize);
        assert_eq!(
            localization.format(MessageId::DevelopStatusAddingTemplateTo, &args),
            "Adding “Portrait” to 2 photos…"
        );
        let args = MessageArgs::new()
            .with("count", 2_usize)
            .with("path", "/tmp/out.lumtemplate");
        assert_eq!(
            localization.format(MessageId::DevelopStatusTemplatesExported, &args),
            "Exported 2 templates to /tmp/out.lumtemplate"
        );
    }

    #[test]
    fn reports_rerender_after_a_language_change_with_raw_values_verbatim() {
        let synthetic = synthetic_localizer();
        // The joined raw names and the raw path stay verbatim; the complete
        // message rerenders around them.
        let names_text = "Test 2, Second".to_string();
        let args = MessageArgs::new()
            .with("count", 2_usize)
            .with("path", "/tmp/templates.lumtemplate")
            .with("renamed-kind", "nonzero")
            .with("names", names_text.as_str())
            .with("mask-check-kind", "nonzero");
        assert_eq!(
            synthetic.format(MessageId::DevelopStatusTemplatesImported, &args),
            "import:2:/tmp/templates.lumtemplate. R=Test 2, Second. M"
        );
        // The mask-doubt hint rerenders with the click instruction included.
        let args = MessageArgs::new().with("doubt", "painted");
        assert_eq!(
            synthetic.format(MessageId::DevelopMaskDoubtHint, &args),
            "D-painted.\nD-click"
        );
        // Missing messages fall back to the exact English source.
        let args = MessageArgs::new()
            .with("added", 2_usize)
            .with("missing-kind", "zero")
            .with("missing", 0_usize)
            .with("check-kind", "zero");
        assert_eq!(
            synthetic.format(MessageId::DevelopStatusLayersAdded, &args),
            "Added 2 layers"
        );
    }

    #[test]
    fn the_saved_template_status_keeps_its_source_for_a_language_change() {
        let english = Localizer::bootstrap();
        let synthetic = synthetic_localizer();
        let args = MessageArgs::new().with("name", "Portrait");
        let mut status = crate::localization::StatusMessage::localized(
            &english,
            MessageId::DevelopStatusTemplateSaved,
            &args,
            false,
        );
        assert_eq!(status.text(), "Saved the template “Portrait”");
        status.reload(&synthetic);
        assert_eq!(status.text(), "template:Portrait");
        // The raw name stays verbatim in both catalogs.
        assert!(status.text().contains("Portrait"));
    }
}
