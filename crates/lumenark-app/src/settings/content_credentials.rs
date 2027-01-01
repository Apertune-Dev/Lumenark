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
            if !self.settings.content_credentials.updates_enabled {
                self.remove_downloaded_lists();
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
        match finished_update(self.settings.content_credentials.updates_enabled, &result) {
            FinishedUpdate::Kept(date) => {
                self.settings.content_credentials.last_update_error = None;
                let args = MessageArgs::new().with("date", date.as_str());
                self.show_message(MessageId::ContentCredentialsUpdated, &args);
            }
            FinishedUpdate::NotNewer(date) => {
                // Say so explicitly: nothing changes when the list in use is
                // already the newest.
                self.settings.content_credentials.last_update_error = None;
                let args = MessageArgs::new().with("date", date.as_str());
                self.show_message(MessageId::ContentCredentialsAlreadyNewest, &args);
            }
            FinishedUpdate::Discarded => {
                // The user turned updates off while the download ran. The
                // store was already written; remove it again, so that the
                // release list is used, and say nothing about an update.
                self.settings.content_credentials.last_update_error = None;
                self.remove_downloaded_lists();
            }
            FinishedUpdate::Failed(problem) => {
                // The list that was used before stays; the settings say what
                // the problem is.
                self.settings.content_credentials.last_update_error = Some(problem);
            }
        }
        self.refresh_credentials_list_date();
        self.save_settings();
    }

    /// Removes the downloaded lists, so that the release list is used again.
    /// Shows the problem if the removal fails.
    fn remove_downloaded_lists(&mut self) {
        let Some(dir) = config_dir() else {
            return;
        };
        if let Err(error) = remove_stored_trust_lists(&dir) {
            let reason = error.to_string();
            let args = MessageArgs::new().with("error", reason.as_str());
            self.show_message(MessageId::ContentCredentialsRemoveFailed, &args);
        }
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

/// What to do with a finished update of the trust lists.
enum FinishedUpdate {
    /// Keep the downloaded lists and say their date.
    Kept(String),
    /// Say that the list in use is already the newest, with its date.
    NotNewer(String),
    /// Remove the downloaded lists again: updates were turned off while the
    /// download ran, and the store was already written.
    Discarded,
    /// Say the problem; the list from before stays.
    Failed(String),
}

/// The decision for a finished update. Updates that finish after the user
/// turned them off are discarded, so that the release list is used again.
fn finished_update(
    updates_enabled: bool,
    result: &Result<TrustListUpdate, TaskError>,
) -> FinishedUpdate {
    match result {
        Ok(TrustListUpdate::Updated(lists)) if updates_enabled => {
            FinishedUpdate::Kept(lists.issue_date.clone())
        }
        Ok(TrustListUpdate::Updated(_)) => FinishedUpdate::Discarded,
        Ok(TrustListUpdate::NotNewer(lists)) => FinishedUpdate::NotNewer(lists.issue_date.clone()),
        Err(error) => FinishedUpdate::Failed(error.to_string()),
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

    #[test]
    fn an_update_that_finishes_after_turning_updates_off_is_discarded() {
        let updated = |date: &str| {
            Ok(TrustListUpdate::Updated(lumenark_services::TrustLists {
                signers_pem: String::new(),
                time_stamps_pem: String::new(),
                issue_date: date.to_string(),
            }))
        };
        // Updates on: the downloaded lists are kept and their date is said.
        assert!(matches!(
            finished_update(true, &updated("2027-06-01")),
            FinishedUpdate::Kept(date) if date == "2027-06-01"
        ));
        // Turned off while the download ran: the store is removed again, so
        // that the release list is used.
        assert!(matches!(
            finished_update(false, &updated("2027-06-01")),
            FinishedUpdate::Discarded
        ));
        // A list that is not newer changes nothing, either way.
        let not_newer = Ok(TrustListUpdate::NotNewer(lumenark_services::TrustLists {
            signers_pem: String::new(),
            time_stamps_pem: String::new(),
            issue_date: "2026-12-21".to_string(),
        }));
        assert!(matches!(
            finished_update(false, &not_newer),
            FinishedUpdate::NotNewer(date) if date == "2026-12-21"
        ));
        // A failed update says the problem.
        let failed: Result<TrustListUpdate, TaskError> = Err("no connection".into());
        assert!(matches!(
            finished_update(true, &failed),
            FinishedUpdate::Failed(problem) if problem == "no connection"
        ));
    }
}
