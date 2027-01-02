//! Watermarks: the logos of the user, fonts of the system, and a preview.
//!
//! The app keeps a copy of each logo in a folder next to the catalog, so that a watermark stays
//! complete when the user moves or deletes the file. Settings, presets, and projects contain only its
//! name.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};

use fontique::{Collection, CollectionOptions, QueryFamily, QueryFont, QueryStatus, SourceCache};
use image::RgbaImage;
use lumenark_catalog::Catalog;
use lumenark_core::{WatermarkConfig, WatermarkKind, WatermarkLogo};
use lumenark_image::{FontFile, LinearImage, Watermark, decode_image, has_outlines, resize_to};
use tracing::warn;

use crate::add_ons::{AddOnFailure, Files, RestoredAddOns, write_whole};
use crate::error::ServiceError;

/// Name of the folder next to the catalog.
pub const LOGO_FOLDER: &str = "logos";
/// Formats of logos, as extensions.
pub const LOGO_FORMATS: [&str; 6] = ["png", "jpg", "jpeg", "webp", "tif", "tiff"];
/// Much more than most logos have. All of them are in every backup.
const MAX_LOGO_SIZE: u64 = 20 << 20;
/// Longer side of a preview in pixels.
const PREVIEW_SIZE: u32 = 768;

/// The folder with the logos for this catalog.
pub fn logo_folder(catalog: &Catalog) -> PathBuf {
    catalog.path().with_file_name(LOGO_FOLDER)
}

/// Check a picture and keep a copy of it in `folder`. This is slow for large pictures.
pub fn add_logo(folder: &Path, path: &Path) -> Result<WatermarkLogo, ServiceError> {
    let name = path.file_name().unwrap_or(path.as_os_str());
    let name = name.to_string_lossy().into_owned();
    let extension = path.extension().and_then(|extension| extension.to_str());
    let extension = extension.unwrap_or_default().to_lowercase();
    if !LOGO_FORMATS.contains(&extension.as_str()) {
        return Err(ServiceError::LogoFormat(name));
    }
    if path.metadata()?.len() > MAX_LOGO_SIZE {
        return Err(ServiceError::LogoTooLarge(name));
    }
    let content = std::fs::read(path)?;
    let file = format!("{}.{extension}", logo_hash(&content));
    let copy = folder.join(&file);
    let picture = decode_image(path)?.image;
    let (width, height) = picture.dimensions();
    let mut places = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
    if places.all(|(x, y)| picture.get(x, y)[3] <= 0.0) {
        return Err(ServiceError::LogoInvisible(name));
    }
    if std::fs::read(&copy).ok().as_ref() != Some(&content) {
        write_whole(&copy, &content)?;
    }
    Ok(WatermarkLogo { file, name })
}

/// Load what a watermark needs. It fails if something is missing, because photos without their
/// watermark must not be given away by accident. `folder` has the logos.
pub(crate) fn load(
    folder: Option<&Path>,
    config: &WatermarkConfig,
) -> Result<Option<Watermark>, ServiceError> {
    if config.is_empty() {
        return Ok(None);
    }
    Ok(Some(match config.kind {
        WatermarkKind::Logo => {
            let logo = config.logo.as_ref().ok_or(ServiceError::LogoNotChosen)?;
            let missing = || ServiceError::LogoMissing(logo.name.clone());
            let path = folder.ok_or_else(missing)?.join(&logo.file);
            if !is_logo_file(&logo.file) || !path.is_file() {
                return Err(missing());
            }
            Watermark::logo(config.clone(), decode_image(&path)?.image)
        }
        WatermarkKind::Text => {
            let font = config.font.as_deref().map(system_font).transpose()?;
            Watermark::text(config.clone(), font)?
        }
    }))
}

/// Whether this is a name that [`add_logo`] gives. Others could lead out of the folder.
pub(crate) fn is_logo_file(name: &str) -> bool {
    name.split_once('.').is_some_and(|(hash, extension)| {
        hash.len() == 32
            && hash.chars().all(|c| c.is_ascii_hexdigit())
            && LOGO_FORMATS.contains(&extension)
    })
}

/// All logos, for a backup.
pub(crate) fn stored_logos(folder: &Path) -> std::io::Result<Vec<PathBuf>> {
    let entries = match std::fs::read_dir(folder) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries?,
    };
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry?;
        if entry.file_name().to_str().is_some_and(is_logo_file) {
            paths.push(entry.path());
        }
    }
    paths.sort();
    Ok(paths)
}

/// Add the logos of a backup that are not on this computer.
pub(crate) fn restore_logos(folder: &Path, logos: &Files, report: &mut RestoredAddOns) {
    for (name, content) in logos {
        let is_intact = is_logo_file(name) && name.starts_with(&logo_hash(content));
        let path = folder.join(name);
        if is_intact && path.exists() {
            continue;
        }
        let written = match is_intact {
            true => write_whole(&path, content),
            false => Err(ErrorKind::InvalidData.into()),
        };
        match written {
            Ok(()) => report.added += 1,
            Err(e) => {
                warn!(name, error = %e, "Failed to restore a logo");
                report.failed.push(AddOnFailure::Raw(name.clone()));
            }
        }
    }
}

fn logo_hash(content: &[u8]) -> String {
    blake3::hash(content).to_hex()[..32].to_string()
}

/// A small picture with its watermark.
#[derive(Debug)]
pub struct WatermarkPreview {
    pub picture: RgbaImage,
    /// Whether the font does not have some characters of the text.
    pub has_unknown_characters: bool,
    /// The offset that the watermark has in the picture, without leaving it.
    pub offset: Option<[f32; 2]>,
}

/// Show a watermark on a small version of a photo, or on a gray picture without one. An empty
/// watermark, or one without its logo yet, shows only the picture.
pub fn preview_watermark(
    folder: Option<&Path>,
    config: &WatermarkConfig,
    photo: Option<RgbaImage>,
) -> Result<WatermarkPreview, ServiceError> {
    let watermark = match load(folder, config) {
        Err(ServiceError::LogoNotChosen) => None,
        watermark => watermark?,
    };
    let photo = LinearImage::from(photo.unwrap_or_else(sample));
    // Small text would be larger than in the file if the picture had as few pixels as a thumbnail.
    let (width, height) = photo.dimensions();
    let scale = PREVIEW_SIZE as f32 / width.max(height).max(1) as f32;
    let scaled = |length: u32| ((length as f32 * scale).round() as u32).max(1);
    let mut picture = resize_to(&photo, scaled(width), scaled(height));
    let offset = watermark.as_ref().and_then(|it| it.apply(&mut picture));
    Ok(WatermarkPreview {
        picture: picture.to_rgba8(),
        has_unknown_characters: watermark.is_some_and(|it| it.has_unknown_characters()),
        offset,
    })
}

/// From dark to light, to see that a watermark is readable on both.
fn sample() -> RgbaImage {
    RgbaImage::from_fn(384, 256, |x, y| {
        let gray = 40 + (x * 110 / 384 + y * 60 / 256) as u8;
        image::Rgba([gray, gray, gray, 255])
    })
}

/// The fonts of the system. Finding them takes a moment, so this happens only once.
static FONTS: LazyLock<Mutex<(Collection, SourceCache)>> = LazyLock::new(|| {
    let collection = Collection::new(CollectionOptions {
        shared: false,
        system_fonts: true,
    });
    Mutex::new((collection, SourceCache::default()))
});

/// Names of the font families of the system that can be used, in alphabetical order. Slow for the
/// first time.
pub fn font_families() -> Vec<String> {
    let mut fonts = FONTS.lock().unwrap_or_else(PoisonError::into_inner);
    let (collection, sources) = &mut *fonts;
    // Each family once, although many have names in several languages.
    let ids: Vec<_> = collection.family_ids().collect();
    let names = ids.into_iter().filter_map(|id| {
        let name = collection.family_name(id)?;
        // Names with a dot in front are for the system itself on macOS.
        (!name.starts_with('.')).then(|| name.to_string())
    });
    let mut names: Vec<_> = names.collect();
    // Some systems also have fonts in old formats, or with pictures such as emojis.
    names.retain(|name| find_font(collection, sources, name).is_some());
    names.sort_by_cached_key(|name| name.to_lowercase());
    names.dedup();
    names
}

/// The regular style of a font family.
fn system_font(family: &str) -> Result<FontFile, ServiceError> {
    let mut fonts = FONTS.lock().unwrap_or_else(PoisonError::into_inner);
    let (collection, sources) = &mut *fonts;
    let font = find_font(collection, sources, family);
    let font = font.ok_or_else(|| ServiceError::FontMissing(family.to_string()))?;
    // Some variable fonts are thin otherwise.
    let axes = font.synthesis.variation_settings().iter();
    Ok(FontFile {
        content: font.blob.data().to_vec(),
        index: font.index,
        axes: axes
            .map(|(axis, value)| (axis.to_be_bytes(), *value))
            .collect(),
    })
}

fn find_font(
    collection: &mut Collection,
    sources: &mut SourceCache,
    family: &str,
) -> Option<QueryFont> {
    let mut query = collection.query(sources);
    query.set_families([QueryFamily::Named(family)]);
    let mut found = None;
    query.matches_with(|font| {
        if has_outlines(font.blob.data(), font.index) {
            found = Some(font.clone());
        }
        QueryStatus::Stop
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn logo_config(logo: WatermarkLogo) -> WatermarkConfig {
        WatermarkConfig {
            kind: WatermarkKind::Logo,
            logo: Some(logo),
            opacity: 1.0,
            ..WatermarkConfig::default()
        }
    }

    #[test]
    fn test_logo_stays_when_the_file_of_the_user_is_gone() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("logos");
        let file = dir.path().join("Studio Größe.PNG");
        let red = image::Rgba([255, 0, 0, 255]);
        RgbaImage::from_pixel(60, 30, red).save(&file).unwrap();
        let logo = add_logo(&folder, &file).unwrap();
        assert_eq!(logo.name, "Studio Größe.PNG");
        assert!(is_logo_file(&logo.file), "{}", logo.file);
        // The same picture is kept once.
        assert_eq!(add_logo(&folder, &file).unwrap(), logo);
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);

        std::fs::remove_file(&file).unwrap();
        let config = logo_config(logo);
        let preview = preview_watermark(Some(&folder), &config, None).unwrap();
        let reds = preview.picture.pixels().filter(|pixel| **pixel == red);
        // 15% of the width.
        let expected = 768.0 * 0.15 * 768.0 * 0.15 / 2.0;
        assert!((reds.count() as f32 / expected - 1.0).abs() < 0.05);
    }

    #[test]
    fn test_missing_parts_are_errors() {
        let dir = tempfile::tempdir().unwrap();
        let secret = dir.path().join("secret.png");
        RgbaImage::new(2, 2).save(&secret).unwrap();
        let folder = dir.path().join("logos");
        std::fs::create_dir(&folder).unwrap();
        for file in ["00112233445566778899aabbccddeeff.png", "../secret.png"] {
            let config = logo_config(WatermarkLogo {
                file: file.into(),
                name: "Studio.png".into(),
            });
            for folder in [Some(folder.as_path()), None] {
                let result = preview_watermark(folder, &config, None);
                assert!(
                    matches!(&result, Err(ServiceError::LogoMissing(name)) if name == "Studio.png")
                );
            }
        }
        let config = WatermarkConfig {
            kind: WatermarkKind::Logo,
            ..WatermarkConfig::default()
        };
        assert!(matches!(
            load(None, &config),
            Err(ServiceError::LogoNotChosen)
        ));
        assert!(preview_watermark(None, &config, None).is_ok());
        let config = WatermarkConfig {
            text: "Hi".into(),
            font: Some("A font that nobody has".into()),
            ..WatermarkConfig::default()
        };
        let result = preview_watermark(None, &config, None);
        assert!(matches!(result, Err(ServiceError::FontMissing(_))));
    }

    #[test]
    fn test_only_pictures_are_logos() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("logos");
        let text = dir.path().join("logo.svg");
        std::fs::write(&text, "<svg/>").unwrap();
        let result = add_logo(&folder, &text);
        assert!(matches!(result, Err(ServiceError::LogoFormat(name)) if name == "logo.svg"));
        let damaged = dir.path().join("logo.png");
        std::fs::write(&damaged, "nothing").unwrap();
        assert!(add_logo(&folder, &damaged).is_err());
        let invisible = dir.path().join("empty.png");
        RgbaImage::new(2, 2).save(&invisible).unwrap();
        let result = add_logo(&folder, &invisible);
        assert!(matches!(result, Err(ServiceError::LogoInvisible(_))));
        assert!(!folder.exists());
    }

    #[test]
    fn test_fonts_of_the_system() {
        // Some computers that run tests have none. All that are offered must work.
        for family in font_families() {
            let config = WatermarkConfig {
                text: "Hi".into(),
                font: Some(family.clone()),
                ..WatermarkConfig::default()
            };
            assert!(load(None, &config).is_ok(), "{family}");
        }
    }

    #[test]
    fn test_fonts_without_outlines_are_not_offered() {
        const FONT: &[u8] = include_bytes!("../../../../assets/fonts/Roboto-Regular.ttf");
        let outlines = FONT.windows(4).position(|name| name == b"glyf").unwrap();
        let mut without = FONT.to_vec();
        without[outlines..outlines + 4].copy_from_slice(b"xxxx");
        for (font, is_usable) in [(FONT.to_vec(), true), (without, false)] {
            let mut collection = Collection::new(CollectionOptions {
                shared: false,
                system_fonts: false,
            });
            collection.register_fonts(font.into(), None);
            let found = find_font(&mut collection, &mut SourceCache::default(), "Roboto");
            assert_eq!(found.is_some(), is_usable);
        }
    }

    #[test]
    fn test_preview_keeps_proportions_and_tells_about_missing_characters() {
        let config = WatermarkConfig {
            text: "東京".into(),
            ..WatermarkConfig::default()
        };
        let photo = RgbaImage::from_pixel(200, 400, image::Rgba([0, 0, 0, 255]));
        let preview = preview_watermark(None, &config, Some(photo)).unwrap();
        assert_eq!(preview.picture.dimensions(), (384, 768));
        assert!(preview.has_unknown_characters);
    }
}
