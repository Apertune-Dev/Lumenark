//! Choosing a watermark: a text or a logo, with a preview on a photo.
//!
//! The Export module, the settings, and the settings of a project show the same fields.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{self, CursorIcon, Rect, Role, Sense, Stroke, StrokeKind, WidgetInfo, vec2};
use lumenark_core::{
    FolderId, ImageId, WatermarkColor, WatermarkConfig, WatermarkKind, WatermarkLogo,
    WatermarkPosition,
};
use lumenark_services::{
    LOGO_FORMATS, WatermarkPreview, add_logo, font_families, logo_folder, preview_watermark,
};

use crate::app::{LumenarkApp, task_error_message};
use crate::controls::choice_row;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi;

/// The largest preview. It is never wider than the panel.
const PREVIEW: egui::Vec2 = vec2(360.0, 260.0);
/// Width and height of a button for a position.
const CELL: f32 = 24.0;
/// How far a watermark can be moved from its position, in percent of the width and height of the
/// image. This reaches the opposite side.
const OFFSETS: std::ops::RangeInclusive<f32> = -100.0..=100.0;

/// Whose watermark it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum WatermarkOwner {
    /// The one for all exports.
    Settings,
    Project(FolderId),
}

/// What a preview shows.
#[derive(Debug, Clone, PartialEq)]
struct Shown {
    config: WatermarkConfig,
    /// `None` for a gray picture.
    photo: Option<ImageId>,
    /// Increases when photos or the colors of the screen change.
    version: u64,
}

#[derive(Default)]
struct Preview {
    /// Stays until the next one is ready.
    texture: Option<egui::TextureHandle>,
    /// What the last finished preview is about, also if it failed.
    shown: Option<Shown>,
    is_loading: bool,
    has_unknown_characters: bool,
    /// Where the watermark is in the texture, as an offset.
    offset: Option<[f32; 2]>,
    /// The offset when the user started to drag the watermark.
    dragged_from: Option<[f32; 2]>,
    /// Why the watermark cannot be used.
    problem: Option<String>,
}

/// The logos that are being copied, each with a number of its own.
#[derive(Default)]
struct LogoCopies {
    running: HashMap<WatermarkOwner, u64>,
    last: u64,
}

impl LogoCopies {
    fn start(&mut self, owner: WatermarkOwner) -> u64 {
        self.last += 1;
        self.running.insert(owner, self.last);
        self.last
    }

    /// Returns whether the logo is still wanted. The dialog can be closed since the start.
    fn finish(&mut self, owner: WatermarkOwner, copy: u64) -> bool {
        let is_wanted = self.running.get(&owner) == Some(&copy);
        if is_wanted {
            self.running.remove(&owner);
        }
        is_wanted
    }
}

/// State of the fields for watermarks.
#[derive(Default)]
pub(crate) struct WatermarkTools {
    /// The font families of the system. `None` until they are known.
    fonts: Option<Vec<String>>,
    is_finding_fonts: bool,
    previews: HashMap<WatermarkOwner, Preview>,
    copies: LogoCopies,
}

impl LumenarkApp {
    /// Render the watermark for all exports.
    pub(crate) fn ui_global_watermark(&mut self, ui: &mut egui::Ui) {
        let label = self.localization.text(MessageId::SettingsWatermarkEnabled);
        let hint = self
            .localization
            .text(MessageId::SettingsWatermarkEnabledHint);
        ui.toggle(&mut self.settings.watermark.enabled, label)
            .on_hover_text(hint);
        if self.settings.watermark.enabled {
            let mut config = self.settings.watermark.config.clone();
            let is_photo = |id: &ImageId| {
                let image = self.library.library.image(*id);
                image.is_some_and(|image| !image.format.is_video())
            };
            let mut queue = self.export_state.queue().iter().map(|photo| photo.id);
            let photo = queue.find(is_photo);
            self.ui_watermark_fields(ui, WatermarkOwner::Settings, &mut config, photo);
            self.settings.watermark.config = config;
        }
    }

    /// Render the fields of a watermark, and how it looks on `photo`.
    pub(crate) fn ui_watermark_fields(
        &mut self,
        ui: &mut egui::Ui,
        owner: WatermarkOwner,
        config: &mut WatermarkConfig,
        photo: Option<ImageId>,
    ) {
        let localization = Arc::clone(&self.localization);
        ui.push_id(owner, |ui| {
            // Above the fields, so that it stays visible while they change.
            self.ui_watermark_preview(ui, owner, config, photo);
            let kinds = [
                (WatermarkKind::Text, MessageId::SettingsWatermarkText),
                (WatermarkKind::Logo, MessageId::SettingsWatermarkLogo),
            ];
            let labels = kinds.map(|(kind, label)| (kind, localization.text(label)));
            let choices: Vec<_> = (labels.iter())
                .map(|(kind, label)| (*kind, label.as_str()))
                .collect();
            let name = localization.text(MessageId::SettingsWatermarkKind);
            choice_row(ui, &name, &mut config.kind, &choices);
            match config.kind {
                WatermarkKind::Text => {
                    self.find_fonts(ui.ctx());
                    let fonts = self.watermark_tools.fonts.as_deref();
                    ui_text(ui, config, fonts, &localization);
                }
                WatermarkKind::Logo => {
                    let is_copying = self.is_copying_logo(owner);
                    let logo = config.logo.as_ref();
                    if let Some(path) = ui_logo(ui, logo, is_copying, &localization) {
                        self.add_logo(ui.ctx(), owner, path);
                    }
                }
            }
            ui_place(ui, config, &localization);
        });
    }

    fn find_fonts(&mut self, ctx: &egui::Context) {
        let tools = &mut self.watermark_tools;
        if tools.fonts.is_some() || tools.is_finding_fonts {
            return;
        }
        tools.is_finding_fonts = true;
        let work = || Ok(font_families());
        self.tasks.run(ctx, work, TaskResult::FontsFound);
    }

    pub(crate) fn finish_finding_fonts(&mut self, result: Result<Vec<String>, TaskError>) {
        self.watermark_tools.is_finding_fonts = false;
        // The font of the app always works.
        let fonts = result.inspect_err(|e| tracing::warn!(error = %e, "No fonts of the system"));
        self.watermark_tools.fonts = Some(fonts.unwrap_or_default());
    }

    fn add_logo(&mut self, ctx: &egui::Context, owner: WatermarkOwner, path: PathBuf) {
        let Some(catalog) = &self.catalog else {
            return;
        };
        let folder = logo_folder(catalog);
        let copy = self.watermark_tools.copies.start(owner);
        let work = move || add_logo(&folder, &path);
        self.tasks
            .run(ctx, work, move |result| TaskResult::LogoAdded {
                owner,
                copy,
                result,
            });
    }

    /// Whether the user chose a logo that cannot be used yet.
    pub(crate) fn is_copying_logo(&self, owner: WatermarkOwner) -> bool {
        self.watermark_tools.copies.running.contains_key(&owner)
    }

    /// Start with new fields, for example in a dialog that was closed before.
    pub(crate) fn forget_watermark_fields(&mut self, owner: WatermarkOwner) {
        self.watermark_tools.previews.remove(&owner);
        self.watermark_tools.copies.running.remove(&owner);
    }

    /// Use a logo that was copied in the background.
    pub(crate) fn finish_adding_logo(
        &mut self,
        owner: WatermarkOwner,
        copy: u64,
        result: Result<WatermarkLogo, TaskError>,
    ) {
        if !self.watermark_tools.copies.finish(owner, copy) {
            return;
        }
        let logo = match result {
            Ok(logo) => logo,
            Err(e) => return self.show_task_error(MessageId::ErrorWatermarkLogo, e.as_ref()),
        };
        let config = match owner {
            WatermarkOwner::Settings => Some(&mut self.settings.watermark.config),
            WatermarkOwner::Project(project) => self.library.project_watermark(project),
        };
        if let Some(config) = config {
            config.logo = Some(logo);
        }
        for problem in [
            MessageId::ErrorWatermarkLogo,
            MessageId::ErrorWatermarkLogoFormat,
            MessageId::ErrorWatermarkLogoInvisible,
            MessageId::ErrorWatermarkLogoTooLarge,
        ] {
            self.forget_message(problem);
        }
        // A missing logo can be there again under the same name.
        self.forget_watermark_preview(owner);
    }

    /// Render the preview again the next time.
    fn forget_watermark_preview(&mut self, owner: WatermarkOwner) {
        if let Some(preview) = self.watermark_tools.previews.get_mut(&owner) {
            preview.shown = None;
        }
    }

    /// Show the watermark on the photo. Dragging moves it.
    fn ui_watermark_preview(
        &mut self,
        ui: &mut egui::Ui,
        owner: WatermarkOwner,
        config: &mut WatermarkConfig,
        photo: Option<ImageId>,
    ) {
        let wanted = Shown {
            config: config.clone(),
            photo,
            version: self.library.thumbnails.version(),
        };
        self.request_watermark_preview(ui.ctx(), owner, wanted);
        let Some(preview) = self.watermark_tools.previews.get_mut(&owner) else {
            return;
        };
        if let Some(texture) = &preview.texture {
            let size = texture.resolution_vec2();
            let space = PREVIEW.min(vec2(ui.available_width(), f32::INFINITY));
            let size = size * (space / size).min_elem();
            let (rect, response) = ui.allocate_exact_size(size, Sense::drag());
            let whole = Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
            ui.painter()
                .image(texture.id(), rect, whole, egui::Color32::WHITE);
            if response.drag_started() {
                // From where it is shown. Otherwise, it would not follow at first if it is at an edge.
                preview.dragged_from = preview.offset;
            }
            // Not the movement in each frame, which can start before the button was pressed.
            if let Some(from) = preview.dragged_from
                && let Some(moved) = response.total_drag_delta()
            {
                config.offset = dragged_offset(from, moved / rect.size().max(vec2(1.0, 1.0)));
            }
            if response.drag_stopped() {
                preview.dragged_from = None;
            }
            let hint = self.localization.text(MessageId::SettingsWatermarkMoveHint);
            response
                .on_hover_and_drag_cursor(CursorIcon::Grab)
                .on_hover_text(hint);
        }
        if let Some(problem) = &preview.problem {
            ui.colored_label(ui.visuals().error_fg_color, problem);
        } else if preview.has_unknown_characters && config.kind == WatermarkKind::Text {
            let text = (self.localization).text(MessageId::SettingsWatermarkUnknownCharacters);
            ui.colored_label(ui.visuals().warn_fg_color, text);
        }
    }

    fn request_watermark_preview(
        &mut self,
        ctx: &egui::Context,
        owner: WatermarkOwner,
        wanted: Shown,
    ) {
        let preview = self.watermark_tools.previews.entry(owner).or_default();
        // One at a time. The next one then has the latest values.
        if preview.is_loading || preview.shown.as_ref() == Some(&wanted) {
            return;
        }
        preview.is_loading = true;
        let catalog = self.catalog.as_ref();
        let folder = catalog.map(logo_folder);
        let photo = wanted.photo.and_then(|id| self.thumbnail_work(id));
        let renderer = Arc::clone(&self.renderer);
        let config = wanted.config.clone();
        let work = move || {
            // The watermark is what matters.
            let photo = photo.and_then(|load| load().ok());
            let mut preview = preview_watermark(folder.as_deref(), &config, photo)?;
            preview.picture = renderer.display().convert_srgb(preview.picture);
            Ok(preview)
        };
        self.tasks.run(ctx, work, move |result| {
            let shown = WatermarkShown(wanted);
            TaskResult::WatermarkPreview {
                owner,
                shown,
                result,
            }
        });
    }

    pub(crate) fn finish_watermark_preview(
        &mut self,
        ctx: &egui::Context,
        owner: WatermarkOwner,
        WatermarkShown(shown): WatermarkShown,
        result: Result<WatermarkPreview, TaskError>,
    ) {
        let preview = self.watermark_tools.previews.entry(owner).or_default();
        preview.is_loading = false;
        preview.shown = Some(shown);
        preview.problem = None;
        preview.has_unknown_characters = false;
        match result {
            Ok(new) => {
                let size = [new.picture.width() as usize, new.picture.height() as usize];
                let pixels = egui::ColorImage::from_rgba_unmultiplied(size, new.picture.as_raw());
                let options = egui::TextureOptions::LINEAR;
                preview.texture = Some(ctx.load_texture("watermark", pixels, options));
                preview.has_unknown_characters = new.has_unknown_characters;
                preview.offset = new.offset;
            }
            Err(e) => {
                let (id, args) = task_error_message(MessageId::ErrorWatermarkPreview, e.as_ref());
                preview.problem = Some(self.localization.format(id, &args.as_args()));
                // It would show a watermark that exports do not have.
                preview.texture = None;
                preview.offset = None;
            }
        }
    }
}

/// What a finished preview is about.
pub struct WatermarkShown(Shown);

/// The offset after dragging a watermark. `moved` is in parts of the photo.
fn dragged_offset(from: [f32; 2], moved: egui::Vec2) -> [f32; 2] {
    let (least, most) = (OFFSETS.start() / 100.0, OFFSETS.end() / 100.0);
    [from[0] + moved.x, from[1] + moved.y].map(|offset| offset.clamp(least, most))
}

fn ui_text(
    ui: &mut egui::Ui,
    config: &mut WatermarkConfig,
    fonts: Option<&[String]>,
    localization: &Localizer,
) {
    let edit = egui::TextEdit::multiline(&mut config.text)
        .desired_rows(2)
        .desired_width(f32::INFINITY)
        .hint_text(localization.text(MessageId::SettingsWatermarkTextHint));
    ui.add(edit);

    let standard = localization.text(MessageId::SettingsWatermarkFontStandard);
    ui.horizontal(|ui| {
        ui.label(localization.text(MessageId::SettingsWatermarkFont));
        egui::ComboBox::from_id_salt("font")
            .selected_text(config.font.as_deref().unwrap_or(&standard))
            .truncate()
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut config.font, None, standard.as_str());
                for font in fonts.unwrap_or_default() {
                    ui.selectable_value(&mut config.font, Some(font.clone()), font);
                }
            });
    });

    let label = localization.text(MessageId::SettingsWatermarkColor);
    let colors = [WatermarkColor::White, WatermarkColor::Black];
    let labels = colors.map(|color| watermark_color_label(localization, color));
    let choices: Vec<_> = (colors.into_iter().zip(&labels))
        .map(|(color, label)| (color, label.as_str()))
        .collect();
    choice_row(ui, &label, &mut config.color, &choices);
}

/// Returns the file if the user chose another one.
fn ui_logo(
    ui: &mut egui::Ui,
    logo: Option<&WatermarkLogo>,
    is_copying: bool,
    localization: &Localizer,
) -> Option<PathBuf> {
    ui.horizontal(|ui| {
        let choose = localization.text(MessageId::SettingsWatermarkChooseLogo);
        let hint = localization.text(MessageId::SettingsWatermarkChooseLogoHint);
        let button = ui.add_enabled(!is_copying, egui::Button::new(choose));
        let is_clicked = button.on_hover_text(hint).clicked();
        match logo {
            _ if is_copying => ui.weak(localization.text(MessageId::SettingsWatermarkCopyingLogo)),
            Some(logo) => ui.add(egui::Label::new(&logo.name).truncate()),
            None => ui.weak(localization.text(MessageId::SettingsWatermarkNoLogo)),
        };
        is_clicked.then(|| {
            let filter = localization.text(MessageId::SettingsWatermarkLogoFilter);
            let upper = LOGO_FORMATS.map(str::to_uppercase);
            let formats = LOGO_FORMATS
                .into_iter()
                .chain(upper.iter().map(String::as_str));
            rfd::FileDialog::new()
                .add_filter(filter, &formats.collect::<Vec<_>>())
                .pick_file()
        })?
    })
    .inner
}

/// Position, size, and opacity.
fn ui_place(ui: &mut egui::Ui, config: &mut WatermarkConfig, localization: &Localizer) {
    ui.horizontal(|ui| {
        ui.label(localization.text(MessageId::SettingsWatermarkPosition));
        egui::Grid::new("position")
            .spacing(vec2(3.0, 3.0))
            .min_col_width(CELL)
            .show(ui, |ui| {
                for (index, position) in WatermarkPosition::ALL.into_iter().enumerate() {
                    let label = watermark_position_label(localization, position);
                    if ui_position(ui, &label, config.position == position).clicked() {
                        config.position = position;
                        config.offset = [0.0; 2];
                    }
                    if index % 3 == 2 {
                        ui.end_row();
                    }
                }
            });
    });

    let (size, sizes) = match config.kind {
        WatermarkKind::Text => (&mut config.scale, 1.0..=15.0),
        WatermarkKind::Logo => (&mut config.logo_scale, 2.0..=100.0),
    };
    let [sideways, upright] = &mut config.offset;
    for (label, hint, value, range) in [
        (
            MessageId::SettingsWatermarkSize,
            Some(MessageId::SettingsWatermarkSizeHint),
            size,
            sizes,
        ),
        (
            MessageId::SettingsWatermarkOpacity,
            None,
            &mut config.opacity,
            0.0..=100.0,
        ),
        (
            MessageId::SettingsWatermarkMoveSideways,
            None,
            sideways,
            OFFSETS,
        ),
        (
            MessageId::SettingsWatermarkMoveUpright,
            None,
            upright,
            OFFSETS,
        ),
    ] {
        ui.horizontal(|ui| {
            let response = ui.label(localization.text(label));
            if let Some(hint) = hint {
                response.on_hover_text(localization.text(hint));
            }
            let mut percent = *value * 100.0;
            let slider = egui::Slider::new(&mut percent, range)
                .max_decimals(1)
                .suffix(" %");
            if ui.add(slider).changed() {
                *value = percent / 100.0;
            }
        });
    }
}

/// A cell of the grid for positions.
fn ui_position(ui: &mut egui::Ui, label: &str, is_chosen: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(CELL, CELL), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, is_chosen, label));
    let visuals = ui.visuals();
    let fill = match is_chosen {
        true => visuals.selection.bg_fill,
        false => ui.style().interact(&response).weak_bg_fill,
    };
    let line = match response.has_focus() {
        true => visuals.selection.stroke,
        false => Stroke::NONE,
    };
    ui.painter().rect(rect, 3.0, fill, line, StrokeKind::Inside);
    response.on_hover_text(label)
}

/// What a watermark shows, in one line.
pub(crate) fn watermark_label(localization: &Localizer, config: &WatermarkConfig) -> String {
    match config.kind == WatermarkKind::Logo && config.logo.is_none() {
        true => localization.text(MessageId::SettingsWatermarkNoLogo),
        false => config.label(),
    }
}

/// Stable select key for a watermark position; serialized names stay in core.
fn watermark_position_key(position: WatermarkPosition) -> &'static str {
    match position {
        WatermarkPosition::TopLeft => "top-left",
        WatermarkPosition::TopCenter => "top-center",
        WatermarkPosition::TopRight => "top-right",
        WatermarkPosition::CenterLeft => "center-left",
        WatermarkPosition::Center => "center",
        WatermarkPosition::CenterRight => "center-right",
        WatermarkPosition::BottomLeft => "bottom-left",
        WatermarkPosition::BottomCenter => "bottom-center",
        WatermarkPosition::BottomRight => "bottom-right",
    }
}

fn watermark_position_label(localization: &Localizer, position: WatermarkPosition) -> String {
    let args = MessageArgs::new().with("position", watermark_position_key(position));
    localization.format(MessageId::WatermarkPosition, &args)
}

fn watermark_color_key(color: WatermarkColor) -> &'static str {
    match color {
        WatermarkColor::White => "white",
        WatermarkColor::Black => "black",
    }
}

fn watermark_color_label(localization: &Localizer, color: WatermarkColor) -> String {
    let args = MessageArgs::new().with("color", watermark_color_key(color));
    localization.format(MessageId::WatermarkColor, &args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_logo_of_a_closed_dialog_is_not_used() {
        let owner = WatermarkOwner::Project(FolderId(1));
        let mut copies = LogoCopies::default();
        let first = copies.start(owner);
        // Closed, and opened again with another logo.
        copies.running.remove(&owner);
        assert!(!copies.finish(owner, first));
        let second = copies.start(owner);
        assert!(!copies.finish(owner, first));
        assert!(copies.running.contains_key(&owner), "nothing is saved yet");
        assert!(!copies.finish(WatermarkOwner::Settings, second));
        assert!(copies.finish(owner, second) && copies.running.is_empty());
    }

    #[test]
    fn dragging_moves_from_the_start_and_not_too_far() {
        assert_eq!(
            dragged_offset([0.25, 0.0], vec2(-0.5, 0.125)),
            [-0.25, 0.125]
        );
        assert_eq!(dragged_offset([0.25, 0.0], vec2(2.0, -2.0)), [1.0, -1.0]);
    }

    #[test]
    fn watermark_position_labels_cover_every_variant() {
        let localization = Localizer::bootstrap();
        let cases = [
            (WatermarkPosition::TopLeft, "top-left", "Top left"),
            (WatermarkPosition::TopCenter, "top-center", "Top center"),
            (WatermarkPosition::TopRight, "top-right", "Top right"),
            (WatermarkPosition::CenterLeft, "center-left", "Center left"),
            (WatermarkPosition::Center, "center", "Center"),
            (
                WatermarkPosition::CenterRight,
                "center-right",
                "Center right",
            ),
            (WatermarkPosition::BottomLeft, "bottom-left", "Bottom left"),
            (
                WatermarkPosition::BottomCenter,
                "bottom-center",
                "Bottom center",
            ),
            (
                WatermarkPosition::BottomRight,
                "bottom-right",
                "Bottom right",
            ),
        ];
        assert_eq!(cases.len(), WatermarkPosition::ALL.len());
        for (position, key, label) in cases {
            assert_eq!(watermark_position_key(position), key);
            assert_eq!(watermark_position_label(&localization, position), label);
        }
    }

    #[test]
    fn watermark_colors_keep_their_english_text() {
        let localization = Localizer::bootstrap();
        for (color, key, label) in [
            (WatermarkColor::White, "white", "White"),
            (WatermarkColor::Black, "black", "Black"),
        ] {
            assert_eq!(watermark_color_key(color), key);
            assert_eq!(watermark_color_label(&localization, color), label);
        }
    }
}
