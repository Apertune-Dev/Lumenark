//! Finding dust and blemishes of skin, and using the repairs of a photo in others.

use eframe::egui;
use lumenark_core::ImageId;
use lumenark_services::{
    CopiedRepairs, FoundRepairs, RepairCopyJob, RepairCopyReport, RepairSearch, add_found_repairs,
    finish_repair_copy,
};

use crate::app::LumenarkApp;
use crate::develop::adjustments_panel::slider;
use crate::library::view::photo_count;
use crate::tasks::{TaskError, TaskResult};

const DEFAULT_SENSITIVITY: f32 = 50.0;

/// What the user copied, and how to look for dust.
pub struct RepairSharing {
    copied: Option<CopiedRepairs>,
    /// In percent.
    sensitivity: f32,
    /// For blemishes of skin, in percent.
    blemish_sensitivity: f32,
    /// Whether a search in the open photo is running.
    is_searching: bool,
    /// Whether it looks for blemishes.
    is_on_skin: bool,
}

impl Default for RepairSharing {
    fn default() -> Self {
        Self {
            copied: None,
            sensitivity: DEFAULT_SENSITIVITY,
            blemish_sensitivity: DEFAULT_SENSITIVITY,
            is_searching: false,
            is_on_skin: false,
        }
    }
}

impl RepairSharing {
    /// Whether there is something to paste.
    pub fn has_copied(&self) -> bool {
        self.copied.is_some()
    }
}

fn repair_count(count: usize) -> String {
    format!("{count} repair{}", if count == 1 { "" } else { "s" })
}

impl LumenarkApp {
    /// Render the controls to find dust.
    pub(crate) fn ui_dust(&mut self, ui: &mut egui::Ui) {
        ui.strong("Dust");
        ui.add_space(4.0);
        let sharing = &mut self.repair_sharing;
        slider(
            ui,
            "Sensitivity",
            &mut sharing.sensitivity,
            (0.0..=100.0, DEFAULT_SENSITIVITY),
            1.0,
            |value| format!("{value:.0}"),
        );
        let (is_searching, is_on_skin) = (sharing.is_searching, sharing.is_on_skin);
        ui.horizontal(|ui| {
            let button = ui
                .add_enabled(!is_searching, egui::Button::new("Find dust"))
                .on_hover_text("Repair small dark spots on smooth areas, for example in the sky");
            if button.clicked() {
                self.find_dust(ui.ctx());
            }
            if is_searching && !is_on_skin {
                ui.spinner();
            }
        });
    }

    /// Render the controls to find blemishes of skin.
    fn ui_blemishes(&mut self, ui: &mut egui::Ui) {
        ui.strong("Skin");
        ui.add_space(4.0);
        let sharing = &mut self.repair_sharing;
        slider(
            ui,
            "Sensitivity",
            &mut sharing.blemish_sensitivity,
            (0.0..=100.0, DEFAULT_SENSITIVITY),
            1.0,
            |value| format!("{value:.0}"),
        );
        let (is_searching, is_on_skin) = (sharing.is_searching, sharing.is_on_skin);
        ui.horizontal(|ui| {
            let button = ui.add_enabled(!is_searching, egui::Button::new("Find blemishes"));
            let help = "Repair pimples and small spots on faces. Dark moles stay. Click on a \
                        circle to change or delete a repair";
            if button.on_hover_text(help).clicked() {
                self.find_blemishes(ui.ctx());
            }
            if is_searching && is_on_skin {
                ui.spinner();
            }
        });
    }

    /// Render the controls below the settings of the repair tool.
    pub(crate) fn ui_repair_search(&mut self, ui: &mut egui::Ui) {
        self.ui_dust(ui);
        ui.add_space(8.0);
        ui.push_id("blemishes", |ui| self.ui_blemishes(ui));
        ui.add_space(8.0);
        ui.strong("All repairs");
        ui.add_space(4.0);
        let has_repairs = self
            .session
            .as_ref()
            .is_some_and(|session| !session.graph().repairs.is_empty());
        ui.horizontal(|ui| {
            let copy = ui
                .add_enabled(has_repairs, egui::Button::new("Copy"))
                .on_hover_text(
                    "For other photos with the same dust. To paste into several photos, select \
                     them in the Library and right-click one of them",
                );
            if copy.clicked() {
                self.copy_repairs();
            }
            let can_paste = self.repair_sharing.has_copied() && !self.repair_sharing.is_searching;
            let paste = ui
                .add_enabled(can_paste, egui::Button::new("Paste"))
                .on_hover_text("Repair the same places of the camera sensor in this photo");
            if paste.clicked() {
                self.paste_repairs(ui.ctx());
            }
        });
    }

    fn find_dust(&mut self, ctx: &egui::Context) {
        let Some(session) = &self.session else { return };
        let search = session.dust_search(self.repair_sharing.sensitivity / 100.0);
        self.show_status("Looking for dust…");
        self.search_repairs(ctx, search);
    }

    /// Repair blemishes on faces, and show the repairs.
    pub(crate) fn find_blemishes(&mut self, ctx: &egui::Context) {
        let sharing = &self.repair_sharing;
        let Some(session) = self.session.as_ref().filter(|_| !sharing.is_searching) else {
            return;
        };
        let search = session.blemish_search(sharing.blemish_sensitivity / 100.0);
        self.show_status("Looking for blemishes…");
        self.search_repairs(ctx, search);
        self.repair_sharing.is_on_skin = true;
    }

    fn copy_repairs(&mut self) {
        let Some(copied) = self.session.as_ref().and_then(CopiedRepairs::from_session) else {
            return;
        };
        self.show_status(format!("Copied {}", repair_count(copied.count())));
        self.repair_sharing.copied = Some(copied);
        self.library.can_paste_repairs = true;
    }

    fn paste_repairs(&mut self, ctx: &egui::Context) {
        let copied = self.repair_sharing.copied.as_ref();
        let Some((session, copied)) = self.session.as_ref().zip(copied) else {
            return;
        };
        let search = session.copied_repair_search(copied);
        self.show_status("Pasting repairs…");
        self.search_repairs(ctx, search);
    }

    /// Search in the open photo on another thread.
    fn search_repairs(&mut self, ctx: &egui::Context, search: RepairSearch) {
        let Some(session) = &self.session else { return };
        let id = session.image_ref().id;
        self.repair_sharing.is_searching = true;
        self.repair_sharing.is_on_skin = false;
        self.tasks.run(
            ctx,
            move || search.run(),
            move |result| TaskResult::Repairs { id, result },
        );
    }

    /// Use the repairs that were found, unless the user opened another photo.
    pub(crate) fn finish_repair_search(
        &mut self,
        id: ImageId,
        result: Result<FoundRepairs, TaskError>,
    ) {
        self.repair_sharing.is_searching = false;
        let is_open = |session: &lumenark_services::ImageSession| session.image_ref().id == id;
        let Some(session) = self.session.as_mut().filter(|session| is_open(session)) else {
            return;
        };
        let found = match result {
            Ok(found) => found,
            Err(e) => return self.show_error("Failed to find repairs", e.as_ref()),
        };
        let without_source = found.without_source;
        // Changes until now are a step of their own.
        session.finish_step();
        let count = add_found_repairs(session, found);
        if count > 0 {
            self.mark_edits_dirty();
            self.repair_tool.select(None);
        }
        let mut message = match count {
            0 => "Nothing new to repair".to_string(),
            _ => format!("Added {}", repair_count(count)),
        };
        if without_source > 0 {
            message += &format!(". {without_source} did not fit into this photo");
        }
        self.show_status(message);
    }

    /// Use the copied repairs for photos of the library, on another thread.
    pub(crate) fn paste_repairs_to(&mut self, ctx: &egui::Context, ids: &[ImageId]) {
        let copied = self.repair_sharing.copied.clone();
        let Some((catalog, copied)) = self.catalog.as_ref().zip(copied) else {
            return;
        };
        match RepairCopyJob::new(catalog, copied, ids) {
            Ok(job) => {
                self.show_status(format!("Repairing {}…", photo_count(ids.len())));
                self.tasks
                    .run(ctx, move || Ok(job.run()), TaskResult::RepairsCopied);
            }
            Err(e) => self.show_error("Failed to paste repairs", &e),
        }
    }

    /// Save the repairs for all photos.
    pub(crate) fn finish_repair_copies(&mut self, result: Result<RepairCopyReport, TaskError>) {
        let report = match result {
            Ok(report) => report,
            Err(e) => return self.show_error("Failed to paste repairs", e.as_ref()),
        };
        let mut failed = report.failed;
        let mut without_source = 0;
        let mut changed = 0;
        for copy in report.copies {
            let id = copy.id;
            without_source += copy.found.without_source;
            let open = self.session.as_mut().filter(|s| s.image_ref().id == id);
            if let Some(session) = open {
                session.finish_step();
                if add_found_repairs(session, copy.found) > 0 {
                    self.mark_edits_dirty();
                    changed += 1;
                }
                continue;
            }
            let Some(catalog) = &self.catalog else { return };
            match finish_repair_copy(catalog, copy) {
                Ok(0) => {}
                Ok(_) => {
                    self.library.thumbnails.invalidate(id);
                    changed += 1;
                }
                Err(e) => {
                    // For example because the photo was removed meanwhile.
                    tracing::warn!(error = %e, "Cannot save copied repairs");
                    failed += 1;
                }
            }
        }
        let mut message = format!("Repaired {}", photo_count(changed));
        if without_source > 0 {
            message += &format!(". {} did not fit", repair_count(without_source));
        }
        if failed > 0 {
            message += &format!(". {} failed", photo_count(failed));
        }
        self.show_status(message);
    }
}
