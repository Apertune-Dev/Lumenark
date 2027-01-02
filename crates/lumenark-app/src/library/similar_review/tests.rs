use lumenark_catalog::KeptGroup;
use lumenark_services::{PerceptualHashReport, SimilarPhoto};

use super::*;

fn review(sizes: &[usize]) -> SimilarReview {
    let groups = sizes.iter().map(|size| SimilarGroup {
        photos: (0..*size)
            .map(|_| SimilarPhoto {
                id: ImageId::new(),
                has_same_content: false,
                was_kept: false,
            })
            .collect(),
    });
    let found = SimilarSearch {
        found: Some(FoundSimilar {
            groups: groups.collect(),
            kept: 0,
        }),
        hashes: PerceptualHashReport::default(),
        first_hints: None,
        finds_faces: true,
        count: 10,
    };
    SimilarReview::new(found).unwrap()
}

fn id(review: &SimilarReview, group: usize, member: usize) -> ImageId {
    review.groups[group].members[member].id
}

fn applied_text(decisions: &Decisions) -> String {
    let localization = Localizer::bootstrap();
    let args = decision_args(decisions);
    localization.format(MessageId::StatusSimilarApplied, &args)
}

#[test]
fn test_going_through_all_groups() {
    let mut review = review(&[3, 2, 3]);
    review.groups[1].keep(1);
    review.groups[2].keep(1);
    let mut all = vec![review.shown];
    while let Some(next) = review.neighbor(true) {
        review.show(next);
        all.push(next);
    }
    assert_eq!(all, [(0, 1), (0, 2), (1, 0), (2, 0), (2, 2)]);
    while let Some(previous) = review.neighbor(false) {
        assert_eq!(all.pop(), Some(review.shown));
        review.show(previous);
    }
    assert_eq!(all, [(0, 1)]);
}

#[test]
fn test_decisions() {
    let mut review = review(&[4, 2]);
    // Nothing happens without a decision.
    assert_eq!(review.decisions(), Decisions::default());
    assert!(review.may_close());

    review.groups[0].choose(1, Choice::Replace);
    review.groups[0].choose(2, Choice::Replace);
    review.groups[0].choose(3, Choice::Skip);
    review.groups[1].choose(1, Choice::Skip);
    let ids = |group, member| id(&review, group, member);
    let expected = Decisions {
        replaced: vec![(ids(0, 0), ids(0, 2))],
        removed: vec![ids(0, 3), ids(1, 1)],
        kept: Vec::new(),
    };
    assert_eq!(review.decisions(), expected);
    assert_eq!(
        applied_text(&expected),
        "Similar photos: 1 replaced, 2 removed"
    );
    assert!(!review.may_close());

    // The photo that stays is never removed.
    review.groups[0].keep(3);
    let removed = vec![id(&review, 1, 1)];
    assert_eq!(review.decisions().removed, removed);
    assert!(review.decisions().replaced.is_empty());
}

#[test]
fn test_kept_photos() {
    let mut review = review(&[5, 2]);
    review.groups[0].members[4].was_kept = true;
    review.groups[0].choose(1, Choice::Skip);
    review.groups[0].choose(2, Choice::KeepBoth);
    // The same choice again takes it back.
    review.groups[1].choose(1, Choice::KeepBoth);
    review.groups[1].choose(1, Choice::KeepBoth);
    let ids = |group, member| id(&review, group, member);
    let kept = |photos| KeptGroup {
        photos,
        earlier: vec![ids(0, 4)],
    };
    let decisions = review.decisions();
    assert_eq!(decisions.kept, [kept(vec![ids(0, 0), ids(0, 2)])]);
    assert_eq!(
        applied_text(&decisions),
        "Similar photos: 1 removed, 1 kept"
    );
    let all = kept(vec![ids(0, 0), ids(0, 2), ids(0, 3)]);

    review.groups[0].choose_rest(Choice::KeepBoth);
    assert!(review.groups[0].open().next().is_none());
    assert_eq!(review.decisions().kept, [all]);
    assert_eq!(review.decisions().len(), 3);

    // The photo that could not be removed is the only one left of the group.
    let done = review.forget_kept();
    assert_eq!(done.len(), 3);
    assert!(review.forget_removed(|id| !done.contains(&id)));
    assert_eq!(review.groups[0].members.len(), 2);
    assert_eq!(review.decisions().len(), 1);
}

/// New photos of a burst come first, and earlier decisions alone are nothing to apply.
#[test]
fn test_photos_that_were_kept_before() {
    let mut review = review(&[4]);
    for member in [0, 1, 2] {
        review.groups[0].members[member].was_kept = true;
    }
    assert_eq!(review.groups[0].first(), 3);
    assert_eq!(review.decisions(), Decisions::default());
    review.groups[0].members[3].was_kept = true;
    assert_eq!(review.groups[0].first(), 1);
    assert!(review.groups[0].open().next().is_none());
}

#[test]
fn test_removed_photos_are_left_out() {
    let mut review = review(&[2, 3, 2]);
    review.groups[1].keep(2);
    review.groups[1].choose(1, Choice::Skip);
    let kept = id(&review, 1, 2);
    review.show((2, 1));
    let gone = [id(&review, 0, 1), id(&review, 1, 1)];
    assert!(review.forget_removed(|id| !gone.contains(&id)));
    assert_eq!(review.groups.len(), 2);
    assert_eq!(review.groups[0].members[review.groups[0].kept].id, kept);
    assert_eq!(review.shown, (1, 1));

    // If the photo that stays is gone, no decision about it is left.
    review.groups[0].choose(0, Choice::Skip);
    assert!(review.forget_removed(|id| id != kept));
    assert_eq!(review.groups.len(), 1);
    assert_eq!(review.decisions(), Decisions::default());
    assert!(!review.forget_removed(|_| false));
}

#[test]
fn test_each_decision_goes_on() {
    let mut review = review(&[4, 2]);
    review.decide(Decision::Choose(Choice::Skip));
    assert_eq!(review.shown, (0, 2));
    // The previous photo comes again after the others.
    review.decide(Decision::Better);
    assert_eq!((review.groups[0].kept, review.shown), (2, (0, 3)));
    review.decide(Decision::Choose(Choice::KeepBoth));
    assert_eq!(review.shown, (0, 0));
    // Taking a choice back does not go on.
    review.show((0, 3));
    review.decide(Decision::Choose(Choice::KeepBoth));
    assert_eq!(review.shown, (0, 3));
    assert_eq!(review.groups[0].open().collect::<Vec<_>>(), [0, 3]);
    review.decide(Decision::ChooseRest(Choice::Skip));
    assert_eq!(review.shown, (1, 1));
    let removed = [0, 1, 3].map(|member| id(&review, 0, member));
    assert_eq!(review.decisions().removed, removed);
    review.decide(Decision::Choose(Choice::KeepBoth));
    // Nothing is left to decide.
    assert_eq!(
        (review.shown, review.next_open(review.shown)),
        ((1, 1), None)
    );
}

#[test]
fn test_undo_until_the_choices_are_applied() {
    let mut review = review(&[3, 2]);
    let first = review.shown;
    review.decide(Decision::Choose(Choice::Replace));
    review.decide(Decision::Better);
    // The file was meant for the photo that stayed before.
    assert_eq!(review.decisions(), Decisions::default());
    review.decide(Decision::ChooseRest(Choice::Skip));
    assert_eq!(review.shown, (1, 1));
    review.undo();
    review.undo();
    assert_eq!((review.groups[0].kept, review.shown), (0, (0, 2)));
    assert_eq!(review.decisions().replaced.len(), 1);
    review.undo();
    assert_eq!((review.shown, review.decisions().len()), (first, 0));
    review.undo();
    assert_eq!(review.shown, first);

    review.decide(Decision::Choose(Choice::Skip));
    let gone = id(&review, 0, 1);
    assert!(review.forget_removed(|id| id != gone));
    review.undo();
    assert_eq!(review.groups[0].members.len(), 2);
    review.decide(Decision::Choose(Choice::KeepBoth));
    review.forget_kept();
    assert!(review.earlier.is_empty());
}

#[test]
fn test_keys() {
    let press = |review: &SimilarReview, key, modifiers| {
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
        let ctx = egui::Context::default();
        let mut actions = Actions::default();
        ctx.run_ui(input, |ui| {
            let read = read_keys(ui.ctx(), review);
            if read.decision.is_some() || read.next.is_some() || read.undoes || read.applies {
                actions = read;
            }
        })
        .textures_delta
        .clear();
        actions
    };
    let mut review = review(&[3, 2]);
    let none = Modifiers::NONE;
    for (key, decision) in [
        (Key::X, Decision::Choose(Choice::Skip)),
        (Key::Num1, Decision::Choose(Choice::Skip)),
        (Key::R, Decision::Choose(Choice::Replace)),
        (Key::Num2, Decision::Choose(Choice::Replace)),
        (Key::P, Decision::Choose(Choice::KeepBoth)),
        (Key::Num3, Decision::Choose(Choice::KeepBoth)),
        (Key::B, Decision::Better),
        (Key::Enter, Decision::ChooseRest(Choice::Skip)),
        (Key::A, Decision::ChooseRest(Choice::KeepBoth)),
        (Key::Num4, Decision::ChooseRest(Choice::KeepBoth)),
    ] {
        assert_eq!(
            press(&review, key, none).decision,
            Some(decision),
            "{key:?}"
        );
    }
    assert!(press(&review, Key::Z, Modifiers::COMMAND).undoes);
    assert_eq!(press(&review, Key::ArrowRight, none).next, Some((0, 2)));
    assert_eq!(press(&review, Key::ArrowDown, none).next, Some((1, 1)));

    // Enter goes on to other groups, and only then asks whether to apply the choices.
    review.groups[0].choose_rest(Choice::Skip);
    let enter = press(&review, Key::Enter, none);
    assert_eq!((enter.decision, enter.next), (None, Some((1, 1))));
    assert!(!enter.applies);
    review.groups[1].choose_rest(Choice::Skip);
    assert!(press(&review, Key::Enter, none).applies);
    assert!(!press(&review, Key::A, none).applies);
}

#[test]
fn test_best_photos_stay() {
    let best = |are_best: &[bool]| {
        let hint = |is_best: &bool| PhotoHint {
            is_best: *is_best,
            ..PhotoHint::default()
        };
        are_best.iter().map(hint).collect::<Vec<_>>()
    };
    let mut review = review(&[3, 3, 2, 2]);
    let ids = |review: &SimilarReview, group: usize| -> Vec<_> {
        let members = review.groups[group].members.iter();
        members.map(|member| member.id).collect()
    };
    let kept = |review: &SimilarReview| review.groups.iter().map(|g| g.kept).collect::<Vec<_>>();
    // The user may press a key right now, so the shown group stays as it is.
    let photos = ids(&review, 0);
    review.set_hints(&photos, best(&[false, true, true]));
    assert!(review.groups[0].members[1].hint.is_best);
    let photos = ids(&review, 1);
    review.set_hints(&photos, best(&[false, false, true]));
    assert_eq!(kept(&review), [0, 2, 0, 0]);
    // Nor does one that the user decided about.
    review.show((2, 1));
    review.decide(Decision::Choose(Choice::KeepBoth));
    let photos = ids(&review, 2);
    review.set_hints(&photos, best(&[false, true]));
    assert_eq!(kept(&review), [0, 2, 0, 0]);
    // Undo does not forget what was measured since.
    review.undo();
    assert!(review.groups[2].is_measured && review.groups[2].members[1].hint.is_best);
    assert!(!review.groups[2].is_touched);

    // A failure is not repeated, and a group with fewer photos is measured again.
    let photos = ids(&review, 3);
    review.set_hints(&photos, best(&[]));
    assert!(review.next_unmeasured().is_none());
    let gone = id(&review, 0, 2);
    assert!(review.forget_removed(|id| id != gone));
    review.show((0, 1));
    assert_eq!(review.next_unmeasured().unwrap().members.len(), 2);
    assert!(!review.groups[0].members[1].hint.is_best);
    // The result of the larger group comes too late.
    review.set_hints(&[gone], best(&[true]));
    assert!(!review.groups[0].is_measured);

    // Other hints are wanted, like after turning off those about faces.
    review.set_finds_faces(true);
    assert!(review.groups[2].is_measured);
    review.set_finds_faces(false);
    assert!(review.groups.iter().all(|group| !group.is_measured));
    assert_eq!(kept(&review), [0, 2, 0, 0], "what stays is the same");
}
