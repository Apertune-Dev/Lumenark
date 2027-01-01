//! Makes a camera profile from a photo of a color chart, such as the Calibrite ColorChecker
//! Passport Photo 2.

use eframe::egui::{self, Color32, CornerRadius, CursorIcon, Rect, Sense, Shape, Stroke, vec2};
use lumenark_core::ImageId;
use lumenark_image::{ChartArea, ChartProblem, ChartReading};
use lumenark_services::{ChartUse, ServiceError};

use crate::app::{LumenarkApp, service_error_message};
use crate::develop::mask_tools::CanvasTool;
use crate::localization::{Localizer, MessageArgs, MessageId, OwnedMessageArgs, TECHNICAL_DETAILS};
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
    /// `None` while a corner is moved. The error keeps its structured
    /// [`ServiceError`] (never flattened to a string), so the shown problem is
    /// mapped to a registered message at render and follows a language change.
    reading: Option<Result<Measured, ServiceError>>,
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

/// The stable select key of a chart domain problem for the app messages. This
/// is a stable identifier, not display text.
fn chart_problem_key(problem: ChartProblem) -> &'static str {
    match problem {
        ChartProblem::NotFound => "not-found",
        ChartProblem::TooBright => "too-bright",
        ChartProblem::TooDark => "too-dark",
        ChartProblem::Unusable => "unusable",
    }
}

/// The stable select key of a retained chart error: the four domain problems of
/// [`ServiceError::Chart`] map to their own branches, and every other error uses
/// `other`, which shows the raw diagnostic as technical details.
fn chart_error_kind(error: &ServiceError) -> &'static str {
    match error {
        ServiceError::Chart(problem) => chart_problem_key(*problem),
        _ => "other",
    }
}

/// The status-bar message and owned arguments for a profile-creation error.
/// Chart domain problems keep their operation-specific select; every other
/// error retains the shared structured ServiceError mapping.
fn profile_error_message(error: &ServiceError) -> (MessageId, OwnedMessageArgs) {
    if let ServiceError::Chart(problem) = error {
        let details = error.to_string();
        let args = MessageArgs::new()
            .with("kind", chart_problem_key(*problem))
            .with(TECHNICAL_DETAILS, details.as_str())
            .to_owned();
        (MessageId::DevelopErrorChartProfile, args)
    } else {
        service_error_message(MessageId::DevelopErrorChartProfileFallback, error)
    }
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
        if session.image_ref().id != photo || !tool.waits_for(photo, self.mask_tools.tool) {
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
                self.show_message(MessageId::DevelopChartNotFound, &MessageArgs::new());
            }
            Err(e) => {
                self.mask_tools.tool = CanvasTool::None;
                // The search only produces unstructured errors (no chart domain
                // problem comes from finding), mapped to a message at render.
                self.show_task_error(MessageId::DevelopErrorChartSearch, &*e);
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
        // Keep the structured ServiceError; it is mapped to a registered
        // message at render, so a language change re-renders the problem.
        self.chart_tool.reading = Some(measured);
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
        let localization = self.localization.clone();
        let can_use = self.session.as_ref().is_some_and(|s| s.can_use_profiles());
        if !can_use {
            return;
        }
        if !self.uses_color_chart() {
            let hint = localization.text(MessageId::DevelopChartNewProfileHint);
            let button = ui.button(localization.text(MessageId::DevelopChartNewProfile));
            if button.on_hover_text(hint).clicked() {
                self.start_color_chart(ui.ctx());
            }
            ui.separator();
            return;
        }
        let mut action = None;
        egui::Frame::group(ui.style()).show(ui, |ui| {
            action = self.chart_tool.ui(ui, &localization);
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
                // The made profile's name is a raw value and stays verbatim.
                let args = MessageArgs::new().with("name", profile.name());
                self.show_message(MessageId::DevelopChartProfileMade, &args);
            }
            Err(e) => {
                // Chart domain problems keep their operation-specific select;
                // other errors retain the shared structured mapping. The canvas
                // warning message is never reused in the status bar.
                let (id, args) = profile_error_message(&e);
                self.show_message_error_with_args(id, &args.as_args(), &e);
            }
        }
    }
}

impl ChartTool {
    /// Whether the result of a search still matters. The user may have cancelled, or opened another
    /// tab, and use another tool now.
    fn waits_for(&self, photo: ImageId, tool: CanvasTool) -> bool {
        tool == CanvasTool::ColorChart && self.photo == Some(photo) && self.is_searching
    }

    fn ui(&mut self, ui: &mut egui::Ui, localization: &Localizer) -> Option<ChartAction> {
        let mut action = None;
        ui.set_width(ui.available_width());
        ui.strong(localization.text(MessageId::DevelopChartTitle));
        if self.is_searching {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(localization.text(MessageId::DevelopChartSearching));
            });
        } else {
            match &self.reading {
                Some(Ok(measured)) => {
                    // The raw formatted differences; the sentence is one message.
                    let before = format!("{:.1}", measured.before);
                    let after = format!("{:.1}", measured.after);
                    let args = MessageArgs::new()
                        .with("before", before.as_str())
                        .with("after", after.as_str());
                    ui.label(localization.format(MessageId::DevelopChartDifference, &args))
                        .on_hover_text(localization.text(MessageId::DevelopChartDifferenceHint));
                    if measured.has_cast {
                        let best = format!("{:.1}", measured.best);
                        let args = MessageArgs::new().with("best", best.as_str());
                        ui.colored_label(
                            ui.visuals().warn_fg_color,
                            localization.format(MessageId::DevelopChartCastWarning, &args),
                        );
                    }
                }
                Some(Err(error)) => {
                    // Map the retained structured error at render: the four
                    // chart domain problems use their own branches, and every
                    // other error shows its raw diagnostic as technical details.
                    let details = error.to_string();
                    let args = MessageArgs::new()
                        .with("kind", chart_error_kind(error))
                        .with(TECHNICAL_DETAILS, details.as_str());
                    ui.colored_label(
                        ui.visuals().warn_fg_color,
                        localization.format(MessageId::DevelopChartProblem, &args),
                    );
                }
                None => {
                    ui.label(localization.text(MessageId::DevelopChartMoveCorners));
                }
            }
        }
        ui.horizontal(|ui| {
            ui.label(localization.text(MessageId::DevelopChartName));
            ui.add(egui::TextEdit::singleline(&mut self.name).desired_width(f32::INFINITY));
        });
        let choice = &mut self.choice;
        ui.toggle(
            &mut choice.white_balance,
            localization.text(MessageId::DevelopChartSetWb),
        )
        .on_hover_text(localization.text(MessageId::DevelopChartSetWbHint));
        ui.add_enabled_ui(choice.white_balance, |ui| {
            ui.toggle(
                &mut choice.exposure,
                localization.text(MessageId::DevelopChartSetExposure),
            )
            .on_hover_text(localization.text(MessageId::DevelopChartSetExposureHint));
        });
        ui.horizontal(|ui| {
            let is_ready = matches!(self.reading, Some(Ok(_))) && !self.name.trim().is_empty();
            if ui
                .add_enabled(
                    is_ready,
                    egui::Button::new(localization.text(MessageId::DevelopChartMakeProfile)),
                )
                .clicked()
            {
                action = Some(ChartAction::Create);
            }
            let search = ui.add_enabled(
                !self.is_searching,
                egui::Button::new(localization.text(MessageId::DevelopChartFindAgain)),
            );
            if search.clicked() {
                action = Some(ChartAction::Search);
            }
            if ui
                .button(localization.text(MessageId::DialogCancel))
                .clicked()
            {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::develop::edit_presets::tests_support::synthetic_localizer;

    /// Render the canvas warning of a retained reading error, the same way
    /// `ChartTool::ui` maps it at render time.
    fn canvas_problem(localization: &Localizer, error: &ServiceError) -> String {
        let details = error.to_string();
        let args = MessageArgs::new()
            .with("kind", chart_error_kind(error))
            .with(TECHNICAL_DETAILS, details.as_str());
        localization.format(MessageId::DevelopChartProblem, &args)
    }

    /// Render the status-bar profile error of a retained error, the same way
    /// `create_chart_profile` maps it.
    fn profile_error(localization: &Localizer, error: &ServiceError) -> String {
        let (id, args) = profile_error_message(error);
        localization.format(id, &args.as_args())
    }

    #[test]
    fn a_late_search_does_not_touch_another_tool() {
        let photo = ImageId::new();
        let searching = ChartTool {
            photo: Some(photo),
            is_searching: true,
            ..ChartTool::default()
        };
        assert!(searching.waits_for(photo, CanvasTool::ColorChart));
        assert!(!searching.waits_for(photo, CanvasTool::Brush));
        assert!(!searching.waits_for(ImageId::new(), CanvasTool::ColorChart));
        assert!(!ChartTool::default().waits_for(photo, CanvasTool::ColorChart));
    }

    #[test]
    fn chart_problem_keys_are_stable_select_keys() {
        assert_eq!(chart_problem_key(ChartProblem::NotFound), "not-found");
        assert_eq!(chart_problem_key(ChartProblem::TooBright), "too-bright");
        assert_eq!(chart_problem_key(ChartProblem::TooDark), "too-dark");
        assert_eq!(chart_problem_key(ChartProblem::Unusable), "unusable");
        // Only a chart domain problem gets a domain key; any other error is
        // `other`, so an unstructured error is never mislabeled as a domain one.
        assert_eq!(
            chart_error_kind(&ServiceError::Chart(ChartProblem::TooBright)),
            "too-bright"
        );
        assert_eq!(chart_error_kind(&ServiceError::NoFaces), "other");
    }

    #[test]
    fn canvas_warning_keeps_exact_english_for_every_domain_problem() {
        let localization = Localizer::bootstrap();
        for (problem, expected) in [
            (
                ChartProblem::NotFound,
                "⚠ The chart is not in this place. Move the corners to those of the 24 color patches",
            ),
            (
                ChartProblem::TooBright,
                "⚠ The white patch is too bright to be measured. Take the photo with less exposure",
            ),
            (
                ChartProblem::TooDark,
                "⚠ The chart is too dark. Take the photo with more exposure",
            ),
            (
                ChartProblem::Unusable,
                "⚠ No profile fits to these colors. Take the photo in even light without reflections",
            ),
        ] {
            let error = ServiceError::Chart(problem);
            assert_eq!(
                canvas_problem(&localization, &error),
                expected,
                "{problem:?}"
            );
        }
    }

    #[test]
    fn profile_error_keeps_exact_english_for_every_domain_problem() {
        let localization = Localizer::bootstrap();
        // The status bar keeps the operation context and has no warning sign,
        // unlike the canvas warning above.
        for (problem, expected) in [
            (
                ChartProblem::NotFound,
                "Failed to make the profile: The chart is not in this place. Move the corners to those of the 24 color patches",
            ),
            (
                ChartProblem::TooBright,
                "Failed to make the profile: The white patch is too bright to be measured. Take the photo with less exposure",
            ),
            (
                ChartProblem::TooDark,
                "Failed to make the profile: The chart is too dark. Take the photo with more exposure",
            ),
            (
                ChartProblem::Unusable,
                "Failed to make the profile: No profile fits to these colors. Take the photo in even light without reflections",
            ),
        ] {
            let error = ServiceError::Chart(problem);
            assert_eq!(
                profile_error(&localization, &error),
                expected,
                "{problem:?}"
            );
        }
    }

    #[test]
    fn unstructured_errors_keep_the_raw_diagnostic_as_technical_details() {
        let localization = Localizer::bootstrap();
        // A deferred transparent wrapper keeps the raw diagnostic: the `other`
        // branch shows it with the warning sign on the canvas and the operation
        // context in the status bar.
        let error = ServiceError::Io(std::io::Error::other("disk failure"));
        assert_eq!(canvas_problem(&localization, &error), format!("⚠ {error}"));
        assert_eq!(
            profile_error(&localization, &error),
            format!("Failed to make the profile: {error}")
        );
        // NoFaces is now mapped, so the status bar keeps its shared mapping.
        let (id, _) = profile_error_message(&ServiceError::NoFaces);
        assert_eq!(id, MessageId::ErrorNoFaces);
    }

    #[test]
    fn non_chart_errors_keep_the_shared_structured_mapping() {
        let (id, _) = profile_error_message(&ServiceError::PhotoMissing);
        assert_eq!(id, MessageId::ErrorPhotoMissing);
    }

    #[test]
    fn a_non_english_catalog_selects_branches_by_the_stable_kind_key() {
        // The shared synthetic fixture is token-only formatting data, not a
        // translation; its color-chart entries were independently validated as
        // formatting tokens on 2026-12-28. The stable select keys, not the
        // English text, choose the branch, and the `other` branch keeps the raw
        // diagnostic verbatim.
        // Messages it does not contain fall back to English per message.
        let localization = synthetic_localizer();
        assert_eq!(localization.active_tag(), "de");
        // The same retained errors render by their stable key in the tokens.
        assert_eq!(
            canvas_problem(&localization, &ServiceError::Chart(ChartProblem::NotFound)),
            "⚠ C-not-found"
        );
        assert_eq!(
            canvas_problem(&localization, &ServiceError::Chart(ChartProblem::Unusable)),
            "⚠ C-unusable"
        );
        assert_eq!(
            profile_error(&localization, &ServiceError::Chart(ChartProblem::TooBright)),
            "C-profile-too-bright"
        );
        assert_eq!(
            profile_error(&localization, &ServiceError::Chart(ChartProblem::TooDark)),
            "C-profile-too-dark"
        );
        // A deferred transparent wrapper keeps the raw diagnostic verbatim
        // through the canvas `other` branch and the separate status-bar
        // fallback message.
        let error = ServiceError::Io(std::io::Error::other("disk failure"));
        assert_eq!(
            canvas_problem(&localization, &error),
            format!("⚠ C-other:{error}")
        );
        assert_eq!(
            profile_error(&localization, &error),
            format!("C-profile-fallback:{error}")
        );
        // NoFaces is now mapped; the fixture does not contain its message, so
        // it falls back to English per message.
        assert_eq!(
            profile_error(&localization, &ServiceError::NoFaces),
            Localizer::bootstrap().text(MessageId::ErrorNoFaces)
        );
        // A message the synthetic fixture does not contain falls back to English.
        let args = MessageArgs::new().with("name", "Test");
        assert_eq!(
            localization.format(MessageId::DevelopChartProfileMade, &args),
            Localizer::bootstrap().format(MessageId::DevelopChartProfileMade, &args)
        );
    }
}
