//! The Content Credentials of a photo in the info panel (ADR-065).
//!
//! The credentials are read in the background when the information of a photo
//! is shown, never during an import, and nothing is stored in the catalog.
//! Everything in them comes from the file: names and texts stay raw values,
//! shown as plain text, and links are never opened. The app never says that
//! content is "real" or "authentic" — a signature says who signed, not
//! whether the content is true.

use std::path::PathBuf;

use eframe::egui;
use lumenark_core::ImageId;
use lumenark_services::{
    CredentialsState, IngredientState, SignatureState, bundled_trust_lists, read_credentials,
    trust_lists,
};

use crate::app::LumenarkApp;
use crate::app::paths::config_dir;
use crate::develop::tabs::ui_info_rows;
use crate::localization::{MessageArgs, MessageId};
use crate::tasks::{TaskError, TaskResult};

/// The Content Credentials shown in the info panel.
#[derive(Default)]
pub(crate) struct CredentialsView {
    /// The photo whose credentials were read last.
    image: Option<ImageId>,
    /// What was read for it.
    state: Option<CredentialsState>,
    /// A read is running for this photo.
    loading: Option<ImageId>,
    /// Whether the window with the details is open.
    window_open: bool,
    /// The issue date of the trust list in use, remembered for the settings
    /// page, so that the stored lists are not read on the UI thread.
    pub(crate) list_date: Option<String>,
}

impl LumenarkApp {
    /// The mark in the info panel. Starts the read in the background when the
    /// information of a photo is shown for the first time.
    pub(crate) fn ui_credentials_mark(&mut self, ui: &mut egui::Ui) {
        let Some((id, path)) = self.session.as_ref().map(|session| {
            let image = session.image_ref();
            (image.id, image.path.clone())
        }) else {
            return;
        };
        if self.credentials.image != Some(id) && self.credentials.loading != Some(id) {
            self.start_credentials_read(ui.ctx(), id, path);
        }
        if self.credentials.image != Some(id) {
            // Still reading, or read for another photo.
            return;
        }
        let Some(state) = &self.credentials.state else {
            return;
        };
        let localization = self.localization.clone();
        let (text, with_details) = match state {
            // No credentials are normal and not a warning.
            CredentialsState::None => return,
            CredentialsState::Unreadable => (
                localization.text(MessageId::CredentialsMarkUnreadable),
                false,
            ),
            CredentialsState::StoredElsewhere => (
                localization.text(MessageId::CredentialsMarkStoredElsewhere),
                false,
            ),
            CredentialsState::Present(credentials) => match credentials.signature {
                SignatureState::Trusted => match &credentials.signer {
                    Some(name) => {
                        let args = MessageArgs::new().with("signer", name.as_str());
                        (
                            localization.format(MessageId::CredentialsMarkSigned, &args),
                            true,
                        )
                    }
                    None => (
                        localization.text(MessageId::CredentialsMarkSignedNoName),
                        true,
                    ),
                },
                SignatureState::UnknownSigner => (
                    localization.text(MessageId::CredentialsMarkUnknownSigner),
                    true,
                ),
                SignatureState::ChangedAfterSigning => {
                    (localization.text(MessageId::CredentialsMarkChanged), true)
                }
            },
        };
        ui.add_space(4.0);
        if with_details {
            if ui.button(text).clicked() {
                self.credentials.window_open = true;
            }
        } else {
            ui.weak(text);
        }
    }

    /// The window with the details of the credentials.
    pub(crate) fn ui_credentials_window(&mut self, ctx: &egui::Context) {
        if !self.credentials.window_open {
            return;
        }
        let Some(state) = self.credentials.state.clone() else {
            return;
        };
        let CredentialsState::Present(credentials) = state else {
            self.credentials.window_open = false;
            return;
        };
        let localization = self.localization.clone();
        let mut open = self.credentials.window_open;
        egui::Window::new(localization.text(MessageId::CredentialsDetailsTitle))
            .open(&mut open)
            .show(ctx, |ui| {
                let state_text = match credentials.signature {
                    SignatureState::Trusted => {
                        localization.text(MessageId::CredentialsDetailsStateTrusted)
                    }
                    SignatureState::UnknownSigner => {
                        localization.text(MessageId::CredentialsDetailsStateUnknown)
                    }
                    SignatureState::ChangedAfterSigning => {
                        localization.text(MessageId::CredentialsDetailsStateChanged)
                    }
                };
                ui.label(state_text);
                ui.add_space(8.0);
                let actions =
                    (!credentials.actions.is_empty()).then(|| credentials.actions.join(", "));
                let rows = [
                    (MessageId::CredentialsSigner, credentials.signer.clone()),
                    (
                        MessageId::CredentialsSignerIssuer,
                        credentials.signer_issuer.clone(),
                    ),
                    (
                        MessageId::CredentialsSigningTime,
                        credentials.signing_time.clone(),
                    ),
                    (
                        MessageId::CredentialsGenerator,
                        credentials.generator.clone(),
                    ),
                    (MessageId::CredentialsActions, actions),
                ];
                ui_info_rows(ui, "credentials_details", &localization, rows);
                if credentials.ai_used {
                    ui.add_space(4.0);
                    ui.label(localization.text(MessageId::CredentialsAiUsed));
                }
                if !credentials.ingredients.is_empty() {
                    ui.add_space(8.0);
                    ui.strong(localization.text(MessageId::CredentialsIngredients));
                    for ingredient in &credentials.ingredients {
                        let state = match ingredient.state {
                            IngredientState::Valid => {
                                localization.text(MessageId::CredentialsIngredientValid)
                            }
                            IngredientState::ChangedAfterSigning => {
                                localization.text(MessageId::CredentialsIngredientChanged)
                            }
                            IngredientState::Unknown => {
                                localization.text(MessageId::CredentialsIngredientUnknown)
                            }
                        };
                        match &ingredient.title {
                            Some(title) => {
                                ui.horizontal(|ui| {
                                    ui.label(title.as_str());
                                    ui.weak(state.as_str());
                                });
                            }
                            None => {
                                ui.weak(state.as_str());
                            }
                        }
                    }
                }
                ui.add_space(8.0);
                let args = MessageArgs::new().with("date", credentials.trust_list_date.as_str());
                ui.weak(localization.format(MessageId::CredentialsTrustListDate, &args));
            });
        self.credentials.window_open = open;
    }

    /// Reads the credentials of a photo in the background, with the trust
    /// lists of this computer. This never runs during an import.
    fn start_credentials_read(&mut self, ctx: &egui::Context, id: ImageId, path: PathBuf) {
        self.credentials.loading = Some(id);
        let dir = config_dir();
        self.tasks.run(
            ctx,
            move || {
                let lists = dir
                    .as_deref()
                    .map(trust_lists)
                    .unwrap_or_else(bundled_trust_lists);
                Ok(read_credentials(&path, &lists))
            },
            move |result| TaskResult::CredentialsRead { image: id, result },
        );
    }

    pub(crate) fn finish_credentials_read(
        &mut self,
        id: ImageId,
        result: Result<CredentialsState, TaskError>,
    ) {
        if self.credentials.loading != Some(id) {
            // A newer read replaced this one.
            return;
        }
        self.credentials.loading = None;
        match result {
            Ok(state) => {
                self.credentials.image = Some(id);
                self.credentials.state = Some(state);
            }
            Err(error) => {
                // Show nothing rather than a wrong statement.
                tracing::warn!(%error, "reading the credentials of a photo failed");
                self.credentials.image = Some(id);
                self.credentials.state = Some(CredentialsState::None);
            }
        }
    }
}
