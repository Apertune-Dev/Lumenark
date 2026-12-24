//! Used instead of `tether.rs` on Windows, where there is no official libgphoto2 (ADR-030).
//! Watching a folder works there.

use eframe::egui;
use serde::{Deserialize, Serialize};

use crate::app::LumenarkApp;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TetherSettings {}

#[derive(Default)]
pub(crate) struct Tether;

impl Tether {
    pub fn is_running(&self) -> bool {
        false
    }

    pub fn is_live(&self) -> bool {
        false
    }

    pub fn end(&mut self) {}
}

impl LumenarkApp {
    pub(crate) fn ui_tether_button(&mut self, _ui: &mut egui::Ui) {}

    pub(crate) fn ui_tether_dialogs(&mut self, _ctx: &egui::Context) {}

    pub(crate) fn ui_tether_panel(&mut self, _ui: &mut egui::Ui) {}

    pub(crate) fn ui_live_view(&mut self, _ui: &mut egui::Ui) {}

    pub(crate) fn handle_tethering(&mut self, _ctx: &egui::Context) {}

    pub(crate) fn handle_capture_shortcut(&mut self, _ctx: &egui::Context) {}
}
