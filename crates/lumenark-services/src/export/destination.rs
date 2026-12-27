//! Where exported files go, and how they are named.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use lumenark_core::{FolderId, ImageFormat, ImageId, ImageRef};
use serde::{Deserialize, Serialize};

use crate::export::OverwritePolicy;
use crate::import::usb_camera::safe_file_name;
use crate::library::Library;

/// Where exported files go.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportDestination {
    /// All into one chosen folder.
    #[default]
    Folder,
    /// Into folders like the virtual ones of the library, inside of a chosen folder.
    LibraryFolders,
    /// Next to the original of each photo.
    Originals,
}

impl ExportDestination {
    pub const ALL: [Self; 3] = [Self::Folder, Self::LibraryFolders, Self::Originals];

    pub fn name(self) -> &'static str {
        match self {
            Self::Folder => "One folder",
            Self::LibraryFolders => "Folders like in the Library",
            Self::Originals => "Next to the originals",
        }
    }

    /// Whether the user has to choose a folder.
    pub fn needs_folder(self) -> bool {
        self != Self::Originals
    }

    /// What happens to existing files. Next to originals, nothing is replaced: files there can be
    /// photos of the user that are not in the library.
    pub fn policy(self, chosen: OverwritePolicy) -> OverwritePolicy {
        match (self, chosen) {
            (Self::Originals, OverwritePolicy::Overwrite) => OverwritePolicy::Rename,
            _ => chosen,
        }
    }
}

/// Finds the folder and the name of each exported file, so that no two photos get the same file.
///
/// Photos of different folders and virtual copies often have the same file name. In the same
/// folder, the first one keeps it, and the others get a number. The same photos in the same order
/// always get the same names, so exporting them again replaces the right files.
pub struct ExportTargets<'a> {
    library: &'a Library,
    /// The open photo, which may not be in the library.
    open: Option<&'a ImageRef>,
    destination: ExportDestination,
    /// The chosen folder.
    folder: PathBuf,
    /// Folders inside of the chosen one.
    subfolders: HashMap<ImageId, PathBuf>,
    extension: &'static str,
    /// Files that must not be replaced.
    originals: HashSet<String>,
    /// Files without extension.
    used: HashSet<String>,
}

impl<'a> ExportTargets<'a> {
    /// `place` is the virtual folder that the user exports from. Photos can be in several, and this
    /// one is used if possible.
    pub fn new(
        library: &'a Library,
        open: Option<&'a ImageRef>,
        destination: ExportDestination,
        folder: &Path,
        place: Option<FolderId>,
        format: ImageFormat,
    ) -> Self {
        let subfolders = match destination {
            ExportDestination::LibraryFolders => subfolders(library, place),
            _ => HashMap::new(),
        };
        let originals = match destination {
            ExportDestination::Originals => {
                let images = library.images().iter().chain(open);
                let paths = images.flat_map(|image| [Some(&image.path), image.companion.as_ref()]);
                paths.flatten().map(|path| key(path)).collect()
            }
            _ => HashSet::new(),
        };
        Self {
            library,
            open,
            destination,
            folder: folder.to_path_buf(),
            subfolders,
            extension: format.as_str(),
            originals,
            used: HashSet::new(),
        }
    }

    /// Do not use the name of this file, which was exported before.
    pub fn reserve(&mut self, file: &Path) {
        self.used.insert(key(&file.with_extension("")));
    }

    /// The folder and the name without extension for a photo. Uses `name` if it is free.
    pub fn find(&mut self, id: ImageId, filename: &str, name: Option<&str>) -> (PathBuf, String) {
        let folder = self.folder_of(id);
        if let Some(name) = name
            && self.take(&folder, name)
        {
            return (folder, name.to_string());
        }
        let stem = stem_of(filename);
        let mut name = stem.to_string();
        let mut number = 0;
        while !self.take(&folder, &name) {
            number += 1;
            name = format!("{stem}_{number}");
        }
        (folder, name)
    }

    fn take(&mut self, folder: &Path, name: &str) -> bool {
        let file = folder.join(format!("{name}.{}", self.extension));
        !self.originals.contains(&key(&file)) && self.used.insert(key(&folder.join(name)))
    }

    fn folder_of(&self, id: ImageId) -> PathBuf {
        match self.destination {
            ExportDestination::Folder => self.folder.clone(),
            ExportDestination::LibraryFolders => match self.subfolders.get(&id) {
                Some(subfolder) => self.folder.join(subfolder),
                None => self.folder.clone(),
            },
            ExportDestination::Originals => {
                let open = self.open.filter(|image| image.id == id);
                let image = self.library.image(id).or(open);
                // The export of an unknown photo fails and tells why.
                let folder = image.and_then(|image| image.path.parent());
                folder.unwrap_or(Path::new("")).to_path_buf()
            }
        }
    }
}

/// Windows and macOS ignore the case. Windows allows two kinds of separators, which become the same.
fn key(path: &Path) -> String {
    let path: PathBuf = path.components().collect();
    path.to_string_lossy().to_lowercase()
}

pub(super) fn stem_of(filename: &str) -> &str {
    let stem = Path::new(filename).file_stem();
    stem.and_then(|stem| stem.to_str()).unwrap_or("export")
}

/// A path like the virtual folder of each photo. Photos without one are left out.
///
/// A photo can be in several folders, but is exported once: into a folder inside of `place` if there
/// is one, then into the most nested one, and then into the first one by name.
fn subfolders(library: &Library, place: Option<FolderId>) -> HashMap<ImageId, PathBuf> {
    let folders = library.folders();
    let by_id: HashMap<_, _> = folders.iter().map(|folder| (folder.id, folder)).collect();
    let mut found: Vec<_> = folders
        .iter()
        .map(|folder| {
            let (mut names, mut is_inside) = (Vec::new(), false);
            let mut current = Some(folder);
            while let Some(folder) = current {
                is_inside |= place == Some(folder.id);
                names.push(folder_name(&folder.name));
                current = folder.parent.and_then(|id| by_id.get(&id).copied());
            }
            names.reverse();
            (!is_inside, Reverse(names.len()), names, folder.id)
        })
        .collect();
    found.sort();
    let mut subfolders = HashMap::new();
    for (_, _, names, id) in found {
        let path: PathBuf = names.iter().collect();
        for image in library.photos_directly_in(id) {
            subfolders.entry(image).or_insert_with(|| path.clone());
        }
    }
    subfolders
}

/// A name for a folder on disk, valid on all systems.
fn folder_name(name: &str) -> String {
    let name = safe_file_name(name.trim());
    let stem = name.split('.').next().unwrap_or_default().trim_end();
    let is_numbered = |prefix: &str| {
        let number = stem
            .get(..3)
            .filter(|start| start.eq_ignore_ascii_case(prefix));
        number.is_some() && matches!(stem.as_bytes()[3..], [b'1'..=b'9'])
    };
    let is_device = ["con", "prn", "aux", "nul"]
        .iter()
        .any(|device| stem.eq_ignore_ascii_case(device));
    // Windows does not allow the names of old devices.
    if is_device || is_numbered("com") || is_numbered("lpt") {
        return format!("_{name}");
    }
    name
}

#[cfg(test)]
mod tests {
    use lumenark_catalog::{Catalog, Companion};

    use super::*;

    fn image(path: &str) -> ImageRef {
        ImageRef::new(path.into(), 6, 4, ImageFormat::Jpeg, path.into())
    }

    fn targets<'a>(
        library: &'a Library,
        destination: ExportDestination,
        place: Option<FolderId>,
    ) -> ExportTargets<'a> {
        let format = ImageFormat::Jpeg;
        ExportTargets::new(library, None, destination, Path::new("out"), place, format)
    }

    fn library(images: &[ImageRef]) -> (Catalog, Library) {
        let catalog = Catalog::in_memory().unwrap();
        for image in images {
            catalog.insert_image(image).unwrap();
        }
        let library = Library::load(&catalog).unwrap();
        (catalog, library)
    }

    #[test]
    fn test_names_are_unique() {
        let library = Library::default();
        let mut targets = targets(&library, ExportDestination::Folder, None);
        let names = ["a.jpg", "a_1.jpg", "A.CR3", "a.b.jpg", "a.jpg"].map(|filename| {
            let (folder, name) = targets.find(ImageId::new(), filename, None);
            assert_eq!(folder, Path::new("out"));
            name
        });
        assert_eq!(names, ["a", "a_1", "A_2", "a.b", "a_3"]);
    }

    #[test]
    fn test_names_of_an_earlier_export() {
        let library = Library::default();
        let mut targets = targets(&library, ExportDestination::Folder, None);
        targets.reserve(Path::new("out/a.jpg"));
        let mut find = |filename, name| targets.find(ImageId::new(), filename, name).1;
        assert_eq!(find("a.jpg", Some("a_1")), "a_1");
        // They were in different folders before.
        assert_eq!(find("a.jpg", Some("a")), "a_2");
    }

    #[test]
    fn test_folders_of_the_library() {
        let images = ["1/a.jpg", "2/a.jpg", "3/a.jpg", "4/a.jpg"].map(image);
        let ids = images.each_ref().map(|image| image.id);
        let (catalog, mut library) = library(&images);
        let italy = library.create_folder(&catalog, None, "Italy").unwrap();
        let rome = library
            .create_folder(&catalog, Some(italy), "Rome: day 1/2")
            .unwrap();
        let best = library.create_folder(&catalog, None, "Best").unwrap();
        let nested = library
            .create_folder(&catalog, Some(best), "Of the year")
            .unwrap();
        library.add_to_folder(&catalog, italy, &ids[..2]).unwrap();
        library.add_to_folder(&catalog, rome, &ids[1..3]).unwrap();
        library.add_to_folder(&catalog, nested, &ids[2..3]).unwrap();

        let find = |place| {
            let mut targets = targets(&library, ExportDestination::LibraryFolders, place);
            ids.map(|id| {
                let (folder, name) = targets.find(id, "a.jpg", None);
                (folder, name)
            })
        };
        let out = Path::new("out");
        let rome_folder = out.join("Italy").join("Rome_ day 1_2");
        let nested_folder = out.join("Best").join("Of the year");
        let expected = [
            out.join("Italy"),
            rome_folder.clone(),
            nested_folder,
            out.to_path_buf(),
        ];
        // The folders are different, so the names can be the same.
        assert_eq!(find(None), expected.map(|folder| (folder, "a".to_string())));
        // The folder that the user looks at is more important.
        assert_eq!(find(Some(italy))[2], (rome_folder, "a_1".to_string()));
    }

    #[test]
    fn test_folder_names_are_valid_everywhere() {
        for (name, expected) in [
            ("Italy", "Italy"),
            ("..", "_"),
            ("a/b", "a_b"),
            (" a. ", "a"),
            ("日本", "日本"),
            ("con", "_con"),
            ("Aux.2024", "_Aux.2024"),
            ("COM1", "_COM1"),
            ("Com10", "Com10"),
            ("Contacts", "Contacts"),
            ("äöü1", "äöü1"),
        ] {
            assert_eq!(folder_name(name), expected);
        }
    }

    #[test]
    fn test_originals_keep_their_names() {
        let images = ["1/a.jpeg", "2/a.png", "1/b.CR3", "1/a_1.jpeg"].map(image);
        let ids = images.each_ref().map(|image| image.id);
        let (catalog, _) = library(&images);
        let companion = Companion {
            path: "1/b.JPEG".into(),
            file_hash: "b".into(),
        };
        catalog
            .set_companion(Path::new("1/b.CR3"), &companion)
            .unwrap();
        let library = Library::load(&catalog).unwrap();
        let mut targets = targets(&library, ExportDestination::Originals, None);
        let mut find = |index: usize| {
            let image: &ImageRef = &images[index];
            let (folder, name) = targets.find(ids[index], &image.filename, None);
            assert_eq!(Some(folder.as_path()), image.path.parent());
            name
        };
        assert_eq!(find(0), "a_2", "a and a_1 are originals");
        assert_eq!(find(1), "a");
        assert_eq!(find(2), "b_1", "the camera made a JPEG as well");
    }

    #[test]
    fn test_nothing_is_replaced_next_to_originals() {
        let policy =
            |destination: ExportDestination| destination.policy(OverwritePolicy::Overwrite);
        assert_eq!(
            policy(ExportDestination::Originals),
            OverwritePolicy::Rename
        );
        assert_eq!(
            policy(ExportDestination::Folder),
            OverwritePolicy::Overwrite
        );
    }
}
