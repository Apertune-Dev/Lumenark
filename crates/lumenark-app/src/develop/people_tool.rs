//! Selects parts of people, such as hair, skin, and eyes, for the area of a layer.

use std::sync::Arc;

use eframe::egui::{self, Color32, ColorImage, Stroke, StrokeKind, TextureHandle, vec2};
use lumenark_core::{ImageId, LayerId, MaskShape, PersonPart};
use lumenark_services::{FoundPeople, Retouch, set_mask_component_shape};

use crate::app::{LumenarkApp, Module};
use crate::develop::mask_tools::CanvasTool;
use crate::develop::tabs::DevelopTab;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::tasks::{TaskError, TaskResult};

/// Side of the pictures of faces, in points.
const PORTRAIT: f32 = 40.0;

/// Groups of parts for the menus. The display names and hints come from the
/// catalog through `part_key`; `part_stored_name` keeps the raw functional
/// names that stored layer names use.
const PARTS: [&[PersonPart]; 4] = [
    &[
        PersonPart::Person,
        PersonPart::Head,
        PersonPart::Hair,
        PersonPart::Clothes,
    ],
    &[PersonPart::FaceSkin, PersonPart::BodySkin],
    &[
        PersonPart::Eyes,
        PersonPart::Irises,
        PersonPart::Eyebrows,
        PersonPart::Lips,
        PersonPart::Teeth,
    ],
    &[
        PersonPart::UnderEyes,
        PersonPart::FaceHighlights,
        PersonPart::FaceShadows,
    ],
];

/// The raw functional name of a part, used for stored layer names through
/// [`parts_name`]. Never localized: stored values stay byte-identical.
fn part_stored_name(part: PersonPart) -> &'static str {
    match part {
        PersonPart::Person => "Whole person",
        PersonPart::Head => "Head",
        PersonPart::Hair => "Hair",
        PersonPart::Clothes => "Clothes",
        PersonPart::FaceSkin => "Face skin",
        PersonPart::BodySkin => "Body skin",
        PersonPart::Eyes => "Eyes",
        PersonPart::Irises => "Irises",
        PersonPart::Eyebrows => "Eyebrows",
        PersonPart::Lips => "Lips",
        PersonPart::Teeth => "Teeth",
        PersonPart::UnderEyes => "Below the eyes",
        PersonPart::FaceHighlights => "Face highlights",
        PersonPart::FaceShadows => "Face shadows",
    }
}

/// The display name and the hint of a part. Later parts have texts of their own, because languages
/// that do not know a key of a list show its last entry.
fn part_texts(localization: &Localizer, part: PersonPart) -> [String; 2] {
    let key = match part {
        PersonPart::Person => "person",
        PersonPart::Head => "head",
        PersonPart::Hair => "hair",
        PersonPart::Clothes => "clothes",
        PersonPart::FaceSkin => "face-skin",
        PersonPart::BodySkin => "body-skin",
        PersonPart::Eyes => "eyes",
        PersonPart::Irises => "irises",
        PersonPart::Eyebrows => "eyebrows",
        PersonPart::Lips => "lips",
        PersonPart::Teeth => "teeth",
        PersonPart::UnderEyes => {
            return [
                MessageId::DevelopPersonPartUnderEyes,
                MessageId::DevelopPersonPartUnderEyesHint,
            ]
            .map(|id| localization.text(id));
        }
        PersonPart::FaceHighlights => {
            return [
                MessageId::DevelopPersonPartFaceHighlights,
                MessageId::DevelopPersonPartFaceHighlightsHint,
            ]
            .map(|id| localization.text(id));
        }
        PersonPart::FaceShadows => {
            return [
                MessageId::DevelopPersonPartFaceShadows,
                MessageId::DevelopPersonPartFaceShadowsHint,
            ]
            .map(|id| localization.text(id));
        }
    };
    let args = MessageArgs::new().with("part", key);
    [
        MessageId::DevelopPersonPartName,
        MessageId::DevelopPersonPartHint,
    ]
    .map(|id| localization.format(id, &args))
}

/// The display name and the hint of a retouch, as for [`part_texts`]. The names of its layers are
/// stored and stay as they are; this is presentation only.
fn retouch_texts(localization: &Localizer, retouch: Retouch) -> [String; 2] {
    let key = match retouch {
        Retouch::SmoothSkin => "smooth-skin",
        Retouch::BrightenEyes => "brighten-eyes",
        Retouch::WhitenTeeth => "whiten-teeth",
        Retouch::RemoveDarkCircles => {
            return [
                MessageId::DevelopRetouchDarkCircles,
                MessageId::DevelopRetouchDarkCirclesHint,
            ]
            .map(|id| localization.text(id));
        }
        Retouch::Contour => {
            return [
                MessageId::DevelopRetouchContour,
                MessageId::DevelopRetouchContourHint,
            ]
            .map(|id| localization.text(id));
        }
    };
    let args = MessageArgs::new().with("retouch", key);
    [MessageId::DevelopRetouchName, MessageId::DevelopRetouchHint]
        .map(|id| localization.format(id, &args))
}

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

/// The name of a part, or of several ones. This is the raw functional name
/// that stored layer names use; it is never localized.
pub fn parts_name(parts: &[PersonPart]) -> &'static str {
    let [part] = parts else {
        return "People";
    };
    part_stored_name(*part)
}

/// The display name of a part, or of several ones, in the active catalog.
/// Presentation only: [`parts_name`] keeps the raw stored functional name.
pub(crate) fn parts_display_name(localization: &Localizer, parts: &[PersonPart]) -> String {
    let [part] = parts else {
        return localization.text(MessageId::DevelopPeopleName);
    };
    let [name, _] = part_texts(localization, *part);
    name
}

impl LumenarkApp {
    /// Let the user choose what to select, in a menu.
    pub(crate) fn ui_people_menu(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let mut chosen = None;
        for (index, parts) in PARTS.iter().enumerate() {
            if index > 0 {
                ui.separator();
            }
            for part in *parts {
                let [name, help] = part_texts(&localization, *part);
                if ui.button(name).on_hover_text(help).clicked() {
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
        let localization = self.localization.clone();
        ui.weak(localization.text(MessageId::DevelopPeopleRetouchLabel));
        let find = ui
            .button(localization.text(MessageId::DevelopPeopleRemoveBlemishes))
            .on_hover_text(localization.text(MessageId::DevelopPeopleRemoveBlemishesHint));
        let eyes = ui
            .button(localization.text(MessageId::DevelopPeopleRemoveRedEyes))
            .on_hover_text(localization.text(MessageId::DevelopPeopleRemoveRedEyesHint));
        let hairs = ui
            .button(localization.text(MessageId::DevelopPeopleRemoveStrayHairs))
            .on_hover_text(localization.text(MessageId::DevelopPeopleRemoveStrayHairsHint));
        let mut chosen = None;
        for retouch in Retouch::ALL {
            let [name, help] = retouch_texts(&localization, retouch);
            if ui.button(name).on_hover_text(help).clicked() {
                chosen = Some(retouch);
            }
        }
        if !find.clicked() && !eyes.clicked() && !hairs.clicked() && chosen.is_none() {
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
            } else if hairs.clicked() {
                self.find_stray_hairs(ui.ctx());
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
        self.show_message(
            MessageId::DevelopStatusLookingForPeople,
            &MessageArgs::new(),
        );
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
                self.show_task_error(MessageId::DevelopErrorNothingSelected, e.as_ref());
                return;
            }
        };
        let portraits = found.portraits().into_iter().enumerate();
        let portraits = portraits.map(|(number, portrait)| {
            let picture = ColorImage::from_rgb([portrait.side; 2], &portrait.pixels);
            // The texture identifier is a raw technical key and stays unchanged.
            ctx.load_texture(format!("person {number}"), picture, Default::default())
        });
        self.people.portraits = portraits.collect();
        self.people.found = Some((image, Arc::clone(&found)));
        // The user can correct the lens in the meantime.
        match (wish, self.known_people()) {
            (Some(wish), Some(found)) => self.apply_people(&found, wish),
            (Some(wish), None) => self.select_people(ctx, wish),
            (None, _) => {
                let count = self.people.portraits.len();
                let found_kind = match count {
                    0 => "none",
                    1 => "one",
                    _ => "many",
                };
                let args = MessageArgs::new()
                    .with("found-kind", found_kind)
                    .with("count", count);
                self.show_message(MessageId::DevelopStatusFacesFound, &args);
            }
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
            Ok(layers) => {
                let name = match retouch {
                    // Its layers have names of their own.
                    Retouch::Contour => retouch_texts(&self.localization, retouch)
                        .into_iter()
                        .next(),
                    _ => layers.first().map(|layer| layer.name.clone()),
                };
                self.add_new_layers(layers, &name.unwrap_or_default());
                self.open_tab(match retouch {
                    Retouch::SmoothSkin => DevelopTab::Detail,
                    Retouch::BrightenEyes
                    | Retouch::WhitenTeeth
                    | Retouch::RemoveDarkCircles
                    | Retouch::Contour => DevelopTab::Light,
                });
            }
            Err(e) => self.show_service_error(MessageId::DevelopErrorNothingChanged, &e),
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
                self.show_service_error(MessageId::DevelopErrorNothingSelected, &e);
                return;
            }
        };
        // The raw stored name stays verbatim in the status argument.
        let name = match &shape {
            MaskShape::People { parts, .. } => parts_name(parts),
            _ => return,
        };
        if let (Some(layer), Some(index)) = (wish.layer, wish.component) {
            self.edit_localized(MessageId::DevelopErrorMaskChange, |session| {
                set_mask_component_shape(session, layer, index, shape)
            });
            return;
        }
        if let Some(layer) = self.add_mask(wish.layer, shape) {
            if self.selection.primary() != Some(layer) {
                self.select_layers(vec![layer]);
            }
            self.open_tab(DevelopTab::Mask);
            if self.people.portraits.is_empty() {
                self.show_message(MessageId::DevelopStatusNoFaceFound, &MessageArgs::new());
            } else {
                let args = MessageArgs::new().with("name", name);
                self.show_message(MessageId::DevelopStatusPartsSelected, &args);
            }
        }
    }

    /// Render the settings of a mask with people.
    pub(crate) fn ui_people_mask(
        &mut self,
        ui: &mut egui::Ui,
        layer: LayerId,
        (parts, people): (&[PersonPart], &[[f32; 2]]),
    ) {
        let localization = self.localization.clone();
        let image = self.session.as_ref().map(|session| session.image_ref().id);
        let is_searching = image.is_some() && self.people.searched == image;
        let mut new_parts = parts.to_vec();
        let new_people = if is_searching {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(localization.text(MessageId::DevelopStatusLookingForPeople));
            });
            None
        } else if let Some(found) = self.known_people() {
            self.ui_portraits(ui, &found, people)
        } else {
            let button = ui.button(localization.text(MessageId::DevelopPeopleChoose));
            let help = localization.text(MessageId::DevelopPeopleChooseHint);
            if button.on_hover_text(help).clicked() {
                self.search_people(ui.ctx());
            }
            None
        };
        ui.add_enabled_ui(!is_searching, |ui| {
            for (group, choices) in PARTS.iter().enumerate() {
                ui.push_id(group, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui_parts(ui, &localization, choices, &mut new_parts)
                    });
                });
            }
        });
        ui.weak(localization.text(MessageId::DevelopLayersSkyNote));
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
        let localization = self.localization.clone();
        if self.people.portraits.len() < 2 {
            return None;
        }
        let faces: Vec<_> = found.portraits().iter().map(|face| face.center).collect();
        let mut chosen = found.chosen(people);
        let mut changed = None;
        if ui
            .selectable_label(
                chosen.is_empty(),
                localization.text(MessageId::DevelopPeopleEveryone),
            )
            .on_hover_text(localization.text(MessageId::DevelopPeopleEveryoneHint))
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
                    let args = MessageArgs::new().with("number", number + 1);
                    let name = localization.format(MessageId::DevelopPeoplePersonNumber, &args);
                    egui::WidgetInfo::selected(egui::Role::Button, true, is_chosen, name)
                });
                if is_chosen || button.hovered() {
                    let stroke = Stroke::new(2.0_f32, ui.visuals().selection.bg_fill);
                    ui.painter()
                        .rect_stroke(button.rect, 2.0, stroke, StrokeKind::Inside);
                }
                let help = localization.text(MessageId::DevelopPeoplePersonHint);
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
fn ui_parts(
    ui: &mut egui::Ui,
    localization: &Localizer,
    choices: &[PersonPart],
    parts: &mut Vec<PersonPart>,
) {
    for part in choices {
        let [name, help] = part_texts(localization, *part);
        let is_chosen = parts.contains(part);
        let button = egui::Button::selectable(is_chosen, name);
        let button = ui.add(button.wrap_mode(egui::TextWrapMode::Extend));
        if button.on_hover_text(help).clicked() {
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
    use crate::localization::StatusMessage;

    const ALL_PARTS: [PersonPart; 14] = [
        PersonPart::Person,
        PersonPart::Head,
        PersonPart::Hair,
        PersonPart::Clothes,
        PersonPart::FaceSkin,
        PersonPart::BodySkin,
        PersonPart::Eyes,
        PersonPart::Irises,
        PersonPart::Eyebrows,
        PersonPart::Lips,
        PersonPart::Teeth,
        PersonPart::UnderEyes,
        PersonPart::FaceHighlights,
        PersonPart::FaceShadows,
    ];

    #[test]
    fn test_names() {
        assert_eq!(parts_name(&[PersonPart::Hair]), "Hair");
        assert_eq!(parts_name(&[PersonPart::Hair, PersonPart::Lips]), "People");
    }

    #[test]
    fn part_display_matches_the_previous_literals() {
        let localization = Localizer::bootstrap();
        // Display names and hints are byte-identical to the previous literals.
        for (part, (name, hint)) in ALL_PARTS.into_iter().zip([
            ("Whole person", "With clothes and what they hold"),
            ("Head", "Hair, face, hats, and glasses, without the neck"),
            ("Hair", "Also beards, if they are long"),
            ("Clothes", "Everything they wear"),
            (
                "Face skin",
                "Without eyes, eyebrows, and the mouth, for example to smooth it",
            ),
            ("Body skin", "Neck, arms, hands, and legs"),
            ("Eyes", "Everything between the eyelids of both eyes"),
            ("Irises", "The colored part of both eyes, with the pupils"),
            ("Eyebrows", "Both eyebrows"),
            ("Lips", "Without the inside of the mouth"),
            ("Teeth", "The inside of an open mouth"),
            (
                "Below the eyes",
                "The skin where dark circles are, without the eyelids",
            ),
            (
                "Face highlights",
                "What stands out: forehead, cheekbones, nose, and chin",
            ),
            (
                "Face shadows",
                "What lies back: temples, hollows of the cheeks, sides of the nose, and jaw",
            ),
        ]) {
            assert_eq!(part_stored_name(part), name, "{part:?}");
            let texts = part_texts(&localization, part);
            assert_eq!(texts, [name, hint], "{part:?}");
            // The display name of a single part equals its stored raw name.
            assert_eq!(parts_display_name(&localization, &[part]), name, "{part:?}");
        }
        // Several parts keep the shared raw "People" name, displayed through
        // the catalog.
        assert_eq!(parts_name(&[PersonPart::Hair, PersonPart::Lips]), "People");
        assert_eq!(
            parts_display_name(&localization, &[PersonPart::Hair, PersonPart::Lips]),
            "People"
        );
    }

    #[test]
    fn retouch_texts_are_exact() {
        let localization = Localizer::bootstrap();
        let texts = [
            [
                "Smooth skin",
                "Add a layer that makes skin more even and keeps its pores. Change it in the Detail tab",
            ],
            [
                "Brighten eyes",
                "Add a layer that makes all eyes brighter and clearer",
            ],
            [
                "Whiten teeth",
                "Add a layer that makes teeth brighter and less yellow",
            ],
            [
                "Remove dark circles",
                "Add a layer that makes the skin below all eyes brighter and more even",
            ],
            [
                "Contour faces",
                "Add two layers, one with light and one with shadow, that make the shape of faces clearer. Nothing moves",
            ],
        ];
        for (retouch, texts) in Retouch::ALL.into_iter().zip(texts) {
            assert_eq!(retouch_texts(&localization, retouch), texts, "{retouch:?}");
        }
    }

    #[test]
    fn exact_english_for_the_people_texts() {
        let localization = Localizer::bootstrap();
        for (id, expected) in [
            (MessageId::DevelopPeopleName, "People"),
            (MessageId::DevelopPeopleRetouchLabel, "Retouch"),
            (MessageId::DevelopPeopleRemoveBlemishes, "Remove blemishes"),
            (
                MessageId::DevelopPeopleRemoveBlemishesHint,
                "Repair pimples and small spots on faces. Then you can change each repair",
            ),
            (MessageId::DevelopPeopleRemoveRedEyes, "Remove red eyes"),
            (
                MessageId::DevelopPeopleRemoveRedEyesHint,
                "Make pupils dark that are red from a flash",
            ),
            (
                MessageId::DevelopPeopleRemoveStrayHairs,
                "Remove stray hairs",
            ),
            (
                MessageId::DevelopPeopleRemoveStrayHairsHint,
                "Repair single hairs that stick out from the hair. Then you can change each repair",
            ),
            (MessageId::DevelopPeopleChoose, "Choose people…"),
            (
                MessageId::DevelopPeopleChooseHint,
                "Find the people in this photo again, to select only some of them",
            ),
            (MessageId::DevelopPeopleEveryone, "Everyone"),
            (
                MessageId::DevelopPeopleEveryoneHint,
                "Select these parts of all people",
            ),
            (
                MessageId::DevelopPeoplePersonHint,
                "Select only this person. Click on others to add them",
            ),
            (
                MessageId::DevelopStatusLookingForPeople,
                "Looking for people…",
            ),
            (
                MessageId::DevelopStatusNoFaceFound,
                "No face was found. Check whether the right things are selected",
            ),
        ] {
            assert_eq!(localization.text(id), expected, "{id:?}");
        }
        // Widget info: raw 1-based index as a named argument.
        let args = MessageArgs::new().with("number", 2_usize);
        assert_eq!(
            localization.format(MessageId::DevelopPeoplePersonNumber, &args),
            "Person 2"
        );
    }

    #[test]
    fn exact_english_for_the_people_statuses() {
        let localization = Localizer::bootstrap();
        let found = |kind: &str, count: usize| {
            let args = MessageArgs::new()
                .with("found-kind", kind)
                .with("count", count);
            localization.format(MessageId::DevelopStatusFacesFound, &args)
        };
        assert_eq!(found("none", 0), "No faces found");
        assert_eq!(found("one", 1), "One face found");
        assert_eq!(found("many", 3), "3 faces found");
        // The raw stored parts name stays verbatim in its argument.
        let args = MessageArgs::new().with("name", "Hair");
        assert_eq!(
            localization.format(MessageId::DevelopStatusPartsSelected, &args),
            "Selected: Hair. Choose more parts on the right"
        );
    }

    #[test]
    fn the_people_status_keeps_its_source_and_raw_arguments() {
        let localization = Localizer::bootstrap();
        let args = MessageArgs::new()
            .with("found-kind", "many")
            .with("count", 3_usize);
        let mut status = StatusMessage::localized(
            &localization,
            MessageId::DevelopStatusFacesFound,
            &args,
            false,
        );
        assert_eq!(status.text(), "3 faces found");
        status.reload(&localization);
        assert_eq!(status.text(), "3 faces found");
    }
}
