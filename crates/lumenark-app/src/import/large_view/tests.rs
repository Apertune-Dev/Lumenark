use lumenark_core::ImageFormat;
use lumenark_services::{ImportCandidate, LibraryMatch, MatchKind, SimilarNewPhoto, UsbCamera};

use super::*;

/// Photos 1 and 3 are similar. The library has photo 4, and uses the very file of photo 5.
fn list(only_new: bool) -> PhotoList {
    let candidates = (0..6).map(|index| ImportCandidate {
        path: index.to_string().into(),
        companion: None,
        format: ImageFormat::Jpeg,
        is_imported: Some(index > 3),
        matches: if index == 4 {
            vec![LibraryMatch {
                photo: "library/4".into(),
                kind: MatchKind::SameContent,
                can_replace: true,
            }]
        } else {
            Vec::new()
        },
    });
    let mut list = PhotoList::new(candidates.collect(), only_new);
    let group = [1, 3].map(|index| SimilarNewPhoto {
        index,
        content: index,
        has_same_content: false,
        captured_at: None,
        is_sharpest: false,
    });
    list.set_groups(vec![group.to_vec()]);
    list.use_stacks(true);
    list
}

fn is_imported(list: &PhotoList) -> Vec<bool> {
    list.items.iter().map(|item| !item.is_skipped()).collect()
}

#[test]
fn test_decide_about_one_photo_after_the_other() {
    let mut list = list(false);
    // Like in the grid, where both are in one stack.
    assert_eq!(list.in_order(), [0, 1, 3, 2, 4, 5]);
    let mut large = LargeView::new(0);
    assert!(large.decide(&mut list, false));
    assert_eq!(large.shown, 1);
    assert!(large.decide(&mut list, true));
    assert_eq!(large.shown, 3);
    assert!(large.decide(&mut list, false));
    assert_eq!(large.shown, 2);
    assert_eq!(is_imported(&list), [false, true, true, false, false, false]);
    // The user can change their mind.
    large.show(&list, 0);
    large.decide(&mut list, true);
    assert!(is_imported(&list)[0]);
}

#[test]
fn test_photos_that_the_library_has() {
    let mut list = list(false);
    let mut large = LargeView::new(4);
    // The user wants a second one.
    large.decide(&mut list, true);
    assert!(is_imported(&list)[4]);
    // There is nothing to import if the library uses this file. The last photo stays.
    assert!(large.decide(&mut list, true));
    assert_eq!(large.shown, 5);
    assert!(!is_imported(&list)[5] && !list.items[5].can_choose());
}

#[test]
fn test_replacing_a_photo_stays() {
    let mut list = list(false);
    list.choose(4, Choice::Replace, None);
    LargeView::new(4).decide(&mut list, true);
    assert_eq!(list.items[4].choice(), Choice::Replace);
}

#[test]
fn test_identical_new_files() {
    let mut list = list(false);
    let group = [1, 3].map(|index| SimilarNewPhoto {
        index,
        content: 1,
        has_same_content: true,
        captured_at: None,
        is_sharpest: false,
    });
    list.set_groups(vec![group.to_vec()]);
    // The import adds only one of them, unless the user wants both.
    assert!(list.is_added(1) && !list.is_added(3));
    let mut large = LargeView::new(3);
    large.decide(&mut list, true);
    assert!(list.is_added(1) && list.is_added(3));
    assert_eq!(list.kept_identical().count(), 2);
    large.show(&list, 1);
    large.decide(&mut list, false);
    assert!(!list.is_added(1) && list.is_added(3));
}

#[test]
fn test_a_decision_can_hide_the_photo() {
    let mut list = list(true);
    assert_eq!(list.in_order(), [0, 1, 3, 2]);
    list.choose(4, Choice::KeepBoth, None);
    let mut large = LargeView::new(4);
    assert!(large.decide(&mut list, false));
    assert_eq!((large.shown, list.in_order()), (2, vec![0, 1, 3, 2]));
}

#[test]
fn test_copies_that_are_needed_stay() {
    let mut copies = Copies::default();
    for index in 0..MAX_COPIES {
        assert_eq!(copies.file(index), LargeFile::Copying);
        copies.add(index, None);
        assert_eq!(copies.file(index), LargeFile::Missing);
    }
    assert_eq!(copies.need(&[0, 7, 2]), [7]);
    copies.add(7, None);
    copies.add(8, None);
    assert!(copies.contains(0) && copies.contains(2) && copies.contains(7));
    assert_eq!(copies.photos.len(), MAX_COPIES);
}

#[test]
fn test_photos_of_a_folder_need_no_copy() {
    let mut view = ImportView::default();
    view.photos = list(false);
    assert_eq!(view.large_file(1), LargeFile::Ready("1".into()));
    view.camera = Some(UsbCamera::default());
    assert_eq!(view.large_file(1), LargeFile::Copying);
    // Videos can be huge, and the app cannot show them.
    view.photos.items[1].candidate.format = ImageFormat::Video;
    assert_eq!(view.large_file(1), LargeFile::Missing);
}

#[test]
fn test_going_back_one_step_after_the_other() {
    let mut view = ImportView::default();
    view.photos = list(false);
    view.photos.toggle_stack(0);
    view.open(Comparison::Large(1), None);
    assert_eq!(view.shown(), Shown::Large);
    let large = view.large.take().unwrap();
    view.leave_large(large, true, Some(Comparison::New(1)), None);
    assert_eq!(view.shown(), Shown::New);
    assert!(view.go_back());
    assert_eq!(view.shown(), Shown::Large, "the user came from there");
    assert!(view.go_back());
    assert_eq!(view.shown(), Shown::Grid);
    assert!(view.go_back() && view.photos.stacks.open.is_none());
    assert!(!view.go_back(), "only the grid is left");
}

#[test]
fn test_the_grid_needs_no_copies() {
    let mut view = ImportView::default();
    view.photos = list(false);
    view.camera = Some(UsbCamera::default());
    view.open(Comparison::Large(1), None);
    view.request_large(vec![1, 3]);
    assert_eq!(view.shown(), Shown::Large);
    assert_eq!(view.copies.requested, [1, 3]);
    view.go_back();
    // Otherwise, the previews of the grid would wait for them.
    assert_eq!(view.shown(), Shown::Grid);
    assert!(view.copies.requested.is_empty());
}

#[test]
fn test_unplugged_cameras_send_no_copies() {
    let mut view = ImportView::default();
    view.photos = list(false);
    view.camera = Some(UsbCamera::default());
    assert_eq!(view.large_file(1), LargeFile::Copying);
    view.copies.end();
    assert_eq!(view.large_file(1), LargeFile::Missing);
}

#[test]
fn test_size_of_the_complete_file() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.jpg");
    std::fs::write(&path, [0; 1234]).unwrap();
    let ctx = egui::Context::default();
    let mut view = ImportView::default();
    view.photos = list(false);
    view.photos.items[1].candidate.path = path;
    let start = std::time::Instant::now();
    let mut size = None;
    while size.is_none() && start.elapsed().as_secs() < 60 {
        size = view.large_size(&ctx, 1);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(size, Some(1234));
    // The path of a photo on a camera is not one on disk.
    view.camera = Some(UsbCamera::default());
    assert_eq!(view.large_size(&ctx, 1), None);
}

#[test]
fn test_three_identical_new_files() {
    let three = || {
        let mut list = list(false);
        let group = [1, 2, 3].map(|index| SimilarNewPhoto {
            index,
            content: 1,
            has_same_content: true,
            captured_at: None,
            is_sharpest: false,
        });
        list.set_groups(vec![group.to_vec()]);
        list
    };
    let added = |list: &PhotoList| [1, 2, 3].map(|index| list.is_added(index));
    let mut list = three();
    assert_eq!(added(&list), [true, false, false]);
    list.choose_import(3, true);
    assert_eq!(added(&list), [true, false, true]);
    // The one that the user wants stays, and no other one takes the place.
    list.choose_import(1, false);
    assert_eq!(added(&list), [false, false, true]);

    let mut list = three();
    list.choose_import(1, false);
    assert_eq!(added(&list), [false, true, false]);
    list.choose_import(3, true);
    assert_eq!(added(&list), [false, true, true]);
}
