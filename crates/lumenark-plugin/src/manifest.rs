//! What a plugin says about itself.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::error::PluginError;

/// Version of the interface between app and plugins.
const API: u32 = 1;
const MAX_PARAMETERS: usize = 64;
/// In pixels of the photo.
const MAX_REACH: f32 = 500.0;
const MAX_TEXT: usize = 1000;

/// The description in a plugin. Unknown fields are ignored; what is needed to run a plugin
/// changes `api` or `access`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub api: u32,
    /// Unique, for example `org.example.glow`. Saved with the edits, so it must never change.
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub license: String,
    pub kind: Kind,
    /// What it needs besides its own memory. This version of the app allows nothing.
    #[serde(default)]
    pub access: Vec<String>,
    #[serde(default)]
    pub reach: Reach,
    #[serde(default)]
    pub parameters: Vec<Parameter>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Changes the colors of a photo, as a layer.
    Effect,
}

/// How far away pixels can be that change a result, in pixels of the photo.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reach {
    pub pixels: f32,
    /// Added for each parameter: its value multiplied by this.
    pub per_parameter: BTreeMap<String, f32>,
}

/// Something the user can change.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Parameter {
    /// Saved with the edits.
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(flatten)]
    pub kind: ParameterKind,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ParameterKind {
    Number {
        min: f32,
        max: f32,
        default: f32,
    },
    /// 0 or 1.
    Switch {
        #[serde(default)]
        default: bool,
    },
    /// The index of an option.
    Choice {
        options: Vec<String>,
        #[serde(default)]
        default: usize,
    },
}

impl Parameter {
    pub fn default_value(&self) -> f32 {
        match &self.kind {
            ParameterKind::Number { default, .. } => *default,
            ParameterKind::Switch { default } => f32::from(u8::from(*default)),
            ParameterKind::Choice { default, .. } => *default as f32,
        }
    }

    /// The saved value if it is possible, or the closest one. Another version of the plugin can
    /// have had other limits.
    pub fn value(&self, values: &BTreeMap<String, f32>) -> f32 {
        let saved = values.get(&self.id).filter(|value| value.is_finite());
        let value = saved.copied().unwrap_or(self.default_value());
        match &self.kind {
            ParameterKind::Number { min, max, .. } => value.clamp(*min, *max),
            ParameterKind::Switch { .. } => f32::from(u8::from(value != 0.0)),
            ParameterKind::Choice { options, .. } => {
                value.round().clamp(0.0, options.len() as f32 - 1.0)
            }
        }
    }

    fn check(&self) -> Result<(), String> {
        let is_possible = match &self.kind {
            ParameterKind::Number { min, max, default } => {
                min.is_finite() && max.is_finite() && min < max && (min..=max).contains(&default)
            }
            ParameterKind::Switch { .. } => true,
            ParameterKind::Choice { options, default } => {
                options.len() >= 2 && options.len() <= MAX_PARAMETERS && *default < options.len()
            }
        };
        let is_named = !self.id.is_empty() && !self.name.trim().is_empty();
        if is_possible && is_named && self.name.len() <= MAX_TEXT {
            Ok(())
        } else {
            Err(format!("the parameter “{}”", self.id))
        }
    }
}

impl Manifest {
    pub fn parse(json: &[u8]) -> Result<Self, PluginError> {
        /// Checked first, since everything else can be different in another version.
        #[derive(Deserialize)]
        struct Header {
            api: u32,
        }

        let wrong = |e: serde_json::Error| PluginError::Manifest(e.to_string());
        let header: Header = serde_json::from_slice(json).map_err(wrong)?;
        if header.api > API {
            return Err(PluginError::TooNew);
        }
        let manifest: Self = serde_json::from_slice(json).map_err(wrong)?;
        manifest.check().map_err(PluginError::Manifest)?;
        if !manifest.access.is_empty() {
            return Err(PluginError::Access(manifest.access.join(", ")));
        }
        Ok(manifest)
    }

    fn check(&self) -> Result<(), String> {
        if self.api != API {
            return Err("the version of the interface".into());
        }
        if !is_id(&self.id) {
            return Err(format!("the ID “{}”", self.id));
        }
        let texts = [
            &self.version,
            &self.author,
            &self.description,
            &self.license,
        ];
        if self.name.trim().is_empty() || self.name.len() > 100 {
            return Err("the name".into());
        }
        if texts.iter().any(|text| text.len() > MAX_TEXT) {
            return Err("a text is too long".into());
        }
        if self.parameters.len() > MAX_PARAMETERS {
            return Err("too many parameters".into());
        }
        let mut ids = HashSet::new();
        for parameter in &self.parameters {
            parameter.check()?;
            if !ids.insert(parameter.id.as_str()) {
                return Err(format!("the parameter “{}” exists twice", parameter.id));
            }
        }
        let known = |id: &String| ids.contains(id.as_str());
        if !self.reach.per_parameter.keys().all(known) {
            return Err("the reach depends on an unknown parameter".into());
        }
        Ok(())
    }

    /// The values of all parameters in their order.
    pub fn values(&self, saved: &BTreeMap<String, f32>) -> Vec<f32> {
        let parameters = self.parameters.iter();
        parameters.map(|parameter| parameter.value(saved)).collect()
    }

    /// How far away pixels can be that change a result with these values, in photo pixels.
    pub fn reach(&self, saved: &BTreeMap<String, f32>) -> f32 {
        let parameters = self.parameters.iter().filter_map(|parameter| {
            let factor = self.reach.per_parameter.get(&parameter.id)?;
            Some(factor * parameter.value(saved))
        });
        let reach = self.reach.pixels + parameters.sum::<f32>();
        if reach.is_finite() {
            reach.clamp(0.0, MAX_REACH)
        } else {
            0.0
        }
    }
}

/// Whether an ID can be used as a file name on every system. It needs a dot, so that authors use
/// a domain or their name in front, and IDs stay unique.
fn is_id(id: &str) -> bool {
    let is_part = |part: &str| {
        let is_allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        !part.is_empty() && part.chars().all(is_allowed)
    };
    id.len() <= 100 && id.contains('.') && id.split('.').all(is_part)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn example() -> Value {
        json!({
            "api": 1,
            "id": "org.example.glow",
            "name": "Glow",
            "kind": "effect",
            "reach": {"pixels": 1.0, "per_parameter": {"radius": 3.0}},
            "parameters": [
                {"id": "radius", "name": "Radius", "type": "number",
                 "min": 1.0, "max": 1000.0, "default": 10.0},
                {"id": "soft", "name": "Soft", "type": "switch", "default": true},
                {"id": "mode", "name": "Mode", "type": "choice", "options": ["A", "B"]},
            ],
            "something new": 1,
        })
    }

    fn parse(json: &Value) -> Result<Manifest, PluginError> {
        Manifest::parse(json.to_string().as_bytes())
    }

    #[test]
    fn test_values() {
        let manifest = parse(&example()).unwrap();
        let values = |saved: &[(&str, f32)]| {
            let saved = saved.iter().map(|(id, value)| ((*id).to_string(), *value));
            let saved = saved.collect();
            (manifest.values(&saved), manifest.reach(&saved))
        };
        assert_eq!(values(&[]), (vec![10.0, 1.0, 0.0], 31.0));
        let saved = [
            ("radius", 5000.0),
            ("soft", 0.0),
            ("mode", 7.0),
            ("old", 1.0),
        ];
        assert_eq!(values(&saved), (vec![1000.0, 0.0, 1.0], MAX_REACH));
        let saved = [("radius", f32::NAN), ("mode", -1.0)];
        assert_eq!(values(&saved), (vec![10.0, 1.0, 0.0], 31.0));
    }

    #[test]
    fn test_wrong_manifests() {
        let with = |path: &str, value: Value| {
            let mut json = example();
            *json.pointer_mut(path).unwrap() = value;
            parse(&json).unwrap_err()
        };
        assert_eq!(with("/api", json!(2)), PluginError::TooNew);
        for (path, value) in [
            ("/api", json!(0)),
            ("/id", json!("glow")),
            ("/id", json!("../../glow")),
            ("/id", json!("org..glow")),
            ("/id", json!("org.Example")),
            ("/name", json!(" ")),
            ("/kind", json!("virus")),
            ("/parameters/0/min", json!(20.0)),
            ("/parameters/0/type", json!("color")),
            ("/parameters/1/id", json!("radius")),
            ("/parameters/1/name", json!("")),
            ("/parameters/2/options", json!(["A"])),
            ("/reach/per_parameter", json!({"unknown": 1.0})),
        ] {
            let error = with(path, value.clone());
            assert!(matches!(error, PluginError::Manifest(_)), "{path} {value}");
        }
        let mut json = example();
        json["access"] = json!(["network"]);
        assert_eq!(parse(&json), Err(PluginError::Access("network".into())));
    }
}
