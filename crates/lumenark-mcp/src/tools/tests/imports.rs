//! Starting, stopping, and showing imports.

use lumenark_services::ImportJobStore;
use rmcp::handler::server::wrapper::{Json, Parameters};

use crate::dto::{ImportFolderRequest, ImportStatus, ImportStatusRequest, ImportStopRequest};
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

/// A server for a catalog in a file, with settings of the app that have this content.
fn server(dir: &std::path::Path, settings: &str) -> LumenarkMcp {
    let path = dir.join("test.lumcat");
    drop(lumenark_catalog::Catalog::create(&path).unwrap());
    let settings_path = dir.join("settings.json");
    std::fs::write(&settings_path, settings).unwrap();
    let options = McpOptions {
        app_settings_path: Some(settings_path),
        ..Default::default()
    };
    LumenarkMcp::open(&path, options).unwrap()
}

/// A folder with different photos.
fn card(dir: &std::path::Path, photos: u8) -> std::path::PathBuf {
    let folder = dir.join("card");
    std::fs::create_dir(&folder).unwrap();
    for number in 0..photos {
        let picture = image::RgbImage::from_pixel(8, 8, image::Rgb([number, 100, 0]));
        picture.save(folder.join(format!("{number}.png"))).unwrap();
    }
    folder
}

fn request(folder: &std::path::Path) -> ImportFolderRequest {
    ImportFolderRequest {
        folder: folder.display().to_string(),
        ..Default::default()
    }
}

fn status(server: &LumenarkMcp, id: &str) -> ImportStatus {
    let id = Some(id.to_string());
    let request = ImportStatusRequest { id, limit: None };
    let Json(response) = server.import_status(Parameters(request)).unwrap();
    response.imports.into_iter().next().unwrap()
}

/// The state once the import and its audit record are done.
fn wait(server: &LumenarkMcp, id: &str) -> ImportStatus {
    let start = std::time::Instant::now();
    while server.imports.wait_for_none().is_err() {
        assert!(start.elapsed().as_secs() < 60);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    status(server, id)
}

#[test]
fn a_folder_is_imported_with_the_choices_of_the_user() {
    let dir = tempfile::tempdir().unwrap();
    let source = card(dir.path(), 3);
    let copies = dir.path().join("copies");
    std::fs::create_dir(&copies).unwrap();
    let settings = serde_json::json!({
        "import": {"destination": copies, "removes_source": true},
        "description_template": {"creator": "A"},
    });
    let server = server(dir.path(), &settings.to_string());
    let request = ImportFolderRequest {
        copy: Some(true),
        keywords: Some(vec!["Places/Italy".into()]),
        ..request(&source)
    };
    let Json(started) = server.import_folder(Parameters(request)).unwrap();
    let done = wait(&server, &started.id);
    assert_eq!((done.state.as_str(), done.added), ("completed", 3));
    let ids = done.photo_ids.unwrap();
    assert_eq!(ids.len(), 3);

    // Assistants never delete files, whatever the user chose for imports in the app.
    assert_eq!(std::fs::read_dir(&source).unwrap().count(), 3);
    assert_eq!(std::fs::read_dir(&copies).unwrap().count(), 3);
    let state = server.lock_state().unwrap();
    let image = state.library.image(LumenarkMcp::parse_id(&ids[0]).unwrap());
    let image = image.unwrap();
    assert!(
        image.path.starts_with(copies.canonicalize().unwrap()) || image.path.starts_with(&copies)
    );
    assert!(state.library.keywords().iter().any(|k| k.name == "Italy"));

    let audits = state.catalog.list_audit(10).unwrap();
    let audits: Vec<_> = audits
        .iter()
        .map(|a| (a.tool.as_str(), a.outcome))
        .collect();
    let success = lumenark_catalog::AuditOutcome::Success;
    assert_eq!(
        audits,
        [("import_finished", success), ("import_folder", success)]
    );
}

#[test]
fn photos_of_a_project_are_copied_to_its_folder() {
    let dir = tempfile::tempdir().unwrap();
    let source = card(dir.path(), 2);
    let copies = dir.path().join("copies");
    let settings = serde_json::json!({"import": {"destination": copies}});
    let server = server(dir.path(), &settings.to_string());
    let folder = lumenark_core::ProjectFolder::new(dir.path().join("smith"));
    let project = {
        let mut state = server.lock_state().unwrap();
        let state = &mut *state;
        let project = state.library.create_project(&state.catalog, "Smith");
        let project = project.unwrap();
        let settings = lumenark_core::ProjectSettings {
            disk_folder: Some(folder.clone()),
            ..Default::default()
        };
        let set = (state.library).set_project_settings(&state.catalog, project, &settings);
        set.unwrap();
        project
    };
    let folders = server.library_list_folders().unwrap().0.folders;
    assert!(folders[0].is_project && folders[0].has_disk_folder);
    let import = |copy| {
        server.import_folder(Parameters(ImportFolderRequest {
            copy,
            library_folder_id: Some(project.0),
            ..request(&source)
        }))
    };

    // Without its folder, nothing is written.
    std::fs::remove_dir(&folder.path).unwrap();
    let error = import(None).err().unwrap();
    assert!(error.message.contains("Smith"), "{error:?}");
    assert!(!folder.path.exists());
    let all = server
        .import_status(Parameters(Default::default()))
        .unwrap();
    assert!(all.0.imports.is_empty());

    std::fs::create_dir(&folder.path).unwrap();
    let started = import(None).unwrap().0;
    assert!(started.left_out_folders.is_empty());
    assert_eq!(wait(&server, &started.id).added, 2);
    let count = |folder: &std::path::Path| std::fs::read_dir(folder).unwrap().count();
    assert_eq!(count(&folder.path.join("Originals")), 2);
    assert_eq!(count(&source), 2);
    assert!(!copies.exists());

    // A client can leave new files where they are, also those in the folder itself.
    let exports = folder.path.join("Exports");
    std::fs::create_dir(&exports).unwrap();
    std::fs::copy(source.join("0.png"), exports.join("0.png")).unwrap();
    let picture = image::RgbImage::from_pixel(8, 8, image::Rgb([9, 9, 9]));
    picture.save(folder.path.join("new.png")).unwrap();
    let request = ImportFolderRequest {
        copy: Some(false),
        library_folder_id: Some(project.0),
        ..request(&folder.path)
    };
    let started = server.import_folder(Parameters(request)).unwrap().0;
    assert_eq!(started.left_out_folders, [exports.display().to_string()]);
    let done = wait(&server, &started.id);
    assert_eq!((done.added, done.destination), (1, None));
    assert_eq!(count(&folder.path.join("Originals")), 2);
}

#[test]
fn imports_that_cannot_start_leave_no_trace() {
    let dir = tempfile::tempdir().unwrap();
    let source = card(dir.path(), 1);
    let server = server(dir.path(), "{}");
    let missing = request(&dir.path().join("missing"));
    let relative = request("card".as_ref());
    let without_destination = ImportFolderRequest {
        copy: Some(true),
        ..request(&source)
    };
    let unknown_folder = ImportFolderRequest {
        library_folder_id: Some(99),
        ..request(&source)
    };
    let many_keywords = ImportFolderRequest {
        keywords: Some(vec!["a".into(); 51]),
        ..request(&source)
    };
    for request in [
        missing,
        relative,
        without_destination,
        unknown_folder,
        many_keywords,
    ] {
        assert!(server.import_folder(Parameters(request)).is_err());
    }
    let all = server
        .import_status(Parameters(Default::default()))
        .unwrap();
    assert!(all.0.imports.is_empty());

    let read_only = crate::dto::SettingsSetRequest {
        key: "read_only".into(),
        value: true.into(),
    };
    server.settings_set(Parameters(read_only)).unwrap();
    assert!(server.import_folder(Parameters(request(&source))).is_err());
}

#[test]
fn an_import_can_be_stopped_and_ends_with_the_server() {
    let dir = tempfile::tempdir().unwrap();
    let source = card(dir.path(), 200);
    let server = server(dir.path(), "{}");
    let start = || server.import_folder(Parameters(request(&source)));
    let stop = |id: &str| server.import_stop(Parameters(ImportStopRequest { id: id.into() }));
    let first = start().unwrap().0.id;
    // It can be faster than this test.
    let second = start();
    let was_running = stop(&first).is_ok();
    let first = wait(&server, &first);
    if was_running {
        assert!(second.is_err());
        assert!(["cancelled", "completed"].contains(&first.state.as_str()));
    }
    assert!(stop(&first.id).is_err());
    assert!(stop("x").is_err());

    let last = start().unwrap().0.id;
    let store = ImportJobStore::next_to(&dir.path().join("test.lumcat"));
    drop(server);
    let jobs = store.read().unwrap().jobs;
    let last = jobs.iter().find(|job| job.id.to_string() == last).unwrap();
    let state = crate::imports::state_name(last.state);
    assert!(["interrupted", "completed"].contains(&state), "{state}");
}
