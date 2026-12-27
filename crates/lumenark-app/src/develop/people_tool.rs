//! Selects parts of people, such as hair, skin, and eyes, for the area of a layer.

use std::sync::Arc;

use eframe::egui::{self, Color32, ColorImage, Stroke, StrokeKind, TextureHandle, vec2};
use lumenark_core::{ImageId, LayerId, MaskShape, PersonPart};
use lumenark_services::{FoundPeople, Retouch, set_mask_component_shape};

use crate::app::{LumenarkApp, Module};
use crate::develop::mask_tools::CanvasTool;
use crate::develop::tabs::DevelopTab;
use crate::tasks::{TaskError, TaskResult};

/// Side of the pictures of faces, in points.
const PORTRAIT: f32 = 40.0;

/// Groups of parts with their names and what they include.
const PARTS: [&[(PersonPart, &str, &str)]; 3] = [
    &[
        (
            PersonPart::Person,
            "Whole person",
            "With clothes and what they hold",
        ),
        (
            PersonPart::Head,
            "Head",
            "Hair, face, hats, and glasses, without the neck",
        ),
        (PersonPart::Hair, "Hair", "Also beards, if they are long"),
        (PersonPart::Clothes, "Clothes", "Everything they wear"),
    ],
    &[
        (
            PersonPart::FaceSkin,
            "Face skin",
            "Without eyes, eyebrows, and the mouth, for example to smooth it",
        ),
        (
            PersonPart::BodySkin,
            "Body skin",
            "Neck, arms, hands, and legs",
        ),
    ],
    &[
        (
            PersonPart::Eyes,
            "Eyes",
            "Everything between the eyelids of both eyes",
        ),
        (
            PersonPart::Irises,
            "Irises",
            "The colored part of both eyes, with the pupils",
        ),
        (PersonPart::Eyebrows, "Eyebrows", "Both eyebrows"),
        (PersonPart::Lips, "Lips", "Without the inside of the mouth"),
        (PersonPart::Teeth, "Teeth", "The inside of an open mouth"),
    ],
];

/// What the user wants, once the people in the photo are known.
#[derive(Debug, Clone)]
enum Wish {
    Mask(MaskWish),
    /// A new layer.
    Retouch(Retouch),
}

#[derive(Debug, Clone)]
struct MaskWish {
    /// `None` creates a layer.
    layer: Option<LayerId>,
    /// `None` adds another component to the mask.
    component: Option<usize>,
    parts: Vec<PersonPart>,
    people: Vec<[f32; 2]>,
}

/// What is known about the people in the open photo.
#[derive(Default)]
pub struct PeopleTool {
    found: Option<(ImageId, Arc<FoundPeople>)>,
    /// One for each face.
    portraits: Vec<TextureHandle>,
    searched: Option<ImageId>,
    wish: Option<Wish>,
}

/// The name of a part, or of several ones.
pub fn parts_name(parts: &[PersonPart]) -> &'static str {
    let [part] = parts else {
        return "People";
    };
    let mut known = PARTS.iter().copied().flatten();
    let found = known.find(|(known, ..)| known == part);
    found.map_or("People", |(_, name, _)| name)
}

impl LumenarkApp {
    /// Let the user choose what to select, in a menu.
    pub(crate) fn ui_people_menu(&mut self, ui: &mut egui::Ui) {
        let mut chosen = None;
        for (index, parts) in PARTS.iter().enumerate() {
            if index > 0 {
                ui.separator();
            }
            for (part, name, help) in *parts {
                if ui.button(*name).on_hover_text(*help).clicked() {
                    chosen = Some(*part);
                }
            }
        }
        if let Some(part) = chosen {
            if self.module != Module::Develop {
                self.set_module(Module::Develop);
            }
            self.show_before = false;
            self.camera_jpeg.close();
            let wish = MaskWish {
                layer: self.selection.primary(),
                component: None,
                parts: vec![part],
                people: Vec::new(),
            };
            self.select_people(ui.ctx(), Wish::Mask(wish));
            ui.close();
        }
    }

    /// Let the user improve portraits with one click, in a menu.
    pub(crate) fn ui_retouch_menu(&mut self, ui: &mut egui::Ui) {
        ui.weak("Retouch");
        let find = ui.button("Remove blemishes").on_hover_text(
            "Repair pimples and small spots on faces. Then you can change each repair",
        );
        let eyes = ui
            .button("Remove red eyes")
            .on_hover_text("Make pupils dark that are red from a flash");
        let mut chosen = None;
        for retouch in Retouch::ALL {
            let help = match retouch {
                Retouch::SmoothSkin => {
                    "Add a layer that makes skin more even and keeps its pores. Change it in the \
                     Detail tab"
                }
                Retouch::BrightenEyes => "Add a layer that makes all eyes brighter and clearer",
                Retouch::WhitenTeeth => "Add a layer that makes teeth brighter and less yellow",
            };
            if ui.button(retouch.name()).on_hover_text(help).clicked() {
                chosen = Some(retouch);
            }
        }
        if !find.clicked() && !eyes.clicked() && chosen.is_none() {
            return;
        }
        if self.module != Module::Develop {
            self.set_module(Module::Develop);
        }
        self.show_before = false;
        self.camera_jpeg.close();
        if let Some(retouch) = chosen {
            self.select_people(ui.ctx(), Wish::Retouch(retouch));
        } else {
            self.choose_tool(CanvasTool::Repair);
            if eyes.clicked() {
                self.find_red_eyes(ui.ctx());
            } else {
                self.find_blemishes(ui.ctx());
            }
        }
        ui.close();
    }

    /// The people in the open photo, if they are known and nothing changed.
    fn known_people(&self) -> Option<Arc<FoundPeople>> {
        let session = self.session.as_ref()?;
        let (image, found) = self.people.found.as_ref()?;
        let is_current = *image == session.image_ref().id && session.is_current(found);
        is_current.then(|| Arc::clone(found))
    }

    fn select_people(&mut self, ctx: &egui::Context, wish: Wish) {
        if let Some(found) = self.known_people() {
            self.apply_people(&found, wish);
        } else {
            self.people.wish = Some(wish);
            self.search_people(ctx);
        }
    }

    fn search_people(&mut self, ctx: &egui::Context) {
        let Some(session) = &self.session else { return };
        let image = session.image_ref().id;
        if self.people.searched == Some(image) {
            return;
        }
        self.people.searched = Some(image);
        let search = session.people_search();
        self.show_status("Looking for people…");
        self.tasks.run(
            ctx,
            move || search.run().map(Arc::new),
            move |result| TaskResult::People { image, result },
        );
    }

    pub(crate) fn finish_people(
        &mut self,
        ctx: &egui::Context,
        image: ImageId,
        result: Result<Arc<FoundPeople>, TaskError>,
    ) {
        if self.people.searched == Some(image) {
            self.people.searched = None;
        }
        let session = self.session.as_ref();
        if session.is_none_or(|session| session.image_ref().id != image) {
            return;
        }
        let wish = self.people.wish.take();
        let found = match result {
            Ok(found) => found,
            Err(e) => {
                self.show_error("Nothing selected", e.as_ref());
                return;
            }
        };
        let portraits = found.portraits().into_iter().enumerate();
        let portraits = portraits.map(|(number, portrait)| {
            let picture = ColorImage::from_rgb([portrait.side; 2], &portrait.pixels);
            ctx.load_texture(format!("person {number}"), picture, Default::default())
        });
        self.people.portraits = portraits.collect();
        self.people.found = Some((image, Arc::clone(&found)));
        // The user can correct the lens in the meantime.
        match (wish, self.known_people()) {
            (Some(wish), Some(found)) => self.apply_people(&found, wish),
            (Some(wish), None) => self.select_people(ctx, wish),
            (None, _) => self.show_status(match self.people.portraits.len() {
                0 => "No faces found".to_string(),
                1 => "One face found".to_string(),
                count => format!("{count} faces found"),
            }),
        }
    }

    fn apply_people(&mut self, found: &FoundPeople, wish: Wish) {
        match wish {
            Wish::Mask(wish) => self.mask_people(found, wish),
            Wish::Retouch(retouch) => self.retouch_people(found, retouch),
        }
    }

    fn retouch_people(&mut self, found: &FoundPeople, retouch: Retouch) {
        let Some(session) = &self.session else { return };
        match found.retouch(retouch, session.photo_size()[0]) {
            Ok(layer) => {
                self.add_new_layer(layer);
                self.settings.develop_tab = match retouch {
                    Retouch::SmoothSkin => DevelopTab::Detail,
                    Retouch::BrightenEyes | Retouch::WhitenTeeth => DevelopTab::Light,
                };
            }
            Err(e) => self.show_error("Nothing changed", &e),
        }
    }

    fn mask_people(&mut self, found: &FoundPeople, wish: MaskWish) {
        let Some(session) = &self.session else { return };
        let is_gone = |id| session.graph().layer(id).is_none();
        if wish.layer.is_some_and(is_gone) {
            return;
        }
        let shape = match found.mask(wish.parts, wish.people) {
            Ok(shape) => shape,
            Err(e) => {
                self.show_error("Nothing selected", &e);
                return;
            }
        };
        let name = match &shape {
            MaskShape::People { parts, .. } => parts_name(parts),
            _ => return,
        };
        if let (Some(layer), Some(index)) = (wish.layer, wish.component) {
            self.edit("Failed to change mask", |session| {
                set_mask_component_shape(session, layer, index, shape)
            });
            return;
        }
        if let Some(layer) = self.add_mask(wish.layer, shape) {
            if self.selection.primary() != Some(layer) {
                self.select_layers(vec![layer]);
            }
            self.settings.develop_tab = DevelopTab::Mask;
            self.show_status(if self.people.portraits.is_empty() {
                "No face was found. Check whether the right things are selected".to_string()
            } else {
                format!("Selected: {name}. Choose more parts on the right")
            });
        }
    }

    /// Render the settings of a mask with people.
    pub(crate) fn ui_people_mask(
        &mut self,
        ui: &mut egui::Ui,
        layer: LayerId,
        (parts, people): (&[PersonPart], &[[f32; 2]]),
    ) {
        let image = self.session.as_ref().map(|session| session.image_ref().id);
        let is_searching = image.is_some() && self.people.searched == image;
        let mut new_parts = parts.to_vec();
        let new_people = if is_searching {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Looking for people…");
            });
            None
        } else if let Some(found) = self.known_people() {
            self.ui_portraits(ui, &found, people)
        } else {
            let button = ui.button("Choose people…");
            let help = "Find the people in this photo again, to select only some of them";
            if button.on_hover_text(help).clicked() {
                self.search_people(ui.ctx());
            }
            None
        };
        ui.add_enabled_ui(!is_searching, |ui| {
            for (group, choices) in PARTS.iter().enumerate() {
                ui.push_id(group, |ui| {
                    ui.horizontal_wrapped(|ui| ui_parts(ui, choices, &mut new_parts));
                });
            }
        });
        ui.weak("If something is missing or too much, add a brush.");
        if new_parts != parts || new_people.is_some() {
            let wish = MaskWish {
                layer: Some(layer),
                component: Some(self.mask_tools.component),
                parts: new_parts,
                people: new_people.unwrap_or_else(|| people.to_vec()),
            };
            self.select_people(ui.ctx(), Wish::Mask(wish));
        }
    }

    /// Let the user choose people by their faces. Returns the new choice.
    fn ui_portraits(
        &self,
        ui: &mut egui::Ui,
        found: &FoundPeople,
        people: &[[f32; 2]],
    ) -> Option<Vec<[f32; 2]>> {
        if self.people.portraits.len() < 2 {
            return None;
        }
        let faces: Vec<_> = found.portraits().iter().map(|face| face.center).collect();
        let mut chosen = found.chosen(people);
        let mut changed = None;
        if ui
            .selectable_label(chosen.is_empty(), "Everyone")
            .on_hover_text("Select these parts of all people")
            .clicked()
        {
            changed = Some(Vec::new());
        }
        ui.horizontal_wrapped(|ui| {
            for (number, portrait) in self.people.portraits.iter().enumerate() {
                let is_chosen = chosen.contains(&number);
                let picture =
                    egui::Image::new(portrait).fit_to_exact_size(vec2(PORTRAIT, PORTRAIT));
                let tint = if is_chosen || chosen.is_empty() {
                    Color32::WHITE
                } else {
                    Color32::from_gray(110)
                };
                let button = ui.add(picture.tint(tint).sense(egui::Sense::click()));
                button.widget_info(|| {
                    let name = format!("Person {}", number + 1);
                    egui::WidgetInfo::selected(egui::Role::Button, true, is_chosen, name)
                });
                if is_chosen || button.hovered() {
                    let stroke = Stroke::new(2.0_f32, ui.visuals().selection.bg_fill);
                    ui.painter()
                        .rect_stroke(button.rect, 2.0, stroke, StrokeKind::Inside);
                }
                let help = "Select only this person. Click on others to add them";
                if button.on_hover_text(help).clicked() {
                    if is_chosen {
                        chosen.retain(|other| *other != number);
                    } else {
                        chosen.push(number);
                    }
                    chosen.sort_unstable();
                    changed = Some(
                        chosen
                            .iter()
                            .filter_map(|i| faces.get(*i).copied())
                            .collect(),
                    );
                }
            }
        });
        changed
    }
}

/// Switches for some parts. The last one stays on, because nothing would be left.
fn ui_parts(ui: &mut egui::Ui, choices: &[(PersonPart, &str, &str)], parts: &mut Vec<PersonPart>) {
    for (part, name, help) in choices {
        let is_chosen = parts.contains(part);
        let button = egui::Button::selectable(is_chosen, *name);
        let button = ui.add(button.wrap_mode(egui::TextWrapMode::Extend));
        if button.on_hover_text(*help).clicked() {
            if !is_chosen {
                parts.push(*part);
            } else if parts.len() > 1 {
                parts.retain(|other| other != part);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_names() {
        assert_eq!(parts_name(&[PersonPart::Hair]), "Hair");
        assert_eq!(parts_name(&[PersonPart::Hair, PersonPart::Lips]), "People");
    }
}
