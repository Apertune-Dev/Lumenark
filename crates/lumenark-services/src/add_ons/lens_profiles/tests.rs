use std::sync::{Mutex, MutexGuard, PoisonError};

use flate2::Compression;
use flate2::write::GzEncoder;
use lumenark_catalog::ExtraFile;
use lumenark_image::Shot;

use super::*;
use crate::add_ons::{AddOnFailure, AddOns, pack, unpack};

pub(crate) const VALID_XML: &str = r#"<lensdatabase version="2">
    <lens>
        <maker>Example</maker>
        <model>Example 25mm f/2.8</model>
        <mount>Example mount</mount>
        <cropfactor>1</cropfactor>
        <aspect-ratio>3:2</aspect-ratio>
        <calibration>
            <distortion model="ptlens" focal="25" a="0.01" b="-0.02" c="0.003"/>
            <tca model="poly3" focal="25" vr="1" cr="0.001" br="0.0001" vb="1" cb="-0.001" bb="0.0001"/>
            <vignetting model="pa" focal="25" aperture="2.8" distance="10" k1="-0.2" k2="0" k3="0"/>
        </calibration>
    </lens>
</lensdatabase>"#;

const NAME: &str = "Example 25mm f/2.8";

static REGISTRY_LOCK: Mutex<()> = Mutex::new(());

struct RegistryTest {
    _guard: MutexGuard<'static, ()>,
}

impl Drop for RegistryTest {
    fn drop(&mut self) {
        LensDatabase::shared_mut().replace_imports(Vec::new());
    }
}

fn registry_test() -> RegistryTest {
    RegistryTest {
        _guard: REGISTRY_LOCK.lock().unwrap_or_else(PoisonError::into_inner),
    }
}

fn shot() -> Shot {
    Shot {
        camera_maker: Some("Example".into()),
        lens: Some(NAME.into()),
        focal_length: Some(25.0),
        aperture: Some(2.8),
        crop_factor: Some(1.0),
        ..Shot::default()
    }
}

fn source(folder: &Path, name: &str, xml: &str) -> PathBuf {
    let path = folder.join(name);
    std::fs::write(&path, xml).unwrap();
    path
}

fn stored_source(folder: &Path, sequence: u64, xml: &str) -> PathBuf {
    std::fs::create_dir_all(folder).unwrap();
    let checked = CheckedLensProfiles::from_xml(xml.as_bytes().to_vec()).unwrap();
    let path = folder.join(format!("{sequence:08}-{}.xml", checked.hash));
    std::fs::write(&path, xml).unwrap();
    path
}

fn gzip(content: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(content).unwrap();
    encoder.finish().unwrap()
}

#[test]
fn plain_and_gzip_have_the_same_identity() {
    let dir = tempfile::tempdir().unwrap();
    let plain = source(dir.path(), "profile.xml", VALID_XML);
    let gzip = dir.path().join("profile.xml.gz");
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(VALID_XML.as_bytes()).unwrap();
    std::fs::write(&gzip, encoder.finish().unwrap()).unwrap();

    let plain = CheckedLensProfiles::read(plain).unwrap();
    let gzip = CheckedLensProfiles::read(gzip).unwrap();
    assert_eq!(plain.hash, gzip.hash);
    assert_eq!(plain.xml, gzip.xml);
}

#[test]
fn gzip_reads_every_member_and_rejects_trailing_data() {
    let dir = tempfile::tempdir().unwrap();
    let split = VALID_XML.len() / 2;
    let mut joined = gzip(&VALID_XML.as_bytes()[..split]);
    joined.extend(gzip(&VALID_XML.as_bytes()[split..]));
    let path = dir.path().join("joined.xml.gz");
    std::fs::write(&path, joined).unwrap();
    let checked = CheckedLensProfiles::read(path).unwrap();
    assert_eq!(checked.xml.as_slice(), VALID_XML.as_bytes());

    let mut trailing = gzip(VALID_XML.as_bytes());
    trailing.extend(b"not gzip data");
    let mut malformed = gzip(VALID_XML.as_bytes());
    malformed.extend([0x1f, 0x8b, 0x08, 0x00]);
    for (name, content) in [
        ("trailing.xml.gz", trailing),
        ("malformed.xml.gz", malformed),
    ] {
        let path = dir.path().join(name);
        std::fs::write(&path, content).unwrap();
        assert!(CheckedLensProfiles::read(path).is_err(), "{name}");
    }

    let mut backup = pack(VALID_XML.as_bytes()).unwrap();
    backup.extend(b"trailing");
    assert!(unpack(&backup).is_err());
}

#[test]
fn invalid_files_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = source(
        dir.path(),
        "invalid.xml",
        "<lensdatabase><lens/></lensdatabase>",
    );
    let error = match CheckedLensProfiles::read(path) {
        Ok(_) => panic!("invalid XML was accepted"),
        Err(error) => error,
    };
    assert!(matches!(error, ServiceError::LensProfileFile { .. }));
}

#[test]
fn input_and_decoded_size_limits_are_enforced() {
    let dir = tempfile::tempdir().unwrap();
    let path = source(dir.path(), "profile.xml", VALID_XML);
    let error = match CheckedLensProfiles::read_with_limit(path, 8) {
        Ok(_) => panic!("oversized input was accepted"),
        Err(error) => error.to_string(),
    };
    assert!(error.contains("input exceeds 8 bytes"), "{error}");

    let oversized = vec![0xff; MAX_XML_BYTES as usize + 1];
    let error = match CheckedLensProfiles::from_xml(oversized) {
        Ok(_) => panic!("oversized XML was accepted"),
        Err(error) => error,
    };
    assert!(error.contains("decoded XML exceeds"), "{error}");
}

#[test]
fn directory_file_limit_is_enforced_during_enumeration() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["a.xml", "b.xml", "c.xml"] {
        source(dir.path(), name, "not even valid XML");
    }
    let error = xml_paths_limited(dir.path(), 2).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::FileTooLarge);
}

#[test]
fn externally_grown_stored_file_is_rejected_with_a_bounded_read() {
    let dir = tempfile::tempdir().unwrap();
    let path = source(dir.path(), "profile.xml", VALID_XML);
    let file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
    file.set_len(MAX_XML_BYTES + 1).unwrap();
    drop(file);

    let error = stored_file_matches(&path, VALID_XML.as_bytes()).unwrap_err();
    assert!(error.to_string().contains("changed externally"), "{error}");
}

#[test]
fn backup_snapshot_owns_the_exact_validated_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("library");
    let path = stored_source(&folder, 1, VALID_XML);
    let snapshot = LensProfileLibrary::stored_files(&folder).unwrap();

    std::fs::write(&path, "replaced after validation").unwrap();
    assert_eq!(snapshot.len(), 1);
    assert_eq!(snapshot[0].1, VALID_XML.as_bytes());
}

#[test]
fn persistent_imports_keep_names_and_deduplicate() {
    let _registry = registry_test();
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("library");
    let mut library = LensProfileLibrary::load(folder.clone());
    let second_xml = VALID_XML.replace("k1=\"-0.2\"", "k1=\"-0.3\"");

    let first = library
        .add(CheckedLensProfiles::read(source(dir.path(), "first.xml", VALID_XML)).unwrap())
        .unwrap();
    assert_eq!(first.added, 1);
    assert!(first.renamed.is_empty());
    let second = library
        .add(CheckedLensProfiles::read(source(dir.path(), "second.xml", &second_xml)).unwrap())
        .unwrap();
    assert_eq!(second.renamed, [(NAME.to_string(), format!("{NAME} 2"))]);

    let duplicate = library
        .add(CheckedLensProfiles::read(source(dir.path(), "duplicate.xml", VALID_XML)).unwrap())
        .unwrap();
    assert!(duplicate.already_present);
    assert_eq!(duplicate.added, 0);
    let paths = xml_paths(&folder).unwrap();
    assert_eq!(paths.len(), 2);
    assert!(
        paths[0]
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("00000001-")
    );
    assert!(
        paths[1]
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("00000002-")
    );

    // A reload must preserve which conflicting file received which numbered name.
    let mut library = LensProfileLibrary::load(folder.clone());
    {
        let database = LensDatabase::shared();
        let shot = shot();
        let first = database
            .profile_checked(database.named(NAME, &shot).unwrap(), &shot, [6000, 4000])
            .unwrap();
        let second = database
            .profile_checked(
                database.named(&format!("{NAME} 2"), &shot).unwrap(),
                &shot,
                [6000, 4000],
            )
            .unwrap();
        assert!((first.vignetting.unwrap()[0] + 0.2).abs() < 1e-6);
        assert!((second.vignetting.unwrap()[0] + 0.3).abs() < 1e-6);
    }

    let third_xml = VALID_XML.replace("k1=\"-0.2\"", "k1=\"-0.4\"");
    let third = library
        .add(CheckedLensProfiles::read(source(dir.path(), "third.xml", &third_xml)).unwrap())
        .unwrap();
    assert_eq!(third.renamed, [(NAME.to_string(), format!("{NAME} 3"))]);
}

#[test]
fn damaged_or_missing_files_abort_reload_without_renumbering() {
    let _registry = registry_test();
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("library");
    let mut library = LensProfileLibrary::load(folder.clone());
    library
        .add(CheckedLensProfiles::read(source(dir.path(), "first.xml", VALID_XML)).unwrap())
        .unwrap();
    let second_xml = VALID_XML.replace("k1=\"-0.2\"", "k1=\"-0.3\"");
    library
        .add(CheckedLensProfiles::read(source(dir.path(), "second.xml", &second_xml)).unwrap())
        .unwrap();
    let paths = xml_paths(&folder).unwrap();

    let not_a_folder = source(dir.path(), "not-a-folder", "file");
    assert!(!library.reload(not_a_folder));
    assert!(library.readable);

    // A gap cannot make the second profile lose its numbered name.
    std::fs::remove_file(&paths[0]).unwrap();
    assert!(!library.reload(folder.clone()));
    assert!(library.readable);
    {
        let database = LensDatabase::shared();
        assert!(database.named(NAME, &shot()).is_some());
        assert!(database.named(&format!("{NAME} 2"), &shot()).is_some());
    }

    // Reimport repairs the original path without publishing a duplicate.
    let report = library
        .add(CheckedLensProfiles::read(source(dir.path(), "reimport.xml", VALID_XML)).unwrap())
        .unwrap();
    assert!(report.already_present);
    assert!(paths[0].exists());
    assert!(library.reload(folder.clone()));
    assert_eq!(xml_paths(&folder).unwrap().len(), 2);

    // Corruption also aborts the reload and leaves the previous names untouched.
    std::fs::write(&paths[0], "not XML").unwrap();
    assert!(!library.reload(folder.clone()));
    {
        let database = LensDatabase::shared();
        assert!(database.named(NAME, &shot()).is_some());
        assert!(database.named(&format!("{NAME} 2"), &shot()).is_some());
    }

    // A fresh start fails closed instead of publishing a renumbered subset.
    LensDatabase::shared_mut().replace_imports(Vec::new());
    let startup = LensProfileLibrary::load(folder);
    assert!(!startup.readable);
    assert!(LensDatabase::shared().named(NAME, &shot()).is_none());
}

#[test]
fn fresh_partial_load_cannot_report_content_as_already_imported() {
    let _registry = registry_test();
    LensDatabase::shared_mut().replace_imports(Vec::new());
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("library");
    stored_source(&folder, 1, VALID_XML);
    let second_xml = VALID_XML.replace("k1=\"-0.2\"", "k1=\"-0.3\"");
    let damaged = stored_source(&folder, 2, &second_xml);
    std::fs::write(&damaged, "broken").unwrap();
    let mut library = LensProfileLibrary::load(folder);
    assert!(!library.readable);
    let checked = CheckedLensProfiles::from_xml(VALID_XML.as_bytes().to_vec()).unwrap();
    assert!(library.files.contains_key(&checked.hash));

    let result = library.add(checked);
    assert!(matches!(result, Err(ServiceError::InvalidParameter(_))));
    assert!(LensDatabase::shared().named(NAME, &shot()).is_none());
}

#[test]
fn gapped_restore_cleans_up_and_reports_no_additions() {
    let _registry = registry_test();
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("library");
    let checked = CheckedLensProfiles::from_xml(VALID_XML.as_bytes().to_vec()).unwrap();
    let files = std::collections::BTreeMap::from([(
        format!("00000003-{}.xml", checked.hash),
        VALID_XML.as_bytes().to_vec(),
    )]);
    let mut library = LensProfileLibrary::load(folder.clone());
    let mut report = RestoredAddOns::default();

    library.restore(files, &mut report);
    assert_eq!(report.added, 0, "{report:?}");
    assert!(
        report
            .failed
            .contains(&AddOnFailure::Raw("lens-profiles".into()))
    );
    assert!(xml_paths(&folder).unwrap().is_empty());
}

#[test]
fn duplicate_content_backup_round_trip_preserves_every_sequence() {
    let _registry = registry_test();
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("old");
    let new = dir.path().join("new");
    let old_profiles = old.join("lens-profiles");
    let new_profiles = new.join("lens-profiles");
    let second_xml = VALID_XML.replace("k1=\"-0.2\"", "k1=\"-0.3\"");
    stored_source(&old_profiles, 1, VALID_XML);
    stored_source(&old_profiles, 2, VALID_XML);
    stored_source(&old_profiles, 3, &second_xml);
    assert!(LensProfileLibrary::load(old_profiles.clone()).readable);

    let add_ons = |root: &Path| AddOns {
        looks: root.join("looks"),
        lens_profiles: root.join("lens-profiles"),
        plugins: root.join("plugins"),
        logos: root.join("logos"),
    };
    let files = add_ons(&old).read().unwrap();
    assert_eq!(files.len(), 3);
    let report = add_ons(&new).restore(&files, false);
    assert_eq!(report.added, 3, "{report:?}");
    assert!(report.failed.is_empty(), "{report:?}");

    let names = |folder: &Path| {
        xml_paths(folder)
            .unwrap()
            .into_iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(names(&new_profiles), names(&old_profiles));
    assert!(LensProfileLibrary::load(new_profiles.clone()).readable);
    {
        let database = LensDatabase::shared();
        assert!(database.named(NAME, &shot()).is_some());
        assert!(database.named(&format!("{NAME} 2"), &shot()).is_some());
    }

    let second = add_ons(&new).restore(&files, false);
    assert_eq!(second.added, 0, "{second:?}");
    assert!(second.failed.is_empty(), "{second:?}");
}

#[test]
fn reimport_repairs_every_missing_duplicate_sequence() {
    let _registry = registry_test();
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("library");
    let second_xml = VALID_XML.replace("k1=\"-0.2\"", "k1=\"-0.3\"");
    stored_source(&folder, 1, VALID_XML);
    let missing = stored_source(&folder, 2, VALID_XML);
    stored_source(&folder, 3, &second_xml);
    let mut library = LensProfileLibrary::load(folder.clone());
    assert!(library.readable);
    std::fs::remove_file(&missing).unwrap();

    let checked = CheckedLensProfiles::from_xml(VALID_XML.as_bytes().to_vec()).unwrap();
    let report = library.add(checked).unwrap();
    assert!(report.already_present);
    assert_eq!(report.added, 0);
    assert!(missing.exists());
    assert!(library.reload(folder.clone()));
    assert_eq!(xml_paths(&folder).unwrap().len(), 3);
    assert!(LensProfileLibrary::load(folder).readable);
}

#[test]
fn backup_round_trip_and_restore_rejects_unsafe_files() {
    let _registry = registry_test();
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("old");
    let new = dir.path().join("new");
    let old_profiles = old.join("lens-profiles");
    let new_profiles = new.join("lens-profiles");
    let mut library = LensProfileLibrary::load(old_profiles.clone());
    library
        .add(CheckedLensProfiles::read(source(dir.path(), "valid.xml", VALID_XML)).unwrap())
        .unwrap();
    let add_ons = |root: &Path| AddOns {
        looks: root.join("looks"),
        lens_profiles: root.join("lens-profiles"),
        plugins: root.join("plugins"),
        logos: root.join("logos"),
    };
    let mut files = add_ons(&old).read().unwrap();
    assert!(
        files
            .iter()
            .any(|file| file.name.starts_with("lens-profiles/"))
    );
    files.push(ExtraFile {
        name: "lens-profiles/../evil.xml.gz".into(),
        content: pack(VALID_XML.as_bytes()).unwrap(),
    });
    files.push(ExtraFile {
        name: format!("lens-profiles/00000009-{}.xml.gz", "0".repeat(64)),
        content: pack(b"broken").unwrap(),
    });

    let report = add_ons(&new).restore(&files, false);
    assert_eq!(report.added, 1, "{report:?}");
    assert_eq!(report.failed.len(), 2, "{report:?}");
    let stored = xml_paths(&new_profiles).unwrap();
    assert_eq!(stored.len(), 1);
    let content = std::fs::read(&stored[0]).unwrap();
    assert!(!dir.path().join("evil.xml").exists());
    assert!(!new.join("evil.xml").exists());
    assert!(LensDatabase::shared().named(NAME, &shot()).is_some());

    // Re-restoring is idempotent and cannot truncate the existing destination.
    let second = add_ons(&new).restore(&files, false);
    assert_eq!(second.added, 0, "{second:?}");
    assert_eq!(std::fs::read(&stored[0]).unwrap(), content);

    // The same filename with different content is a reported conflict, never an overwrite.
    let name = stored[0]
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let different = VALID_XML.replace("k1=\"-0.2\"", "k1=\"-0.4\"");
    let conflicting = std::collections::BTreeMap::from([(name, different.into_bytes())]);
    let mut library = LensProfileLibrary::load(new_profiles);
    let mut report = RestoredAddOns::default();
    library.restore(conflicting, &mut report);
    assert_eq!(report.failed.len(), 1, "{report:?}");
    assert_eq!(std::fs::read(&stored[0]).unwrap(), content);
}
