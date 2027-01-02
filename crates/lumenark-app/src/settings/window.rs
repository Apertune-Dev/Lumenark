//! The window with all settings, divided into pages.

use eframe::egui;
use lumenark_services::{use_starting_detail, use_starting_lens};

use crate::app::paths::languages_path;
use crate::app::{LumenarkApp, Module, window_title};
use crate::controls::{choice_row, segmented};
use crate::develop::histogram::HistogramStyle;
use crate::localization::{
    CatalogMetadata, LanguageProblem, Localizer, MatchKind, MessageArgs, MessageId,
    TECHNICAL_DETAILS,
};
use crate::settings::LanguagePreference;
use crate::settings::collaboration::CollaborationEditor;
use crate::settings::default_dock;
use crate::settings::shortcut_settings::ShortcutEditor;
use crate::tasks::TaskResult;
use crate::toggle::ToggleUi;

const MIN_PAGE_LIST_WIDTH: f32 = 130.0;
const MAX_PAGE_LIST_WIDTH: f32 = 240.0;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum SettingsPage {
    #[default]
    General,
    Appearance,
    Import,
    Metadata,
    Collaboration,
    Color,
    Pen,
    Export,
    Codecs,
    ContentCredentials,
    Backup,
    Ai,
    Plugins,
    Shortcuts,
}

impl SettingsPage {
    const ALL: [Self; 14] = [
        Self::General,
        Self::Appearance,
        Self::Import,
        Self::Metadata,
        Self::Collaboration,
        Self::Color,
        Self::Pen,
        Self::Export,
        Self::Codecs,
        Self::ContentCredentials,
        Self::Backup,
        Self::Ai,
        Self::Plugins,
        Self::Shortcuts,
    ];

    fn message_id(self) -> MessageId {
        match self {
            Self::General => MessageId::SettingsPageGeneral,
            Self::Appearance => MessageId::SettingsPageAppearance,
            Self::Import => MessageId::SettingsPageImport,
            Self::Metadata => MessageId::SettingsPageMetadata,
            Self::Collaboration => MessageId::SettingsPageCollaboration,
            Self::Color => MessageId::SettingsPageColor,
            Self::Pen => MessageId::SettingsPagePen,
            Self::Export => MessageId::SettingsPageExport,
            Self::Codecs => MessageId::SettingsPageCodecs,
            Self::ContentCredentials => MessageId::SettingsPageContentCredentials,
            Self::Backup => MessageId::SettingsPageBackup,
            Self::Ai => MessageId::SettingsPageAi,
            Self::Plugins => MessageId::SettingsPagePlugins,
            Self::Shortcuts => MessageId::SettingsPageShortcuts,
        }
    }

    /// Stable identity for widgets and scroll state, independent of the label.
    fn id(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Appearance => "appearance",
            Self::Import => "import",
            Self::Metadata => "metadata",
            Self::Collaboration => "collaboration",
            Self::Color => "color",
            Self::Pen => "pen",
            Self::Export => "export",
            Self::Codecs => "codecs",
            Self::ContentCredentials => "content-credentials",
            Self::Backup => "backup",
            Self::Ai => "ai",
            Self::Plugins => "plugins",
            Self::Shortcuts => "shortcuts",
        }
    }
}

fn catalog_label(localization: &Localizer, metadata: &CatalogMetadata) -> String {
    match metadata.selector_label_id() {
        Some(id) => {
            let args = MessageArgs::new().with("autonym", metadata.autonym.as_str());
            localization.format(id, &args)
        }
        None => metadata.autonym.clone(),
    }
}

fn language_problem_text(localization: &Localizer, problem: &LanguageProblem) -> String {
    let (id, args) = match problem {
        LanguageProblem::Broken { file, details } => (
            MessageId::LanguageFileBroken,
            MessageArgs::new()
                .with("file", file.as_str())
                .with(TECHNICAL_DETAILS, details.as_str()),
        ),
        LanguageProblem::SaysEnglish { file } => (
            MessageId::LanguageFileSaysEnglish,
            MessageArgs::new().with("file", file.as_str()),
        ),
        LanguageProblem::RightToLeft { file } => (
            MessageId::LanguageFileRightToLeft,
            MessageArgs::new().with("file", file.as_str()),
        ),
        LanguageProblem::Outdated { file, count } => (
            MessageId::LanguageFileOutdated,
            MessageArgs::new()
                .with("file", file.as_str())
                .with("count", *count),
        ),
    };
    localization.format(id, &args)
}

fn effective_language_note(
    localization: &Localizer,
    preference: &LanguagePreference,
    active_tag: &str,
    active_name: &str,
    match_kind: MatchKind,
) -> Option<String> {
    match preference {
        LanguagePreference::Explicit(tag)
            if tag == active_tag && match_kind == MatchKind::Exact =>
        {
            None
        }
        LanguagePreference::Explicit(tag) if tag == active_tag => {
            let args = MessageArgs::new().with("requested", tag.as_str());
            Some(localization.format(MessageId::LanguageCatalogNotLoaded, &args))
        }
        LanguagePreference::Explicit(tag) => {
            let id = match match_kind {
                MatchKind::FinalFallback => MessageId::LanguageExplicitFallback,
                _ => MessageId::LanguageExplicitMatched,
            };
            let args = MessageArgs::new()
                .with("requested", tag.as_str())
                .with("active-name", active_name)
                .with("active-tag", active_tag);
            Some(localization.format(id, &args))
        }
        LanguagePreference::System => {
            let id = if match_kind == MatchKind::FinalFallback {
                MessageId::LanguageSystemFallback
            } else {
                MessageId::LanguageSystemEffective
            };
            let args = MessageArgs::new()
                .with("active-name", active_name)
                .with("active-tag", active_tag);
            Some(localization.format(id, &args))
        }
    }
}

/// Whether the interface is reset.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum ResetQuestion {
    #[default]
    None,
    Asked,
    Confirmed,
}

#[derive(Default)]
pub(crate) struct SettingsWindow {
    is_open: bool,
    page: SettingsPage,
    reset: ResetQuestion,
    pub shortcuts: ShortcutEditor,
    pub collaboration: CollaborationEditor,
}

impl SettingsWindow {
    pub fn is_open(&self) -> bool {
        self.is_open
    }

    /// Whether the user looks at this page.
    pub fn shows(&self, page: SettingsPage) -> bool {
        self.is_open && self.page == page
    }

    pub fn close(&mut self) {
        self.is_open = false;
    }

    /// Open a page, or the last one.
    pub fn open(&mut self, page: Option<SettingsPage>) {
        self.is_open = true;
        self.page = page.unwrap_or(self.page);
        self.reset = ResetQuestion::None;
        self.shortcuts.cancel();
        self.collaboration.cancel();
    }
}

/// Windows open in the middle instead of in a corner.
pub(crate) fn centered<'a>(window: egui::Window<'a>, ctx: &egui::Context) -> egui::Window<'a> {
    window
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.content_rect().center())
}

/// Render the title of a group of settings.
pub(crate) fn title(ui: &mut egui::Ui, text: &str) {
    ui.strong(text);
    ui.add_space(2.0);
}

/// Render the title of another group on the same page.
pub(crate) fn next_title(ui: &mut egui::Ui, text: &str) {
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(4.0);
    title(ui, text);
}

impl LumenarkApp {
    /// Render the settings if they are open.
    pub(crate) fn ui_settings(&mut self, ctx: &egui::Context) {
        if !self.settings_window.shows(SettingsPage::Metadata) {
            self.finish_custom_fields();
        }
        if !self.settings_window.is_open {
            return;
        }
        let mut is_open = true;
        let space = ctx.content_rect().size();
        let size = egui::vec2(700.0, 540.0).min(space - egui::vec2(40.0, 90.0));
        let window = egui::Window::new(self.localization.text(MessageId::SettingsWindowTitle))
            // The title is display-only; this permanent salt preserves window
            // position and state when its translation changes.
            .id(egui::Id::unique("Settings"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(size)
            .min_size(egui::vec2(480.0, 260.0).min(size));
        centered(window, ctx).show(ctx, |ui| {
            // Content must not widen the window, or it would grow with every frame.
            let area = ui.available_rect_before_wrap();
            ui.allocate_rect(area, egui::Sense::hover());
            let page_list_width =
                (area.width() * 0.30).clamp(MIN_PAGE_LIST_WIDTH, MAX_PAGE_LIST_WIDTH);
            let (list, content) = area.split_left_right_at_x(area.left() + page_list_width);
            let content = content.with_min_x(content.left() + 16.0);
            let layout = egui::Layout::top_down_justified(egui::Align::Min);
            let mut left = ui.new_child(egui::UiBuilder::new().max_rect(list).layout(layout));
            egui::ScrollArea::vertical()
                .id_salt("settings-page-list")
                .auto_shrink(false)
                .show(&mut left, |ui| self.ui_page_list(ui));
            let line = ui.visuals().widgets.noninteractive.bg_stroke;
            ui.painter()
                .vline(content.left() - 8.0, area.y_range(), line);
            let mut right = ui.new_child(egui::UiBuilder::new().max_rect(content));
            let page = self.settings_window.page;
            egui::ScrollArea::vertical()
                .id_salt(page.id())
                .auto_shrink(false)
                .show(&mut right, |ui| {
                    self.ui_settings_page(ui, page);
                    ui.add_space(8.0);
                });
        });
        self.settings_window.is_open = is_open;
        if self.settings_window.reset == ResetQuestion::Confirmed {
            // The window stores its place after it was drawn.
            self.reset_interface(ctx);
        }
        if !is_open {
            self.settings_window.shortcuts.cancel();
            self.settings_window.collaboration.cancel();
            self.hub.cancel();
            self.plugin_window.forget();
        }
    }

    fn ui_page_list(&mut self, ui: &mut egui::Ui) {
        for page in SettingsPage::ALL {
            let label = self.localization.text(page.message_id());
            let window = &mut self.settings_window;
            let clicked = ui
                .push_id(page.id(), |ui| {
                    let button = egui::Button::selectable(window.page == page, label)
                        .wrap_mode(egui::TextWrapMode::Wrap);
                    ui.add(button.min_size(egui::vec2(0.0, 26.0))).clicked()
                })
                .inner;
            if clicked {
                window.page = page;
                window.reset = ResetQuestion::None;
                window.shortcuts.cancel();
                window.collaboration.cancel();
                self.hub.cancel();
            }
        }
    }

    fn ui_settings_page(&mut self, ui: &mut egui::Ui, page: SettingsPage) {
        match page {
            SettingsPage::General => self.ui_general_page(ui),
            SettingsPage::Appearance => self.ui_appearance_page(ui),
            SettingsPage::Import => self.ui_import_page(ui),
            SettingsPage::Metadata => {
                title(
                    ui,
                    &self.localization.text(MessageId::SettingsMetadataCreator),
                );
                self.ui_template_settings(ui);
                next_title(
                    ui,
                    &self
                        .localization
                        .text(MessageId::SettingsMetadataCustomFields),
                );
                self.ui_custom_fields(ui);
                next_title(
                    ui,
                    &self
                        .localization
                        .text(MessageId::SettingsMetadataCustomTemplates),
                );
                self.ui_custom_templates(ui);
                next_title(
                    ui,
                    &self.localization.text(MessageId::SettingsMetadataSidecars),
                );
                self.ui_sidecar_settings(ui);
            }
            SettingsPage::Collaboration => self.ui_collaboration_page(ui),
            SettingsPage::Color => {
                title(ui, &self.localization.text(MessageId::SettingsColorScreen));
                let mut screens = vec![self.main_screen.screen().clone()];
                if self.has_second_window() {
                    screens.push(self.second_window.screen.screen().clone());
                    screens.dedup_by(|a, b| a.id == b.id);
                }
                if self.settings.ui_screens(ui, &screens, &self.localization) {
                    self.apply_screen();
                }
                next_title(ui, &self.localization.text(MessageId::SettingsColorHdr));
                if self.ui_hdr_settings(ui) {
                    self.save_settings();
                }
                next_title(
                    ui,
                    &self.localization.text(MessageId::SettingsColorSoftProof),
                );
                if self.settings.ui_soft_proof(ui, &self.localization) {
                    self.apply_soft_proof();
                    self.save_settings();
                }
            }
            SettingsPage::Pen => self.ui_pen_page(ui),
            SettingsPage::Export => {
                ui.weak(
                    self.localization
                        .text(MessageId::SettingsExportDefaultsHint),
                );
                ui.add_space(8.0);
                self.with_remembered_files(|app| app.ui_export_choices(ui));
            }
            SettingsPage::Backup => self.ui_backup_page(ui),
            SettingsPage::Codecs => self.ui_codecs_page(ui),
            SettingsPage::ContentCredentials => self.ui_content_credentials_page(ui),
            SettingsPage::Ai => {
                self.ui_ai_settings(ui);
                ui.separator();
                self.ui_assistant_settings(ui);
            }
            SettingsPage::Plugins => self.ui_plugins(ui),
            SettingsPage::Shortcuts => self.ui_shortcuts(ui),
        }
    }

    fn ui_language_setting(&mut self, ui: &mut egui::Ui) {
        let mut catalogs: Vec<CatalogMetadata> = self.localization.catalogs().cloned().collect();
        catalogs.sort_by(|a, b| a.autonym.cmp(&b.autonym).then_with(|| a.tag.cmp(&b.tag)));
        let selected_tag = match &self.settings.language {
            LanguagePreference::System => None,
            LanguagePreference::Explicit(tag) => Some(tag.as_str()),
        };
        let system_default = self.localization.text(MessageId::LanguageSystemDefault);
        let selected_text = match &self.settings.language {
            LanguagePreference::System => system_default.clone(),
            LanguagePreference::Explicit(tag) => catalogs
                .iter()
                .find(|metadata| metadata.tag == *tag)
                .map(|metadata| catalog_label(&self.localization, metadata))
                .unwrap_or_else(|| tag.clone()),
        };
        let catalog_labels: Vec<String> = catalogs
            .iter()
            .map(|metadata| catalog_label(&self.localization, metadata))
            .collect();
        let mut choice = None;
        egui::ComboBox::from_id_salt("language-preference")
            .selected_text(selected_text)
            .wrap_mode(egui::TextWrapMode::Wrap)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(selected_tag.is_none(), system_default)
                    .clicked()
                {
                    choice = Some(LanguagePreference::System);
                }
                for (metadata, label) in catalogs.iter().zip(catalog_labels) {
                    if ui
                        .selectable_label(selected_tag == Some(metadata.tag.as_str()), label)
                        .clicked()
                    {
                        choice = Some(LanguagePreference::Explicit(metadata.tag.clone()));
                    }
                }
            });
        // Choosing the same language again reads the languages of the system and the files again.
        if let Some(choice) = choice {
            self.settings.language = choice;
            let ctx = ui.ctx().clone();
            self.reload_localization(&ctx);
            let title = window_title(&self.localization);
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
            self.save_settings();
        }

        let active_name = self
            .localization
            .active_metadata()
            .map(|metadata| metadata.autonym.clone())
            .unwrap_or_else(|| self.localization.active_tag().to_string());
        if let Some(note) = effective_language_note(
            &self.localization,
            &self.settings.language,
            self.localization.active_tag(),
            &active_name,
            self.localization.match_kind(),
        ) {
            ui.weak(note);
        }
        self.ui_language_files(ui);
    }

    /// Render how complete the language is, which language files cannot be used, and a button to
    /// open the folder for them.
    fn ui_language_files(&mut self, ui: &mut egui::Ui) {
        let (translated, total) = self.localization.progress();
        if translated < total {
            let args = MessageArgs::new()
                .with("translated", translated)
                .with("total", total);
            let text = self.localization.format(MessageId::LanguageProgress, &args);
            ui.weak(text);
        }
        let color = ui.visuals().warn_fg_color;
        for problem in self.localization.problems() {
            ui.colored_label(color, language_problem_text(&self.localization, problem));
        }
        let button = ui
            .button(self.localization.text(MessageId::LanguageOpenFolder))
            .on_hover_text(self.localization.text(MessageId::LanguageOpenFolderHint));
        if button.clicked() {
            let folder = languages_path();
            self.tasks.run(
                ui.ctx(),
                move || lumenark_services::open_folder(&folder),
                TaskResult::FolderOpened,
            );
        }
    }

    fn ui_general_page(&mut self, ui: &mut egui::Ui) {
        title(ui, &self.localization.text(MessageId::LanguageTitle));
        self.ui_language_setting(ui);

        next_title(
            ui,
            &self.localization.text(MessageId::SettingsProfilesTitle),
        );
        ui.weak(
            self.localization
                .text(MessageId::SettingsProfilesDescription),
        );
        self.ui_settings_profiles(ui);

        next_title(ui, &self.localization.text(MessageId::SettingsStartWith));
        let library = Module::Library.label(&self.localization);
        let develop = Module::Develop.label(&self.localization);
        ui.horizontal(|ui| {
            let choices = [
                (Module::Library, library.as_str()),
                (Module::Develop, develop.as_str()),
            ];
            segmented(ui, &mut self.settings.start_module, &choices);
        });

        next_title(
            ui,
            &self.localization.text(MessageId::SettingsGraphicsCardTitle),
        );
        self.ui_graphics_card(ui);

        next_title(ui, &self.localization.text(MessageId::ModuleDevelop));
        let text = self.localization.text(MessageId::SettingsShowFilmstrip);
        ui.toggle(&mut self.settings.show_filmstrip, text);
        let text = self.localization.text(MessageId::SettingsReadAhead);
        let hint = self.localization.text(MessageId::SettingsReadAheadHint);
        ui.toggle(&mut self.settings.reads_ahead, text)
            .on_hover_text(hint);
        let histogram = self.localization.text(MessageId::SettingsHistogram);
        let brightness = self.localization.text(MessageId::HistogramBrightness);
        let choices = [
            (HistogramStyle::Colors, "RGB"),
            (HistogramStyle::Brightness, brightness.as_str()),
        ];
        choice_row(ui, &histogram, &mut self.settings.histogram_style, &choices);
        let text = self.localization.text(MessageId::SettingsShowPhotoMap);
        if ui.toggle(&mut self.settings.shows_map, text).changed() {
            if !self.settings.shows_map {
                self.map_panel.stop();
            }
            self.save_settings();
        }
        ui.weak(self.localization.text(MessageId::SettingsMapPrivacy));
        let hint = self
            .localization
            .text(MessageId::SettingsRestorePanelLayoutHint);
        if ui
            .button(
                self.localization
                    .text(MessageId::SettingsRestorePanelLayout),
            )
            .on_hover_text(hint)
            .clicked()
        {
            self.settings.dock = default_dock();
            self.show_message(MessageId::StatusPanelsRestored, &MessageArgs::new());
        }

        next_title(
            ui,
            &self.localization.text(MessageId::SettingsInterfaceTitle),
        );
        self.ui_reset_interface(ui);
    }

    /// The graphics card that computes, with the active adapter and hints.
    ///
    /// The window keeps its own adapter; the choice selects only the device
    /// that renders photos, and applies at the next start.
    fn ui_graphics_card(&mut self, ui: &mut egui::Ui) {
        let saved = self.settings.graphics_card.clone();
        let saved_identity = saved.as_ref().and_then(|card| card.identity());
        let automatic = self
            .localization
            .text(MessageId::SettingsGraphicsCardAutomatic);
        let entries: Vec<(lumenark_image::AdapterIdentity, String)> = self
            .graphics
            .inventory
            .iter()
            .map(|entry| (entry.identity.clone(), entry.label(&self.localization)))
            .collect();

        // The adapter that computes now, so the result of a restart is visible.
        match &self.graphics.active {
            Some(info) => {
                let name = entries
                    .iter()
                    .find(|(identity, _)| {
                        *identity == lumenark_image::AdapterIdentity::from_info(info)
                    })
                    .map(|(_, label)| label.clone())
                    .unwrap_or_else(|| info.name.clone());
                let args = MessageArgs::new().with("name", name.as_str());
                ui.label(
                    self.localization
                        .format(MessageId::SettingsGraphicsCardActive, &args),
                );
            }
            None => {
                ui.label(
                    self.localization
                        .text(MessageId::SettingsGraphicsCardActiveCpu),
                );
            }
        }

        let selected_text = match &saved_identity {
            Some(identity) => entries
                .iter()
                .find(|(candidate, _)| candidate == identity)
                .map(|(_, label)| label.clone())
                .unwrap_or_else(|| identity.name.clone()),
            None => automatic.clone(),
        };
        let mut choice = None;
        egui::ComboBox::from_id_salt("graphics-card")
            .selected_text(selected_text)
            .wrap_mode(egui::TextWrapMode::Wrap)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(saved_identity.is_none(), automatic.as_str())
                    .clicked()
                {
                    choice = Some(None);
                }
                for (identity, label) in &entries {
                    if ui
                        .selectable_label(saved_identity.as_ref() == Some(identity), label.as_str())
                        .clicked()
                    {
                        choice = Some(Some(identity.clone()));
                    }
                }
            });
        if let Some(choice) = choice {
            self.settings.graphics_card = choice
                .map(|identity| crate::settings::GraphicsCardSettings::from_identity(&identity));
            self.save_settings();
        }

        // A fallback explains itself only while the choice that failed at
        // startup is still the saved one; any other new choice waits for a
        // restart.
        let shows_fallback = self.graphics.failed.is_some()
            && saved_identity.as_ref() == self.graphics.failed.as_ref();
        if shows_fallback {
            let name = saved
                .as_ref()
                .map(|card| card.name.as_str())
                .unwrap_or_default();
            let args = MessageArgs::new().with("name", name);
            ui.weak(
                self.localization
                    .format(MessageId::SettingsGraphicsCardFallback, &args),
            );
        } else if self.graphics.is_pending(saved_identity.as_ref()) {
            ui.weak(
                self.localization
                    .text(MessageId::SettingsGraphicsCardRestartHint),
            );
        }
    }

    /// Render the button that resets the interface, or the question before it.
    fn ui_reset_interface(&mut self, ui: &mut egui::Ui) {
        if self.settings_window.reset == ResetQuestion::None {
            let hint = self
                .localization
                .text(MessageId::SettingsResetInterfaceHint);
            let label = self.localization.text(MessageId::SettingsResetInterface);
            if ui.button(label).on_hover_text(hint).clicked() {
                self.settings_window.reset = ResetQuestion::Asked;
            }
            return;
        }
        ui.label(self.localization.text(MessageId::SettingsResetConfirmation));
        ui.weak(self.localization.text(MessageId::SettingsResetPreserved));
        let reset = self.localization.text(MessageId::SettingsResetConfirm);
        let cancel = self.localization.text(MessageId::DialogCancel);
        ui.horizontal(|ui| {
            if ui.button(reset).clicked() {
                self.settings_window.reset = ResetQuestion::Confirmed;
            }
            if ui.button(cancel).clicked() {
                self.settings_window.reset = ResetQuestion::None;
            }
        });
    }

    fn reset_interface(&mut self, ctx: &egui::Context) {
        self.settings_window.reset = ResetQuestion::None;
        self.settings.reset_interface();
        self.reload_localization(ctx);
        self.library.reset_layout();
        self.node_view_open = false;
        // The sizes of panels, open sections, and the places of windows.
        ctx.memory_mut(|memory| {
            memory.data.clear();
            memory.reset_areas();
        });
        // This is stored there as well.
        self.use_theme(ctx, self.settings.theme.clone());
        self.save_settings();
        self.show_message(MessageId::StatusInterfaceReset, &MessageArgs::new());
    }

    fn ui_import_page(&mut self, ui: &mut egui::Ui) {
        ui.weak(self.localization.text(MessageId::SettingsImportDescription));
        ui.add_space(8.0);
        title(ui, &self.localization.text(MessageId::SettingsImportPhotos));
        self.settings.import.ui(ui, &self.localization);
        next_title(ui, &self.localization.text(MessageId::SettingsNewRaw));
        let text = self.localization.text(MessageId::SettingsSharpenNewRaw);
        let hint = self.localization.text(MessageId::SettingsSharpenNewRawHint);
        let choice = ui.toggle(&mut self.settings.sharpens_new_raw, text);
        if choice.on_hover_text(hint).changed() {
            use_starting_detail(self.settings.sharpens_new_raw);
        }
        let hint = self
            .localization
            .text(MessageId::SettingsCorrectLensNewRawHint);
        let text = self.localization.text(MessageId::SettingsCorrectLensNewRaw);
        let corrects_lens = &mut self.settings.corrects_lens_of_new_raw;
        let choice = ui.toggle(corrects_lens, text);
        if choice.on_hover_text(hint).changed() {
            use_starting_lens(self.settings.corrects_lens_of_new_raw);
        }
        next_title(
            ui,
            &self.localization.text(MessageId::SettingsWatchedFolder),
        );
        self.settings.watch.ui_source(ui, &self.localization);
        ui.add_space(4.0);
        ui.label(self.localization.text(MessageId::SettingsFiles));
        self.settings.watch.ui_files(ui, &self.localization);
        ui.add_space(4.0);
        // Tethered sessions use this as well.
        self.settings.watch.ui_shows_photos(ui, &self.localization);
        #[cfg(not(windows))]
        {
            next_title(
                ui,
                &self.localization.text(MessageId::SettingsTetheredSessions),
            );
            self.settings.tether.ui(ui, &self.localization);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn settings_page_ids_are_stable_and_unique() {
        let ids: HashSet<&str> = SettingsPage::ALL.iter().map(|page| page.id()).collect();
        assert_eq!(ids.len(), SettingsPage::ALL.len());
        assert_eq!(SettingsPage::General.id(), "general");
        assert_eq!(
            SettingsPage::General.message_id().as_str(),
            "settings-page-general"
        );
        assert_eq!(
            Localizer::bootstrap().text(SettingsPage::General.message_id()),
            "General"
        );
    }

    #[test]
    fn catalog_label_formats_the_autonym_and_review_state_together() {
        let localization = Localizer::bootstrap();
        let metadata = localization.active_metadata().unwrap();
        assert_eq!(catalog_label(&localization, metadata), "English · Source");
    }

    #[test]
    fn test_problems_of_language_files_have_a_text() {
        let localization = Localizer::bootstrap();
        let file = "fr.ftl".to_string();
        let broken = LanguageProblem::Broken {
            file: file.clone(),
            details: "line 3".to_string(),
        };
        let outdated = LanguageProblem::Outdated { file, count: 1 };
        assert_eq!(
            language_problem_text(&localization, &broken),
            "“fr.ftl” cannot be used: line 3"
        );
        assert!(language_problem_text(&localization, &outdated).contains("has 1 text that"));
    }

    #[test]
    fn language_notes_distinguish_matching_and_final_fallback() {
        let localization = Localizer::bootstrap();
        let exact = LanguagePreference::Explicit("de".into());
        assert!(
            effective_language_note(&localization, &exact, "de", "Deutsch", MatchKind::Exact)
                .is_none()
        );
        let regional = LanguagePreference::Explicit("de-at".into());
        let note = effective_language_note(
            &localization,
            &regional,
            "de",
            "Deutsch",
            MatchKind::Truncated,
        )
        .unwrap();
        assert_eq!(note, "“de-at” is matched by Deutsch (de).");
        let note = effective_language_note(
            &localization,
            &regional,
            "en",
            "English",
            MatchKind::FinalFallback,
        )
        .unwrap();
        assert_eq!(note, "“de-at” is unavailable; using English (en).");

        let system = LanguagePreference::System;
        let note =
            effective_language_note(&localization, &system, "de", "Deutsch", MatchKind::Exact)
                .unwrap();
        assert_eq!(note, "Effective language: Deutsch (de).");
        let note = effective_language_note(
            &localization,
            &system,
            "en",
            "English",
            MatchKind::FinalFallback,
        )
        .unwrap();
        assert_eq!(
            note,
            "No system language matches an installed catalog; using English (en)."
        );
    }
}
