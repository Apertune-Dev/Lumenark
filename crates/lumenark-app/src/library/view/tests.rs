use super::removing::{remove_from_grid, trash_args, trash_failure_text};
use super::*;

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
        localization.format(MessageId::StatusTrash, &args)
    };
    assert_eq!(text(2, 0, 4), "Moved 2 photos to the trash (4 files)");
    assert_eq!(text(1, 2, 3), "Moved 1 photo to the trash; 2 photos failed");
    assert_eq!(
        text(0, 1, 0),
        "No photos removed from the library; 1 photo failed"
    );
    let args = trash_args(1, 1, 2, Some("permission denied"));
    assert_eq!(
        localization.format(MessageId::StatusTrash, &args),
        "Moved 1 photo to the trash; 1 photo failed: permission denied"
    );
}

#[test]
fn trash_report_includes_files_already_moved() {
    let localization = Localizer::bootstrap();
    let failure = TrashFailure {
        ids: Vec::new(),
        path: "/photos/a.jpg".into(),
        reason: "permission denied".into(),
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
