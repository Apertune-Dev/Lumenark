use chrono::{NaiveDate, NaiveDateTime};
use lumenark_core::ImageFormat;
use lumenark_services::{ImportCandidate, SimilarNewPhoto};

use super::*;
use crate::import::view::{Click, ImportView};

fn time(second: u32) -> Option<NaiveDateTime> {
    NaiveDate::from_ymd_opt(2026, 5, 1)?.and_hms_opt(12, 0, second)
}

/// Photo, content, and second.
type Photo = (usize, usize, Option<u32>);

fn group(photos: &[Photo]) -> Vec<SimilarNewPhoto> {
    let photos = photos.iter().map(|&(index, content, second)| {
        let same = photos.iter().filter(|photo| photo.1 == content);
        SimilarNewPhoto {
            index,
            content,
            has_same_content: same.count() > 1,
            captured_at: second.and_then(time),
            is_sharpest: false,
        }
    });
    photos.collect()
}

/// Eight photos. A burst of 1, 2 and 4, and two identical files 5 and 6.
fn list() -> PhotoList {
    let candidates = (0..8).map(|index| ImportCandidate {
        path: format!("{index}.x").into(),
        companion: None,
        format: if index == 4 {
            ImageFormat::Png
        } else {
            ImageFormat::Jpeg
        },
        is_imported: Some(false),
        matches: Vec::new(),
    });
    let mut list = PhotoList::new(candidates.collect(), false);
    list.use_stacks(true);
    list.set_groups(vec![
        group(&[(1, 1, Some(1)), (2, 2, Some(2)), (4, 4, Some(4))]),
        group(&[(5, 5, None), (6, 5, None)]),
    ]);
    list
}

#[test]
fn test_reasons() {
    let kind = |photos: &[Photo]| {
        let groups = vec![group(photos)];
        let mut list = list();
        list.set_groups(groups);
        let members: Vec<_> = photos.iter().map(|photo| photo.0).collect();
        Kind::new(&list.groups[0], &members)
    };
    assert_eq!(kind(&[(0, 0, None), (1, 0, None)]), Kind::Identical);
    // The order in a group is not that of the times.
    let burst = [(0, 0, Some(5)), (1, 1, Some(1)), (2, 2, Some(3))];
    assert_eq!(kind(&burst), Kind::Burst(4));
    let pause = [(0, 0, Some(1)), (1, 1, Some(2)), (2, 2, Some(9))];
    assert_eq!(kind(&pause), Kind::Similar);
    let same = [(0, 0, Some(1)), (1, 1, Some(1))];
    assert_eq!(kind(&same), Kind::SameTime);
    // A photo without a time could be from any day.
    let unknown = [(0, 0, Some(1)), (1, 1, None), (2, 2, Some(2))];
    assert_eq!(kind(&unknown), Kind::Similar);
}

#[test]
fn test_stacks_replace_their_photos() {
    use Cell::{Photo, Stack};

    let mut list = list();
    let stacked = [Photo(0), Stack(0), Photo(3), Stack(1), Photo(7)];
    assert_eq!(list.stacks.cells, stacked);
    assert_eq!(list.selected().count(), 8, "closed stacks are imported");

    // Without its hidden photo, or without any other one.
    list.toggle_stack(1);
    list.show_format(Some(ImageFormat::Png));
    assert_eq!(list.stacks.cells, [Photo(4)]);
    assert_eq!(list.stacks.open, None);
    list.show_format(None);
    assert_eq!(list.stacks.cells, stacked);

    list.toggle_stack(0);
    list.toggle_stack(1);
    assert_eq!(list.stacks.open, Some(1));
    assert!(list.close_stack() && !list.close_stack());
    list.use_stacks(false);
    assert_eq!(list.stacks.cells, (0..8).map(Photo).collect::<Vec<_>>());
    assert!(list.new_badge(1, &Localizer::bootstrap()).is_some());
}

#[test]
fn test_ranges_contain_closed_stacks() {
    let mut list = list();
    assert_eq!(list.range(3, 0).unwrap(), [0, 1, 2, 4, 3]);
    assert_eq!(list.range(4, 2).unwrap(), [2, 4]);
    // One is in a stack, and the other one is not.
    assert_eq!(list.range(0, 2), None);
    assert_eq!(list.range(2, 0), None);
    list.use_stacks(false);
    assert_eq!(list.range(0, 2).unwrap(), [0, 1, 2]);
}

#[test]
fn test_how_many_photos_are_imported() {
    let mut list = list();
    assert_eq!((list.imported_of(0), list.imported_of(1)), (3, 1));
    assert_eq!(list.skipped_identical(), 1);
    assert_eq!(list.decided_groups(), (2, 0));

    list.keep_all(1);
    assert_eq!((list.imported_of(1), list.skipped_identical()), (2, 0));
    assert_eq!(list.kept_identical().count(), 2);
    assert_eq!(list.decided_groups(), (2, 1));

    // Also photos that the user skipped before.
    list.items[1].is_selected = false;
    list.items[4].is_selected = false;
    assert_eq!(list.imported_of(0), 1);
    list.keep_all(0);
    assert_eq!((list.imported_of(0), list.decided_groups()), (3, (2, 2)));
    assert_eq!(list.kept_together().len(), 2);
}

#[test]
fn test_open_stack_is_below_its_row() {
    let mut list = list();
    // Two photos in a row, so that the stack 1 is in the second one.
    let layout = |list: &PhotoList| StackLayout::new(list, 250.0, 120.0);
    let closed = layout(&list);
    assert_eq!(closed.grid.columns, 2);
    list.toggle_stack(1);
    let open = layout(&list);
    let panel = open.panel.as_ref().unwrap();
    assert_eq!((panel.next_row, panel.members.len()), (2, 2));
    assert_eq!(panel.grid.columns, 2);

    let rect = |layout: &StackLayout, position| layout.rect(egui::Pos2::ZERO, position);
    assert_eq!(rect(&open, 3), rect(&closed, 3));
    let area = open.panel_rect(egui::Pos2::ZERO, panel);
    assert!(area.top() >= rect(&open, 3).bottom());
    assert!(area.bottom() <= rect(&open, 4).top());
    assert_eq!(open.height(), closed.height() + panel.height());

    let view = |top, bottom| Rect::from_min_max(pos2(0.0, top), pos2(250.0, bottom));
    assert_eq!(open.shown(view(0.0, open.height())), [0, 1, 2, 3, 4]);
    let above_panel = view(0.0, area.top() - 10.0);
    assert_eq!(open.shown(above_panel), [0, 1, 2, 3]);
    assert_eq!(open.shown(view(area.bottom(), open.height())), [4]);
    let inside = view(area.top() + 1.0, area.bottom() - 9.0);
    assert!(open.shown(inside).is_empty());
}

/// Render the grid as the import view does, with the pointer at `at`, and with a click there. Returns what
/// the user wants to see instead.
fn show(
    ctx: &egui::Context,
    view: &mut ImportView,
    at: egui::Pos2,
    clicks: bool,
) -> Option<Comparison> {
    show_after(ctx, view, at, clicks, 0.02)
}

/// The same after a pause in seconds.
fn show_after(
    ctx: &egui::Context,
    view: &mut ImportView,
    at: egui::Pos2,
    clicks: bool,
    pause: f64,
) -> Option<Comparison> {
    let mut time = ctx.input(|i| i.time) + pause;
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let mut frames = vec![vec![egui::Event::PointerMoved(at)]];
    if clicks {
        frames.extend([vec![button(true)], vec![button(false)]]);
    }
    let mut compared = None;
    for events in frames {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(850.0, 900.0))),
            events,
            time: Some(time),
            ..Default::default()
        };
        time += 0.02;
        let mut output = ctx.run_ui(input, |ui| {
            compared = view
                .ui_grid(ui, 200.0, &Localizer::bootstrap())
                .or(compared);
        });
        output.textures_delta.clear();
        for shape in &output.shapes {
            if let egui::Shape::Text(text) = &shape.shape {
                let text = text.galley.text();
                assert!(!text.contains("widget ID"), "{text}");
            }
        }
    }
    compared
}

#[test]
fn test_double_clicks_open_photos_large() {
    let mut view = ImportView::default();
    view.photos = list();
    // The cells are photo 0, the burst, photo 3, and the identical files.
    let layout = StackLayout::new(&view.photos, 850.0, 200.0);
    let cells = [0, 1].map(|position| layout.rect(egui::Pos2::ZERO, position));
    let selected = |view: &ImportView| view.photos.selected().count();
    for (cell, photo) in cells.into_iter().zip([0, 1]) {
        // Each one has no earlier clicks.
        let ctx = egui::Context::default();
        show(&ctx, &mut view, cell.center(), false);
        assert!(show(&ctx, &mut view, cell.center(), true).is_none());
        let opened = show(&ctx, &mut view, cell.center(), true);
        assert!(matches!(opened, Some(Comparison::Large(index)) if index == photo));
        // Nothing else changed.
        assert_eq!((selected(&view), view.photos.stacks.open), (8, None));

        let ctx = egui::Context::default();
        let glass = mark_area(cell).right_center() + vec2(15.0, 7.0);
        show(&ctx, &mut view, glass, false);
        let opened = show(&ctx, &mut view, glass, true);
        assert!(matches!(opened, Some(Comparison::Large(index)) if index == photo));
        assert_eq!((selected(&view), view.photos.stacks.open), (8, None));
    }
    // The first click closes the stack above, so the second one is on another photo.
    view.photos.toggle_stack(0);
    let click = |photo, stack| GridClick { photo, stack };
    let at = |time, x| Click {
        time,
        position: egui::pos2(x, 0.0),
    };
    let photos = &mut view.photos;
    photos.follow_click(click(5, Some(1)), false, at(1.0, 0.0));
    assert_eq!(photos.follow_double_click(at(1.2, 1.0)), Some(5));
    assert_eq!(
        (photos.selected().count(), photos.stacks.open),
        (8, Some(0))
    );
    // Too late, or somewhere else.
    for second in [at(9.0, 0.0), at(1.2, 50.0)] {
        photos.follow_click(click(7, None), false, at(1.0, 0.0));
        assert_eq!(photos.follow_double_click(second), None);
    }
    photos.toggle_stack(0);

    // An open stack shows its first photo twice.
    let ctx = egui::Context::default();
    show(&ctx, &mut view, cells[1].center(), false);
    show(&ctx, &mut view, cells[1].center(), true);
    assert_eq!(view.photos.stacks.open, Some(0));
    show(&ctx, &mut view, cells[1].center(), false);
}

#[test]
fn test_second_click_on_a_button_opens_the_photo_large() {
    let mut view = ImportView::default();
    view.photos = list();
    let layout = StackLayout::new(&view.photos, 850.0, 200.0);
    let mark = mark_area(layout.rect(egui::Pos2::ZERO, 1));
    // The stack is a bit below its cell, and its mark is a button.
    let mark = mark.center() + vec2(0.0, EDGES);
    let ctx = egui::Context::default();
    show(&ctx, &mut view, mark, false);
    // Photo 7 was there at the first click, before the grid moved.
    let click = GridClick {
        photo: 7,
        stack: None,
    };
    let at = Click {
        time: 0.0,
        position: mark,
    };
    show(&ctx, &mut view, mark, true);
    let is_selected = view.photos.items[1].is_selected;
    view.photos.follow_click(click, false, at);
    let opened = show(&ctx, &mut view, mark, true);
    assert!(matches!(opened, Some(Comparison::Large(7))));
    assert!(view.photos.items[7].is_selected);
    assert_eq!(view.photos.items[1].is_selected, is_selected);
}

#[test]
fn test_slow_double_clicks() {
    let mut view = ImportView::default();
    view.photos = list();
    let layout = StackLayout::new(&view.photos, 850.0, 200.0);
    let stack = layout.rect(egui::Pos2::ZERO, 1).center();
    let ctx = egui::Context::default();
    // Slower than egui waits, but not slower than many people click.
    show(&ctx, &mut view, stack, true);
    let opened = show_after(&ctx, &mut view, stack, true, 0.35);
    assert!(matches!(opened, Some(Comparison::Large(1))));
    assert_eq!(view.photos.stacks.open, None);
    // Two clicks open the stack and close it again.
    show_after(&ctx, &mut view, stack, true, 1.0);
    assert_eq!(view.photos.stacks.open, Some(0));
    assert!(show_after(&ctx, &mut view, stack, true, 1.0).is_none());
    assert_eq!(view.photos.stacks.open, None);
}
