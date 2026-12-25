//! The page of the settings for the look of the user interface.

use std::path::PathBuf;

use eframe::egui::{self, Align2, Color32, Rect, Sense, Stroke, StrokeKind, Ui, vec2};
use lumenark_services::PresetStore;
use lumenark_services::theme::{
    Density, LEAST_CONTRAST, Palette, Rgb, TEXT_SIZES, THEME_EXTENSION, Theme, free_theme_name,
};

use crate::app::LumenarkApp;
use crate::theme;

const CARD: egui::Vec2 = vec2(98.0, 74.0);
const SWATCH: f32 = 24.0;
/// Grays for the area around the photo.
const GRAYS: [(&str, u8); 6] = [
    ("Black", 0x00),
    ("Near black", 0x14),
    ("Dark gray", 0x22),
    ("Middle gray", 0x77),
    ("Light gray", 0xc9),
    ("White", 0xff),
];
const SIZES: [u16; 8] = [80, 90, 100, 110, 125, 150, 175, 200];

pub(crate) struct ThemeSettings {
    store: PresetStore<Theme>,
    naming: Option<Naming>,
    /// The zoom of `egui` in the last frame. The user can change it with the keyboard.
    zoom: f32,
}

/// Asks for a name.
struct Naming {
    name: String,
    /// The theme to rename. `None` saves the current one.
    renamed: Option<String>,
    has_focus: bool,
}

enum ThemeAction {
    /// Use a theme that is not changed yet, or change the current one.
    Use(Theme),
    /// With a name to start from.
    AskToSave(String),
    Save(String),
    AskToRename,
    Rename(String, String),
    Delete,
    Export,
    Import,
}

impl ThemeSettings {
    pub fn load(path: PathBuf) -> Self {
        Self {
            store: PresetStore::load(path),
            naming: None,
            zoom: 1.0,
        }
    }

    /// The saved or built-in theme that the current one was at first.
    fn origin(&self, current: &Theme) -> Option<Theme> {
        let mut built_in = Palette::ALL.into_iter().map(Theme::built_in);
        built_in
            .find(|theme| theme.name == current.name)
            .or_else(|| self.store.find(&current.name).cloned())
    }

    fn all(&self) -> Vec<Theme> {
        let built_in = Palette::ALL.into_iter().map(Theme::built_in);
        built_in
            .chain(self.store.presets().iter().cloned())
            .collect()
    }
}

/// Whether some text is hard to read.
fn is_faint(theme: &Theme) -> bool {
    let contrasts = theme.contrasts();
    contrasts.iter().any(|(_, ratio)| *ratio < LEAST_CONTRAST)
}

/// The nearest text size for a zoom of `egui`.
fn size_of(zoom: f32) -> u16 {
    ((zoom * 100.0).round() as u16).clamp(*TEXT_SIZES.start(), *TEXT_SIZES.end())
}

impl LumenarkApp {
    /// Use a theme from now on.
    pub(crate) fn use_theme(&mut self, ctx: &egui::Context, theme: Theme) {
        theme::apply(ctx, &theme);
        self.settings.theme = theme;
    }

    /// Keep the zoom that the user chose with the keyboard.
    pub(crate) fn follow_keyboard_zoom(&mut self, ctx: &egui::Context) {
        let zoom = ctx.zoom_factor();
        if std::mem::replace(&mut self.theme_settings.zoom, zoom) == zoom {
            return;
        }
        let theme = &mut self.settings.theme;
        theme.text_size = size_of(zoom);
        // The keyboard reaches sizes that make the app unusable.
        ctx.set_zoom_factor(f32::from(theme.text_size) / 100.0);
    }

    pub(crate) fn ui_appearance_page(&mut self, ui: &mut Ui) {
        let current = self.settings.theme.clone();
        let origin = self.theme_settings.origin(&current);
        let mut action = None;
        ui.strong("Theme");
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
            for theme in self.theme_settings.all() {
                let is_used = origin.as_ref().is_some_and(|o| o.name == theme.name);
                if ui_card(ui, &theme, is_used).clicked() {
                    action = Some(ThemeAction::Use(current.switched_to(&theme)));
                }
            }
        });
        ui.add_space(6.0);
        action = self.ui_theme_buttons(ui, &current, origin).or(action);
        action = self.ui_theme_name(ui, &current).or(action);

        let mut changed = current.clone();
        ui.add_space(8.0);
        ui_values(ui, &mut changed);
        ui.add_space(8.0);
        ui.separator();
        ui_legibility(ui, &changed);
        if changed != current {
            action = Some(ThemeAction::Use(changed));
        }
        self.run_theme_action(ui.ctx(), action);
    }

    fn ui_theme_buttons(
        &self,
        ui: &mut Ui,
        current: &Theme,
        origin: Option<Theme>,
    ) -> Option<ThemeAction> {
        let mut action = None;
        ui.horizontal_wrapped(|ui| {
            if ui
                .button("Save as…")
                .on_hover_text("Save the current look under a name")
                .clicked()
            {
                action = Some(ThemeAction::AskToSave(String::new()));
            }
            if let Some(origin) = origin {
                let original = current.switched_to(&origin);
                let is_changed = original != *current;
                let button = ui.add_enabled(is_changed, egui::Button::new("Reset"));
                let hint = format!("Go back to “{}”", origin.name);
                if button.on_hover_text(hint).clicked() {
                    action = Some(ThemeAction::Use(original));
                }
                if !Theme::is_built_in_name(&origin.name) {
                    let button = ui.add_enabled(is_changed, egui::Button::new("Update"));
                    let hint = format!("Save the current look in “{}”", origin.name);
                    if button.on_hover_text(hint).clicked() {
                        let name = origin.name.clone();
                        // The question for the name also shows a warning.
                        action = Some(if is_faint(current) {
                            ThemeAction::AskToSave(name)
                        } else {
                            ThemeAction::Save(name)
                        });
                    }
                    if ui.button("Rename…").clicked() {
                        action = Some(ThemeAction::AskToRename);
                    }
                    if ui
                        .button("Delete")
                        .on_hover_text("The current look stays")
                        .clicked()
                    {
                        action = Some(ThemeAction::Delete);
                    }
                }
            }
            if ui
                .button("Export…")
                .on_hover_text("Save the current look as a file for another computer")
                .clicked()
            {
                action = Some(ThemeAction::Export);
            }
            if ui
                .button("Import…")
                .on_hover_text("Add a theme from a file, and use it")
                .clicked()
            {
                action = Some(ThemeAction::Import);
            }
        });
        action
    }

    /// Render the field for a name, if one is needed.
    fn ui_theme_name(&mut self, ui: &mut Ui, current: &Theme) -> Option<ThemeAction> {
        let ThemeSettings { store, naming, .. } = &mut self.theme_settings;
        let dialog = naming.as_mut()?;
        let mut action = None;
        let mut is_done = false;
        let is_faint = dialog.renamed.is_none() && is_faint(current);
        ui.horizontal(|ui| {
            let field = egui::TextEdit::singleline(&mut dialog.name).hint_text("Name");
            let field = ui.add(field.desired_width(160.0));
            if !std::mem::replace(&mut dialog.has_focus, true) {
                field.request_focus();
            }
            let name = dialog.name.trim();
            let exists = store.find(name).is_some();
            let is_built_in = Theme::is_built_in_name(name);
            let (label, is_allowed) = match &dialog.renamed {
                Some(old) => ("Rename", !exists || old == name),
                None if exists => ("Replace", true),
                None if is_faint => ("Save anyway", true),
                None => ("Save", true),
            };
            let is_allowed = is_allowed && !name.is_empty() && !is_built_in;
            let is_enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let button = ui.add_enabled(is_allowed, egui::Button::new(label));
            let button = button.on_disabled_hover_text("Choose a name that no other theme has");
            if button.clicked() || (is_enter && is_allowed) {
                action = Some(match &dialog.renamed {
                    Some(old) => ThemeAction::Rename(old.clone(), name.to_string()),
                    None => ThemeAction::Save(name.to_string()),
                });
            }
            is_done = ui.button("Cancel").clicked();
        });
        if is_faint {
            let text = "⚠ Some text is too faint to read easily. See the list below.";
            ui.colored_label(ui.visuals().warn_fg_color, text);
        }
        if action.is_some() || is_done {
            *naming = None;
        }
        action
    }

    fn run_theme_action(&mut self, ctx: &egui::Context, action: Option<ThemeAction>) {
        let Some(action) = action else { return };
        let settings = &mut self.theme_settings;
        let current = self.settings.theme.clone();
        let ask = |name: String, renamed| Naming {
            name,
            renamed,
            has_focus: false,
        };
        match action {
            ThemeAction::Use(theme) => self.use_theme(ctx, theme),
            ThemeAction::AskToSave(name) => settings.naming = Some(ask(name, None)),
            ThemeAction::AskToRename => {
                settings.naming = Some(ask(current.name.clone(), Some(current.name)));
            }
            ThemeAction::Save(name) => {
                self.settings.theme.name = name;
                settings.store.upsert(self.settings.theme.clone());
                self.save_themes(format!("Saved the theme “{}”", self.settings.theme.name));
            }
            ThemeAction::Rename(old, new) => {
                if settings.store.rename(&old, &new) {
                    self.settings.theme.name = new.clone();
                    self.save_themes(format!("Renamed the theme to “{new}”"));
                }
            }
            ThemeAction::Delete => {
                settings.store.remove(&current.name);
                self.settings.theme.name.clear();
                self.save_themes(format!("Deleted the theme “{}”", current.name));
            }
            ThemeAction::Export => self.export_theme(&current),
            ThemeAction::Import => self.import_theme(ctx),
        }
    }

    fn save_themes(&mut self, message: String) {
        self.save_settings();
        match self.theme_settings.store.save() {
            Ok(()) => self.show_status(message),
            Err(e) => self.show_error("Failed to save the themes", &e),
        }
    }

    fn export_theme(&mut self, theme: &Theme) {
        // Names can have characters that are not allowed in files.
        let is_safe = |c: char| c.is_alphanumeric() || " -_".contains(c);
        let name: String = theme.name.chars().filter(|c| is_safe(*c)).collect();
        let name = if name.is_empty() { "Theme" } else { &name };
        let path = rfd::FileDialog::new()
            .add_filter("Themes", &[THEME_EXTENSION])
            .set_file_name(format!("{name}.{THEME_EXTENSION}"))
            .save_file();
        let Some(path) = path else { return };
        match theme.export(&path) {
            Ok(()) => self.show_status(format!("Exported to {}", path.display())),
            Err(e) => self.show_error("Failed to export the theme", &e),
        }
    }

    fn import_theme(&mut self, ctx: &egui::Context) {
        let path = rfd::FileDialog::new()
            .add_filter("Themes", &[THEME_EXTENSION])
            .pick_file();
        let Some(path) = path else { return };
        let mut theme = match Theme::import(&path) {
            Ok(theme) => theme,
            Err(e) => return self.show_error("Failed to import the theme", &e),
        };
        let store = &mut self.theme_settings.store;
        theme.name = free_theme_name(store, &theme.name);
        store.upsert(theme.clone());
        let message = format!("Imported the theme “{}”", theme.name);
        self.use_theme(ctx, theme);
        self.save_themes(message);
    }
}

/// Render a small picture of the app with a theme.
fn ui_card(ui: &mut Ui, theme: &Theme, is_used: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(CARD, Sense::click());
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, is_used, &theme.name));
    let visuals = ui.visuals();
    let painter = ui.painter_at(rect.expand(3.0));
    let colors = theme.palette.colors();
    let picture = rect.with_max_y(rect.bottom() - 20.0);
    let panel = picture.with_min_x(picture.right() - 36.0);
    painter.rect_filled(picture, 4.0, Color32::from_gray(theme.canvas));
    painter.rect_filled(panel, 4.0, theme::color(colors.panel));
    let photo = picture.with_max_x(panel.left()).shrink2(vec2(7.0, 10.0));
    painter.rect_filled(photo, 1.0, Color32::from_rgb(0x6f, 0x8f, 0xa6));
    let ground = photo.with_min_y(photo.center().y + 4.0);
    painter.rect_filled(ground, 1.0, Color32::from_rgb(0x5d, 0x6e, 0x4e));
    for (index, (width, color)) in [
        (22.0, colors.text),
        (17.0, theme.accent),
        (24.0, colors.weak_text),
        (12.0, theme.accent),
    ]
    .into_iter()
    .enumerate()
    {
        let start = panel.min + vec2(6.0, 9.0 + 10.0 * index as f32);
        let line = Rect::from_min_size(start, vec2(width, 3.0));
        painter.rect_filled(line, 1.0, theme::color(color));
    }
    let border = if is_used {
        Stroke::new(2.0, visuals.selection.bg_fill)
    } else if response.hovered() {
        visuals.widgets.hovered.bg_stroke
    } else {
        visuals.widgets.noninteractive.bg_stroke
    };
    painter.rect_stroke(picture, 4.0, border, StrokeKind::Outside);

    let color = if is_used {
        visuals.strong_text_color()
    } else {
        visuals.text_color()
    };
    let font = egui::FontId::proportional(12.0);
    let mut job = egui::text::LayoutJob::simple_singleline(theme.name.clone(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(CARD.x);
    let text = painter.layout_job(job);
    let place = Align2::CENTER_BOTTOM.anchor_size(rect.center_bottom(), text.size());
    painter.galley(place.min, text, color);
    response.on_hover_text(&theme.name)
}

/// Render everything that a theme contains.
fn ui_values(ui: &mut Ui, theme: &mut Theme) {
    egui::Grid::new("theme values")
        .num_columns(2)
        .spacing(vec2(16.0, 10.0))
        .show(ui, |ui| {
            ui.label("Accent color");
            ui.horizontal(|ui| {
                for (name, color) in theme.palette.accents() {
                    if ui_swatch(ui, name, color, theme.accent == color) {
                        theme.accent = color;
                    }
                }
                ui.add_space(6.0);
                ui.color_edit_button_srgb(&mut theme.accent)
                    .on_hover_text("Choose any color");
                ui.label("Other");
            });
            ui.end_row();

            ui.label("Around the photo")
                .on_hover_text("Only gray, because a tint would change how you see the colors");
            ui.horizontal(|ui| {
                for (name, gray) in GRAYS {
                    if ui_swatch(ui, name, [gray; 3], theme.canvas == gray) {
                        theme.canvas = gray;
                    }
                }
            });
            ui.end_row();

            ui.label("Spacing");
            ui.horizontal(|ui| {
                let hint = "More space, which is easier to use";
                ui.selectable_value(&mut theme.density, Density::Comfortable, "Comfortable")
                    .on_hover_text(hint);
                let hint = "Less space and smaller text, so that more fits on the screen";
                ui.selectable_value(&mut theme.density, Density::Compact, "Compact")
                    .on_hover_text(hint);
            });
            ui.end_row();

            ui.label("Text size");
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("text size")
                    .selected_text(format!("{} %", theme.text_size))
                    .width(70.0)
                    .show_ui(ui, |ui| {
                        for size in SIZES {
                            ui.selectable_value(&mut theme.text_size, size, format!("{size} %"));
                        }
                    });
                let key = ui.ctx().format_modifiers(egui::Modifiers::COMMAND);
                ui.weak(format!("Or press {key} with +, −, or 0"));
            });
            ui.end_row();
        });
}

/// Render a color to choose. Returns whether it was clicked.
fn ui_swatch(ui: &mut Ui, name: &str, color: Rgb, is_used: bool) -> bool {
    let size = egui::Vec2::splat(SWATCH);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, is_used, name));
    let visuals = ui.visuals();
    let inside = rect.shrink(3.0);
    ui.painter().rect_filled(inside, 3.0, theme::color(color));
    let border = visuals.widgets.noninteractive.bg_stroke;
    ui.painter()
        .rect_stroke(inside, 3.0, border, StrokeKind::Outside);
    if is_used || response.hovered() {
        let width = if is_used { 2.0 } else { 1.0 };
        let stroke = Stroke::new(width, visuals.strong_text_color());
        ui.painter()
            .rect_stroke(rect, 4.0, stroke, StrokeKind::Inside);
    }
    response.on_hover_text(name).clicked()
}

/// Render how readable text is.
fn ui_legibility(ui: &mut Ui, theme: &Theme) {
    ui.strong("Legibility");
    egui::Grid::new("legibility").num_columns(3).show(ui, |ui| {
        for (name, ratio) in theme.contrasts() {
            ui.label(name);
            // Rounded down, so that it never looks better than it is.
            let ratio_text = (ratio * 10.0).floor() / 10.0;
            ui.label(format!("{ratio_text:.1} to 1"));
            if ratio >= LEAST_CONTRAST {
                ui.label("Good");
            } else {
                ui.colored_label(ui.visuals().warn_fg_color, "⚠ Too faint");
            }
            ui.end_row();
        }
    });
    ui.weak("The contrast should be at least 4.5 to 1.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sizes_from_the_keyboard_stay_usable() {
        assert_eq!(size_of(1.1), 110);
        assert_eq!(size_of(0.2), 80);
        assert_eq!(size_of(5.0), 200);
        assert!(SIZES.iter().all(|size| TEXT_SIZES.contains(size)));
    }

    #[test]
    fn test_origin_of_a_changed_theme() {
        let dir = tempfile::tempdir().unwrap();
        let mut settings = ThemeSettings::load(dir.path().join("themes.json"));
        let mut mine = Theme {
            name: "Mine".into(),
            ..Theme::built_in(Palette::Studio)
        };
        settings.store.upsert(mine.clone());
        assert_eq!(settings.all().len(), 6);
        mine.canvas = 9;
        assert_eq!(settings.origin(&mine).unwrap().canvas, 0x14);
        mine.name.clear();
        assert_eq!(settings.origin(&mine), None);
        let light = Theme::built_in(Palette::Light);
        assert_eq!(settings.origin(&light), Some(light));
    }
}
