//! Reads the lens database of the Lensfun project, which is measured by volunteers.
//!
//! Only its data is used, not its library (ADR-021). See `assets/lensfun/README.md`.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::io::Read;
use std::sync::OnceLock;

use lumenark_core::{Fringes, LensProfile};
use roxmltree::{Document, Node};
use tracing::error;

use super::Shot;
use super::name::{LensName, words};
use crate::error::ImageError;

static COMPRESSED: &[u8] = include_bytes!("../../../../assets/lensfun/lensfun.xml.gz");

/// How much larger a sensor may be than the one that a lens was measured with. Nothing is
/// known about the area outside.
const SENSOR_TOLERANCE: f32 = 1.05;

/// Known lenses and cameras.
#[derive(Default)]
pub struct LensDatabase {
    /// When it was changed last.
    pub date: String,
    lenses: Vec<Lens>,
    cameras: Vec<Camera>,
    /// Which other mounts fit with an adapter.
    adapters: HashMap<String, Vec<String>>,
}

struct Camera {
    maker: String,
    models: Vec<String>,
    mount: String,
    crop_factor: f32,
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
}

/// Values at a focal length.
#[derive(Debug, Clone, Copy)]
struct Measured<const N: usize> {
    focal: f32,
    values: [f32; N],
}

/// Darkening at a focal length and an aperture.
struct Shading {
    focal: f32,
    aperture: f32,
    distance: f32,
    values: [f32; 3],
}

impl LensDatabase {
    /// The database that comes with the app. The first call takes a moment.
    pub fn shared() -> &'static Self {
        static DATABASE: OnceLock<LensDatabase> = OnceLock::new();
        DATABASE.get_or_init(|| {
            let mut xml = String::new();
            let result = flate2::read::GzDecoder::new(COMPRESSED)
                .read_to_string(&mut xml)
                .map_err(ImageError::from)
                .and_then(|_| Self::parse(&xml));
            result.unwrap_or_else(|e| {
                error!(error = %e, "Lens database is not readable");
                Self::default()
            })
        })
    }

    fn parse(xml: &str) -> Result<Self, ImageError> {
        let document = Document::parse(xml).map_err(|e| ImageError::LensDatabase(e.to_string()))?;
        let root = document.root_element();
        let mut result = Self {
            date: root.attribute("date").unwrap_or_default().to_string(),
            ..Self::default()
        };
        for node in root.children() {
            match node.tag_name().name() {
                "lens" => result.lenses.extend(Lens::read(node)),
                "camera" => result.cameras.extend(Camera::read(node)),
                "mount" => {
                    if let Some(name) = texts(node, "name").next() {
                        let others = texts(node, "compat").map(String::from).collect();
                        result.adapters.insert(name.to_string(), others);
                    }
                }
                _ => {}
            }
        }
        result.lenses.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(result)
    }

    fn camera(&self, shot: &Shot) -> Option<&Camera> {
        let model = shot.camera.as_ref()?.to_lowercase();
        let maker = words(shot.camera_maker.as_deref().unwrap_or_default());
        self.cameras.iter().find(|camera| {
            camera.models.contains(&model) && !words(&camera.maker).is_disjoint(&maker)
        })
    }

    /// How much smaller the sensor is than 36 x 24 mm.
    fn crop_factor(&self, shot: &Shot) -> Option<f32> {
        let camera = self.camera(shot).map(|camera| camera.crop_factor);
        camera.or(shot.crop_factor)
    }

    /// The lens that a photo was taken with. `None` if it is not known for sure.
    pub fn find(&self, shot: &Shot) -> Option<&Lens> {
        let camera = self.camera(shot);
        if let Some(camera) = camera.filter(|camera| camera.has_fixed_lens()) {
            let mut lenses = self.usable(shot).filter(|lens| lens.fits(&camera.mount));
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
            let others = camera.and_then(|camera| self.adapters.get(&camera.mount));
            // Without a known camera, any mount is possible.
            others.is_none_or(|others| others.iter().any(|mount| lens.fits(mount)))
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
        found.dedup_by(|a, b| a.name == b.name);
        if let Some(camera) = self.camera(shot) {
            found.sort_by_key(|lens| !lens.fits(&camera.mount));
        }
        found
    }

    /// Lenses that were measured with a sensor that is large enough.
    fn usable(&self, shot: &Shot) -> impl Iterator<Item = &Lens> {
        let crop_factor = self.crop_factor(shot).unwrap_or(f32::MAX);
        self.lenses
            .iter()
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
}

impl Camera {
    fn read(node: Node<'_, '_>) -> Option<Self> {
        Some(Self {
            maker: texts(node, "maker").next()?.to_string(),
            models: texts(node, "model").map(str::to_lowercase).collect(),
            mount: texts(node, "mount").next()?.to_string(),
            crop_factor: texts(node, "cropfactor").next()?.parse().ok()?,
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
