//! Details of the selected photos in the Library module, and controls to change them.

use eframe::egui;
use lumenark_core::{ColorLabel, Description, Flag, ImageId, Place};

use crate::app::LumenarkApp;
use crate::library_filter::{ui_label_button, ui_stars};
use crate::library_sidebar::Node;
use crate::library_view::{LibraryView, PhotoAction, photo_count};

/// How many existing keywords are suggested.
const MAX_SUGGESTIONS: usize = 6;

/// The field for new keywords, and the keywords of the selected photos.
#[derive(Default)]
pub(crate) struct KeywordEditor {
    text: String,
    /// The photos that `keywords` is about. `None` if it is outdated.
    photos: Option<Vec<ImageId>>,
    /// Each keyword and how many of the photos have it.
    keywords: Vec<(Node, usize)>,
}

impl KeywordEditor {
    pub fn invalidate(&mut self) {
        self.photos = None;
    }
}

impl LumenarkApp {
    /// Render what is known about the selected photos, and controls to change it.
    pub(crate) fn ui_details(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        let ids = self.library.selected();
        let library = &self.library.library;
        let images: Vec<_> = ids.iter().filter_map(|id| library.image(*id)).collect();
        let Some(&first) = images.first() else {
            ui.weak("Select a photo to rate it or to add it to folders.");
            ui.weak("Double-click a photo to edit it.");
            return;
        };

        let mut action = None;
        if images.len() == 1 {
            ui.strong(&first.filename);
        } else {
            ui.strong(photo_count(images.len()));
        }
        if ui.button("Open").on_hover_text("Edit this photo").clicked() {
            action = Some(PhotoAction::Open);
        }
        if ui
            .button("Auto-Tag")
            .on_hover_text("Suggest keywords using the assigned AI provider")
            .clicked()
        {
            action = Some(PhotoAction::AutoTag);
        }

        // Shows a value only if all photos have it.
        let same = |equal: &dyn Fn(&&lumenark_core::ImageRef) -> bool| images.iter().all(equal);
        let rating = same(&|i| i.rating == first.rating).then_some(first.rating);
        let label = same(&|i| i.label == first.label).then_some(first.label);
        let flag = same(&|i| i.flag == first.flag).then_some(first.flag);
        ui.separator();
        let new_rating = ui
            .horizontal(|ui| ui_stars(ui, rating.unwrap_or_default()))
            .inner;
        let mut new_flag = None;
        ui.horizontal(|ui| {
            for (value, name, key) in [
                (Flag::Pick, "Pick", "P"),
                (Flag::None, "No flag", "U"),
                (Flag::Reject, "Reject", "X"),
            ] {
                let button = ui.selectable_label(flag == Some(value), name);
                if button.on_hover_text(key).clicked() {
                    new_flag = Some(value);
                }
            }
        });
        let mut new_label = None;
        ui.horizontal(|ui| {
            for value in ColorLabel::ALL {
                let is_on = label == Some(Some(value));
                if ui_label_button(ui, value, is_on) {
                    new_label = Some((!is_on).then_some(value));
                }
            }
        });

        ui.separator();
        let config = egui::containers::menu::MenuConfig::new()
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
        egui::containers::menu::MenuButton::new("Folders ⏷")
            .config(config)
            .ui(ui, |ui| {
                self.library.ui_folder_choice(ui, &ids, &mut action)
            });
        self.library.ui_remove_from_folder(ui, &mut action);
        ui.separator();
        let mut editor = std::mem::take(&mut self.library.keyword_editor);
        self.library.ui_keywords(ui, &mut editor, &ids, &mut action);
        self.library.keyword_editor = editor;

        if images.len() == 1 {
            ui.separator();
            if self.library.thumbnails.is_missing(first.id) {
                ui.colored_label(ui.visuals().error_fg_color, "The file is missing")
                    .on_hover_text("Import the folder it is in now to find it again");
            }
            ui.weak("Location");
            ui.label(first.path.display().to_string());
            if let Some(time) = first.captured_at {
                ui.weak("Date");
                ui.label(time.format("%Y-%m-%d %H:%M").to_string());
            }
            ui.weak("Size");
            ui.label(format!("{}×{}", first.width, first.height));
            ui_description(ui, &first.description);
        }

        ui.separator();
        if ui.button(crate::sidecar_writer::REIMPORT).clicked() {
            action = Some(PhotoAction::AskToReimport);
        }
        if ui.button("Remove from the library…").clicked() {
            action = Some(PhotoAction::AskToRemove);
        }

        if let Some(rating) = new_rating {
            self.change_library(|library, catalog| library.set_rating(catalog, &ids, rating));
        }
        if let Some(flag) = new_flag {
            self.change_library(|library, catalog| library.set_flag(catalog, &ids, flag));
        }
        if let Some(label) = new_label {
            self.change_library(|library, catalog| library.set_label(catalog, &ids, label));
        }
        if let Some(action) = action {
            self.apply_photo_action(ui.ctx(), action);
        }
    }
}

fn ui_description(ui: &mut egui::Ui, description: &Description) {
    let place = description.location.map(|[latitude, longitude]| {
        // As maps on the web expect it.
        format!("{latitude:.5}, {longitude:.5}")
    });
    for (name, value) in [
        ("Title", &description.title),
        ("Caption", &description.caption),
        ("Creator", &description.creator),
        ("Copyright", &description.copyright),
        ("GPS", &place),
    ] {
        if let Some(value) = value {
            ui.weak(name);
            ui.label(value);
        }
    }
}

impl LibraryView {
    /// Render the keywords of the photos, and a field to add one.
    fn ui_keywords(
        &self,
        ui: &mut egui::Ui,
        editor: &mut KeywordEditor,
        ids: &[ImageId],
        action: &mut Option<PhotoAction>,
    ) {
        // Slow for many photos, so not in every frame.
        if editor.photos.as_deref() != Some(ids) {
            let keywords = self.library.keywords().iter();
            let counts = keywords.map(|keyword| {
                let count = self.library.count_with_keyword(keyword.id, ids);
                (Node::Keyword(keyword.id), count)
            });
            editor.keywords = counts.filter(|(_, count)| *count > 0).collect();
            editor.photos = Some(ids.to_vec());
        }

        ui.strong("Keywords");
        ui.horizontal_wrapped(|ui| {
            for &(node, count) in &editor.keywords {
                let path = self.keywords.path(node);
                let name = path.rsplit('/').next().unwrap_or_default();
                let text = if count == ids.len() {
                    format!("{name} ✖")
                } else {
                    format!("{name} ({count}) ✖")
                };
                let hint = format!("{path}\nClick to remove");
                if ui.small_button(text).on_hover_text(hint).clicked() {
                    *action = Some(PhotoAction::RemoveFrom(node));
                }
            }
        });

        ui.horizontal(|ui| {
            let field = egui::TextEdit::singleline(&mut editor.text)
                .hint_text("Places/Italy")
                .desired_width((ui.available_width() - 48.0).max(60.0));
            let field = ui.add(field);
            let is_entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let text = editor.text.trim();
            let add = ui.add_enabled(!text.is_empty(), egui::Button::new("Add"));
            if (add.clicked() || is_entered) && !text.is_empty() {
                *action = Some(PhotoAction::AddKeyword(text.to_string()));
                editor.text.clear();
                // For the next keyword.
                field.request_focus();
            }
        });
        let text = editor.text.trim().to_lowercase();
        if text.is_empty() {
            return;
        }
        let mut suggestions = 0;
        for entry in self.keywords.all() {
            let path = self.keywords.path(entry.node);
            if suggestions < MAX_SUGGESTIONS && path.to_lowercase().contains(&text) {
                suggestions += 1;
                if ui.small_button(path).clicked() {
                    *action = Some(PhotoAction::AddTo(entry.node));
                    editor.text.clear();
                }
            }
        }
    }

    /// Render a check box for each folder, to choose where photos are shown.
    pub(crate) fn ui_folder_choice(
        &self,
        ui: &mut egui::Ui,
        ids: &[ImageId],
        action: &mut Option<PhotoAction>,
    ) {
        egui::ScrollArea::vertical()
            .max_height(320.0)
            .show(ui, |ui| self.ui_folder_checks(ui, None, ids, action));
        if !self.library.folders().is_empty() {
            ui.separator();
        }
        if ui.button("+ New folder").clicked() {
            *action = Some(PhotoAction::AddToNewFolder);
            ui.close();
        }
    }

    fn ui_folder_checks(
        &self,
        ui: &mut egui::Ui,
        parent: Option<Node>,
        ids: &[ImageId],
        action: &mut Option<PhotoAction>,
    ) {
        for entry in self.folders.children(parent) {
            let Node::Folder(id) = entry.node else {
                continue;
            };
            if entry.is_smart {
                continue;
            }
            let count = self.library.count_in_folder(id, ids);
            let mut is_checked = count == ids.len();
            let is_mixed = count > 0 && !is_checked;
            let check = egui::Checkbox::new(&mut is_checked, &entry.name);
            if ui.add(check.indeterminate(is_mixed)).changed() {
                *action = Some(if is_checked {
                    PhotoAction::AddTo(entry.node)
                } else {
                    PhotoAction::RemoveFrom(entry.node)
                });
            }
            if !self.folders.children(Some(entry.node)).is_empty() {
                ui.indent(entry.node, |ui| {
                    self.ui_folder_checks(ui, Some(entry.node), ids, action);
                });
            }
        }
    }

    pub(crate) fn ui_remove_from_folder(
        &self,
        ui: &mut egui::Ui,
        action: &mut Option<PhotoAction>,
    ) {
        if let Place::Folder(id) = self.place
            && self.library.rule_of(self.place).is_none()
            && ui
                .button("Remove from this folder")
                .on_hover_text("The photo stays in the library and in its other folders")
                .clicked()
        {
            *action = Some(PhotoAction::RemoveFrom(Node::Folder(id)));
        }
    }
}
