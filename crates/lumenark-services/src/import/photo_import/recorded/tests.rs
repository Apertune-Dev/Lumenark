//! What happens to photos when an import is interrupted at the worst moments.

use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::rc::Rc;
use std::sync::Arc;

use image::{Rgb, RgbImage};
use lumenark_core::Place;

use super::super::crash::with_hook;
use super::*;
use crate::library::Library;

mod camera;

struct Setup {
    dir: tempfile::TempDir,
    catalog: Catalog,
    store: ImportJobStore,
}

impl Setup {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let catalog = Catalog::create(&dir.path().join("test.lumcat")).unwrap();
        let store = ImportJobStore::next_to(catalog.path());
        Self {
            dir,
            catalog,
            store,
        }
    }

    fn path(&self, path: &str) -> PathBuf {
        self.dir.path().join(path.split('/').collect::<PathBuf>())
    }

    fn photo(&self, path: &str, shade: u8) -> PathBuf {
        let path = self.path(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let image = RgbImage::from_pixel(6, 4, Rgb([shade; 3]));
        image.save(&path).unwrap();
        path
    }

    /// Three different photos.
    fn card(&self) -> [PathBuf; 3] {
        [("a", 1), ("b", 2), ("c", 3)]
            .map(|(name, shade)| self.photo(&format!("card/{name}.png"), shade))
    }

    fn options(&self, remove_source: bool) -> ImportOptions {
        ImportOptions {
            source: ImportSource::Folder(self.path("card")),
            include_subfolders: true,
            selection: None,
            destination: Some(Destination {
                path: self.path("library"),
                by_date: false,
                remove_source,
                eject_source: false,
                project_folder: None,
            }),
            folder: None,
            new_folder: Some("Trip".into()),
            recreate_folders: false,
            custom_template: None,
            template: DescriptionTemplate::default(),
            combines_pairs: true,
            adjustments: None,
            keywords: Vec::new(),
            duplicates: HashMap::new(),
            comparison: Default::default(),
        }
    }

    fn create(&self, options: &ImportOptions) -> ImportJobId {
        self.store.create(options).unwrap().id
    }

    fn run(&self, id: ImportJobId) -> StoredImportJob {
        let run = self.store.start(&self.catalog, id).unwrap();
        run.run(&ImportProgress::default()).unwrap()
    }

    /// Run until a place is reached for the `count`th time, and end there without any cleanup.
    fn crash(&self, id: ImportJobId, place: Reached, count: usize) {
        let run = self.store.start(&self.catalog, id).unwrap();
        let mut left = count;
        let hook = move |reached| {
            if reached == place {
                left -= 1;
                if left == 0 {
                    resume_unwind(Box::new(place));
                }
            }
        };
        let run = AssertUnwindSafe(|| run.run(&ImportProgress::default()));
        let result = with_hook(hook, || catch_unwind(run));
        assert!(result.is_err(), "{place:?} was not reached");
        let job = self.job(id);
        assert_eq!(job.state, ImportJobState::Interrupted);
    }

    fn job(&self, id: ImportJobId) -> StoredImportJob {
        let jobs = self.store.load().unwrap().jobs;
        jobs.into_iter().find(|job| job.id == id).unwrap()
    }

    fn names(&self, folder: &str) -> Vec<String> {
        let entries = std::fs::read_dir(self.path(folder)).unwrap();
        let mut names: Vec<_> = entries
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    fn catalog_names(&self) -> Vec<String> {
        let images = self.catalog.list_images().unwrap();
        let mut names: Vec<_> = images.into_iter().map(|image| image.filename).collect();
        names.sort();
        names
    }

    /// Number of photos in the virtual folder of the import.
    fn in_folder(&self) -> usize {
        let library = Library::load(&self.catalog).unwrap();
        let photos = library.count(Place::AllPhotos);
        photos - library.count(Place::Unsorted)
    }
}

/// Says that everything in `card` is on a memory card, and writes down what was there when it was
/// ejected.
struct TestEjector<'a> {
    setup: &'a Setup,
    problem: Option<&'static str>,
    left: RefCell<Vec<Vec<String>>>,
}

impl VolumeEjector for TestEjector<'_> {
    fn card_of(&self, path: &Path) -> Option<PathBuf> {
        let card = self.setup.path("card");
        path.starts_with(&card).then_some(card)
    }

    fn eject(&self, card: &Path) -> std::io::Result<()> {
        assert_eq!(card, self.setup.path("card"));
        // The app can be closed while this takes long, and the import is complete then.
        let jobs = self.setup.store.read().unwrap().jobs;
        assert_eq!(jobs[0].state, ImportJobState::Completed);
        self.left.borrow_mut().push(self.setup.names("card"));
        self.problem
            .map_or(Ok(()), |text| Err(std::io::Error::other(text)))
    }
}

impl<'a> TestEjector<'a> {
    fn new(setup: &'a Setup, problem: Option<&'static str>) -> Self {
        let left = RefCell::default();
        Self {
            setup,
            problem,
            left,
        }
    }

    fn run(&self, id: ImportJobId, progress: &ImportProgress) -> StoredImportJob {
        let run = self.setup.store.start(&self.setup.catalog, id).unwrap();
        run.run_and_eject(progress, self).unwrap();
        // As the history shows it later.
        self.setup.job(id)
    }
}

fn ejecting(mut options: ImportOptions) -> ImportOptions {
    options.destination.as_mut().unwrap().eject_source = true;
    options
}

#[test]
fn test_the_card_is_ejected_after_everything_else() {
    for remove_source in [false, true] {
        let setup = Setup::new();
        let card = setup.card();
        let mut options = ejecting(setup.options(remove_source));
        if remove_source {
            options.source = ImportSource::Files(card.to_vec());
        }
        let ejector = TestEjector::new(&setup, None);
        let job = ejector.run(setup.create(&options), &ImportProgress::default());
        let left: &[&str] = if remove_source { &[] } else { &ALL };
        assert_eq!(*ejector.left.borrow(), [left]);
        let report = job.report();
        assert_eq!((report.added, job.state), (3, ImportJobState::Completed));
        assert_eq!(report.ejected, [setup.path("card")]);
        assert!(report.not_ejected.is_empty());
    }
}

#[test]
fn test_the_card_stays_unless_the_user_wants_it_ejected() {
    let setup = Setup::new();
    setup.card();
    let ejector = TestEjector::new(&setup, None);
    let id = setup.create(&setup.options(false));
    let report = ejector.run(id, &ImportProgress::default()).report();
    assert!(report.ejected.is_empty() && report.not_ejected.is_empty());
    assert!(ejector.left.borrow().is_empty());
}

#[test]
fn test_a_card_that_cannot_be_ejected_does_not_fail_the_import() {
    let setup = Setup::new();
    setup.card();
    let ejector = TestEjector::new(&setup, Some("target is busy"));
    let id = setup.create(&ejecting(setup.options(false)));
    let job = ejector.run(id, &ImportProgress::default());
    assert_eq!(
        (job.state, &job.problem),
        (ImportJobState::Completed, &None)
    );
    let report = job.report();
    assert_eq!((report.added, report.failed.len()), (3, 0));
    assert!(report.ejected.is_empty());
    let problem = FailedFile {
        path: setup.path("card"),
        reason: "target is busy".into(),
    };
    assert_eq!(report.not_ejected, [problem]);
}

#[test]
fn test_a_drive_with_photos_of_the_library_is_not_ejected() {
    let setup = Setup::new();
    let [photo, ..] = setup.card();
    let mut options = setup.options(false);
    options.destination = None;
    options.selection = Some([photo.clone()].into());
    // It is used where it is.
    assert_eq!(setup.run(setup.create(&options)).report().added, 1);

    let ejector = TestEjector::new(&setup, None);
    let id = setup.create(&ejecting(setup.options(false)));
    let report = ejector.run(id, &ImportProgress::default()).report();
    assert!(ejector.left.borrow().is_empty() && report.ejected.is_empty());
    assert_eq!(report.not_ejected.len(), 1);

    // Another card at the same place, such as the same drive letter.
    std::fs::remove_file(photo).unwrap();
    setup.photo("card/other.png", 9);
    let id = setup.create(&ejecting(setup.options(false)));
    let report = ejector.run(id, &ImportProgress::default()).report();
    assert_eq!(report.ejected, [setup.path("card")]);
}

#[test]
fn test_a_stopped_import_keeps_the_card_until_it_is_finished() {
    let setup = Setup::new();
    setup.card();
    let ejector = TestEjector::new(&setup, None);
    let id = setup.create(&ejecting(setup.options(false)));
    let progress = ImportProgress::default();
    progress.interrupt();
    let job = ejector.run(id, &progress);
    assert_eq!(job.state, ImportJobState::Interrupted);
    assert!(ejector.left.borrow().is_empty());
    let job = ejector.run(id, &ImportProgress::default());
    assert_eq!(job.report().ejected, [setup.path("card")]);
}

const ALL: [&str; 3] = ["a.png", "b.png", "c.png"];

/// Photos next to and inside of the folder of a project, imported together and moved.
#[test]
fn test_files_in_a_project_folder_stay() {
    let setup = Setup::new();
    let folder = lumenark_core::ProjectFolder::new(setup.path("work/smith"));
    std::fs::create_dir_all(&folder.path).unwrap();
    let mut library = Library::load(&setup.catalog).unwrap();
    let project = library.create_project(&setup.catalog, "Smith").unwrap();
    let settings = lumenark_core::ProjectSettings {
        disk_folder: Some(folder),
        ..Default::default()
    };
    library
        .set_project_settings(&setup.catalog, project, &settings)
        .unwrap();
    let place = library
        .project_place(&setup.catalog, Some(project))
        .unwrap();
    let place = place.unwrap();

    let outside = setup.photo("work/a.png", 1);
    let inside = setup.photo("work/smith/old/b.png", 2);
    let sidecar = setup.path("work/smith/old/b.xmp");
    std::fs::write(&sidecar, "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"/>").unwrap();
    // The library gets this photo from the other folder first.
    let twin = setup.photo("work/smith/old/c.png", 1);
    let export = setup.photo("work/smith/Exports/b.png", 4);
    let mut options = setup.options(true);
    options.source = ImportSource::Folder(setup.path("work"));
    options.destination = Some(Destination {
        remove_source: true,
        ..place.destination(false)
    });
    let id = setup.create(&options);
    assert_eq!(setup.store.load().unwrap().jobs[0].id, id);
    let job = setup.run(id);
    let report = job.report();
    assert_eq!((report.added, report.duplicates), (2, 1));
    assert_eq!(setup.names("work/smith/Originals"), ["a.png"]);
    assert!(!outside.exists());
    for file in [&inside, &sidecar, &twin, &export] {
        assert!(file.exists(), "{}", file.display());
    }
    assert!(setup.catalog.has_file(&inside).unwrap());
    assert!(!setup.catalog.has_file(&export).unwrap());

    // The project got another folder, but the import continues with its own one. If that is
    // missing, it is not created.
    let id = setup.create(&options);
    std::fs::rename(setup.path("work/smith"), setup.path("moved")).unwrap();
    let result = setup.store.start(&setup.catalog, id).map(|_| ());
    assert!(
        matches!(result, Err(ServiceError::DestinationMissing(_))),
        "{result:?}"
    );
    assert!(!setup.path("work/smith").exists());
}

/// Continue an import, and undo what that run added.
#[test]
fn test_undo_an_import() {
    let setup = Setup::new();
    setup.card();
    let options = ImportOptions {
        keywords: vec![vec!["Places".into(), "Rome".into()]],
        ..setup.options(true)
    };
    let id = setup.create(&options);
    // The first photo is from an earlier run, which was another step.
    setup.crash(id, Reached::Committed, 2);
    let first = setup.catalog.find_by_path(&setup.path("library/a.png"));
    let first = first.unwrap().unwrap().id;
    let other = setup.photo("other.png", 9);
    let run = setup.store.start(&setup.catalog, id).unwrap();
    let (job, added) = run.run_undoable(&ImportProgress::default()).unwrap();
    assert_eq!((job.report().added, added.photos.len()), (3, 2));
    // They existed before that run, and the photo of the earlier one needs them.
    assert_eq!(added.nodes, []);

    let mut library = Library::load(&setup.catalog).unwrap();
    library.record_import(&setup.catalog, added.clone());
    let copy = setup.catalog.create_variant(added.photos[0]).unwrap().id;
    library.reload(&setup.catalog).unwrap();
    library.set_rating(&setup.catalog, &[copy], 4).unwrap();
    assert_eq!(library.import_to_undo(), None);
    library.undo(&setup.catalog).unwrap();
    assert_eq!(library.import_to_undo().unwrap().len(), 3);

    let step = library.undo(&setup.catalog).unwrap().unwrap();
    assert_eq!((step.removed.len(), step.restored.len()), (3, 0));
    let left: Vec<_> = library.images().iter().map(|image| image.id).collect();
    assert_eq!(left, [first]);
    // Only the library changes.
    assert_eq!(setup.names("library"), ["a.png", "b.png", "c.png"]);
    assert!(other.exists());

    let step = library.redo(&setup.catalog).unwrap().unwrap();
    assert_eq!((step.removed.len(), step.restored.len()), (0, 3));
    assert_eq!(setup.in_folder(), 4);

    // After another change, nothing is kept of the photos.
    library.undo(&setup.catalog).unwrap();
    library.set_rating(&setup.catalog, &[first], 2).unwrap();
    assert_eq!(library.kind_of_redo(), None);
    assert_eq!(library.redo(&setup.catalog).unwrap(), None);
}

/// Folders and keywords go with the photos that they were created for.
#[test]
fn test_undo_an_import_with_new_folders() {
    let setup = Setup::new();
    setup.card();
    let options = ImportOptions {
        keywords: vec![vec!["Places".into(), "Rome".into()]],
        ..setup.options(false)
    };
    let run = setup.store.start(&setup.catalog, setup.create(&options));
    let (_, added) = run.unwrap().run_undoable(&Default::default()).unwrap();
    let mut library = Library::load(&setup.catalog).unwrap();
    library.record_import(&setup.catalog, added);
    let nodes = |library: &Library| (library.folders().len(), library.keywords().len());
    assert_eq!(nodes(&library), (1, 2));
    library.undo(&setup.catalog).unwrap();
    assert_eq!((nodes(&library), library.images().len()), ((0, 0), 0));
    library.redo(&setup.catalog).unwrap();
    assert_eq!((nodes(&library), library.images().len()), ((1, 2), 3));
    assert_eq!(setup.in_folder(), 3);
}

/// Photos that the library had before are not a part of the step.
#[test]
fn test_import_without_new_photos_is_no_step() {
    let setup = Setup::new();
    setup.card();
    let options = setup.options(false);
    setup.run(setup.create(&options));
    let run = setup.store.start(&setup.catalog, setup.create(&options));
    let (job, added) = run.unwrap().run_undoable(&Default::default()).unwrap();
    assert_eq!(job.report().duplicates, 3);
    let mut library = Library::load(&setup.catalog).unwrap();
    library.record_import(&setup.catalog, added);
    assert_eq!(library.kind_of_undo(), None);
    assert_eq!(library.import_to_undo(), None);
}

#[test]
fn test_import_without_interruption() {
    let setup = Setup::new();
    let sources = setup.card();
    std::fs::write(setup.path("card/notes.txt"), "").unwrap();
    let job = setup.run(setup.create(&setup.options(true)));
    assert_eq!(
        (job.state, job.progress()),
        (ImportJobState::Completed, (3, 3))
    );
    let report = job.report();
    assert_eq!((report.added, report.unsupported), (3, 1));
    assert_eq!(report.photos[0].source, sources[0]);
    assert_eq!(report.photos[0].path, setup.path("library/a.png"));
    assert!(report.photos.iter().all(|photo| photo.is_new));
    assert!(report.failed.is_empty() && report.not_removed.is_empty());
    assert_eq!(setup.names("card"), ["notes.txt"]);
    assert_eq!(
        (setup.catalog_names(), setup.in_folder()),
        (ALL.map(String::from).to_vec(), 3)
    );
}

#[test]
fn test_crash_at_any_place() {
    use Reached::*;
    for place in [Reading, Reserved, Copied, Committed, Removing, Removed] {
        for remove_source in [false, true] {
            if !remove_source && matches!(place, Removing | Removed) {
                continue;
            }
            let setup = Setup::new();
            let sources = setup.card();
            std::fs::write(setup.path("card/b.png.xmp"), "<x/>").unwrap();
            let id = setup.create(&setup.options(remove_source));
            setup.crash(id, place, 2);
            if place == Reserved {
                // A part was written before the crash.
                let content = std::fs::read(&sources[1]).unwrap();
                std::fs::write(setup.path("library/b.png"), &content[..20]).unwrap();
            }
            let before = setup.job(id).progress().0;

            let job = setup.run(id);
            let context = format!("{place:?}, remove: {remove_source}, {job:#?}");
            assert_eq!(job.state, ImportJobState::Completed, "{context}");
            let report = job.report();
            assert!(before < 3 && report.failed.is_empty(), "{context}");
            assert_eq!((report.added, report.duplicates), (3, 0), "{context}");
            assert!(report.not_removed.is_empty(), "{context}");
            // Nothing is there twice, incomplete, or missing.
            assert_eq!(setup.catalog_names(), ALL, "{context}");
            assert_eq!(setup.in_folder(), 3, "{context}");
            let copies = ["a.png", "b.png", "b.png.xmp", "c.png"];
            assert_eq!(setup.names("library"), copies, "{context}");
            for image in setup.catalog.list_images().unwrap() {
                assert_eq!(compute_file_hash(&image.path).unwrap(), image.file_hash);
            }
            let left = setup.names("card");
            if remove_source {
                assert!(left.is_empty(), "{context} {left:?}");
            } else {
                assert_eq!(left, copies, "{context}");
            }
        }
    }
}

#[test]
fn test_crash_again_while_continuing() {
    let setup = Setup::new();
    setup.card();
    let id = setup.create(&setup.options(true));
    setup.crash(id, Reached::Committed, 1);
    // While it checks what happened to the first photo.
    setup.crash(id, Reached::Reading, 1);
    setup.crash(id, Reached::Removing, 1);
    let job = setup.run(id);
    assert_eq!((job.report().added, job.attempts), (3, 4));
    assert_eq!(setup.catalog_names(), ALL);
    assert!(setup.names("card").is_empty());
}

#[test]
fn test_chosen_duplicates_are_imported_once() {
    for place in [Reached::Copied, Reached::Committed] {
        let setup = Setup::new();
        let old = setup.photo("card/old.png", 9);
        let import = ImportJob::new(&setup.catalog, setup.options(true)).unwrap();
        import.run(&ImportProgress::default()).unwrap();
        assert!(!old.exists());
        let [a, b, _] = setup.card();
        // The same content as the photo in the library.
        setup.photo("card/a.png", 9);
        let mut options = setup.options(false);
        let replaced = setup.path("library/old.png");
        options.duplicates = HashMap::from([
            (a, DuplicateAction::KeepBoth),
            (b, DuplicateAction::Replace(replaced)),
        ]);
        let id = setup.create(&options);
        setup.crash(id, place, 1);
        setup.crash(id, place, 1);
        let report = setup.run(id).report();
        assert_eq!((report.added, report.replaced), (2, 1), "{report:?}");
        assert!(report.failed.is_empty(), "{report:?}");
        assert_eq!(setup.catalog_names(), ALL);
        let files = ["a.png", "b.png", "c.png", "old.png"];
        assert_eq!(setup.names("library"), files);
    }
}

/// New photos have no file in the library before they are imported.
#[test]
fn test_new_photos_that_are_kept_together() {
    let setup = Setup::new();
    let [a, b, c] = setup.card();
    let mut options = setup.options(false);
    let missing = setup.path("card/missing.png");
    options.comparison.kept_together = vec![vec![a, c, missing.clone()], vec![b, missing]];
    let id = setup.create(&options);
    setup.crash(id, Reached::Committed, 2);
    let kept = || {
        let decision = |name: &str| {
            let photo = setup.path("library").join(name);
            let photo = setup.catalog.find_by_path(&photo).unwrap().unwrap();
            let kept = setup.catalog.kept_photos().unwrap();
            let decisions = kept.of(&photo.file_hash).iter();
            decisions.map(|kept| kept.decision).collect::<Vec<_>>()
        };
        ["a.png", "b.png"].map(decision)
    };
    assert_eq!(kept(), [Vec::<i64>::new(), Vec::new()]);
    assert_eq!(setup.run(id).report().added, 3);
    let [a, b] = kept();
    assert_eq!((a.len(), b.len()), (1, 0));
    let photo = setup.path("library/c.png");
    let photo = setup.catalog.find_by_path(&photo).unwrap().unwrap();
    let known = setup.catalog.kept_photos().unwrap();
    assert_eq!(known.of(&photo.file_hash)[0].decision, a[0]);
}

#[test]
fn test_identical_new_photos_that_are_kept() {
    let setup = Setup::new();
    let photos = ["a", "b"].map(|name| setup.photo(&format!("card/{name}.png"), 5));
    let mut options = setup.options(false);
    options.duplicates = photos
        .iter()
        .map(|photo| (photo.clone(), DuplicateAction::KeepBoth))
        .collect();
    options.comparison.kept_together = vec![photos.to_vec()];
    let report = setup.run(setup.create(&options)).report();
    assert_eq!((report.added, report.duplicates), (2, 0), "{report:?}");
    let photo = setup.path("library/a.png");
    let photo = setup.catalog.find_by_path(&photo).unwrap().unwrap();
    let kept = setup.catalog.kept_photos().unwrap();
    assert_eq!(kept.of(&photo.file_hash)[0].files, 2);
}

#[test]
fn test_pairs_stay_together() {
    for (place, count) in [
        (Reached::Committed, 1),
        (Reached::Removing, 1),
        (Reached::Copied, 2),
        (Reached::Committed, 2),
        (Reached::Removing, 2),
    ] {
        let setup = Setup::new();
        std::fs::create_dir(setup.path("card")).unwrap();
        std::fs::write(
            setup.path("card/a.dng"),
            crate::library::pairs::sample_raw(1),
        )
        .unwrap();
        let jpeg = setup.path("card/a.jpg");
        RgbImage::new(6, 4).save(&jpeg).unwrap();
        let id = setup.create(&setup.options(true));
        setup.crash(id, place, count);
        let report = setup.run(id).report();
        assert_eq!(
            (report.added, report.combined),
            (1, 1),
            "{place:?} {report:?}"
        );
        assert_eq!(setup.catalog_names(), ["a.dng"]);
        let companion = setup.catalog.companion_of(&setup.path("library/a.dng"));
        let companion = companion.unwrap().unwrap();
        assert_eq!(companion.path, setup.path("library/a.jpg"));
        assert!(setup.names("card").is_empty());
    }
}

#[test]
fn test_import_without_copies() {
    let setup = Setup::new();
    setup.card();
    let options = ImportOptions {
        destination: None,
        ..setup.options(false)
    };
    let id = setup.create(&options);
    setup.crash(id, Reached::Committed, 2);
    let report = setup.run(id).report();
    assert_eq!((report.added, report.duplicates), (3, 0));
    assert_eq!(
        (setup.catalog_names(), setup.names("card").len()),
        (ALL.map(String::from).to_vec(), 3)
    );
}

#[test]
fn test_source_stays_if_anything_is_uncertain() {
    type Change = fn(&Setup);
    let changes: [(&str, Change); 4] = [
        ("copy changed", |setup| {
            std::fs::write(setup.path("library/a.png"), "x").unwrap()
        }),
        ("copy missing", |setup| {
            std::fs::remove_file(setup.path("library/a.png")).unwrap()
        }),
        ("not in the library", |setup| {
            let path = setup.path("library/a.png");
            let id = setup.catalog.find_by_path(&path).unwrap().unwrap().id;
            setup.catalog.delete_images(&[id]).unwrap();
        }),
        ("another card", |setup| {
            setup.photo("card/a.png", 77);
        }),
    ];
    for (name, change) in changes {
        let setup = Setup::new();
        let source = setup.photo("card/a.png", 1);
        // So that the destination is not empty.
        setup.photo("library/other.png", 5);
        let id = setup.create(&setup.options(true));
        setup.crash(id, Reached::Removing, 1);
        change(&setup);
        let before = std::fs::read(&source).unwrap();
        let report = setup.run(id).report();
        assert_eq!(report.not_removed.len(), 1, "{name} {report:?}");
        assert_eq!(std::fs::read(&source).unwrap(), before, "{name}");
    }
}

#[test]
fn test_changed_copy_is_not_imported_again() {
    let setup = Setup::new();
    let source = setup.photo("card/a.png", 1);
    let id = setup.create(&setup.options(true));
    setup.crash(id, Reached::Committed, 1);
    let copy = setup.path("library/a.png");
    let content = std::fs::read(&copy).unwrap();
    std::fs::write(&copy, "x").unwrap();
    let job = setup.run(id);
    assert_eq!((job.report().failed.len(), job.report().added), (1, 0));
    assert!(source.exists());
    assert_eq!(setup.catalog_names(), ["a.png"]);

    // Trying again still knows that the library has it.
    std::fs::write(&copy, content).unwrap();
    setup.store.retry_failed(id).unwrap();
    let report = setup.run(id).report();
    assert_eq!((report.failed.len(), report.added), (0, 1));
    assert_eq!(setup.catalog_names(), ["a.png"]);
    assert!(!source.exists());
}

#[test]
fn test_files_of_others_are_not_deleted() {
    let setup = Setup::new();
    let source = setup.photo("card/a.png", 1);
    let id = setup.create(&setup.options(false));
    setup.crash(id, Reached::Reserved, 1);
    // Shorter than the photo, but not a part of it.
    std::fs::write(setup.path("library/a.png"), "mine").unwrap();
    assert_eq!(setup.run(id).report().added, 1);
    assert_eq!(setup.names("library"), ["a.png", "a_1.png"]);
    let kept = std::fs::read(setup.path("library/a.png")).unwrap();
    assert_eq!(kept, b"mine");
    let copy = std::fs::read(setup.path("library/a_1.png")).unwrap();
    assert_eq!(copy, std::fs::read(source).unwrap());
}

#[test]
fn test_missing_drives() {
    for (name, is_mount_point) in [
        ("card", false),
        ("card", true),
        ("library", false),
        ("library", true),
    ] {
        let setup = Setup::new();
        setup.card();
        let id = setup.create(&setup.options(false));
        setup.crash(id, Reached::Copied, 2);
        let (folder, away) = (setup.path(name), setup.path("away"));
        std::fs::rename(&folder, &away).unwrap();
        if is_mount_point {
            std::fs::create_dir(&folder).unwrap();
        }
        let error = setup.store.start(&setup.catalog, id).err().unwrap();
        let is_expected = match error {
            ServiceError::SourceMissing(path) => name == "card" && path == folder,
            ServiceError::DestinationMissing(path) => name == "library" && path == folder,
            _ => false,
        };
        assert!(is_expected);
        assert_eq!(setup.job(id).state, ImportJobState::Interrupted);
        if is_mount_point {
            assert!(setup.names(name).is_empty());
            std::fs::remove_dir(&folder).unwrap();
        } else {
            assert!(!folder.exists());
        }

        std::fs::rename(&away, &folder).unwrap();
        assert_eq!(setup.run(id).report().added, 3);
        assert_eq!(setup.names("library"), ALL);
    }
}

#[test]
fn test_drive_disappears_during_the_import() {
    for name in ["card", "library"] {
        let setup = Setup::new();
        setup.card();
        let id = setup.create(&setup.options(false));
        let run = setup.store.start(&setup.catalog, id).unwrap();
        let (folder, away) = (setup.path(name), setup.path("away"));
        let mut count = 0;
        let hook = {
            let (folder, away) = (folder.clone(), away.clone());
            move |place| {
                count += usize::from(place == Reached::Committed);
                if place == Reached::Committed && count == 1 {
                    std::fs::rename(&folder, &away).unwrap();
                }
            }
        };
        let job = with_hook(hook, || run.run(&ImportProgress::default()).unwrap());
        assert_eq!(job.state, ImportJobState::Interrupted);
        assert!(job.problem.is_some() && !job.has_failed_files(), "{job:#?}");
        std::fs::rename(&away, &folder).unwrap();
        let report = setup.run(id).report();
        assert_eq!((report.added, report.failed.len()), (3, 0));
        assert_eq!(setup.catalog_names(), ALL);
    }
}

#[test]
fn test_cancel_while_reading() {
    // Each photo is read three times: to hash it, to copy it, and to check the copy. Each time
    // reaches the place twice, at its start and at its end.
    for count in 1..=12 {
        for is_interrupted in [false, true] {
            let setup = Setup::new();
            setup.card();
            let id = setup.create(&setup.options(true));
            let run = setup.store.start(&setup.catalog, id).unwrap();
            let progress = Arc::new(ImportProgress::default());
            let reads = Rc::new(Cell::new(0));
            let hook = {
                let (progress, reads) = (Arc::clone(&progress), Rc::clone(&reads));
                move |place| {
                    if place != Reached::Reading {
                        return;
                    }
                    reads.set(reads.get() + 1);
                    if reads.get() == count && is_interrupted {
                        progress.interrupt();
                    } else if reads.get() == count {
                        progress.cancel();
                    }
                }
            };
            let job = with_hook(hook, || run.run(&progress).unwrap());
            assert_eq!(reads.get(), count, "It did not stop at once");
            let expected = if is_interrupted {
                ImportJobState::Interrupted
            } else {
                ImportJobState::Cancelled
            };
            assert_eq!(
                (job.state, job.report().is_cancelled),
                (expected, !is_interrupted)
            );
            let done = (count - 1) / 6;
            assert_eq!(
                (job.progress().0, setup.names("library").len()),
                (done, done)
            );
            assert_eq!(setup.names("card").len(), 3 - done);
            assert_eq!(setup.job(id), job);

            // The user can still change their mind.
            assert_eq!(setup.run(id).report().added, 3);
            assert_eq!(setup.catalog_names(), ALL);
        }
    }
}

#[test]
fn test_progress_that_cannot_be_stored_stops_the_import() {
    let setup = Setup::new();
    let sources = setup.card();
    let id = setup.create(&setup.options(true));
    let run = setup.store.start(&setup.catalog, id).unwrap();
    // The journal can only be read.
    let journal = setup.path(&format!("import-jobs/{id}.log"));
    let journal = File::open(journal).unwrap();
    let active = run.import.active.as_ref().unwrap();
    active.borrow_mut().replace_journal(journal);
    let result = run.run(&ImportProgress::default());
    assert!(matches!(result, Err(ServiceError::JobStore(_))));
    assert!(sources.iter().all(|path| path.exists()));
    assert!(setup.catalog_names().is_empty() && setup.names("library").is_empty());
}

#[test]
fn test_failed_files_are_tried_again() {
    let setup = Setup::new();
    let [_, b, _] = setup.card();
    let content = std::fs::read(&b).unwrap();
    std::fs::write(&b, "damaged").unwrap();
    let id = setup.create(&setup.options(true));
    let job = setup.run(id);
    assert_eq!(
        (job.state, job.progress()),
        (ImportJobState::Completed, (3, 3))
    );
    let report = job.report();
    assert_eq!((report.added, report.failed.len()), (2, 1));
    assert_eq!(report.failed[0].path, b);

    std::fs::write(&b, content).unwrap();
    setup.store.retry_failed(id).unwrap();
    let job = setup.run(id);
    let attempts: Vec<_> = job
        .files
        .iter()
        .flatten()
        .map(|file| file.attempts)
        .collect();
    assert_eq!(attempts, [1, 2, 1]);
    assert_eq!((job.report().added, job.report().failed.len()), (3, 0));
    assert_eq!(setup.catalog_names(), ALL);
}

#[test]
fn test_source_that_cannot_be_read() {
    let setup = Setup::new();
    let id = setup.create(&setup.options(false));
    let result = setup.store.start(&setup.catalog, id);
    assert!(matches!(result.err(), Some(ServiceError::SourceMissing(_))));
    assert_eq!(setup.job(id).state, ImportJobState::Pending);
    assert!(!setup.path("library").exists());

    // A job of another catalog has the wrong library.
    std::fs::create_dir(setup.path("other")).unwrap();
    let other = Catalog::create(&setup.path("other/test.lumcat")).unwrap();
    let result = setup.store.start(&other, id);
    assert!(matches!(result.err(), Some(ServiceError::JobMissing)));
}

/// Options for single files that were dropped, with the chosen files as the selection.
fn files_options(setup: &Setup, paths: &[PathBuf]) -> ImportOptions {
    ImportOptions {
        source: ImportSource::Files(paths.to_vec()),
        selection: Some(paths.iter().cloned().collect()),
        destination: Some(Destination {
            path: setup.path("library"),
            by_date: false,
            remove_source: false,
            eject_source: false,
            project_folder: None,
        }),
        new_folder: None,
        ..setup.options(false)
    }
}

#[test]
fn test_recorded_import_of_single_files() {
    let setup = Setup::new();
    let first = setup.photo("one/a.png", 1);
    let second = setup.photo("two/b.png", 2);
    // A file that was not dropped is not imported, even next to a dropped one.
    setup.photo("one/other.png", 3);
    let paths = vec![first.clone(), second.clone()];
    let id = setup.create(&files_options(&setup, &paths));
    let job = setup.run(id);
    assert_eq!(job.state, ImportJobState::Completed);
    assert_eq!(job.report().added, 2, "{job:?}");
    assert_eq!(setup.names("library"), ["a.png", "b.png"]);
    assert_eq!(setup.catalog_names(), ["a.png", "b.png"]);
    // The sources stay, because removing them was not chosen.
    assert!(first.exists() && second.exists());
}

#[test]
fn test_continued_import_of_single_files() {
    let setup = Setup::new();
    let paths = vec![
        setup.photo("one/a.png", 1),
        setup.photo("two/b.png", 2),
        setup.photo("three/c.png", 3),
    ];
    let id = setup.create(&files_options(&setup, &paths));
    setup.crash(id, Reached::Committed, 2);
    let job = setup.run(id);
    assert_eq!(job.state, ImportJobState::Completed);
    // Each file is in the library exactly once, also after the interruption.
    assert_eq!(job.report().added, 3, "{job:?}");
    assert_eq!(setup.names("library"), ["a.png", "b.png", "c.png"]);
    assert_eq!(setup.catalog_names(), ["a.png", "b.png", "c.png"]);
}

#[test]
fn test_single_files_import_reports_a_missing_file() {
    let setup = Setup::new();
    let first = setup.photo("one/a.png", 1);
    let second = setup.photo("two/b.png", 2);
    let paths = vec![first, second.clone()];
    let id = setup.create(&files_options(&setup, &paths));
    std::fs::remove_file(&second).unwrap();
    let result = setup.store.start(&setup.catalog, id);
    assert!(matches!(result.err(), Some(ServiceError::SourceMissing(path)) if path == second));
    assert_eq!(setup.job(id).state, ImportJobState::Pending);
}

#[test]
fn test_single_files_recreate_their_parent_folders() {
    let setup = Setup::new();
    let paths = vec![setup.photo("one/a.png", 1), setup.photo("two/b.png", 2)];
    let mut options = files_options(&setup, &paths);
    options.recreate_folders = true;
    let id = setup.create(&options);
    setup.run(id);
    let folders = setup.catalog.folders().unwrap();
    let names: Vec<_> = folders.iter().map(|folder| folder.name.as_str()).collect();
    assert_eq!(names, ["one", "two"]);
}
