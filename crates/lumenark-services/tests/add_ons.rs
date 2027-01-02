//! Looks, camera profiles, and plugins in backups. The only test here, because they are the same
//! for the whole process.

#![allow(clippy::unwrap_used)] // clippy.toml only exempts #[test] functions

use std::path::Path;

use lumenark_catalog::{Catalog, ExtraFile, copy_catalog, extra_files};
use lumenark_core::{CameraProfile, EditGraph, ImageFormat, ImageRef, Layer, PluginEffect};
use lumenark_services::{
    AddOnFailure, AddOnKind, AddOns, AppFiles, BackupKind, BackupSettings, Backups, CheckedLook,
    LookLibrary, MissingAddOn, Plugins, add_logo,
};

fn wasm(id: &str, version: &str) -> Vec<u8> {
    let manifest = format!(
        r#"{{\"api\": 1, \"id\": \"{id}\", \"name\": \"{id}\", \"version\": \"{version}\", \"kind\": \"effect\", \"parameters\": []}}"#
    );
    let text = format!(
        r#"(module (memory (export "memory") 1)
            (func (export "lumenark_allocate") (param i32) (result i32) (i32.const 0))
            (func (export "lumenark_run") (param i32 i32 i32 i32 i32 i32) (result i32)
                (i32.const 0))
            (@custom "lumenark-plugin" "{manifest}"))"#
    );
    wat::parse_str(text).unwrap()
}

fn backups(computer: &Path) -> Backups {
    let config = |name: &str| computer.join("config").join(name);
    let files = AppFiles {
        settings: config("settings.json"),
        presets: config("presets.json"),
        export_presets: config("export-presets.json"),
        import_presets: config("import-presets.json"),
        layer_templates: config("layer-templates.json"),
        settings_profiles: config("settings-profiles.json"),
        themes: config("themes.json"),
        add_ons: AddOns {
            looks: computer.join("looks"),
            lens_profiles: computer.join("lens-profiles"),
            plugins: computer.join("plugins"),
            logos: computer.join("logos"),
        },
        color_profiles: computer.join("color-profiles"),
    };
    let catalog = computer.join("default.lumcat");
    Backups::new(catalog, files, &BackupSettings::default())
}

fn install(plugins: &mut Plugins, folder: &Path, id: &str, version: &str) {
    let file = folder.join("download.wasm");
    std::fs::write(&file, wasm(id, version)).unwrap();
    plugins
        .install(Plugins::check_file(&file).unwrap())
        .unwrap();
}

#[test]
fn restoring_on_a_new_computer_brings_everything_that_photos_need() {
    let dir = tempfile::tempdir().unwrap();
    let [old, new] = ["old", "new"].map(|name| dir.path().join(name));
    std::fs::create_dir_all(&old).unwrap();
    std::fs::create_dir_all(&new).unwrap();

    // A computer with a look and two plugins, one of them switched off.
    let mut looks = LookLibrary::load(old.join("looks"));
    let table = dir.path().join("Swapped.cube");
    let rows = (0..8).map(|i| format!("{} {} {}\n", i / 4, i / 2 % 2, i % 2));
    let content = format!("LUT_3D_SIZE 2\n{}", rows.collect::<String>());
    std::fs::write(&table, content).unwrap();
    looks.add(CheckedLook::read(table).unwrap()).unwrap();
    let look = looks.looks().remove(0);
    let mut plugins = Plugins::load(old.join("plugins"));
    install(&mut plugins, dir.path(), "org.example.a", "1");
    install(&mut plugins, dir.path(), "org.example.b", "1");
    plugins.set_enabled("org.example.b", false).unwrap();
    let picture = dir.path().join("Studio.png");
    let white = image::Rgba([255; 4]);
    image::RgbaImage::from_pixel(4, 2, white)
        .save(&picture)
        .unwrap();
    let logo = add_logo(&old.join("logos"), &picture).unwrap();

    // Two photos that use them, and things that nobody has.
    let effect = |id: &str| {
        Layer::effect(PluginEffect {
            plugin: id.into(),
            name: id.into(),
            values: Default::default(),
        })
    };
    let catalog = Catalog::create(&old.join("default.lumcat")).unwrap();
    for name in ["1.nef", "2.nef"] {
        let image = ImageRef::new(name.into(), 6, 4, ImageFormat::Nef, name.into());
        let mut graph = EditGraph::new(image.id);
        graph.look = Some(look.clone());
        graph.add_layer(Layer::group(
            "Group",
            vec![effect("org.example.a"), effect("org.example.lost")],
        ));
        graph.add_layer(effect("org.example.b"));
        graph.add_layer(effect("org.example.lost"));
        if name == "1.nef" {
            graph.profile = CameraProfile::File {
                name: "Studio".into(),
                file: "unknown".into(),
            };
        }
        catalog.insert_image_with_graph(&image, &graph).unwrap();
    }
    drop(catalog);
    let missing = |kind, name: &str, photo_count| MissingAddOn {
        kind,
        name: name.into(),
        photo_count,
    };
    let always_missing = [
        missing(AddOnKind::CameraProfile, "Studio", 1),
        missing(AddOnKind::Plugin, "org.example.lost", 2),
    ];
    let backup = backups(&old).create(BackupKind::Manual).unwrap();

    // A new computer without anything, where the user wants to keep the settings.
    let report = backups(&new).restore(&backup.path, false).unwrap();
    assert_eq!(report.add_ons.added, 4);
    let restored = std::fs::read(new.join("logos").join(&logo.file)).unwrap();
    assert_eq!(restored, std::fs::read(&picture).unwrap());
    assert!(report.add_ons.failed.is_empty());
    assert_eq!(report.add_ons.missing, always_missing);
    assert_eq!(LookLibrary::load(new.join("looks")).looks(), [look]);
    let mut plugins = Plugins::load(new.join("plugins"));
    assert!(plugins.find("org.example.a").unwrap().is_enabled());
    assert!(!plugins.find("org.example.b").unwrap().is_enabled());
    assert!(!new.join("config").exists());

    // What is installed stays, also if it has another version.
    install(&mut plugins, dir.path(), "org.example.a", "2");
    install(&mut plugins, dir.path(), "org.example.c", "1");
    let report = backups(&new).restore(&backup.path, true).unwrap();
    assert_eq!(report.add_ons.added, 0);
    assert_eq!(report.add_ons.other_versions, ["org.example.a"]);
    let plugins = Plugins::load(new.join("plugins"));
    let version = &plugins.find("org.example.a").unwrap().manifest().version;
    assert_eq!((version.as_str(), plugins.installed().len()), ("2", 3));

    // Nothing about looks can prevent a backup.
    std::fs::write(new.join("looks/index.json"), "[damaged").unwrap();
    let without_looks = backups(&new).create(BackupKind::Manual).unwrap();
    let files = extra_files(&without_looks.path).unwrap();
    let kept = |name: &str| name.starts_with("plugins/") || name.starts_with("logos/");
    assert!(files.iter().all(|file| kept(&file.name)));

    // Backups of older versions contain none, and damaged files are not used.
    let empty = dir.path().join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let mut files = extra_files(&backup.path).unwrap();
    files.retain(|file| !kept(&file.name));
    let file = files.iter_mut().find(|file| file.name.contains(".cube"));
    file.unwrap().content = b"damaged".to_vec();
    files.push(ExtraFile {
        name: "plugins/x.wasm.gz".into(),
        content: b"damaged".to_vec(),
    });
    // One has other content than its name says, and one leads to another folder.
    let logo = extra_files(&backup.path).unwrap();
    let logo = logo
        .into_iter()
        .find(|file| file.name.starts_with("logos/"));
    let logo = logo.unwrap();
    let other = files.iter().find(|file| file.name.starts_with("looks/"));
    let other = other.unwrap().content.clone();
    let replaced = logo.name.replace("logos/", "").replace(".gz", "");
    files.push(ExtraFile {
        name: logo.name,
        content: other,
    });
    files.push(ExtraFile {
        name: "logos/../evil.png.gz".into(),
        content: logo.content,
    });
    let damaged = dir.path().join("damaged.lumcat");
    copy_catalog(&backup.path, &damaged, &files).unwrap();
    let report = backups(&empty).restore(&damaged, true).unwrap();
    assert_eq!(report.add_ons.added, 0);
    assert_eq!(
        report.add_ons.failed,
        [
            AddOnFailure::Raw("Swapped".into()),
            AddOnFailure::Raw("x.wasm".into()),
            AddOnFailure::Raw(replaced),
            AddOnFailure::Raw("../evil.png".into()),
        ]
    );
    let missing_files = &report.add_ons.missing;
    assert_eq!(missing_files.len(), 5);
    assert_eq!(missing_files[0], missing(AddOnKind::Look, "Swapped", 2));
}
