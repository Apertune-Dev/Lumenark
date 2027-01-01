//! Reports about problems, which users read and send themselves. Nothing here uses the network.
//!
//! [`ProblemLog`] keeps what the last sessions logged, and finds out whether one of them crashed.
//! [`problem_report`] makes a text from it that fits into a bug report. It is in English, because
//! developers read it.

use std::borrow::Cow;
use std::path::Path;

use chrono::{DateTime, Utc};

use crate::IS_DEVELOPMENT;

mod log;

pub use log::{CrashedSession, ProblemLog};

/// Takes the place of what was left out of a log.
const LEFT_OUT: &str = "[… some lines were left out …]\n";
/// Before the zoom, column, and row of a map tile in its address, which say where a photo was taken.
const MAP_SERVER: &str = "tile.openstreetmap.org/";
/// Bytes of a log in a report: its start with the version and the graphics card, and its end with
/// the problem. GitHub allows 65536 characters, and the user writes some, too.
const REPORT_START: usize = 4_000;
const REPORT_END: usize = 40_000;

/// The name of the graphics card in a log and in a report.
const GRAPHICS: &str = "Graphics card";
/// Starts what a log says about the photo that is open, which reports about a crash need.
const PHOTO: &str = "Photo from now on: ";

/// What only the frontend knows.
#[derive(Debug, Clone, Default)]
pub struct ProblemFacts {
    pub graphics: String,
    /// Tag of the language of the user interface.
    pub language: String,
    /// Format, camera, and size of the open photo, without its name.
    pub photo: Option<String>,
}

/// The session that a report is about.
#[derive(Debug, Clone, Copy)]
pub enum ReportedSession {
    Current,
    /// An earlier one that did not end normally, and when it started.
    Crashed(DateTime<Utc>),
}

/// Version, system, and processor, which both the log and the report begin with.
fn version_and_system() -> [(&'static str, String); 2] {
    let kind = if IS_DEVELOPMENT {
        " (development build)"
    } else {
        ""
    };
    let system = whoami::distro().unwrap_or_else(|_| std::env::consts::OS.to_string());
    [
        ("Version", format!("{}{kind}", env!("CARGO_PKG_VERSION"))),
        (
            "System",
            format!("{system} ({})", std::env::consts::ARCH.replace('_', "-")),
        ),
    ]
}

/// The desktop on Linux, such as `GNOME, wayland`.
fn desktop() -> Option<String> {
    let values = ["XDG_CURRENT_DESKTOP", "XDG_SESSION_TYPE"]
        .into_iter()
        .filter_map(|name| std::env::var(name).ok())
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    (!values.is_empty()).then(|| values.join(", "))
}

/// Logs the graphics card at the start of a session.
pub fn log_graphics_card(name: &str) {
    tracing::info!("{GRAPHICS}: {name}");
}

/// What the start of a log says about the session.
fn first_value<'a>(log: &'a str, name: &str) -> Option<&'a str> {
    let (_, rest) = log.split_once(&format!("{name}: "))?;
    rest.lines().next()
}

/// Logs that a photo with this format is read now. If that crashes, the format is the best clue.
pub fn log_photo_to_open(format: &str) {
    tracing::info!("{PHOTO}{format}, which was not read completely");
}

/// Logs what is known about the photo that was opened: the same as in [`ProblemFacts::photo`].
pub fn log_opened_photo(photo: &str) {
    tracing::info!("{PHOTO}{photo}");
}

/// The photo that a session opened last, according to its log.
fn last_photo(log: &str) -> Option<&str> {
    let (_, rest) = log.rsplit_once(PHOTO)?;
    rest.lines().next()
}

/// The text for a bug report. `log` is the whole log of the session, if there is one.
pub fn problem_report(facts: &ProblemFacts, session: ReportedSession, log: Option<&str>) -> String {
    let mut rows = version_and_system().to_vec();
    rows.push((GRAPHICS, facts.graphics.clone()));
    if let (ReportedSession::Crashed(_), Some(log)) = (session, log) {
        // Lumenark or the driver can be another version since then.
        for (name, value) in &mut rows {
            if let Some(logged) = first_value(log, name) {
                *value = logged.to_string();
            }
        }
    }
    rows.extend(desktop().map(|desktop| ("Desktop", desktop)));
    rows.push(("Language", facts.language.clone()));
    rows.extend(match session {
        ReportedSession::Current => facts.photo.clone().map(|photo| ("Open photo", photo)),
        ReportedSession::Crashed(_) => log
            .and_then(last_photo)
            .map(|photo| ("Last photo", photo.to_string())),
    });
    rows.push((
        "Session",
        match session {
            ReportedSession::Current => "the current one".to_string(),
            ReportedSession::Crashed(start) => format!(
                "did not end normally, started {} UTC",
                start.format("%Y-%m-%d %H:%M")
            ),
        },
    ));
    let mut report = String::new();
    for (name, value) in rows {
        report.push_str(&format!("- **{name}:** {value}\n"));
    }
    let log = log.unwrap_or("There is no log\n");
    let log = shortened(log, REPORT_START, REPORT_END);
    // Four of them, because a log can contain three.
    report.push_str(&format!("\n````text\n{}\n````\n", log.trim_end()));
    let home = directories::BaseDirs::new().map(|folders| folders.home_dir().to_path_buf());
    // First, because the name of a user can be a number, too.
    let report = without_map_areas(&report);
    without_user(&report, home.as_deref(), whoami::username().ok().as_deref())
}

/// Hides which areas a map was asked for. Libraries log that if the server cannot be reached.
fn without_map_areas(text: &str) -> String {
    let mut parts = text.split(MAP_SERVER);
    let mut result = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let rest = part.trim_start_matches(|c: char| c.is_ascii_digit() || c == '/');
        result.push_str(MAP_SERVER);
        result.push_str("<area>");
        result.push_str(rest);
    }
    result
}

/// The start and the end of a log, in whole lines.
fn shortened(log: &str, start: usize, end: usize) -> Cow<'_, str> {
    if log.len() <= start + end {
        return Cow::Borrowed(log);
    }
    let head = &log[..log.floor_char_boundary(start)];
    let head = head.rfind('\n').map_or("", |last| &head[..=last]);
    let tail = &log[log.ceil_char_boundary(log.len() - end)..];
    // A single line that is longer than the limit is cut.
    let tail = tail
        .split_once('\n')
        .map_or(tail, |(_, rest)| if rest.is_empty() { tail } else { rest });
    Cow::Owned(format!("{head}{LEFT_OUT}{tail}"))
}

/// Hides the home folder and the name of the user in paths.
fn without_user(text: &str, home: Option<&Path>, user: Option<&str>) -> String {
    let mut text = text.to_string();
    if let Some(home) = home.and_then(Path::to_str)
        // Not for a user whose home is the whole drive.
        && home.len() > 3
    {
        // Backslashes are doubled where a path was logged with quotes.
        for home in [home.replace('\\', "\\\\"), home.to_string()] {
            text = replace_name(&text, &home, "~", |_| true);
        }
    }
    // Drives are in folders like `/run/media/<user>/`.
    if let Some(user) = user.filter(|user| !user.is_empty()) {
        text = replace_name(&text, user, "<user>", |before| {
            before.ends_with(['/', '\\'])
        });
    }
    text
}

/// Replaces a name, but not the start of a longer one.
fn replace_name(text: &str, name: &str, with: &str, fits: impl Fn(&str) -> bool) -> String {
    let mut result = String::with_capacity(text.len());
    let mut done = 0;
    for (position, _) in text.match_indices(name) {
        let after = text[position + name.len()..].chars().next();
        let ends = after.is_none_or(|c| !(c.is_alphanumeric() || matches!(c, '-' | '_')));
        if ends && fits(&text[..position]) {
            result.push_str(&text[done..position]);
            result.push_str(with);
            done = position + name.len();
        }
    }
    result.push_str(&text[done..]);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_has_what_developers_need() {
        let facts = ProblemFacts {
            graphics: "Radeon RX 7900 (Vulkan)".into(),
            language: "de".into(),
            photo: Some("cr3, Canon EOS R5, 8192 × 5464".into()),
        };
        let report = problem_report(&facts, ReportedSession::Current, Some("first\nlast\n"));
        for part in [
            env!("CARGO_PKG_VERSION"),
            "- **System:** ",
            "- **Graphics card:** Radeon RX 7900 (Vulkan)\n",
            "- **Language:** de\n",
            "- **Open photo:** cr3, Canon EOS R5, 8192 × 5464\n",
            "- **Session:** the current one\n",
            "\n````text\nfirst\nlast\n````\n",
        ] {
            assert!(report.contains(part), "{part:?} is missing in {report}");
        }
    }

    #[test]
    fn a_report_says_that_the_session_crashed() {
        let start = "2027-01-01T08:33:00Z".parse().unwrap();
        let session = ReportedSession::Crashed(start);
        let report = problem_report(&ProblemFacts::default(), session, None);
        assert!(report.contains("did not end normally, started 2027-01-01 08:33 UTC"));
        assert!(report.contains("There is no log"));
        assert!(!report.contains("Last photo"));
    }

    #[test]
    fn a_report_about_a_crash_has_its_photo_and_not_the_current_one() {
        let facts = ProblemFacts {
            photo: Some("jpg, 10 × 10".into()),
            ..Default::default()
        };
        // Also if the line itself is left out
        let log = format!(
            "{PHOTO}nef, 1 × 1\n{PHOTO}cr3, Canon EOS R5, 8192 × 5464\n{}",
            "a line\n".repeat(20_000)
        );
        let session = ReportedSession::Crashed(Utc::now());
        let report = problem_report(&facts, session, Some(&log));
        assert!(report.contains("- **Last photo:** cr3, Canon EOS R5, 8192 × 5464\n"));
        assert!(!report.contains("10 × 10"));
    }

    #[test]
    fn a_report_about_a_crash_has_the_version_and_graphics_card_of_then() {
        let facts = ProblemFacts {
            graphics: "New card".into(),
            ..Default::default()
        };
        let log = "Version: 0.9.0\nSystem: Fedora 44\nINFO app: Graphics card: Old card\n";
        let session = ReportedSession::Crashed(Utc::now());
        let report = problem_report(&facts, session, Some(log));
        for row in [
            "Version:** 0.9.0",
            "System:** Fedora 44",
            "card:** Old card",
        ] {
            assert!(report.contains(row), "{row:?} is missing in {report}");
        }
        // The session can end before it knows them.
        let report = problem_report(&facts, session, Some("PANIC\n"));
        assert!(report.contains("card:** New card"));
    }

    #[test]
    fn a_report_fits_into_an_issue() {
        let log = format!(
            "Graphics card\n{}The crash\n",
            "ü long line\n".repeat(50_000)
        );
        let report = problem_report(
            &ProblemFacts::default(),
            ReportedSession::Current,
            Some(&log),
        );
        assert!(report.chars().count() < 60_000);
        assert!(report.contains("Graphics card\n"));
        assert!(report.contains(LEFT_OUT));
        assert!(report.contains("The crash\n````"));
    }

    #[test]
    fn logs_are_shortened_in_whole_lines() {
        assert_eq!(shortened("a\nb\n", 2, 2), "a\nb\n");
        let log = "first\nsecond\nthird\nfourth\n";
        assert_eq!(shortened(log, 8, 9), format!("first\n{LEFT_OUT}fourth\n"));
        // Nothing is lost completely because its line is too long.
        assert_eq!(shortened("äöüäöü", 1, 5), format!("{LEFT_OUT}öü"));
        assert_eq!(shortened("aaaaaaaaa\n", 1, 3), format!("{LEFT_OUT}aa\n"));
    }

    #[test]
    fn a_report_does_not_say_where_a_photo_was_taken() {
        let log = "WARN walkers::io::fetch: Fetch error: Cache error: error sending request for \
            url (https://tile.openstreetmap.org/12/2331/1184.png)\nconnect to \
            tile.openstreetmap.org:443\n(https://tile.openstreetmap.org/3/7/4.png)\n";
        let facts = ProblemFacts::default();
        let sessions = [
            ReportedSession::Current,
            ReportedSession::Crashed(Utc::now()),
        ];
        for session in sessions {
            let report = problem_report(&facts, session, Some(log));
            assert!(report.contains("url (https://tile.openstreetmap.org/<area>.png)\nconnect"));
            assert!(report.contains("org:443\n(https://tile.openstreetmap.org/<area>.png)\n"));
            assert!(!report.contains("2331") && !report.contains("/7/4"));
        }
    }

    #[test]
    fn the_name_of_the_user_is_hidden() {
        let clean = |text, home| without_user(text, Some(Path::new(home)), Some("ann"));
        assert_eq!(
            clean(
                "/home/ann/a.cr3 \"/home/ann\" /run/media/ann/CARD",
                "/home/ann"
            ),
            "~/a.cr3 \"~\" /run/media/<user>/CARD"
        );
        // Other names that begin with it, and words that are not in a path
        let other = "/home/anna/a.cr3 /home/ann-old planning ann";
        assert_eq!(clean(other, "/home/ann"), other);
        assert_eq!(
            clean(
                r#"C:\Users\ann\a.cr3 "C:\\Users\\ann\\a.cr3""#,
                r"C:\Users\ann"
            ),
            r#"~\a.cr3 "~\\a.cr3""#
        );
        assert_eq!(clean("/a /b", "/"), "/a /b");
    }
}
