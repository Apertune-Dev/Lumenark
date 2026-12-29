//! Details of the selected photos in the Library module, and controls to change them.

use eframe::egui;
use lumenark_core::{ColorLabel, Flag, ImageId, ImageRef, Place, SharedKind};

use crate::app::LumenarkApp;
use crate::library::capture_time_dialog::capture_time_description_localized;
use crate::library::filter::{ui_label_button_localized, ui_stars};
use crate::library::sidebar::Node;
use crate::library::view::{LibraryView, PhotoAction, file_count_localized};
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::shortcuts::ShortcutAction;
use crate::toggle::Toggle;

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
        let localization = self.localization.clone();
        let ids = self.library.selected();
        self.finish_descriptions(&ids);
        if let [photo] = ids[..] {
            self.ui_shared_photo(ui, photo);
        }
        let library = &self.library.library;
        let images: Vec<_> = ids.iter().filter_map(|id| library.image(*id)).collect();
        let Some(&first) = images.first() else {
            ui.weak(localization.text(MessageId::LibrarySelectPhotoHint));
            ui.weak(localization.text(MessageId::LibraryDoubleClickHint));
            return;
        };

        let mut action = None;
        let has_photos = images.iter().any(|image| !image.format.is_video());
        if images.len() == 1 {
            ui.strong(&first.filename);
        } else {
            let videos = images.iter().filter(|image| image.format.is_video());
            ui.strong(file_count_localized(
                &localization,
                images.len(),
                videos.count(),
            ));
        }
        self.ui_details_actions(ui, first, has_photos, &localization, &mut action);

        // Shows a value only if all photos have it.
        let same = |equal: &dyn Fn(&&lumenark_core::ImageRef) -> bool| images.iter().all(equal);
        let rating = same(&|i| i.rating == first.rating).then_some(first.rating);
        let label = same(&|i| i.label == first.label).then_some(first.label);
        let flag = same(&|i| i.flag == first.flag).then_some(first.flag);
        let rights = self.library.shared.rights_for_all(&ids);
        if ids.len() > 1 && !rights.may_change_all() {
            ui.weak(localization.text(MessageId::LibrarySharedNoEdit));
        }
        let can_rate = rights.may_change(SharedKind::Rating);
        let can_edit = rights.may_change_all();
        ui.separator();
        let stars = |ui: &mut egui::Ui| ui_stars(ui, rating.unwrap_or_default());
        let new_rating = ui
            .add_enabled_ui(can_rate, |ui| ui.horizontal(stars).inner)
            .inner;
        let new_flag = self.ui_flag_buttons(ui, flag, can_edit, &localization);
        let mut new_label = None;
        ui.horizontal(|ui| {
            if !can_rate {
                ui.disable();
            }
            for value in ColorLabel::ALL {
                let is_on = label == Some(Some(value));
                if ui_label_button_localized(ui, value, is_on, &localization) {
                    new_label = Some((!is_on).then_some(value));
                }
            }
        });

        let single = (images.len() == 1).then(|| first.clone());
        if let Some(image) = &single {
            self.ui_visitor_ratings(ui, image.id);
        }

        ui.separator();
        let config = egui::containers::menu::MenuConfig::new()
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
        egui::containers::menu::MenuButton::new(
            localization.text(MessageId::LibraryFoldersMenuButton),
        )
        .config(config)
        .ui(ui, |ui| {
            self.library
                .ui_folder_choice(ui, &ids, &localization, &mut action)
        });
        self.library
            .ui_remove_from_folder(ui, &localization, &mut action);
        ui.separator();
        let mut editor = std::mem::take(&mut self.library.keyword_editor);
        ui.add_enabled_ui(can_edit, |ui| {
            self.library
                .ui_keywords(ui, &mut editor, &ids, &localization, &mut action);
        });
        self.library.keyword_editor = editor;
        let hint = localization.text(MessageId::LibrarySuggestKeywordsHint);
        let suggest = egui::Button::new(localization.text(MessageId::LibrarySuggestKeywords));
        if has_photos
            && ui
                .add_enabled(can_edit, suggest)
                .on_hover_text(hint)
                .clicked()
        {
            action = Some(PhotoAction::AutoTag);
        }

        ui.separator();
        ui.add_enabled_ui(can_edit, |ui| self.ui_descriptions(ui, &ids));
        ui.separator();
        ui.add_enabled_ui(can_rate, |ui| self.ui_comments(ui, &ids));

        if let Some(image) = single {
            ui.separator();
            self.ui_file(ui, &image);
        }

        ui.separator();
        if ui
            .add_enabled(
                can_edit,
                egui::Button::new(localization.text(MessageId::LibraryChangeCaptureTime)),
            )
            .on_hover_text(localization.text(MessageId::LibraryChangeCaptureTimeHint))
            .clicked()
        {
            action = Some(PhotoAction::AskForTime);
        }
        self.library
            .ui_merge_action(ui, &ids, &localization, &mut action);
        self.library
            .ui_missing_actions(ui, &ids, &localization, &mut action);
        crate::library::sidecar_writer::ui_sidecar_actions(ui, &localization, &mut action);
        self.library
            .ui_pair_actions(ui, &ids, &localization, &mut action);
        if ui
            .button(localization.text(MessageId::LibraryRemoveFromLibrary))
            .clicked()
        {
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

    /// The open, export, and edits buttons of the details.
    fn ui_details_actions(
        &self,
        ui: &mut egui::Ui,
        first: &ImageRef,
        has_photos: bool,
        localization: &Localizer,
        action: &mut Option<PhotoAction>,
    ) {
        ui.horizontal(|ui| {
            let hint = localization.text(self.library.open_hint(first.id));
            if ui
                .button(localization.text(MessageId::LibraryOpen))
                .on_hover_text(hint)
                .clicked()
            {
                *action = Some(PhotoAction::Open);
            }
            if !has_photos {
                return;
            }
            let hint = localization.text(MessageId::LibraryExportHint);
            if ui
                .button(localization.text(MessageId::LibraryExport))
                .on_hover_text(hint)
                .clicked()
            {
                *action = Some(PhotoAction::Export);
            }
            ui.menu_button(localization.text(MessageId::LibraryEditsMenuButton), |ui| {
                self.library.ui_edit_actions(ui, localization, action);
            })
            .response
            .on_hover_text(localization.text(MessageId::LibraryEditsMenuHint));
        });
    }

    /// The flag buttons of the details. Returns the one that was clicked.
    fn ui_flag_buttons(
        &self,
        ui: &mut egui::Ui,
        flag: Option<Flag>,
        can_edit: bool,
        localization: &Localizer,
    ) -> Option<Flag> {
        let mut new_flag = None;
        ui.horizontal(|ui| {
            if !can_edit {
                ui.disable();
            }
            for (value, name, shortcut) in [
                (
                    Flag::Pick,
                    MessageId::LibraryFlagPick,
                    ShortcutAction::FlagPick,
                ),
                (
                    Flag::None,
                    MessageId::LibraryFlagNone,
                    ShortcutAction::FlagNone,
                ),
                (
                    Flag::Reject,
                    MessageId::LibraryFlagReject,
                    ShortcutAction::FlagReject,
                ),
            ] {
                let button = ui.selectable_label(flag == Some(value), localization.text(name));
                let hint = self
                    .settings
                    .shortcuts
                    .localized_hint(localization, name, shortcut);
                if button.on_hover_text(hint).clicked() {
                    new_flag = Some(value);
                }
            }
        });
        new_flag
    }

    /// Render what is known about the file of a photo.
    fn ui_file(&self, ui: &mut egui::Ui, image: &ImageRef) {
        let localization = &self.localization;
        if self.library.is_missing(image.id) {
            ui.colored_label(
                ui.visuals().error_fg_color,
                localization.text(MessageId::LibraryFileMissing),
            );
        }
        ui.weak(localization.text(MessageId::LibraryFile));
        if let Some((_, long)) = self.library.shared.file_note(image.id) {
            ui.label(localization.text(long));
        } else {
            ui.label(image.path.display().to_string());
        }
        if let Some(companion) = &image.companion {
            ui.weak(localization.text(MessageId::LibraryJpeg));
            ui.label(companion.display().to_string());
        }
        if let Some(time) = capture_time_description_localized(image, localization) {
            ui.weak(localization.text(MessageId::LibraryTaken));
            ui.label(time);
        }
        if image.width > 0 {
            ui.weak(localization.text(MessageId::LibrarySize));
            ui.label(format!("{}×{}", image.width, image.height));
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
        localization: &Localizer,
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

        ui.strong(localization.text(MessageId::LibraryKeywords));
        ui.horizontal_wrapped(|ui| {
            for &(node, count) in &editor.keywords {
                let path = self.keywords.path(node);
                let name = path.rsplit('/').next().unwrap_or_default();
                let text = if count == ids.len() {
                    let args = MessageArgs::new().with("name", name);
                    localization.format(MessageId::LibraryKeywordRemovable, &args)
                } else {
                    let args = MessageArgs::new().with("name", name).with("count", count);
                    localization.format(MessageId::LibraryKeywordRemovableCount, &args)
                };
                let args = MessageArgs::new().with("path", path.as_str());
                let hint = localization.format(MessageId::LibraryKeywordRemoveHint, &args);
                if ui.small_button(text).on_hover_text(hint).clicked() {
                    *action = Some(PhotoAction::RemoveFrom(node));
                }
            }
        });

        ui.horizontal(|ui| {
            let field = egui::TextEdit::singleline(&mut editor.text)
                .hint_text(localization.text(MessageId::LibraryKeywordExampleHint))
                .desired_width((ui.available_width() - 48.0).max(60.0));
            let field = ui.add(field);
            let is_entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let text = editor.text.trim();
            let add = ui.add_enabled(
                !text.is_empty(),
                egui::Button::new(localization.text(MessageId::ActionAdd)),
            );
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
        localization: &Localizer,
        action: &mut Option<PhotoAction>,
    ) {
        egui::ScrollArea::vertical()
            .max_height(320.0)
            .show(ui, |ui| self.ui_folder_checks(ui, None, ids, action));
        if !self.library.folders().is_empty() {
            ui.separator();
        }
        if ui
            .button(localization.text(MessageId::LibraryNewFolderButton))
            .clicked()
        {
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
            let check = Toggle::new(&mut is_checked, &entry.name);
            if ui.add(check.mixed(is_mixed)).changed() {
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
        localization: &Localizer,
        action: &mut Option<PhotoAction>,
    ) {
        if let Place::Folder(id) = self.place
            && self.library.rule_of(self.place).is_none()
            && ui
                .button(localization.text(MessageId::LibraryRemoveFromFolder))
                .on_hover_text(localization.text(MessageId::LibraryRemoveFromFolderHint))
                .clicked()
        {
            *action = Some(PhotoAction::RemoveFrom(Node::Folder(id)));
        }
    }
}
