//! Showing imports.

use lumenark_services::ImportJobStore;
use rmcp::handler::server::wrapper::{Json, Parameters};

use crate::dto::ImportStatusRequest;
use crate::server::LumenarkMcp;
use crate::settings::McpOptions;

#[test]
fn import_status_shows_progress_and_changes_nothing() {
    use lumenark_services::{ImportOptions, ImportProgress, ImportSource};

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.lumcat");
    let catalog = lumenark_catalog::Catalog::create(&path).unwrap();
    let source = dir.path().join("card");
    std::fs::create_dir(&source).unwrap();
    std::fs::write(source.join("damaged.png"), "").unwrap();
    let options = ImportOptions {
        source: ImportSource::Folder(source.clone()),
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
        duplicates: Default::default(),
        comparison: Default::default(),
    };
    let store = ImportJobStore::next_to(&path);
    let first = store.create(&options).unwrap().id;
    let run = store.start(&catalog, first).unwrap();
    run.run(&ImportProgress::default()).unwrap();
    let second = store.create(&options).unwrap().id;
    let _running = store.start(&catalog, second).unwrap();

    drop(catalog);

    let options = McpOptions {
        read_only: true,
        ..Default::default()
    };
    let server = LumenarkMcp::open(&path, options).unwrap();
    let status = |id: Option<String>, limit| {
        server.import_status(Parameters(ImportStatusRequest { id, limit }))
    };
    let Json(all) = status(None, None).unwrap();
    let states: Vec<_> = all.imports.iter().map(|job| job.state.as_str()).collect();
    assert_eq!(states, ["running", "completed"]);
    assert_eq!(all.imports[0].total_files, None);
    assert_eq!(all.imports[1].source, source.display().to_string());
    assert!(all.imports[1].failed_files.is_none());
    assert_eq!(status(None, Some(1)).unwrap().0.imports.len(), 1);

    let Json(one) = status(Some(first.to_string()), None).unwrap();
    let job = &one.imports[0];
    assert_eq!((job.done_files, job.total_files), (1, Some(1)));
    assert_eq!((job.added, job.failed), (0, 1));
    let failed = job.failed_files.as_ref().unwrap();
    assert!(failed[0].path.ends_with("damaged.png"));

    for (id, limit) in [
        (Some("x".to_string()), None),
        (Some(uuid::Uuid::new_v4().to_string()), None),
        (None, Some(0)),
        (None, Some(51)),
    ] {
        assert!(status(id, limit).is_err());
    }
}
