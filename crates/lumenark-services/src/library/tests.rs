use std::path::Path;

use chrono::NaiveDate;
use lumenark_catalog::TreeKind;
use lumenark_core::{CameraInfo, ImageFormat, PhotoFilter, Place, ProjectSettings, SmartRule};

use super::*;

fn library(names: &[&str]) -> (Catalog, Library, Vec<ImageId>) {
    let catalog = Catalog::in_memory().unwrap();
    let mut ids = Vec::new();
    for (day, name) in (1..).zip(names) {
        let path = format!("/photos/{name}").into();
        let mut image = ImageRef::new(path, 60, 40, ImageFormat::Jpeg, String::new());
        let date = NaiveDate::from_ymd_opt(2025, 3, day).unwrap();
        image.captured_at = date.and_hms_opt(23, 0, 0);
        catalog.insert_image(&image).unwrap();
        ids.push(image.id);
    }
    let library = Library::load(&catalog).unwrap();
    (catalog, library, ids)
}

#[test]
fn test_places() {
    let (catalog, mut library, ids) = library(&["a.jpg", "b.jpg", "c.jpg"]);
    let all = PhotoFilter::default();
    let trips = library.create_folder(&catalog, None, "Trips").unwrap();
    let italy = library
        .create_folder(&catalog, Some(trips), "Italy")
        .unwrap();
    library.add_to_folder(&catalog, trips, &ids[..1]).unwrap();
    library.add_to_folder(&catalog, italy, &ids[..2]).unwrap();

    assert_eq!(
        library.photos(Place::AllPhotos, &all),
        [ids[2], ids[1], ids[0]]
    );
    // Each photo once, although one is in both folders.
    assert_eq!(library.photos(Place::Folder(trips), &all), [ids[1], ids[0]]);
    assert_eq!(library.count(Place::Folder(trips)), 2);
    assert_eq!(library.photos(Place::Unsorted, &all), [ids[2]]);
    assert_eq!(library.count(Place::Unsorted), 1);
    let counts = library.folder_counts();
    assert_eq!((counts[&trips], counts[&italy]), (2, 2));

    // Otherwise the photo would still be shown.
    library
        .remove_from_folder(&catalog, trips, &ids[..1])
        .unwrap();
    assert_eq!(library.photos(Place::Folder(trips), &all), [ids[1]]);
    assert_eq!(library.count(Place::AllPhotos), 3);

    // The memory contains the same as the catalog.
    let reloaded = Library::load(&catalog).unwrap();
    assert_eq!(reloaded.photos(Place::Folder(trips), &all), [ids[1]]);

    library.delete_folder(&catalog, trips).unwrap();
    assert_eq!(library.count(Place::Unsorted), 3);
}

#[test]
fn test_projects() {
    let (catalog, mut library, ids) = library(&["a.jpg", "b.jpg", "c.jpg"]);

    // Create a project and a regular folder.
    let project = library.create_project(&catalog, "Wedding").unwrap();
    let folder = library.create_folder(&catalog, None, "Trips").unwrap();

    // The project is marked as a project, the folder is not.
    let folders = library.folders();
    let project_folder = folders.iter().find(|f| f.id == project).unwrap();
    let regular_folder = folders.iter().find(|f| f.id == folder).unwrap();
    assert!(project_folder.is_project);
    assert!(!regular_folder.is_project);
    assert_eq!(project_folder.parent, None);

    // projects() returns only projects.
    let projects = library.projects();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0].id, project);

    // A project can contain subfolders.
    let subfolder = library
        .create_folder(&catalog, Some(project), "Ceremony")
        .unwrap();
    library.add_to_folder(&catalog, project, &ids[..1]).unwrap();
    library
        .add_to_folder(&catalog, subfolder, &ids[1..2])
        .unwrap();

    // The project view shows photos in the project and its subfolders.
    let shown = library.photos(Place::Folder(project), &PhotoFilter::default());
    assert_eq!(shown, [ids[1], ids[0]]);

    // A regular folder can also contain subfolders (unchanged behavior).
    let trips_italy = library
        .create_folder(&catalog, Some(folder), "Italy")
        .unwrap();
    library
        .add_to_folder(&catalog, trips_italy, &ids[2..])
        .unwrap();
    let shown = library.photos(Place::Folder(folder), &PhotoFilter::default());
    assert_eq!(shown, [ids[2]]);

    // Projects persist across reloads.
    let reloaded = Library::load(&catalog).unwrap();
    let projects = reloaded.projects();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0].name, "Wedding");
    assert!(projects[0].is_project);

    // Creating a project with a duplicate name adds a number.
    let project2 = library.create_project(&catalog, "Wedding").unwrap();
    assert_ne!(project, project2);
    let folders = library.folders();
    let names: Vec<_> = folders
        .iter()
        .filter(|f| f.is_project)
        .map(|f| f.name.as_str())
        .collect();
    assert_eq!(names, ["Wedding", "Wedding 2"]);
}

#[test]
fn test_project_for_place() {
    let (catalog, mut library, _ids) = library(&["a.jpg"]);
    let project = library.create_project(&catalog, "Wedding").unwrap();
    let subfolder = library
        .create_folder(&catalog, Some(project), "Ceremony")
        .unwrap();
    let nested = library
        .create_folder(&catalog, Some(subfolder), "Details")
        .unwrap();
    let folder = library.create_folder(&catalog, None, "Trips").unwrap();

    // The project itself, and folders at any depth inside it.
    for place in [project, subfolder, nested] {
        let found = library.project_for_place(&Place::Folder(place));
        assert_eq!(found.map(|f| f.id), Some(project), "place {place:?}");
    }
    // Folders outside a project, and non-folder places, have no project.
    assert!(library.project_for_place(&Place::Folder(folder)).is_none());
    assert!(library.project_for_place(&Place::AllPhotos).is_none());
    assert!(library.project_for_place(&Place::Unsorted).is_none());
    assert!(
        library
            .project_for_place(&Place::Keyword(KeywordId(1)))
            .is_none()
    );

    // Settings follow the same resolution.
    assert!(
        library
            .project_settings_for_place(&catalog, &Place::Folder(nested))
            .unwrap()
            .is_none(),
        "no settings row yet"
    );
    let settings = ProjectSettings {
        default_develop_preset: Some("Portrait".into()),
        ..ProjectSettings::default()
    };
    library
        .set_project_settings(&catalog, project, &settings)
        .unwrap();
    let found = library
        .project_settings_for_place(&catalog, &Place::Folder(nested))
        .unwrap();
    assert_eq!(found, Some(settings));
    assert!(
        library
            .project_settings_for_place(&catalog, &Place::AllPhotos)
            .unwrap()
            .is_none()
    );
}

#[test]
fn test_filter() {
    let (catalog, mut library, ids) = library(&["IMG_1.jpg", "IMG_2.jpg", "DSC_3.jpg"]);
    library.set_rating(&catalog, &ids[1..], 4).unwrap();
    library
        .set_label(&catalog, &ids[..2], Some(ColorLabel::Red))
        .unwrap();
    library.set_flag(&catalog, &ids[..1], Flag::Pick).unwrap();

    let shown = |filter: PhotoFilter| {
        assert!(filter.is_active());
        library.photos(Place::AllPhotos, &filter)
    };
    let default = PhotoFilter::default;
    let day = |day| NaiveDate::from_ymd_opt(2025, 3, day);
    let rated = PhotoFilter {
        min_rating: 4,
        ..default()
    };
    assert_eq!(shown(rated.clone()), [ids[2], ids[1]]);
    let red = vec![ColorLabel::Red, ColorLabel::Blue];
    let rated_and_red = PhotoFilter {
        labels: red,
        ..rated
    };
    assert_eq!(shown(rated_and_red), [ids[1]]);
    let picked = PhotoFilter {
        flag: Some(Flag::Pick),
        ..default()
    };
    assert_eq!(shown(picked), [ids[0]]);
    let text = "img".to_string();
    assert_eq!(shown(PhotoFilter { text, ..default() }), [ids[1], ids[0]]);
    // Both days are included completely.
    let days = PhotoFilter {
        from: day(2),
        to: day(3),
        ..default()
    };
    assert_eq!(shown(days), [ids[2], ids[1]]);
    assert!(!default().is_active());
}

#[test]
fn test_camera_and_lens_filters() {
    let (catalog, mut library, ids) = library(&["a.jpg", "b.jpg", "c.jpg"]);
    let set_camera = |library: &mut Library, id: ImageId, camera: Option<CameraInfo>| {
        let image = library
            .images
            .iter_mut()
            .find(|image| image.id == id)
            .unwrap();
        image.camera = camera;
    };
    set_camera(
        &mut library,
        ids[0],
        Some(CameraInfo {
            maker: Some("Canon".into()),
            model: Some("EOS R5".into()),
            lens: Some("RF 50mm f/1.2L".into()),
        }),
    );
    set_camera(
        &mut library,
        ids[1],
        Some(CameraInfo {
            maker: Some("Nikon".into()),
            model: Some("Z6".into()),
            lens: None,
        }),
    );
    // ids[2] remains unread (None), unlike ids[1]'s read but missing lens.
    library.set_rating(&catalog, &ids[1..], 4).unwrap();

    let shown = |filter: PhotoFilter| library.photos(Place::AllPhotos, &filter);
    let default = PhotoFilter::default;
    assert_eq!(
        shown(PhotoFilter {
            camera: "canon".into(),
            ..default()
        }),
        [ids[0]]
    );
    assert_eq!(
        shown(PhotoFilter {
            camera: "eos r5".into(),
            ..default()
        }),
        [ids[0]]
    );
    assert_eq!(
        shown(PhotoFilter {
            camera: "Z6".into(),
            ..default()
        }),
        [ids[1]]
    );
    assert_eq!(
        shown(PhotoFilter {
            lens: "50MM".into(),
            ..default()
        }),
        [ids[0]]
    );
    assert!(
        shown(PhotoFilter {
            lens: "24mm".into(),
            ..default()
        })
        .is_empty()
    );
    assert!(
        shown(PhotoFilter {
            camera: "Canon".into(),
            lens: "24mm".into(),
            ..default()
        })
        .is_empty()
    );

    // OR still lets an unread legacy photo match through another condition.
    let either = PhotoFilter {
        camera: "Canon".into(),
        min_rating: 4,
        match_any: true,
        ..default()
    };
    assert_eq!(shown(either.clone()), [ids[2], ids[1], ids[0]]);
    assert!(
        shown(PhotoFilter {
            match_any: false,
            ..either
        })
        .is_empty()
    );

    let whitespace = PhotoFilter {
        camera: " ".into(),
        lens: "\t".into(),
        ..default()
    };
    assert!(!whitespace.is_active());
    assert_eq!(shown(whitespace), [ids[2], ids[1], ids[0]]);
}

#[test]
fn test_search_finds_cameras_and_lenses() {
    let (catalog, mut library, ids) = library(&["a.jpg", "b.jpg", "Canon.jpg"]);
    let cameras = [
        ("Canon", "EOS R5", Some("RF 50mm f/1.2L")),
        ("SONY", "ILCE-7M5", None),
    ];
    // The camera of the last photo is unknown, but its name contains one.
    for (id, (maker, model, lens)) in ids.iter().zip(cameras) {
        let image = library.images.iter_mut().find(|image| image.id == *id);
        image.unwrap().camera = Some(CameraInfo {
            maker: Some(maker.into()),
            model: Some(model.into()),
            lens: lens.map(Into::into),
        });
    }
    let search = |text: &str| PhotoFilter {
        text: text.into(),
        ..PhotoFilter::default()
    };
    let shown = |text| library.photos(Place::AllPhotos, &search(text));
    assert_eq!(shown("EOS R5"), [ids[0]]);
    assert_eq!(shown("sony"), [ids[1]]);
    assert_eq!(shown("rf 50MM"), [ids[0]]);
    assert_eq!(shown("canon"), [ids[2], ids[0]]);
    // Words can be from different places, but all must be found.
    assert_eq!(shown("a.jpg canon 50mm"), [ids[0]]);
    assert!(shown("sony 50mm").is_empty());

    let rule = SmartRule {
        place: Place::AllPhotos,
        filter: search("eos r5"),
    };
    let folder = library.create_smart_folder(&catalog, "R5", &rule).unwrap();
    let found = library.photos(Place::Folder(folder), &PhotoFilter::default());
    assert_eq!(found, [ids[0]]);
}

#[test]
fn test_chosen_cameras_and_lenses() {
    let (_catalog, mut library, ids) = library(&["a.jpg", "b.jpg", "c.jpg", "d.jpg"]);
    let cameras = [("EOS R5", "RF 50mm"), ("EOS R", "RF 24mm"), ("eos m", " ")];
    for (id, (model, lens)) in ids.iter().zip(cameras) {
        let image = library.images.iter_mut().find(|image| image.id == *id);
        image.unwrap().camera = Some(CameraInfo {
            maker: Some("Canon".into()),
            model: Some(model.into()),
            lens: Some(lens.into()),
        });
    }
    assert_eq!(library.cameras(), ["eos m", "EOS R", "EOS R5"]);
    assert_eq!(library.lenses(), ["RF 24mm", "RF 50mm"]);

    let shown = |cameras: &[&str], lenses: &[&str], match_any| {
        let names = |names: &[&str]| names.iter().map(ToString::to_string).collect();
        let filter = PhotoFilter {
            cameras: names(cameras),
            lenses: names(lenses),
            match_any,
            ..PhotoFilter::default()
        };
        assert!(filter.is_active());
        library.photos(Place::AllPhotos, &filter)
    };
    // Not the R5 as well.
    assert_eq!(shown(&["EOS R"], &[], false), [ids[1]]);
    assert_eq!(shown(&["EOS R", "EOS R5"], &[], false), [ids[1], ids[0]]);
    assert_eq!(shown(&[], &["RF 50mm"], false), [ids[0]]);
    assert!(shown(&["EOS R"], &["RF 50mm"], false).is_empty());
    assert_eq!(shown(&["EOS R"], &["RF 50mm"], true), [ids[1], ids[0]]);
}

#[test]
fn test_filter_match_any() {
    let (catalog, mut library, ids) = library(&["IMG_1.jpg", "IMG_2.jpg", "DSC_3.jpg"]);
    // ids[0]: rating 0, no label, flag Pick
    // ids[1]: rating 4, label Red, no flag
    // ids[2]: rating 4, label Red, no flag
    library.set_rating(&catalog, &ids[1..], 4).unwrap();
    library
        .set_label(&catalog, &ids[..2], Some(ColorLabel::Red))
        .unwrap();
    library.set_flag(&catalog, &ids[..1], Flag::Pick).unwrap();

    let default = PhotoFilter::default;

    // OR mode: rating 4 OR flag Pick.
    // ids[0] has Pick, ids[1] and ids[2] have rating 4. All three match.
    let rating_or_pick = PhotoFilter {
        min_rating: 4,
        flag: Some(Flag::Pick),
        match_any: true,
        ..default()
    };
    assert_eq!(
        library.photos(Place::AllPhotos, &rating_or_pick),
        [ids[2], ids[1], ids[0]]
    );

    // AND mode (default): rating 4 AND flag Pick. No photo has both.
    let rating_and_pick = PhotoFilter {
        min_rating: 4,
        flag: Some(Flag::Pick),
        ..default()
    };
    assert_eq!(library.photos(Place::AllPhotos, &rating_and_pick), []);

    // OR mode: label Red OR rating 4.
    // ids[0] has Red, ids[1] and ids[2] have both. All three match.
    let red_or_rated = PhotoFilter {
        labels: vec![ColorLabel::Red],
        min_rating: 4,
        match_any: true,
        ..default()
    };
    assert_eq!(
        library.photos(Place::AllPhotos, &red_or_rated),
        [ids[2], ids[1], ids[0]]
    );

    // OR mode with only one active condition behaves like AND mode.
    let only_rated = PhotoFilter {
        min_rating: 4,
        match_any: true,
        ..default()
    };
    assert_eq!(
        library.photos(Place::AllPhotos, &only_rated),
        [ids[2], ids[1]]
    );

    // OR mode with no active conditions matches everything.
    let empty_or = PhotoFilter {
        match_any: true,
        ..default()
    };
    assert!(!empty_or.is_active());
    assert_eq!(
        library.photos(Place::AllPhotos, &empty_or),
        [ids[2], ids[1], ids[0]]
    );

    // OR mode: text "img" OR flag Pick.
    // ids[0] and ids[1] have "img" in filename, ids[0] has Pick.
    // ids[2] has neither "img" nor Pick.
    let text_or_pick = PhotoFilter {
        text: "img".to_string(),
        flag: Some(Flag::Pick),
        match_any: true,
        ..default()
    };
    assert_eq!(
        library.photos(Place::AllPhotos, &text_or_pick),
        [ids[1], ids[0]]
    );

    // match_any alone doesn't make a filter active.
    let only_match_any = PhotoFilter {
        match_any: true,
        ..default()
    };
    assert!(!only_match_any.is_active());

    // AND mode is still the default.
    assert!(!default().match_any);
}

#[test]
fn test_keywords_are_found_by_every_level() {
    let (catalog, mut library, ids) = library(&["paris.jpg", "b.jpg", "c.jpg"]);
    library
        .add_keyword_path(&catalog, "Places/France/Paris", &ids[1..2])
        .unwrap();
    let sunset = library
        .add_keyword_path(&catalog, "Sunset", &ids[1..])
        .unwrap();
    let shown = |library: &Library, text: &str| {
        let text = text.to_string();
        let filter = PhotoFilter {
            text,
            ..Default::default()
        };
        library.photos(Place::AllPhotos, &filter)
    };
    assert_eq!(shown(&library, "PARIS"), [ids[1], ids[0]]);
    assert_eq!(shown(&library, "fran"), [ids[1]]);
    assert_eq!(shown(&library, "sunset france"), [ids[1]]);
    assert_eq!(shown(&library, "sunset spain"), []);

    let places = library.keywords().iter().find(|k| k.name == "Places");
    let places = places.unwrap().id;
    assert_eq!(library.count(Place::Keyword(places)), 1);
    assert_eq!(library.count(Place::Keyword(sunset)), 2);
    library
        .remove_keyword(&catalog, places, &ids[1..2])
        .unwrap();
    assert_eq!(library.count(Place::Keyword(places)), 0);
    library.delete_keyword(&catalog, sunset).unwrap();
    assert!(!library.has_place(Place::Keyword(sunset)));
    assert_eq!(shown(&library, "sunset"), []);
}

#[test]
fn test_smart_folder() {
    let (catalog, mut library, ids) = library(&["a.jpg", "b.jpg", "c.jpg"]);
    let keyword = library
        .add_keyword_path(&catalog, "Landscape", &ids[..2])
        .unwrap();
    let rule = SmartRule {
        place: Place::Keyword(keyword),
        filter: PhotoFilter {
            min_rating: 4,
            last_days: Some(30),
            ..Default::default()
        },
    };
    let smart = library
        .create_smart_folder(&catalog, "Good", &rule)
        .unwrap();
    let smart = Place::Folder(smart);
    // The photos were taken on 1, 2, and 3 March.
    let day = |month, day| NaiveDate::from_ymd_opt(2025, month, day).unwrap();
    let all = PhotoFilter::default();
    assert_eq!(library.photos_on(day(3, 31), smart, &all), []);
    library.set_rating(&catalog, &ids, 5).unwrap();
    assert_eq!(library.photos_on(day(3, 31), smart, &all), [ids[1], ids[0]]);
    assert_eq!(library.photos_on(day(4, 1), smart, &all), [ids[1]]);
    assert_eq!(library.count(smart), 0); // much later

    // The filter applies in addition to the rule.
    let text = "a.jpg".to_string();
    let only_a = PhotoFilter { text, ..all };
    assert_eq!(library.photos_on(day(3, 5), smart, &only_a), [ids[0]]);

    let nested = SmartRule {
        place: smart,
        ..Default::default()
    };
    let result = library.create_smart_folder(&catalog, "Nested", &nested);
    assert!(matches!(result, Err(ServiceError::NestedRule)));
}

#[test]
fn test_removing_photos() {
    let (catalog, mut library, ids) = library(&["a.jpg", "b.jpg"]);
    library.add_keyword_path(&catalog, "X", &ids).unwrap();
    library.remove_photos(&catalog, &ids[..1]).unwrap();
    assert!(library.image(ids[0]).is_none());
    assert_eq!(library.image(ids[1]).unwrap().filename, "b.jpg");
    assert_eq!(library.count(Place::Keyword(library.keywords()[0].id)), 1);
}

#[test]
fn test_descriptions_are_changed_and_found() {
    let (catalog, mut library, ids) = library(&["a.jpg", "b.jpg"]);
    let shown = |library: &Library, text: &str| {
        let filter = PhotoFilter {
            text: text.into(),
            ..PhotoFilter::default()
        };
        library.photos(Place::AllPhotos, &filter).len()
    };
    library
        .set_text(&catalog, &ids, DescriptionText::Creator, " Ana Silva ")
        .unwrap();
    library
        .set_text(&catalog, &ids[..1], DescriptionText::Title, "Évora")
        .unwrap();
    library
        .set_location(&catalog, &ids[..1], Some([38.57, -7.91]))
        .unwrap();
    assert_eq!(shown(&library, "SILVA"), 2);
    assert_eq!(shown(&library, "silva évora a.jpg"), 1);
    assert_eq!(shown(&library, "jpgévora"), 0);

    // Texts that were removed are not filled in again.
    library
        .set_text(&catalog, &ids[..1], DescriptionText::Creator, "")
        .unwrap();
    let template = DescriptionTemplate {
        creator: "Me".into(),
        copyright: "© Me".into(),
    };
    let count = library.apply_template(&catalog, &ids, &template).unwrap();
    assert_eq!(count, 2);
    assert_eq!(
        library.apply_template(&catalog, &ids, &template).unwrap(),
        0
    );
    assert_eq!(shown(&library, "ana"), 1);
    let again = Library::load(&catalog).unwrap();
    for id in ids {
        let description = |library: &Library| library.image(id).unwrap().description.clone();
        assert_eq!(description(&again), description(&library));
        assert_eq!(description(&library).copyright.as_deref(), Some("© Me"));
    }
}

/// Everything that a step can change, as text.
fn state(library: &Library, catalog: &Catalog) -> String {
    fn nodes<Id: std::fmt::Debug>(contents: &HashMap<Id, HashSet<ImageId>>) -> Vec<String> {
        let contents = contents.iter().filter(|(_, images)| !images.is_empty());
        let mut nodes: Vec<_> = contents
            .map(|(id, images)| {
                let mut images: Vec<_> = images.iter().map(ToString::to_string).collect();
                images.sort();
                format!("{id:?} {images:?}")
            })
            .collect();
        nodes.sort();
        nodes
    }
    let read = |library: &Library| {
        let contents = nodes(&library.contents);
        let keywords = nodes(&library.keyword_contents);
        format!("{:?} {contents:?} {keywords:?}", library.images)
    };
    let state = read(library);
    assert_eq!(read(&Library::load(catalog).unwrap()), state);
    state
}

#[test]
fn test_decide_about_similar_photos() {
    let catalog = Catalog::in_memory().unwrap();
    let mut insert = |name: &str| {
        let format = ImageFormat::from_extension(name.rsplit_once('.').unwrap().1).unwrap();
        let image = ImageRef::new(name.into(), 60, 40, format, name.into());
        catalog.insert_image(&image).unwrap();
        image.id
    };
    let [small, large, sent, raw, other] = [
        "/small.jpg",
        "/large.png",
        "/sent.jpg",
        "/raw.nef",
        "/other.jpg",
    ]
    .map(&mut insert);
    let copy = catalog.create_variant(sent).unwrap().id;
    let mut library = Library::load(&catalog).unwrap();
    library.set_rating(&catalog, &[small], 5).unwrap();

    // A RAW file needs other edits, and nothing else happens then.
    let result = library.resolve_similar(&catalog, &[(small, raw)], &[sent], &[]);
    assert!(matches!(result, Err(ServiceError::DifferentKind(_))));
    assert_eq!(library.images().len(), 6);

    let removed = library
        .resolve_similar(&catalog, &[(small, large)], &[sent], &[])
        .unwrap();
    assert_eq!(
        HashSet::from_iter(removed),
        HashSet::from([large, sent, copy])
    );
    let image = library.image(small).unwrap();
    assert_eq!(
        (image.path.as_path(), image.rating),
        (Path::new("/large.png"), 5)
    );
    let ids: HashSet<_> = library.images().iter().map(|image| image.id).collect();
    assert_eq!(ids, HashSet::from([small, raw, other]));

    let step = library.undo(&catalog).unwrap().unwrap();
    assert_eq!(
        HashSet::from_iter(step.restored),
        HashSet::from([large, sent, copy])
    );
    assert_eq!(library.image(small).unwrap().path, Path::new("/small.jpg"));
    assert_eq!(library.images().len(), 6);
    let step = library.redo(&catalog).unwrap().unwrap();
    assert_eq!((step.removed.len(), step.changed.len()), (3, 4));
    assert_eq!(library.image(small).unwrap().path, Path::new("/large.png"));
    assert_eq!(
        library.kind_of_undo(),
        Some(LibraryStepKind::ResolveSimilar)
    );
}

#[test]
fn test_undo_and_redo_every_change() {
    let (catalog, mut library, ids) = library(&["a.jpg", "b.jpg", "c.jpg"]);
    let folder = library.create_folder(&catalog, None, "Trips").unwrap();
    let inner = library
        .create_folder(&catalog, Some(folder), "Rome")
        .unwrap();
    let italy = library.create_keyword(&catalog, None, "Italy").unwrap();
    let rome = library
        .create_keyword(&catalog, Some(italy), "Rome")
        .unwrap();
    // Without the steps so far.
    library = Library::load(&catalog).unwrap();
    let template = DescriptionTemplate {
        creator: "Ana".into(),
        copyright: "© Ana".into(),
    };

    type Change = Box<dyn Fn(&mut Library, &Catalog, &[ImageId])>;
    let changes: Vec<(LibraryStepKind, Change)> = vec![
        (
            LibraryStepKind::Rating,
            Box::new(|l, c, ids| l.set_rating(c, &ids[1..], 4).unwrap()),
        ),
        (
            LibraryStepKind::Rating,
            Box::new(|l, c, ids| l.set_rating(c, ids, 2).unwrap()),
        ),
        (
            LibraryStepKind::Label,
            Box::new(|l, c, ids| l.set_label(c, ids, Some(ColorLabel::Red)).unwrap()),
        ),
        (
            LibraryStepKind::Flag,
            Box::new(|l, c, ids| l.set_flag(c, &ids[..1], Flag::Reject).unwrap()),
        ),
        (
            LibraryStepKind::Title,
            Box::new(|l, c, ids| {
                let text = DescriptionText::Title;
                l.set_text(c, &ids[..2], text, "Rome").unwrap();
            }),
        ),
        (
            LibraryStepKind::Location,
            Box::new(|l, c, ids| l.set_location(c, ids, Some([41.9, 12.5])).unwrap()),
        ),
        (
            LibraryStepKind::Location,
            Box::new(|l, c, ids| l.set_location(c, &ids[..1], None).unwrap()),
        ),
        (
            LibraryStepKind::CreatorAndCopyright,
            Box::new(move |l, c, ids| {
                l.apply_template(c, ids, &template).unwrap();
            }),
        ),
        (
            LibraryStepKind::AddToFolder,
            Box::new(move |l, c, ids| l.add_to_folder(c, folder, &ids[..2]).unwrap()),
        ),
        (
            LibraryStepKind::AddToFolder,
            Box::new(move |l, c, ids| l.add_to_folder(c, inner, &ids[1..]).unwrap()),
        ),
        (
            LibraryStepKind::RemoveFromFolder,
            Box::new(move |l, c, ids| l.remove_from_folder(c, folder, &ids[1..]).unwrap()),
        ),
        (
            LibraryStepKind::AddKeyword,
            Box::new(move |l, c, ids| l.add_keyword(c, rome, ids).unwrap()),
        ),
        (
            LibraryStepKind::AddKeyword,
            Box::new(|l, c, ids| {
                assert_eq!(l.add_keyword_paths(c, &["Sea", "Italy", "Boat"], ids), 3);
            }),
        ),
        (
            LibraryStepKind::RemoveKeyword,
            Box::new(move |l, c, ids| l.remove_keyword(c, italy, &ids[..2]).unwrap()),
        ),
        (
            LibraryStepKind::RemoveFromLibrary,
            Box::new(|l, c, ids| l.remove_photos(c, &ids[1..]).unwrap()),
        ),
    ];

    let mut states = vec![state(&library, &catalog)];
    for (kind, change) in &changes {
        change(&mut library, &catalog, &ids);
        assert_eq!(library.kind_of_undo(), Some(*kind));
        states.push(state(&library, &catalog));
    }
    for _ in 0..2 {
        for (index, (kind, _)) in changes.iter().enumerate().rev() {
            let step = library.undo(&catalog).unwrap().unwrap();
            assert_eq!(step.kind, *kind);
            assert!(!step.changed.is_empty());
            assert!(
                state(&library, &catalog) == states[index],
                "undo {}",
                kind.key()
            );
        }
        assert_eq!(library.undo(&catalog).unwrap(), None);
        for (index, (kind, _)) in changes.iter().enumerate() {
            let step = library.redo(&catalog).unwrap().unwrap();
            assert_eq!(step.kind, *kind);
            assert!(
                state(&library, &catalog) == states[index + 1],
                "redo {}",
                kind.key()
            );
        }
        assert_eq!(library.redo(&catalog).unwrap(), None);
    }
    let step = library.undo(&catalog).unwrap().unwrap();
    assert_eq!(step.restored, ids[1..]);
    let step = library.redo(&catalog).unwrap().unwrap();
    assert_eq!(step.removed, ids[1..]);
}

#[test]
fn test_steps() {
    let (catalog, mut library, ids) = library(&["a.jpg"]);
    // This changes nothing.
    library.set_rating(&catalog, &ids, 0).unwrap();
    assert_eq!(library.kind_of_undo(), None);

    library.set_rating(&catalog, &ids, 1).unwrap();
    library.undo(&catalog).unwrap();
    library.set_flag(&catalog, &ids, Flag::Pick).unwrap();
    // A new change clears what could be redone.
    assert_eq!(library.kind_of_redo(), None);

    for step in 0..150 {
        library.set_rating(&catalog, &ids, step % 5).unwrap();
    }
    let mut count = 0;
    while library.undo(&catalog).unwrap().is_some() {
        count += 1;
    }
    assert_eq!(count, 100);
}

#[test]
// Comprehensive undo/redo state-machine test; the inline `step!` macro and
// long assert sequence are clearer kept together than split into helpers.
#[allow(clippy::cognitive_complexity)]
fn test_undo_and_redo_changes_of_folders_and_keywords() {
    let (catalog, mut library, ids) = library(&["a.jpg", "b.jpg", "c.jpg"]);
    let mut states = vec![(None, tree_state(&library, &catalog))];
    macro_rules! step {
        ($kind:expr, $change:expr) => {{
            let result = $change.unwrap();
            assert_eq!(library.kind_of_undo(), Some($kind));
            let state = tree_state(&library, &catalog);
            assert!(states.last().unwrap().1 != state, "{}", $kind.key());
            states.push((Some($kind), state));
            result
        }};
    }
    let c = &catalog;
    let work = step!(
        LibraryStepKind::CreateProject,
        library.create_project(c, "Work")
    );
    let settings = ProjectSettings {
        watermark: Some("mark".into()),
        ..Default::default()
    };
    step!(
        LibraryStepKind::ProjectSettings,
        library.set_project_settings(c, work, &settings)
    );
    let trips = step!(
        LibraryStepKind::CreateFolder,
        library.create_folder(c, None, "New folder")
    );
    step!(
        LibraryStepKind::RenameFolder,
        library.rename_folder(c, trips, "Trips")
    );
    step!(
        LibraryStepKind::AddToFolder,
        library.add_to_folder(c, trips, &ids[..2])
    );
    let rome = step!(
        LibraryStepKind::CreateFolder,
        library.create_folder(c, Some(trips), "Rome")
    );
    step!(
        LibraryStepKind::AddToFolder,
        library.add_to_folder(c, rome, &ids[1..])
    );
    let mut rule = SmartRule {
        place: Place::Folder(rome),
        filter: PhotoFilter::default(),
    };
    let smart = step!(
        LibraryStepKind::CreateSmartFolder,
        library.create_smart_folder(c, "Good", &rule)
    );
    rule.filter.min_rating = 3;
    step!(
        LibraryStepKind::ChangeSmartFolder,
        library.set_rule(c, smart, &rule)
    );
    step!(
        LibraryStepKind::MoveFolder,
        library.move_folder(c, trips, Some(work))
    );
    step!(
        LibraryStepKind::DeleteFolder,
        library.delete_folder(c, work)
    );

    step!(
        LibraryStepKind::AddKeyword,
        library.add_keyword_path(c, "Italy/Rome", &ids[..2])
    );
    let italy = library.create_keyword(c, None, "Italy").unwrap();
    let roma = step!(
        LibraryStepKind::AddKeyword,
        library.add_keyword_path(c, "Italia/Rome", &ids[1..])
    );
    step!(
        LibraryStepKind::RenameKeyword,
        library.rename_keyword(c, roma, "Roma")
    );
    step!(
        LibraryStepKind::RenameKeyword,
        library.rename_keyword(c, roma, "rome")
    );
    let italia = library.create_keyword(c, None, "Italia").unwrap();
    step!(
        LibraryStepKind::MergeKeywords,
        library.merge_keyword(c, italia, italy)
    );
    let sea = step!(
        LibraryStepKind::CreateKeyword,
        library.create_keyword(c, None, "Sea")
    );
    step!(
        LibraryStepKind::MoveKeyword,
        library.move_keyword(c, sea, Some(italy))
    );
    // Restoring photos needs folders and keywords that are deleted later.
    step!(
        LibraryStepKind::CreateFolder,
        library.add_to_new_folder(c, "Best", &ids)
    );
    step!(
        LibraryStepKind::RemoveFromLibrary,
        library.remove_photos(c, &ids[..1])
    );
    step!(
        LibraryStepKind::DeleteKeyword,
        library.delete_keyword(c, italy)
    );

    for _ in 0..2 {
        for index in (1..states.len()).rev() {
            let step = library.undo(c).unwrap().unwrap();
            assert_eq!(Some(step.kind), states[index].0);
            let state = tree_state(&library, c);
            assert_eq!(state, states[index - 1].1, "undo {}", step.kind.key());
        }
        assert_eq!(library.undo(c).unwrap(), None);
        for (kind, expected) in &states[1..] {
            let step = library.redo(c).unwrap().unwrap();
            assert_eq!(Some(step.kind), *kind);
            assert_eq!(
                tree_state(&library, c),
                *expected,
                "redo {}",
                step.kind.key()
            );
        }
        assert_eq!(library.redo(c).unwrap(), None);
    }
}

/// Everything that a step can change, including folders and keywords.
fn tree_state(library: &Library, catalog: &Catalog) -> String {
    let nodes = [TreeKind::Folders, TreeKind::Keywords].map(|kind| {
        let nodes = catalog.tree_nodes(kind).unwrap().into_iter();
        let mut nodes: Vec<_> = nodes.map(|node| format!("{node:?}")).collect();
        nodes.sort();
        nodes
    });
    let loaded = Library::load(catalog).unwrap();
    assert_eq!(
        format!("{:?}", library.folders),
        format!("{:?}", loaded.folders)
    );
    assert_eq!(
        format!("{:?}", library.keywords),
        format!("{:?}", loaded.keywords)
    );
    format!("{} {nodes:?}", state(library, catalog))
}
