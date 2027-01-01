//! Camera profiles and creative looks.

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{self, Color32, CornerRadius, Rect, Sense, Stroke, StrokeKind, Vec2, vec2};
use image::RgbaImage;
use lumenark_core::{
    Adjustments, CameraProfile, CreativeLook, EditGraph, LookGroup, LookStyle, STRENGTH_RANGE,
};
use lumenark_services::{
    CheckedLook, ImageSession, LookFileKind, LookLibrary, LookPreviews, look_file_problem,
};

use crate::app::LumenarkApp;
use crate::controls::section_localized;
use crate::develop::adjustments_panel::slider_localized;
use crate::develop::profile_text::{profile_hint, profile_name};
use crate::localization::{Localizer, MessageArgs, MessageId, OwnedMessageArgs, TECHNICAL_DETAILS};
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi;

const COLUMNS: usize = 3;
const GAP: f32 = 6.0;
const NAME_HEIGHT: f32 = 16.0;
/// More looks can be scrolled, so that the controls below stay visible.
const GRID_HEIGHT: f32 = 250.0;

pub(crate) struct LookPanel {
    pub library: LookLibrary,
    /// The looks that are listed. `None` shows the imported ones.
    group: Option<LookGroup>,
    previews: Vec<(CreativeLook, egui::TextureHandle)>,
    /// What the previews show.
    shown: Option<PreviewKey>,
    /// What is rendered in the background.
    rendering: Option<PreviewKey>,
    /// How often the colors of the screen changed.
    screen_count: u32,
    /// How many files are checked in the background.
    importing: usize,
}

/// Previews are outdated when this changes.
#[derive(PartialEq)]
struct PreviewKey {
    group: Option<LookGroup>,
    /// The edits without the look.
    graph: EditGraph,
    looks: Vec<CreativeLook>,
    screen_count: u32,
}

enum LookAction {
    Choose(Option<CreativeLook>),
    SetAmount(f32),
    ChooseProfile(CameraProfile),
    SetDefaultProfile(CameraProfile),
    Import,
    /// The hash of an imported file.
    RemoveFile(String),
}

/// The stable select key of a look group for the app messages. This is a
/// stable identifier, not display text.
fn group_key(group: Option<LookGroup>) -> &'static str {
    match group {
        Some(LookGroup::Color) => "color",
        Some(LookGroup::Film) => "film",
        Some(LookGroup::Cinema) => "cinema",
        Some(LookGroup::BlackWhite) => "black-white",
        None => "imported",
    }
}

/// The complete import status of a checked look, with owned arguments so the
/// status renders again after a language change. `kind` is a stable select
/// key; the raw name and camera stay verbatim.
fn look_import_message(
    kind: LookFileKind,
    name: &str,
    camera: Option<&str>,
) -> (MessageId, OwnedMessageArgs) {
    let kind = match (kind, camera) {
        (LookFileKind::ColorTable, _) => "look",
        (LookFileKind::CameraProfile, Some(_)) => "profile-camera",
        (LookFileKind::CameraProfile, None) => "profile",
    };
    let args = MessageArgs::new()
        .with("kind", kind)
        .with("name", name)
        .with("camera", camera.unwrap_or(""))
        .to_owned();
    (MessageId::DevelopStatusLookImported, args)
}

impl LookPanel {
    /// Render the previews again, because the screen has other colors.
    pub fn count_new_screen(&mut self) {
        self.screen_count += 1;
    }

    pub fn load(folder: PathBuf) -> Self {
        Self {
            library: LookLibrary::load(folder),
            group: Some(LookGroup::Color),
            previews: Vec::new(),
            shown: None,
            screen_count: 0,
            rendering: None,
            importing: 0,
        }
    }

    /// Read the files again after they were changed by something else.
    pub(crate) fn reload(&mut self, folder: PathBuf) {
        self.library = LookLibrary::load(folder);
        self.shown = None;
    }

    /// For the menus of the Library.
    pub(crate) fn imported_profiles(&self) -> Vec<(CameraProfile, Option<String>)> {
        self.library.all_profiles()
    }

    fn looks(&self) -> Vec<CreativeLook> {
        self.group
            .map_or_else(|| self.library.looks(), LookGroup::looks)
    }

    /// The preview of a look for the photo, maybe with other edits.
    fn preview(&self, look: &CreativeLook, graph: &EditGraph) -> Option<&egui::TextureHandle> {
        let shown = self.shown.as_ref()?;
        if shown.graph.image_id != graph.image_id {
            return None;
        }
        let mut previews = self.previews.iter();
        let (_, texture) = previews.find(|(other, _)| other.is_same(look))?;
        Some(texture)
    }

    fn ui_profile(
        &self,
        ui: &mut egui::Ui,
        session: &ImageSession,
        localization: &Localizer,
    ) -> Option<LookAction> {
        let mut profiles = session.camera_profiles();
        if profiles.is_empty() {
            return None;
        }
        if session.can_use_profiles() {
            profiles.extend(self.library.profiles(session.shot()));
        }
        let current = &session.graph().profile;
        let mut action = None;
        ui.horizontal(|ui| {
            ui.label(localization.text(MessageId::DevelopLookProfileLabel))
                .on_hover_text(localization.text(MessageId::DevelopLookProfileLabelHint));
            egui::ComboBox::from_id_salt("camera_profile")
                .selected_text(profile_name(localization, current))
                .width(ui.available_width() - 8.0)
                .truncate()
                .show_ui(ui, |ui| {
                    for profile in profiles {
                        let is_current = profile == *current;
                        let label =
                            ui.selectable_label(is_current, profile_name(localization, &profile));
                        if label
                            .on_hover_text(profile_hint(localization, &profile))
                            .clicked()
                            && !is_current
                        {
                            action = Some(LookAction::ChooseProfile(profile));
                        }
                    }
                });
        });
        if let Some(problem) = current.file().and_then(look_file_problem) {
            // The raw file diagnostic stays verbatim as technical details.
            let args = MessageArgs::new().with(TECHNICAL_DETAILS, problem.as_str());
            let text = localization.format(MessageId::DevelopLookProfileNotUsed, &args);
            ui.colored_label(ui.visuals().warn_fg_color, text);
        }

        let default = self.library.default_profile(session.shot());
        let is_standard = *current == CameraProfile::Standard && default == *current;
        if let Some(camera) = session.shot().camera.as_ref().filter(|_| !is_standard) {
            let mut is_default = default == *current;
            let args = MessageArgs::new().with("camera", camera.as_str());
            let text = localization.format(MessageId::DevelopLookDefaultForCamera, &args);
            if ui.toggle(&mut is_default, text).changed() {
                let profile = if is_default {
                    current.clone()
                } else {
                    CameraProfile::Standard
                };
                action = Some(LookAction::SetDefaultProfile(profile));
            }
        }
        if let Some(file) = current.file()
            && self.ui_remove(ui, file, localization)
        {
            action = Some(LookAction::RemoveFile(file.to_string()));
        }
        action
    }

    fn ui_looks(
        &mut self,
        ui: &mut egui::Ui,
        graph: &EditGraph,
        localization: &Localizer,
    ) -> Option<LookAction> {
        let mut action = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            // All of them fit into one line this way.
            ui.spacing_mut().button_padding.x = 5.0;
            for group in LookGroup::ALL {
                let args = MessageArgs::new().with("group", group_key(Some(group)));
                let label = localization.format(MessageId::DevelopLookGroup, &args);
                ui.selectable_value(&mut self.group, Some(group), label);
            }
            let args = MessageArgs::new().with("group", group_key(None));
            let label = localization.format(MessageId::DevelopLookGroup, &args);
            ui.selectable_value(&mut self.group, None, label);
        });
        ui.add_space(4.0);

        let looks = self.looks();
        if looks.is_empty() {
            ui.weak(localization.text(MessageId::DevelopLookEmptyHint));
        } else {
            // Only the list of imported looks can be long.
            let height = match self.group {
                Some(_) => f32::INFINITY,
                None => GRID_HEIGHT,
            };
            egui::ScrollArea::vertical()
                .max_height(height)
                .show(ui, |ui| {
                    let width = ui.available_width() - 10.0;
                    let width = (width - GAP * (COLUMNS - 1) as f32) / COLUMNS as f32;
                    // The first tile stands for the photo without a look. Its
                    // functional name stays unchanged; only the displayed
                    // name comes from the catalog. Raw look names stay verbatim.
                    let none_name = localization.text(MessageId::DevelopLookNone);
                    let all: Vec<(CreativeLook, String)> = std::iter::once((no_look(), none_name))
                        .chain(looks.into_iter().map(|look| {
                            let name = look.name.clone();
                            (look, name)
                        }))
                        .collect();
                    egui::Grid::new("looks")
                        .spacing(Vec2::splat(GAP))
                        .show(ui, |ui| {
                            for row in all.chunks(COLUMNS) {
                                for (look, name) in row {
                                    if self.ui_tile(ui, look, name, graph, width) {
                                        let look = Some(look.clone());
                                        action = Some(LookAction::Choose(
                                            look.filter(|look| look.amount > 0.0),
                                        ));
                                    }
                                }
                                ui.end_row();
                            }
                        });
                });
        }
        ui.add_space(4.0);
        if let Some(look) = &graph.look {
            if let Some(problem) = look.file().and_then(look_file_problem) {
                // The raw look name and the raw file diagnostic stay verbatim.
                let args = MessageArgs::new()
                    .with("name", look.name.as_str())
                    .with(TECHNICAL_DETAILS, problem.as_str());
                let text = localization.format(MessageId::DevelopLookNotUsed, &args);
                ui.colored_label(ui.visuals().warn_fg_color, text);
            }
            let mut amount = look.amount;
            let range = (STRENGTH_RANGE, 100.0);
            if slider_localized(
                ui,
                localization,
                MessageId::DevelopLookAmount,
                &MessageArgs::new(),
                &mut amount,
                range,
                1.0,
                |v| format!("{v:.0}"),
            ) {
                action = Some(LookAction::SetAmount(amount));
            }
        }
        action
    }

    /// Render a look with its name. Returns whether it was clicked. `name` is
    /// the displayed name: the raw look name, or the catalog name of the tile
    /// that stands for the photo without a look.
    fn ui_tile(
        &self,
        ui: &mut egui::Ui,
        look: &CreativeLook,
        name: &str,
        graph: &EditGraph,
        width: f32,
    ) -> bool {
        let picture = vec2(width, (width * 2.0 / 3.0).round());
        let size = picture + vec2(0.0, NAME_HEIGHT);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        let is_chosen = match &graph.look {
            None => look.amount <= 0.0,
            Some(chosen) => chosen.is_same(look),
        };
        response.widget_info(|| {
            let kind = egui::Role::Button;
            egui::WidgetInfo::selected(kind, true, is_chosen, name)
        });
        if !ui.is_rect_visible(rect) {
            return response.clicked();
        }
        let frame = Rect::from_min_size(rect.min, picture);
        let visuals = ui.visuals();
        let radius = CornerRadius::same(3);
        let painter = ui.painter();
        painter.rect_filled(frame, radius, visuals.extreme_bg_color);
        if let Some(texture) = self.preview(look, graph) {
            let size = texture.resolution_vec2();
            let scale = (picture.x / size.x).min(picture.y / size.y);
            let shown = Rect::from_center_size(frame.center(), size * scale);
            let whole = Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
            painter.image(texture.id(), shown, whole, Color32::WHITE);
        } else if look.file().and_then(look_file_problem).is_some() {
            let font = egui::FontId::proportional(18.0);
            let color = visuals.warn_fg_color;
            painter.text(
                frame.center(),
                egui::Align2::CENTER_CENTER,
                "⚠",
                font,
                color,
            );
        }
        let border = if is_chosen {
            Stroke::new(2.0, visuals.selection.bg_fill)
        } else if response.hovered() {
            visuals.widgets.hovered.bg_stroke
        } else {
            Stroke::NONE
        };
        painter.rect_stroke(frame, radius, border, StrokeKind::Outside);
        let color = if is_chosen {
            visuals.strong_text_color()
        } else {
            visuals.text_color()
        };
        let mut job = egui::text::LayoutJob::simple_singleline(
            name.to_string(),
            egui::FontId::proportional(10.5),
            color,
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(width);
        let text = painter.layout_job(job);
        let position = egui::pos2(rect.center().x - text.size().x / 2.0, frame.bottom() + 2.0);
        painter.galley(position, text, color);
        response.on_hover_text(name).clicked()
    }

    fn ui_files(
        &self,
        ui: &mut egui::Ui,
        graph: &EditGraph,
        localization: &Localizer,
    ) -> Option<LookAction> {
        let mut action = None;
        ui.horizontal(|ui| {
            let button = ui.button(localization.text(MessageId::DevelopActionImport));
            let hint = localization.text(MessageId::DevelopLookImportButtonHint);
            if button.on_hover_text(hint).clicked() {
                action = Some(LookAction::Import);
            }
            if self.importing > 0 {
                ui.spinner();
            }
            let file = graph.look.as_ref().and_then(CreativeLook::file);
            if self.group.is_none()
                && let Some(file) = file
                && self.ui_remove(ui, file, localization)
            {
                action = Some(LookAction::RemoveFile(file.to_string()));
            }
        });
        action
    }

    /// Render the button for removing an imported file. Returns whether it was clicked.
    fn ui_remove(&self, ui: &mut egui::Ui, file: &str, localization: &Localizer) -> bool {
        let Some(name) = self.library.shown_name(file) else {
            return false;
        };
        // The raw shown name stays verbatim; the whitespace of the previous
        // line-continuation literal is byte-identical in the catalog.
        let args = MessageArgs::new().with("name", name);
        let hint = localization.format(MessageId::DevelopLookRemoveHint, &args);
        ui.button(localization.text(MessageId::DevelopLookRemoveFromList))
            .on_hover_text(hint)
            .clicked()
    }
}

/// Stands for the photo without a look.
fn no_look() -> CreativeLook {
    let style = LookStyle::Adjustments(Box::<Adjustments>::default());
    CreativeLook {
        amount: 0.0,
        ..CreativeLook::new("None", style)
    }
}

impl LumenarkApp {
    /// Render the section with profiles and looks.
    pub(crate) fn ui_look_section(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &self.session else { return };
        let graph = session.graph();
        let localization = self.localization.clone();
        // The raw look name stays verbatim; the section identity uses the
        // stable "looks_section" salt, never this title.
        let args = MessageArgs::new()
            .with(
                "look-kind",
                if graph.look.is_some() { "some" } else { "none" },
            )
            .with(
                "name",
                graph.look.as_ref().map_or("", |look| look.name.as_str()),
            );
        let title = localization.format(MessageId::DevelopLookSectionTitle, &args);
        let section = section_localized(
            ui,
            &localization,
            "looks_section",
            title,
            true,
            false,
            |ui| {
                let session = self.session.as_ref()?;
                let profile = self.look_panel.ui_profile(ui, session, &localization);
                self.ui_color_chart(ui);
                let graph = self.session.as_ref()?.graph();
                let panel = &mut self.look_panel;
                let look = panel.ui_looks(ui, graph, &localization);
                let files = panel.ui_files(ui, graph, &localization);
                ui.add_space(4.0);
                profile.or(look).or(files)
            },
        );
        if section.is_fully_open {
            self.render_looks(ui.ctx());
        }
        if let Some(action) = section.body.flatten() {
            self.run_look_action(ui.ctx(), action);
        }
    }

    /// Render the previews in the background if they are outdated.
    fn render_looks(&mut self, ctx: &egui::Context) {
        let is_pressed = self.is_any_pointer_down(ctx);
        let Some(session) = &self.session else { return };
        let panel = &mut self.look_panel;
        // Not for every step of a slider.
        if panel.rendering.is_some() || is_pressed {
            return;
        }
        let mut graph = session.graph().clone();
        graph.look = None;
        let key = PreviewKey {
            group: panel.group,
            graph,
            looks: panel.looks(),
            screen_count: panel.screen_count,
        };
        if panel.shown.as_ref() == Some(&key) || key.looks.is_empty() {
            return;
        }
        let looks = std::iter::once(no_look()).chain(key.looks.iter().cloned());
        let previews = LookPreviews::new(session, looks.collect());
        let renderer = Arc::clone(&self.renderer);
        panel.rendering = Some(key);
        let work = move || previews.run(&renderer);
        self.tasks.run(ctx, work, TaskResult::LooksRendered);
    }

    pub(crate) fn finish_look_previews(
        &mut self,
        ctx: &egui::Context,
        result: Result<Vec<(CreativeLook, RgbaImage)>, TaskError>,
    ) {
        let panel = &mut self.look_panel;
        // Also after a failure, so that it is not tried in every frame.
        panel.shown = panel.rendering.take();
        panel.previews.clear();
        match result {
            Ok(previews) => {
                let texture = |(look, image): (CreativeLook, RgbaImage)| {
                    let size = [image.width() as usize, image.height() as usize];
                    let image = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
                    let options = egui::TextureOptions::LINEAR;
                    (look, ctx.load_texture("look", image, options))
                };
                panel.previews = previews.into_iter().map(texture).collect();
            }
            Err(e) => self.show_task_error(MessageId::DevelopErrorLookPreviews, e.as_ref()),
        }
    }

    fn run_look_action(&mut self, ctx: &egui::Context, action: LookAction) {
        let library = &mut self.look_panel.library;
        let Some(session) = &mut self.session else {
            return;
        };
        let result = match action {
            LookAction::Choose(look) => {
                session.set_look(look);
                session.finish_step();
                self.mark_edits_dirty();
                return;
            }
            LookAction::SetAmount(amount) => {
                if let Some(mut look) = session.graph().look.clone() {
                    look.amount = amount;
                    session.set_look(Some(look));
                    self.mark_edits_dirty();
                }
                return;
            }
            LookAction::ChooseProfile(profile) => {
                session.set_camera_profile(profile);
                session.finish_step();
                self.mark_edits_dirty();
                return;
            }
            LookAction::Import => {
                for path in choose_files(&self.localization) {
                    self.look_panel.importing += 1;
                    let work = move || CheckedLook::read(path);
                    self.tasks.run(ctx, work, |result| {
                        TaskResult::LookChecked(result.map(Box::new))
                    });
                }
                return;
            }
            LookAction::SetDefaultProfile(profile) => {
                library.set_default_profile(session.shot(), profile)
            }
            LookAction::RemoveFile(file) => library.remove(&file),
        };
        if let Err(e) = result {
            self.show_service_error(MessageId::DevelopErrorLookListStore, &e);
        }
    }

    /// Add a file that was checked in the background.
    pub(crate) fn finish_look_check(&mut self, result: Result<Box<CheckedLook>, TaskError>) {
        let panel = &mut self.look_panel;
        panel.importing = panel.importing.saturating_sub(1);
        let look = match result {
            Ok(checked) => match panel.library.add(*checked) {
                Ok(look) => look,
                Err(e) => {
                    return self.show_service_error(MessageId::DevelopErrorLookImport, &e);
                }
            },
            Err(e) => {
                return self.show_task_error(MessageId::DevelopErrorLookImport, e.as_ref());
            }
        };
        // Photos could already use it, without having the file.
        if look.kind == LookFileKind::ColorTable {
            panel.group = None;
        }
        let (id, args) = look_import_message(look.kind, &look.name, look.camera.as_deref());
        self.show_other_effects();
        self.library.thumbnails.invalidate_all();
        self.show_message(id, &args.as_args());
    }
}

fn choose_files(localization: &Localizer) -> Vec<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(
            localization.text(MessageId::DevelopLookFileFilter),
            &["cube", "dcp"],
        )
        .pick_files()
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::develop::edit_presets::tests_support::synthetic_localizer;
    use crate::localization::TECHNICAL_DETAILS;

    #[test]
    fn the_group_keys_are_stable() {
        assert_eq!(group_key(Some(LookGroup::Color)), "color");
        assert_eq!(group_key(Some(LookGroup::Film)), "film");
        assert_eq!(group_key(Some(LookGroup::Cinema)), "cinema");
        assert_eq!(group_key(Some(LookGroup::BlackWhite)), "black-white");
        assert_eq!(group_key(None), "imported");
    }

    #[test]
    fn exact_english_for_the_group_labels() {
        let localization = Localizer::bootstrap();
        for (group, expected) in [
            (Some(LookGroup::Color), "Color"),
            (Some(LookGroup::Film), "Film"),
            (Some(LookGroup::Cinema), "Cinema"),
            (Some(LookGroup::BlackWhite), "B&W"),
            (None, "Imported"),
        ] {
            let args = MessageArgs::new().with("group", group_key(group));
            assert_eq!(
                localization.format(MessageId::DevelopLookGroup, &args),
                expected,
                "{group:?}"
            );
        }
    }

    #[test]
    fn exact_english_for_the_section_title_shapes() {
        let localization = Localizer::bootstrap();
        let title = |look: Option<&str>| {
            let args = MessageArgs::new()
                .with("look-kind", if look.is_some() { "some" } else { "none" })
                .with("name", look.unwrap_or(""));
            localization.format(MessageId::DevelopLookSectionTitle, &args)
        };
        assert_eq!(title(None), "Looks");
        assert_eq!(title(Some("Portrait")), "Looks: Portrait");
    }

    #[test]
    fn exact_english_for_every_import_status_shape() {
        let localization = Localizer::bootstrap();
        let text = |kind: LookFileKind, name: &str, camera: Option<&str>| {
            let (id, args) = look_import_message(kind, name, camera);
            localization.format(id, &args.as_args())
        };
        assert_eq!(
            text(LookFileKind::ColorTable, "Portrait", None),
            "Imported the look “Portrait”"
        );
        // A color table ignores a camera, like the previous match did.
        assert_eq!(
            text(LookFileKind::ColorTable, "Portrait", Some("Canon EOS R5")),
            "Imported the look “Portrait”"
        );
        assert_eq!(
            text(LookFileKind::CameraProfile, "Base", Some("Canon EOS R5")),
            "Imported the profile “Base” for Canon EOS R5"
        );
        assert_eq!(
            text(LookFileKind::CameraProfile, "Base", None),
            "Imported the profile “Base”"
        );
    }

    #[test]
    fn the_import_status_rerenders_reordered_with_raw_values_verbatim() {
        let synthetic = synthetic_localizer();
        let (id, args) =
            look_import_message(LookFileKind::CameraProfile, "Base", Some("Canon EOS R5"));
        assert_eq!(
            synthetic.format(id, &args.as_args()),
            "PC:Base@Canon EOS R5"
        );
        let (id, args) = look_import_message(LookFileKind::ColorTable, "Portrait", None);
        assert_eq!(synthetic.format(id, &args.as_args()), "KL:Portrait");
        // The section title rerenders around the raw look name.
        let args = MessageArgs::new()
            .with("look-kind", "some")
            .with("name", "Portrait");
        assert_eq!(
            synthetic.format(MessageId::DevelopLookSectionTitle, &args),
            "T:Portrait"
        );
        let args = MessageArgs::new()
            .with("look-kind", "none")
            .with("name", "");
        assert_eq!(
            synthetic.format(MessageId::DevelopLookSectionTitle, &args),
            "T-none"
        );
        // The group labels rerender from their stable keys.
        let args = MessageArgs::new().with("group", "black-white");
        assert_eq!(synthetic.format(MessageId::DevelopLookGroup, &args), "G-bw");
    }

    #[test]
    fn exact_english_for_the_continued_literal_texts() {
        let localization = Localizer::bootstrap();
        assert_eq!(
            localization.text(MessageId::DevelopLookProfileLabel),
            "Camera profile"
        );
        assert_eq!(
            localization.text(MessageId::DevelopLookProfileLabelHint),
            "How the light that the camera measured becomes colors"
        );
        assert_eq!(
            localization.text(MessageId::DevelopLookEmptyHint),
            "Import color tables (.cube) to use them here."
        );
        assert_eq!(
            localization.text(MessageId::DevelopLookImportButtonHint),
            "Color tables (.cube) and camera profiles (.dcp)"
        );
        assert_eq!(localization.text(MessageId::DevelopLookAmount), "Amount");
        assert_eq!(localization.text(MessageId::DevelopLookNone), "None");
        assert_eq!(
            localization.text(MessageId::DevelopLookRemoveFromList),
            "Remove from list"
        );
        assert_eq!(
            localization.text(MessageId::DevelopLookFileFilter),
            "Looks and camera profiles"
        );
        // This text came from a Rust line-continuation literal; the
        // whitespace must be byte-identical to the previous text.
        let args = MessageArgs::new().with("name", "Portrait");
        assert_eq!(
            localization.format(MessageId::DevelopLookRemoveHint, &args),
            "Remove “Portrait” from the list. Photos that use it stay as they are, and you can import it again"
        );
        let args = MessageArgs::new().with("camera", "Canon EOS R5");
        assert_eq!(
            localization.format(MessageId::DevelopLookDefaultForCamera, &args),
            "Use for new photos from Canon EOS R5"
        );
        let args = MessageArgs::new().with(
            TECHNICAL_DETAILS,
            "its file was not imported on this computer",
        );
        assert_eq!(
            localization.format(MessageId::DevelopLookProfileNotUsed, &args),
            "⚠ The profile is not used: its file was not imported on this computer"
        );
        let args = MessageArgs::new()
            .with("name", "Portrait")
            .with(TECHNICAL_DETAILS, "damaged");
        assert_eq!(
            localization.format(MessageId::DevelopLookNotUsed, &args),
            "⚠ “Portrait” is not used: damaged"
        );
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, "GPU lost");
        assert_eq!(
            localization.format(MessageId::DevelopErrorLookPreviews, &args),
            "Failed to show the looks: GPU lost"
        );
        assert_eq!(
            localization.format(MessageId::DevelopErrorLookListStore, &args),
            "Failed to store the list of looks: GPU lost"
        );
        assert_eq!(
            localization.format(MessageId::DevelopErrorLookImport, &args),
            "Failed to import the look: GPU lost"
        );
    }

    #[test]
    fn the_no_look_keeps_its_functional_name() {
        // Presentation only: the synthetic look that stands for the photo
        // without a look keeps its functional name for matching, and it is
        // never stored because its amount is zero.
        let look = no_look();
        assert_eq!(look.name, "None");
        assert_eq!(look.amount, 0.0);
        let localization = Localizer::bootstrap();
        assert_eq!(localization.text(MessageId::DevelopLookNone), look.name);
    }
}
