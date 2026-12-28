//! Reads the lens database of the Lensfun project, which is measured by volunteers.
//!
//! Only its data is used, not its library (ADR-021). See `assets/lensfun/README.md`.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::sync::{OnceLock, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use lumenark_core::{Fringes, LensCorrection, LensProfile};
use roxmltree::{Document, Node, ParsingOptions};
use tracing::error;

use super::name::{LensName, words};
use super::{PANORAMA_LENS, Shot, Warp};
use crate::error::ImageError;

static COMPRESSED: &[u8] = include_bytes!("../../../../assets/lensfun/lensfun.xml.gz");

/// How much larger a sensor may be than the one that a lens was measured with. Nothing is
/// known about the area outside.
const SENSOR_TOLERANCE: f32 = 1.05;

/// Largest XML DOM accepted from a user file. The bundled database has about 73,000 nodes.
pub const MAX_IMPORT_NODES: u32 = 250_000;

/// Known lenses and cameras. Imported profiles are kept separate from the bundled data.
#[derive(Default)]
pub struct LensDatabase {
    /// When it was changed last.
    pub date: String,
    lenses: Vec<Lens>,
    cameras: Vec<Camera>,
    /// Which other mounts fit with an adapter.
    adapters: HashMap<String, Vec<String>>,
    /// User-imported databases, never part of the bundled vectors above.
    imported: Vec<LensDatabase>,
}

/// The result of publishing one imported XML file.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct LensImportReport {
    /// Number of lens entries, including separate sensor measurements.
    pub added: usize,
    /// Original and resolved display names for conflicts.
    pub renamed: Vec<(String, String)>,
}

struct Camera {
    maker: String,
    models: Vec<String>,
    mount: String,
    crop_factor: f32,
    imported: bool,
}

/// A lens, measured with one sensor size.
pub struct Lens {
    /// Manufacturer and name.
    pub name: String,
    /// For the comparison with what a camera stored.
    names: Vec<LensName>,
    mounts: Vec<String>,
    crop_factor: f32,
    /// Longer side divided by the shorter one.
    aspect_ratio: f32,
    /// These are in the units of [`LensProfile`], for the sensor it was measured with.
    distortion: Vec<Measured<4>>,
    fringes: Vec<Measured<6>>,
    vignetting: Vec<Shading>,
    /// Whether this entry came from a user file rather than the bundled database.
    imported: bool,
}

impl Lens {
    /// Whether this lens came from an imported XML file.
    pub fn is_imported(&self) -> bool {
        self.imported
    }

    /// Whether two entries are exact duplicates rather than conflicting measurements.
    fn same_measurement(&self, other: &Self) -> bool {
        self.names == other.names
            && self.mounts == other.mounts
            && self.crop_factor == other.crop_factor
            && self.aspect_ratio == other.aspect_ratio
            && self.distortion == other.distortion
            && self.fringes == other.fringes
            && self.vignetting == other.vignetting
    }
}

/// Values at a focal length.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Measured<const N: usize> {
    focal: f32,
    values: [f32; N],
}

/// Darkening at a focal length and an aperture.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Shading {
    focal: f32,
    aperture: f32,
    distance: f32,
    values: [f32; 3],
}

impl LensDatabase {
    fn global() -> &'static RwLock<Self> {
        static DATABASE: OnceLock<RwLock<LensDatabase>> = OnceLock::new();
        DATABASE.get_or_init(|| {
            let mut xml = String::new();
            let result = flate2::read::GzDecoder::new(COMPRESSED)
                .read_to_string(&mut xml)
                .map_err(ImageError::from)
                .and_then(|_| Self::parse(&xml));
            let database = result.unwrap_or_else(|e| {
                error!(error = %e, "Lens database is not readable");
                Self::default()
            });
            RwLock::new(database)
        })
    }

    /// Read the bundled database and the profiles imported into this process.
    /// The first call takes a moment.
    pub fn shared() -> RwLockReadGuard<'static, Self> {
        Self::global()
            .read()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Publish imported profiles. Bundled vectors are never changed by this guard's users.
    pub fn shared_mut() -> RwLockWriteGuard<'static, Self> {
        Self::global()
            .write()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn parse(xml: &str) -> Result<Self, ImageError> {
        Self::parse_with_validation(xml, false)
    }

    /// Parse and validate a user-supplied Lensfun XML document.
    pub fn parse_import(xml: &str) -> Result<Self, ImageError> {
        Self::parse_with_validation(xml, true)
    }

    fn parse_with_validation(xml: &str, strict: bool) -> Result<Self, ImageError> {
        let options = ParsingOptions {
            nodes_limit: if strict { MAX_IMPORT_NODES } else { u32::MAX },
            ..ParsingOptions::default()
        };
        let document = Document::parse_with_options(xml, options)
            .map_err(|e| ImageError::LensDatabase(e.to_string()))?;
        let root = document.root_element();
        if strict && root.tag_name().name() != "lensdatabase" {
            return Err(invalid(root, "expected a <lensdatabase> root"));
        }
        let mut result = Self {
            date: root.attribute("date").unwrap_or_default().to_string(),
            ..Self::default()
        };
        for node in root.children().filter(Node::is_element) {
            match node.tag_name().name() {
                "lens" => {
                    if strict {
                        validate_lens(node)?;
                    }
                    match Lens::read(node) {
                        Some(lens) => {
                            if strict {
                                validate_parsed_lens(node, &lens)?;
                            }
                            result.lenses.push(lens);
                        }
                        None if strict
                            && node
                                .children()
                                .any(|child| child.has_tag_name("calibration")) =>
                        {
                            return Err(invalid(node, "the lens has no usable calibration"));
                        }
                        None => {}
                    }
                }
                "camera" => {
                    if strict {
                        validate_camera(node)?;
                    }
                    match Camera::read(node) {
                        Some(camera) => result.cameras.push(camera),
                        None if strict => return Err(invalid(node, "invalid camera entry")),
                        None => {}
                    }
                }
                "mount" => {
                    if strict {
                        validate_mount(node)?;
                    }
                    if let Some(name) = texts(node, "name").next() {
                        let others = texts(node, "compat").map(String::from).collect();
                        result.adapters.insert(name.to_string(), others);
                    }
                }
                _ => {}
            }
        }
        if strict && result.lenses.is_empty() {
            return Err(invalid(root, "the file contains no usable lens profiles"));
        }
        result.lenses.sort_by(|a, b| a.name.cmp(&b.name));
        if strict {
            let mut measurements: HashMap<(&str, u32), &Lens> = HashMap::new();
            for lens in &result.lenses {
                let key = (lens.name.as_str(), lens.crop_factor.to_bits());
                if let Some(other) = measurements.get(&key) {
                    if !other.same_measurement(lens) {
                        return Err(invalid(
                            root,
                            format!("conflicting measurements for {}", lens.name),
                        ));
                    }
                } else {
                    measurements.insert(key, lens);
                }
            }
            for lens in &mut result.lenses {
                lens.imported = true;
            }
            for camera in &mut result.cameras {
                camera.imported = true;
            }
        }
        Ok(result)
    }

    fn all_lenses(&self) -> impl Iterator<Item = &Lens> {
        self.lenses.iter().chain(
            self.imported
                .iter()
                .flat_map(|database| database.lenses.iter()),
        )
    }

    fn all_cameras(&self) -> impl Iterator<Item = &Camera> {
        self.cameras.iter().chain(
            self.imported
                .iter()
                .flat_map(|database| database.cameras.iter()),
        )
    }

    fn adapter_compat(&self, mount: &str) -> Option<Vec<&str>> {
        let mut result: Option<Vec<&str>> = None;
        for database in std::iter::once(self).chain(self.imported.iter()) {
            if let Some(others) = database.adapters.get(mount) {
                result
                    .get_or_insert_with(Vec::new)
                    .extend(others.iter().map(String::as_str));
            }
        }
        result
    }

    /// Replace only user-imported profiles, resolving names in deterministic input order.
    pub fn replace_imports(&mut self, imports: Vec<Self>) -> LensImportReport {
        self.imported.clear();
        let mut report = LensImportReport::default();
        for import in imports {
            let next = self.add_import(import);
            report.added += next.added;
            report.renamed.extend(next.renamed);
        }
        report
    }

    /// Publish one validated import without replacing bundled or earlier imported profiles.
    pub fn add_import(&mut self, mut import: Self) -> LensImportReport {
        let mut used: HashSet<String> = self.all_lenses().map(|lens| lens.name.clone()).collect();
        let mut groups: HashMap<String, String> = HashMap::new();
        let mut renamed = Vec::new();
        for lens in &mut import.lenses {
            let original = lens.name.clone();
            let resolved = if let Some(name) = groups.get(&original) {
                name.clone()
            } else {
                let mut candidate = original.clone();
                let mut suffix = 2;
                while used.contains(&candidate) {
                    candidate = format!("{original} {suffix}");
                    suffix += 1;
                }
                used.insert(candidate.clone());
                groups.insert(original.clone(), candidate.clone());
                if candidate != original {
                    renamed.push((original.clone(), candidate.clone()));
                }
                candidate
            };
            lens.name = resolved;
        }
        let added = import.lenses.len();
        self.imported.push(import);
        LensImportReport { added, renamed }
    }

    /// A camera, or `Err` when matching records disagree about mount or sensor size.
    fn camera(&self, shot: &Shot) -> Result<Option<&Camera>, ()> {
        let Some(model) = shot.camera.as_ref().map(|model| model.to_lowercase()) else {
            return Ok(None);
        };
        let maker = words(shot.camera_maker.as_deref().unwrap_or_default());
        let mut matches = self.all_cameras().filter(|camera| {
            camera.models.contains(&model) && !words(&camera.maker).is_disjoint(&maker)
        });
        let Some(first) = matches.next() else {
            return Ok(None);
        };
        if matches
            .any(|camera| camera.mount != first.mount || camera.crop_factor != first.crop_factor)
        {
            Err(())
        } else {
            Ok(Some(first))
        }
    }

    /// How much smaller the sensor is than 36 x 24 mm.
    pub(crate) fn crop_factor(&self, shot: &Shot) -> Option<f32> {
        let camera = self
            .camera(shot)
            .ok()
            .flatten()
            .map(|camera| camera.crop_factor);
        camera.or(shot.crop_factor)
    }

    /// The lens that a photo was taken with. `None` if it is not known for sure.
    pub fn find(&self, shot: &Shot) -> Option<&Lens> {
        if shot.lens.as_deref() == Some(PANORAMA_LENS) {
            return None;
        }
        let camera = match self.camera(shot) {
            Ok(camera) => camera,
            Err(()) => return None,
        };
        // The fixed-lens shortcut is only unambiguous for the bundled camera and lens data.
        if let Some(camera) = camera.filter(|camera| camera.has_fixed_lens() && !camera.imported) {
            let mut lenses = self
                .usable(shot)
                .filter(|lens| !lens.imported && lens.fits(&camera.mount));
            let first = lenses.next()?;
            // Other entries are for converters in front of the lens.
            let is_plain = |lens: &&Lens| lens.name.to_lowercase().contains("standard");
            return match lenses.next() {
                None => Some(first),
                Some(second) => [first, second].into_iter().chain(lenses).find(is_plain),
            };
        }

        let maker = shot.camera_maker.as_deref().unwrap_or_default();
        let wanted = LensName::new(shot.lens.as_deref()?, maker);
        let native = |lens: &Lens| camera.is_some_and(|camera| lens.fits(&camera.mount));
        let adapted = |lens: &Lens| {
            let Some(camera) = camera else {
                // Without a known camera, any mount is possible.
                return true;
            };
            // A known camera without adapter data does not fit every other mount.
            self.adapter_compat(&camera.mount)
                .is_some_and(|others| others.iter().any(|mount| lens.fits(mount)))
        };
        if wanted.is_only_numbers() {
            // Lenses of all manufacturers can have the same numbers.
            return self.best(shot, &wanted, |lens| native(lens) || adapted(lens));
        }
        self.best(shot, &wanted, native)
            .or_else(|| self.best(shot, &wanted, adapted))
    }

    /// The most similar lens, unless two are equally similar.
    fn best(&self, shot: &Shot, wanted: &LensName, fits: impl Fn(&Lens) -> bool) -> Option<&Lens> {
        let mut found: Vec<(f32, &Lens)> = self
            .usable(shot)
            .filter(|lens| fits(lens))
            .filter_map(|lens| Some((lens.score(wanted)?, lens)))
            .collect();
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        let (score, best) = *found.first()?;
        let rival = found.iter().find(|(_, lens)| lens.name != best.name);
        if rival.is_some_and(|(other, _)| *other == score) {
            return None;
        }
        self.named(&best.name, shot)
    }

    /// The lens with this name, measured with the most suitable sensor size.
    pub fn named(&self, name: &str, shot: &Shot) -> Option<&Lens> {
        // Complete measurements first. Of those, the one with the most similar sensor.
        self.usable(shot)
            .filter(|lens| lens.name == name)
            .max_by(|a, b| {
                let kinds = a.measured_kinds().cmp(&b.measured_kinds());
                kinds.then(a.crop_factor.total_cmp(&b.crop_factor))
            })
    }

    /// Lenses whose names contain all words of `query`, without duplicates. The ones that
    /// fit on the camera come first.
    pub fn search(&self, query: &str, shot: &Shot) -> Vec<&Lens> {
        let query = query.to_lowercase();
        let parts: Vec<&str> = query.split_whitespace().collect();
        let mut found: Vec<&Lens> = self
            .usable(shot)
            .filter(|lens| {
                let name = lens.name.to_lowercase();
                parts.iter().all(|part| name.contains(part))
            })
            .collect();
        if let Ok(Some(camera)) = self.camera(shot) {
            found.sort_by_key(|lens| !lens.fits(&camera.mount));
        }
        let mut seen = HashSet::new();
        found.retain(|lens| seen.insert(lens.name.as_str()));
        found
    }

    /// Lenses that were measured with a sensor that is large enough.
    fn usable(&self, shot: &Shot) -> impl Iterator<Item = &Lens> {
        let crop_factor = self.crop_factor(shot).unwrap_or(f32::MAX);
        self.all_lenses()
            .filter(move |lens| lens.crop_factor <= crop_factor * SENSOR_TOLERANCE)
    }

    /// What to correct in a photo that was taken with `lens`.
    ///
    /// Without a focal length, the shortest one is used. Without an aperture, the
    /// brightness is not corrected.
    pub fn profile(&self, lens: &Lens, shot: &Shot) -> LensProfile {
        let focal_length = shot
            .focal_length
            .unwrap_or_else(|| lens.shortest_focal_length());
        // How much of the measured picture this sensor sees.
        let part = lens.crop_factor / self.crop_factor(shot).unwrap_or(lens.crop_factor);
        let scaled = |values: &mut [f32], step: i32, first: i32| {
            for (exponent, value) in (0..).zip(values) {
                *value *= part.powi(first + exponent * step);
            }
        };

        let distortion = interpolate(&lens.distortion, focal_length).map(|mut values| {
            scaled(&mut values, 1, 1);
            values
        });
        let fringes = interpolate(&lens.fringes, focal_length).map(|values| {
            let [mut red, mut blue] = [
                [values[0], values[1], values[2]],
                [values[3], values[4], values[5]],
            ];
            scaled(&mut red, 1, 0);
            scaled(&mut blue, 1, 0);
            Fringes { red, blue }
        });
        let vignetting = shot
            .aperture
            .and_then(|aperture| lens.shading(focal_length, aperture))
            .map(|mut values| {
                scaled(&mut values, 2, 2);
                values
            });
        LensProfile {
            lens: lens.name.clone(),
            is_embedded: false,
            focal_length,
            aperture: shot.aperture,
            distortion,
            fringes,
            vignetting,
        }
    }

    /// Calculate a profile only when its default correction is safe for this photo. Later
    /// slider changes are validated again for the actual settings and sampling domain.
    pub fn profile_checked(&self, lens: &Lens, shot: &Shot, size: [u32; 2]) -> Option<LensProfile> {
        let profile = self.profile(lens, shot);
        if !finite_profile(&profile) {
            return None;
        }
        let correction = LensCorrection {
            profile: Some(profile.clone()),
            ..LensCorrection::default()
        };
        Warp::new(&correction, size).ok()??;
        Some(profile)
    }
}

fn finite_values(values: &[f32]) -> bool {
    values.iter().all(|value| value.is_finite())
}

fn finite_profile(profile: &LensProfile) -> bool {
    profile.focal_length.is_finite()
        && profile.focal_length > 0.0
        && profile
            .aperture
            .is_none_or(|value| value.is_finite() && value > 0.0)
        && profile
            .distortion
            .is_none_or(|values| finite_values(&values))
        && profile
            .fringes
            .is_none_or(|fringes| finite_values(&fringes.red) && finite_values(&fringes.blue))
        && profile
            .vignetting
            .is_none_or(|values| finite_values(&values))
}

fn invalid(node: Node<'_, '_>, message: impl Into<String>) -> ImageError {
    ImageError::LensDatabase(format!(
        "{} (XML byte {})",
        message.into(),
        node.range().start
    ))
}

fn validate_texts(node: Node<'_, '_>, tag: &'static str) -> Result<(), ImageError> {
    let values: Vec<&str> = texts(node, tag).collect();
    if values.is_empty() || values.iter().any(|text| text.is_empty()) {
        return Err(invalid(node, format!("missing or empty <{tag}>")));
    }
    Ok(())
}

fn required_text<'a>(node: Node<'a, '_>, tag: &'static str) -> Result<&'a str, ImageError> {
    texts(node, tag)
        .next()
        .ok_or_else(|| invalid(node, format!("missing <{tag}>")))
}

fn finite_text(node: Node<'_, '_>, text: &str, name: &str) -> Result<f32, ImageError> {
    let value = text
        .parse::<f32>()
        .map_err(|_| invalid(node, format!("invalid {name}")))?;
    if !value.is_finite() {
        return Err(invalid(node, format!("non-finite {name}")));
    }
    Ok(value)
}

fn positive_text(node: Node<'_, '_>, tag: &'static str) -> Result<f32, ImageError> {
    let value = finite_text(node, required_text(node, tag)?, tag)?;
    if value <= 0.0 {
        return Err(invalid(node, format!("{tag} must be positive")));
    }
    Ok(value)
}

fn number(node: Node<'_, '_>, name: &str) -> Result<Option<f32>, ImageError> {
    node.attribute(name)
        .map(|text| finite_text(node, text, name))
        .transpose()
}

fn required_positive_number(node: Node<'_, '_>, name: &str) -> Result<f32, ImageError> {
    let value = number(node, name)?.ok_or_else(|| invalid(node, format!("missing {name}")))?;
    if value <= 0.0 {
        return Err(invalid(node, format!("{name} must be positive")));
    }
    Ok(value)
}

fn validate_lens(node: Node<'_, '_>) -> Result<(), ImageError> {
    for tag in ["maker", "model", "mount"] {
        validate_texts(node, tag)?;
    }
    let _ = positive_text(node, "cropfactor")?;
    if let Some(text) = texts(node, "aspect-ratio").next() {
        let (long, short) = text
            .split_once(':')
            .ok_or_else(|| invalid(node, "aspect-ratio must be long:short"))?;
        let long = finite_text(node, long.trim(), "aspect-ratio")?;
        let short = finite_text(node, short.trim(), "aspect-ratio")?;
        if long <= 0.0 || short <= 0.0 {
            return Err(invalid(node, "aspect-ratio must be positive"));
        }
    }
    let calibrations: Vec<Node<'_, '_>> = node
        .children()
        .filter(|child| child.has_tag_name("calibration"))
        .collect();
    if calibrations.len() > 1 {
        return Err(invalid(node, "a lens has multiple <calibration> blocks"));
    }
    for entry in calibrations
        .iter()
        .flat_map(|calibration| calibration.children())
        .filter(Node::is_element)
    {
        validate_calibration(entry)?;
    }
    Ok(())
}

fn finite_measured<const N: usize>(measured: &[Measured<N>]) -> bool {
    measured.iter().all(|entry| {
        entry.focal.is_finite()
            && entry.focal > 0.0
            && entry.values.iter().all(|value| value.is_finite())
    })
}

/// Conversion can overflow even when every XML attribute itself is finite.
fn validate_parsed_lens(node: Node<'_, '_>, lens: &Lens) -> Result<(), ImageError> {
    let valid = lens.crop_factor.is_finite()
        && lens.crop_factor > 0.0
        && lens.aspect_ratio.is_finite()
        && lens.aspect_ratio > 0.0
        && finite_measured(&lens.distortion)
        && finite_measured(&lens.fringes)
        && lens.vignetting.iter().all(|entry| {
            entry.focal.is_finite()
                && entry.focal > 0.0
                && entry.aperture.is_finite()
                && entry.aperture > 0.0
                && entry.distance.is_finite()
                && entry.distance > 0.0
                && entry.values.iter().all(|value| value.is_finite())
        });
    if valid {
        Ok(())
    } else {
        Err(invalid(
            node,
            "calibration values exceed the supported numeric range",
        ))
    }
}

fn validate_camera(node: Node<'_, '_>) -> Result<(), ImageError> {
    for tag in ["maker", "model", "mount"] {
        validate_texts(node, tag)?;
    }
    let _ = positive_text(node, "cropfactor")?;
    Ok(())
}

fn validate_mount(node: Node<'_, '_>) -> Result<(), ImageError> {
    validate_texts(node, "name")?;
    if texts(node, "compat").any(|text| text.is_empty()) {
        return Err(invalid(node, "empty <compat>"));
    }
    Ok(())
}

fn validate_calibration(node: Node<'_, '_>) -> Result<(), ImageError> {
    let _ = required_positive_number(node, "focal")?;
    match (node.tag_name().name(), node.attribute("model")) {
        ("distortion", Some(model @ ("ptlens" | "poly3" | "poly5"))) => {
            for name in ["a", "b", "c", "k1", "k2"] {
                let _ = number(node, name)?;
            }
            let value = |name| number(node, name).map(|value| value.unwrap_or(0.0));
            let constant = match model {
                "ptlens" => 1.0 - value("a")? - value("b")? - value("c")?,
                "poly3" => 1.0 - value("k1")?,
                _ => 1.0,
            };
            if !constant.is_finite() || constant <= 0.0 {
                return Err(invalid(node, "distortion has an invalid scale"));
            }
        }
        ("tca", Some("linear" | "poly3")) => {
            for name in ["kr", "kb", "vr", "vb", "cr", "cb", "br", "bb"] {
                let _ = number(node, name)?;
            }
        }
        ("vignetting", Some("pa")) => {
            let _ = required_positive_number(node, "aperture")?;
            if let Some(distance) = number(node, "distance")?
                && distance <= 0.0
            {
                return Err(invalid(node, "distance must be positive"));
            }
            for name in ["k1", "k2", "k3"] {
                let _ = number(node, name)?;
            }
        }
        _ => return Err(invalid(node, "unsupported calibration model")),
    }
    Ok(())
}

impl Camera {
    fn read(node: Node<'_, '_>) -> Option<Self> {
        Some(Self {
            maker: texts(node, "maker").next()?.to_string(),
            models: texts(node, "model").map(str::to_lowercase).collect(),
            mount: texts(node, "mount").next()?.to_string(),
            crop_factor: texts(node, "cropfactor").next()?.parse().ok()?,
            imported: false,
        })
    }

    /// The database has a mount for each of these cameras, written in lower case.
    fn has_fixed_lens(&self) -> bool {
        self.mount.starts_with(|c: char| c.is_lowercase())
    }
}

impl Lens {
    fn read(node: Node<'_, '_>) -> Option<Self> {
        let maker = texts(node, "maker").next()?;
        let models: Vec<&str> = texts(node, "model").collect();
        let model = models.first()?;
        let ratio = texts(node, "aspect-ratio").next().and_then(|text| {
            let (long, short) = text.split_once(':')?;
            Some(long.trim().parse::<f32>().ok()? / short.trim().parse::<f32>().ok()?)
        });
        let name = if model.to_lowercase().starts_with(&maker.to_lowercase()) {
            (*model).to_string()
        } else {
            format!("{maker} {model}")
        };
        let mut lens = Self {
            name,
            names: models
                .iter()
                .map(|name| LensName::new(name, maker))
                .collect(),
            mounts: texts(node, "mount").map(String::from).collect(),
            crop_factor: texts(node, "cropfactor").next()?.parse().ok()?,
            aspect_ratio: ratio.unwrap_or(1.5),
            distortion: Vec::new(),
            fringes: Vec::new(),
            vignetting: Vec::new(),
            imported: false,
        };
        let calibration = node.children().find(|n| n.has_tag_name("calibration"))?;
        for entry in calibration.children().filter(Node::is_element) {
            lens.add(entry);
        }
        lens.distortion.sort_by(|a, b| a.focal.total_cmp(&b.focal));
        lens.fringes.sort_by(|a, b| a.focal.total_cmp(&b.focal));
        (lens.measured_kinds() > 0).then_some(lens)
    }

    fn measured_kinds(&self) -> usize {
        [
            self.distortion.is_empty(),
            self.fringes.is_empty(),
            self.vignetting.is_empty(),
        ]
        .into_iter()
        .filter(|is_missing| !is_missing)
        .count()
    }

    /// Add a measurement. Unknown kinds are left out.
    ///
    /// The formulas are those of Hugin and Adobe. For distortion and fringes, they
    /// have half of the shorter side as unit.
    fn add(&mut self, node: Node<'_, '_>) {
        let value = |name| {
            node.attribute(name)
                .and_then(|text| text.parse::<f32>().ok())
        };
        let or_zero = |name| value(name).unwrap_or(0.0);
        let Some(focal) = value("focal") else { return };
        let unit = self.aspect_ratio.hypot(1.0);
        match (node.tag_name().name(), node.attribute("model")) {
            ("distortion", Some(model)) => {
                // Factors for r to r⁴, and the constant one.
                let ([a, b, c, d], constant) = match model {
                    "poly3" => ([0.0, or_zero("k1"), 0.0, 0.0], 1.0 - or_zero("k1")),
                    "poly5" => ([0.0, or_zero("k1"), 0.0, or_zero("k2")], 1.0),
                    "ptlens" => {
                        let [a, b, c] = ["a", "b", "c"].map(or_zero);
                        ([c, b, a, 0.0], 1.0 - a - b - c)
                    }
                    _ => return,
                };
                if constant <= 0.0 {
                    return;
                }
                // In other words, the size in the center does not change.
                let step = unit / constant;
                self.distortion.push(Measured {
                    focal,
                    values: [
                        a / constant * step,
                        b / constant * step.powi(2),
                        c / constant * step.powi(3),
                        d / constant * step.powi(4),
                    ],
                });
            }
            ("tca", Some(model @ ("linear" | "poly3"))) => {
                let names = if model == "linear" {
                    [["kr", "", ""], ["kb", "", ""]]
                } else {
                    [["vr", "cr", "br"], ["vb", "cb", "bb"]]
                };
                let [red, blue] = names.map(|[constant, linear, square]| {
                    [
                        value(constant).unwrap_or(1.0),
                        or_zero(linear) * unit,
                        or_zero(square) * unit.powi(2),
                    ]
                });
                self.fringes.push(Measured {
                    focal,
                    values: [red[0], red[1], red[2], blue[0], blue[1], blue[2]],
                });
            }
            ("vignetting", Some("pa")) => {
                if let Some(aperture) = value("aperture") {
                    self.vignetting.push(Shading {
                        focal,
                        aperture,
                        distance: value("distance").unwrap_or(f32::MAX),
                        values: ["k1", "k2", "k3"].map(or_zero),
                    });
                }
            }
            _ => {}
        }
    }

    fn fits(&self, mount: &str) -> bool {
        self.mounts.iter().any(|own| own == mount)
    }

    fn score(&self, wanted: &LensName) -> Option<f32> {
        let scores = self.names.iter().filter_map(|name| wanted.score(name));
        scores.max_by(f32::total_cmp)
    }

    fn shortest_focal_length(&self) -> f32 {
        let distortion = self.distortion.iter().map(|m| m.focal);
        let all = distortion
            .chain(self.fringes.iter().map(|m| m.focal))
            .chain(self.vignetting.iter().map(|m| m.focal));
        all.min_by(f32::total_cmp).unwrap_or(50.0)
    }

    /// Vignetting at a focal length and aperture. Focusing changes it only slightly, and
    /// few cameras store the distance, so the largest one counts.
    fn shading(&self, focal: f32, aperture: f32) -> Option<[f32; 3]> {
        let mut entries: Vec<&Shading> = self.vignetting.iter().collect();
        entries.sort_by(|a, b| {
            a.focal
                .total_cmp(&b.focal)
                .then(a.aperture.total_cmp(&b.aperture))
                .then(b.distance.total_cmp(&a.distance))
        });
        entries.dedup_by(|a, b| (a.focal, a.aperture) == (b.focal, b.aperture));
        let at_focal: Vec<Measured<3>> = entries
            .chunk_by(|a, b| a.focal == b.focal)
            .filter_map(|group| {
                // Evenly spaced in terms of the size of the opening.
                let mut openings: Vec<Measured<3>> = group
                    .iter()
                    .map(|entry| Measured {
                        focal: 1.0 / entry.aperture,
                        values: entry.values,
                    })
                    .collect();
                openings.reverse();
                Some(Measured {
                    focal: group.first()?.focal,
                    values: interpolate(&openings, 1.0 / aperture)?,
                })
            })
            .collect();
        interpolate(&at_focal, focal)
    }
}

/// The values at `focal` between the closest measurements, which must be sorted.
fn interpolate<const N: usize>(measured: &[Measured<N>], focal: f32) -> Option<[f32; N]> {
    let above = measured
        .iter()
        .position(|m| m.focal.partial_cmp(&focal) != Some(Ordering::Less));
    let above = above.unwrap_or(measured.len());
    let (below, above) = match (above.checked_sub(1), measured.get(above)) {
        (Some(below), Some(above)) => (&measured[below], above),
        (Some(below), None) => return Some(measured[below].values),
        (None, above) => return above.map(|above| above.values),
    };
    let weight = (focal - below.focal) / (above.focal - below.focal);
    Some(std::array::from_fn(|i| {
        below.values[i] + (above.values[i] - below.values[i]) * weight
    }))
}

fn texts<'a>(node: Node<'a, '_>, tag: &'static str) -> impl Iterator<Item = &'a str> {
    node.children()
        .filter(move |child| child.has_tag_name(tag))
        .filter_map(|child| child.text())
        .map(str::trim)
}

#[cfg(test)]
mod tests;
