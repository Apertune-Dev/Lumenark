//! The signs for the state of a shared project. Each has another shape, so nobody needs to tell
//! colors apart.

use eframe::egui::{self, Color32, Rect, Sense, Stroke, Vec2, pos2, vec2};
use lumenark_catalog::{SharedCounts, SharedProject};
use lumenark_services::{ProjectState, WatchStatus};

use crate::localization::{Localizer, MessageArgs, MessageId, TECHNICAL_DETAILS};

pub(crate) const SIGN_SIZE: Vec2 = vec2(20.0, 14.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sign {
    Synced,
    /// Sends or receives, or is about to.
    Busy,
    /// The Hub is off or cannot be reached.
    Off,
    /// The user has to decide or do something.
    Attention,
}

impl Sign {
    /// The message of the accessible name of the sign.
    fn name_id(self) -> MessageId {
        match self {
            Self::Synced => MessageId::LibrarySignSynced,
            Self::Busy => MessageId::LibrarySignBusy,
            Self::Off => MessageId::LibrarySignOff,
            Self::Attention => MessageId::LibrarySignAttention,
        }
    }
}

/// `status` is `None` while the Hub is off. Problems are raw service texts.
pub(super) fn sign_of(
    project: &SharedProject,
    counts: SharedCounts,
    status: Option<&WatchStatus>,
    localization: &Localizer,
) -> (Sign, String) {
    if project.has_ended {
        return (
            Sign::Attention,
            localization.text(MessageId::LibrarySignEnded),
        );
    }
    if counts.conflicts > 0 {
        let text = match counts.conflicts {
            1 => localization.text(MessageId::LibrarySignConflictOne),
            count => {
                let args = MessageArgs::new().with("count", count);
                localization.format(MessageId::LibrarySignConflicts, &args)
            }
        };
        return (Sign::Attention, text);
    }
    if counts.refused > 0 {
        let args = MessageArgs::new().with("count", counts.refused);
        let text = localization.format(MessageId::LibrarySignRefused, &args);
        return (Sign::Attention, text);
    }
    if counts.too_new > 0 {
        return (
            Sign::Attention,
            localization.text(MessageId::LibrarySignTooNew),
        );
    }
    // The suffix about photos or folders that wait for being sent.
    let (waiting_kind, waiting) = match counts.waiting {
        0 => ("zero", 0),
        1 => ("one", 1),
        count => ("many", count),
    };
    let with_waiting = |id: MessageId, problem: Option<&str>| {
        let mut args = MessageArgs::new()
            .with("waiting-kind", waiting_kind)
            .with("waiting", waiting);
        if let Some(problem) = problem {
            args = args.with("problem", problem);
        }
        localization.format(id, &args)
    };
    let Some(status) = status else {
        let text = with_waiting(MessageId::LibrarySignHubOff, None);
        return (Sign::Off, text);
    };
    if let Some(problem) = &status.problem {
        let sign = if status.has_stopped {
            Sign::Attention
        } else {
            Sign::Off
        };
        let problem = problem.to_string();
        let text = with_waiting(MessageId::LibrarySignProblem, Some(&problem));
        return (sign, text);
    }
    if let Some(problem) = &status.file_problem {
        let text = with_waiting(MessageId::LibrarySignProblem, Some(problem));
        return (Sign::Attention, text);
    }
    if let Some(problem) = status.trash_problems.get(&project.id) {
        let problem_args = crate::app::trash_problem_args(problem);
        let args = MessageArgs::new()
            .with("problem-kind", problem_args.key)
            .with("problem-path", problem_args.path.as_str())
            .with("problem-other", problem_args.other.as_str())
            .with("problem-catalog-id", problem_args.catalog_id.as_str())
            .with(TECHNICAL_DETAILS, problem_args.details.as_str());
        let text = localization.format(MessageId::LibrarySignTrashProblem, &args);
        return (Sign::Attention, text);
    }
    match status.projects.get(&project.id) {
        Some(ProjectState::Failed(problem)) => {
            let text = with_waiting(MessageId::LibrarySignProblem, Some(problem));
            (Sign::Attention, text)
        }
        Some(ProjectState::Synced) if counts.waiting == 0 && counts.files > 0 => {
            let args = MessageArgs::new().with("count", counts.files);
            let text = localization.format(MessageId::LibrarySignWaitingFiles, &args);
            (Sign::Busy, text)
        }
        Some(ProjectState::Synced) if counts.waiting == 0 => {
            let time = project
                .synced_at
                .map(|time| time.with_timezone(&chrono::Local));
            let time = time.map(|time| time.format("%Y-%m-%d %H:%M").to_string());
            let args = MessageArgs::new()
                .with("time-kind", if time.is_some() { "nonzero" } else { "zero" })
                .with("time", time.as_deref().unwrap_or(""));
            let text = localization.format(MessageId::LibrarySignSyncedTime, &args);
            (Sign::Synced, text)
        }
        _ => {
            let text = with_waiting(MessageId::LibrarySignSyncing, None);
            (Sign::Busy, text)
        }
    }
}

/// Render a sign at a place that is already part of the layout. The mark in it has the color
/// `background`.
pub(crate) fn ui_sign(
    ui: &egui::Ui,
    rect: Rect,
    id: egui::Id,
    (sign, text): (Sign, &str),
    [color, background]: [Color32; 2],
    localization: &Localizer,
) -> egui::Response {
    let response = ui.interact(rect, id, Sense::click());
    let painter = ui.painter_at(rect.expand(1.0));
    let place = |x: f32, y: f32| pos2(rect.left() + x, rect.top() + y);
    for (x, y, radius) in [(5.0, 9.0, 4.5), (10.0, 6.0, 5.5), (15.0, 9.0, 4.5)] {
        painter.circle_filled(place(x, y), radius, color);
    }
    let base = Rect::from_min_max(place(5.0, 8.0), place(15.0, 13.5));
    painter.rect_filled(base, 0.0, color);
    let line = |points: &[(f32, f32)], width: f32, color: Color32| {
        let points = points.iter().map(|(x, y)| place(*x, *y)).collect();
        painter.line(points, Stroke::new(width, color));
    };
    match sign {
        Sign::Synced => line(&[(6.5, 8.0), (9.0, 10.5), (13.5, 5.0)], 1.6, background),
        Sign::Busy => {
            line(&[(7.5, 11.5), (7.5, 4.5)], 1.3, background);
            line(&[(5.5, 6.8), (7.5, 4.5), (9.5, 6.8)], 1.3, background);
            line(&[(12.5, 4.0), (12.5, 11.5)], 1.3, background);
            line(&[(10.5, 9.2), (12.5, 11.5), (14.5, 9.2)], 1.3, background);
        }
        Sign::Off => {
            line(&[(3.0, 1.0), (17.0, 13.5)], 4.0, background);
            line(&[(3.0, 1.0), (17.0, 13.5)], 1.5, color);
        }
        Sign::Attention => {
            line(&[(10.0, 3.0), (10.0, 8.5)], 2.0, background);
            painter.circle_filled(place(10.0, 11.3), 1.2, background);
        }
    }
    response.widget_info(|| {
        let name = localization.text(sign.name_id());
        egui::WidgetInfo::labeled(egui::Role::Button, true, name)
    });
    response.on_hover_text(text)
}

#[cfg(test)]
mod tests {
    use lumenark_core::{FolderId, MemberRights};
    use lumenark_services::HubError;
    use uuid::Uuid;

    use super::*;

    #[test]
    fn test_signs() {
        let localization = Localizer::bootstrap();
        let project = SharedProject {
            id: Uuid::new_v4(),
            server: "https://hub.example.com".into(),
            folder: FolderId(1),
            rights: MemberRights::Edit,
            deletes_files: false,
            has_originals: true,
            cursor: 0,
            has_ended: false,
            synced_at: None,
        };
        let sign = |counts, status: Option<&WatchStatus>| {
            sign_of(&project, counts, status, &localization).0
        };
        let none = SharedCounts::default();
        let mut status = WatchStatus::default();
        assert_eq!(sign(none, None), Sign::Off);
        assert_eq!(sign(none, Some(&status)), Sign::Busy);
        status.projects.insert(project.id, ProjectState::Synced);
        assert_eq!(sign(none, Some(&status)), Sign::Synced);
        let waiting = SharedCounts { waiting: 2, ..none };
        assert_eq!(sign(waiting, Some(&status)), Sign::Busy);
        assert!(
            sign_of(&project, waiting, None, &localization)
                .1
                .contains("2 photos or folders")
        );

        let files = SharedCounts { files: 1, ..none };
        assert_eq!(sign(files, Some(&status)), Sign::Busy);
        status.file_problem = Some("The disk is full".into());
        assert_eq!(sign(none, Some(&status)), Sign::Attention);
        status.file_problem = None;

        // A decision is possible without the Hub.
        let conflict = SharedCounts {
            conflicts: 1,
            ..waiting
        };
        assert_eq!(sign(conflict, None), Sign::Attention);
        status.problem = Some(HubError::NotFound);
        assert_eq!(sign(none, Some(&status)), Sign::Off);
        status.has_stopped = true;
        assert_eq!(sign(none, Some(&status)), Sign::Attention);
        let ended = SharedProject {
            has_ended: true,
            ..project.clone()
        };
        assert_eq!(
            sign_of(&ended, none, None, &localization).0,
            Sign::Attention
        );
    }
}
