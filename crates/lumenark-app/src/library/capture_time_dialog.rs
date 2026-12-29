//! Dialog to correct when the selected photos were taken.

use chrono::{NaiveDateTime, TimeDelta};
use eframe::egui;
use lumenark_core::{
    CaptureTimeProvenance, ImageId, ImageRef, format_utc_offset, parse_utc_offset,
};
use lumenark_services::{Library, NewTime, TimeChange};

use crate::app::LumenarkApp;
use crate::library::view::paint_texture;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::thumbnail_textures::ThumbnailTextures;

/// How many photos the preview shows.
const PREVIEW_ROWS: usize = 5;
const FORMAT: &str = "%Y-%m-%d %H:%M:%S";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Move,
    Align,
    Offset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DialogChange {
    Time(TimeChange),
    Offset(Option<i32>),
    Reset,
}

pub(crate) struct TimeDialog {
    ids: Vec<ImageId>,
    mode: Mode,
    is_earlier: bool,
    /// Days, hours, minutes, and seconds.
    amount: [i64; 4],
    /// Index of the photo whose exact time the user enters.
    photo: usize,
    exact: String,
    offset: String,
}

impl TimeDialog {
    fn new(library: &Library, ids: Vec<ImageId>, current: Option<ImageId>) -> Self {
        let photo = ids.iter().position(|id| Some(*id) == current);
        let mut dialog = Self {
            ids,
            mode: Mode::Move,
            is_earlier: false,
            amount: [0; 4],
            photo: photo.unwrap_or(0),
            exact: String::new(),
            offset: String::new(),
        };
        dialog.reset_exact(library);
        dialog.reset_offset(library);
        dialog
    }

    fn reset_exact(&mut self, library: &Library) {
        let id = self.ids.get(self.photo);
        let time = id.and_then(|id| library.image(*id)?.captured_at);
        self.exact = time.map(format_time).unwrap_or_default();
    }

    fn reset_offset(&mut self, library: &Library) {
        let offset = self
            .ids
            .get(self.photo)
            .and_then(|id| library.image(*id))
            .and_then(|image| image.capture_time_details.as_ref())
            .and_then(|details| details.offset_seconds);
        self.offset = offset.and_then(format_utc_offset).unwrap_or_default();
    }

    /// `None` while the user has not entered a valid one.
    fn change(&self) -> Option<DialogChange> {
        match self.mode {
            Mode::Move => {
                let [days, hours, minutes, seconds] = self.amount;
                let seconds = ((days * 24 + hours) * 60 + minutes) * 60 + seconds;
                let sign = if self.is_earlier { -1 } else { 1 };
                Some(DialogChange::Time(TimeChange::Move(TimeDelta::seconds(
                    sign * seconds,
                ))))
            }
            Mode::Align => Some(DialogChange::Time(TimeChange::Align {
                photo: *self.ids.get(self.photo)?,
                time: parse_time(&self.exact)?,
            })),
            Mode::Offset => {
                let text = self.offset.trim();
                if text.is_empty() {
                    Some(DialogChange::Offset(None))
                } else {
                    parse_utc_offset(text).map(|offset| DialogChange::Offset(Some(offset)))
                }
            }
        }
    }

    /// Returns the change if the user confirmed it, and whether the dialog is done.
    fn ui(
        &mut self,
        ctx: &egui::Context,
        library: &Library,
        thumbnails: &ThumbnailTextures,
        localization: &Localizer,
    ) -> (Option<DialogChange>, bool) {
        let mut confirmed = None;
        let mut is_done = false;
        let modal = egui::Modal::new(egui::Id::unique("capture time")).show(ctx, |ui| {
            ui.set_width(440.0);
            let args = MessageArgs::new().with("count", self.ids.len());
            ui.heading(localization.format(MessageId::LibraryCaptureTimeTitle, &args));
            ui.weak(localization.text(MessageId::LibraryCaptureTimeOriginalsStay));
            ui.add_space(8.0);
            self.ui_amount(ui, localization);
            ui.add_space(4.0);
            self.ui_exact(ui, library, thumbnails, localization);
            ui.add_space(4.0);
            self.ui_offset(ui, localization);
            ui.add_space(8.0);
            ui.separator();

            let change = self.change();
            let mut count = 0;
            match change {
                Some(DialogChange::Time(change)) => {
                    let times = library.preview_times(&self.ids, change);
                    let changed = |time: &&NewTime| time.new.is_some() && time.new != time.old;
                    count = times.iter().filter(changed).count();
                    self.ui_preview(ui, library, &times, localization);
                }
                Some(DialogChange::Offset(offset)) => {
                    ui.weak(localization.text(MessageId::LibraryCaptureTimeLocalUnchanged));
                    let offset_text = offset
                        .and_then(format_utc_offset)
                        .unwrap_or_else(|| localization.text(MessageId::LibraryUnknown));
                    let args = MessageArgs::new().with("offset", offset_text.as_str());
                    ui.label(localization.format(MessageId::LibraryNewUtcOffset, &args));
                    count = self
                        .ids
                        .iter()
                        .filter(|id| {
                            library.image(**id).is_some_and(|image| {
                                if image.captured_at.is_none() {
                                    return false;
                                }
                                let details = image.capture_time_details.as_ref();
                                let current = details.and_then(|details| details.offset_seconds);
                                current != offset
                                    || details.is_some_and(|details| details.zone_name.is_some())
                            })
                        })
                        .count();
                }
                Some(DialogChange::Reset) => {
                    ui.label(localization.text(MessageId::LibraryCaptureTimeRestoreOriginal));
                    count = self
                        .ids
                        .iter()
                        .filter(|id| has_original(library, **id))
                        .count();
                }
                None => {
                    let message = if self.mode == Mode::Offset {
                        localization.text(MessageId::LibraryCaptureTimeOffsetError)
                    } else {
                        localization.text(MessageId::LibraryCaptureTimeExactError)
                    };
                    ui.colored_label(ui.visuals().error_fg_color, message);
                }
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let accept = ui.add_enabled(
                    count > 0,
                    egui::Button::new(localization.text(MessageId::ActionChange)),
                );
                if accept.clicked() {
                    confirmed = change;
                    is_done = true;
                }
                let can_reset = self.ids.iter().any(|id| has_original(library, *id));
                if ui
                    .add_enabled(
                        can_reset,
                        egui::Button::new(localization.text(MessageId::LibraryResetToOriginal)),
                    )
                    .clicked()
                {
                    confirmed = Some(DialogChange::Reset);
                    is_done = true;
                }
                is_done |= ui
                    .button(localization.text(MessageId::DialogCancel))
                    .clicked();
            });
        });
        (confirmed, is_done || modal.should_close())
    }

    fn ui_amount(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        ui.radio_value(
            &mut self.mode,
            Mode::Move,
            localization.text(MessageId::LibraryMoveByAmount),
        )
        .on_hover_text(localization.text(MessageId::LibraryMoveByAmountHint));
        ui.indent("amount", |ui| {
            ui.horizontal(|ui| {
                let mut is_changed = false;
                for (is_earlier, name) in [
                    (false, MessageId::LibraryLater),
                    (true, MessageId::LibraryEarlier),
                ] {
                    let button = ui.selectable_value(
                        &mut self.is_earlier,
                        is_earlier,
                        localization.text(name),
                    );
                    is_changed |= button.clicked();
                }
                let units = [
                    (" d", 36_500, MessageId::LibraryDays),
                    (" h", 23, MessageId::LibraryHours),
                    (" min", 59, MessageId::LibraryMinutes),
                    (" s", 59, MessageId::LibrarySeconds),
                ];
                for (value, (suffix, max, name)) in self.amount.iter_mut().zip(units) {
                    let field = egui::DragValue::new(value).range(0..=max).suffix(suffix);
                    let field = ui
                        .add(field.speed(0.1))
                        .on_hover_text(localization.text(name));
                    is_changed |= field.changed();
                }
                if is_changed {
                    self.mode = Mode::Move;
                }
            });
        });
    }

    fn ui_exact(
        &mut self,
        ui: &mut egui::Ui,
        library: &Library,
        thumbnails: &ThumbnailTextures,
        localization: &Localizer,
    ) {
        ui.radio_value(
            &mut self.mode,
            Mode::Align,
            localization.text(MessageId::LibraryExactTimeOfPhoto),
        )
        .on_hover_text(localization.text(MessageId::LibraryExactTimeHint));
        ui.indent("exact", |ui| {
            if self.ids.len() > 1 {
                ui.weak(localization.text(MessageId::LibraryOthersMoveSame));
            }
            ui.horizontal(|ui| {
                let size = egui::vec2(96.0, 64.0);
                let (area, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                let id = self.ids.get(self.photo);
                if let Some(texture) = id.and_then(|id| thumbnails.get(*id)) {
                    paint_texture(ui.painter(), texture, area, egui::Color32::WHITE);
                }
                ui.vertical(|ui| {
                    self.ui_photo_choice(ui, library, localization);
                    let is_valid = parse_time(&self.exact).is_some();
                    let mut field = egui::TextEdit::singleline(&mut self.exact)
                        .hint_text("2025-12-31 18:30:00")
                        .desired_width(150.0);
                    if !is_valid {
                        field = field.text_color(ui.visuals().error_fg_color);
                    }
                    let field = ui.add(field);
                    if field
                        .on_hover_text(
                            localization.text(MessageId::LibraryYearMonthDayHoursMinutes),
                        )
                        .changed()
                    {
                        self.mode = Mode::Align;
                    }
                });
            });
        });
    }

    fn ui_offset(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        ui.radio_value(
            &mut self.mode,
            Mode::Offset,
            localization.text(MessageId::LibraryChangeUtcOffset),
        )
        .on_hover_text(localization.text(MessageId::LibraryChangeUtcOffsetHint));
        ui.indent("offset", |ui| {
            ui.weak(localization.text(MessageId::LibraryOffsetEmptyHint));
            let is_valid =
                self.offset.trim().is_empty() || parse_utc_offset(&self.offset).is_some();
            let mut field = egui::TextEdit::singleline(&mut self.offset)
                .hint_text("+02:00")
                .desired_width(100.0);
            if !is_valid {
                field = field.text_color(ui.visuals().error_fg_color);
            }
            if ui.add(field).changed() {
                self.mode = Mode::Offset;
            }
            if self.ids.len() > 1 {
                ui.weak(localization.text(MessageId::LibrarySameOffsetAll));
            }
        });
    }

    fn ui_photo_choice(&mut self, ui: &mut egui::Ui, library: &Library, localization: &Localizer) {
        let mut photo = self.photo;
        ui.horizontal(|ui| {
            if self.ids.len() > 1 {
                let previous = ui.add_enabled(photo > 0, egui::Button::new("⏴"));
                if previous
                    .on_hover_text(localization.text(MessageId::LibraryPreviousPhotoHint))
                    .clicked()
                {
                    photo -= 1;
                }
                let has_next = photo + 1 < self.ids.len();
                let next = ui.add_enabled(has_next, egui::Button::new("⏵"));
                if next
                    .on_hover_text(localization.text(MessageId::LibraryNextPhotoHint))
                    .clicked()
                {
                    photo += 1;
                }
            }
            let name = self.ids.get(self.photo).map(|id| name_of(library, *id));
            ui.add(egui::Label::new(name.unwrap_or_default()).truncate());
        });
        if photo != self.photo {
            self.photo = photo;
            self.mode = Mode::Align;
            self.reset_exact(library);
            self.reset_offset(library);
        }
    }

    fn ui_preview(
        &self,
        ui: &mut egui::Ui,
        library: &Library,
        times: &[NewTime],
        localization: &Localizer,
    ) {
        // The photo with the exact time comes first, because the user looks at it.
        let is_exact = |time: &&NewTime| {
            self.mode == Mode::Align && self.ids.get(self.photo) == Some(&time.photo)
        };
        let first = times.iter().filter(is_exact);
        let others = times.iter().filter(|time| !is_exact(time));
        egui::Grid::new("new times")
            .num_columns(3)
            .spacing([16.0, 4.0])
            .show(ui, |ui| {
                for title in [
                    MessageId::LibraryPhoto,
                    MessageId::LibraryNow,
                    MessageId::LibraryNew,
                ] {
                    ui.weak(localization.text(title));
                }
                ui.end_row();
                for time in first.chain(others).take(PREVIEW_ROWS) {
                    ui.scope(|ui| {
                        ui.set_max_width(120.0);
                        let name = name_of(library, time.photo);
                        ui.add(egui::Label::new(name).truncate());
                    });
                    let unknown = localization.text(MessageId::LibraryUnknown);
                    ui.label(time.old.map_or(unknown, format_time));
                    let stays = localization.text(MessageId::LibraryStaysAsItIs);
                    ui.label(time.new.map_or(stays, format_time));
                    ui.end_row();
                }
            });
        if times.len() > PREVIEW_ROWS {
            let args = MessageArgs::new().with("count", times.len() - PREVIEW_ROWS);
            ui.weak(localization.format(MessageId::LibraryAndMore, &args));
        }
        let kept = times.iter().filter(|time| time.new.is_none()).count();
        if kept > 0 {
            let args = MessageArgs::new().with("count", kept);
            ui.colored_label(
                ui.visuals().warn_fg_color,
                localization.format(MessageId::LibraryNoTimeToChange, &args),
            );
        }
    }
}

fn has_original(library: &Library, id: ImageId) -> bool {
    library.image(id).is_some_and(|image| {
        image
            .capture_time_details
            .as_ref()
            .is_some_and(|details| details.original.is_some())
    })
}

fn name_of(library: &Library, id: ImageId) -> String {
    let image = library.image(id);
    image
        .map(|image| image.filename.clone())
        .unwrap_or_default()
}

/// The stable select key of a capture-time provenance for the description
/// message. This is a stable identifier, not display text.
fn provenance_kind_key(provenance: CaptureTimeProvenance) -> &'static str {
    match provenance {
        CaptureTimeProvenance::Exif => "exif",
        CaptureTimeProvenance::Xmp => "xmp",
        CaptureTimeProvenance::FileModified => "estimated",
        CaptureTimeProvenance::User => "edited",
        CaptureTimeProvenance::Legacy => "legacy",
    }
}

/// Format the capture-time description as one complete catalog message. The
/// timestamp, UTC offset, and zone name are raw values and stay verbatim;
/// `suffix-kind` and `provenance-kind` are stable select keys computed from
/// the actual optional values, so the catalog controls all wording,
/// punctuation, separators, and order. No localized fragment is assembled or
/// joined in Rust.
pub(crate) fn capture_time_description_localized(
    image: &ImageRef,
    localization: &Localizer,
) -> Option<String> {
    let local = image.captured_at?;
    let time = local.format(FORMAT).to_string();
    let details = image.capture_time_details.as_ref();
    let offset = details
        .and_then(|details| details.offset_seconds)
        .and_then(format_utc_offset);
    let zone = details.and_then(|details| details.zone_name.as_deref());
    // EXIF and XMP are raw technical tokens; the other provenances are
    // app-owned words that the catalog selects by their stable key.
    let provenance_kind = match details {
        Some(details) => Some(provenance_kind_key(details.provenance)),
        None if !image.has_capture_time => Some("estimated"),
        None => None,
    };
    let suffix_kind = match (offset.is_some(), zone.is_some(), provenance_kind.is_some()) {
        (false, false, false) => "none",
        (true, false, false) => "offset",
        (false, true, false) => "zone",
        (true, true, false) => "offset-zone",
        (false, false, true) => "provenance",
        (true, false, true) => "offset-provenance",
        (false, true, true) => "zone-provenance",
        (true, true, true) => "offset-zone-provenance",
    };
    let args = MessageArgs::new()
        .with("time", time.as_str())
        .with("offset", offset.as_deref().unwrap_or(""))
        .with("zone", zone.unwrap_or(""))
        .with("suffix-kind", suffix_kind)
        .with("provenance-kind", provenance_kind.unwrap_or("none"));
    Some(localization.format(MessageId::LibraryCaptureTimeDescription, &args))
}

fn format_time(time: NaiveDateTime) -> String {
    time.format(FORMAT).to_string()
}

/// The seconds are optional.
fn parse_time(text: &str) -> Option<NaiveDateTime> {
    let text = text.trim().replace('T', " ");
    let formats = [FORMAT, "%Y-%m-%d %H:%M"];
    let mut times = formats
        .into_iter()
        .filter_map(|format| NaiveDateTime::parse_from_str(&text, format).ok());
    times.next()
}

impl LumenarkApp {
    pub(crate) fn ask_for_time(&mut self, ids: Vec<ImageId>) {
        let view = &mut self.library;
        let dialog = TimeDialog::new(&view.library, ids, view.selection.current);
        view.time_dialog = Some(dialog);
    }

    pub(crate) fn ui_time_dialog(&mut self, ctx: &egui::Context) {
        let localization = self.localization.clone();
        let view = &mut self.library;
        let Some(dialog) = &mut view.time_dialog else {
            return;
        };
        let (change, is_done) = dialog.ui(ctx, &view.library, &view.thumbnails, &localization);
        if !is_done {
            return;
        }
        let Some(dialog) = self.library.time_dialog.take() else {
            return;
        };
        let Some(change) = change else { return };
        let (count, id) = match change {
            DialogChange::Time(change) => (
                self.change_library(|library, catalog| {
                    library.change_times(catalog, &dialog.ids, change)
                }),
                MessageId::StatusCaptureTimeChanged,
            ),
            DialogChange::Offset(offset) => (
                self.change_library(|library, catalog| {
                    library.change_offset(catalog, &dialog.ids, offset)
                }),
                MessageId::StatusCaptureTimeOffsetChanged,
            ),
            DialogChange::Reset => (
                self.change_library(|library, catalog| {
                    library.reset_capture_times(catalog, &dialog.ids)
                }),
                MessageId::StatusCaptureTimeReset,
            ),
        };
        if let Some(count) = count {
            let args = MessageArgs::new().with("count", count);
            self.show_message(id, &args);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_time() {
        let full = parse_time("2025-12-31 18:30:05").unwrap();
        assert_eq!(format_time(full), "2025-12-31 18:30:05");
        let short = parse_time(" 2025-12-31T18:30 ").unwrap();
        assert_eq!(format_time(short), "2025-12-31 18:30:00");
        for text in ["", "2025-12-31", "2025-02-30 10:00", "31.12.2025 10:00"] {
            assert_eq!(parse_time(text), None, "{text}");
        }
    }

    /// Build an image with a fixed capture time and optional details, and
    /// format its description in the given catalog.
    fn description(
        localization: &Localizer,
        has_capture_time: bool,
        details: Option<(Option<i32>, Option<&str>, CaptureTimeProvenance)>,
    ) -> Option<String> {
        let mut image = ImageRef::new(
            "photo.jpg".into(),
            6,
            4,
            lumenark_core::ImageFormat::Jpeg,
            String::new(),
        );
        image.captured_at = parse_time("2025-05-01 10:00:00");
        image.has_capture_time = has_capture_time;
        image.capture_time_details = details.map(|(offset, zone, provenance)| {
            lumenark_core::CaptureTimeDetails::from_source(
                image.captured_at.unwrap(),
                has_capture_time,
                offset,
                zone.map(str::to_string),
                provenance,
                "raw".into(),
            )
        });
        capture_time_description_localized(&image, localization)
    }

    #[test]
    fn test_capture_time_description_exact_english_matrix() {
        let localization = Localizer::bootstrap();
        let time = "2025-05-01 10:00:00";
        // No details and a real capture time: no suffix at all.
        assert_eq!(
            description(&localization, true, None).as_deref(),
            Some(time)
        );
        // No details and no capture time: the estimated provenance alone.
        assert_eq!(
            description(&localization, false, None).as_deref(),
            Some("2025-05-01 10:00:00 — estimated from file modification")
        );
        // With details, every offset/zone presence combined with every
        // provenance: 4 x 5 = 20 combinations, each byte-exact, plus the two
        // no-details cases above: all 22 reachable combinations.
        for (offset, zone, prefix) in [
            (None, None, ""),
            (Some(7_200), None, "+02:00, "),
            (None, Some("Europe/Helsinki"), "Europe/Helsinki, "),
            (
                Some(7_200),
                Some("Europe/Helsinki"),
                "+02:00, Europe/Helsinki, ",
            ),
        ] {
            for (provenance, word) in [
                (CaptureTimeProvenance::Exif, "EXIF"),
                (CaptureTimeProvenance::Xmp, "XMP"),
                (
                    CaptureTimeProvenance::FileModified,
                    "estimated from file modification",
                ),
                (CaptureTimeProvenance::User, "edited"),
                (CaptureTimeProvenance::Legacy, "legacy"),
            ] {
                let expected = format!("{time} — {prefix}{word}");
                assert_eq!(
                    description(&localization, true, Some((offset, zone, provenance))).as_deref(),
                    Some(expected.as_str()),
                    "offset={offset:?} zone={zone:?} provenance={provenance:?}"
                );
            }
        }
        // A negative offset keeps its raw formatted value verbatim.
        assert_eq!(
            description(
                &localization,
                true,
                Some((Some(-19_800), None, CaptureTimeProvenance::Xmp))
            )
            .as_deref(),
            Some("2025-05-01 10:00:00 — -05:30, XMP")
        );
        // No captured time at all: no description.
        let image = ImageRef::new(
            "photo.jpg".into(),
            6,
            4,
            lumenark_core::ImageFormat::Jpeg,
            String::new(),
        );
        assert_eq!(
            capture_time_description_localized(&image, &localization),
            None
        );
    }

    #[test]
    fn test_capture_time_description_uses_stable_keys_in_the_synthetic_catalog() {
        // The shared synthetic fixture is token-only formatting data, not a
        // translation; its capture-time entry was independently validated as a
        // formatting token on 2026-12-28. The stable select keys, not the
        // English text, choose the branch, and raw values stay verbatim.
        let localization = crate::develop::edit_presets::tests_support::synthetic_localizer();
        assert_eq!(localization.active_tag(), "de");
        assert_eq!(
            description(
                &localization,
                true,
                Some((
                    Some(7_200),
                    Some("Europe/Helsinki"),
                    CaptureTimeProvenance::Exif
                ))
            )
            .as_deref(),
            Some("CT3:2025-05-01 10:00:00|+02:00|Europe/Helsinki|E")
        );
        // Unlisted suffix kinds take the default branch, which keeps the raw
        // stable keys visible.
        assert_eq!(
            description(&localization, false, None).as_deref(),
            Some("CT?provenance:estimated")
        );
        assert_eq!(
            description(&localization, true, None).as_deref(),
            Some("CT0:2025-05-01 10:00:00")
        );
    }

    #[test]
    fn test_amount() {
        let mut dialog = TimeDialog::new(&Library::default(), vec![ImageId::new()], None);
        dialog.amount = [1, 2, 3, 4];
        let seconds = 86_400 + 2 * 3600 + 3 * 60 + 4;
        let expected = TimeChange::Move(TimeDelta::seconds(seconds));
        assert_eq!(dialog.change(), Some(DialogChange::Time(expected)));
        dialog.is_earlier = true;
        let expected = TimeChange::Move(TimeDelta::seconds(-seconds));
        assert_eq!(dialog.change(), Some(DialogChange::Time(expected)));
        dialog.mode = Mode::Offset;
        dialog.offset = "+05:30".into();
        assert_eq!(dialog.change(), Some(DialogChange::Offset(Some(19_800))));
        dialog.offset.clear();
        assert_eq!(dialog.change(), Some(DialogChange::Offset(None)));
        dialog.offset = "-00:00".into();
        assert_eq!(dialog.change(), None, "unknown is not a numeric offset");
        dialog.mode = Mode::Align;
        assert_eq!(dialog.change(), None, "no time entered");
    }
}
