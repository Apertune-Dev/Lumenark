//! Dodging and burning: a brush that makes parts of the photo lighter or darker, little by little.
//!
//! It paints on layers of its own (ADR-061), which are created with the first stroke.

use eframe::egui;
use lumenark_services::{DodgeBurn, LightChange, Tones};

use crate::app::{LumenarkApp, Module};
use crate::develop::mask_tools::CanvasTool;
use crate::develop::tabs::DevelopTab;

impl LumenarkApp {
    /// Start to dodge or burn, with the layer for it if there is one already.
    pub(crate) fn start_dodge_burn(&mut self, kind: DodgeBurn) {
        let Some(session) = &self.session else { return };
        let layer = kind.find(session.graph());
        if self.module != Module::Develop {
            self.set_module(Module::Develop);
        }
        self.show_before = false;
        self.camera_jpeg.close();
        self.select_layers(layer.into_iter().collect());
        self.mask_tools.set_dodge_burn(Some(kind));
        self.mask_tools.erase = false;
        self.mask_tools.tool = CanvasTool::Brush;
        self.settings.develop_tab = DevelopTab::Mask;
    }

    /// The button starts and ends it.
    pub(crate) fn toggle_dodge_burn(&mut self) {
        if self.is_dodging() {
            self.choose_tool(CanvasTool::None);
        } else {
            self.start_dodge_burn(self.mask_tools.last_dodge_burn);
        }
    }

    /// The shortcut starts it, and then switches between lighter and darker.
    pub(crate) fn switch_dodge_burn(&mut self) {
        let mut kind = self.mask_tools.last_dodge_burn;
        if self.is_dodging() {
            kind.change = kind.change.other();
        }
        self.start_dodge_burn(kind);
    }

    pub(crate) fn is_dodging(&self) -> bool {
        self.mask_tools.tool == CanvasTool::Brush && self.mask_tools.dodge_burn().is_some()
    }

    /// Get the layer ready before the first stroke. Returns whether dodging or burning is what
    /// the brush does.
    pub(super) fn prepare_dodge_burn(&mut self, ui: &egui::Ui, area: egui::Rect) -> bool {
        let Some(session) = &self.session else {
            return false;
        };
        let layer = self.selection.primary();
        let selected = layer.and_then(|id| DodgeBurn::of(session.graph().layer(id)?));
        if self.mask_tools.dodge_burn().is_none() {
            // The user chose the brush for a layer that has this paint.
            if selected.is_none() || self.mask_tools.component != 0 {
                return false;
            }
            self.mask_tools.set_dodge_burn(selected);
        }
        let Some(kind) = self.mask_tools.dodge_burn() else {
            return false;
        };
        if selected == Some(kind) && self.mask_tools.component == 0 {
            return true;
        }
        // Otherwise, the photo below would be dragged.
        let id = ui.scope_id().with("first stroke");
        let response = ui.interact(area, id, egui::Sense::click_and_drag());
        if response.contains_pointer() && ui.input(|i| i.pointer.primary_pressed()) {
            let erase = self.mask_tools.erase;
            let existing = kind.find(session.graph());
            match existing {
                Some(layer) => self.select_layers(vec![layer]),
                None => {
                    self.add_new_layer(kind.layer());
                }
            }
            self.mask_tools.set_dodge_burn(Some(kind));
            self.mask_tools.tool = CanvasTool::Brush;
            self.mask_tools.erase = erase;
            self.mask_tools.start_painting(ui.ctx().viewport_id());
        }
        true
    }

    /// Let the user choose what to paint.
    pub(crate) fn ui_dodge_burn(&mut self, ui: &mut egui::Ui) {
        let Some(kind) = self.mask_tools.dodge_burn() else {
            return;
        };
        let mut chosen = kind;
        ui.strong("Dodge and burn");
        ui.horizontal(|ui| {
            for change in LightChange::ALL {
                let help = match change {
                    LightChange::Dodge => "Make parts of the photo lighter",
                    LightChange::Burn => "Make parts of the photo darker",
                };
                ui.selectable_value(&mut chosen.change, change, change.name())
                    .on_hover_text(help);
            }
        });
        ui.horizontal(|ui| {
            ui.label("Change");
            egui::ComboBox::from_id_salt("dodge and burn tones")
                .selected_text(chosen.tones.name())
                .show_ui(ui, |ui| {
                    for tones in Tones::ALL {
                        ui.selectable_value(&mut chosen.tones, tones, tones.name());
                    }
                })
                .response
                .on_hover_text("Which parts react, by their brightness in the unedited photo");
        });
        ui.weak("Paint over a place again to make it stronger. Alt removes some of it.");
        if self.is_dodging() {
            self.ui_brush_settings(ui);
        }
        ui.separator();
        if chosen != kind {
            self.start_dodge_burn(chosen);
        }
    }
}
