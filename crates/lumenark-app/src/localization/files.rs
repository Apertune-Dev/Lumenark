//! Languages in files: the folder that is shipped with the app, and one of the user.
//!
//! English is part of the program. Every other language is a `.ftl` file, so that translators
//! can add and correct languages without building the app. A file of the user has precedence
//! over a shipped one for the same language, and a shipped one is used if that file is broken.
//!
//! All of these files are untrusted input. They pass the same checks as the source catalog,
//! except that English is used for messages that do not fit this version of the app.

use std::collections::HashSet;
use std::io::Read as _;
use std::path::{Path, PathBuf};

use super::catalog::{
    CatalogError, Direction, LoadedCatalog, Origin, Strictness, Technical, entry_from_file,
    line_at, load_catalog_with,
};
use super::messages::MessageRegistry;
use super::resolve::SOURCE_TAG;
use super::safety::MAX_SOURCE_BYTES;

/// Files that are read from one folder at most.
const MAX_FILES: usize = 200;
/// The folder with languages next to the program or its data.
const FOLDER_NAME: &str = "locales";

/// Older or more general tags for a language, which some systems use. Chinese has two scripts,
/// but systems often tell only the region.
const ALIASES: &[(&str, &str)] = &[
    ("no", "nb"),
    ("mo", "ro"),
    ("zh", "zh-hans"),
    ("cmn", "zh-hans"),
    ("zh-tw", "zh-hant"),
    ("zh-hk", "zh-hant"),
    ("zh-mo", "zh-hant"),
    ("cmn-hant", "zh-hant"),
    ("yue", "zh-hant"),
];

/// Why a language file, or a part of it, is not used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LanguageProblem {
    /// The file is not used at all.
    Broken { file: String, details: String },
    /// The file still has the header of the English one that it was copied from.
    SaysEnglish { file: String },
    /// The app cannot show text from right to left yet.
    RightToLeft { file: String },
    /// English is used for some messages, because they do not fit this version of the app.
    Outdated { file: String, count: usize },
}

/// The languages that were found in folders.
#[derive(Default)]
pub(super) struct FoundLanguages {
    pub catalogs: Vec<LoadedCatalog>,
    pub problems: Vec<LanguageProblem>,
}

#[derive(Debug, thiserror::Error)]
enum FileError {
    #[error("{0}")]
    Io(#[from] std::io::Error),
    #[error("it says `technical = unvalidated`")]
    Unvalidated,
}

/// The folders with languages that are shipped with the app. Not all of them exist: archives have
/// the folder next to the program, and installed versions have it with the data of the program.
pub fn shipped_folders() -> Vec<PathBuf> {
    let program = std::env::current_exe().and_then(|path| path.canonicalize());
    #[cfg_attr(not(debug_assertions), allow(unused_mut))]
    let mut folders = program.map(|path| folders_of(&path)).unwrap_or_default();
    // Development builds have no installed files.
    #[cfg(debug_assertions)]
    folders.insert(
        0,
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src")
            .join(FOLDER_NAME),
    );
    folders
}

fn folders_of(program: &Path) -> Vec<PathBuf> {
    let Some(folder) = program.parent() else {
        return Vec::new();
    };
    let mut folders = vec![folder.join(FOLDER_NAME)];
    if let Some(parent) = folder.parent() {
        folders.push(parent.join("share").join("lumenark").join(FOLDER_NAME));
        folders.push(parent.join("Resources").join(FOLDER_NAME));
    }
    folders
}

/// Load the languages of all folders. If several files have the same language, the first one that
/// works is used.
pub(super) fn load_folders(folders: &[PathBuf], messages: &MessageRegistry) -> FoundLanguages {
    let mut found = FoundLanguages::default();
    let mut tags = HashSet::from([SOURCE_TAG.to_string()]);
    for path in folders.iter().flat_map(|folder| language_files(folder)) {
        let file = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        match load_file(&path, &file, messages) {
            Ok(Ok(catalog)) => {
                if !tags.insert(catalog.metadata().tag.clone()) {
                    tracing::debug!(path = %path.display(), "Language found before");
                    continue;
                }
                if catalog.skipped() > 0 {
                    found.problems.push(LanguageProblem::Outdated {
                        file,
                        count: catalog.skipped(),
                    });
                }
                found.catalogs.push(catalog);
            }
            Ok(Err(problem)) => {
                tracing::warn!(path = %path.display(), ?problem, "Language not used");
                found.problems.push(problem);
            }
            Err(error) => {
                tracing::error!(path = %path.display(), %error, "Failed to load a language");
                found.problems.push(LanguageProblem::Broken {
                    file,
                    details: error.to_string(),
                });
            }
        }
    }
    found
}

/// Aliases for the languages that are available.
pub(super) fn aliases(available: &[String]) -> Vec<(String, String)> {
    let has = |tag: &str| available.iter().any(|available| available == tag);
    ALIASES
        .iter()
        .filter(|(alias, tag)| has(tag) && !has(alias))
        .map(|(alias, tag)| (alias.to_string(), tag.to_string()))
        .collect()
}

/// The language files of a folder by name. The English one is only there as the source for
/// translators.
fn language_files(folder: &Path) -> Vec<PathBuf> {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => {
            if error.kind() != std::io::ErrorKind::NotFound {
                tracing::warn!(folder = %folder.display(), %error, "Failed to list languages");
            }
            return Vec::new();
        }
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("ftl"))
                && path.file_stem().is_some_and(|stem| stem != SOURCE_TAG)
                && path.is_file()
        })
        .collect();
    files.sort();
    if files.len() > MAX_FILES {
        tracing::warn!(folder = %folder.display(), count = files.len(), "Too many languages");
        files.truncate(MAX_FILES);
    }
    files
}

fn load_file(
    path: &Path,
    file: &str,
    messages: &MessageRegistry,
) -> Result<Result<LoadedCatalog, LanguageProblem>, FileError> {
    // One byte more than allowed, so that the check of the size notices files that are too large.
    let limit = u64::try_from(MAX_SOURCE_BYTES).unwrap_or(u64::MAX);
    let mut source = Vec::new();
    std::fs::File::open(path)?
        .take(limit.saturating_add(1))
        .read_to_end(&mut source)?;
    let text = String::from_utf8_lossy(&source).into_owned();
    let entry = match entry_from_file(file, source) {
        Ok(entry) => entry,
        Err(error) => return Ok(Err(broken(file, &text, &error))),
    };
    let metadata = &entry.metadata;
    let file = file.to_string();
    if metadata.tag == SOURCE_TAG || metadata.origin == Origin::EnglishSource {
        return Ok(Err(LanguageProblem::SaysEnglish { file }));
    }
    if metadata.direction == Direction::Rtl {
        return Ok(Err(LanguageProblem::RightToLeft { file }));
    }
    if metadata.technical != Technical::Validated {
        return Err(FileError::Unvalidated);
    }
    let catalog = load_catalog_with(&entry, messages, Strictness::SkipUnfitting);
    Ok(catalog.map_err(|error| broken(&file, &text, &error)))
}

fn broken(file: &str, text: &str, error: &CatalogError) -> LanguageProblem {
    LanguageProblem::Broken {
        file: file.to_string(),
        details: with_line(text, &error.to_string()),
    }
}

/// Replace the position in a message with a line, which translators can find in a text editor.
fn with_line(text: &str, message: &str) -> String {
    const POSITION: &str = "at byte ";
    let Some((before, after)) = message.split_once(POSITION) else {
        return message.to_string();
    };
    let digits = after.len() - after.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    match after[..digits].parse() {
        Ok(offset) => format!(
            "{before}in line {}{}",
            line_at(text, offset),
            &after[digits..]
        ),
        Err(_) => message.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::localization::messages::{MessageArgs, MessageShape, app_message_registry};
    use crate::localization::{
        CatalogIndex, Localizer, MatchKind, app_catalog_registry, load_catalog, resolve_catalog,
    };

    fn messages() -> MessageRegistry {
        MessageRegistry::new([
            MessageShape::new("fixture-hello", &[]),
            MessageShape::new("fixture-count", &["count"]),
        ])
        .unwrap()
    }

    fn header(tag: &str, direction: &str, origin: &str, technical: &str) -> String {
        format!(
            "# lumenark: tag = {tag}\n# lumenark: autonym = Name {tag}\n\
             # lumenark: script = Latn\n# lumenark: direction = {direction}\n\
             # lumenark: origin = {origin}\n# lumenark: review = unreviewed\n\
             # lumenark: technical = {technical}\n\n"
        )
    }

    fn write(folder: &Path, name: &str, tag: &str, body: &str) {
        std::fs::create_dir_all(folder).unwrap();
        let text = header(tag, "ltr", "human", "validated") + body;
        std::fs::write(folder.join(name), text).unwrap();
    }

    fn hello(found: &FoundLanguages, tag: &str) -> Option<String> {
        found
            .catalogs
            .iter()
            .find(|catalog| catalog.metadata().tag == tag)?
            .format("fixture-hello", &MessageArgs::new())
    }

    #[test]
    fn test_files_of_the_user_come_first() {
        let dir = tempfile::tempdir().unwrap();
        let (user, shipped) = (dir.path().join("user"), dir.path().join("shipped"));
        write(&shipped, "de.ftl", "de", "fixture-hello = Hallo\n");
        write(&shipped, "fr.ftl", "fr", "fixture-hello = Bonjour\n");
        write(&user, "my-german.FTL", "de", "fixture-hello = Moin\n");
        write(&user, "fr.ftl", "fr", "fixture-hello = Salut\nbroken {\n");
        let found = load_folders(&[user, shipped], &messages());
        assert_eq!(hello(&found, "de").as_deref(), Some("Moin"));
        // The file of the user is broken, so the shipped one is used.
        assert_eq!(hello(&found, "fr").as_deref(), Some("Bonjour"));
        assert_eq!(found.catalogs.len(), 2);
        let [LanguageProblem::Broken { file, details }] = &found.problems[..] else {
            panic!("{:?}", found.problems);
        };
        assert_eq!(file, "fr.ftl");
        assert!(details.ends_with("in line 11"), "{details}");
    }

    #[test]
    fn test_english_is_used_for_messages_that_do_not_fit() {
        let dir = tempfile::tempdir().unwrap();
        let body = "fixture-hello = Hallo\nfixture-count = Fotos\nfixture-old = Alt { $name }\n";
        write(dir.path(), "de.ftl", "de", body);
        let found = load_folders(&[dir.path().to_path_buf()], &messages());
        assert_eq!(hello(&found, "de").as_deref(), Some("Hallo"));
        assert_eq!(found.catalogs[0].message_count(), 1);
        assert!(!found.catalogs[0].has_message("fixture-count"));
        let outdated = LanguageProblem::Outdated {
            file: "de.ftl".to_string(),
            count: 2,
        };
        assert_eq!(found.problems, [outdated]);
    }

    #[test]
    fn test_unsafe_text_rejects_the_file_also_in_unused_messages() {
        let dir = tempfile::tempdir().unwrap();
        for (name, body) in [
            ("bidi.ftl", "fixture-hello = Hallo\nold = a\u{202e}b\n"),
            ("escape.ftl", "fixture-hello = Hallo\nold = {\"\\u202E\"}\n"),
            ("function.ftl", "fixture-hello = Hallo\nold = {NUMBER(1)}\n"),
            ("term.ftl", "fixture-hello = Hallo\n-term = a\n"),
        ] {
            write(dir.path(), name, "de", body);
        }
        let found = load_folders(&[dir.path().to_path_buf()], &messages());
        assert!(found.catalogs.is_empty());
        assert_eq!(found.problems.len(), 4, "{:?}", found.problems);
    }

    #[test]
    fn test_files_that_cannot_be_used_have_a_reason() {
        let dir = tempfile::tempdir().unwrap();
        let write = |name: &str, text: String| std::fs::write(dir.path().join(name), text).unwrap();
        write("ar.ftl", header("ar", "rtl", "human", "validated"));
        write("copy.ftl", header("en", "ltr", "human", "validated"));
        write("draft.ftl", header("fr", "ltr", "human", "unvalidated"));
        write("large.ftl", "#".repeat(MAX_SOURCE_BYTES + 10));
        write("no-header.ftl", "fixture-hello = Hallo\n".to_string());
        // These are no languages: the source for translators, another file, and a folder.
        write("en.ftl", "anything".to_string());
        write("notes.txt", "anything".to_string());
        std::fs::create_dir(dir.path().join("folder.ftl")).unwrap();
        let missing = dir.path().join("missing");
        let found = load_folders(&[missing, dir.path().to_path_buf()], &messages());
        assert!(found.catalogs.is_empty());
        let file = |name: &str| name.to_string();
        assert_eq!(found.problems.len(), 5, "{:?}", found.problems);
        assert_eq!(
            found.problems[..2],
            [
                LanguageProblem::RightToLeft {
                    file: file("ar.ftl")
                },
                LanguageProblem::SaysEnglish {
                    file: file("copy.ftl")
                },
            ]
        );
        for problem in &found.problems[2..] {
            assert!(
                matches!(problem, LanguageProblem::Broken { .. }),
                "{problem:?}"
            );
        }
    }

    #[test]
    fn test_problems_contain_the_line() {
        let text = "one\ntwo\nthree";
        assert_eq!(with_line(text, "bad at byte 5: x"), "bad in line 2: x");
        assert_eq!(with_line(text, "bad at byte ?"), "bad at byte ?");
        assert_eq!(with_line(text, "bad"), "bad");
    }

    #[test]
    fn test_aliases_only_for_available_languages() {
        let tags = |tags: &[&str]| tags.iter().map(|tag| tag.to_string()).collect::<Vec<_>>();
        assert!(aliases(&tags(&["de", "en"])).is_empty());
        assert_eq!(
            aliases(&tags(&["nb", "zh-hans", "zh"])),
            [("no", "nb"), ("cmn", "zh-hans")].map(|(a, b)| (a.to_string(), b.to_string()))
        );
    }

    #[test]
    fn test_folders_of_archives_and_installed_versions() {
        let folders = folders_of(Path::new("/usr/bin/lumenark"));
        assert!(folders.contains(&PathBuf::from("/usr/bin/locales")));
        assert!(folders.contains(&PathBuf::from("/usr/share/lumenark/locales")));
        let program = Path::new("/Applications/Lumenark.app/Contents/MacOS/lumenark");
        let folder = "/Applications/Lumenark.app/Contents/Resources/locales";
        assert!(folders_of(program).contains(&PathBuf::from(folder)));
    }

    /// Shipped files must be stricter than those of users: nothing in them is unknown or unused.
    #[test]
    fn test_shipped_languages_are_valid() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/locales");
        let files = language_files(&folder);
        assert!(!files.is_empty());
        let messages = app_message_registry();
        for path in files {
            let source = std::fs::read(&path).unwrap();
            let name = path.file_stem().unwrap().to_string_lossy();
            let entry = entry_from_file(&name, source).unwrap();
            assert_eq!(entry.metadata.tag, name, "The file has the name of its tag");
            entry.metadata.validate().unwrap();
            load_catalog(&entry, &messages).unwrap_or_else(|error| panic!("{error}"));
        }
    }

    /// The keys in the lists of a language file, each with the name of its text.
    fn list_keys(source: &str) -> std::collections::BTreeSet<(String, String)> {
        let mut keys = std::collections::BTreeSet::new();
        let mut name = "";
        for line in source.lines() {
            let is_name = line.starts_with(|c: char| c.is_ascii_lowercase());
            if let Some((start, _)) = line.split_once(" =").filter(|_| is_name) {
                name = start;
            }
            let entry = line.trim_start().trim_start_matches('*');
            if let Some((key, _)) = entry.strip_prefix('[').and_then(|e| e.split_once(']')) {
                keys.insert((name.to_string(), key.to_string()));
            }
        }
        keys
    }

    /// A language shows the last entry of its list for a key that it does not know, which is wrong. So
    /// something new needs a text of its own instead, which is English until it is translated.
    #[test]
    fn test_shipped_languages_know_all_keys_of_lists() {
        // Forms of numbers differ. Systems without an entry have a text that fits all of them.
        let optional = [
            "zero", "one", "two", "few", "many", "other", "macos", "windows",
        ];
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/locales");
        let english = list_keys(include_str!("../locales/en.ftl"));
        assert!(english.contains(&("develop-canvas-note".into(), "brush".into())));
        for path in language_files(&folder) {
            let source = std::fs::read_to_string(&path).unwrap();
            let known = list_keys(&source);
            let missing: Vec<_> = english
                .difference(&known)
                .filter(|(name, key)| {
                    let is_translated = known.iter().any(|(other, _)| other == name);
                    is_translated && !optional.contains(&key.as_str())
                })
                .collect();
            assert!(missing.is_empty(), "{}: {missing:?}", path.display());
        }
    }

    /// Loads the shipped languages with one language preference. This takes seconds.
    fn shipped(tag: &str) -> Localizer {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/locales");
        Localizer::load_with_folders(
            &app_catalog_registry().unwrap(),
            app_message_registry(),
            &[tag],
            &[folder],
        )
    }

    /// German is the sample for other languages, so it translates everything.
    #[test]
    fn test_german_is_complete_and_can_be_chosen() {
        let german = shipped("de-AT");
        assert_eq!(german.active_tag(), "de");
        assert_ne!(german.match_kind(), MatchKind::FinalFallback);
        assert_eq!(german.problems(), []);
        let (translated, total) = german.progress();
        assert_eq!(translated, total);
        assert_eq!(shipped("xx").active_tag(), "en");
    }

    #[test]
    fn test_chinese_script_follows_the_system() {
        let simplified = ["zh", "zh_CN.UTF-8", "zh-SG", "zh-Hans-HK", "cmn"];
        let traditional = [
            "zh_TW.UTF-8",
            "zh-HK",
            "zh-MO",
            "zh-Hant",
            "zh-Hant-TW",
            "zh-Hant-HK",
            "yue-Hant-HK",
        ];
        // Only the names of the languages matter, and loading them for each tag is slow.
        let available = ["en", "zh-hans", "zh-hant"].map(String::from).to_vec();
        let aliases = aliases(&available);
        let index = CatalogIndex::new(available, aliases).unwrap();
        for tag in simplified {
            assert_eq!(resolve_catalog(&[tag], &index).tag, "zh-hans", "{tag}");
        }
        for tag in traditional {
            assert_eq!(resolve_catalog(&[tag], &index).tag, "zh-hant", "{tag}");
        }
    }
}
