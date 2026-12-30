//! The camera, the exposure, and the place of the selected photo, beside the grid.
//!
//! The catalog has only some of it, so the file is read on another thread.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui;
use lumenark_core::{ImageId, ImageRef};
use lumenark_services::{PhotoDetails, photo_details};

use crate::app::LumenarkApp;
use crate::background::Background;
use crate::develop::tabs::{exposure_rows, ui_info_rows};
use crate::library::capture_time_dialog::capture_time_description_localized;
use crate::localization::{Localizer, MessageId};

/// How long a photo is selected before its file is read. Moving through many photos with the arrow
/// keys must not read all of them, because RAW files are large.
const DELAY: Duration = Duration::from_millis(150);
/// Shown while the file is read, so that what is below does not move.
const PENDING: &str = "…";

/// What the details depend on.
#[derive(Debug, Clone, PartialEq)]
struct Source {
    photo: ImageId,
    /// Changes with the content of the file.
    hash: String,
    /// `None` if the file is not on this computer.
    path: Option<PathBuf>,
    location: Option<[f64; 2]>,
}

/// Reads the details of one photo after the other.
#[derive(Default)]
pub(crate) struct ShotReader {
    /// The selected photo, and since when.
    wanted: Option<(Source, Instant)>,
    running: Option<(Source, Background<PhotoDetails>)>,
    found: Option<(Source, PhotoDetails)>,
}

impl ShotReader {
    /// The details of a photo, once they are there. Call it in each frame.
    fn get(&mut self, ctx: &egui::Context, source: Source) -> Option<&PhotoDetails> {
        if let Some((_, work)) = &self.running
            && let Some(result) = work.result()
            && let Some((read, _)) = self.running.take()
        {
            let details = result.unwrap_or_else(|e| {
                tracing::warn!(error = %e, "Failed to read the details of a photo");
                PhotoDetails::default()
            });
            self.found = Some((read, details));
        }
        if self.found.as_ref().is_none_or(|(read, _)| *read != source) {
            self.start_when_settled(ctx, source);
            return None;
        }
        self.found.as_ref().map(|(_, details)| details)
    }

    fn start_when_settled(&mut self, ctx: &egui::Context, source: Source) {
        let since = match &self.wanted {
            Some((wanted, since)) if *wanted == source => *since,
            _ => {
                let now = Instant::now();
                self.wanted = Some((source.clone(), now));
                now
            }
        };
        // Only one file at a time. The end of the work shows a new frame.
        if self.running.is_some() {
            return;
        }
        let remaining = DELAY.saturating_sub(since.elapsed());
        if !remaining.is_zero() {
            ctx.request_repaint_after(remaining);
            return;
        }
        let (path, location) = (source.path.clone(), source.location);
        let work = move || Ok::<_, std::io::Error>(photo_details(path.as_deref(), location));
        self.running = Some((source, Background::start(ctx, work)));
    }
}

/// The rows of a photo. `details` is `None` while its file is read.
fn rows(
    image: &ImageRef,
    details: Option<&PhotoDetails>,
    localization: &Localizer,
) -> Vec<(MessageId, Option<String>)> {
    let known = image.camera.clone().unwrap_or_default();
    let shot = details.map(|details| details.shot.clone());
    let shot = shot.unwrap_or_default();
    let mut rows = vec![
        (
            MessageId::LibraryTaken,
            capture_time_description_localized(image, localization),
        ),
        (
            MessageId::DevelopInfoCamera,
            shot.camera.clone().or(known.model.clone()),
        ),
        (MessageId::DevelopInfoLens, shot.lens.clone().or(known.lens)),
    ];
    // Without a camera, there is probably no exposure either.
    let is_pending = details.is_none() && known.model.is_some();
    rows.extend(exposure_rows(&shot).map(|(label, value)| {
        let value = value.or_else(|| is_pending.then(|| PENDING.to_string()));
        (label, value)
    }));
    let has_size = image.width > 0;
    rows.extend([
        (
            MessageId::DevelopInfoFormat,
            Some(image.format.as_str().to_uppercase()),
        ),
        (
            MessageId::LibrarySize,
            has_size.then(|| format!("{} × {}", image.width, image.height)),
        ),
        (
            MessageId::DevelopInfoLocation,
            details.and_then(|details| details.place.clone()),
        ),
    ]);
    rows
}

impl LumenarkApp {
    /// Render how and where a photo was taken.
    pub(crate) fn ui_shot_details(&mut self, ui: &mut egui::Ui, image: &ImageRef) {
        let library = &mut self.library;
        let is_here = !library.is_missing(image.id) && !library.shared.is_awaited(image.id);
        let source = Source {
            photo: image.id,
            hash: image.file_hash.clone(),
            path: is_here.then(|| image.path.clone()),
            location: image.description.location,
        };
        let details = library.shot_reader.get(ui.ctx(), source);
        let rows = rows(image, details, &self.localization);
        ui_info_rows(ui, "library_shot", &self.localization, rows);
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::{CameraInfo, ImageFormat};

    use super::*;

    fn photo() -> ImageRef {
        let mut image = ImageRef::new("/a.dng".into(), 60, 40, ImageFormat::Dng, "a".into());
        image.camera = Some(CameraInfo {
            maker: Some("Cam".into()),
            model: Some("Model".into()),
            lens: Some("50mm".into()),
        });
        image
    }

    fn value(rows: &[(MessageId, Option<String>)], label: MessageId) -> Option<&str> {
        let row = rows.iter().find(|(id, _)| *id == label).unwrap();
        row.1.as_deref()
    }

    #[test]
    fn test_rows_before_and_after_reading_the_file() {
        let localization = Localizer::bootstrap();
        let mut image = photo();
        let pending = rows(&image, None, &localization);
        assert_eq!(value(&pending, MessageId::DevelopInfoCamera), Some("Model"));
        assert_eq!(value(&pending, MessageId::DevelopInfoLens), Some("50mm"));
        assert_eq!(value(&pending, MessageId::DevelopInfoIso), Some(PENDING));
        assert_eq!(value(&pending, MessageId::LibrarySize), Some("60 × 40"));
        assert_eq!(value(&pending, MessageId::DevelopInfoLocation), None);

        let mut details = PhotoDetails {
            place: Some("Helsinki, FI".into()),
            ..PhotoDetails::default()
        };
        details.shot.iso = Some(400.0);
        details.shot.shutter_speed = Some(1.0 / 250.0);
        let read = rows(&image, Some(&details), &localization);
        assert_eq!(value(&read, MessageId::DevelopInfoCamera), Some("Model"));
        assert_eq!(value(&read, MessageId::DevelopInfoIso), Some("400"));
        assert_eq!(value(&read, MessageId::DevelopInfoShutter), Some("1/250 s"));
        // The file does not contain it, so there is no row.
        assert_eq!(value(&read, MessageId::DevelopInfoAperture), None);
        assert_eq!(
            value(&read, MessageId::DevelopInfoLocation),
            Some("Helsinki, FI")
        );

        // A scan has no camera, so nothing is announced.
        image.camera = Some(CameraInfo::default());
        let pending = rows(&image, None, &localization);
        assert_eq!(value(&pending, MessageId::DevelopInfoIso), None);
    }

    #[test]
    fn test_reading_only_the_photo_that_stays_selected() {
        let ctx = egui::Context::default();
        let source = |photo| Source {
            photo,
            hash: "a".into(),
            path: None,
            location: None,
        };
        let (first, second) = (source(ImageId::new()), source(ImageId::new()));
        let mut reader = ShotReader::default();
        assert!(reader.get(&ctx, first).is_none());
        assert!(reader.get(&ctx, second.clone()).is_none());
        assert!(reader.running.is_none());

        let start = Instant::now();
        while reader.get(&ctx, second.clone()).is_none() {
            // Busy computers can take several seconds.
            assert!(start.elapsed() < Duration::from_secs(60), "no result");
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(start.elapsed() >= DELAY / 2);
        // Another content of the same file is read again.
        let changed = Source {
            hash: "b".into(),
            ..second
        };
        assert!(reader.get(&ctx, changed).is_none());
    }
}
