//! The tabs with tools beside the photo in the Develop module.

use eframe::egui::{self, Align2, FontId, Rect, Sense, Vec2, pos2, vec2};
use lumenark_core::{
    AdjustmentKind, Adjustments, ImageId, Layer, LayerType, MaskShape, PersonPart,
};
use lumenark_services::{HistoryEntry, format_shutter_speed, step_names};
use serde::{Deserialize, Serialize};

use crate::app::LumenarkApp;
use crate::controls::{button_group, text_width};
use crate::develop::mask_tools::CanvasTool;
use crate::develop::tool_bar::Icon;
use crate::library::capture_time_dialog::capture_time_description;
use crate::shortcuts::ShortcutAction;
use crate::theme;

const ICON: f32 = 18.0;
const NAME_FONT: FontId = FontId::proportional(11.0);

/// A group of tools.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DevelopTab {
    #[default]
    Light,
    Color,
    Detail,
    Mask,
    Lens,
    /// Not stored. It is shown while the user crops.
    Crop,
    Info,
    History,
}

impl DevelopTab {
    const ALL: [Self; 8] = [
        Self::Light,
        Self::Color,
        Self::Detail,
        Self::Mask,
        Self::Lens,
        Self::Crop,
        Self::Info,
        Self::History,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Color => "Color",
            Self::Detail => "Detail",
            Self::Mask => "Mask",
            Self::Lens => "Lens",
            Self::Crop => "Crop",
            Self::Info => "Info",
            Self::History => "History",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Light => Icon::Brightness,
            Self::Color => Icon::Color,
            Self::Detail => Icon::Detail,
            Self::Mask => Icon::Mask,
            Self::Lens => Icon::Lens,
            Self::Crop => Icon::Crop,
            Self::Info => Icon::Info,
            Self::History => Icon::History,
        }
    }

    fn help(self) -> &'static str {
        match self {
            Self::Light => "Exposure, contrast, and curves",
            Self::Color => {
                "White balance, saturation, black and white, single colors, and color grading"
            }
            Self::Detail => "Sharpening, noise reduction, smooth skin, vignette, and grain",
            Self::Mask => "Opacity, blend mode, and area of the selected layer",
            Self::Lens => "Correct distortion, color fringes, and dark corners",
            Self::Crop => "Crop, straighten, correct perspective, turn, or flip the photo",
            Self::Info => "File and camera",
            Self::History => "Snapshots and edit steps",
        }
    }

    /// Whether the tools change the selected layer, and not always the whole photo.
    pub fn is_for_layers(self) -> bool {
        matches!(self, Self::Light | Self::Color | Self::Detail | Self::Mask)
    }

    /// The adjustments that belong here.
    pub fn adjustments(self) -> &'static [AdjustmentKind] {
        match self {
            Self::Light => &[AdjustmentKind::Light, AdjustmentKind::Curves],
            Self::Color => &[
                AdjustmentKind::WhiteBalance,
                AdjustmentKind::Color,
                AdjustmentKind::BlackWhite,
                AdjustmentKind::Mixer,
                AdjustmentKind::Grading,
            ],
            Self::Detail => &[
                AdjustmentKind::Sharpening,
                AdjustmentKind::NoiseReduction,
                AdjustmentKind::Skin,
                AdjustmentKind::Vignette,
                AdjustmentKind::Grain,
            ],
            Self::Mask | Self::Lens | Self::Crop | Self::Info | Self::History => &[],
        }
    }

    /// The same for a layer. What fits its area best comes first.
    pub fn layer_adjustments(self, layer: &Layer) -> Vec<AdjustmentKind> {
        let mut kinds = self.adjustments().to_vec();
        let components = layer.mask.iter().flat_map(|mask| &mask.components);
        let is_skin = components
            .into_iter()
            .any(|component| match &component.shape {
                MaskShape::People { parts, .. } => parts
                    .iter()
                    .any(|part| matches!(part, PersonPart::FaceSkin | PersonPart::BodySkin)),
                _ => false,
            });
        if is_skin {
            kinds.sort_by_key(|kind| *kind != AdjustmentKind::Skin);
        }
        kinds
    }
}

impl LumenarkApp {
    /// The tab that is shown.
    pub(crate) fn develop_tab(&self) -> DevelopTab {
        if self.mask_tools.tool.is_crop() {
            DevelopTab::Crop
        } else {
            self.settings.develop_tab
        }
    }

    fn choose_tab(&mut self, tab: DevelopTab) {
        if tab == DevelopTab::Crop {
            self.choose_tool(CanvasTool::Crop);
            return;
        }
        self.settings.develop_tab = tab;
        // These have their settings in the tab that closes.
        let tool = self.mask_tools.tool;
        if tool.is_crop() || tool.is_for_color() || tool == CanvasTool::Repair {
            self.choose_tool(CanvasTool::None);
        }
    }

    /// Render the row of tabs.
    pub(crate) fn ui_develop_tabs(&mut self, ui: &mut egui::Ui) {
        // The repair tool shows its own settings below.
        let is_repairing = self.mask_tools.tool == CanvasTool::Repair;
        let current = (!is_repairing).then(|| self.develop_tab());
        let count = DevelopTab::ALL.len() as f32;
        ui.add_enabled_ui(self.session.is_some(), |ui| {
            button_group(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    // Long names need more room than short ones.
                    let widths = DevelopTab::ALL.map(|tab| text_width(ui, tab.name(), NAME_FONT));
                    let space = (ui.available_width() - widths.iter().sum::<f32>()) / count;
                    for (tab, width) in DevelopTab::ALL.into_iter().zip(widths) {
                        let is_edited = self.is_tab_edited(tab);
                        let size = vec2(width + space, theme::sized(ui.ctx(), 44.0, 37.0));
                        let mut help = tab.help().to_string();
                        if tab == DevelopTab::Crop {
                            help = self
                                .settings
                                .shortcuts
                                .hint(&help, ShortcutAction::ToolCrop);
                        }
                        let button = tab_button(ui, tab, size, Some(tab) == current, is_edited);
                        if button.on_hover_text(help).clicked() {
                            self.choose_tab(tab);
                        }
                    }
                })
            });
        });
        ui.add_space(4.0);
    }

    /// Whether something in a tab was changed, for the selected layer if there is one.
    fn is_tab_edited(&self, tab: DevelopTab) -> bool {
        let Some(session) = &self.session else {
            return false;
        };
        let graph = session.graph();
        let layer = self.selection.primary().and_then(|id| graph.layer(id));
        let neutral = Adjustments::default();
        if layer.is_none() && tab == DevelopTab::Detail {
            // What a RAW photo started with is not an edit.
            let edited = graph.edited_categories();
            return graph.ai_denoise.is_some()
                || edited.iter().any(|kind| tab.adjustments().contains(kind));
        }
        let adjustments = match layer.map(|layer| &layer.layer_type) {
            None => &graph.base,
            Some(LayerType::Adjustments(adjustments)) => adjustments,
            Some(LayerType::Group { .. } | LayerType::Effect(_)) => &neutral,
        };
        match tab {
            DevelopTab::Light => {
                adjustments.light != neutral.light || adjustments.curves != neutral.curves
            }
            DevelopTab::Color => {
                adjustments.white_balance != neutral.white_balance
                    || adjustments.color != neutral.color
                    || !adjustments.mixer.is_neutral()
                    || !adjustments.black_white.is_neutral()
                    || !adjustments.grading.is_neutral()
            }
            DevelopTab::Detail => {
                !adjustments.sharpening.is_neutral()
                    || !adjustments.noise_reduction.is_neutral()
                    || !adjustments.skin.is_neutral()
                    || !adjustments.vignette.is_neutral()
                    || !adjustments.grain.is_neutral()
            }
            DevelopTab::Mask => layer.is_some_and(|layer| layer.mask.is_some()),
            DevelopTab::Lens => !graph.lens.is_neutral(),
            DevelopTab::Crop => !graph.geometry.is_neutral(),
            DevelopTab::Info | DevelopTab::History => false,
        }
    }

    /// Render what is known about the file.
    pub(crate) fn ui_info(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &self.session else { return };
        let image = session.image_ref();
        let shot = session.shot();
        // It may have changed in the library since the photo was opened.
        let known = self.library.library.image(image.id);
        let capture_time = known.unwrap_or(image);
        let size = session.size();
        let focus = session.focus();
        let position = shot.position;
        let place = position.and_then(lumenark_services::place_name);
        let location = position.map(|position| {
            let coordinates = format_position(position);
            match &place {
                Some(place) => format!("{coordinates} — {place}"),
                None => coordinates,
            }
        });
        let rows = [
            ("File", Some(image.filename.clone())),
            ("Format", Some(image.format.as_str().to_uppercase())),
            ("Size", Some(format!("{} × {}", image.width, image.height))),
            (
                "Cropped",
                (size != session.photo_size()).then(|| format!("{} × {}", size[0], size[1])),
            ),
            (
                "HDR",
                (session.brighter_stops())
                    .map(|stops| format!("Highlights up to {stops:.1} stops above white")),
            ),
            ("Taken", capture_time_description(capture_time)),
            ("Camera", shot.camera.clone()),
            ("Lens", shot.lens.clone()),
            (
                "Focal length",
                shot.focal_length.map(|value| format!("{value} mm")),
            ),
            ("Aperture", shot.aperture.map(|value| format!("f/{value}"))),
            ("ISO", shot.iso.map(|value| format!("{value:.0}"))),
            ("Shutter", shot.shutter_speed.map(format_shutter_speed)),
            ("Location", location),
            ("Focus area", focus.mode.clone()),
            (
                "Focus distance",
                focus.distance.map(|meters| format!("{meters:.2} m")),
            ),
        ];
        egui::Grid::new("info").num_columns(2).show(ui, |ui| {
            for (name, value) in rows {
                if let Some(value) = value {
                    ui.weak(name);
                    ui.add(egui::Label::new(value).wrap());
                    ui.end_row();
                }
            }
        });
        if let Some(position) = position.filter(|_| self.settings.shows_map) {
            ui.add_space(8.0);
            let ctx = ui.ctx().clone();
            self.map_panel.ui(ui, position, &ctx);
        }
    }

    /// Render the history: snapshots first, then the steps. The current state
    /// is highlighted, plain steps off the visited path are dimmed. Clicking a
    /// state reverts to it.
    pub(crate) fn ui_history(&mut self, ui: &mut egui::Ui) {
        let (rows, current_named) = {
            let Some(session) = &self.session else {
                return;
            };
            let history = session.history();
            let current = history.current_position();
            let names = self.step_names.get(session.image_ref().id, history.log());
            let rows = history
                .log()
                .iter()
                .zip(names)
                .map(|(entry, step)| HistoryRow {
                    position: entry.position,
                    label: entry.name.clone().unwrap_or_else(|| step.clone()),
                    named: entry.name.is_some(),
                    current: entry.position == current,
                    dimmed: history.is_dimmed(entry.position),
                    time: entry.created_at.format("%Y-%m-%d %H:%M").to_string(),
                })
                .collect::<Vec<_>>();
            let current_named = history
                .log()
                .iter()
                .any(|entry| entry.position == current && entry.name.is_some());
            (rows, current_named)
        };

        let mut create_snapshot = None;
        ui.horizontal(|ui| {
            // The field would widen the whole panel otherwise.
            let width = (ui.available_width() - 120.0).max(60.0);
            let field = egui::TextEdit::singleline(&mut self.snapshot_name);
            ui.add(field.hint_text("Snapshot name").desired_width(width));
            let label = if current_named {
                "Rename snapshot"
            } else {
                "New snapshot"
            };
            if ui.button(label).clicked() && !self.snapshot_name.trim().is_empty() {
                create_snapshot = Some(self.snapshot_name.trim().to_string());
            }
        });
        if let Some(name) = create_snapshot {
            self.snapshot_name.clear();
            if let Some(session) = &mut self.session {
                session.create_snapshot(&name);
            }
            self.mark_edits_dirty();
        }
        ui.separator();

        let mut revert_to = None;
        egui::ScrollArea::vertical()
            .id_salt("history")
            .auto_shrink(false)
            .show(ui, |ui| {
                let snapshots: Vec<&HistoryRow> = rows.iter().filter(|row| row.named).collect();
                let steps: Vec<&HistoryRow> = rows.iter().filter(|row| !row.named).collect();
                history_section(ui, "Snapshots", &snapshots, &mut revert_to);
                history_section(ui, "Steps", &steps, &mut revert_to);
            });

        if let Some(position) = revert_to
            && let Some(session) = &mut self.session
            && session.revert_to(position)
        {
            self.mark_edits_dirty();
        }
    }
}

/// What the steps of the open photo changed. Finding that out takes too long for every frame.
#[derive(Default)]
pub(crate) struct StepNames {
    /// The photo, and the length and the last position of its history.
    known: Option<(ImageId, usize, i64)>,
    names: Vec<String>,
}

impl StepNames {
    fn get(&mut self, image: ImageId, log: &[HistoryEntry]) -> &[String] {
        let last = log.last().map_or(0, |entry| entry.position);
        let known = Some((image, log.len(), last));
        if self.known != known {
            self.known = known;
            self.names = step_names(log);
        }
        &self.names
    }
}

/// One row of the history panel.
struct HistoryRow {
    position: i64,
    label: String,
    named: bool,
    current: bool,
    dimmed: bool,
    time: String,
}

/// Render one section of the history panel. Clicking a row reverts to it.
fn history_section(
    ui: &mut egui::Ui,
    title: &str,
    rows: &[&HistoryRow],
    revert_to: &mut Option<i64>,
) {
    if rows.is_empty() {
        return;
    }
    ui.strong(title);
    for row in rows {
        let text = if row.dimmed {
            egui::RichText::new(&row.label).weak()
        } else {
            egui::RichText::new(&row.label)
        };
        let response = ui
            .selectable_label(row.current, text)
            .on_hover_text(row.time.as_str());
        if response.clicked() && !row.current {
            *revert_to = Some(row.position);
        }
    }
}

/// An icon above its name. A dot marks tabs with changes.
fn tab_button(
    ui: &mut egui::Ui,
    tab: DevelopTab,
    size: Vec2,
    is_active: bool,
    is_edited: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), is_active, tab.name())
    });
    let visuals = ui.visuals();
    let is_hot = response.hovered() || response.has_focus();
    let color = if is_active || is_hot {
        visuals.strong_text_color()
    } else {
        visuals.weak_text_color()
    };
    let accent = visuals.selection.bg_fill;
    let painter = ui.painter();
    if is_active {
        painter.rect_filled(rect, 4.0, visuals.widgets.inactive.weak_bg_fill);
        let line = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 2.0), rect.max);
        painter.rect_filled(line.shrink2(vec2(6.0, 0.0)), 1.0, accent);
    }
    let center = pos2(rect.center().x, rect.top() + 5.0 + ICON / 2.0);
    let place = Rect::from_center_size(center, Vec2::splat(ICON));
    tab.icon().paint(painter, place, color);
    if is_edited {
        painter.circle_filled(place.right_top() + vec2(4.0, 1.0), 2.5, accent);
    }
    painter.text(
        pos2(rect.center().x, rect.bottom() - 4.0),
        Align2::CENTER_BOTTOM,
        tab.name(),
        NAME_FONT,
        color,
    );
    response
}

/// Coordinates as maps show them, with hemisphere letters: `60.1699° N, 24.9384° E`.
fn format_position(position: lumenark_core::Position) -> String {
    let lat_dir = if position.latitude >= 0.0 { 'N' } else { 'S' };
    let lon_dir = if position.longitude >= 0.0 { 'E' } else { 'W' };
    format!(
        "{:.4}° {}, {:.4}° {}",
        position.latitude.abs(),
        lat_dir,
        position.longitude.abs(),
        lon_dir
    )
}
