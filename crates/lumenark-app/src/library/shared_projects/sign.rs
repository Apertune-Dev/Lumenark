//! The signs for the state of a shared project. Each has another shape, so nobody needs to tell
//! colors apart.

use eframe::egui::{self, Color32, Rect, Sense, Stroke, Vec2, pos2, vec2};
use lumenark_catalog::{SharedCounts, SharedProject};
use lumenark_services::{ProjectState, WatchStatus};

use crate::library::view::photo_count;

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
    fn name(self) -> &'static str {
        match self {
            Self::Synced => "Shared, synced",
            Self::Busy => "Shared, syncing",
            Self::Off => "Shared, offline",
            Self::Attention => "Shared, needs attention",
        }
    }
}

fn things(count: usize) -> String {
    match count {
        1 => "One change".into(),
        count => format!("{count} changes"),
    }
}

/// `status` is `None` while the Hub is off.
pub(super) fn sign_of(
    project: &SharedProject,
    counts: SharedCounts,
    status: Option<&WatchStatus>,
) -> (Sign, String) {
    if project.has_ended {
        let text = "You have no access to this project any more. It stays on this computer until you \
                    delete it";
        return (Sign::Attention, text.into());
    }
    if counts.conflicts > 0 {
        let text = match counts.conflicts {
            1 => "You and somebody else changed the same value. Click to decide".into(),
            count => format!("You and others changed the same {count} values. Click to decide"),
        };
        return (Sign::Attention, text);
    }
    if counts.refused > 0 {
        let text = format!(
            "The Hub did not accept {}",
            things(counts.refused).to_lowercase()
        );
        return (Sign::Attention, text);
    }
    if counts.too_new > 0 {
        let text = "Somebody edited photos with a newer version of Lumenark. Update it to see them";
        return (Sign::Attention, text.into());
    }
    let waiting = match counts.waiting {
        0 => String::new(),
        1 => ". One photo or folder waits for being sent".into(),
        count => format!(". {count} photos or folders wait for being sent"),
    };
    let Some(status) = status else {
        let text = format!("The Lumenark Hub is off, or this project is on another one{waiting}");
        return (Sign::Off, text);
    };
    if let Some(problem) = &status.problem {
        let sign = if status.has_stopped {
            Sign::Attention
        } else {
            Sign::Off
        };
        return (sign, format!("{problem}{waiting}"));
    }
    if let Some(problem) = &status.file_problem {
        return (Sign::Attention, format!("{problem}{waiting}"));
    }
    if let Some(problem) = status.trash_problems.get(&project.id) {
        let text = format!("Somebody removed photos for everyone, but {problem}");
        return (Sign::Attention, text);
    }
    match status.projects.get(&project.id) {
        Some(ProjectState::Failed(problem)) => (Sign::Attention, format!("{problem}{waiting}")),
        Some(ProjectState::Synced) if counts.waiting == 0 && counts.files > 0 => {
            let photos = photo_count(counts.files);
            let text = format!("Shared. Waiting for the files of {photos} from another computer");
            (Sign::Busy, text)
        }
        Some(ProjectState::Synced) if counts.waiting == 0 => {
            let time = project
                .synced_at
                .map(|time| time.with_timezone(&chrono::Local));
            let time = time.map(|time| time.format(", last at %Y-%m-%d %H:%M").to_string());
            let time = time.unwrap_or_default();
            (Sign::Synced, format!("Shared. Everything is synced{time}"))
        }
        _ => (Sign::Busy, format!("Shared. Syncing{waiting}")),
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
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, sign.name()));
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
        let sign = |counts, status: Option<&WatchStatus>| sign_of(&project, counts, status).0;
        let none = SharedCounts::default();
        let mut status = WatchStatus::default();
        assert_eq!(sign(none, None), Sign::Off);
        assert_eq!(sign(none, Some(&status)), Sign::Busy);
        status.projects.insert(project.id, ProjectState::Synced);
        assert_eq!(sign(none, Some(&status)), Sign::Synced);
        let waiting = SharedCounts { waiting: 2, ..none };
        assert_eq!(sign(waiting, Some(&status)), Sign::Busy);
        assert!(
            sign_of(&project, waiting, None)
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
        assert_eq!(sign_of(&ended, none, None).0, Sign::Attention);
    }
}
