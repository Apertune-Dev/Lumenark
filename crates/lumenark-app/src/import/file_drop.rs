//! Files and folders that are dragged into the Library from the file browser of the system.
//!
//! The window library reports them, except on Wayland, where [`install`] adds them to the input of
//! the window (ADR-067).

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::{Context, Event, Pos2, Rect};
use lumenark_core::FolderId;

use crate::app::{LumenarkApp, Module};
use crate::localization::{MessageArgs, MessageId};

/// Some systems do not tell where files were dropped, but the pointer usually moves right after.
const POINTER_DELAY: Duration = Duration::from_millis(200);

/// What a drop of paths from a file browser means for the import.
#[derive(Debug, PartialEq, Eq)]
enum DropChoice {
    /// One folder: import it like a typed path.
    Folder(PathBuf),
    /// Single files: import exactly these.
    Files(Vec<PathBuf>),
    /// Files and folders mixed, or several folders: nothing opens.
    Mixed,
}

/// Decide what a drop of these paths opens. A missing path counts as a file, so that the import
/// view can report it.
fn choose_drop(paths: &[PathBuf]) -> DropChoice {
    let folders = paths.iter().filter(|path| path.is_dir()).count();
    match (paths.len(), folders) {
        (1, 1) => DropChoice::Folder(paths[0].clone()),
        (_, 0) if !paths.is_empty() => DropChoice::Files(paths.to_vec()),
        _ => DropChoice::Mixed,
    }
}

/// Dropped files, until it is known where they were dropped.
#[derive(Default)]
pub(crate) struct FileDrop {
    paths: Vec<PathBuf>,
    since: Option<Instant>,
}

impl FileDrop {
    /// Returns the files as soon as the pointer moved, or with `None` if it does not.
    fn update(
        &mut self,
        dropped: Vec<PathBuf>,
        moved_to: Option<Pos2>,
        now: Instant,
    ) -> Option<(Vec<PathBuf>, Option<Pos2>)> {
        if !dropped.is_empty() {
            self.paths.extend(dropped);
            self.since = Some(now);
        }
        let since = self.since?;
        if moved_to.is_none() && now.duration_since(since) < POINTER_DELAY {
            return None;
        }
        self.since = None;
        Some((std::mem::take(&mut self.paths), moved_to))
    }
}

/// Places in the sidebar where files can be dropped, and the virtual folder that they mean.
#[derive(Default)]
pub(crate) struct DropPlaces(Vec<(Rect, Option<FolderId>)>);

impl DropPlaces {
    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn add(&mut self, rect: Rect, folder: Option<FolderId>) {
        self.0.push((rect, folder));
    }

    /// `None` if there is no such place.
    pub fn at(&self, pos: Pos2) -> Option<Option<FolderId>> {
        let place = self.0.iter().find(|(rect, _)| rect.contains(pos));
        place.map(|(_, folder)| *folder)
    }
}

/// Whether files of another program are above the current window.
pub(crate) fn is_hovering(ctx: &Context) -> bool {
    ctx.input(|input| !input.raw.hovered_files.is_empty())
}

impl LumenarkApp {
    /// Import what the user dropped from the file browser of the operating system.
    pub(crate) fn handle_dropped_files(&mut self, ctx: &Context) {
        let (dropped, moved_to) = ctx.input(|input| {
            let dropped = input.raw.dropped_files.iter();
            let dropped: Vec<_> = dropped.map(|file| file.path().to_path_buf()).collect();
            let moved_to = input.events.iter().rev().find_map(|event| match event {
                Event::PointerMoved(pos) => Some(*pos),
                _ => None,
            });
            (dropped, moved_to)
        });
        if !dropped.is_empty() {
            tracing::debug!(count = dropped.len(), "Files were dropped");
            ctx.request_repaint_after(POINTER_DELAY);
        }
        let update = self.file_drop.update(dropped, moved_to, Instant::now());
        let Some((paths, pos)) = update else {
            return;
        };
        if self.module != Module::Library || self.import.is_choosing() {
            return;
        }
        let place = pos.and_then(|pos| self.library.drop_places.at(pos));
        let folder = place.unwrap_or_else(|| self.library.folder_for_import());
        match choose_drop(&paths) {
            DropChoice::Folder(path) => {
                self.open_import_view_with(ctx, folder, Some(path), None);
            }
            DropChoice::Files(files) => {
                self.open_import_view_with(ctx, folder, None, Some(files));
            }
            DropChoice::Mixed => {
                self.show_message(MessageId::ImportDropMixed, &MessageArgs::new());
            }
        }
    }
}

/// Start to receive files on Wayland. Other systems do not need this.
pub(crate) fn install(cc: &eframe::CreationContext<'_>) {
    #[cfg(target_os = "linux")]
    wayland::install(cc);
    #[cfg(not(target_os = "linux"))]
    let _ = cc;
}

#[cfg(target_os = "linux")]
mod wayland {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    use eframe::egui::{self, Context, Event, HoveredFile, Pos2, RawInput, ViewportId, pos2};
    use eframe::wgpu::rwh::{HasWindowHandle, RawWindowHandle};
    use smithay_clipboard::drops::{self, DropEvent};

    #[cfg(test)]
    mod tests;

    pub(super) fn install(cc: &eframe::CreationContext<'_>) {
        let window = cc.window_handle().map(|handle| handle.as_raw());
        let Ok(RawWindowHandle::Wayland(window)) = window else {
            return;
        };
        let ctx = cc.egui_ctx.clone();
        drops::accept(window.surface.as_ptr().addr(), move || {
            ctx.request_repaint_of(ViewportId::ROOT);
        });
        cc.egui_ctx.add_plugin(DropPlugin::default());
    }

    /// Adds files to the input of the main window, like the window library does on other systems.
    #[derive(Default)]
    struct DropPlugin {
        is_hovering: bool,
    }

    impl egui::Plugin for DropPlugin {
        fn debug_name(&self) -> &'static str {
            "file drop"
        }

        fn on_exit(&mut self, _: &Context) {
            drops::stop();
        }

        fn input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
            if input.viewport_id == ViewportId::ROOT {
                self.add(drops::take(), ctx.zoom_factor(), input);
            }
        }
    }

    impl DropPlugin {
        fn add(&mut self, events: Vec<DropEvent>, zoom: f32, input: &mut RawInput) {
            let pos = |[x, y]: [f64; 2]| -> Pos2 { pos2(x as f32, y as f32) / zoom };
            for event in events {
                self.is_hovering = matches!(event, DropEvent::Moved(_));
                match event {
                    DropEvent::Moved(position) => {
                        input.events.push(Event::PointerMoved(pos(position)));
                    }
                    DropEvent::Left => input.events.push(Event::PointerGone),
                    DropEvent::Dropped(position, addresses) => {
                        input.events.push(Event::PointerMoved(pos(position)));
                        for path in paths(&addresses) {
                            input.dropped_files.push(Arc::new(DroppedPath(path)));
                        }
                    }
                }
            }
            if self.is_hovering {
                // Their names are only known after dropping them.
                input.hovered_files = vec![HoveredFile::default()];
            }
        }
    }

    #[derive(Debug)]
    struct DroppedPath(PathBuf);

    impl egui::DroppedFile for DroppedPath {
        fn path(&self) -> &Path {
            &self.0
        }

        fn bytes(&self) -> Result<Vec<u8>, String> {
            std::fs::read(&self.0).map_err(|e| e.to_string())
        }
    }

    /// The files on this computer in a list with the format `text/uri-list` (RFC 2483).
    fn paths(addresses: &[u8]) -> Vec<PathBuf> {
        let lines = addresses.split(|byte| matches!(byte, b'\r' | b'\n' | 0));
        lines.filter_map(path).collect()
    }

    /// `None` for comments, and for everything that is not a file on this computer.
    fn path(address: &[u8]) -> Option<PathBuf> {
        let (scheme, rest) = address.split_at_checked(5)?;
        if !scheme.eq_ignore_ascii_case(b"file:") {
            return None;
        }
        // Usually without a host (`file:///photo.jpg`), but also `file://localhost/photo.jpg` and
        // `file:/photo.jpg`.
        let encoded = match rest.strip_prefix(b"//") {
            Some(rest) => {
                let start = rest.iter().position(|byte| *byte == b'/')?;
                let (host, path) = rest.split_at(start);
                (host.is_empty() || host == b"localhost").then_some(path)?
            }
            None => rest.starts_with(b"/").then_some(rest)?,
        };
        let mut decoded = Vec::with_capacity(encoded.len());
        let mut rest = encoded;
        while let Some((byte, next)) = rest.split_first() {
            let digits = next.get(..2).filter(|_| *byte == b'%');
            let digits = digits.filter(|digits| digits.iter().all(u8::is_ascii_hexdigit));
            let value = digits
                .and_then(|digits| std::str::from_utf8(digits).ok())
                .and_then(|digits| u8::from_str_radix(digits, 16).ok());
            decoded.push(value.unwrap_or(*byte));
            rest = if value.is_some() { &next[2..] } else { next };
        }
        Some(PathBuf::from(OsString::from_vec(decoded)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::pos2;

    #[test]
    fn test_drop_waits_for_the_pointer() {
        let mut drop = FileDrop::default();
        let start = Instant::now();
        let soon = start + POINTER_DELAY / 2;
        let late = soon + POINTER_DELAY;
        let [a, b] = ["a.jpg", "b.jpg"].map(PathBuf::from);
        let pos = pos2(3.0, 4.0);

        assert_eq!(drop.update(vec![], Some(pos), start), None);
        // Both come at once.
        let both = drop.update(vec![a.clone()], Some(pos), start);
        assert_eq!(both, Some((vec![a.clone()], Some(pos))));
        // Files come one after another, and then the pointer moves.
        assert_eq!(drop.update(vec![a.clone()], None, start), None);
        assert_eq!(drop.update(vec![b.clone()], None, soon), None);
        let both = drop.update(vec![], Some(pos), soon);
        assert_eq!(both, Some((vec![a.clone(), b], Some(pos))));
        assert_eq!(drop.update(vec![], Some(pos), soon), None, "only once");
        // The pointer stays where it is.
        assert_eq!(drop.update(vec![a.clone()], None, start), None);
        assert_eq!(drop.update(vec![], None, late), Some((vec![a], None)));
    }

    #[test]
    fn test_places() {
        let row = |y| Rect::from_min_size(pos2(0.0, y), egui::vec2(100.0, 20.0));
        let mut places = DropPlaces::default();
        places.add(row(0.0), None);
        places.add(row(20.0), Some(FolderId(7)));
        assert_eq!(places.at(pos2(5.0, 5.0)), Some(None));
        assert_eq!(places.at(pos2(5.0, 25.0)), Some(Some(FolderId(7))));
        assert_eq!(places.at(pos2(5.0, 45.0)), None);
    }

    #[test]
    fn test_choose_drop() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("folder");
        std::fs::create_dir(&folder).unwrap();
        let file = dir.path().join("a.png");
        std::fs::write(&file, "").unwrap();
        let other = dir.path().join("b.png");
        std::fs::write(&other, "").unwrap();
        let second_folder = dir.path().join("second");
        std::fs::create_dir(&second_folder).unwrap();
        // A path that does not exist counts as a file, so that the view can report it.
        let missing = dir.path().join("missing.png");

        assert_eq!(
            choose_drop(std::slice::from_ref(&folder)),
            DropChoice::Folder(folder.clone())
        );
        assert_eq!(
            choose_drop(&[file.clone(), other.clone()]),
            DropChoice::Files(vec![file.clone(), other.clone()])
        );
        assert_eq!(
            choose_drop(&[file.clone(), missing.clone()]),
            DropChoice::Files(vec![file.clone(), missing])
        );
        assert_eq!(
            choose_drop(&[file.clone(), folder.clone()]),
            DropChoice::Mixed
        );
        assert_eq!(
            choose_drop(&[folder.clone(), second_folder]),
            DropChoice::Mixed
        );
        assert_eq!(choose_drop(&[]), DropChoice::Mixed);
    }
}
