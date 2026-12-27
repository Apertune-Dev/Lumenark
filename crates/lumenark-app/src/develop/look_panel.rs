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
use crate::develop::adjustments_panel::slider;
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

    fn ui_profile(&self, ui: &mut egui::Ui, session: &ImageSession) -> Option<LookAction> {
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
            ui.label("Camera profile")
                .on_hover_text("How the light that the camera measured becomes colors");
            egui::ComboBox::from_id_salt("camera_profile")
                .selected_text(current.name())
                .width(ui.available_width() - 8.0)
                .truncate()
                .show_ui(ui, |ui| {
                    for profile in profiles {
                        let is_current = profile == *current;
                        let label = ui.selectable_label(is_current, profile.name());
                        if label.on_hover_text(profile_hint(&profile)).clicked() && !is_current {
                            action = Some(LookAction::ChooseProfile(profile));
                        }
                    }
                });
        });
        if let Some(problem) = current.file().and_then(look_file_problem) {
            let text = format!("⚠ The profile is not used: {problem}");
            ui.colored_label(ui.visuals().warn_fg_color, text);
        }

        let default = self.library.default_profile(session.shot());
        let is_standard = *current == CameraProfile::Standard && default == *current;
        if let Some(camera) = session.shot().camera.as_ref().filter(|_| !is_standard) {
            let mut is_default = default == *current;
            let text = format!("Use for new photos from {camera}");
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
            && self.ui_remove(ui, file)
        {
            action = Some(LookAction::RemoveFile(file.to_string()));
        }
        action
    }

    fn ui_looks(&mut self, ui: &mut egui::Ui, graph: &EditGraph) -> Option<LookAction> {
        let mut action = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            // All of them fit into one line this way.
            ui.spacing_mut().button_padding.x = 5.0;
            for group in LookGroup::ALL {
                ui.selectable_value(&mut self.group, Some(group), group.name());
            }
            ui.selectable_value(&mut self.group, None, "Imported");
        });
        ui.add_space(4.0);

        let looks = self.looks();
        if looks.is_empty() {
            ui.weak("Import color tables (.cube) to use them here.");
        } else {
            egui::ScrollArea::vertical()
                .max_height(GRID_HEIGHT)
                .show(ui, |ui| {
                    let width = ui.available_width() - 10.0;
                    let width = (width - GAP * (COLUMNS - 1) as f32) / COLUMNS as f32;
                    let all: Vec<_> = std::iter::once(no_look()).chain(looks).collect();
                    egui::Grid::new("looks")
                        .spacing(Vec2::splat(GAP))
                        .show(ui, |ui| {
                            for row in all.chunks(COLUMNS) {
                                for look in row {
                                    if self.ui_tile(ui, look, graph, width) {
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
                let text = format!("⚠ “{}” is not used: {problem}", look.name);
                ui.colored_label(ui.visuals().warn_fg_color, text);
            }
            let mut amount = look.amount;
            let range = (STRENGTH_RANGE, 100.0);
            if slider(ui, "Amount", &mut amount, range, 1.0, |v| format!("{v:.0}")) {
                action = Some(LookAction::SetAmount(amount));
            }
        }
        action
    }

    /// Render a look with its name. Returns whether it was clicked.
    fn ui_tile(
        &self,
        ui: &mut egui::Ui,
        look: &CreativeLook,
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
            egui::WidgetInfo::selected(kind, true, is_chosen, &look.name)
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
            look.name.clone(),
            egui::FontId::proportional(10.5),
            color,
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(width);
        let text = painter.layout_job(job);
        let position = egui::pos2(rect.center().x - text.size().x / 2.0, frame.bottom() + 2.0);
        painter.galley(position, text, color);
        response.on_hover_text(&look.name).clicked()
    }

    fn ui_files(&self, ui: &mut egui::Ui, graph: &EditGraph) -> Option<LookAction> {
        let mut action = None;
        ui.horizontal(|ui| {
            let button = ui.button("Import…");
            let hint = "Color tables (.cube) and camera profiles (.dcp)";
            if button.on_hover_text(hint).clicked() {
                action = Some(LookAction::Import);
            }
            if self.importing > 0 {
                ui.spinner();
            }
            let file = graph.look.as_ref().and_then(CreativeLook::file);
            if self.group.is_none()
                && let Some(file) = file
                && self.ui_remove(ui, file)
            {
                action = Some(LookAction::RemoveFile(file.to_string()));
            }
        });
        action
    }

    /// Render the button for removing an imported file. Returns whether it was clicked.
    fn ui_remove(&self, ui: &mut egui::Ui, file: &str) -> bool {
        let Some(name) = self.library.shown_name(file) else {
            return false;
        };
        let hint = format!(
            "Remove “{name}” from the list. Photos that use it stay as they are, and you can \
             import it again"
        );
        ui.button("Remove from list").on_hover_text(hint).clicked()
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

pub(crate) fn profile_hint(profile: &CameraProfile) -> &'static str {
    match profile {
        CameraProfile::Standard => "The colors and contrast that fit to the camera",
        CameraProfile::Neutral => "Less contrast, with more details in dark and bright areas",
        CameraProfile::Flat => "Little contrast, as a start for your own edits",
        CameraProfile::Linear => "The light as it was measured, which looks dark",
        CameraProfile::Embedded => "The profile that the camera or another application stored",
        CameraProfile::File { .. } => "An imported profile",
    }
}

impl LumenarkApp {
    /// Render the section with profiles and looks.
    pub(crate) fn ui_look_section(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &self.session else { return };
        let graph = session.graph();
        let title = match &graph.look {
            Some(look) => format!("Looks: {}", look.name),
            None => "Looks".to_string(),
        };
        let section = egui::CollapsingHeader::new(title)
            .id_salt("looks_section")
            .default_open(false)
            .show(ui, |ui| {
                let session = self.session.as_ref()?;
                let profile = self.look_panel.ui_profile(ui, session);
                self.ui_color_chart(ui);
                let graph = self.session.as_ref()?.graph();
                let panel = &mut self.look_panel;
                let look = panel.ui_looks(ui, graph);
                let files = panel.ui_files(ui, graph);
                ui.add_space(4.0);
                profile.or(look).or(files)
            });
        if section.fully_open() {
            self.render_looks(ui.ctx());
        }
        if let Some(action) = section.body_returned.flatten() {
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
            Err(e) => self.show_error("Failed to show the looks", &*e),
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
                for path in choose_files() {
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
            self.show_error("Failed to store the list of looks", &e);
        }
    }

    /// Add a file that was checked in the background.
    pub(crate) fn finish_look_check(&mut self, result: Result<Box<CheckedLook>, TaskError>) {
        let panel = &mut self.look_panel;
        panel.importing = panel.importing.saturating_sub(1);
        let look = match result {
            Ok(checked) => match panel.library.add(*checked) {
                Ok(look) => look,
                Err(e) => return self.show_error("Failed to import the look", &e),
            },
            Err(e) => return self.show_error("Failed to import the look", &*e),
        };
        let name = &look.name;
        let message = match (look.kind, &look.camera) {
            (LookFileKind::ColorTable, _) => {
                panel.group = None;
                format!("Imported the look “{name}”")
            }
            (LookFileKind::CameraProfile, Some(camera)) => {
                format!("Imported the profile “{name}” for {camera}")
            }
            (LookFileKind::CameraProfile, None) => format!("Imported the profile “{name}”"),
        };
        // Photos could already use it, without having the file.
        self.show_other_effects();
        self.library.thumbnails.invalidate_all();
        self.show_status(message);
    }
}

fn choose_files() -> Vec<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Looks and camera profiles", &["cube", "dcp"])
        .pick_files()
        .unwrap_or_default()
}
