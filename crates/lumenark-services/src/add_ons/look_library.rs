//! Camera profiles and color tables that the user imported.

use std::path::{Path, PathBuf};
use std::sync::{PoisonError, RwLock};

use image::RgbaImage;
use lumenark_core::{CameraProfile, CreativeLook, EditGraph, LookStyle, compute_file_hash};
use lumenark_image::{ImageError, LookFile, Photo, Renderer, Shot, View, set_look_files};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::warn;

use crate::add_ons::{AddOnFailure, Files, RestoredAddOns, write_whole};
use crate::develop::session::ImageSession;
use crate::error::ServiceError;

pub(crate) const INDEX: &str = "index.json";

/// Longest side of the pictures that show looks, in pixels.
const PREVIEW_SIZE: f32 = 176.0;

/// A file that the user imported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportedLook {
    pub name: String,
    /// The hash of its content.
    pub file: String,
    pub kind: LookFileKind,
    /// The camera that a profile is for.
    pub camera: Option<String>,
    /// The user removed it from the list. Photos can still use it.
    is_hidden: bool,
}

impl ImportedLook {
    /// Where it is in the folder.
    fn file_name(&self) -> PathBuf {
        Path::new(&self.file).with_extension(self.kind.extension())
    }

    /// Whether a profile is for the camera of a photo.
    fn fits(&self, shot: &Shot) -> bool {
        // If nobody knows, the user has to.
        self.camera.as_ref().is_none_or(|made_for| {
            let camera = camera_key(shot.camera_maker.as_deref(), shot.camera.as_deref());
            Some(normalized(made_for)) == camera
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LookFileKind {
    CameraProfile,
    ColorTable,
}

impl LookFileKind {
    const fn extension(self) -> &'static str {
        match self {
            Self::CameraProfile => "dcp",
            Self::ColorTable => "cube",
        }
    }
}

/// A file that can be imported.
pub struct CheckedLook {
    look: ImportedLook,
    path: PathBuf,
}

impl CheckedLook {
    /// Read a file that the user chose. This can take a moment.
    pub fn read(path: PathBuf) -> Result<Self, ServiceError> {
        let content = LookFile::read(&path).map_err(|problem| ServiceError::LookFile {
            name: path.file_name().unwrap_or_default().display().to_string(),
            problem,
        })?;
        let kind = match content {
            LookFile::Profile(_) => LookFileKind::CameraProfile,
            LookFile::Table(..) => LookFileKind::ColorTable,
        };
        // Many tables have a title that nobody changed, but their files have a useful name.
        let own_name = content
            .name()
            .filter(|_| kind == LookFileKind::CameraProfile);
        let file_name = || path.file_stem().unwrap_or_default().display().to_string();
        let look = ImportedLook {
            name: own_name.map_or_else(file_name, str::to_string),
            file: compute_file_hash(&path)?,
            kind,
            camera: content.camera().map(str::to_string),
            is_hidden: false,
        };
        Ok(Self { look, path })
    }
}

/// The profile for new photos from a camera.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct DefaultProfile {
    /// See [`camera_key`].
    camera: String,
    profile: CameraProfile,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Index {
    files: Vec<ImportedLook>,
    defaults: Vec<DefaultProfile>,
}

impl Index {
    /// Empty if there is none.
    fn read(folder: &Path) -> std::io::Result<Self> {
        match std::fs::read(folder.join(INDEX)) {
            Ok(content) => Ok(serde_json::from_slice(&content)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }
}

/// The list and all files in it, for a backup. None if the list is damaged, because the catalog
/// is more important than looks.
pub(crate) fn stored_files(folder: &Path) -> std::io::Result<Vec<PathBuf>> {
    use std::io::ErrorKind::{InvalidData, UnexpectedEof};
    let index = match Index::read(folder) {
        Err(e) if matches!(e.kind(), InvalidData | UnexpectedEof) => {
            warn!(error = %e, "The list of looks is damaged and not a part of the backup");
            return Ok(Vec::new());
        }
        index => index?,
    };
    let files = index.files.iter().map(|look| folder.join(look.file_name()));
    Ok(files.chain([folder.join(INDEX)]).collect())
}

/// The same for the whole process, because photos are added in many places.
static KNOWN: RwLock<Index> = RwLock::new(Index {
    files: Vec::new(),
    defaults: Vec::new(),
});

/// All imported files, and the profiles that new photos start with.
pub struct LookLibrary {
    folder: PathBuf,
    index: Index,
}

impl LookLibrary {
    /// Find the files in a folder, which does not have to exist, and make them available.
    pub fn load(folder: PathBuf) -> Self {
        let index = Index::read(&folder).unwrap_or_else(|e| {
            warn!(error = %e, "Failed to read the list of looks");
            Index::default()
        });
        let library = Self { folder, index };
        library.publish();
        library
    }

    /// Color tables, sorted by name.
    pub fn looks(&self) -> Vec<CreativeLook> {
        let mut looks: Vec<_> = self
            .shown(LookFileKind::ColorTable)
            .map(|look| {
                let file = look.file.clone();
                CreativeLook::new(&look.name, LookStyle::Table { file })
            })
            .collect();
        looks.sort_by_key(|look| look.name.to_lowercase());
        looks
    }

    /// Camera profiles that fit to a photo, sorted by name.
    pub fn profiles(&self, shot: &Shot) -> Vec<CameraProfile> {
        let mut profiles: Vec<_> = self
            .shown(LookFileKind::CameraProfile)
            .filter(|look| look.fits(shot))
            .map(profile)
            .collect();
        profiles.sort_by_key(|profile| profile.name().to_lowercase());
        profiles
    }

    /// Camera profiles for all cameras, sorted by name. With the camera that they are for.
    pub fn all_profiles(&self) -> Vec<(CameraProfile, Option<String>)> {
        let mut profiles: Vec<_> = self
            .shown(LookFileKind::CameraProfile)
            .map(|look| (profile(look), look.camera.clone()))
            .collect();
        profiles.sort_by_key(|(profile, _)| profile.name().to_lowercase());
        profiles
    }

    /// The name of a file in the list.
    pub fn shown_name(&self, file: &str) -> Option<&str> {
        let mut files = self.index.files.iter();
        let look = files.find(|look| look.file == file && !look.is_hidden)?;
        Some(&look.name)
    }

    fn shown(&self, kind: LookFileKind) -> impl Iterator<Item = &ImportedLook> {
        let files = self.index.files.iter();
        files.filter(move |look| look.kind == kind && !look.is_hidden)
    }

    /// Copy a file to the folder. A profile is used for new photos from its camera, unless there
    /// is another one.
    pub fn add(&mut self, checked: CheckedLook) -> Result<ImportedLook, ServiceError> {
        self.store(checked, true)
    }

    /// Add a camera profile that this app made. New photos only use it if the user wants that,
    /// because it is for the light of one photo.
    pub(crate) fn add_made_profile(&mut self, file: &[u8]) -> Result<CameraProfile, ServiceError> {
        let path = self.folder.join("made.dcp");
        write_whole(&path, file)?;
        let added = CheckedLook::read(path.clone()).and_then(|look| self.store(look, false));
        // It was copied.
        let _ = std::fs::remove_file(&path);
        Ok(profile(&added?))
    }

    fn store(
        &mut self,
        checked: CheckedLook,
        is_default: bool,
    ) -> Result<ImportedLook, ServiceError> {
        let CheckedLook { mut look, path } = checked;
        std::fs::create_dir_all(&self.folder)?;
        let target = self.path(&look);
        // It must not be damaged if the disk is full.
        let temporary = target.with_extension("part");
        let copied = std::fs::copy(path, &temporary);
        if let Err(e) = copied.and_then(|_| std::fs::rename(&temporary, &target)) {
            // Fails if it could not be created.
            let _ = std::fs::remove_file(&temporary);
            return Err(e.into());
        }

        self.index.files.retain(|known| known.file != look.file);
        look.name = self.free_name(&look);
        if let Some(camera) = look.camera.as_ref().filter(|_| is_default) {
            let camera = normalized(camera);
            let is_first = self
                .index
                .defaults
                .iter()
                .all(|known| known.camera != camera);
            if is_first {
                let profile = profile(&look);
                self.index.defaults.push(DefaultProfile { camera, profile });
            }
        }
        self.index.files.push(look.clone());
        self.save()?;
        Ok(look)
    }

    /// The name of a file, or with a number if another one has it.
    fn free_name(&self, look: &ImportedLook) -> String {
        let is_taken = |name: &str| self.shown(look.kind).any(|other| other.name == name);
        let numbered = (2..).map(|number| format!("{} ({number})", look.name));
        std::iter::once(look.name.clone())
            .chain(numbered)
            .find(|name| !is_taken(name))
            .unwrap_or_default()
    }

    /// Add files of a backup that are not there. `with_defaults` also uses its profiles for new
    /// photos.
    pub(crate) fn restore(
        &mut self,
        files: &Files,
        with_defaults: bool,
        report: &mut RestoredAddOns,
    ) {
        let index = files.get(INDEX).map(|list| serde_json::from_slice(list));
        let Some(Ok(index)) = index else {
            return report.failed.push(AddOnFailure::LookList);
        };
        let index: Index = index;
        for mut look in index.files {
            let mut known = self.index.files.iter();
            if known.any(|known| known.file == look.file) && self.path(&look).exists() {
                continue;
            }
            let name = look.file_name();
            let content = name.to_str().and_then(|name| files.get(name));
            // This also makes sure that it cannot be written anywhere else.
            let is_intact = |content: &&Vec<u8>| *blake3::hash(content).to_hex() == *look.file;
            let written = content
                .filter(is_intact)
                .ok_or_else(|| std::io::ErrorKind::InvalidData.into())
                .and_then(|content| write_whole(&self.path(&look), content));
            if let Err(e) = written {
                warn!(name = look.name, error = %e, "Cannot restore a look");
                report.failed.push(AddOnFailure::Raw(look.name));
                continue;
            }
            self.index.files.retain(|known| known.file != look.file);
            look.name = self.free_name(&look);
            self.index.files.push(look);
            report.added += 1;
        }
        if with_defaults {
            let is_usable = |default: &DefaultProfile| {
                let file = default.profile.file();
                file.is_none_or(|file| self.index.files.iter().any(|look| look.file == file))
            };
            let defaults = index.defaults.into_iter().filter(is_usable).collect();
            self.index.defaults = defaults;
        }
        if let Err(e) = self.save() {
            warn!(error = %e, "Cannot save the list of looks");
            report.failed.push(AddOnFailure::LookList);
        }
    }

    /// Remove a file from the list. Photos that use it stay as they are, but it is not used for
    /// new ones.
    pub fn remove(&mut self, file: &str) -> Result<(), ServiceError> {
        let files = self.index.files.iter_mut();
        files
            .filter(|look| look.file == file)
            .for_each(|look| look.is_hidden = true);
        let defaults = &mut self.index.defaults;
        defaults.retain(|known| known.profile.file() != Some(file));
        self.save()
    }

    /// The profile for new photos from the same camera.
    pub fn default_profile(&self, shot: &Shot) -> CameraProfile {
        find_default(
            &self.index.defaults,
            shot.camera_maker.as_deref(),
            shot.camera.as_deref(),
        )
        .unwrap_or_default()
    }

    /// Use a profile for new photos from the same camera. Does nothing if it is not known.
    pub fn set_default_profile(
        &mut self,
        shot: &Shot,
        profile: CameraProfile,
    ) -> Result<(), ServiceError> {
        let Some(camera) = camera_key(shot.camera_maker.as_deref(), shot.camera.as_deref()) else {
            return Ok(());
        };
        self.index.defaults.retain(|known| known.camera != camera);
        // Also store the standard, so that importing a profile does not replace it.
        self.index.defaults.push(DefaultProfile { camera, profile });
        self.save()
    }

    fn save(&self) -> Result<(), ServiceError> {
        self.publish();
        std::fs::create_dir_all(&self.folder)?;
        let content = serde_json::to_vec_pretty(&self.index).map_err(std::io::Error::from)?;
        let path = self.folder.join(INDEX);
        let temporary = path.with_extension("part");
        std::fs::write(&temporary, content)?;
        std::fs::rename(&temporary, &path)?;
        Ok(())
    }

    /// Let everything that renders or imports photos know.
    fn publish(&self) {
        let files = self.index.files.iter();
        set_look_files(files.map(|look| (look.file.clone(), self.path(look))));
        let mut known = KNOWN.write().unwrap_or_else(PoisonError::into_inner);
        known.clone_from(&self.index);
    }

    fn path(&self, look: &ImportedLook) -> PathBuf {
        self.folder.join(look.file_name())
    }
}

fn profile(look: &ImportedLook) -> CameraProfile {
    CameraProfile::File {
        name: look.name.clone(),
        file: look.file.clone(),
    }
}

/// The profile that a new photo from a camera starts with.
pub(crate) fn starting_profile(maker: Option<&str>, camera: Option<&str>) -> CameraProfile {
    let known = KNOWN.read().unwrap_or_else(PoisonError::into_inner);
    find_default(&known.defaults, maker, camera).unwrap_or_default()
}

/// Whether an imported profile is for the camera of a photo, also if the user removed it from the
/// list.
pub(crate) fn is_profile_for(file: &str, shot: &Shot) -> bool {
    let known = KNOWN.read().unwrap_or_else(PoisonError::into_inner);
    let mut profiles = known.files.iter();
    profiles.any(|look| {
        look.file == file && look.kind == LookFileKind::CameraProfile && look.fits(shot)
    })
}

fn find_default(
    defaults: &[DefaultProfile],
    maker: Option<&str>,
    camera: Option<&str>,
) -> Option<CameraProfile> {
    let camera = camera_key(maker, camera)?;
    let known = defaults.iter().find(|known| known.camera == camera)?;
    Some(known.profile.clone())
}

/// The same for a camera in a photo and in a profile. Profiles always start with the name of the
/// maker, but only some cameras do.
fn camera_key(maker: Option<&str>, camera: Option<&str>) -> Option<String> {
    let camera = normalized(camera?);
    // Without words like "Corporation".
    let maker = maker.and_then(|maker| maker.split_whitespace().next());
    let maker = normalized(maker.unwrap_or_default());
    if camera.is_empty() {
        None
    } else if camera.starts_with(&maker) {
        Some(camera)
    } else {
        Some(maker + &camera)
    }
}

fn normalized(name: &str) -> String {
    let letters = name.chars().filter(|c| c.is_alphanumeric());
    letters.flat_map(char::to_lowercase).collect()
}

/// Shows a photo with different looks, which can be done on another thread.
pub struct LookPreviews {
    photo: Arc<Photo>,
    graph: EditGraph,
    view: View,
    looks: Vec<CreativeLook>,
}

impl LookPreviews {
    /// Uses all other edits of the photo.
    pub fn new(session: &ImageSession, looks: Vec<CreativeLook>) -> Self {
        let graph = session.graph().clone();
        let mut view = View::full(session.size());
        let scale = PREVIEW_SIZE / view.size[0].max(view.size[1]);
        view.output = view.size.map(|side| (side * scale).round().max(1.0) as u32);
        Self {
            photo: Arc::clone(&session.photo),
            graph,
            view,
            looks,
        }
    }

    /// One picture for each look. Those that cannot be used are missing.
    pub fn run(self, renderer: &Renderer) -> Result<Vec<(CreativeLook, RgbaImage)>, ServiceError> {
        let Self {
            photo,
            mut graph,
            view,
            looks,
        } = self;
        let mut render =
            |look: CreativeLook| -> Result<Option<(CreativeLook, RgbaImage)>, ServiceError> {
                let problem = look.file().and_then(lumenark_image::look_file_problem);
                graph.look = Some(look.clone());
                let image = match renderer.preview_cpu(&photo, &graph, view) {
                    Ok(image) => image,
                    Err(e @ ImageError::LensCorrection) => return Err(e.into()),
                    Err(e) => {
                        warn!(error = %e, "No look preview");
                        return Ok(None);
                    }
                };
                Ok((problem.is_none()).then_some((look, image)))
            };
        let mut previews = Vec::new();
        for look in looks {
            if let Some(preview) = render(look)? {
                previews.push(preview);
            }
        }
        Ok(previews)
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::{ImageId, LensProfile, LookGroup};

    use super::*;

    /// A table that swaps red and blue, and a profile for a camera.
    fn files(folder: &Path) -> [PathBuf; 2] {
        let table = folder.join("Swapped.cube");
        let mut content = "TITLE \"Untitled\"\nLUT_3D_SIZE 2\n".to_string();
        for index in 0..8 {
            content += &format!("{} {} {}\n", index / 4, index / 2 % 2, index % 2);
        }
        std::fs::write(&table, content).unwrap();
        let path = folder.join("camera.dcp");
        std::fs::write(&path, sample_profile("Studio", "Sony ILCE-7M3")).unwrap();
        [table, path]
    }

    /// A profile with nothing but a curve.
    fn sample_profile(name: &str, camera: &str) -> Vec<u8> {
        let texts = [(50708_u16, camera), (50936, name)];
        let start = 8 + 2 + 3 * 12 + 4;
        let mut file = b"IIRC\x08\0\0\0\x03\0".to_vec();
        let mut data = Vec::new();
        for (tag, text) in texts {
            file.extend(tag.to_le_bytes());
            file.extend(2_u16.to_le_bytes());
            file.extend((text.len() as u32 + 1).to_le_bytes());
            file.extend((start + data.len() as u32).to_le_bytes());
            data.extend(text.bytes());
            data.push(0);
        }
        file.extend(50940_u16.to_le_bytes());
        file.extend(11_u16.to_le_bytes());
        file.extend(4_u32.to_le_bytes());
        file.extend((start + data.len() as u32).to_le_bytes());
        for value in [0.0_f32, 0.0, 1.0, 1.0] {
            data.extend(value.to_le_bytes());
        }
        file.extend([0; 4]);
        file.extend(data);
        file
    }

    fn shot(maker: &str, camera: &str) -> Shot {
        Shot {
            camera_maker: Some(maker.into()),
            camera: Some(camera.into()),
            ..Shot::default()
        }
    }

    /// Everything in one test, because the files are shared by the whole process.
    #[allow(clippy::cognitive_complexity)]
    #[test]
    fn test_library() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("looks");
        let mut library = LookLibrary::load(folder.clone());
        for path in files(dir.path()) {
            library.add(CheckedLook::read(path).unwrap()).unwrap();
        }
        let sony = shot("SONY", "ILCE-7M3");
        let looks = library.looks();
        assert_eq!(looks.len(), 1);
        assert_eq!(looks[0].name, "Swapped");
        let profiles = library.profiles(&sony);
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].name(), "Studio");
        let canon = shot("Canon", "Canon EOS R5");
        assert!(library.profiles(&canon).is_empty());
        let file = profiles[0].file().unwrap();
        assert!(is_profile_for(file, &sony) && !is_profile_for(file, &canon));
        assert!(!is_profile_for(looks[0].file().unwrap(), &sony));
        let made_for = Some("Sony ILCE-7M3".to_string());
        assert_eq!(library.all_profiles(), [(profiles[0].clone(), made_for)]);

        // One that the app made is not used for new photos, and keeps the name of others free.
        let made = sample_profile("Studio", "Canon EOS R5");
        let made = library.add_made_profile(&made).unwrap();
        assert_eq!(made.name(), "Studio (2)");
        assert_eq!(library.profiles(&canon), std::slice::from_ref(&made));
        assert_eq!(library.default_profile(&canon), CameraProfile::Standard);
        assert!(!folder.join("made.dcp").exists());
        library.remove(made.file().unwrap()).unwrap();

        // The first profile is used for new photos.
        assert_eq!(library.default_profile(&sony), profiles[0]);
        let starting = || starting_profile(Some("SONY"), Some("ILCE-7M3"));
        assert_eq!(starting(), profiles[0]);
        let standard = CameraProfile::Standard;
        library
            .set_default_profile(&sony, standard.clone())
            .unwrap();
        assert_eq!(starting(), standard);
        let [table, profile] = files(dir.path());
        library.add(CheckedLook::read(profile).unwrap()).unwrap();
        assert_eq!(library.default_profile(&sony), standard);
        library
            .set_default_profile(&sony, profiles[0].clone())
            .unwrap();

        // Previews show the look.
        let image = image::RgbImage::from_pixel(400, 200, image::Rgb([200, 100, 50]));
        let path = dir.path().join("photo.png");
        image.save(&path).unwrap();
        let renderer = Renderer::cpu();
        let session = crate::open_image(None, &renderer, &path).unwrap();
        let mut all = LookGroup::BlackWhite.looks();
        all.push(looks[0].clone());
        let missing = LookStyle::Table {
            file: "missing".into(),
        };
        all.push(CreativeLook::new("Missing", missing));
        let count = all.len();
        let previews = LookPreviews::new(&session, all).run(&renderer).unwrap();
        assert_eq!(previews.len(), count - 1);
        assert_eq!(previews[0].1.dimensions(), (176, 88));
        let [r, g, b, _] = previews[0].1.get_pixel(80, 40).0;
        assert!(r.abs_diff(g) <= 1 && g.abs_diff(b) <= 1, "{r} {g} {b}");
        assert_eq!(
            previews[count - 2].1.get_pixel(80, 40).0,
            [50, 100, 200, 255]
        );

        // After a restart, and after removing them, photos can still use them.
        let mut library = LookLibrary::load(folder.clone());
        assert_eq!(library.looks(), looks);
        assert_eq!(library.default_profile(&sony), profiles[0]);
        let file = looks[0].file().unwrap();
        library.remove(file).unwrap();
        library.remove(profiles[0].file().unwrap()).unwrap();
        assert!(library.looks().is_empty() && library.profiles(&sony).is_empty());
        assert!(is_profile_for(profiles[0].file().unwrap(), &sony));
        assert_eq!(library.default_profile(&sony), standard);
        let mut graph = EditGraph::new(ImageId::new());
        graph.look = Some(looks[0].clone());
        assert!(renderer.render_full(&session.photo, &graph).is_ok());
        library.add(CheckedLook::read(table).unwrap()).unwrap();
        assert_eq!(library.looks(), looks);

        // Without the file, only previews work.
        std::fs::remove_dir_all(&folder).unwrap();
        LookLibrary::load(folder);
        assert!(renderer.render_full(&session.photo, &graph).is_err());
        let view = View::full([400, 200]);
        assert!(renderer.preview_cpu(&session.photo, &graph, view).is_ok());

        let path = dir.path().join("wrong.cube");
        std::fs::write(&path, "Hello").unwrap();
        let problem = CheckedLook::read(path).err().unwrap().to_string();
        assert!(problem.contains("wrong.cube"), "{problem}");
    }

    #[test]
    fn lens_errors_are_not_filtered_out_of_look_previews() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("photo.png");
        image::RgbImage::new(40, 20).save(&path).unwrap();
        let renderer = Renderer::cpu();
        let mut session = crate::open_image(None, &renderer, &path).unwrap();
        session.graph_mut().lens.profile = Some(LensProfile {
            lens: "Damaged saved profile".into(),
            is_embedded: false,
            focal_length: 25.0,
            aperture: Some(2.8),
            distortion: None,
            fringes: None,
            vignetting: Some([3.4e38, 1e38, -3.4e38]),
        });
        session.graph_mut().lens.vignetting_amount = 200.0;

        let result = LookPreviews::new(&session, LookGroup::BlackWhite.looks()).run(&renderer);
        assert!(matches!(
            result,
            Err(ServiceError::Image(ImageError::LensCorrection))
        ));
    }

    #[test]
    fn test_camera_names() {
        for (maker, camera, profile) in [
            ("Canon", "Canon EOS R5", "Canon EOS R5"),
            ("NIKON CORPORATION", "NIKON Z 6", "Nikon Z 6"),
            ("SONY", "ILCE-7M3", "Sony ILCE-7M3"),
            ("OLYMPUS CORPORATION", "E-M1MarkII", "Olympus E-M1MarkII"),
        ] {
            let key = camera_key(Some(maker), Some(camera));
            assert_eq!(key, Some(normalized(profile)));
        }
        assert_eq!(camera_key(Some("Canon"), None), None);
        assert_eq!(camera_key(None, Some("X-T3")).as_deref(), Some("xt3"));
    }
}
