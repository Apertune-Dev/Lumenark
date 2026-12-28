use lumenark_core::ImageFormat;
use lumenark_services::{ImportCandidate, SimilarNewPhoto};

use super::*;

/// Groups of the photos 0 to 3, and of 5 and 6. Photo 4 is alone.
fn list() -> PhotoList {
    let candidates = (0..7).map(|index| ImportCandidate {
        path: index.to_string().into(),
        companion: None,
        format: ImageFormat::Jpeg,
        is_imported: Some(false),
        matches: Vec::new(),
    });
    let mut list = PhotoList::new(candidates.collect(), false);
    let group = |photos: std::ops::Range<usize>| {
        let photos = photos.map(|index| SimilarNewPhoto {
            index,
            content: index,
            has_same_content: false,
            captured_at: None,
            is_sharpest: false,
        });
        photos.collect()
    };
    list.set_groups(vec![group(0..4), group(5..7)]);
    list
}

fn selected(list: &PhotoList) -> Vec<String> {
    list.selected().map(ImportCandidate::name).collect()
}

#[test]
fn test_each_decision_goes_on_to_the_next_photo() {
    let mut list = list();
    let mut review = NewReview::new(&mut list, 0).unwrap();
    assert_eq!(review.shown, (0, 1));
    review.decide(&mut list, Decision::Skip);
    assert_eq!(review.shown, (0, 2));
    // Photo 2 is better, so the others are compared with it, and with photo 0 at the end.
    review.decide(&mut list, Decision::Best);
    assert_eq!((review.shown, list.groups[0].kept), ((0, 3), 2));
    review.decide(&mut list, Decision::Keep);
    assert_eq!(review.shown, (0, 0));
    assert_eq!(list.group_counts(0), [2, 1, 1]);
    review.decide(&mut list, Decision::Skip);
    assert_eq!(review.shown, (1, 6), "the next group");
    review.decide(&mut list, Decision::Keep);
    // Nothing is left, so the last photo stays.
    assert_eq!((review.shown, list.next_undecided((1, 6))), ((1, 6), None));
    assert_eq!(selected(&list), ["2", "3", "4", "5", "6"]);
    assert_eq!(list.kept_together().len(), 2);

    // The same decision again does not take it back.
    review.decide(&mut list, Decision::Keep);
    assert_eq!(list.group_counts(1), [2, 0, 0]);
}

#[test]
fn test_a_better_last_photo_is_not_compared_with_itself() {
    let mut list = list();
    let mut review = NewReview::new(&mut list, 5).unwrap();
    review.decide(&mut list, Decision::Keep);
    review.show((1, 6));
    list.choose_undecided(0, Choice::Skip);
    review.decide(&mut list, Decision::Best);
    assert_eq!((review.shown, list.groups[1].kept), ((1, 5), 6));
    assert!(list.to_compare().contains(&review.shown));
}

#[test]
fn test_the_rest_does_not_change_earlier_decisions() {
    let mut list = list();
    let mut review = NewReview::new(&mut list, 0).unwrap();
    review.decide(&mut list, Decision::Keep);
    review.decide(&mut list, Decision::SkipRest);
    assert_eq!(selected(&list), ["0", "1", "4", "5", "6"]);
    assert_eq!(review.shown, (1, 6));
    review.show((0, 2));
    review.decide(&mut list, Decision::KeepRest);
    assert_eq!(list.group_counts(0), [2, 2, 0], "nothing was undecided");
}

#[test]
fn test_undo_goes_back_to_the_photo() {
    let mut list = list();
    let mut review = NewReview::new(&mut list, 0).unwrap();
    for decision in [Decision::Skip, Decision::Best, Decision::SkipRest] {
        review.decide(&mut list, decision);
    }
    assert_eq!(selected(&list), ["2", "4", "5", "6"]);
    review.undo(&mut list);
    assert_eq!((review.shown, list.group_counts(0)), ((0, 3), [1, 1, 2]));
    review.undo(&mut list);
    assert_eq!((review.shown, list.groups[0].kept), ((0, 2), 0));
    review.undo(&mut list);
    review.undo(&mut list);
    assert_eq!(review.shown, (0, 1));
    assert_eq!(list.group_counts(0), [1, 0, 3]);
    assert_eq!(selected(&list).len(), 7);
}

#[test]
fn test_photos_and_groups_around() {
    let mut list = list();
    let all = list.to_compare();
    assert_eq!(photos_around(&all, (0, 1)), [None, Some((0, 2))]);
    assert_eq!(photos_around(&all, (0, 3)), [Some((0, 2)), Some((1, 6))]);
    assert_eq!(groups_around(&all, 0), [None, Some((1, 6))]);
    assert_eq!(groups_around(&all, 1), [Some((0, 1)), None]);
    // Zoom stays for photos of the same group.
    let mut review = NewReview::new(&mut list, 0).unwrap();
    review.shared_view.0 = 3.0;
    review.show((0, 2));
    assert_eq!(review.shared_view.0, 3.0);
    review.show((1, 6));
    assert_eq!(review.shared_view.0, 1.0);
}

#[test]
fn test_keys() {
    let list = list();
    let press = |photos: &PhotoList, shown, key, modifiers| {
        let ctx = egui::Context::default();
        let event = egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let input = egui::RawInput {
            events: vec![event],
            ..Default::default()
        };
        let mut actions = Actions::default();
        let mut output = ctx.run_ui(input, |ui| {
            read_keys(ui.ctx(), photos, &photos.to_compare(), shown, &mut actions);
        });
        output.textures_delta.clear();
        actions
    };
    let decision = |key| press(&list, (0, 1), key, Modifiers::NONE).decision;
    for (key, expected) in [
        (Key::X, Decision::Skip),
        (Key::Num3, Decision::Keep),
        (Key::B, Decision::Best),
        (Key::Enter, Decision::SkipRest),
        (Key::A, Decision::KeepRest),
    ] {
        assert_eq!(decision(key), Some(expected));
    }
    assert!(press(&list, (0, 1), Key::Z, Modifiers::COMMAND).undoes);
    let next = press(&list, (0, 2), Key::ArrowDown, Modifiers::NONE).next;
    assert_eq!(next, Some((1, 6)));

    // Without undecided photos, Enter goes on, and closes the comparison at the end.
    let mut list = list;
    list.choose_undecided(0, Choice::Skip);
    let enter = press(&list, (0, 1), Key::Enter, Modifiers::NONE);
    assert_eq!((enter.decision, enter.next), (None, Some((1, 6))));
    list.choose_undecided(1, Choice::Skip);
    assert!(press(&list, (1, 6), Key::Enter, Modifiers::NONE).closes);
    assert!(!press(&list, (1, 6), Key::A, Modifiers::NONE).closes);
}
