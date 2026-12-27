//! New RAW photos that start with a corrected lens.
//!
//! In a file of its own, because the setting is the same for the whole process.

use std::collections::HashMap;

use lumenark_catalog::Catalog;
use lumenark_image::Renderer;
use lumenark_services::{
    DuplicateAction, ImportJob, ImportOptions, ImportProgress, ImportSource, open_image,
    use_starting_lens,
};

#[test]
fn new_raw_photos_can_start_with_a_corrected_lens() {
    let dir = tempfile::tempdir().unwrap();
    let copy = |name: &str| {
        let path = dir.path().join(name);
        std::fs::write(&path, include_bytes!("fixtures/lens.dng")).unwrap();
        path
    };
    let renderer = Renderer::cpu();
    let catalog = Catalog::create(&dir.path().join("test.lumcat")).unwrap();

    // Without the setting, the user decides for each photo.
    let mut session = open_image(Some(&catalog), &renderer, &copy("a.dng")).unwrap();
    assert!(session.graph().lens.is_neutral());
    let before = session.render_full(&renderer).unwrap();
    assert!(session.use_embedded_lens());
    let profile = session.graph().lens.profile.clone();
    assert_eq!(profile.as_ref(), session.embedded_lens());
    assert!(!session.graph().is_unedited());
    let after = session.render_full(&renderer).unwrap();
    assert_eq!(before.dimensions(), after.dimensions());

    use_starting_lens(true);
    let mut session = open_image(Some(&catalog), &renderer, &copy("b.dng")).unwrap();
    assert_eq!(session.graph().lens.profile, profile);
    // This is no edit, and the user can turn it off.
    assert!(session.graph().is_unedited());
    assert!(session.set_lens_profile(None, None, None));
    session.finish_step();
    session.save(&catalog).unwrap();
    let session = open_image(Some(&catalog), &renderer, &dir.path().join("b.dng")).unwrap();
    assert_eq!(session.graph().lens.profile, None);
    assert_eq!(session.graph().reset().lens.profile, profile);

    std::fs::create_dir(dir.path().join("card")).unwrap();
    let imported = dir.path().join("card").join("c.dng");
    std::fs::rename(copy("c.dng"), &imported).unwrap();
    let options = ImportOptions {
        source: ImportSource::Folder(dir.path().join("card")),
        include_subfolders: true,
        selection: None,
        destination: None,
        folder: None,
        new_folder: None,
        recreate_folders: false,
        custom_template: None,
        template: Default::default(),
        combines_pairs: true,
        adjustments: None,
        keywords: Vec::new(),
        // All three files have the same content.
        duplicates: HashMap::from([(imported.clone(), DuplicateAction::KeepBoth)]),
        comparison: Default::default(),
    };
    let job = ImportJob::new(&catalog, options).unwrap();
    assert_eq!(job.run(&ImportProgress::default()).unwrap().added, 1);
    let stored = catalog.find_by_path(&imported).unwrap().unwrap();
    let (_, graph) = catalog.get_image(stored.id).unwrap();
    assert!(graph.is_unedited());
    assert_eq!(graph.lens.profile, profile);
}
