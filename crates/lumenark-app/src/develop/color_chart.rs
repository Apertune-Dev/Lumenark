//! Makes a camera profile from a photo of a color chart, such as the Calibrite ColorChecker
//! Passport Photo 2.

use eframe::egui::{self, Color32, CornerRadius, CursorIcon, Rect, Sense, Shape, Stroke, vec2};
use lumenark_core::ImageId;
use lumenark_image::{ChartArea, ChartReading};
use lumenark_services::ChartUse;

use crate::app::LumenarkApp;
use crate::develop::mask_tools::CanvasTool;
use crate::screens::map::ScreenMap;
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi;

const HANDLE_RADIUS: f32 = 7.0;

/// The settings and the state of the tool.
pub(crate) struct ChartTool {
    /// The photo that everything below belongs to.
    photo: Option<ImageId>,
    is_searching: bool,
    area: Option<ChartArea>,
    /// `None` while a corner is moved.
    reading: Option<Result<Measured, String>>,
    name: String,
    choice: ChartUse,
}

struct Measured {
    reading: ChartReading,
    /// The average difference in this photo without and with a profile, and that of the profile.
    before: f32,
    after: f32,
    best: f32,
    has_cast: bool,
}

impl Default for ChartTool {
    fn default() -> Self {
        Self {
            photo: None,
            is_searching: false,
            area: None,
            reading: None,
            name: String::new(),
            choice: ChartUse {
                white_balance: true,
                exposure: false,
            },
        }
    }
}

enum ChartAction {
    Create,
    Search,
    Cancel,
}

impl LumenarkApp {
    /// Start to make a profile, and look for the chart in the background.
    pub(crate) fn start_color_chart(&mut self, ctx: &egui::Context) {
        self.choose_tool(CanvasTool::ColorChart);
        self.canvas.compare_position = None;
        let Some(session) = &self.session else { return };
        let photo = session.image_ref().id;
        let date = session.image_ref().captured_at;
        let date = date.map(|date| date.format(" %Y-%m-%d").to_string());
        self.chart_tool = ChartTool {
            photo: Some(photo),
            is_searching: true,
            name: format!("Color chart{}", date.unwrap_or_default()),
            choice: self.chart_tool.choice,
            ..ChartTool::default()
        };
        let search = session.chart_search();
        self.tasks.run(
            ctx,
            move || search.run(),
            move |result| TaskResult::Chart { photo, result },
        );
    }

    /// Show the chart that was found, unless the user opened another photo.
    pub(crate) fn finish_chart_search(
        &mut self,
        photo: ImageId,
        result: Result<Option<ChartArea>, TaskError>,
    ) {
        let Some(session) = &self.session else { return };
        let tool = &mut self.chart_tool;
        if session.image_ref().id != photo || tool.photo != Some(photo) || !tool.is_searching {
            return;
        }
        tool.is_searching = false;
        match result {
            Ok(Some(area)) => {
                tool.area = Some(area);
                self.read_chart();
            }
            Ok(None) => {
                tool.area = Some(ChartArea::in_middle(session.photo_size()));
                self.show_status("No color chart was found. Move the corners to its patches");
            }
            Err(e) => {
                self.mask_tools.tool = CanvasTool::None;
                self.show_error("Failed to look for a color chart", &*e);
            }
        }
    }

    /// Measure the chart where it is now.
    fn read_chart(&mut self) {
        let Some((session, area)) = self.session.as_ref().zip(self.chart_tool.area) else {
            return;
        };
        let measured = session.read_chart(&area).and_then(|reading| {
            let made = session.chart_profile(&reading, "")?;
            Ok(Measured {
                reading,
                before: made.before,
                after: made.after,
                best: made.best,
                has_cast: made.has_cast,
            })
        });
        if let Ok(measured) = &measured {
            // It can start at another corner than the user thought.
            self.chart_tool.area = Some(measured.reading.area);
        }
        self.chart_tool.reading = Some(measured.map_err(|e| e.to_string()));
    }

    /// Whether the settings of the tool belong to the open photo.
    fn uses_color_chart(&self) -> bool {
        let photo = self.session.as_ref().map(|s| s.image_ref().id);
        self.mask_tools.tool == CanvasTool::ColorChart
            && photo.is_some()
            && photo == self.chart_tool.photo
    }

    /// Render the patches on the photo, and move their corners.
    pub(crate) fn ui_chart_on_canvas(&mut self, ui: &egui::Ui, area: Rect, map: &ScreenMap) {
        if !self.uses_color_chart() {
            // Another photo was opened.
            self.mask_tools.tool = CanvasTool::None;
            return;
        }
        let Some(mut chart) = self.chart_tool.area else {
            return;
        };
        let is_right = matches!(self.chart_tool.reading, Some(Ok(_)));
        let painter = ui.painter_at(area);
        paint_chart(&painter, map, &chart, is_right);

        let mut is_moved = false;
        let mut is_finished = false;
        for (index, corner) in chart.corners.iter_mut().enumerate() {
            let place = map.to_screen(*corner);
            let reach = Rect::from_center_size(place, vec2(28.0, 28.0));
            let id = ui.scope_id().with(("chart corner", index));
            let response = ui.interact(reach.intersect(area), id, Sense::drag());
            let is_active = response.hovered() || response.dragged();
            let fill = if is_active {
                ui.visuals().selection.bg_fill
            } else {
                Color32::from_black_alpha(120)
            };
            painter.circle(
                place,
                HANDLE_RADIUS,
                fill,
                Stroke::new(2.0_f32, Color32::WHITE),
            );
            if response.dragged_by(egui::PointerButton::Primary) {
                *corner = map.to_photo(place + response.drag_delta());
                is_moved = true;
            }
            is_finished |= response.drag_stopped();
            response.on_hover_and_drag_cursor(CursorIcon::Grab);
        }
        if is_moved {
            self.chart_tool.area = Some(chart);
            self.chart_tool.reading = None;
        }
        if is_finished {
            self.read_chart();
            ui.ctx().request_repaint();
        }
    }

    /// Render the button that starts the tool, or its settings.
    pub(crate) fn ui_color_chart(&mut self, ui: &mut egui::Ui) {
        let can_use = self.session.as_ref().is_some_and(|s| s.can_use_profiles());
        if !can_use {
            return;
        }
        if !self.uses_color_chart() {
            let hint = "Make a profile for your camera from a photo of a color chart with 24 \
                        patches, such as the Calibrite ColorChecker Passport Photo 2";
            let button = ui.button("New profile from a color chart…");
            if button.on_hover_text(hint).clicked() {
                self.start_color_chart(ui.ctx());
            }
            ui.separator();
            return;
        }
        let mut action = None;
        egui::Frame::group(ui.style()).show(ui, |ui| {
            action = self.chart_tool.ui(ui);
        });
        ui.separator();
        match action {
            Some(ChartAction::Create) => self.create_chart_profile(),
            Some(ChartAction::Search) => self.start_color_chart(ui.ctx()),
            Some(ChartAction::Cancel) => self.mask_tools.tool = CanvasTool::None,
            None => {}
        }
    }

    fn create_chart_profile(&mut self) {
        let Some(session) = &mut self.session else {
            return;
        };
        let Some(Ok(measured)) = &self.chart_tool.reading else {
            return;
        };
        let library = &mut self.look_panel.library;
        let made = session.chart_profile(&measured.reading, self.chart_tool.name.trim());
        let used =
            made.and_then(|made| session.use_chart_profile(library, &made, self.chart_tool.choice));
        match used {
            Ok(profile) => {
                session.finish_step();
                self.mask_tools.tool = CanvasTool::None;
                self.mark_edits_dirty();
                self.show_status(format!(
                    "Made the profile “{}”. You can copy it to the other photos in this light",
                    profile.name()
                ));
            }
            Err(e) => self.show_error("Failed to make the profile", &e),
        }
    }
}

impl ChartTool {
    fn ui(&mut self, ui: &mut egui::Ui) -> Option<ChartAction> {
        let mut action = None;
        ui.set_width(ui.available_width());
        ui.strong("Profile from a color chart");
        if self.is_searching {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Looking for the chart…");
            });
        } else {
            match &self.reading {
                Some(Ok(measured)) => {
                    ui.label(format!(
                        "Average color difference in this photo: {:.1} without and {:.1} with the profile",
                        measured.before, measured.after
                    ))
                    .on_hover_text(
                        "Measured on the 24 patches with the white balance corrected (CIEDE2000). \
                         About 1 is hardly visible",
                    );
                    if measured.has_cast {
                        ui.colored_label(
                            ui.visuals().warn_fg_color,
                            format!(
                                "⚠ The white balance of the camera does not fit to this light. If \
                                 you set it in the camera and take the photos again, the \
                                 difference can be {:.1}",
                                measured.best
                            ),
                        );
                    }
                }
                Some(Err(problem)) => {
                    let color = ui.visuals().warn_fg_color;
                    ui.colored_label(color, format!("⚠ {problem}"));
                }
                None => {
                    ui.label("Move the corners to those of the 24 color patches");
                }
            }
        }
        ui.horizontal(|ui| {
            ui.label("Name");
            ui.add(egui::TextEdit::singleline(&mut self.name).desired_width(f32::INFINITY));
        });
        let choice = &mut self.choice;
        ui.toggle(&mut choice.white_balance, "Set the white balance")
            .on_hover_text("Makes the gray patches gray in this photo");
        ui.add_enabled_ui(choice.white_balance, |ui| {
            ui.toggle(&mut choice.exposure, "Set the exposure")
                .on_hover_text(
                    "Gives the gray patches the light that they reflect, 18% for middle gray",
                );
        });
        ui.horizontal(|ui| {
            let is_ready = matches!(self.reading, Some(Ok(_))) && !self.name.trim().is_empty();
            if ui
                .add_enabled(is_ready, egui::Button::new("Make profile"))
                .clicked()
            {
                action = Some(ChartAction::Create);
            }
            let search = ui.add_enabled(!self.is_searching, egui::Button::new("Find again"));
            if search.clicked() {
                action = Some(ChartAction::Search);
            }
            if ui.button("Cancel").clicked() {
                action = Some(ChartAction::Cancel);
            }
        });
        action
    }
}

/// Paint the outlines of the patches, and the color that each should have.
fn paint_chart(painter: &egui::Painter, map: &ScreenMap, chart: &ChartArea, is_right: bool) {
    let (Some(outlines), Some(parts)) = (chart.outlines(false), chart.outlines(true)) else {
        return;
    };
    let line = if is_right {
        Color32::WHITE
    } else {
        Color32::from_rgb(255, 170, 60)
    };
    let on_screen = |outline: [[f32; 2]; 4]| outline.map(|corner| map.to_screen(corner)).to_vec();
    for ((outline, part), [red, green, blue]) in
        outlines.into_iter().zip(parts).zip(ChartArea::colors())
    {
        let outline = on_screen(outline);
        let shadow = Stroke::new(3.0_f32, Color32::from_black_alpha(140));
        painter.add(Shape::closed_line(outline.clone(), shadow));
        painter.add(Shape::closed_line(outline, Stroke::new(1.0_f32, line)));
        // Shows whether the chart is upside down.
        let part = on_screen(part);
        let size = (part[1] - part[0])
            .length()
            .min((part[3] - part[0]).length())
            * 0.5;
        let middle = part[0] + (part[2] - part[0]) / 2.0;
        let place = Rect::from_center_size(middle, vec2(size, size));
        painter.rect_filled(
            place,
            CornerRadius::ZERO,
            Color32::from_rgb(red, green, blue),
        );
        let border = Stroke::new(1.0_f32, Color32::from_black_alpha(160));
        painter.rect_stroke(place, CornerRadius::ZERO, border, egui::StrokeKind::Outside);
    }
}
