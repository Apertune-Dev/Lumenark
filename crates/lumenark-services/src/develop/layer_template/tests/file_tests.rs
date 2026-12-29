use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};

use super::*;

fn file_template() -> LayerTemplate {
    let mut source = session([30, 20], Geometry::default(), false);
    add_shape(&mut source, CIRCLE);
    template(&source, &[])
}

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn write_json(path: &Path, value: &Value) {
    std::fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}

fn exported_value(path: &Path, templates: &[LayerTemplate]) -> Value {
    export_templates(path, templates).unwrap();
    read_json(path)
}

#[test]
fn one_and_all_templates_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let first = file_template();
    let mut second = first.clone();
    second.name = "Second".into();
    let store = PresetStore::empty();

    let one = dir.path().join("one.lumtemplate");
    export_templates(&one, std::slice::from_ref(&first)).unwrap();
    let report = import_templates(&one, &store).unwrap();
    assert_eq!(report.templates, vec![first.clone()]);
    assert_eq!(report.renamed, 0);
    assert!(!report.needs_mask_check);

    let all = dir.path().join("all.lumtemplate");
    let value = exported_value(&all, &[first.clone(), second.clone()]);
    assert_eq!(value["templates"].as_array().unwrap().len(), 2);
    let report = import_templates(&all, &store).unwrap();
    assert_eq!(report.templates, vec![first, second]);
    assert_eq!(report.renamed, 0);
}

#[test]
fn conflicts_are_renamed_without_changing_the_store() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("templates.lumtemplate");
    let local = file_template();
    let mut store = PresetStore::empty();
    store.upsert(local.clone());
    let duplicate = local.clone();
    export_templates(&path, &[local.clone(), duplicate]).unwrap();

    let report = import_templates(&path, &store).unwrap();

    assert_eq!(report.renamed, 2);
    let names: Vec<&str> = report
        .templates
        .iter()
        .map(|template| template.name.as_str())
        .collect();
    assert_eq!(names, ["Test 2", "Test 3"]);
    assert_eq!(store.presets(), [local]);
}

#[test]
fn invalid_files_never_change_existing_templates() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("templates.lumtemplate");
    let valid = exported_value(&path, &[file_template()]);
    let mut cases = Vec::new();

    let mut wrong_format = valid.clone();
    wrong_format["format"] = "another-format".into();
    cases.push(wrong_format);
    for version in [0, VERSION + 1] {
        let mut wrong_version = valid.clone();
        wrong_version["version"] = version.into();
        cases.push(wrong_version);
    }
    let mut unknown_top_level = valid.clone();
    unknown_top_level["unknown"] = true.into();
    cases.push(unknown_top_level);
    let mut unknown_template_field = valid.clone();
    unknown_template_field["templates"][0]["unknown"] = true.into();
    cases.push(unknown_template_field);
    let mut empty = valid.clone();
    empty["templates"] = json!([]);
    cases.push(empty);
    let mut bad_name = valid.clone();
    bad_name["templates"][0]["name"] = " Test ".into();
    cases.push(bad_name);
    let mut bad_size = valid.clone();
    bad_size["templates"][0]["size"][0] = 0.0.into();
    cases.push(bad_size);
    let mut bad_count = valid.clone();
    bad_count["templates"][0]["layer_count"] = 99.into();
    cases.push(bad_count);
    let mut newer_inner = valid.clone();
    newer_inner["templates"][0]["edits"]["version"] = 1000.into();
    cases.push(newer_inner);
    let mut non_layer = valid.clone();
    let mut graph = EditGraph::new(ImageId::new());
    graph.base.light.exposure = 1.0;
    non_layer["templates"][0]["edits"]["base"] = serde_json::to_value(graph.base).unwrap();
    cases.push(non_layer);

    let mut existing = file_template();
    existing.name = "Local".into();
    let mut store = PresetStore::empty();
    store.upsert(existing.clone());
    for value in cases {
        write_json(&path, &value);
        assert!(import_templates(&path, &store).is_err(), "{value}");
        assert_eq!(store.presets(), [existing.clone()]);
    }

    std::fs::write(&path, "not json").unwrap();
    assert!(import_templates(&path, &store).is_err());
    assert_eq!(store.presets(), [existing]);
}

#[test]
fn an_unsupported_inner_graph_identifies_its_template() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("templates.lumtemplate");
    let mut value = exported_value(&path, &[file_template()]);
    value["templates"][0]["edits"]["version"] = 1000.into();
    write_json(&path, &value);

    let error = import_templates(&path, &PresetStore::empty()).unwrap_err();
    assert!(error.to_string().contains("Test"), "{error}");
}

#[test]
fn bounded_reads_reject_excess_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("large.lumtemplate");
    std::fs::write(&path, b"12345678901234567").unwrap();

    let error = read_bounded_with_limit(&path, 16).unwrap_err();
    let ServiceError::Io(error) = error else {
        panic!("another error kind");
    };
    assert_eq!(error.kind(), ErrorKind::FileTooLarge);
}

#[test]
fn mask_preflight_rejects_bad_runs_and_excess_expansion() {
    let invalid = json!({"width": 2, "height": 2, "runs": [0, 3]});
    assert!(validate_mask_image(&invalid, &mut 0).is_err());

    let large = json!({"width": 4096, "height": 4096, "runs": [0, 16_777_216]});
    let mut budget = MAX_EXPANDED_MASK_BYTES;
    let error = validate_mask_image(&large, &mut budget).unwrap_err();
    assert!(error.to_string().contains("64 MiB"), "{error}");
}

#[test]
fn failed_export_preserves_the_existing_destination() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("templates.lumtemplate");
    std::fs::write(&path, "original").unwrap();
    let mut invalid = file_template();
    invalid.layer_count += 1;

    assert!(export_templates(&path, std::slice::from_ref(&invalid)).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "original");
    assert!(export_templates(&path, &[]).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "original");

    export_templates(&path, &[file_template()]).unwrap();
    assert!(read_json(&path)["format"] == FORMAT);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn file_import_allows_reprojected_mask_radii() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("templates.lumtemplate");
    let mut template = file_template();
    let mut graph = EditGraph::from_json(&template.edits.to_string()).unwrap();
    let mask = graph.layers[0].mask.as_mut().unwrap();
    let MaskShape::RadialGradient { radius, .. } = &mut mask.components[0].shape else {
        panic!("another shape");
    };
    *radius = [2.0, 1.5];
    template.edits = serde_json::from_str(&graph.to_json().unwrap()).unwrap();

    export_templates(&path, &[template]).unwrap();
    let report = import_templates(&path, &PresetStore::empty()).unwrap();
    assert_eq!(report.templates.len(), 1);
}

#[test]
fn import_reports_masks_that_need_review() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("templates.lumtemplate");
    let mut painted = session([400, 200], Geometry::default(), false);
    let id = add_layer(&mut painted, Layer::exposure(1.0));
    add_mask_component(
        &mut painted,
        id,
        MaskCombine::Add,
        MaskShape::Brush {
            strokes: Vec::new(),
        },
    )
    .unwrap();
    add_brush_stroke(
        &mut painted,
        id,
        0,
        BrushStroke {
            points: vec![[0.2, 0.3]],
            radius: 0.05,
            hardness: 0.5,
            strength: 1.0,
            erase: false,
            builds_up: false,
            sizes: Vec::new(),
            strengths: Vec::new(),
        },
    )
    .unwrap();
    let painted = template(&painted, &[]);
    let subject = template(&session_with_subject(), &[]);
    export_templates(&path, &[painted, subject]).unwrap();

    let report = import_templates(&path, &PresetStore::empty()).unwrap();
    assert!(report.needs_mask_check);
}

#[test]
fn older_inner_graphs_are_upgraded_during_file_validation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("templates.lumtemplate");
    for version in [12, 13] {
        let mut template = file_template();
        template.edits["version"] = version.into();
        export_templates(&path, &[template]).unwrap();
        let report = import_templates(&path, &PresetStore::empty()).unwrap();
        assert_eq!(report.templates.len(), 1, "inner version {version}");
    }
}

#[test]
fn oversized_export_preserves_the_destination() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("templates.lumtemplate");
    std::fs::write(&path, "original").unwrap();

    let error = export_templates_with_limit(&path, &[file_template()], 1).unwrap_err();
    let ServiceError::Io(error) = error else {
        panic!("another error kind");
    };
    assert_eq!(error.kind(), ErrorKind::FileTooLarge);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "original");
}

#[test]
fn long_conflict_sequences_keep_suffix_state() {
    let mut names = HashSet::from(["Test".to_string(), "Test 2".to_string()]);
    let mut next_suffix = HashMap::new();
    let mut last = String::new();
    for _ in 0..1000 {
        let (name, renamed) = free_template_name(&mut names, &mut next_suffix, "Test");
        assert!(renamed);
        last = name;
    }

    assert_eq!(last, "Test 1002");
    assert_eq!(next_suffix.get("Test"), Some(&1003));
    let (other, renamed) = free_template_name(&mut names, &mut next_suffix, "Other");
    assert!(!renamed);
    assert_eq!(other, "Other");
}

#[test]
fn template_file_kind_display_is_byte_identical_to_previous_english() {
    // Direct file_error sites (no problem() prefix).
    let cases: Vec<(TemplateFileKind, &str)> = vec![
        (
            TemplateFileKind::NoTemplatesToExport,
            "there are no templates to export",
        ),
        (
            TemplateFileKind::ExportSerialization {
                error: "serde error".to_string(),
            },
            "serde error",
        ),
        (
            TemplateFileKind::ImportJsonParse {
                error: "json parse error".to_string(),
            },
            "json parse error",
        ),
        (
            TemplateFileKind::ImportDeserialization {
                error: "deserialization error".to_string(),
            },
            "deserialization error",
        ),
        (
            TemplateFileKind::NotJsonObject,
            "the file is not a JSON object",
        ),
        (
            TemplateFileKind::NoValidFormat,
            "the file has no valid format",
        ),
        (
            TemplateFileKind::WrongFileKind,
            "it is another kind of file",
        ),
        (
            TemplateFileKind::NoValidVersion,
            "the file has no valid version",
        ),
        (
            TemplateFileKind::UnsupportedVersion {
                version: 2,
                expected: 1,
            },
            "unsupported layer-template file version 2; expected 1",
        ),
        (
            TemplateFileKind::NoTemplateArray,
            "the file has no template array",
        ),
        (
            TemplateFileKind::NoTemplates,
            "the file contains no templates",
        ),
        (
            TemplateFileKind::TemplateNotObject { index: 3 },
            "template 3 is not a JSON object",
        ),
        (
            TemplateFileKind::TemplateUnknownFields { index: 5 },
            "template 5 has unknown or missing fields",
        ),
        // problem() sites (prefix: `template {index} {name:?}: `).
        (
            TemplateFileKind::NameEmptyOrWhitespace {
                index: 0,
                name: "Test".to_string(),
            },
            "template 0 \"Test\": the name is empty or has surrounding whitespace",
        ),
        (
            TemplateFileKind::SourceSizeInvalid {
                index: 1,
                name: "My Template".to_string(),
            },
            "template 1 \"My Template\": the source size must be finite and positive",
        ),
        (
            TemplateFileKind::MaskImage {
                index: 2,
                name: "Test".to_string(),
                problem: MaskImageProblem::NoImage,
            },
            "template 2 \"Test\": a subject mask has no image",
        ),
        (
            TemplateFileKind::EditGraphParse {
                index: 0,
                name: "Test".to_string(),
                error: "core error text".to_string(),
            },
            "template 0 \"Test\": core error text",
        ),
        (
            TemplateFileKind::SettingsOutsideLayers {
                index: 0,
                name: "Test".to_string(),
            },
            "template 0 \"Test\": the edit graph contains settings outside the layer stack",
        ),
        (
            TemplateFileKind::NoLayers {
                index: 0,
                name: "Test".to_string(),
            },
            "template 0 \"Test\": the template contains no layers",
        ),
        (
            TemplateFileKind::LayerCountMismatch {
                index: 0,
                name: "Test".to_string(),
            },
            "template 0 \"Test\": the layer count does not match its edit graph",
        ),
        (
            TemplateFileKind::EditGraphValidation {
                index: 0,
                name: "Test".to_string(),
                error: "Invalid parameter: bad value".to_string(),
            },
            "template 0 \"Test\": Invalid parameter: bad value",
        ),
    ];
    for (kind, expected) in cases {
        assert_eq!(kind.to_string(), expected, "key: {}", kind.key());
    }
}

#[test]
fn mask_image_problem_display_is_byte_identical_to_previous_english() {
    let cases: Vec<(MaskImageProblem, &str)> = vec![
        (MaskImageProblem::NoImage, "a subject mask has no image"),
        (
            MaskImageProblem::NotAnObject,
            "a subject mask image is not an object",
        ),
        (
            MaskImageProblem::NoValidWidth,
            "a subject mask has no valid width",
        ),
        (
            MaskImageProblem::NoValidHeight,
            "a subject mask has no valid height",
        ),
        (
            MaskImageProblem::InvalidDimensions {
                width: 100,
                height: 200,
            },
            "invalid subject mask dimensions 100×200",
        ),
        (
            MaskImageProblem::NoValidRuns,
            "a subject mask has no valid runs",
        ),
        (
            MaskImageProblem::IncompleteRun,
            "a subject mask has an incomplete run",
        ),
        (
            MaskImageProblem::InvalidValue,
            "a subject mask has an invalid value",
        ),
        (
            MaskImageProblem::InvalidRunLength,
            "a subject mask has an invalid run length",
        ),
        (MaskImageProblem::TooLarge, "a subject mask is too large"),
        (
            MaskImageProblem::RunsDontMatchDimensions,
            "a subject mask's runs do not match its dimensions",
        ),
        (
            MaskImageProblem::ExpandedMasksTooLarge,
            "the expanded masks are too large",
        ),
        (
            MaskImageProblem::ExpandedMasksExceedLimit,
            "the expanded subject masks exceed 64 MiB",
        ),
    ];
    for (problem, expected) in cases {
        assert_eq!(problem.to_string(), expected, "key: {}", problem.key());
    }
}

#[test]
fn service_error_template_file_display_is_byte_identical() {
    // The full ServiceError Display wraps the kind Display with the fixed prefix.
    let error = ServiceError::TemplateFile(TemplateFileKind::NoTemplatesToExport);
    assert_eq!(
        error.to_string(),
        "The template file cannot be used: there are no templates to export"
    );

    let error = ServiceError::TemplateFile(TemplateFileKind::NameEmptyOrWhitespace {
        index: 0,
        name: "Test".to_string(),
    });
    assert_eq!(
        error.to_string(),
        "The template file cannot be used: template 0 \"Test\": the name is empty or has surrounding whitespace"
    );

    let error = ServiceError::TemplateFile(TemplateFileKind::MaskImage {
        index: 2,
        name: "Test".to_string(),
        problem: MaskImageProblem::InvalidDimensions {
            width: 100,
            height: 200,
        },
    });
    assert_eq!(
        error.to_string(),
        "The template file cannot be used: template 2 \"Test\": invalid subject mask dimensions 100×200"
    );
}
