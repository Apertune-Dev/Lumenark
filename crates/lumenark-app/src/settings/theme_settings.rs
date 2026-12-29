//! The page of the settings for the look of the user interface.

use std::path::PathBuf;

use eframe::egui::{self, Align2, Color32, Rect, Sense, Stroke, StrokeKind, Ui, vec2};
use lumenark_services::PresetStore;
use lumenark_services::theme::{
    Accent, ContrastKind, Density, LEAST_CONTRAST, Palette, Rgb, TEXT_SIZES, THEME_EXTENSION,
    Theme, free_theme_name,
};

use crate::app::LumenarkApp;
use crate::controls::segmented;
use crate::localization::{Localizer, MessageArgs, MessageId, StatusMessage};
use crate::theme;

const CARD: egui::Vec2 = vec2(98.0, 74.0);
const SWATCH: f32 = 24.0;
/// Stable keys and raw grays for the area around the photo.
const GRAYS: [(&str, u8); 6] = [
    ("black", 0x00),
    ("near-black", 0x14),
    ("dark-gray", 0x22),
    ("middle-gray", 0x77),
    ("light-gray", 0xc9),
    ("white", 0xff),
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
    let contrasts = theme.contrast_descriptors();
    contrasts.iter().any(|(_, ratio)| *ratio < LEAST_CONTRAST)
}

/// The nearest text size for a zoom of `egui`.
fn size_of(zoom: f32) -> u16 {
    ((zoom * 100.0).round() as u16).clamp(*TEXT_SIZES.start(), *TEXT_SIZES.end())
}

fn accent_name(localization: &Localizer, accent: Accent) -> String {
    let args = MessageArgs::new().with("accent", accent.key());
    localization.format(MessageId::ThemeAccentName, &args)
}

fn gray_name(localization: &Localizer, key: &str) -> String {
    let args = MessageArgs::new().with("gray", key);
    localization.format(MessageId::ThemeGrayName, &args)
}

fn contrast_name(localization: &Localizer, kind: ContrastKind) -> String {
    let args = MessageArgs::new().with("contrast", kind.key());
    localization.format(MessageId::ThemeContrastName, &args)
}

fn density_name(localization: &Localizer, density: Density) -> String {
    let key = match density {
        Density::Comfortable => "comfortable",
        Density::Compact => "compact",
    };
    let args = MessageArgs::new().with("density", key);
    localization.format(MessageId::ThemeDensity, &args)
}

fn text_size_value(localization: &Localizer, size: u16) -> String {
    // Regional number formatting is a separate design. Keep the legacy raw
    // base-10 token and the exact space before the percent sign.
    let size = size.to_string();
    let args = MessageArgs::new().with("size", size.as_str());
    localization.format(MessageId::ThemeTextSizeValue, &args)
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
        let localization = self.localization.clone();
        let current = self.settings.theme.clone();
        let origin = self.theme_settings.origin(&current);
        let mut action = None;
        ui.strong(localization.text(MessageId::ThemeTitle));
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
        action = self
            .ui_theme_buttons(ui, &current, origin, &localization)
            .or(action);
        action = self.ui_theme_name(ui, &current, &localization).or(action);

        let mut changed = current.clone();
        ui.add_space(8.0);
        ui_values(ui, &mut changed, &localization);
        ui.add_space(8.0);
        ui.separator();
        ui_legibility(ui, &changed, &localization);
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
        localization: &Localizer,
    ) -> Option<ThemeAction> {
        let mut action = None;
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(localization.text(MessageId::ThemeSaveAs))
                .on_hover_text(localization.text(MessageId::ThemeSaveAsHint))
                .clicked()
            {
                action = Some(ThemeAction::AskToSave(String::new()));
            }
            if let Some(origin) = origin {
                let original = current.switched_to(&origin);
                let is_changed = original != *current;
                let button = ui.add_enabled(
                    is_changed,
                    egui::Button::new(localization.text(MessageId::ActionReset)),
                );
                let args = MessageArgs::new().with("name", origin.name.as_str());
                let hint = localization.format(MessageId::ThemeResetHint, &args);
                if button.on_hover_text(hint).clicked() {
                    action = Some(ThemeAction::Use(original));
                }
                if !Theme::is_built_in_name(&origin.name) {
                    let button = ui.add_enabled(
                        is_changed,
                        egui::Button::new(localization.text(MessageId::ThemeUpdate)),
                    );
                    let args = MessageArgs::new().with("name", origin.name.as_str());
                    let hint = localization.format(MessageId::ThemeUpdateHint, &args);
                    if button.on_hover_text(hint).clicked() {
                        let name = origin.name.clone();
                        // The question for the name also shows a warning.
                        action = Some(if is_faint(current) {
                            ThemeAction::AskToSave(name)
                        } else {
                            ThemeAction::Save(name)
                        });
                    }
                    if ui
                        .button(localization.text(MessageId::ThemeRename))
                        .clicked()
                    {
                        action = Some(ThemeAction::AskToRename);
                    }
                    if ui
                        .button(localization.text(MessageId::ActionDelete))
                        .on_hover_text(localization.text(MessageId::ThemeDeleteHint))
                        .clicked()
                    {
                        action = Some(ThemeAction::Delete);
                    }
                }
            }
            if ui
                .button(localization.text(MessageId::ActionExport))
                .on_hover_text(localization.text(MessageId::ThemeExportHint))
                .clicked()
            {
                action = Some(ThemeAction::Export);
            }
            if ui
                .button(localization.text(MessageId::ActionImport))
                .on_hover_text(localization.text(MessageId::ThemeImportHint))
                .clicked()
            {
                action = Some(ThemeAction::Import);
            }
        });
        action
    }

    /// Render the field for a name, if one is needed.
    fn ui_theme_name(
        &mut self,
        ui: &mut Ui,
        current: &Theme,
        localization: &Localizer,
    ) -> Option<ThemeAction> {
        let ThemeSettings { store, naming, .. } = &mut self.theme_settings;
        let dialog = naming.as_mut()?;
        let mut action = None;
        let mut is_done = false;
        let is_faint = dialog.renamed.is_none() && is_faint(current);
        ui.horizontal(|ui| {
            let field = egui::TextEdit::singleline(&mut dialog.name)
                .hint_text(localization.text(MessageId::ThemeNameHint));
            let field = ui.add(field.desired_width(160.0));
            if !std::mem::replace(&mut dialog.has_focus, true) {
                field.request_focus();
            }
            let name = dialog.name.trim();
            let exists = store.find(name).is_some();
            let is_built_in = Theme::is_built_in_name(name);
            let (label, is_allowed) = match &dialog.renamed {
                Some(old) => (
                    localization.text(MessageId::ActionRename),
                    !exists || old == name,
                ),
                None if exists => (localization.text(MessageId::ActionReplace), true),
                None if is_faint => (localization.text(MessageId::ThemeSaveAnyway), true),
                None => (localization.text(MessageId::ActionSave), true),
            };
            let is_allowed = is_allowed && !name.is_empty() && !is_built_in;
            let is_enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let button = ui.add_enabled(is_allowed, egui::Button::new(label));
            let button =
                button.on_disabled_hover_text(localization.text(MessageId::ThemeNameDisabledHint));
            if button.clicked() || (is_enter && is_allowed) {
                action = Some(match &dialog.renamed {
                    Some(old) => ThemeAction::Rename(old.clone(), name.to_string()),
                    None => ThemeAction::Save(name.to_string()),
                });
            }
            is_done = ui
                .button(localization.text(MessageId::DialogCancel))
                .clicked();
        });
        if is_faint {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                localization.text(MessageId::ThemeFaintWarning),
            );
        }
        if action.is_some() || is_done {
            *naming = None;
        }
        action
    }

    fn run_theme_action(&mut self, ctx: &egui::Context, action: Option<ThemeAction>) {
        let Some(action) = action else { return };
        let localization = self.localization.clone();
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
                let args = MessageArgs::new().with("name", self.settings.theme.name.as_str());
                let message = StatusMessage::localized(
                    &localization,
                    MessageId::StatusThemeSaved,
                    &args,
                    false,
                );
                self.save_themes(message);
            }
            ThemeAction::Rename(old, new) => {
                if settings.store.rename(&old, &new) {
                    self.settings.theme.name = new.clone();
                    let args = MessageArgs::new().with("name", new.as_str());
                    let message = StatusMessage::localized(
                        &localization,
                        MessageId::StatusThemeRenamed,
                        &args,
                        false,
                    );
                    self.save_themes(message);
                }
            }
            ThemeAction::Delete => {
                settings.store.remove(&current.name);
                self.settings.theme.name.clear();
                let args = MessageArgs::new().with("name", current.name.as_str());
                let message = StatusMessage::localized(
                    &localization,
                    MessageId::StatusThemeDeleted,
                    &args,
                    false,
                );
                self.save_themes(message);
            }
            ThemeAction::Export => self.export_theme(&current),
            ThemeAction::Import => self.import_theme(ctx),
        }
    }

    fn save_themes(&mut self, message: StatusMessage) {
        self.save_settings();
        match self.theme_settings.store.save() {
            Ok(()) => self.show_status_message(message),
            Err(e) => self.show_message_error(MessageId::ErrorThemesSave, &e),
        }
    }

    fn export_theme(&mut self, theme: &Theme) {
        let localization = self.localization.clone();
        // Names can have characters that are not allowed in files.
        let is_safe = |c: char| c.is_alphanumeric() || " -_".contains(c);
        let name: String = theme.name.chars().filter(|c| is_safe(*c)).collect();
        // The fallback filename is a raw file value, not UI prose.
        let name = if name.is_empty() { "Theme" } else { &name };
        let path = rfd::FileDialog::new()
            .add_filter(
                localization.text(MessageId::ThemeFileFilter),
                &[THEME_EXTENSION],
            )
            .set_file_name(format!("{name}.{THEME_EXTENSION}"))
            .save_file();
        let Some(path) = path else { return };
        match theme.export(&path) {
            Ok(()) => {
                let path = path.display().to_string();
                let args = MessageArgs::new().with("path", path.as_str());
                self.show_message(MessageId::StatusThemeExported, &args);
            }
            Err(e) => self.show_message_error(MessageId::ErrorThemeExport, &e),
        }
    }

    fn import_theme(&mut self, ctx: &egui::Context) {
        let localization = self.localization.clone();
        let path = rfd::FileDialog::new()
            .add_filter(
                localization.text(MessageId::ThemeFileFilter),
                &[THEME_EXTENSION],
            )
            .pick_file();
        let Some(path) = path else { return };
        let mut theme = match Theme::import(&path) {
            Ok(theme) => theme,
            Err(e) => return self.show_message_error(MessageId::ErrorThemeImport, &e),
        };
        let store = &mut self.theme_settings.store;
        theme.name = free_theme_name(store, &theme.name);
        store.upsert(theme.clone());
        self.use_theme(ctx, theme);
        let args = MessageArgs::new().with("name", self.settings.theme.name.as_str());
        let message =
            StatusMessage::localized(&localization, MessageId::StatusThemeImported, &args, false);
        self.save_themes(message);
    }
}

/// Render a small picture of the app with a theme.
fn ui_card(ui: &mut Ui, theme: &Theme, is_used: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(CARD, Sense::click());
    // Theme names are raw persisted/user values, including for accessibility.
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
fn ui_values(ui: &mut Ui, theme: &mut Theme, localization: &Localizer) {
    egui::Grid::new("theme values")
        .num_columns(2)
        .spacing(vec2(16.0, 10.0))
        .show(ui, |ui| {
            ui.label(localization.text(MessageId::ThemeAccentColor));
            ui.horizontal(|ui| {
                for (accent, color) in theme.palette.accent_descriptors() {
                    let name = accent_name(localization, accent);
                    if ui_swatch(ui, &name, color, theme.accent == color) {
                        theme.accent = color;
                    }
                }
                ui.add_space(6.0);
                ui.color_edit_button_srgb(&mut theme.accent)
                    .on_hover_text(localization.text(MessageId::ThemeChooseColorHint));
                ui.label(localization.text(MessageId::ThemeOtherColor));
            });
            ui.end_row();

            ui.label(localization.text(MessageId::ThemeAroundPhoto))
                .on_hover_text(localization.text(MessageId::ThemeAroundPhotoHint));
            ui.horizontal(|ui| {
                for (key, gray) in GRAYS {
                    let name = gray_name(localization, key);
                    if ui_swatch(ui, &name, [gray; 3], theme.canvas == gray) {
                        theme.canvas = gray;
                    }
                }
            });
            ui.end_row();

            ui.label(localization.text(MessageId::ThemeSpacing));
            ui.horizontal(|ui| {
                let comfortable = density_name(localization, Density::Comfortable);
                let compact = density_name(localization, Density::Compact);
                let choices = [
                    (Density::Comfortable, comfortable.as_str()),
                    (Density::Compact, compact.as_str()),
                ];
                segmented(ui, &mut theme.density, &choices);
            });
            ui.end_row();

            ui.label(localization.text(MessageId::ThemeTextSize));
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("text size")
                    .selected_text(text_size_value(localization, theme.text_size))
                    .width(70.0)
                    .show_ui(ui, |ui| {
                        for size in SIZES {
                            ui.selectable_value(
                                &mut theme.text_size,
                                size,
                                text_size_value(localization, size),
                            );
                        }
                    });
                let key = ui.ctx().format_modifiers(egui::Modifiers::COMMAND);
                let args = MessageArgs::new().with("key", key.as_str());
                ui.weak(localization.format(MessageId::ThemeTextSizeShortcut, &args));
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
fn ui_legibility(ui: &mut Ui, theme: &Theme, localization: &Localizer) {
    ui.strong(localization.text(MessageId::ThemeLegibility));
    egui::Grid::new("legibility").num_columns(3).show(ui, |ui| {
        for (kind, ratio) in theme.contrast_descriptors() {
            ui.label(contrast_name(localization, kind));
            // Rounded down, so that it never looks better than it is.
            let ratio_text = (ratio * 10.0).floor() / 10.0;
            let ratio_text = format!("{ratio_text:.1}");
            let args = MessageArgs::new().with("ratio", ratio_text.as_str());
            ui.label(localization.format(MessageId::ThemeContrastRatio, &args));
            if ratio >= LEAST_CONTRAST {
                ui.label(localization.text(MessageId::ThemeContrastGood));
            } else {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    localization.text(MessageId::ThemeContrastTooFaint),
                );
            }
            ui.end_row();
        }
    });
    ui.weak(localization.text(MessageId::ThemeContrastMinimum));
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

    #[test]
    fn appearance_descriptors_keep_exact_english_and_raw_values() {
        let localization = Localizer::bootstrap();
        for (accent, expected) in [
            (Accent::Orange, "Orange"),
            (Accent::Yellow, "Yellow"),
            (Accent::Green, "Green"),
            (Accent::Teal, "Teal"),
            (Accent::Blue, "Blue"),
            (Accent::Violet, "Violet"),
            (Accent::Pink, "Pink"),
        ] {
            assert_eq!(accent_name(&localization, accent), expected);
        }
        for (key, expected) in [
            ("black", "Black"),
            ("near-black", "Near black"),
            ("dark-gray", "Dark gray"),
            ("middle-gray", "Middle gray"),
            ("light-gray", "Light gray"),
            ("white", "White"),
        ] {
            assert_eq!(gray_name(&localization, key), expected);
        }
        for (kind, expected) in [
            (ContrastKind::TextOnPanels, "Text on panels"),
            (
                ContrastKind::SecondaryTextOnPanels,
                "Secondary text on panels",
            ),
            (ContrastKind::AccentOnPanels, "Accent color on panels"),
            (ContrastKind::TextOnAccent, "Text on the accent color"),
        ] {
            assert_eq!(contrast_name(&localization, kind), expected);
        }
        assert_eq!(
            density_name(&localization, Density::Comfortable),
            "Comfortable"
        );
        assert_eq!(density_name(&localization, Density::Compact), "Compact");
        assert_eq!(text_size_value(&localization, 100), "100 %");
        assert_eq!(text_size_value(&localization, 80), "80 %");

        // Built-in names and the actual swatch bytes are not display-localized.
        assert_eq!(Theme::built_in(Palette::Dark).name, "Lumenark Dark");
        assert_eq!(Theme::built_in(Palette::Studio).name, "Studio Pro");
        assert_eq!(Palette::Dark.accent_descriptors()[0].1, [0xff, 0x9d, 0x33]);
        assert_eq!(Palette::Light.accent_descriptors()[6].1, [0xa8, 0x32, 0x60]);
        assert_eq!(
            GRAYS.map(|(_, gray)| gray),
            [0x00, 0x14, 0x22, 0x77, 0xc9, 0xff]
        );
    }
}
