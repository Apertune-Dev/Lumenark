//! Assistants that use the library through the MCP server, also while the app is open (ADR-055).
//!
//! The server is another process, which `lumenark mcp` starts. This shows what it changes.

use std::collections::HashSet;
use std::path::PathBuf;

use eframe::egui;
use lumenark_catalog::CatalogError;
use lumenark_services::{AssistantWatch, ImageSession, ServiceError};

use crate::app::LumenarkApp;
use crate::localization::{MessageArgs, MessageId};
use crate::toggle::ToggleUi as _;

mod log;

use log::AssistantLog;

#[derive(Default)]
pub(crate) struct Assistants {
    watch: Option<AssistantWatch>,
    /// Whether the open photos can have other edits in the catalog.
    has_other_edits: bool,
    /// Whether the settings that the user copies forbid changes.
    is_read_only: bool,
    pub(crate) log: AssistantLog,
}

impl Assistants {
    /// Close the connection to the catalog, for example because a backup replaces it.
    pub(crate) fn stop(&mut self) {
        self.watch = None;
        self.has_other_edits = false;
    }

    /// Read the edits of the open photos again, because somebody else changed them.
    pub(crate) fn expect_other_edits(&mut self) {
        self.has_other_edits = true;
    }
}

/// Whether another program edited the photo since it was read.
pub(crate) fn is_edited_elsewhere(e: &ServiceError) -> bool {
    matches!(e, ServiceError::Catalog(CatalogError::EditedElsewhere))
}

/// The complete status and arguments for an assistant change count. English
/// has no numeric zero plural category, so zero has its own message.
fn assistant_change_status(count: usize) -> (MessageId, MessageArgs<'static>) {
    if count == 0 {
        (MessageId::StatusAssistantChangedLibrary, MessageArgs::new())
    } else {
        (
            MessageId::StatusAssistantChanged,
            MessageArgs::new().with("count", count),
        )
    }
}

/// What users add to the settings of their assistant.
fn client_settings(program: &str, is_read_only: bool) -> String {
    let mut arguments = vec!["mcp"];
    if is_read_only {
        arguments.push("--read-only");
    }
    let server = serde_json::json!({ "command": program, "args": arguments });
    let settings = serde_json::json!({ "mcpServers": { "lumenark": server } });
    format!("{settings:#}")
}

/// How other programs start this one.
fn program() -> Option<PathBuf> {
    // The program inside of an AppImage has another path after every start.
    let image = std::env::var_os("APPIMAGE").map(PathBuf::from);
    image.or_else(|| std::env::current_exe().ok())
}

impl LumenarkApp {
    /// Show changes from now on.
    pub(crate) fn watch_assistants(&mut self, ctx: &egui::Context) {
        self.assistants.stop();
        let Some(catalog) = &self.catalog else { return };
        let ctx = ctx.clone();
        match AssistantWatch::start(catalog, move || ctx.request_repaint()) {
            Ok(watch) => self.assistants.watch = Some(watch),
            Err(e) => tracing::warn!(error = %e, "Changes by assistants are not shown"),
        }
    }

    /// Show what assistants changed since the last frame.
    pub(crate) fn handle_assistants(&mut self, ctx: &egui::Context) {
        let Some(watch) = &self.assistants.watch else {
            return;
        };
        let changes: Vec<_> = std::iter::from_fn(|| watch.next_change()).collect();
        if !changes.is_empty() {
            let mut photos = HashSet::new();
            for change in changes {
                if change.changes_edits {
                    for id in &change.photos {
                        self.library.thumbnails.invalidate(*id);
                    }
                    self.assistants.has_other_edits = true;
                }
                photos.extend(change.photos);
            }
            self.refresh_catalog_info();
            let (message, args) = assistant_change_status(photos.len());
            self.show_message(message, &args);
        }
        // Not while the user moves a slider. Saving that finds the other edits.
        if self.assistants.has_other_edits
            && !self.has_unsaved_edits()
            && !self.is_any_pointer_down(ctx)
        {
            self.assistants.has_other_edits = false;
            self.show_edits_of_others();
        }
    }

    /// Show the edits that the catalog has for the open photos.
    fn show_edits_of_others(&mut self) {
        let Some(catalog) = &self.catalog else { return };
        let read = |session: &mut Option<ImageSession>| match session {
            Some(session) => match session.read_others(catalog) {
                // It was deleted meanwhile, and is closed when the report about that arrives.
                Err(ServiceError::Catalog(CatalogError::ImageNotFound(_))) => Ok(false),
                result => result,
            },
            None => Ok(false),
        };
        let results = [read(&mut self.session), read(&mut self.compare_session)];
        let [open, compared] = results;
        match open {
            Ok(true) => {
                self.show_other_edits();
                let author = self
                    .session
                    .as_ref()
                    .and_then(ImageSession::author)
                    .map(str::to_string);
                if let Some(author) = author {
                    let args = MessageArgs::new().with("author", author.as_str());
                    self.show_message(MessageId::StatusAssistantEditedPhoto, &args);
                } else {
                    self.show_message(
                        MessageId::StatusAssistantEditedPhotoDefault,
                        &MessageArgs::new(),
                    );
                }
            }
            Ok(false) => {}
            Err(e) => self.show_service_error(MessageId::ErrorAssistantReadEdits, &e),
        }
        match compared {
            Ok(true) => self.compare_preview.invalidate(),
            Ok(false) => {}
            Err(e) => self.show_service_error(MessageId::ErrorAssistantReadEdits, &e),
        }
    }

    /// Render how to connect an assistant.
    pub(crate) fn ui_assistant_settings(&mut self, ui: &mut egui::Ui) {
        ui.strong(self.localization.text(MessageId::SettingsAssistantsTitle));
        ui.label(
            self.localization
                .text(MessageId::SettingsAssistantsDescription),
        );
        let mut may_change = !self.assistants.is_read_only;
        ui.toggle(
            &mut may_change,
            self.localization
                .text(MessageId::SettingsAssistantsAllowChanges),
        )
        .on_hover_text(
            self.localization
                .text(MessageId::SettingsAssistantsAllowChangesHint),
        );
        self.assistants.is_read_only = !may_change;
        let Some(program) = program() else { return };
        let settings = client_settings(&program.to_string_lossy(), !may_change);
        ui.weak(
            self.localization
                .text(MessageId::SettingsAssistantsInstallInstructions),
        );
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(egui::Label::new(egui::RichText::new(&settings).monospace()).wrap());
        });
        if ui
            .button(self.localization.text(MessageId::ActionCopy))
            .clicked()
        {
            ui.copy_text(settings);
            self.show_message(
                MessageId::StatusAssistantSettingsCopied,
                &MessageArgs::new(),
            );
        }
        ui.weak(self.localization.text(MessageId::SettingsAssistantsPrivacy));
        ui.add_space(4.0);
        let hint = self
            .localization
            .text(MessageId::SettingsAssistantsShowChangesHint);
        if ui
            .button(
                self.localization
                    .text(MessageId::SettingsAssistantsShowChanges),
            )
            .on_hover_text(hint)
            .clicked()
        {
            self.assistants.log.open();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::localization::Localizer;

    #[test]
    fn assistant_change_counts_use_complete_correct_plurals() {
        let localization = Localizer::bootstrap();
        for (count, expected) in [
            (0, "An assistant changed the library"),
            (1, "An assistant changed a photo"),
            (2, "An assistant changed 2 photos"),
            (1000, "An assistant changed 1000 photos"),
        ] {
            let (message, args) = assistant_change_status(count);
            assert_eq!(localization.format(message, &args), expected);
        }
    }

    #[test]
    fn test_client_settings() {
        let settings = |is_read_only| -> serde_json::Value {
            let text = client_settings("C:\\Lumenark\\lumenark.exe", is_read_only);
            serde_json::from_str(&text).unwrap()
        };
        let server = &settings(false)["mcpServers"]["lumenark"];
        assert_eq!(server["command"], "C:\\Lumenark\\lumenark.exe");
        assert_eq!(server["args"], serde_json::json!(["mcp"]));
        let args = &settings(true)["mcpServers"]["lumenark"]["args"];
        assert_eq!(args, &serde_json::json!(["mcp", "--read-only"]));
    }
}
