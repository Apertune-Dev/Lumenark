//! The newest photo of a tethered session or a watched folder, for the second window.
//!
//! It is opened a second time here, so that the main window can show another photo meanwhile.

use std::path::PathBuf;

use eframe::egui;
use lumenark_catalog::{Catalog, CatalogError};
use lumenark_core::ImageId;
use lumenark_services::{ImageSession, LoadedPhoto, ServiceError, open_loaded};

use crate::app::LumenarkApp;
use crate::localization::MessageId;
use crate::screens::second_screen::SecondWindowSource;
use crate::tasks::{TaskError, TaskResult};

/// What the second window shows while it follows the latest capture.
pub(crate) enum Shown<'a> {
    /// There was no new photo since the app started, or it was removed.
    Nothing,
    Loading,
    Photo(&'a ImageSession),
    /// The photo with this file name cannot be shown.
    Failed(&'a str),
}

/// Why the photo cannot be shown.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Failure {
    /// The main window can have it nevertheless.
    Load,
    Render,
}

#[derive(Default)]
pub(crate) struct LatestCapture {
    /// The newest photo, which is also known while the window does not show it.
    photo: Option<ImageId>,
    /// Its file name, once it was looked up.
    filename: String,
    needs_load: bool,
    loading: Option<ImageId>,
    /// The photo before stays here until the newest one is ready.
    session: Option<ImageSession>,
    failure: Option<Failure>,
    /// Whether the main window shows the photo.
    is_in_main: bool,
    /// The photo that was drawn last. Another one starts without the zoom of this one.
    drawn: Option<ImageId>,
}

impl LatestCapture {
    /// A new photo was imported.
    pub fn arrive(&mut self, id: ImageId) {
        self.photo = Some(id);
        self.needs_load = true;
        self.failure = None;
        self.is_in_main = false;
    }

    /// The files of these photos were replaced.
    pub fn reload(&mut self, ids: &[ImageId]) {
        self.needs_load |= self.photo.is_some_and(|id| ids.contains(&id));
    }

    /// Free the memory while the window does not show the photo.
    pub fn release(&mut self) {
        self.session = None;
        self.loading = None;
        self.drawn = None;
        self.failure = None;
        self.needs_load = self.photo.is_some();
    }

    /// Forget the photo, because its catalog is closed.
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_loading(&self) -> bool {
        self.loading.is_some()
    }

    /// What to show if `main` is open in the main window. Edits are visible there first, so the
    /// same photo comes from there.
    pub fn shown<'a>(&'a self, main: Option<&'a ImageSession>) -> Shown<'a> {
        if self.failure == Some(Failure::Render) {
            return Shown::Failed(&self.filename);
        }
        let Some(photo) = self.photo else {
            return Shown::Nothing;
        };
        let main_if = |id| main.filter(|session| session.image_ref().id == id);
        if let Some(main) = main_if(photo) {
            return Shown::Photo(main);
        }
        if self.failure.is_some() {
            return Shown::Failed(&self.filename);
        }
        match &self.session {
            Some(own) => Shown::Photo(main_if(own.image_ref().id).unwrap_or(own)),
            None => Shown::Loading,
        }
    }

    /// The photo to draw, if there is one.
    pub fn shown_photo<'a>(&'a self, main: Option<&'a ImageSession>) -> Option<&'a ImageSession> {
        match self.shown(main) {
            Shown::Photo(session) => Some(session),
            _ => None,
        }
    }

    /// The own copy of the photo, if that is what the window shows.
    pub fn own_session(&mut self, main: Option<&ImageSession>) -> Option<&mut ImageSession> {
        let main = main.map(|session| session.image_ref().id);
        let is_own = |session: &&mut ImageSession| main != Some(session.image_ref().id);
        self.session.as_mut().filter(is_own)
    }

    /// Any copy of the photo, also if the main window shows it.
    pub fn session_mut(&mut self) -> Option<&mut ImageSession> {
        self.session.as_mut()
    }

    /// Whether another photo is drawn than the last time.
    pub fn is_other_photo(&mut self, id: ImageId) -> bool {
        self.drawn.replace(id) != Some(id)
    }

    /// The photo cannot be rendered.
    pub fn fail_to_render(&mut self) {
        self.failure = Some(Failure::Render);
        self.session = None;
    }

    /// Notice whether the main window shows the photo. If it could load it, this can work here as
    /// well, and is tried once.
    fn follow_main(&mut self, main: Option<ImageId>) {
        let is_in_main = self.photo.is_some() && self.photo == main;
        let is_new = is_in_main && !self.is_in_main;
        self.is_in_main = is_in_main;
        self.needs_load |= is_new && self.failure == Some(Failure::Load);
    }

    /// The photo to load now, if there is one.
    fn start(&mut self, catalog: &Catalog) -> Option<(ImageId, PathBuf)> {
        if !self.needs_load || self.loading.is_some() {
            return None;
        }
        self.needs_load = false;
        let id = self.photo?;
        match catalog.get_image(id) {
            Ok((image, _)) => {
                self.filename = image.filename;
                self.loading = Some(id);
                Some((id, image.path))
            }
            Err(e) => {
                tracing::debug!(error = %e, "The latest capture is not in the library any more");
                self.clear();
                None
            }
        }
    }

    /// Open a photo that was loaded. While many photos arrive, each of them is shown that was
    /// loaded, although there is a newer one. Returns why the newest one cannot be shown.
    fn finish(
        &mut self,
        catalog: Option<&Catalog>,
        id: ImageId,
        result: Result<Box<LoadedPhoto>, TaskError>,
    ) -> Result<(), TaskError> {
        if self.loading.take_if(|loading| *loading == id).is_none() {
            return Ok(());
        }
        let opened = result
            .and_then(|photo| open_loaded(catalog, *photo, Some(id)).map_err(TaskError::from));
        match opened {
            Ok(session) => {
                self.session = Some(session);
                self.failure = None;
                Ok(())
            }
            Err(_) if self.photo != Some(id) => Ok(()),
            Err(e) => {
                self.failure = Some(Failure::Load);
                self.session = None;
                Err(e)
            }
        }
    }

    /// Read the edits again after the photo was changed or removed. Returns whether to render it
    /// again.
    fn read_changes(&mut self, catalog: &Catalog) -> bool {
        let Some(photo) = self.photo else {
            return false;
        };
        if let Err(CatalogError::ImageNotFound(_)) = catalog.get_image(photo) {
            self.clear();
            return true;
        }
        // Its file can be back, or its edits can be others.
        self.needs_load |= self.failure.is_some();
        let Some(session) = &mut self.session else {
            return false;
        };
        match session.read_others(catalog) {
            Ok(has_changed) => has_changed,
            // The JPEG became a part of its RAW photo, which replaces it here in a moment.
            Err(ServiceError::Catalog(CatalogError::ImageNotFound(_))) => false,
            Err(e) => {
                tracing::warn!(error = %e, "Cannot read the edits of the latest capture");
                false
            }
        }
    }
}

impl LumenarkApp {
    pub(crate) fn follows_latest_capture(&self) -> bool {
        self.settings.second_screen.source == SecondWindowSource::LatestCapture
    }

    /// Load the newest photo if the second window does not show it yet.
    pub(crate) fn follow_latest_capture(&mut self, ctx: &egui::Context) {
        let Some(catalog) = &self.catalog else { return };
        let window = &mut self.second_window;
        let Some(photo) = window.latest.photo else {
            return;
        };
        if self.library.thumbnails.take_change(photo) && window.latest.read_changes(catalog) {
            window.preview.invalidate();
        }
        let main = self.session.as_ref().map(|session| session.image_ref().id);
        window.latest.follow_main(main);
        // The main window loads the same photo, which is ready for both then.
        if self.is_loading && self.opening.is_some() && self.opening == window.latest.photo {
            return;
        }
        let Some((id, path)) = window.latest.start(catalog) else {
            return;
        };
        let work = self.loading_work(path);
        let to_result = move |result| TaskResult::LatestLoaded { id, result };
        self.tasks.run(ctx, work, to_result);
    }

    pub(crate) fn finish_loading_latest(
        &mut self,
        id: ImageId,
        result: Result<Box<LoadedPhoto>, TaskError>,
    ) {
        let latest = &mut self.second_window.latest;
        if let Err(e) = latest.finish(self.catalog.as_ref(), id, result) {
            self.show_task_error(MessageId::ErrorSecondWindowUpdate, e.as_ref());
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use lumenark_services::{Renderer, load_photo, open_image};

    use super::*;

    struct Setup {
        dir: tempfile::TempDir,
        catalog: Catalog,
        renderer: Renderer,
    }

    impl Setup {
        fn new() -> Self {
            Self {
                dir: tempfile::tempdir().unwrap(),
                catalog: Catalog::in_memory().unwrap(),
                renderer: Renderer::cpu(),
            }
        }

        fn open(&self, path: &Path) -> ImageSession {
            open_image(Some(&self.catalog), &self.renderer, path).unwrap()
        }

        /// A photo that is in the catalog.
        fn photo(&self, name: &str) -> (ImageId, PathBuf) {
            let path = self.dir.path().join(name);
            image::RgbImage::new(40, 20).save(&path).unwrap();
            (self.open(&path).image_ref().id, path)
        }

        /// Load the photo that `latest` asks for.
        fn load(&self, latest: &mut LatestCapture) -> Result<(), TaskError> {
            let (id, path) = latest.start(&self.catalog).expect("something to load");
            let result = load_photo(&self.renderer, &path);
            let result = result.map(Box::new).map_err(TaskError::from);
            latest.finish(Some(&self.catalog), id, result)
        }

        fn expose(&self, id: ImageId, exposure: f32) {
            let mut graph = self.catalog.get_image(id).unwrap().1;
            graph.base.light.exposure = exposure;
            self.catalog.update_edit_graph(id, &graph).unwrap();
        }
    }

    fn shown_id(latest: &LatestCapture, main: Option<&ImageSession>) -> Option<ImageId> {
        latest
            .shown_photo(main)
            .map(|session| session.image_ref().id)
    }

    #[test]
    fn test_new_photos_are_shown_while_the_main_window_has_another_one() {
        let setup = Setup::new();
        let (work, work_path) = setup.photo("work.png");
        let (a, _) = setup.photo("a.png");
        let (b, _) = setup.photo("b.png");
        // Edits that the import applied.
        setup.expose(a, 1.5);
        let main = setup.open(&work_path);
        let mut latest = LatestCapture::default();
        assert!(matches!(latest.shown(Some(&main)), Shown::Nothing));
        assert!(latest.start(&setup.catalog).is_none());

        latest.arrive(a);
        assert!(matches!(latest.shown(Some(&main)), Shown::Loading));
        setup.load(&mut latest).unwrap();
        let Shown::Photo(session) = latest.shown(Some(&main)) else {
            panic!("no photo");
        };
        assert_eq!(session.image_ref().id, a);
        assert_eq!(session.graph().base.light.exposure, 1.5);

        latest.arrive(b);
        assert_eq!(shown_id(&latest, Some(&main)), Some(a), "until b is ready");
        setup.load(&mut latest).unwrap();
        assert_eq!(shown_id(&latest, Some(&main)), Some(b));
        assert!(latest.start(&setup.catalog).is_none(), "only once");
        assert_eq!(main.image_ref().id, work);
    }

    #[test]
    fn test_photos_that_arrive_quickly_do_not_hold_back_each_other() {
        let setup = Setup::new();
        let [a, b, c] = ["a.png", "b.png", "c.png"].map(|name| setup.photo(name).0);
        let mut latest = LatestCapture::default();
        latest.arrive(a);
        let (id, path) = latest.start(&setup.catalog).unwrap();
        latest.arrive(b);
        latest.arrive(c);
        assert!(latest.start(&setup.catalog).is_none(), "one at a time");
        let photo = load_photo(&setup.renderer, &path).unwrap();
        latest
            .finish(Some(&setup.catalog), id, Ok(Box::new(photo)))
            .unwrap();
        assert_eq!(shown_id(&latest, None), Some(a));
        setup.load(&mut latest).unwrap();
        assert_eq!(shown_id(&latest, None), Some(c));
    }

    #[test]
    fn test_edits_of_the_same_photo_appear() {
        let setup = Setup::new();
        let (id, path) = setup.photo("a.png");
        let mut latest = LatestCapture::default();
        latest.arrive(id);
        setup.load(&mut latest).unwrap();
        let exposure = |latest: &LatestCapture, main: Option<&ImageSession>| {
            let Shown::Photo(session) = latest.shown(main) else {
                panic!("no photo");
            };
            session.graph().base.light.exposure
        };

        // Not saved yet.
        let mut main = setup.open(&path);
        main.graph_mut().base.light.exposure = 1.0;
        assert_eq!(exposure(&latest, Some(&main)), 1.0);
        assert!(latest.own_session(Some(&main)).is_none());
        main.finish_step();
        main.save(&setup.catalog).unwrap();

        // The main window goes on to another photo.
        assert!(latest.read_changes(&setup.catalog));
        assert_eq!(exposure(&latest, None), 1.0);
        assert!(!latest.read_changes(&setup.catalog), "nothing new");
        assert!(latest.own_session(None).is_some());
    }

    #[test]
    fn test_a_photo_that_cannot_be_shown_does_not_stop_the_next_one() {
        let setup = Setup::new();
        let (a, path) = setup.photo("a.png");
        let (b, _) = setup.photo("b.png");
        let content = std::fs::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        let mut latest = LatestCapture::default();
        latest.arrive(a);
        setup.load(&mut latest).unwrap_err();
        assert!(matches!(latest.shown(None), Shown::Failed("a.png")));
        assert!(latest.start(&setup.catalog).is_none(), "not in every frame");

        // The file is back.
        std::fs::write(&path, content).unwrap();
        latest.read_changes(&setup.catalog);
        setup.load(&mut latest).unwrap();
        assert_eq!(shown_id(&latest, None), Some(a));

        latest.fail_to_render();
        let main = setup.open(&path);
        assert!(matches!(latest.shown(Some(&main)), Shown::Failed("a.png")));
        latest.arrive(b);
        setup.load(&mut latest).unwrap();
        assert_eq!(shown_id(&latest, None), Some(b));
    }

    #[test]
    fn test_the_main_window_can_have_a_photo_that_failed_here() {
        let setup = Setup::new();
        let (id, path) = setup.photo("a.png");
        let main = setup.open(&path);
        let content = std::fs::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        let mut latest = LatestCapture::default();
        latest.arrive(id);
        setup.load(&mut latest).unwrap_err();
        latest.follow_main(None);
        assert!(latest.start(&setup.catalog).is_none());

        assert_eq!(shown_id(&latest, Some(&main)), Some(id));
        latest.follow_main(Some(id));
        setup.load(&mut latest).unwrap_err();
        latest.follow_main(Some(id));
        assert!(latest.start(&setup.catalog).is_none(), "only once");

        std::fs::write(&path, content).unwrap();
        latest.follow_main(None);
        latest.follow_main(Some(id));
        setup.load(&mut latest).unwrap();
        assert_eq!(shown_id(&latest, None), Some(id));
    }

    #[test]
    fn test_the_jpeg_stays_until_its_raw_file_is_ready() {
        let setup = Setup::new();
        let (jpeg, _) = setup.photo("a.jpg");
        let (raw, _) = setup.photo("a.png");
        let mut latest = LatestCapture::default();
        latest.arrive(jpeg);
        setup.load(&mut latest).unwrap();
        latest.arrive(raw);
        setup.catalog.remove_images(&[jpeg]).unwrap();
        latest.read_changes(&setup.catalog);
        assert_eq!(shown_id(&latest, None), Some(jpeg));
        setup.load(&mut latest).unwrap();
        assert_eq!(shown_id(&latest, None), Some(raw));
    }

    #[test]
    fn test_removed_photos_disappear() {
        let setup = Setup::new();
        let (id, _) = setup.photo("a.png");
        let mut latest = LatestCapture::default();
        latest.arrive(id);
        setup.load(&mut latest).unwrap();
        setup.catalog.remove_images(&[id]).unwrap();
        assert!(latest.read_changes(&setup.catalog));
        assert!(matches!(latest.shown(None), Shown::Nothing));
        assert!(latest.start(&setup.catalog).is_none());
    }

    #[test]
    fn test_the_photo_is_known_while_the_window_shows_something_else() {
        let setup = Setup::new();
        let (a, _) = setup.photo("a.png");
        let (b, path) = setup.photo("b.png");
        let mut latest = LatestCapture::default();
        latest.arrive(a);
        setup.load(&mut latest).unwrap();
        // The window shows the selected photo for a while, and another one arrives.
        latest.release();
        assert!(latest.session.is_none());
        latest.arrive(b);
        latest.release();
        setup.load(&mut latest).unwrap();
        assert_eq!(shown_id(&latest, None), Some(b));

        // A result from before is not used.
        latest.release();
        let photo = load_photo(&setup.renderer, &path).unwrap();
        latest
            .finish(Some(&setup.catalog), b, Ok(Box::new(photo)))
            .unwrap();
        assert!(latest.session.is_none());
    }

    #[test]
    fn test_only_another_photo_starts_without_zoom() {
        let [a, b] = [ImageId::new(), ImageId::new()];
        let mut latest = LatestCapture::default();
        assert!(latest.is_other_photo(a));
        assert!(!latest.is_other_photo(a));
        assert!(latest.is_other_photo(b));
    }
}
