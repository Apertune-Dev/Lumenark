//! Versioned, conservative mappings from foreign develop settings to an edit graph.
//!
//! This module contains no XML or file I/O. The services crate turns XMP into a
//! [`DevelopPropertyBag`]; keeping the mapping here makes its semantics and golden
//! tests independent of the parser and of the application workflow.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::adjustments::{ADJUSTMENT_RANGE, Light, STRENGTH_RANGE, Sharpening};
use crate::{EditGraph, ImageId};

/// Version of the supported Lightroom/Camera Raw global mapping.
pub const LIGHTROOM_GLOBAL_MAPPING_VERSION: u32 = 1;

/// Process versions whose slider family is explicitly understood by mapping version 1.
/// Numeric 15.x releases are accepted as the same Process-2012 family.
const PROCESS_VERSIONS: &[&str] = &["6.7", "10.0", "11.0"];

/// Canonical properties read from a foreign XMP source.
///
/// Keys use the conventional `crs:` and `lr:` prefixes regardless of the prefix
/// used in the XML document. The first value is retained for diagnostics, but a
/// property in `duplicates` is never applied. `structured` marks nested XML values
/// so they cannot be mistaken for blank, unset scalar properties.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DevelopPropertyBag {
    pub values: BTreeMap<String, String>,
    pub duplicates: BTreeSet<String>,
    pub structured: BTreeSet<String>,
}

impl DevelopPropertyBag {
    /// Add one occurrence of a property, retaining duplicate information.
    pub fn insert(
        &mut self,
        property: impl Into<String>,
        value: impl Into<String>,
        structured: bool,
    ) {
        let property = property.into();
        if self.values.contains_key(&property) {
            self.duplicates.insert(property.clone());
        } else {
            self.values.insert(property.clone(), value.into());
        }
        if structured {
            self.structured.insert(property);
        }
    }

    /// Whether the bag contains no properties at all.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty() && self.duplicates.is_empty() && self.structured.is_empty()
    }

    /// Whether this bag contains a develop property rather than only file metadata.
    pub fn has_develop_properties(&self) -> bool {
        self.values.iter().any(|(property, value)| {
            if is_ignored(property) {
                return false;
            }
            if property == "crs:WhiteBalance" {
                return !value.trim().is_empty() || self.structured.contains(property);
            }
            if value.trim().is_empty() && !self.structured.contains(property) {
                // A blank recognized number is malformed and must be reported;
                // a blank unknown field is simply unset.
                return is_supported(property);
            }
            true
        })
    }

    /// Provenance that can be reported even when mapping is skipped.
    pub fn provenance(&self) -> DevelopImportProvenance {
        let process_version = self.values.get("crs:ProcessVersion").cloned();
        let application_version = self.values.get("crs:Version").cloned();
        let assumed_process_2012 = process_version.is_none()
            && self
                .values
                .keys()
                .any(|property| is_supported(property) && property.ends_with("2012"));
        DevelopImportProvenance {
            source: DevelopSource::LightroomCameraRaw,
            mapping_version: LIGHTROOM_GLOBAL_MAPPING_VERSION,
            process_version,
            application_version,
            assumed_process_2012,
        }
    }
}

/// The foreign application family a mapping came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DevelopSource {
    LightroomCameraRaw,
}

impl DevelopSource {
    pub fn name(self) -> &'static str {
        match self {
            Self::LightroomCameraRaw => "Lightroom or Camera Raw",
        }
    }
}

/// Source and version information for a compatibility report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevelopImportProvenance {
    pub source: DevelopSource,
    pub mapping_version: u32,
    pub process_version: Option<String>,
    pub application_version: Option<String>,
    pub assumed_process_2012: bool,
}

/// Why a foreign property was not applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DevelopIssueKind {
    UnsupportedField,
    InvalidValue,
    OutOfRange,
    DuplicateProperty,
    UnsupportedProcessVersion,
    MissingProcessVersion,
    ConflictingSettings,
    NativeGraphPresent,
    CatalogConflict,
}

impl DevelopIssueKind {
    pub fn message(self) -> &'static str {
        match self {
            Self::UnsupportedField => "unsupported develop field",
            Self::InvalidValue => "invalid value",
            Self::OutOfRange => "outside the supported range",
            Self::DuplicateProperty => "duplicate property",
            Self::UnsupportedProcessVersion => "unsupported process version",
            Self::MissingProcessVersion => "process version is missing",
            Self::ConflictingSettings => "conflicting settings",
            Self::NativeGraphPresent => "native Lumenark edit graph takes precedence",
            Self::CatalogConflict => "catalog edits require explicit confirmation",
        }
    }
}

/// One property that was not applied, with its original value when available.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevelopFieldIssue {
    pub property: String,
    pub kind: DevelopIssueKind,
    pub value: Option<String>,
}

impl DevelopFieldIssue {
    pub fn new(property: impl Into<String>, kind: DevelopIssueKind, value: Option<String>) -> Self {
        Self {
            property: property.into(),
            kind,
            value,
        }
    }
}

/// A supported property and its values before and after mapping.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DevelopFieldChange {
    pub property: String,
    pub before: f32,
    pub after: f32,
}

/// The complete result of inspecting a foreign property bag.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DevelopCompatibilityReport {
    pub provenance: DevelopImportProvenance,
    /// Every valid supported property, including values that did not change.
    pub mapped: Vec<DevelopFieldChange>,
    pub issues: Vec<DevelopFieldIssue>,
    /// Whether the process-level rules allow any valid field to be applied.
    pub applicable: bool,
}

impl DevelopCompatibilityReport {
    pub fn changed(&self) -> usize {
        self.mapped
            .iter()
            .filter(|change| change.before != change.after)
            .count()
    }

    pub fn has_mapped_fields(&self) -> bool {
        !self.mapped.is_empty()
    }

    /// A serializable summary suitable for persistent import-job reports.
    pub fn summary(&self, image_id: ImageId, applied: bool) -> DevelopImportSummary {
        DevelopImportSummary {
            image_id,
            provenance: self.provenance.clone(),
            mapped: self.mapped.len(),
            changed: self.changed(),
            applied,
            issues: self.issues.clone(),
        }
    }
}

/// EQ-compatible report data retained by current and resumed import jobs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevelopImportSummary {
    pub image_id: ImageId,
    pub provenance: DevelopImportProvenance,
    pub mapped: usize,
    pub changed: usize,
    pub applied: bool,
    pub issues: Vec<DevelopFieldIssue>,
}

impl DevelopImportSummary {
    /// Report a foreign bag that was not applied because a native graph won.
    pub fn native_graph_skipped(image_id: ImageId, bag: &DevelopPropertyBag) -> Self {
        Self {
            image_id,
            provenance: bag.provenance(),
            mapped: 0,
            changed: 0,
            applied: false,
            issues: vec![DevelopFieldIssue::new(
                "lumenark:EditGraph",
                DevelopIssueKind::NativeGraphPresent,
                None,
            )],
        }
    }
}

/// A candidate graph and the report that explains how it was produced.
#[derive(Debug, Clone, PartialEq)]
pub struct DevelopMappingOutcome {
    pub graph: EditGraph,
    pub report: DevelopCompatibilityReport,
}

/// Report a foreign bag without applying it because a native graph takes precedence.
/// Unsupported-field diagnostics are retained, but no mapped value is applied.
pub fn skipped_lightroom_global(
    base: &EditGraph,
    bag: &DevelopPropertyBag,
) -> DevelopMappingOutcome {
    let mut outcome = map_lightroom_global(base, bag);
    outcome.graph = base.clone();
    outcome.report.mapped.clear();
    outcome.report.applicable = false;
    outcome.report.issues.push(DevelopFieldIssue::new(
        "lumenark:EditGraph",
        DevelopIssueKind::NativeGraphPresent,
        None,
    ));
    outcome
}

/// Map the supported global Lightroom/Camera Raw properties onto `base`.
///
/// Valid fields are applied independently when the process-level rules allow
/// mapping. Invalid or unsupported fields are reported and left untouched. The
/// returned graph is always a clone; the input graph is never mutated.
pub fn map_lightroom_global(base: &EditGraph, bag: &DevelopPropertyBag) -> DevelopMappingOutcome {
    let mut graph = base.clone();
    let mut report = DevelopCompatibilityReport {
        provenance: bag.provenance(),
        mapped: Vec::new(),
        issues: Vec::new(),
        applicable: true,
    };

    if !bag.has_develop_properties() {
        report.applicable = false;
        return DevelopMappingOutcome { graph, report };
    }

    for property in &bag.duplicates {
        report.issues.push(DevelopFieldIssue::new(
            property.clone(),
            DevelopIssueKind::DuplicateProperty,
            bag.values.get(property).cloned(),
        ));
    }

    if suppressed(bag) {
        report.applicable = false;
        if bag.has_develop_properties() {
            report.issues.push(DevelopFieldIssue::new(
                "crs:HasSettings",
                DevelopIssueKind::ConflictingSettings,
                bag.values.get("crs:HasSettings").cloned(),
            ));
        }
        collect_unsupported(bag, &mut report.issues);
        return DevelopMappingOutcome { graph, report };
    }

    if !process_version_is_supported(bag) {
        report.applicable = false;
        let kind = if bag.values.contains_key("crs:ProcessVersion") {
            DevelopIssueKind::UnsupportedProcessVersion
        } else {
            DevelopIssueKind::MissingProcessVersion
        };
        report.issues.push(DevelopFieldIssue::new(
            "crs:ProcessVersion",
            kind,
            bag.values.get("crs:ProcessVersion").cloned(),
        ));
        collect_unsupported(bag, &mut report.issues);
        return DevelopMappingOutcome { graph, report };
    }

    macro_rules! apply_number {
        ($property:literal, $range:expr, $target:expr) => {
            if let Some(value) = number(bag, $property, $range, &mut report.issues) {
                let before = $target;
                $target = value;
                report.mapped.push(DevelopFieldChange {
                    property: $property.to_string(),
                    before,
                    after: value,
                });
            }
        };
    }

    apply_number!(
        "crs:Exposure2012",
        Light::EXPOSURE_RANGE,
        graph.base.light.exposure
    );
    apply_number!(
        "crs:Contrast2012",
        ADJUSTMENT_RANGE,
        graph.base.light.contrast
    );
    apply_number!(
        "crs:Highlights2012",
        ADJUSTMENT_RANGE,
        graph.base.light.highlights
    );
    apply_number!(
        "crs:Shadows2012",
        ADJUSTMENT_RANGE,
        graph.base.light.shadows
    );
    apply_number!("crs:Whites2012", ADJUSTMENT_RANGE, graph.base.light.whites);
    apply_number!("crs:Blacks2012", ADJUSTMENT_RANGE, graph.base.light.blacks);

    if let Some(kelvin) = number(
        bag,
        "crs:Temperature",
        2_000.0..=50_000.0,
        &mut report.issues,
    ) {
        let mut candidate = graph.base.white_balance;
        candidate.set_kelvin(kelvin);
        // set_kelvin clamps for interactive users. Import must instead report
        // an unrepresentable value and leave the original setting untouched.
        if (candidate.kelvin() - kelvin).abs() > 0.1 {
            report.issues.push(DevelopFieldIssue::new(
                "crs:Temperature",
                DevelopIssueKind::OutOfRange,
                Some(kelvin.to_string()),
            ));
        } else {
            let before = graph.base.white_balance.kelvin();
            graph.base.white_balance = candidate;
            report.mapped.push(DevelopFieldChange {
                property: "crs:Temperature".to_string(),
                before,
                after: graph.base.white_balance.kelvin(),
            });
        }
    }
    apply_number!("crs:Tint", ADJUSTMENT_RANGE, graph.base.white_balance.tint);
    apply_number!("crs:Vibrance", ADJUSTMENT_RANGE, graph.base.color.vibrance);
    apply_number!(
        "crs:Saturation",
        ADJUSTMENT_RANGE,
        graph.base.color.saturation
    );
    apply_number!(
        "crs:Sharpness",
        STRENGTH_RANGE,
        graph.base.sharpening.amount
    );
    apply_number!(
        "crs:SharpenRadius",
        Sharpening::RADIUS_RANGE,
        graph.base.sharpening.radius
    );
    apply_number!(
        "crs:LuminanceNoiseReduction",
        STRENGTH_RANGE,
        graph.base.noise_reduction.luminance
    );
    apply_number!(
        "crs:LuminanceNoiseReductionDetail",
        STRENGTH_RANGE,
        graph.base.noise_reduction.detail
    );
    apply_number!(
        "crs:ColorNoiseReduction",
        STRENGTH_RANGE,
        graph.base.noise_reduction.color
    );

    check_white_balance_marker(bag, &mut report.issues);
    collect_unsupported(bag, &mut report.issues);
    DevelopMappingOutcome { graph, report }
}

/// Whether a sidecar explicitly says its foreign edits are already rendered or absent.
fn suppressed(bag: &DevelopPropertyBag) -> bool {
    let is = |property: &str, expected: &str| {
        bag.values
            .get(property)
            .is_some_and(|value| value.eq_ignore_ascii_case(expected))
    };
    is("crs:HasSettings", "false") || is("crs:AlreadyApplied", "true")
}

fn process_version_is_supported(bag: &DevelopPropertyBag) -> bool {
    if bag.duplicates.contains("crs:ProcessVersion") {
        return false;
    }
    match bag.values.get("crs:ProcessVersion").map(String::as_str) {
        Some(version) => PROCESS_VERSIONS.contains(&version) || is_supported_15_x(version),
        None => bag
            .values
            .keys()
            .any(|property| is_supported(property) && property.ends_with("2012")),
    }
}

fn is_supported_15_x(version: &str) -> bool {
    version.strip_prefix("15.").is_some_and(|suffix| {
        !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
    })
}

#[allow(clippy::too_many_arguments)]
fn number(
    bag: &DevelopPropertyBag,
    property: &'static str,
    range: RangeInclusive<f32>,
    issues: &mut Vec<DevelopFieldIssue>,
) -> Option<f32> {
    if bag.duplicates.contains(property) {
        return None;
    }
    if bag.structured.contains(property) {
        issues.push(DevelopFieldIssue::new(
            property,
            DevelopIssueKind::UnsupportedField,
            bag.values.get(property).cloned(),
        ));
        return None;
    }
    let text = bag.values.get(property)?;
    if text.trim().is_empty() {
        issues.push(DevelopFieldIssue::new(
            property,
            DevelopIssueKind::InvalidValue,
            Some(text.clone()),
        ));
        return None;
    }
    let value = match text.parse::<f32>() {
        Ok(value) if value.is_finite() => value,
        _ => {
            issues.push(DevelopFieldIssue::new(
                property,
                DevelopIssueKind::InvalidValue,
                Some(text.clone()),
            ));
            return None;
        }
    };
    if !range.contains(&value) {
        issues.push(DevelopFieldIssue::new(
            property,
            DevelopIssueKind::OutOfRange,
            Some(text.clone()),
        ));
        return None;
    }
    Some(value)
}

fn check_white_balance_marker(bag: &DevelopPropertyBag, issues: &mut Vec<DevelopFieldIssue>) {
    const PROPERTY: &str = "crs:WhiteBalance";
    if bag.duplicates.contains(PROPERTY) {
        return;
    }
    let Some(value) = bag.values.get(PROPERTY) else {
        return;
    };
    let numeric = ["crs:Temperature", "crs:Tint"].iter().any(|property| {
        bag.values.contains_key(*property)
            && !bag.duplicates.contains(*property)
            && !bag.structured.contains(*property)
    });
    if value.eq_ignore_ascii_case("custom") && numeric {
        return;
    }
    let kind = if value.eq_ignore_ascii_case("custom") {
        DevelopIssueKind::InvalidValue
    } else if numeric {
        DevelopIssueKind::ConflictingSettings
    } else {
        DevelopIssueKind::UnsupportedField
    };
    issues.push(DevelopFieldIssue::new(PROPERTY, kind, Some(value.clone())));
}

/// Properties that describe the file or mapping rather than a develop control.
fn is_ignored(property: &str) -> bool {
    matches!(
        property,
        "crs:Version"
            | "crs:ProcessVersion"
            | "crs:HasSettings"
            | "crs:AlreadyApplied"
            | "crs:RawFileName"
            | "crs:Name"
            | "crs:Group"
            | "crs:Description"
            | "crs:UUID"
            | "crs:PresetType"
            | "crs:CameraModelRestriction"
            | "lr:hierarchicalSubject"
    ) || property.starts_with("crs:Supports")
}

fn is_supported(property: &str) -> bool {
    matches!(
        property,
        "crs:Exposure2012"
            | "crs:Contrast2012"
            | "crs:Highlights2012"
            | "crs:Shadows2012"
            | "crs:Whites2012"
            | "crs:Blacks2012"
            | "crs:Temperature"
            | "crs:Tint"
            | "crs:Vibrance"
            | "crs:Saturation"
            | "crs:Sharpness"
            | "crs:SharpenRadius"
            | "crs:LuminanceNoiseReduction"
            | "crs:LuminanceNoiseReductionDetail"
            | "crs:ColorNoiseReduction"
    )
}

/// Add issues for properties outside the supported subset. Supported fields
/// are diagnosed by `number` and the white-balance marker check instead.
fn collect_unsupported(bag: &DevelopPropertyBag, issues: &mut Vec<DevelopFieldIssue>) {
    for (property, value) in &bag.values {
        if is_ignored(property)
            || is_supported(property)
            || property == "crs:WhiteBalance"
            || bag.duplicates.contains(property)
        {
            continue;
        }
        // Lightroom writes blank fields for controls it leaves unset. A
        // structured value is different: it can contain masks or curves and
        // must be reported even when it has no direct text node.
        if value.trim().is_empty() && !bag.structured.contains(property) {
            continue;
        }
        issues.push(DevelopFieldIssue::new(
            property.clone(),
            DevelopIssueKind::UnsupportedField,
            Some(value.clone()),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Adjustments, Layer, WhiteBalance};

    fn bag(entries: &[(&str, &str)]) -> DevelopPropertyBag {
        let mut bag = DevelopPropertyBag::default();
        for (property, value) in entries {
            bag.insert(*property, *value, false);
        }
        bag
    }

    fn process_bag(entries: &[(&str, &str)]) -> DevelopPropertyBag {
        let mut entries = entries.to_vec();
        entries.push(("crs:ProcessVersion", "6.7"));
        bag(&entries)
    }

    #[test]
    fn golden_global_mapping_matches_independent_values() {
        let bag = process_bag(&[
            ("crs:Exposure2012", "+0.50"),
            ("crs:Contrast2012", "-20"),
            ("crs:Highlights2012", "-40"),
            ("crs:Shadows2012", "+30"),
            ("crs:Whites2012", "+10"),
            ("crs:Blacks2012", "-5"),
            ("crs:Temperature", "6500"),
            ("crs:Tint", "+12"),
            ("crs:Vibrance", "+25"),
            ("crs:Saturation", "-15"),
            ("crs:Sharpness", "40"),
            ("crs:SharpenRadius", "1.5"),
            ("crs:LuminanceNoiseReduction", "35"),
            ("crs:LuminanceNoiseReductionDetail", "60"),
            ("crs:ColorNoiseReduction", "20"),
        ]);
        let id = ImageId::new();
        let mut base = EditGraph::new(id);
        base.base = Adjustments::default();
        base.layers.push(Layer::exposure(2.0));
        let outcome = map_lightroom_global(&base, &bag);
        let graph = outcome.graph;
        assert_eq!(graph.base.light.exposure, 0.5);
        assert_eq!(graph.base.light.contrast, -20.0);
        assert_eq!(graph.base.light.highlights, -40.0);
        assert_eq!(graph.base.light.shadows, 30.0);
        assert_eq!(graph.base.light.whites, 10.0);
        assert_eq!(graph.base.light.blacks, -5.0);
        assert!((graph.base.white_balance.kelvin() - 6500.0).abs() < 0.1);
        assert_eq!(graph.base.white_balance.tint, 12.0);
        assert_eq!(graph.base.color.vibrance, 25.0);
        assert_eq!(graph.base.color.saturation, -15.0);
        assert_eq!(graph.base.sharpening.amount, 40.0);
        assert_eq!(graph.base.sharpening.radius, 1.5);
        assert_eq!(graph.base.noise_reduction.luminance, 35.0);
        assert_eq!(graph.base.noise_reduction.detail, 60.0);
        assert_eq!(graph.base.noise_reduction.color, 20.0);
        assert_eq!(graph.layers, base.layers, "unrelated layers are preserved");
        assert_eq!(outcome.report.mapped.len(), 15);
        assert!(outcome.report.issues.is_empty());
        assert!(outcome.report.applicable);
    }

    #[test]
    fn absent_and_neutral_values_have_distinct_meaning() {
        let mut base = EditGraph::new(ImageId::new());
        base.base.light.exposure = 1.25;
        base.base.light.contrast = 20.0;
        let outcome = map_lightroom_global(&base, &process_bag(&[("crs:Contrast2012", "0")]));
        assert_eq!(outcome.graph.base.light.exposure, 1.25);
        assert_eq!(outcome.graph.base.light.contrast, 0.0);
        assert_eq!(outcome.report.mapped.len(), 1);
        assert_eq!(outcome.report.changed(), 1);
    }

    #[test]
    fn invalid_duplicate_and_out_of_range_fields_are_skipped_independently() {
        let mut bag = process_bag(&[
            ("crs:Exposure2012", "not-a-number"),
            ("crs:Contrast2012", "1000"),
            ("crs:Highlights2012", "10"),
            ("crs:Highlights2012", "20"),
            ("crs:Shadows2012", "25"),
        ]);
        bag.structured.insert("crs:Whites2012".into());
        bag.values.insert("crs:Whites2012".into(), "10".into());
        let outcome = map_lightroom_global(&EditGraph::new(ImageId::new()), &bag);
        assert_eq!(outcome.graph.base.light.exposure, 0.0);
        assert_eq!(outcome.graph.base.light.contrast, 0.0);
        assert_eq!(outcome.graph.base.light.highlights, 0.0);
        assert_eq!(outcome.graph.base.light.whites, 0.0);
        assert_eq!(outcome.graph.base.light.shadows, 25.0);
        for (property, kind) in [
            ("crs:Exposure2012", DevelopIssueKind::InvalidValue),
            ("crs:Contrast2012", DevelopIssueKind::OutOfRange),
            ("crs:Highlights2012", DevelopIssueKind::DuplicateProperty),
            ("crs:Whites2012", DevelopIssueKind::UnsupportedField),
        ] {
            assert!(
                outcome
                    .report
                    .issues
                    .iter()
                    .any(|issue| { issue.property == property && issue.kind == kind }),
                "missing {property} {kind:?}"
            );
        }
    }

    #[test]
    fn exposure_uses_the_lumenark_ev_range() {
        let outcome = map_lightroom_global(
            &EditGraph::new(ImageId::new()),
            &process_bag(&[("crs:Exposure2012", "5")]),
        );
        assert_eq!(outcome.graph.base.light.exposure, 0.0);
        assert!(outcome.report.issues.iter().any(|issue| {
            issue.property == "crs:Exposure2012" && issue.kind == DevelopIssueKind::OutOfRange
        }));
    }

    #[test]
    fn blank_unknown_fields_are_unset_but_blank_numbers_are_invalid() {
        let blank = bag(&[("crs:FutureSetting", "")]);
        assert!(!blank.has_develop_properties());
        let outcome = map_lightroom_global(&EditGraph::new(ImageId::new()), &blank);
        assert!(!outcome.report.applicable);
        assert!(outcome.report.issues.is_empty());

        let recognized = process_bag(&[("crs:Exposure2012", "")]);
        assert!(recognized.has_develop_properties());
        let outcome = map_lightroom_global(&EditGraph::new(ImageId::new()), &recognized);
        assert!(outcome.report.issues.iter().any(|issue| {
            issue.property == "crs:Exposure2012" && issue.kind == DevelopIssueKind::InvalidValue
        }));
    }

    #[test]
    fn process_versions_fail_closed_and_absence_is_explicit() {
        let base = EditGraph::new(ImageId::new());
        for version in ["5.7", "99.0"] {
            let outcome = map_lightroom_global(
                &base,
                &bag(&[("crs:ProcessVersion", version), ("crs:Exposure2012", "1")]),
            );
            assert_eq!(outcome.graph.base.light.exposure, 0.0);
            assert!(!outcome.report.applicable);
            assert!(
                outcome
                    .report
                    .issues
                    .iter()
                    .any(|issue| { issue.kind == DevelopIssueKind::UnsupportedProcessVersion })
            );
        }
        let assumed = map_lightroom_global(&base, &bag(&[("crs:Exposure2012", "1")]));
        assert_eq!(assumed.graph.base.light.exposure, 1.0);
        assert!(assumed.report.provenance.assumed_process_2012);
        let missing = map_lightroom_global(&base, &bag(&[("crs:Exposure", "1")]));
        assert_eq!(missing.graph.base.light.exposure, 0.0);
        assert!(!missing.report.applicable);
        assert!(
            missing
                .report
                .issues
                .iter()
                .any(|issue| { issue.kind == DevelopIssueKind::MissingProcessVersion })
        );
        let future_15 = map_lightroom_global(
            &base,
            &bag(&[("crs:ProcessVersion", "15.4"), ("crs:Exposure2012", "1")]),
        );
        assert_eq!(future_15.graph.base.light.exposure, 1.0);
    }

    #[test]
    fn unsupported_and_structured_properties_are_reported_not_applied() {
        let mut bag = process_bag(&[
            ("crs:Dehaze", "+12"),
            ("crs:FutureSetting", "42"),
            ("crs:WhiteBalance", "Daylight"),
            ("crs:Exposure2012", "0.5"),
        ]);
        bag.insert("crs:MaskGroupBasedCorrections", "", true);
        let outcome = map_lightroom_global(&EditGraph::new(ImageId::new()), &bag);
        assert_eq!(outcome.graph.base.light.exposure, 0.5);
        assert_eq!(outcome.graph.base.white_balance, WhiteBalance::default());
        for property in [
            "crs:Dehaze",
            "crs:FutureSetting",
            "crs:WhiteBalance",
            "crs:MaskGroupBasedCorrections",
        ] {
            assert!(
                outcome
                    .report
                    .issues
                    .iter()
                    .any(|issue| issue.property == property)
            );
        }
    }

    #[test]
    fn rendered_or_unedited_markers_suppress_mapping() {
        let base = EditGraph::new(ImageId::new());
        for (property, value) in [("crs:HasSettings", "false"), ("crs:AlreadyApplied", "true")] {
            let outcome =
                map_lightroom_global(&base, &bag(&[(property, value), ("crs:Exposure2012", "2")]));
            assert_eq!(outcome.graph.base.light.exposure, 0.0);
            assert!(!outcome.report.applicable);
            assert!(outcome.report.mapped.is_empty());
        }
    }

    #[test]
    fn summaries_are_serializable_and_native_skip_is_explicit() {
        let bag = process_bag(&[("crs:Exposure2012", "1")]);
        let id = ImageId::new();
        let outcome = map_lightroom_global(&EditGraph::new(id), &bag);
        let summary = outcome.report.summary(id, true);
        let json = serde_json::to_string(&summary).unwrap();
        let restored: DevelopImportSummary = serde_json::from_str(&json).unwrap();
        assert_eq!(restored, summary);
        let skipped = DevelopImportSummary::native_graph_skipped(id, &bag);
        assert!(!skipped.applied);
        assert_eq!(skipped.issues[0].kind, DevelopIssueKind::NativeGraphPresent);
    }
}
