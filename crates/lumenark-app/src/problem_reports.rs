//! Reports about problems that users can send: the question after a crash, and the window with the
//! report. Users read it and send it themselves. The app only opens the form in their browser.

use std::io;
use std::sync::Arc;

use eframe::{egui, egui_wgpu};
use lumenark_services::{
    CrashedSession, ImageSession, ProblemFacts, ProblemLog, ReportedSession, log_graphics_card,
    problem_report,
};

use crate::app::LumenarkApp;
use crate::backup_window::local_time;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::settings::window::centered;

/// The form for bugs. The report is not a part of the address, because opening it would send it
/// before the user agrees.
const FORM: &str = "https://github.com/Apertune-Dev/Lumenark/issues/new?template=bug_report.md";
const SIZE: egui::Vec2 = egui::vec2(640.0, 360.0);

pub(crate) struct ProblemReports {
    /// `None` if it cannot be stored.
    log: Option<Arc<ProblemLog>>,
    /// The latest session that crashed, as long as its log exists.
    crash: Option<CrashedSession>,
    /// Whether to ask about that crash.
    asks: bool,
    graphics: String,
    window: Option<ReportWindow>,
}

struct ReportWindow {
    is_about_crash: bool,
    /// The user can change it.
    text: String,
    /// The report about the other session, with the changes of the user, if it was shown already.
    other: Option<String>,
    is_copied: bool,
    /// Whether it is shown for the first time, and so at its start.
    is_new: bool,
}

/// What the user chose in the window.
#[derive(Debug, PartialEq)]
enum Action {
    /// Show the report about the other session.
    Switch,
    Copy,
    CopyAndOpenForm,
}

impl ProblemReports {
    pub fn new(log: Option<Arc<ProblemLog>>) -> Self {
        let crash = log.as_ref().and_then(|log| log.last_crash());
        Self {
            log,
            asks: crash.as_ref().is_some_and(|crash| crash.is_new),
            crash,
            graphics: "none".to_string(),
            window: None,
        }
    }

    pub fn find_graphics_card(&mut self, state: Option<&egui_wgpu::RenderState>) {
        if let Some(state) = state {
            self.graphics = graphics_text(&state.adapter.get_info());
        }
        // Reports about a crash of this session have only the log.
        log_graphics_card(&self.graphics);
    }

    /// The session ends normally, so the next one does not ask about it.
    pub fn end_session(&self) {
        if let Some(log) = &self.log {
            log.end();
        }
    }

    /// Whether to ask now. The next session does not ask about the same crash again.
    fn starts_to_ask(&mut self) -> bool {
        if self.asks
            && let Some(crash) = &mut self.crash
            && crash.is_new
            && let Err(e) = crash.set_asked()
        {
            tracing::warn!(error = %e, "The next start asks about the crash again");
        }
        self.asks
    }

    /// Show the report about the current session, unless one is open, which the user can have changed.
    fn open(&mut self, facts: ProblemFacts) {
        if self.window.is_none() {
            self.show(facts, false);
        }
    }

    fn show(&mut self, facts: ProblemFacts, is_about_crash: bool) {
        let crash = self.crash.as_ref().filter(|_| is_about_crash);
        let (session, log) = match crash {
            Some(crash) => (
                ReportedSession::Crashed(crash.started),
                Some(crash.text()).transpose(),
            ),
            None => (
                ReportedSession::Current,
                self.log.as_ref().map(|log| log.text()).transpose(),
            ),
        };
        let log = log.unwrap_or_else(|e: io::Error| Some(e.to_string()));
        self.window = Some(ReportWindow {
            is_about_crash: crash.is_some(),
            text: problem_report(&facts, session, log.as_deref()),
            other: None,
            is_copied: false,
            is_new: true,
        });
    }

    /// Show the report about the other session. What the user deleted in this one stays deleted.
    fn switch(&mut self, facts: ProblemFacts) {
        let Some(shown) = self.window.take() else {
            return;
        };
        self.show(facts, !shown.is_about_crash);
        if let Some(window) = &mut self.window {
            if let Some(changed) = shown.other {
                window.text = changed;
            }
            window.other = Some(shown.text);
        }
    }
}

/// The graphics card with its driver, which most problems with it depend on.
fn graphics_text(info: &wgpu::AdapterInfo) -> String {
    let driver = [info.driver.as_str(), info.driver_info.as_str()]
        .into_iter()
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let mut text = format!("{} ({}", info.name, info.backend);
    if !driver.is_empty() {
        text.push_str(", ");
        text.push_str(&driver);
    }
    text.push(')');
    text
}

/// What is known about the open photo, without its name and place.
pub(crate) fn photo_text(session: &ImageSession) -> String {
    let path = &session.image_ref().path;
    let format = path.extension().unwrap_or_default().to_string_lossy();
    let shot = session.shot();
    let [width, height] = session.photo_size();
    [
        Some(format.to_lowercase()),
        shot.camera_maker.clone(),
        shot.camera.clone(),
        Some(format!("{width} × {height}")),
    ]
    .into_iter()
    .flatten()
    .filter(|text| !text.is_empty())
    .collect::<Vec<_>>()
    .join(", ")
}

/// Ask about a crash. Returns whether the user wants to see the report.
fn ui_question(ctx: &egui::Context, localization: &Localizer) -> Option<bool> {
    let mut answer = None;
    let modal = egui::Modal::new(egui::Id::unique("crash question")).show(ctx, |ui| {
        ui.set_width(420.0);
        ui.heading(localization.text(MessageId::CrashTitle));
        ui.add_space(4.0);
        ui.label(localization.text(MessageId::CrashText));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui
                .button(localization.text(MessageId::CrashShowReport))
                .clicked()
            {
                answer = Some(true);
            }
            if ui
                .button(localization.text(MessageId::CrashNotNow))
                .clicked()
            {
                answer = Some(false);
            }
        });
    });
    answer.or_else(|| modal.should_close().then_some(false))
}

fn ui_report(
    ui: &mut egui::Ui,
    window: &mut ReportWindow,
    crash: Option<&CrashedSession>,
    localization: &Localizer,
) -> Option<Action> {
    let mut action = None;
    ui.set_width(SIZE.x);
    ui.label(localization.text(MessageId::ReportIntroduction));
    if let Some(crash) = crash {
        ui.horizontal(|ui| {
            let time = local_time(crash.started);
            let args = MessageArgs::new().with("time", time.as_str());
            let sessions = [
                (false, localization.text(MessageId::ReportCurrentSession)),
                (
                    true,
                    localization.format(MessageId::ReportCrashedSession, &args),
                ),
            ];
            for (is_about_crash, name) in sessions {
                let is_shown = window.is_about_crash == is_about_crash;
                if ui.radio(is_shown, name).clicked() && !is_shown {
                    action = Some(Action::Switch);
                }
            }
        });
    }
    ui.add_space(4.0);
    let mut area = egui::ScrollArea::vertical()
        .id_salt("problem report")
        .max_height(SIZE.y)
        .auto_shrink(false);
    if std::mem::take(&mut window.is_new) {
        area = area.vertical_scroll_offset(0.0);
    }
    area.show(ui, |ui| {
        let text = egui::TextEdit::multiline(&mut window.text)
            .font(egui::TextStyle::Monospace)
            .desired_width(f32::INFINITY);
        if ui.add(text).changed() {
            window.is_copied = false;
        }
    });
    ui.add_space(4.0);
    ui.label(localization.text(MessageId::ReportFormHint));
    ui.horizontal(|ui| {
        let form = localization.text(MessageId::ReportCopyAndOpenForm);
        if ui.button(form).clicked() {
            action = Some(Action::CopyAndOpenForm);
        }
        if ui
            .button(localization.text(MessageId::ActionCopy))
            .clicked()
        {
            action = Some(Action::Copy);
        }
        if window.is_copied {
            ui.weak(localization.text(MessageId::ReportCopied));
        }
    });
    action
}

impl LumenarkApp {
    pub(crate) fn open_problem_report(&mut self) {
        let facts = self.problem_facts();
        self.problem_reports.open(facts);
    }

    fn problem_facts(&self) -> ProblemFacts {
        ProblemFacts {
            graphics: self.problem_reports.graphics.clone(),
            language: self.localization.active_tag().to_string(),
            photo: self.session.as_ref().map(photo_text),
        }
    }

    /// Render the question about a crash, and the report.
    pub(crate) fn ui_problem_reports(&mut self, ctx: &egui::Context) {
        let localization = self.localization.clone();
        // Saving the library is more important, and asks as well.
        if !self.backup_window.uses_catalog()
            && self.problem_reports.starts_to_ask()
            && let Some(wants_report) = ui_question(ctx, &localization)
        {
            self.problem_reports.asks = false;
            if wants_report {
                let facts = self.problem_facts();
                self.problem_reports.show(facts, true);
            }
        }

        let reports = &mut self.problem_reports;
        let Some(report) = &mut reports.window else {
            return;
        };
        let mut is_open = true;
        let window = egui::Window::new(localization.text(MessageId::ReportTitle))
            .id(egui::Id::unique("problem report"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(false);
        let action = centered(window, ctx)
            .show(ctx, |ui| {
                ui_report(ui, report, reports.crash.as_ref(), &localization)
            })
            .and_then(|response| response.inner.flatten());
        match action {
            Some(Action::Switch) => {
                let facts = self.problem_facts();
                self.problem_reports.switch(facts);
            }
            Some(action) => {
                report.is_copied = true;
                ctx.copy_text(report.text.clone());
                if action == Action::CopyAndOpenForm {
                    ctx.open_url(egui::OpenUrl::new_tab(FORM));
                }
            }
            None => {}
        }
        if !is_open {
            self.problem_reports.window = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn log(folder: &std::path::Path) -> Option<Arc<ProblemLog>> {
        Some(Arc::new(ProblemLog::start(folder).unwrap()))
    }

    #[test]
    fn a_crash_is_asked_about_once_and_can_be_reported_later() {
        let folder = tempfile::tempdir().unwrap();
        let crashed = ProblemLog::start(folder.path()).unwrap();
        drop(crashed);

        let mut reports = ProblemReports::new(log(folder.path()));
        assert!(reports.starts_to_ask());
        // In each frame until there is an answer
        assert!(reports.starts_to_ask());
        reports.end_session();

        let mut reports = ProblemReports::new(log(folder.path()));
        assert!(!reports.starts_to_ask());
        reports.show(ProblemFacts::default(), true);
        let window = reports.window.as_ref().unwrap();
        assert!(window.is_about_crash);
        assert!(window.text.contains("did not end normally"));
    }

    #[test]
    fn switching_the_session_keeps_what_the_user_changed() {
        let folder = tempfile::tempdir().unwrap();
        drop(ProblemLog::start(folder.path()).unwrap());
        let mut reports = ProblemReports::new(log(folder.path()));
        reports.show(ProblemFacts::default(), true);
        reports.window.as_mut().unwrap().text = "Without a name".into();
        reports.switch(ProblemFacts::default());
        let window = reports.window.as_mut().unwrap();
        assert!(!window.is_about_crash);
        assert!(window.text.contains("the current one"));
        window.text = "Changed, too".into();
        reports.switch(ProblemFacts::default());
        let window = reports.window.as_ref().unwrap();
        assert!(window.is_about_crash);
        assert_eq!(window.text, "Without a name");
        reports.switch(ProblemFacts::default());
        assert_eq!(reports.window.unwrap().text, "Changed, too");
    }

    #[test]
    fn the_report_has_the_log_of_this_session() {
        use std::io::Write as _;

        let folder = tempfile::tempdir().unwrap();
        let mut reports = ProblemReports::new(log(folder.path()));
        assert!(!reports.starts_to_ask());
        writeln!(reports.log.as_deref().unwrap(), "A new problem").unwrap();
        reports.show(ProblemFacts::default(), false);
        let window = reports.window.as_ref().unwrap();
        assert!(window.text.contains("A new problem"));
    }

    #[test]
    fn opening_the_report_again_keeps_what_the_user_changed() {
        let folder = tempfile::tempdir().unwrap();
        let mut reports = ProblemReports::new(log(folder.path()));
        reports.open(ProblemFacts::default());
        reports.window.as_mut().unwrap().text = "Without a name".into();
        reports.open(ProblemFacts::default());
        assert_eq!(reports.window.unwrap().text, "Without a name");
    }

    #[test]
    fn opening_a_photo_does_not_log_its_name() {
        let folder = tempfile::tempdir().unwrap();
        let photo = folder.path().join("Smith.dng");
        let original = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../lumenark-services/tests/fixtures/lens.dng"
        );
        std::fs::copy(original, &photo).unwrap();
        let problems = log(folder.path()).unwrap();
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .with_writer(problems.clone())
            .finish();
        tracing::subscriber::with_default(subscriber, || {
            lumenark_services::read_photo(&photo).unwrap();
        });
        let text = problems.text().unwrap();
        assert!(text.contains("Reading a photo"));
        assert!(!text.contains("Smith"), "{text}");
    }

    #[test]
    fn the_form_gets_nothing_from_the_report() {
        let query = FORM.split_once('?').unwrap().1;
        assert_eq!(query, "template=bug_report.md");
        let template = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../.github/ISSUE_TEMPLATE/bug_report.md"
        );
        assert!(std::path::Path::new(template).exists());
    }
}
