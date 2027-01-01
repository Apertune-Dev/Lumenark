//! Similar new photos as one stack in the grid of the import view. An open stack shows its photos below
//! its row. [`crate::import::similar`] compares them side by side.

use std::collections::BTreeMap;

use eframe::egui::{self, Align2, Color32, FontId, Rect, Sense, Vec2, pos2, vec2};

use crate::import::duplicates::Choice;
use crate::import::similar::NewGroup;
use crate::import::view::{
    Comparison, GridActions, Mark, PhotoList, mark_area, paint_item, ui_item, ui_large_button,
};
use crate::library::view::{FOOTER, GridLayout, paint_badge};
use crate::localization::{Localizer, MessageArgs, MessageId};

/// Photos of a burst follow each other in this time. Cameras store full seconds.
const MAX_BURST_GAP: i64 = 2;
/// Height of the title of an open stack.
const TITLE: f32 = 34.0;
/// Height of the edges that show that there are photos behind the first one.
const EDGES: f32 = 7.0;
/// Space around the photos of an open stack.
const PADDING: f32 = 8.0;

/// What a position of the grid shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cell {
    Photo(usize),
    /// The number of a group.
    Stack(usize),
}

/// How the grid shows similar photos.
#[derive(Default)]
pub(crate) struct Stacks {
    is_on: bool,
    pub cells: Vec<Cell>,
    pub open: Option<usize>,
    /// Whether the grid must show the open stack completely.
    scrolls_to_open: bool,
    /// The first photo on the screen, and how far it is below the top.
    top: Option<(usize, f32)>,
    /// Whether that photo must stay there, although other cells come before it now.
    keeps_top: bool,
}

/// What the photos of a stack have in common.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Identical,
    /// They were taken one after the other in this many seconds.
    Burst(i64),
    /// They have the same capture time, like copies, or photos of a fast burst.
    SameTime,
    Similar,
}

impl Kind {
    fn new(group: &NewGroup, members: &[usize]) -> Self {
        let photos = (group.photos.iter()).filter(|photo| members.contains(&photo.index));
        let mut contents: Vec<_> = photos.clone().map(|photo| photo.content).collect();
        contents.dedup();
        if contents.len() == 1 {
            return Self::Identical;
        }
        let times: Option<Vec<_>> = photos.map(|photo| photo.captured_at).collect();
        let mut times = times.unwrap_or_default();
        times.sort();
        let (Some(first), Some(last)) = (times.first(), times.last()) else {
            return Self::Similar;
        };
        let mut gaps = times.windows(2).map(|pair| pair[1] - pair[0]);
        match (*last - *first).num_seconds() {
            0 => Self::SameTime,
            seconds if gaps.all(|gap| gap.num_seconds() <= MAX_BURST_GAP) => Self::Burst(seconds),
            _ => Self::Similar,
        }
    }

    /// A few words for a small photo.
    fn label(self, localization: &Localizer) -> String {
        match self {
            Self::Identical => localization.text(MessageId::ImportStackIdentical),
            Self::Burst(seconds) => {
                let args = MessageArgs::new().with("seconds", seconds);
                localization.format(MessageId::ImportStackBurst, &args)
            }
            Self::SameTime => localization.text(MessageId::ImportStackSameTime),
            Self::Similar => localization.text(MessageId::ImportStackSimilar),
        }
    }

    fn title(self, count: usize, localization: &Localizer) -> String {
        let args = MessageArgs::new().with("count", count);
        let (id, args) = match self {
            Self::Identical => (MessageId::ImportStackTitleIdentical, args),
            Self::Burst(seconds) => (
                MessageId::ImportStackTitleBurst,
                args.with("seconds", seconds),
            ),
            Self::SameTime => (MessageId::ImportStackTitleSameTime, args),
            Self::Similar => (MessageId::ImportStackTitleSimilar, args),
        };
        localization.format(id, &args)
    }
}

impl Stacks {
    pub fn is_on(&self) -> bool {
        self.is_on
    }
}

impl PhotoList {
    /// Show similar photos as stacks, or as single photos.
    pub fn use_stacks(&mut self, is_on: bool) {
        if self.stacks.is_on != is_on {
            self.stacks.is_on = is_on;
            self.arrange();
            self.stacks.keeps_top = true;
        }
    }

    /// Find out what the grid shows, after the visible photos or the groups changed.
    pub fn arrange(&mut self) {
        let mut cells = Vec::with_capacity(self.visible.len());
        let mut is_shown = vec![false; self.groups.len()];
        for &index in &self.visible {
            let group = self.group_of(index).filter(|_| self.stacks.is_on);
            match group {
                None => cells.push(Cell::Photo(index)),
                // A stack is where its first photo would be.
                Some(group) if !std::mem::replace(&mut is_shown[group], true) => {
                    cells.push(Cell::Stack(group));
                }
                Some(_) => {}
            }
        }
        self.stacks.cells = cells;
        let is_open = |group: &usize| is_shown.get(*group) == Some(&true);
        self.stacks.open = self.stacks.open.filter(is_open);
    }

    /// New groups arrive while the user looks at the photos.
    pub fn arrange_new_groups(&mut self) {
        self.arrange();
        self.stacks.keeps_top = self.stacks.is_on;
    }

    pub fn toggle_stack(&mut self, group: usize) {
        let is_open = self.stacks.open == Some(group);
        self.stacks.open = (!is_open).then_some(group);
        self.stacks.scrolls_to_open = !is_open;
        // Another stack above it may close.
        self.stacks.keeps_top = true;
    }

    /// Returns whether a stack was open.
    pub fn close_stack(&mut self) -> bool {
        self.stacks.open.take().is_some()
    }

    fn position(&self, photo: usize) -> Option<usize> {
        let group = self.group_of(photo);
        (self.stacks.cells.iter()).position(|cell| match cell {
            Cell::Photo(index) => *index == photo,
            Cell::Stack(stack) => Some(*stack) == group,
        })
    }

    /// All photos from one to the other, including those of closed stacks between them. In an open
    /// stack only its own photos. `None` if they are not in the same place.
    pub fn range(&self, from: usize, to: usize) -> Option<Vec<usize>> {
        let between = |from: usize, to: usize| from.min(to)..=from.max(to);
        if self.stacks.is_on
            && let Some(group) = self.group_of(from)
        {
            let members = self.members(group);
            let position = |photo| members.iter().position(|index| *index == photo);
            return Some(members[between(position(from)?, position(to)?)].to_vec());
        }
        let is_photo = |photo| self.stacks.cells.contains(&Cell::Photo(photo));
        if !is_photo(from) || !is_photo(to) {
            return None;
        }
        let cells = &self.stacks.cells[between(self.position(from)?, self.position(to)?)];
        let photos = cells.iter().flat_map(|cell| match cell {
            Cell::Photo(index) => vec![*index],
            Cell::Stack(group) => self.members(*group),
        });
        Some(photos.collect())
    }

    /// What a group is, like the title of its open stack.
    pub fn group_title(&self, group: usize, localization: &Localizer) -> String {
        let members = self.members(group);
        Kind::new(&self.groups[group], &members).title(members.len(), localization)
    }

    pub fn is_identical(&self, group: usize) -> bool {
        Kind::new(&self.groups[group], &self.members(group)) == Kind::Identical
    }

    /// How many groups there are, and for how many of them the user decided about all photos.
    fn decided_groups(&self) -> (usize, usize) {
        let groups = self.shown_groups().map(|(group, _)| self.is_decided(group));
        groups.fold((0, 0), |(all, decided), is_decided| {
            (all + 1, decided + usize::from(is_decided))
        })
    }

    /// How many photos of a group an import adds. It skips identical files, unless the user wants them.
    pub fn imported_of(&self, group: usize) -> usize {
        let members = self.members(group);
        let kept = self.kept_of(group);
        let mut contents = BTreeMap::<usize, usize>::new();
        for photo in &self.groups[group].photos {
            if members.contains(&photo.index) && self.items[photo.index].is_selected {
                let count = contents.entry(photo.content).or_default();
                *count += usize::from(kept.iter().any(|kept| kept.index == photo.index));
            }
        }
        contents.into_values().map(|kept| kept.max(1)).sum()
    }

    /// Selected photos that an import skips, because it adds an identical one of the same group.
    pub fn skipped_identical(&self) -> usize {
        let groups = self.shown_groups().map(|(group, members)| {
            let is_selected = |index: &&usize| self.items[**index].is_selected;
            members.iter().filter(is_selected).count() - self.imported_of(group)
        });
        groups.sum()
    }

    /// Render the choices for groups above the grid. Returns the photo to start the comparison with.
    pub fn ui_groups(
        &self,
        ui: &mut egui::Ui,
        stacks_similar: &mut bool,
        localization: &Localizer,
    ) -> Option<usize> {
        use crate::toggle::ToggleUi;

        let (groups, decided) = self.decided_groups();
        let (_, first) = self.similar_new()?;
        ui.toggle(
            stacks_similar,
            localization.text(MessageId::ImportStacksToggle),
        )
        .on_hover_text(localization.text(MessageId::ImportStacksToggleHint));
        let text = egui::RichText::new(localization.text(MessageId::ImportGroupsReview));
        let button = ui.button(text.strong());
        let button = button.on_hover_text(localization.text(MessageId::ImportGroupsReviewHint));
        let args = MessageArgs::new()
            .with("groups", groups)
            .with("decided", decided);
        ui.weak(localization.format(MessageId::ImportGroupsDecided, &args));
        let open = self
            .shown_groups()
            .find(|(group, _)| !self.is_decided(*group));
        let start = open.map_or(first, |(_, members)| members[0]);
        button.clicked().then_some(start)
    }
}

/// Where the photos are. The photos of an open stack are below its row.
struct StackLayout {
    grid: GridLayout,
    panel: Option<Panel>,
}

struct Panel {
    group: usize,
    members: Vec<usize>,
    grid: GridLayout,
    /// The first row below the panel.
    next_row: usize,
}

impl Panel {
    fn height(&self) -> f32 {
        TITLE + self.grid.height() + PADDING
    }
}

impl StackLayout {
    fn new(photos: &PhotoList, width: f32, cell_width: f32) -> Self {
        let cells = &photos.stacks.cells;
        let grid = GridLayout::new(width, cell_width, cells.len());
        let panel = photos.stacks.open.and_then(|group| {
            let position = (cells.iter()).position(|cell| *cell == Cell::Stack(group))?;
            let members = photos.members(group);
            // As many photos in a row as in the grid, so they are a little smaller.
            let cell_width = cell_width - 2.0 * PADDING / grid.columns as f32;
            Some(Panel {
                group,
                grid: GridLayout::new(width - 2.0 * PADDING, cell_width, members.len()),
                members,
                next_row: position / grid.columns + 1,
            })
        });
        Self { grid, panel }
    }

    fn height(&self) -> f32 {
        self.grid.height() + self.panel.as_ref().map_or(0.0, Panel::height)
    }

    fn rect(&self, origin: egui::Pos2, position: usize) -> Rect {
        let panel = self.panel.as_ref();
        let panel = panel.filter(|panel| position / self.grid.columns >= panel.next_row);
        let below = vec2(0.0, panel.map_or(0.0, Panel::height));
        self.grid.rect(origin + below, position)
    }

    fn panel_rect(&self, origin: egui::Pos2, panel: &Panel) -> Rect {
        let top = panel.next_row as f32 * self.grid.row_height();
        // The next row is not directly below it.
        let width = self
            .grid
            .rect(egui::Pos2::ZERO, self.grid.columns - 1)
            .right();
        let size = vec2(width, panel.height() - PADDING);
        Rect::from_min_size(origin + vec2(0.0, top), size)
    }

    /// The positions on the screen.
    fn shown(&self, viewport: Rect) -> Vec<usize> {
        let Some(panel) = &self.panel else {
            return self.grid.shown(viewport).collect();
        };
        let first_below = panel.next_row * self.grid.columns;
        let above = self.grid.shown(viewport);
        let below = (self.grid).shown(viewport.translate(vec2(0.0, -panel.height())));
        let above = above.filter(|position| *position < first_below);
        above
            .chain(below.filter(|position| *position >= first_below))
            .collect()
    }
}

/// Render all photos and stacks. Returns what the user did, and the photos on the screen.
pub(crate) fn ui_stacks(
    ui: &mut egui::Ui,
    photos: &mut PhotoList,
    cell_width: f32,
    localization: &Localizer,
) -> (GridActions, Vec<usize>) {
    let width = ui.available_width();
    let layout = StackLayout::new(photos, width, cell_width);
    let (mut actions, mut shown) = (GridActions::default(), Vec::new());
    let mut area = egui::ScrollArea::vertical()
        .id_salt("import_photos")
        .auto_shrink(false);
    if std::mem::take(&mut photos.stacks.keeps_top)
        && let Some((photo, below)) = photos.stacks.top
        && let Some(position) = photos.position(photo)
    {
        let top = layout.rect(egui::Pos2::ZERO, position).top();
        area = area.vertical_scroll_offset((top - below).max(0.0));
    }
    let scrolls = std::mem::take(&mut photos.stacks.scrolls_to_open);
    let mut top = None;
    area.show_viewport(ui, |ui, viewport| {
        ui.set_height(layout.height());
        ui.set_width(ui.available_width());
        let origin = ui.max_rect().min;
        for position in layout.shown(viewport) {
            let rect = layout.rect(origin, position);
            let photo = match photos.stacks.cells[position] {
                Cell::Photo(index) => {
                    ui_item(ui, photos, index, rect, localization, &mut actions);
                    index
                }
                Cell::Stack(group) => ui_stack(ui, photos, group, rect, localization, &mut actions),
            };
            shown.push(photo);
            // Nothing has to stay in its place at the beginning of the list.
            if top.is_none() && viewport.top() > 0.0 {
                top = Some((photo, rect.top() - origin.y - viewport.top()));
            }
        }
        if let Some(panel) = &layout.panel {
            let rect = layout.panel_rect(origin, panel);
            if rect.intersects(ui.clip_rect()) {
                shown.extend(ui_panel(
                    ui,
                    photos,
                    panel,
                    rect,
                    localization,
                    &mut actions,
                ));
            }
            if scrolls {
                ui.scroll_to_rect(rect, None);
            }
        }
    });
    photos.stacks.top = top;
    if let Some(group) = photos.stacks.open
        && !ui.ctx().egui_wants_keyboard_input()
        && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Space))
    {
        actions.compare_group(photos, group);
    }
    (actions, shown)
}

/// Render a closed or open stack like one photo. Returns the photo that it shows.
fn ui_stack(
    ui: &egui::Ui,
    photos: &PhotoList,
    group: usize,
    rect: Rect,
    localization: &Localizer,
    actions: &mut GridActions,
) -> usize {
    // The edges of the photos behind it are in the same cell.
    let rect = rect.with_min_y(rect.top() + EDGES);
    let members = photos.members(group);
    let kind = Kind::new(&photos.groups[group], &members);
    let selected = |index: &&usize| photos.items[**index].is_selected;
    let kept = photos.groups[group].kept;
    let best = members.iter().find(|index| **index == kept);
    let best = best.filter(selected).or(members.iter().find(selected));
    let cover = *best.unwrap_or(&members[0]);
    let mark = match members.iter().filter(selected).count() {
        0 => Mark::None,
        count if count == members.len() => Mark::All,
        _ => Mark::Some,
    };
    let is_open = photos.stacks.open == Some(group);

    let id = ui.scope_id().with(("stack", group));
    let response = ui.interact(rect, id, Sense::click());
    let title = kind.title(members.len(), localization);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, is_open, &title));
    // On top of the stack, so that a click there does not open it.
    let mark_response = ui.interact(mark_area(rect), id.with("mark"), Sense::click());
    mark_response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::CheckBox, true, mark == Mark::All, &title)
    });

    let painter = ui.painter();
    let behind = ui.visuals().weak_text_color();
    for (inset, above, strength) in [(14.0, EDGES, 0.35), (7.0, EDGES / 2.0, 0.6)] {
        let edge = Rect::from_min_max(
            rect.min + vec2(inset, -above),
            pos2(rect.right() - inset, rect.top() + 4.0),
        );
        painter.rect_filled(edge, 3.0, behind.gamma_multiply(strength));
    }
    let area = paint_item(ui, &photos.items[cover], id, rect, mark, localization);
    let painter = ui.painter_at(rect.expand(1.0));
    let arrow = if is_open { "⏷" } else { "⏵" };
    let count = format!("{arrow} {}", members.len());
    let (corner, align) = (area.right_top(), Align2::RIGHT_TOP);
    let badge = paint_badge(&painter, corner, align, &count, Color32::WHITE);
    let in_library = (members.iter()).filter(|index| photos.items[**index].is_duplicate());
    let in_library = in_library.count();
    if in_library > 0 {
        let args = MessageArgs::new().with("count", in_library);
        let text = localization.format(MessageId::ImportStackLibrary, &args);
        let corner = badge.right_bottom() + vec2(0.0, 3.0);
        paint_badge(&painter, corner, align, &text, Color32::WHITE);
    }
    let (corner, align) = (area.left_bottom(), Align2::LEFT_BOTTOM);
    let label = kind.label(localization);
    paint_badge(&painter, corner, align, &label, Color32::WHITE);
    ui_footer(ui, photos, group, &members, rect, localization);

    let hint = if is_open {
        MessageId::ImportStackCloseHint
    } else {
        MessageId::ImportStackOpenHint
    };
    let hint = localization.text(hint);
    let response = response.on_hover_ui_at_pointer(|ui| {
        ui.label(&title);
        ui.weak(&hint);
    });
    let opens_large = ui_large_button(ui, rect, id, localization);
    if opens_large || response.double_clicked() {
        actions.compared = Some(Comparison::Large(cover));
    }
    // The second click of a double click closes what the first one opened.
    if mark_response.clicked() {
        actions.selected = Some((members.clone(), mark != Mark::All));
    } else if response.clicked() {
        actions.toggled_stack = Some(group);
    }
    response.context_menu(|ui| {
        if ui
            .button(localization.text(MessageId::ImportOpenLarge))
            .clicked()
        {
            actions.compared = Some(Comparison::Large(cover));
        }
        ui_choices(ui, photos, group, localization, actions);
    });
    cover
}

/// Render the names of the files, and how many of them are imported.
fn ui_footer(
    ui: &egui::Ui,
    photos: &PhotoList,
    group: usize,
    members: &[usize],
    rect: Rect,
    localization: &Localizer,
) {
    let line = Rect::from_min_max(pos2(rect.left(), rect.bottom() - FOOTER), rect.max);
    let line = line.shrink2(vec2(8.0, 0.0)).intersect(ui.clip_rect());
    let center = rect.bottom() - FOOTER / 2.0;
    let font = FontId::proportional(12.0);
    let color = if photos.is_decided(group) {
        Choice::KeepBoth.color()
    } else {
        ui.visuals().text_color()
    };
    let args = MessageArgs::new()
        .with("imported", photos.imported_of(group))
        .with("count", members.len());
    let state = ui.painter_at(line).text(
        pos2(line.right(), center),
        Align2::RIGHT_CENTER,
        localization.format(MessageId::ImportStackImported, &args),
        font.clone(),
        color,
    );
    ui.painter_at(line.with_max_x(state.left() - 6.0)).text(
        pos2(line.left(), center),
        Align2::LEFT_CENTER,
        file_range(photos, members),
        font,
        ui.visuals().weak_text_color(),
    );
}

/// The first and the last name of the files.
fn file_range(photos: &PhotoList, members: &[usize]) -> String {
    let name = |index: Option<&usize>| {
        let path = index.map(|index| &photos.items[*index].candidate.path);
        let name = path.and_then(|path| path.file_stem());
        name.map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let (first, last) = (name(members.iter().min()), name(members.iter().max()));
    if first == last {
        first
    } else {
        format!("{first} – {last}")
    }
}

/// Render the photos of an open stack. Returns those on the screen.
fn ui_panel(
    ui: &mut egui::Ui,
    photos: &PhotoList,
    panel: &Panel,
    rect: Rect,
    localization: &Localizer,
    actions: &mut GridActions,
) -> Vec<usize> {
    let visuals = ui.visuals();
    let (fill, stroke) = (visuals.faint_bg_color, visuals.window_stroke);
    ui.painter()
        .rect(rect, 6.0, fill, stroke, egui::StrokeKind::Inside);
    let title = rect.with_max_y(rect.top() + TITLE);
    let title = title.shrink2(vec2(PADDING, 4.0));
    let layout = egui::Layout::right_to_left(egui::Align::Center);
    let builder = egui::UiBuilder::new()
        .id_salt("open_stack")
        .max_rect(title)
        .layout(layout);
    ui.scope_builder(builder, |ui| {
        let collapse = localization.text(MessageId::ImportStackCollapse);
        let hint = localization.text(MessageId::ImportStackCollapseHint);
        if ui.button(collapse).on_hover_text(hint).clicked() {
            actions.toggled_stack = Some(panel.group);
        }
        ui_choices(ui, photos, panel.group, localization, actions);
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        ui.with_layout(layout, |ui| {
            ui.strong(photos.group_title(panel.group, localization));
            let names = file_range(photos, &panel.members);
            ui.add(egui::Label::new(egui::RichText::new(names).weak()).truncate());
        });
    });
    let origin = rect.min + vec2(PADDING, TITLE);
    let viewport = ui.clip_rect().translate(Vec2::ZERO - origin.to_vec2());
    let shown = panel.grid.shown(viewport);
    let shown: Vec<_> = shown
        .map(|position| {
            let index = panel.members[position];
            let rect = panel.grid.rect(origin, position);
            ui_item(ui, photos, index, rect, localization, actions);
            index
        })
        .collect();
    shown
}

/// Render what the user can do with all photos of a stack.
fn ui_choices(
    ui: &mut egui::Ui,
    photos: &PhotoList,
    group: usize,
    localization: &Localizer,
    actions: &mut GridActions,
) {
    let compare = localization.text(MessageId::ImportStackCompare);
    let hint = localization.text(MessageId::ImportStackCompareHint);
    if ui.button(compare).on_hover_text(hint).clicked() {
        actions.compare_group(photos, group);
    }
    let keep = localization.text(MessageId::ImportStackKeepAll);
    let hint = localization.text(MessageId::ImportStackKeepAllHint);
    if ui.button(keep).on_hover_text(hint).clicked() {
        actions.kept_group = Some(group);
    }
}

#[cfg(test)]
mod tests;
