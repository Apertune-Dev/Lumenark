//! The tabs with tools beside the photo in the Develop module.

use eframe::egui::{self, Align2, FontId, Rect, Sense, Vec2, pos2, vec2};
use lumenark_core::{
    AdjustmentKind, Adjustments, ImageId, Layer, LayerType, MaskShape, PersonPart,
};
use lumenark_image::Shot;
use lumenark_services::{
    HistoryEntry, HistoryStepDescriptor, format_shutter_speed, step_descriptors,
};
use serde::{Deserialize, Serialize};

use crate::app::LumenarkApp;
use crate::controls::{button_group, section_localized, text_width};
use crate::develop::history_format::format_step_descriptor;
use crate::develop::mask_tools::CanvasTool;
use crate::develop::tool_bar::Icon;
use crate::library::capture_time_dialog::capture_time_description_localized;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::shortcuts::ShortcutAction;
use crate::theme;

const ICON: f32 = 18.0;
const NAME_SIZE: f32 = 11.0;
/// Space that stays between two names.
const NAME_GAP: f32 = 4.0;

/// A group of tools.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DevelopTab {
    /// Camera profile, looks, and presets. They change the whole photo at once.
    Looks,
    #[default]
    Light,
    Color,
    Detail,
    Mask,
    Lens,
    /// Not stored. It is shown while the user crops.
    Crop,
    /// The steps, and below them what is known about the file. That had a tab named Info before.
    #[serde(alias = "Info")]
    History,
}

impl DevelopTab {
    const ALL: [Self; 8] = [
        Self::Looks,
        Self::Light,
        Self::Color,
        Self::Detail,
        Self::Mask,
        Self::Lens,
        Self::Crop,
        Self::History,
    ];

    /// The stable, non-localized identity key of the tab. Scroll areas and
    /// other identities use this, never the translated label. The values equal
    /// the original English names, so existing identities do not change; they
    /// must never change or be translated.
    pub fn key(self) -> &'static str {
        match self {
            Self::Looks => "Looks",
            Self::Light => "Light",
            Self::Color => "Color",
            Self::Detail => "Detail",
            Self::Mask => "Mask",
            Self::Lens => "Lens",
            Self::Crop => "Crop",
            Self::History => "History",
        }
    }

    /// The registered message of the tab name.
    fn label_id(self) -> MessageId {
        match self {
            Self::Looks => MessageId::DevelopTabLooks,
            Self::Light => MessageId::DevelopTabLight,
            Self::Color => MessageId::DevelopTabColor,
            Self::Detail => MessageId::DevelopTabDetail,
            Self::Mask => MessageId::DevelopTabMask,
            Self::Lens => MessageId::DevelopTabLens,
            Self::Crop => MessageId::DevelopTabCrop,
            Self::History => MessageId::DevelopTabHistory,
        }
    }

    /// The registered message of the tab help.
    fn help_id(self) -> MessageId {
        match self {
            Self::Looks => MessageId::DevelopTabLooksHelp,
            Self::Light => MessageId::DevelopTabLightHelp,
            Self::Color => MessageId::DevelopTabColorHelp,
            Self::Detail => MessageId::DevelopTabDetailHelp,
            Self::Mask => MessageId::DevelopTabMaskHelp,
            Self::Lens => MessageId::DevelopTabLensHelp,
            Self::Crop => MessageId::DevelopTabCropHelp,
            Self::History => MessageId::DevelopTabHistoryPhotoHelp,
        }
    }

    /// The localized display name. Widget identity never derives from it.
    pub fn label(self, localization: &Localizer) -> String {
        localization.text(self.label_id())
    }

    /// The localized help text.
    pub fn help(self, localization: &Localizer) -> String {
        localization.text(self.help_id())
    }

    fn icon(self) -> Icon {
        match self {
            Self::Looks => Icon::Looks,
            Self::Light => Icon::Brightness,
            Self::Color => Icon::Color,
            Self::Detail => Icon::Detail,
            Self::Mask => Icon::Mask,
            Self::Lens => Icon::Lens,
            Self::Crop => Icon::Crop,
            Self::History => Icon::History,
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
            Self::Looks | Self::Mask | Self::Lens | Self::Crop | Self::History => &[],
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
        self.open_tab(tab);
    }

    /// Show a tab, and end a tool whose settings are in the one that closes.
    pub(crate) fn open_tab(&mut self, tab: DevelopTab) {
        let is_other = tab != self.develop_tab();
        self.settings.develop_tab = tab;
        if self.mask_tools.tool.ends_with_tab(is_other) {
            self.choose_tool(CanvasTool::None);
        }
    }

    /// Render the row of tabs.
    pub(crate) fn ui_develop_tabs(&mut self, ui: &mut egui::Ui) {
        // The repair tool shows its own settings below.
        let is_repairing = self.mask_tools.tool == CanvasTool::Repair;
        let current = (!is_repairing).then(|| self.develop_tab());
        let count = DevelopTab::ALL.len() as f32;
        let localization = self.localization.clone();
        ui.add_enabled_ui(self.session.is_some(), |ui| {
            button_group(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    // Long names need more room than short ones.
                    let font = FontId::proportional;
                    let widths = DevelopTab::ALL
                        .map(|tab| text_width(ui, &tab.label(&localization), font(NAME_SIZE)));
                    let scale = name_scale(widths.iter().sum(), ui.available_width(), count);
                    let widths = widths.map(|width| width * scale);
                    let font = font(NAME_SIZE * scale);
                    let space = (ui.available_width() - widths.iter().sum::<f32>()) / count;
                    for (tab, width) in DevelopTab::ALL.into_iter().zip(widths) {
                        let is_edited = self.is_tab_edited(tab);
                        let size = vec2(width + space, theme::sized(ui.ctx(), 44.0, 37.0));
                        let help = if tab == DevelopTab::Crop {
                            // The registered shortcut-hint message composes the
                            // help and the key, so a translation can reorder them.
                            self.settings.shortcuts.localized_hint(
                                &localization,
                                tab.help_id(),
                                ShortcutAction::ToolCrop,
                            )
                        } else {
                            tab.help(&localization)
                        };
                        let name = tab.label(&localization);
                        let button = tab_button(
                            ui,
                            tab,
                            size,
                            Some(tab) == current,
                            is_edited,
                            &name,
                            &font,
                        );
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
                || graph.enlargement.is_some()
                || edited.iter().any(|kind| tab.adjustments().contains(kind));
        }
        let adjustments = match layer.map(|layer| &layer.layer_type) {
            None => &graph.base,
            Some(LayerType::Adjustments(adjustments)) => adjustments,
            Some(LayerType::Group { .. } | LayerType::Effect(_)) => &neutral,
        };
        match tab {
            // The camera profile is how the photo is understood, and not an edit.
            DevelopTab::Looks => graph.look.is_some(),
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
            DevelopTab::History => false,
        }
    }

    /// Render what is known about the file.
    fn ui_info(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &self.session else { return };
        let image = session.image_ref();
        let shot = session.shot();
        // It may have changed in the library since the photo was opened.
        let known = self.library.library.image(image.id);
        let capture_time = known.unwrap_or(image);
        let size = session.size();
        let enlarged = session.graph().enlargement;
        let enlarged = enlarged.map(|enlargement| {
            let [width, height] = enlargement.enlarged(size);
            format!("{width} × {height}")
        });
        let focus = session.focus();
        let position = shot.position;
        let place = position.and_then(lumenark_services::place_name);
        // Coordinates and place names are raw values and stay verbatim.
        let location = position.map(|position| {
            let coordinates = format_position(position);
            match &place {
                Some(place) => format!("{coordinates} — {place}"),
                None => coordinates,
            }
        });
        let localization = self.localization.clone();
        let hdr = session.brighter_stops().map(|stops| {
            // The number is a raw value, formatted by the app.
            let stops = format!("{stops:.1}");
            let args = MessageArgs::new().with("stops", stops.as_str());
            localization.format(MessageId::DevelopInfoHdrValue, &args)
        });
        let [focal_length, aperture, iso, shutter] = exposure_rows(shot);
        let rows = [
            (MessageId::DevelopInfoFile, Some(image.filename.clone())),
            (
                MessageId::DevelopInfoFormat,
                Some(image.format.as_str().to_uppercase()),
            ),
            (
                MessageId::DevelopInfoSize,
                Some(format!("{} × {}", image.width, image.height)),
            ),
            (
                MessageId::DevelopInfoCropped,
                (size != session.photo_size()).then(|| format!("{} × {}", size[0], size[1])),
            ),
            (MessageId::DevelopInfoEnlarged, enlarged),
            (MessageId::DevelopInfoHdr, hdr),
            (
                MessageId::DevelopInfoTaken,
                capture_time_description_localized(capture_time, &localization),
            ),
            (MessageId::DevelopInfoCamera, shot.camera.clone()),
            (MessageId::DevelopInfoLens, shot.lens.clone()),
            focal_length,
            aperture,
            iso,
            shutter,
            (MessageId::DevelopInfoLocation, location),
            (MessageId::DevelopInfoFocusArea, focus.mode.clone()),
            (
                MessageId::DevelopInfoFocusDistance,
                focus.distance.map(|meters| format!("{meters:.2} m")),
            ),
        ];
        ui_info_rows(ui, "info", &localization, rows);
        self.ui_credentials_mark(ui);
        if let Some(position) = position.filter(|_| self.settings.shows_map) {
            ui.add_space(8.0);
            let ctx = ui.ctx().clone();
            self.map_panel.ui(ui, position, &ctx);
        }
    }

    /// Render the history: snapshots first, then the steps, and then what is known about the
    /// file. The current state is highlighted, plain steps off the visited path are dimmed.
    /// Clicking a state reverts to it, unless the photo is locked.
    pub(crate) fn ui_history(&mut self, ui: &mut egui::Ui, is_locked: bool) {
        let (rows, current_named) = {
            let Some(session) = &self.session else {
                return;
            };
            let history = session.history();
            let current = history.current_position();
            let descriptors = self.step_names.get(session.image_ref().id, history.log());
            let rows = history
                .log()
                .iter()
                .zip(descriptors)
                .map(|(entry, descriptor)| HistoryRow {
                    position: entry.position,
                    name: entry.name.clone(),
                    descriptor: descriptor.clone(),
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

        let localization = self.localization.clone();
        let mut create_snapshot = None;
        ui.horizontal(|ui| {
            if is_locked {
                ui.disable();
            }
            let label = if current_named {
                localization.text(MessageId::DevelopHistoryRenameSnapshot)
            } else {
                localization.text(MessageId::DevelopHistoryNewSnapshot)
            };
            // Both would widen the whole panel more with every frame otherwise.
            let font = egui::TextStyle::Button.resolve(ui.style());
            let spacing = ui.spacing();
            let margins = 2.0 * spacing.button_padding.x + spacing.item_spacing.x + 10.0;
            let button = text_width(ui, &label, font) + margins;
            let width = (ui.available_width() - button).max(60.0);
            let hint = localization.text(MessageId::DevelopHistorySnapshotNameHint);
            let field = egui::TextEdit::singleline(&mut self.snapshot_name);
            ui.add(field.hint_text(hint).desired_width(width));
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
        // The first section starts with a line.
        ui.add_space(4.0);

        let mut revert_to = None;
        egui::ScrollArea::vertical()
            .id_salt("history")
            .auto_shrink(false)
            .show(ui, |ui| {
                let snapshots: Vec<&HistoryRow> = rows.iter().filter(|row| row.named()).collect();
                let steps: Vec<&HistoryRow> = rows.iter().filter(|row| !row.named()).collect();
                let snapshots_title = localization.text(MessageId::DevelopHistorySnapshotsSection);
                let steps_title = localization.text(MessageId::DevelopHistoryStepsSection);
                for (id, title, rows) in [
                    ("history_snapshots", snapshots_title, snapshots),
                    ("history_steps", steps_title, steps),
                ] {
                    let chosen = history_section(ui, &localization, id, title, &rows, is_locked);
                    revert_to = revert_to.or(chosen);
                }
                let info_title = localization.text(MessageId::DevelopInfoTitle);
                section_localized(
                    ui,
                    &localization,
                    "photo_info",
                    info_title,
                    true,
                    false,
                    |ui| self.ui_info(ui),
                );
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
///
/// The cache holds presentation-neutral descriptors, not formatted strings, so
/// a language change re-renders the visible history without recomputing it.
#[derive(Default)]
pub(crate) struct StepNames {
    /// The photo, and the length and the last position of its history.
    known: Option<(ImageId, usize, i64)>,
    descriptors: Vec<HistoryStepDescriptor>,
}

impl StepNames {
    fn get(&mut self, image: ImageId, log: &[HistoryEntry]) -> &[HistoryStepDescriptor] {
        let last = log.last().map_or(0, |entry| entry.position);
        let known = Some((image, log.len(), last));
        if self.known != known {
            self.known = known;
            self.descriptors = step_descriptors(log);
        }
        &self.descriptors
    }
}

/// One row of the history panel.
struct HistoryRow {
    position: i64,
    /// The raw snapshot name, or `None` for a plain step. It bypasses
    /// descriptor formatting and stays verbatim.
    name: Option<String>,
    /// What a plain step changed. It is formatted at render time, never cached
    /// as a translated string across language changes.
    descriptor: HistoryStepDescriptor,
    current: bool,
    dimmed: bool,
    time: String,
}

impl HistoryRow {
    fn named(&self) -> bool {
        self.name.is_some()
    }

    /// The visible label in the active catalog.
    fn label(&self, localization: &Localizer) -> String {
        match &self.name {
            Some(name) => name.clone(),
            None => format_step_descriptor(localization, &self.descriptor),
        }
    }
}

/// Render one section of the history panel. Returns the position of a clicked row. Long lists can
/// be closed, to get to what is below them.
fn history_section(
    ui: &mut egui::Ui,
    localization: &Localizer,
    id: &str,
    title: String,
    rows: &[&HistoryRow],
    is_locked: bool,
) -> Option<i64> {
    if rows.is_empty() {
        return None;
    }
    let section = section_localized(ui, localization, id, title, true, false, |ui| {
        if is_locked {
            ui.disable();
        }
        history_rows(ui, localization, rows)
    });
    section.body.flatten()
}

fn history_rows(ui: &mut egui::Ui, localization: &Localizer, rows: &[&HistoryRow]) -> Option<i64> {
    let mut chosen = None;
    for row in rows {
        let label = row.label(localization);
        let text = if row.dimmed {
            egui::RichText::new(&label).weak()
        } else {
            egui::RichText::new(&label)
        };
        let response = ui
            .selectable_label(row.current, text)
            .on_hover_text(row.time.as_str());
        if response.clicked() && !row.current {
            chosen = Some(row.position);
        }
    }
    chosen
}

/// How much smaller the names of `count` tabs are, so that those of languages with long words do
/// not overlap. `names` is their width together.
fn name_scale(names: f32, room: f32, count: f32) -> f32 {
    ((room - NAME_GAP * count) / names).clamp(0.5, 1.0)
}

/// An icon above its name. A dot marks tabs with changes. `name` is the
/// localized display text for painting and accessibility; identity never
/// derives from it.
fn tab_button(
    ui: &mut egui::Ui,
    tab: DevelopTab,
    size: Vec2,
    is_active: bool,
    is_edited: bool,
    name: &str,
    font: &FontId,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), is_active, name)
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
        name,
        font.clone(),
        color,
    );
    response
}

/// The focal length, aperture, ISO value, and shutter speed, as the History tab and the Library
/// show them. The values are raw and stay verbatim.
pub(crate) fn exposure_rows(shot: &Shot) -> [(MessageId, Option<String>); 4] {
    [
        (
            MessageId::DevelopInfoFocalLength,
            shot.focal_length.map(|value| format!("{value} mm")),
        ),
        (
            MessageId::DevelopInfoAperture,
            shot.aperture.map(|value| format!("f/{value}")),
        ),
        (
            MessageId::DevelopInfoIso,
            shot.iso.map(|value| format!("{value:.0}")),
        ),
        (
            MessageId::DevelopInfoShutter,
            shot.shutter_speed.map(format_shutter_speed),
        ),
    ]
}

/// Render rows with a label and a value. Leaves out those without a value.
pub(crate) fn ui_info_rows(
    ui: &mut egui::Ui,
    id: &str,
    localization: &Localizer,
    rows: impl IntoIterator<Item = (MessageId, Option<String>)>,
) {
    egui::Grid::new(id).num_columns(2).show(ui, |ui| {
        for (label, value) in rows {
            if let Some(value) = value {
                ui.weak(localization.text(label));
                ui.add(egui::Label::new(value).wrap());
                ui.end_row();
            }
        }
    });
}

/// Coordinates as maps show them, with hemisphere letters: `60.1699° N, 24.9384° E`.
/// This is a raw coordinate value, not translatable text.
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

#[cfg(test)]
mod tests {
    use lumenark_core::EditGraph;
    use lumenark_services::HistoryChangeDescriptor;

    use super::*;
    use crate::develop::edit_presets::tests_support::synthetic_localizer;

    fn log() -> (ImageId, Vec<HistoryEntry>) {
        let image = ImageId::new();
        let start = EditGraph::new(image);
        let mut edited = start.clone();
        edited.base.light.exposure = 1.0;
        let log = vec![
            HistoryEntry::new(0, None, start),
            HistoryEntry::new(1, None, edited),
        ];
        (image, log)
    }

    #[test]
    fn the_cache_holds_descriptors_that_rerender_after_a_language_change() {
        let (image, log) = log();
        let mut cache = StepNames::default();
        // The history is computed once; the descriptors are cached.
        let descriptors = cache.get(image, &log).to_vec();
        assert_eq!(descriptors.len(), 2);
        assert_eq!(descriptors[0].change, HistoryChangeDescriptor::Unedited);

        let english = Localizer::bootstrap();
        let labels: Vec<String> = descriptors
            .iter()
            .map(|descriptor| format_step_descriptor(&english, descriptor))
            .collect();
        assert_eq!(labels, ["Unedited", "Exposure"]);

        // The same cached descriptors format in another catalog, without
        // recomputing the history. The shared synthetic fixture is token-only
        // formatting data; its history entries were independently validated as
        // formatting tokens on 2026-12-28.
        let synthetic = synthetic_localizer();
        let labels: Vec<String> = descriptors
            .iter()
            .map(|descriptor| format_step_descriptor(&synthetic, descriptor))
            .collect();
        assert_eq!(labels, ["H-unedited", "HS-exposure"]);

        // An unchanged log keeps the cached descriptors.
        let cached_again = cache.get(image, &log);
        assert_eq!(cached_again, descriptors.as_slice());
    }

    #[test]
    fn long_names_of_tabs_get_smaller_instead_of_overlapping() {
        // English has enough room, but Italian has not.
        assert!((name_scale(220.0, 284.0, 8.0) - 1.0).abs() < f32::EPSILON);
        let scale = name_scale(321.0, 284.0, 8.0);
        assert!(321.0 * scale + NAME_GAP * 8.0 <= 284.01, "{scale}");
    }

    #[test]
    fn a_snapshot_name_is_raw_and_bypasses_descriptor_formatting() {
        let (image, log) = log();
        let mut cache = StepNames::default();
        let descriptor = cache.get(image, &log)[1].clone();
        let row = HistoryRow {
            position: 1,
            name: Some("My snapshot".to_string()),
            descriptor,
            current: false,
            dimmed: false,
            time: String::new(),
        };
        let synthetic = synthetic_localizer();
        assert_eq!(row.label(&synthetic), "My snapshot");
        let plain = HistoryRow { name: None, ..row };
        assert_eq!(plain.label(&synthetic), "HS-exposure");
    }

    #[test]
    fn tab_identities_use_the_stable_key_not_the_label() {
        let localization = Localizer::bootstrap();
        for tab in DevelopTab::ALL {
            // The key equals the original English name, so existing egui
            // identities are unchanged, and it never comes from the catalog.
            assert_eq!(tab.key(), tab.label(&localization));
        }
        assert_eq!(DevelopTab::Looks.key(), "Looks");
        assert_eq!(DevelopTab::Light.key(), "Light");
        assert_eq!(DevelopTab::History.key(), "History");
    }
}
