//! Choosing the area that a layer changes: gradients, subjects, the sky, and the brush.

use eframe::egui::{self, Align2, Color32, FontId, Rect, Stroke, StrokeKind, vec2};
use lumenark_core::{
    Adjustments, ImageId, Layer, LayerId, Mask, MaskCombine, MaskComponent, MaskShape,
};
use lumenark_services::{LightChange, add_layer, add_mask_component, set_mask_component_shape};

use crate::app::{LumenarkApp, Module};
use crate::develop::hue_wheel::HueRange;
use crate::develop::layers_panel::{shape_name, slider_localized};
use crate::develop::mask_tools::{BrushKind, CanvasTool, DragLine, MIN_RADIUS};
use crate::develop::tabs::DevelopTab;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::screens::map::ScreenMap;
use crate::tasks::{TaskError, TaskResult};

/// Shortest side of a box around a subject, in points.
const MIN_BOX: f32 = 8.0;

/// Feather of layers that start with a radial gradient.
const RADIAL_FEATHER: f32 = 0.5;

/// Side of the squares that show the colors of a range, in points.
const SWATCH: f32 = 18.0;

/// A subject or the sky that is searched, and where its mask belongs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SubjectTarget {
    image: ImageId,
    /// `None` creates a layer.
    layer: Option<LayerId>,
}

impl LumenarkApp {
    /// Change what clicks and drags on the photo do.
    pub(crate) fn choose_tool(&mut self, tool: CanvasTool) {
        if self.session.is_none() {
            return;
        }
        if tool != CanvasTool::None && self.module != Module::Develop {
            self.set_module(Module::Develop);
        }
        self.show_before = false;
        self.camera_jpeg.close();
        if tool.is_crop() != self.mask_tools.tool.is_crop() {
            self.canvas.reset_view();
            if let Some(session) = &self.session {
                let geometry = session.graph().geometry;
                self.crop_tool.start(&geometry, session.photo_size());
            }
        }
        match tool {
            CanvasTool::Brush => {
                self.mask_tools.set_dodge_burn(None);
                self.mask_tools.erase = false;
                if !self.edits_brush() {
                    self.choose_component(self.mask_tools.brush_shape());
                }
            }
            CanvasTool::PickLuminance => self.choose_component(MaskShape::LuminanceRange {
                min: 0.5,
                max: 1.0,
                smoothness: 0.1,
            }),
            CanvasTool::PickHue => self.choose_component(HueRange::DEFAULT.shape()),
            // Nothing is selected before the user picks a color.
            CanvasTool::PickRangeColor => {
                if let Some(index) = self.existing_component(&color_range(Vec::new())) {
                    self.mask_tools.select(index);
                }
            }
            _ => {}
        }
        self.mask_tools.tool = tool;
        if matches!(tool, CanvasTool::Brush | CanvasTool::PickHue) {
            // They have settings there.
            self.settings.develop_tab = DevelopTab::Mask;
        } else if tool == CanvasTool::PickGrey {
            // The sliders for the white balance are there.
            self.settings.develop_tab = DevelopTab::Color;
        } else if tool.is_for_masks() && !self.settings.develop_tab.is_for_layers() {
            self.settings.develop_tab = DevelopTab::Light;
        }
    }

    /// The part of the selected layer's mask that has the same kind as `shape`. If there are
    /// several, the edited one is preferred.
    fn existing_component(&self, shape: &MaskShape) -> Option<usize> {
        let kind = std::mem::discriminant(shape);
        let layer = self.session.as_ref().zip(self.selection.primary());
        let layer = layer.and_then(|(session, id)| session.graph().layer(id));
        let mask = layer.and_then(|layer| layer.mask.as_ref());
        let is_same = |component: &MaskComponent| std::mem::discriminant(&component.shape) == kind;
        mask.and_then(|mask| {
            let current = mask.components.get(self.mask_tools.component);
            if current.is_some_and(is_same) {
                return Some(self.mask_tools.component);
            }
            mask.components.iter().rposition(is_same)
        })
    }

    /// Whether the edited part of the mask was painted with any brush.
    fn edits_brush(&self) -> bool {
        self.edited_shape()
            .is_some_and(|shape| shape.strokes().is_some())
    }

    fn edited_shape(&self) -> Option<&MaskShape> {
        let layer = self
            .session
            .as_ref()?
            .graph()
            .layer(self.selection.primary()?)?;
        let component = layer
            .mask
            .as_ref()?
            .components
            .get(self.mask_tools.component)?;
        Some(&component.shape)
    }

    /// Go on with another painted part of the mask if the edited one is gone, for example because a
    /// stroke was undone that had created it.
    pub(crate) fn find_brush(&mut self) {
        let layer = self.session.as_ref().zip(self.selection.primary());
        let layer = layer.and_then(|(session, id)| session.graph().layer(id));
        let Some(mask) = layer.and_then(|layer| layer.mask.as_ref()) else {
            return;
        };
        if let Some(index) = painted_component(mask, self.mask_tools.component) {
            self.mask_tools.component = index;
        }
    }

    /// Paint with another kind of brush. Each has parts of its own in the mask.
    pub(crate) fn choose_brush(&mut self, kind: BrushKind) {
        self.mask_tools.brush_kind = kind;
        let shape = self.mask_tools.brush_shape();
        let edited = self.edited_shape().and_then(MaskShape::strokes);
        let is_unused = edited.is_some_and(<[_]>::is_empty);
        match self.selection.primary().filter(|_| is_unused) {
            Some(layer) => self.change_component(layer, shape),
            None => self.choose_component(shape),
        }
        self.mask_tools.tool = CanvasTool::Brush;
    }

    /// Create a mask if the user starts to paint and none is selected, for example after undoing.
    pub(crate) fn prepare_brush(&mut self, ui: &egui::Ui, area: Rect) {
        if self.prepare_dodge_burn(ui, area) {
            return;
        }
        if self.edits_brush() {
            return;
        }
        // Otherwise, the photo below would be dragged.
        let id = ui.scope_id().with("first stroke");
        let response = ui.interact(area, id, egui::Sense::click_and_drag());
        let is_started = response.contains_pointer() && ui.input(|i| i.pointer.primary_pressed());
        if !is_started {
            return;
        }
        let erase = self.mask_tools.erase;
        self.choose_component(self.mask_tools.brush_shape());
        self.mask_tools.tool = CanvasTool::Brush;
        self.mask_tools.erase = erase;
        self.mask_tools.start_painting(ui.ctx().viewport_id());
    }

    /// Edit the part of the selected layer's mask that has the same kind as `shape`. Add
    /// `shape` if there is none.
    fn choose_component(&mut self, shape: MaskShape) {
        match self.existing_component(&shape) {
            Some(index) => self.mask_tools.select(index),
            None => {
                self.add_mask(self.selection.primary(), shape);
            }
        }
    }

    /// Select the color at a position in the edited part of the mask, or in a new color range.
    /// `is_added` keeps the other colors.
    pub(crate) fn pick_range_color(&mut self, position: [f32; 2], is_added: bool) {
        let Some(session) = &self.session else { return };
        let color = match session.range_color_at(position) {
            Ok(color) => color,
            Err(e) => {
                self.show_service_error(MessageId::DevelopErrorRangeColorPick, &e);
                return;
            }
        };
        let layer = self.selection.primary();
        let mut edited = layer.and_then(|id| {
            let mask = session.graph().layer(id)?.mask.as_ref()?;
            let component = mask.components.get(self.mask_tools.component)?;
            Some((id, component.shape.clone()))
        });
        let tool = self.mask_tools.tool;
        if let Some((id, shape)) = &mut edited
            && let Some(colors) = picked_colors(shape, tool)
        {
            pick_color(colors, color, is_added);
            self.change_component(*id, shape.clone());
        } else if tool != CanvasTool::PickBrushColor {
            self.add_mask(layer, color_range(vec![color]));
        }
        self.mask_tools.tool = match tool {
            // More colors can follow.
            _ if is_added => tool,
            CanvasTool::PickBrushColor => CanvasTool::Brush,
            _ => CanvasTool::None,
        };
    }

    pub(super) fn change_component(&mut self, layer: LayerId, shape: MaskShape) {
        let index = self.mask_tools.component;
        self.edit_localized(MessageId::DevelopErrorMaskChange, |session| {
            set_mask_component_shape(session, layer, index, shape)
        });
    }

    /// Render the settings of a color range, or the colors of a similarity brush.
    pub(crate) fn ui_color_range(&mut self, ui: &mut egui::Ui, layer: LayerId, shape: &MaskShape) {
        let localization = self.localization.clone();
        let mut changed = shape.clone();
        let (tool, colors, tolerance, smoothness) = match &mut changed {
            MaskShape::ColorRange {
                colors,
                tolerance,
                smoothness,
            } => (CanvasTool::PickRangeColor, colors, tolerance, smoothness),
            MaskShape::ColorBrush {
                colors,
                tolerance,
                smoothness,
                ..
            } => (CanvasTool::PickBrushColor, colors, tolerance, smoothness),
            _ => return,
        };
        let mut removed = None;
        // The first stroke brings its color.
        let has_colors = tool == CanvasTool::PickRangeColor || !colors.is_empty();
        let mut show_colors = |ui: &mut egui::Ui| {
            let can_remove = colors.len() > 1;
            for (index, color) in colors.iter().enumerate() {
                let response = show_swatch(ui, *color, egui::Sense::click());
                if can_remove
                    && response
                        .on_hover_text(localization.text(MessageId::DevelopAreasRemoveColorHint))
                        .clicked()
                {
                    removed = Some(index);
                }
            }
            let is_picking = self.mask_tools.tool == tool;
            if ui
                .selectable_label(
                    is_picking,
                    localization.text(MessageId::DevelopLayersPickFromPhoto),
                )
                .on_hover_text(localization.text(MessageId::DevelopAreasPickColorHint))
                .clicked()
            {
                self.mask_tools.tool = if is_picking { CanvasTool::None } else { tool };
            }
        };
        if has_colors {
            ui.horizontal_wrapped(&mut show_colors);
        }
        if let Some(index) = removed {
            colors.remove(index);
        }
        *tolerance = slider_localized(
            ui,
            &localization,
            MessageId::DevelopAreasTolerance,
            *tolerance,
        )
        .unwrap_or(*tolerance);
        *smoothness = slider_localized(
            ui,
            &localization,
            MessageId::DevelopLayersSmoothness,
            *smoothness,
        )
        .unwrap_or(*smoothness);
        if changed != *shape {
            self.change_component(layer, changed);
        }
    }

    /// Add an area to the mask of a layer, or create a layer for it. Returns the layer.
    pub(crate) fn add_mask(&mut self, layer: Option<LayerId>, shape: MaskShape) -> Option<LayerId> {
        if let Some(id) = layer {
            let index = self.edit_localized(MessageId::DevelopErrorMaskAdd, |session| {
                add_mask_component(session, id, MaskCombine::Add, shape)?;
                let mask = session.graph().layer(id).and_then(|l| l.mask.as_ref());
                Ok(mask.map_or(0, |mask| mask.components.len().saturating_sub(1)))
            })?;
            self.mask_tools.select(index);
            return Some(id);
        }
        // The raw functional shape name is the stored layer name and stays
        // byte-identical; only display text comes from the catalog.
        let name = shape_name(&shape);
        let mut layer = Layer::adjustments(name, Adjustments::default());
        let is_radial = matches!(shape, MaskShape::RadialGradient { .. });
        let mut mask = Mask::new(vec![MaskComponent {
            shape,
            combine: MaskCombine::Add,
        }]);
        if is_radial {
            // A hard edge is hardly ever wanted.
            mask.feather = RADIAL_FEATHER;
        }
        layer.mask = Some(mask);
        self.add_new_layer(layer)
    }

    /// Put a layer on top of the others and select it.
    pub(crate) fn add_new_layer(&mut self, layer: Layer) -> Option<LayerId> {
        let name = layer.name.clone();
        self.add_new_layers(vec![layer], &name)
    }

    /// Put layers on top of the others in one step, and select the highest one. `name` is for all of
    /// them.
    pub(crate) fn add_new_layers(&mut self, layers: Vec<Layer>, name: &str) -> Option<LayerId> {
        let id = self.edit_localized(MessageId::DevelopErrorLayerAdd, |session| {
            let ids = layers.into_iter().map(|layer| add_layer(session, layer));
            Ok(ids.last())
        })??;
        self.select_layers(vec![id]);
        // The raw layer name stays verbatim in its argument.
        let args = MessageArgs::new().with("name", name);
        self.show_message(MessageId::DevelopStatusLayerAdded, &args);
        Some(id)
    }

    /// Let the user draw a gradient, or a box around a subject.
    pub(crate) fn ui_draw_area(&mut self, ui: &mut egui::Ui, area: Rect, map: &ScreenMap) {
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(area));
        ui.set_clip_rect(area);
        let Some(line) = self.mask_tools.drag_line(&ui, area) else {
            return;
        };
        let tool = self.mask_tools.tool;
        if tool == CanvasTool::DrawSubject {
            let marked = Rect::from_two_pos(line.from, line.to);
            let stroke = Stroke::new(1.5_f32, Color32::WHITE);
            let shade = Color32::from_white_alpha(25);
            ui.painter()
                .rect(marked, 0.0, shade, stroke, StrokeKind::Outside);
            if line.is_finished && marked.size().min_elem() >= MIN_BOX {
                self.mask_tools.tool = CanvasTool::None;
                self.search_subject(ui.ctx(), marked, map);
            }
            return;
        }

        let shape = gradient(tool, &line, map);
        if self.mask_tools.is_drawing {
            let index = self.mask_tools.component;
            if let Some(id) = self.selection.primary() {
                self.edit_localized(MessageId::DevelopErrorMaskChange, |session| {
                    set_mask_component_shape(session, id, index, shape)
                });
            }
        } else {
            // Selecting the new area also chooses another tool.
            self.add_mask(self.selection.primary(), shape);
            self.mask_tools.continue_drawing(tool, &line);
        }
        if line.is_finished {
            self.mask_tools.select(self.mask_tools.component);
        }
        // The photo was drawn before the change.
        ui.ctx().request_repaint();
    }

    /// Find the subject in a box on the screen in the background.
    fn search_subject(&mut self, ctx: &egui::Context, marked: Rect, map: &ScreenMap) {
        let Some(session) = &self.session else { return };
        // The photo can be rotated below the box.
        let corners = [
            marked.min,
            marked.right_top(),
            marked.max,
            marked.left_bottom(),
        ];
        let corners = corners.map(|corner| map.to_photo(corner));
        let limit = |start: f32, choose: fn(f32, f32) -> f32| {
            [0, 1].map(|axis| {
                let values = corners.iter().map(|corner| corner[axis].clamp(0.0, 1.0));
                values.fold(start, choose)
            })
        };
        let search = session.subject_search([limit(1.0, f32::min), limit(0.0, f32::max)]);
        let target = SubjectTarget {
            image: session.image_ref().id,
            layer: self.selection.primary(),
        };
        self.show_message(
            MessageId::DevelopStatusLookingForSubject,
            &MessageArgs::new(),
        );
        self.tasks.run(
            ctx,
            move || search.run(),
            move |result| TaskResult::Subject { target, result },
        );
    }

    /// Use the subject that was found, unless the user opened another photo.
    pub(crate) fn finish_subject(
        &mut self,
        target: SubjectTarget,
        result: Result<MaskShape, TaskError>,
    ) {
        let Some(session) = &self.session else { return };
        let is_gone = |id| session.graph().layer(id).is_none();
        if session.image_ref().id != target.image || target.layer.is_some_and(is_gone) {
            return;
        }
        match result {
            Ok(shape) => {
                if let Some(layer) = self.add_mask(target.layer, shape) {
                    if self.selection.primary() != Some(layer) {
                        self.select_layers(vec![layer]);
                    }
                    self.show_message(MessageId::DevelopStatusSubjectSelected, &MessageArgs::new());
                }
            }
            Err(e) => self.show_task_error(MessageId::DevelopErrorNothingSelected, e.as_ref()),
        }
    }

    /// Find the sky in the background, for the mask of the selected layer or a new one.
    pub(crate) fn select_sky(&mut self, ctx: &egui::Context) {
        if self.module != Module::Develop {
            self.set_module(Module::Develop);
        }
        self.show_before = false;
        self.camera_jpeg.close();
        let Some(session) = &self.session else { return };
        let target = SubjectTarget {
            image: session.image_ref().id,
            layer: self.selection.primary(),
        };
        // One click is enough, even if it takes a moment.
        if self.sky_search == Some(target) {
            return;
        }
        self.sky_search = Some(target);
        let search = session.sky_search();
        self.show_message(MessageId::DevelopStatusLookingForSky, &MessageArgs::new());
        self.tasks.run(
            ctx,
            move || search.run(),
            move |result| TaskResult::Sky { target, result },
        );
    }

    /// Use the sky that was found, unless the user opened another photo.
    pub(crate) fn finish_sky(
        &mut self,
        target: SubjectTarget,
        result: Result<MaskShape, TaskError>,
    ) {
        if self.sky_search == Some(target) {
            self.sky_search = None;
        }
        let Some(session) = &self.session else { return };
        let layer = target.layer.map(|id| (id, session.graph().layer(id)));
        if session.image_ref().id != target.image || matches!(layer, Some((_, None))) {
            return;
        }
        let shape = match result {
            Ok(shape) => shape,
            Err(e) => {
                self.show_task_error(MessageId::DevelopErrorNothingSelected, e.as_ref());
                return;
            }
        };
        // Selecting the same sky twice has no use, but it can have changed with the lens.
        let known = layer.and_then(|(id, layer)| {
            let mut components = layer?.mask.as_ref()?.components.iter();
            let index = components.position(|c| matches!(c.shape, MaskShape::Sky { .. }))?;
            Some((id, index))
        });
        let selected = match known {
            Some((id, index)) => {
                self.mask_tools.select(index);
                self.edit_localized(MessageId::DevelopErrorMaskChange, |session| {
                    set_mask_component_shape(session, id, index, shape)
                })
                .map(|()| id)
            }
            None => self.add_mask(target.layer, shape),
        };
        if let Some(layer) = selected {
            if self.selection.primary() != Some(layer) {
                self.select_layers(vec![layer]);
            }
            self.show_message(MessageId::DevelopStatusSkySelected, &MessageArgs::new());
        }
    }

    /// Tell what the tool does, in a corner of the photo.
    pub(crate) fn ui_canvas_note(&self, ui: &egui::Ui, area: Rect) {
        let localization = self.localization.clone();
        // The stable select key of the note; None draws no note.
        let note_key = if self.shows_camera_jpeg() {
            Some("camera-jpeg")
        } else if self.show_before {
            Some("before")
        } else {
            match self.mask_tools.tool {
                CanvasTool::None | CanvasTool::Crop => None,
                CanvasTool::Guides => Some("guides"),
                CanvasTool::Repair => Some("repair"),
                CanvasTool::Brush => Some(match self.mask_tools.dodge_burn() {
                    Some(kind) if kind.change == LightChange::Dodge => "brush-dodge",
                    Some(_) => "brush-burn",
                    None => match self.mask_tools.brush_kind {
                        BrushKind::Round => "brush",
                        BrushKind::EdgeAware => "edge-brush",
                        BrushKind::Similarity => "color-brush",
                    },
                }),
                CanvasTool::DrawLinear => Some("linear"),
                CanvasTool::DrawRadial => Some("radial"),
                CanvasTool::PickLuminance => Some("luminance"),
                CanvasTool::PickRangeColor | CanvasTool::PickBrushColor => Some("range-color"),
                CanvasTool::PickHue => Some("hue"),
                CanvasTool::DrawSubject => Some("subject"),
                CanvasTool::PickMixerColor => Some("mixer-color"),
                CanvasTool::PickGrey => Some("grey"),
                CanvasTool::ColorChart => Some("color-chart"),
            }
        };
        let Some(note_key) = note_key else { return };
        let note = canvas_note(&localization, note_key);
        let painter = ui.painter_at(area);
        let font = FontId::proportional(13.0);
        let text = painter.layout_no_wrap(note, font, Color32::WHITE);
        let corner = area.left_bottom() + vec2(10.0, -10.0);
        let place = Align2::LEFT_BOTTOM.anchor_size(corner, text.size() + vec2(16.0, 10.0));
        painter.rect_filled(place, 4.0, Color32::from_black_alpha(190));
        painter.galley(place.min + vec2(8.0, 5.0), text, Color32::WHITE);
    }
}

/// Show a color that a part of a mask selects.
pub(super) fn show_swatch(
    ui: &mut egui::Ui,
    color: [f32; 3],
    sense: egui::Sense,
) -> egui::Response {
    let [r, g, b] = color.map(|value| (value * 255.0).round() as u8);
    let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(SWATCH), sense);
    ui.painter()
        .rect_filled(rect, 3.0, Color32::from_rgb(r, g, b));
    response
}

/// What a tool does, by the stable key of its note.
fn canvas_note(localization: &Localizer, key: &str) -> String {
    match key {
        // These are not in the list, because languages without them would show its last entry.
        "edge-brush" => localization.text(MessageId::DevelopCanvasNoteEdgeBrush),
        "color-brush" => localization.text(MessageId::DevelopCanvasNoteColorBrush),
        _ => {
            let args = MessageArgs::new().with("note", key);
            localization.format(MessageId::DevelopCanvasNote, &args)
        }
    }
}

fn pick_color(colors: &mut Vec<[f32; 3]>, color: [f32; 3], is_added: bool) {
    if !is_added {
        colors.clear();
    }
    colors.push(color);
}

/// The colors that a tool for picking changes, if the shape belongs to it.
fn picked_colors(shape: &mut MaskShape, tool: CanvasTool) -> Option<&mut Vec<[f32; 3]>> {
    match (shape, tool) {
        (MaskShape::ColorRange { colors, .. }, CanvasTool::PickRangeColor)
        | (MaskShape::ColorBrush { colors, .. }, CanvasTool::PickBrushColor) => Some(colors),
        _ => None,
    }
}

/// The edited part of a mask if it is painted, or else the last one that is.
fn painted_component(mask: &Mask, edited: usize) -> Option<usize> {
    let is_painted = |component: &MaskComponent| component.shape.strokes().is_some();
    if mask.components.get(edited).is_some_and(is_painted) {
        return Some(edited);
    }
    mask.components.iter().rposition(is_painted)
}

/// A range with the settings that it starts with.
fn color_range(colors: Vec<[f32; 3]>) -> MaskShape {
    MaskShape::ColorRange {
        colors,
        tolerance: 0.2,
        smoothness: 0.2,
    }
}

/// The gradient for a line drawn on the photo.
fn gradient(tool: CanvasTool, line: &DragLine, map: &ScreenMap) -> MaskShape {
    let [start, end] = [line.from, line.to].map(|position| map.to_photo(position));
    if tool == CanvasTool::DrawRadial {
        let radius = map.radius_between(start, end);
        MaskShape::RadialGradient {
            center: start,
            radius: radius.map(|side| side.max(MIN_RADIUS)),
            rotation_degrees: 0.0,
        }
    } else {
        MaskShape::LinearGradient { start, end }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canvas_note_keys_match_the_previous_english() {
        let localization = Localizer::bootstrap();
        // Every select branch is byte-identical to the previous literal.
        for (key, expected) in [
            ("camera-jpeg", "JPEG of the camera"),
            ("before", "Before"),
            (
                "guides",
                "Draw lines along edges that should be vertical or horizontal",
            ),
            ("repair", "Click on a spot or a red eye, or paint over it"),
            ("brush-dodge", "Paint to make it lighter. Alt takes it back"),
            ("brush-burn", "Paint to make it darker. Alt takes it back"),
            ("brush", "Paint. Alt erases"),
            ("edge-brush", "Start on what you want to select. Alt erases"),
            ("color-brush", "Start on the color to select. Alt erases"),
            ("linear", "Drag from the full effect to where it ends"),
            ("radial", "Drag from the center to the edge"),
            ("luminance", "Click on the brightness to select"),
            (
                "range-color",
                "Click on the color to select. Shift+click adds another color",
            ),
            ("hue", "Click on a color, or choose it in the color wheel"),
            ("subject", "Drag a box around the whole subject"),
            ("mixer-color", "Click on the color to change"),
            ("grey", "Click on something that should be gray"),
            (
                "color-chart",
                "Move the corners to those of the 24 color patches",
            ),
        ] {
            assert_eq!(canvas_note(&localization, key), expected, "{key}");
        }
    }

    /// Undoing a stroke can remove the part of the mask that it had created.
    #[test]
    fn test_painting_goes_on_without_the_edited_part() {
        let part = |shape| MaskComponent {
            shape,
            combine: MaskCombine::Add,
        };
        let edge = || part(lumenark_services::EdgeSettings::default().shape());
        let color = || part(color_range(Vec::new()));
        let mask = Mask::new(vec![edge(), color()]);
        assert_eq!(painted_component(&mask, 0), Some(0));
        assert_eq!(painted_component(&mask, 1), Some(0));
        assert_eq!(painted_component(&mask, 2), Some(0));
        assert_eq!(painted_component(&Mask::new(vec![color()]), 1), None);
    }

    /// The tool for color ranges must not change what a brush selects.
    #[test]
    fn test_picking_changes_only_colors_of_the_same_kind() {
        let mut range = color_range(Vec::new());
        let mut brush = lumenark_services::SimilaritySettings::default().shape();
        assert!(picked_colors(&mut range, CanvasTool::PickRangeColor).is_some());
        assert!(picked_colors(&mut brush, CanvasTool::PickBrushColor).is_some());
        assert!(picked_colors(&mut range, CanvasTool::PickBrushColor).is_none());
        assert!(picked_colors(&mut brush, CanvasTool::PickRangeColor).is_none());

        let (red, blue) = ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let colors = picked_colors(&mut brush, CanvasTool::PickBrushColor).unwrap();
        pick_color(colors, red, false);
        pick_color(colors, blue, true);
        assert_eq!(*colors, [red, blue]);
        pick_color(colors, blue, false);
        assert_eq!(*colors, [blue]);
    }

    #[test]
    fn exact_english_for_the_area_texts_and_statuses() {
        let localization = Localizer::bootstrap();
        for (id, expected) in [
            (MessageId::DevelopAreasRemoveColorHint, "Click to remove"),
            (
                MessageId::DevelopAreasPickColorHint,
                "Click on a color in the photo. Shift+click adds another color",
            ),
            (MessageId::DevelopAreasTolerance, "Tolerance"),
            (
                MessageId::DevelopStatusLookingForSubject,
                "Looking for the subject…",
            ),
            (
                MessageId::DevelopStatusSubjectSelected,
                "Subject selected. Improve it with more boxes or the brush",
            ),
            (
                MessageId::DevelopStatusLookingForSky,
                "Looking for the sky…",
            ),
            (
                MessageId::DevelopStatusSkySelected,
                "Sky selected. Improve it with the brush",
            ),
        ] {
            assert_eq!(localization.text(id), expected, "{id:?}");
        }
        // The raw layer name stays verbatim in its argument.
        let args = MessageArgs::new().with("name", "Brush");
        assert_eq!(
            localization.format(MessageId::DevelopStatusLayerAdded, &args),
            "Added layer: Brush"
        );
    }

    #[test]
    fn color_range_defaults_stay_raw() {
        // The stored shape and its numeric defaults are unchanged.
        let shape = color_range(vec![[1.0, 0.0, 0.0]]);
        let MaskShape::ColorRange {
            colors,
            tolerance,
            smoothness,
        } = shape
        else {
            unreachable!()
        };
        assert_eq!(colors, vec![[1.0, 0.0, 0.0]]);
        assert_eq!(tolerance, 0.2);
        assert_eq!(smoothness, 0.2);
    }
}
