use lumenark_core::{ImageFormat, ImageRef};
use lumenark_services::Thumbnails;

use super::removing::{remove_from_grid, trash_args, trash_failure_text};
use super::*;
use crate::localization::TECHNICAL_DETAILS;

#[test]
fn test_counting_photos_and_videos() {
    let localization = Localizer::bootstrap();
    assert_eq!(file_count_localized(&localization, 2, 0), "2 photos");
    assert_eq!(file_count_localized(&localization, 1, 1), "1 video");
    assert_eq!(
        file_count_localized(&localization, 5, 2),
        "3 photos and 2 videos"
    );
}

#[test]
fn test_selecting_photos() {
    let visible: Vec<_> = (0..5).map(|_| ImageId::new()).collect();
    let mut selection = PhotoSelection::default();
    let none = egui::Modifiers::NONE;
    let selected = |selection: &PhotoSelection| -> Vec<usize> {
        (0..5)
            .filter(|i| selection.ids.contains(&visible[*i]))
            .collect()
    };

    selection.click(&visible, visible[1], none);
    selection.click(&visible, visible[3], egui::Modifiers::SHIFT);
    assert_eq!(selected(&selection), [1, 2, 3]);
    selection.click(&visible, visible[0], egui::Modifiers::SHIFT);
    assert_eq!(selected(&selection), [0, 1]);
    selection.click(&visible, visible[4], egui::Modifiers::COMMAND);
    selection.click(&visible, visible[0], egui::Modifiers::COMMAND);
    assert_eq!(selected(&selection), [1, 4]);
    selection.retain(&visible[..2]);
    assert_eq!(selected(&selection), [1]);
    selection.click(&visible, visible[2], none);
    assert_eq!(selected(&selection), [2]);
}

/// The order is used for everything that shows one photo after another, and the next photo is the one
/// that is next on the screen.
#[test]
fn test_showing_photos_in_another_order() {
    let catalog = Catalog::in_memory().unwrap();
    let ids = [(1, "b.jpg"), (5, "c.jpg"), (3, "a.jpg")].map(|(rating, name)| {
        let mut image = ImageRef::new(name.into(), 60, 40, ImageFormat::Jpeg, name.into());
        image.rating = rating;
        catalog.insert_image(&image).unwrap();
        image.id
    });
    let [b, c, a] = ids;
    let dir = tempfile::tempdir().unwrap();
    let thumbnails = Thumbnails::new(dir.path().to_path_buf());
    let mut view = LibraryView::new(ThumbnailTextures::new(thumbnails));
    view.reload(&catalog).unwrap();
    let order = |key| PhotoOrder {
        key,
        is_reversed: false,
    };

    view.show_in_order(order(SortKey::FileName));
    assert_eq!(view.visible, [a, b, c]);
    assert_eq!(view.photos, view.visible);
    assert!(!view.scroll_to_current);

    view.select_photo(b);
    view.scroll_to_current = false;
    view.show_in_order(order(SortKey::Rating));
    assert_eq!(view.visible, [c, a, b]);
    assert_eq!(view.selected(), [b]);
    assert!(view.scroll_to_current);
    assert_eq!(view.neighbor(Some(b), -1), Some(a));

    // Rating one photo after another: each stays where it is, and the next one is beside it.
    view.select_photo(a);
    view.library.set_rating(&catalog, &[a], 0).unwrap();
    view.refresh();
    assert_eq!(view.visible, [c, a, b]);
    assert_eq!(view.neighbor(Some(a), 1), Some(b));
    // The same order again sorts them.
    view.show_in_order(order(SortKey::Rating));
    assert_eq!(view.visible, [c, b, a]);
    assert_eq!(view.selected(), [a]);

    // So does another filter, and undo brings a photo back to its place.
    view.filter.min_rating = 1;
    view.refresh();
    assert_eq!(view.visible, [c, b]);
    view.library.set_rating(&catalog, &[c], 0).unwrap();
    view.refresh();
    assert_eq!(view.visible, [b]);
    view.library.undo(&catalog).unwrap();
    view.refresh();
    assert_eq!(view.visible, [c, b]);

    // New photos are where they belong.
    let mut new = ImageRef::new("d.jpg".into(), 60, 40, ImageFormat::Jpeg, "d".into());
    new.rating = 3;
    catalog.insert_image(&new).unwrap();
    view.reload(&catalog).unwrap();
    assert_eq!(view.visible, [c, new.id, b]);
}

#[test]
fn removed_photos_stay_hidden_when_a_stale_grid_is_rebuilt() {
    let mut visible: Vec<_> = (0..3).map(|_| ImageId::new()).collect();
    let removed = visible[1];
    let pending = HashSet::from([removed]);
    let mut selection = PhotoSelection {
        ids: visible.iter().copied().collect(),
        current: Some(removed),
    };

    remove_from_grid(&mut visible, &mut selection, &[removed]);
    for _ in 0..2 {
        // A refresh from the stale model can append the ID again.
        visible.push(removed);
        selection.ids.insert(removed);
        selection.current = Some(removed);
        retain_pending_removals(&mut visible, &pending);
        selection.retain(&visible);
        assert!(!visible.contains(&removed));
        assert!(!selection.ids.contains(&removed));
        assert_eq!(selection.current, None);
    }
}

#[test]
fn failed_reload_remains_outdated_for_a_later_retry() {
    let mut is_outdated = false;
    let mut pending = HashSet::from([ImageId::new()]);
    assert!(
        finish_reload(
            &mut is_outdated,
            &mut pending,
            Err(ServiceError::PhotoMissing),
        )
        .is_err()
    );
    assert!(is_outdated);
    assert!(!pending.is_empty());

    finish_reload(&mut is_outdated, &mut pending, Ok(())).unwrap();
    assert!(!is_outdated);
    assert!(pending.is_empty());
}

#[test]
fn trash_confirmation_explains_scope_and_recovery() {
    let localization = Localizer::bootstrap();
    let args = MessageArgs::new().with("note-kind", "zero");
    let text = localization.format(MessageId::LibraryTrashText, &args);
    for expected in [
        "OS trash/recycle bin",
        "not permanently erased",
        "XMP sidecars",
        "RAW+JPEG",
        "cannot undo",
        "clears library undo/redo history",
        "Recover through the OS",
    ] {
        assert!(text.contains(expected), "missing {expected:?}");
    }
    // The note about others is part of the same message.
    let args = MessageArgs::new().with("note-kind", "told");
    let text = localization.format(MessageId::LibraryTrashText, &args);
    assert!(
        text.ends_with(" Others with a shared project are told, and their files stay as well.")
    );
}

#[test]
fn trash_status_distinguishes_partial_success() {
    let localization = Localizer::bootstrap();
    let text = |removed, failed, files| {
        let args = trash_args(removed, failed, files, None);
        localization.format(MessageId::StatusTrash, &args.as_args())
    };
    assert_eq!(text(2, 0, 4), "Moved 2 photos to the trash (4 files)");
    assert_eq!(text(1, 2, 3), "Moved 1 photo to the trash; 2 photos failed");
    assert_eq!(
        text(0, 1, 0),
        "No photos removed from the library; 1 photo failed"
    );
    let problem = TrashProblem::Raw("permission denied".to_string());
    let args = trash_args(1, 1, 2, Some(&problem));
    assert_eq!(
        localization.format(MessageId::StatusTrash, &args.as_args()),
        "Moved 1 photo to the trash; 1 photo failed: permission denied"
    );
}

#[test]
fn trash_report_includes_files_already_moved() {
    let localization = Localizer::bootstrap();
    let failure = TrashFailure {
        ids: Vec::new(),
        path: "/photos/a.jpg".into(),
        reason: TrashProblem::Raw("permission denied".to_string()),
        moved: vec!["/photos/a.jpg.xmp".into()],
    };
    let text = trash_failure_text(&failure, &localization);
    assert_eq!(
        text,
        "/photos/a.jpg\nTechnical details: permission denied\nAlready moved to trash:\n• /photos/a.jpg.xmp"
    );
    let failure = TrashFailure {
        moved: Vec::new(),
        ..failure
    };
    assert_eq!(
        trash_failure_text(&failure, &localization),
        "/photos/a.jpg\nTechnical details: permission denied"
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn trash_problem_messages_are_byte_identical_to_previous_english() {
    let localization = Localizer::bootstrap();
    let path = std::path::PathBuf::from("/photos/a.jpg");
    let other = std::path::PathBuf::from("/photos/b.jpg");
    let sidecar = std::path::PathBuf::from("/photos/a.jpg.xmp");

    let format_problem = |problem: &TrashProblem| {
        let problem_args = crate::app::trash_problem_args(problem);
        let args = MessageArgs::new()
            .with("problem-kind", problem_args.key)
            .with("problem-path", problem_args.path.as_str())
            .with("problem-other", problem_args.other.as_str())
            .with("problem-catalog-id", problem_args.catalog_id.as_str())
            .with(TECHNICAL_DETAILS, problem_args.details.as_str());
        localization.format(MessageId::TrashProblemText, &args)
    };

    let cases: Vec<(TrashProblem, &str)> = vec![
        (
            TrashProblem::RefreshFailed {
                error: "db locked".into(),
            },
            "Files were moved, but refreshing the library failed: db locked",
        ),
        (
            TrashProblem::RecheckPhotoFailed {
                error: "db locked".into(),
            },
            "Could not recheck the photo before processing: db locked",
        ),
        (
            TrashProblem::ChangedBeforeProcessing,
            "The catalog or files changed before processing. Its entries were kept; retry the trash action",
        ),
        (
            TrashProblem::CatalogChangedDuringMove,
            "The catalog changed while files were being moved. Its entries were kept; no further files were moved",
        ),
        (
            TrashProblem::RecheckCatalogFailed {
                error: "db locked".into(),
            },
            "Could not recheck the catalog while files were being moved: db locked. Its entries were kept; no further files were moved",
        ),
        (
            TrashProblem::MoveFailed {
                path: path.clone(),
                error: "permission denied".into(),
            },
            "Could not move /photos/a.jpg to the trash: permission denied",
        ),
        (
            TrashProblem::CatalogChangedRetry,
            "The catalog changed while files were being moved. Its entries were kept; retry the trash action",
        ),
        (
            TrashProblem::CatalogRemoveFailed {
                error: "db locked".into(),
            },
            "Files were moved to the trash, but removing the catalog entries failed: db locked",
        ),
        (
            TrashProblem::SameFileAsCompanion,
            "The original and its companion are the same file",
        ),
        (
            TrashProblem::CompareCompanionFailed {
                error: "io error".into(),
            },
            "Could not compare the original and its companion: io error",
        ),
        (
            TrashProblem::InspectSidecarsFailed {
                path: path.clone(),
                error: "io error".into(),
            },
            "Could not inspect sidecars for /photos/a.jpg: io error",
        ),
        (
            TrashProblem::SidecarCatalogedAsPhoto {
                sidecar: sidecar.clone(),
                photo: other.clone(),
            },
            "Sidecar /photos/a.jpg.xmp is also cataloged as photo /photos/b.jpg",
        ),
        (
            TrashProblem::CheckSidecarCatalogedFailed {
                sidecar: sidecar.clone(),
                error: "io error".into(),
            },
            "Could not check whether sidecar /photos/a.jpg.xmp is cataloged: io error",
        ),
        (
            TrashProblem::CheckSidecarOwnershipFailed {
                path: path.clone(),
                error: "io error".into(),
            },
            "Could not check sidecar ownership for /photos/a.jpg: io error",
        ),
        (
            TrashProblem::SidecarShared {
                sidecar: sidecar.clone(),
                other: other.clone(),
            },
            "Sidecar /photos/a.jpg.xmp is also used by /photos/b.jpg; select every photo that shares it",
        ),
        (
            TrashProblem::FileShared {
                path: path.clone(),
                other: other.clone(),
                catalog_id: "42".into(),
            },
            "/photos/a.jpg is also used by /photos/b.jpg (catalog ID 42). Select every virtual copy and reference before moving it to trash",
        ),
        (
            TrashProblem::NotRegularFile { path: path.clone() },
            "/photos/a.jpg is not a regular file",
        ),
        (
            TrashProblem::FileMissing { path: path.clone() },
            "/photos/a.jpg is missing",
        ),
        (
            TrashProblem::FileInaccessible {
                path: path.clone(),
                error: "permission denied".into(),
            },
            "/photos/a.jpg cannot be accessed: permission denied",
        ),
        (
            TrashProblem::CheckSharedFailed {
                path: path.clone(),
                error: "io error".into(),
            },
            "Could not check whether /photos/a.jpg is shared: io error",
        ),
        (
            TrashProblem::DuplicatePathInPlan { path: path.clone() },
            "/photos/a.jpg has more than one path in the delete plan; no file was moved for the affected units",
        ),
        (
            TrashProblem::SameFileCheckFailed {
                first: path.clone(),
                second: other.clone(),
                error: "io error".into(),
            },
            "Could not check whether /photos/a.jpg and /photos/b.jpg are the same file: io error; no file was moved for the affected units",
        ),
        (TrashProblem::Raw("raw diagnostic".into()), "raw diagnostic"),
    ];

    for (problem, expected) in cases {
        // TrashProblemText includes the "Technical details: " prefix that the
        // previous TechnicalDetails wrapper added at the refresh-error display.
        let prefixed = format!("Technical details: {expected}");
        assert_eq!(format_problem(&problem), prefixed, "key: {}", problem.key());
        // The Display impl must also be byte-identical.
        assert_eq!(
            problem.to_string(),
            expected,
            "Display key: {}",
            problem.key()
        );
    }
}

#[test]
fn trash_wrapper_messages_are_byte_identical_for_structured_variants() {
    let localization = Localizer::bootstrap();

    // A structured variant with path and error payloads.
    let problem = TrashProblem::MoveFailed {
        path: "/photos/a.jpg".into(),
        error: "permission denied".into(),
    };
    let expected_reason = "Could not move /photos/a.jpg to the trash: permission denied";
    assert_eq!(problem.to_string(), expected_reason);

    // StatusTrash with the problem as details.
    let args = trash_args(1, 1, 2, Some(&problem));
    assert_eq!(
        localization.format(MessageId::StatusTrash, &args.as_args()),
        format!("Moved 1 photo to the trash; 1 photo failed: {expected_reason}")
    );

    // LibraryTrashFailure with the problem as the reason.
    let failure = TrashFailure {
        ids: Vec::new(),
        path: "/photos/a.jpg".into(),
        reason: problem.clone(),
        moved: vec!["/photos/a.jpg.xmp".into()],
    };
    assert_eq!(
        trash_failure_text(&failure, &localization),
        format!(
            "/photos/a.jpg\nTechnical details: {expected_reason}\nAlready moved to trash:\n• /photos/a.jpg.xmp"
        )
    );

    // LibrarySignTrashProblem with the problem.
    let problem_args = crate::app::trash_problem_args(&problem);
    let args = MessageArgs::new()
        .with("problem-kind", problem_args.key)
        .with("problem-path", problem_args.path.as_str())
        .with("problem-other", problem_args.other.as_str())
        .with("problem-catalog-id", problem_args.catalog_id.as_str())
        .with(TECHNICAL_DETAILS, problem_args.details.as_str());
    assert_eq!(
        localization.format(MessageId::LibrarySignTrashProblem, &args),
        format!("Somebody removed photos for everyone, but {expected_reason}")
    );

    // ErrorReceivedNotDeleted with the problem.
    let args = MessageArgs::new()
        .with("count", 1usize)
        .with("problem-kind", problem_args.key)
        .with("problem-path", problem_args.path.as_str())
        .with("problem-other", problem_args.other.as_str())
        .with("problem-catalog-id", problem_args.catalog_id.as_str())
        .with(TECHNICAL_DETAILS, problem_args.details.as_str());
    assert_eq!(
        localization.format(MessageId::ErrorReceivedNotDeleted, &args),
        format!("1 photo could not be deleted and stay in the library: {expected_reason}")
    );
}
