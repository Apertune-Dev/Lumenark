//! The Content Credentials page: updating the trust lists (ADR-065).
//!
//! Updates are off by default, because the app should not connect on its own.
//! The setting and the downloaded lists belong to this computer and are not a
//! part of settings profiles, so that another person's profile does not cause
//! connections.

use eframe::egui;
use lumenark_services::{
    TRUST_LIST_BASE_URL, TrustListUpdate, remove_stored_trust_lists, trust_lists,
    update_trust_lists,
};

use crate::app::LumenarkApp;
use crate::app::paths::config_dir;
use crate::localization::{MessageArgs, MessageId};
use crate::settings::window::title;
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi;

impl LumenarkApp {
    pub(crate) fn ui_content_credentials_page(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        title(
            ui,
            &localization.text(MessageId::SettingsPageContentCredentials),
        );
        ui.weak(localization.text(MessageId::ContentCredentialsUpdatesDescription));
        ui.add_space(8.0);

        // The date of the list that is used, remembered so that the stored
        // lists are not read and parsed on the UI thread on every repaint.
        if let Some(date) = &self.credentials.list_date {
            let args = MessageArgs::new().with("date", date.as_str());
            ui.label(localization.format(MessageId::ContentCredentialsListDate, &args));
            ui.add_space(8.0);
        }

        let text = localization.text(MessageId::ContentCredentialsUpdates);
        let changed = ui
            .toggle(&mut self.settings.content_credentials.updates_enabled, text)
            .changed();
        if changed {
            // Turning updates off stops the downloads and goes back to the
            // list of the release: the downloaded lists are removed. Turning
            // them on says where the lists come from in the description above.
            if !self.settings.content_credentials.updates_enabled
                && let Some(dir) = config_dir()
                && let Err(error) = remove_stored_trust_lists(&dir)
            {
                let reason = error.to_string();
                let args = MessageArgs::new().with("error", reason.as_str());
                self.show_message(MessageId::ContentCredentialsRemoveFailed, &args);
            }
            self.refresh_credentials_list_date();
            self.save_settings();
        }

        // "Update now" works only while updates are on.
        let updates_on = self.settings.content_credentials.updates_enabled;
        let clicked = ui
            .add_enabled(
                updates_on,
                egui::Button::new(localization.text(MessageId::ContentCredentialsUpdateNow)),
            )
            .clicked();
        if clicked {
            self.start_trust_list_update(ui.ctx());
        }

        // The last problem with an update.
        if let Some(problem) = self.settings.content_credentials.last_update_error.clone() {
            let args = MessageArgs::new().with("error", problem.as_str());
            ui.colored_label(
                ui.visuals().error_fg_color,
                localization.format(MessageId::ContentCredentialsUpdateFailed, &args),
            );
        }
    }

    /// Downloads newer trust lists in the background. The request contains
    /// nothing about photos, the user, or the library.
    fn start_trust_list_update(&mut self, ctx: &egui::Context) {
        let Some(dir) = config_dir() else {
            return;
        };
        self.tasks.run_async(
            ctx,
            async move {
                update_trust_lists(&dir, TRUST_LIST_BASE_URL)
                    .await
                    .map_err(Into::into)
            },
            TaskResult::TrustListsUpdated,
        );
    }

    pub(crate) fn finish_trust_list_update(&mut self, result: Result<TrustListUpdate, TaskError>) {
        match result {
            Ok(TrustListUpdate::Updated(lists)) => {
                self.settings.content_credentials.last_update_error = None;
                let args = MessageArgs::new().with("date", lists.issue_date.as_str());
                self.show_message(MessageId::ContentCredentialsUpdated, &args);
                self.save_settings();
            }
            Ok(TrustListUpdate::NotNewer(lists)) => {
                // Say so explicitly: nothing changes when the list in use is
                // already the newest.
                self.settings.content_credentials.last_update_error = None;
                let args = MessageArgs::new().with("date", lists.issue_date.as_str());
                self.show_message(MessageId::ContentCredentialsAlreadyNewest, &args);
                self.save_settings();
            }
            Err(error) => {
                // The list that was used before stays; the settings say what
                // the problem is.
                self.settings.content_credentials.last_update_error = Some(error.to_string());
                self.save_settings();
            }
        }
        self.refresh_credentials_list_date();
    }

    /// Remembers the date of the list in use, so that the settings page does
    /// not read and parse the stored lists on the UI thread on every repaint.
    pub(crate) fn refresh_credentials_list_date(&mut self) {
        self.credentials.list_date = config_dir().map(|dir| trust_lists(&dir).issue_date);
    }

    /// Downloads newer lists at the start, if updates are on and the list in
    /// use is older than a week. This happens in the background and never
    /// because a photo is shown.
    pub(crate) fn update_trust_lists_at_startup(&mut self, ctx: &egui::Context) {
        self.refresh_credentials_list_date();
        if !self.settings.content_credentials.updates_enabled {
            return;
        }
        let Some(dir) = config_dir() else {
            return;
        };
        if !list_is_older_than_a_week(&trust_lists(&dir).issue_date) {
            return;
        }
        self.start_trust_list_update(ctx);
    }
}

/// Whether the list with this issue date (YYYY-MM-DD) is older than a week.
fn list_is_older_than_a_week(issue_date: &str) -> bool {
    let Ok(date) = chrono::NaiveDate::parse_from_str(issue_date, "%Y-%m-%d") else {
        return false;
    };
    chrono::Utc::now().date_naive() - date > chrono::Duration::days(7)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_older_than_a_week_is_due_for_an_update() {
        let today = chrono::Utc::now().date_naive();
        let days_ago = |days: i64| {
            (today - chrono::Duration::days(days))
                .format("%Y-%m-%d")
                .to_string()
        };
        assert!(list_is_older_than_a_week(&days_ago(8)));
        assert!(!list_is_older_than_a_week(&days_ago(7)));
        assert!(!list_is_older_than_a_week(&days_ago(0)));
        assert!(!list_is_older_than_a_week("not a date"));
    }
}
