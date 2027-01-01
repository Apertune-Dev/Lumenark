//! The filter bar of the Library module, with the order of the photos. It also edits the rules of
//! smart folders.

use chrono::NaiveDate;
use eframe::egui::{self, RichText, Sense, Vec2};
use lumenark_core::{
    ColorLabel, Flag, FolderId, MAX_RATING, PhotoFilter, PhotoOrder, Place, SmartRule, SortKey,
};

use crate::app::LumenarkApp;
use crate::develop::tool_bar::{Icon, tool_button};
use crate::library::sidebar::Node;
use crate::library::view::{LibraryMode, LibraryView, PhotoSelection, label_color};
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::shortcuts::{ShortcutAction, Shortcuts};

/// They get their own row if there is less space.
const VIEW_BUTTONS_WIDTH: f32 = 300.0;

/// Width of the menus for cameras and lenses.
const NAMES_WIDTH: f32 = 110.0;

/// Width of the menu for the order. With it, the first row fits into the window at its first size.
const ORDER_WIDTH: f32 = 190.0;

/// Something to do with the rule of a smart folder.
enum RuleAction {
    Create,
    Save(FolderId),
    Cancel(FolderId),
}

/// How the Library shows photos.
struct ShownView {
    mode: LibraryMode,
    has_selection: bool,
    can_focus: bool,
    has_second_window: bool,
}

/// Another way to show photos.
enum ViewAction {
    Show(LibraryMode),
    FocusMode,
    SecondWindow,
}

impl LumenarkApp {
    /// Render the conditions for the photos in the grid.
    pub(crate) fn ui_filter(&mut self, ui: &mut egui::Ui) {
        let mut action = None;
        let localization = self.localization.clone();
        let mode = ShownView {
            mode: match (self.loupe_active, self.compare_active) {
                (_, true) => LibraryMode::Compare,
                (true, false) => LibraryMode::Loupe,
                (false, false) => LibraryMode::Grid,
            },
            has_selection: self.library.selection.current.is_some(),
            can_focus: self.can_focus(),
            has_second_window: self.has_second_window(),
        };
        let view = &mut self.library;
        let mut is_saving = false;
        let mut travel = None;
        let mut filter = view.filter.clone();
        let order = self.settings.library_order;
        let mut chosen_order = None;
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut filter.text)
                    .hint_text(localization.text(MessageId::LibrarySearchHint))
                    .desired_width(120.0),
            );
            ui.label(localization.text(MessageId::LibraryAtLeast));
            if let Some(rating) = ui_stars(ui, filter.min_rating) {
                filter.min_rating = rating;
            }
            ui.separator();
            ui_flag_filter(ui, &mut filter, &localization);
            ui.separator();
            for label in ColorLabel::ALL {
                let is_on = filter.labels.contains(&label);
                if ui_label_button_localized(ui, label, is_on, &localization) {
                    if is_on {
                        filter.labels.retain(|other| *other != label);
                    } else {
                        filter.labels.push(label);
                    }
                }
            }
            ui.separator();
            chosen_order = ui_order(ui, order, &localization);
            ui_dates(ui, &mut filter, &mut view.dates, &localization);
            ui_last_days(ui, &mut filter.last_days, &localization);
            ui_names(
                ui,
                &localization,
                ["camera", "cameras"],
                MessageId::LibraryAnyCamera,
                MessageId::LibrarySelectedCameras,
                &view.cameras,
                &mut filter.cameras,
            );
            ui_names(
                ui,
                &localization,
                ["lens", "lenses"],
                MessageId::LibraryAnyLens,
                MessageId::LibrarySelectedLenses,
                &view.lenses,
                &mut filter.lenses,
            );
            ui.separator();
            ui_match_mode(ui, &mut filter.match_any, &localization);
            let is_active = filter.is_active() || view.dates.iter().any(|text| !text.is_empty());
            let clear = egui::Button::new(localization.text(MessageId::LibraryClearFilter));
            if ui.add_enabled(is_active, clear).clicked() {
                filter = PhotoFilter::default();
                view.dates = Default::default();
            }
        });
        let mut has_space = true;
        ui.horizontal(|ui| {
            travel = view.ui_undo(ui, &self.settings.shortcuts, &localization);
            let total = view.count_in_place();
            let selected = view.selection.ids.len();
            let shown = view.visible.len();
            let args = MessageArgs::new()
                .with("shown", shown)
                .with("total", total)
                .with("selected", selected);
            ui.weak(localization.format(MessageId::LibraryShownSelected, &args));
            if ui
                .small_button(localization.text(MessageId::LibrarySelectAll))
                .clicked()
            {
                view.selection.ids = view.visible.iter().copied().collect();
            }
            if ui
                .small_button(localization.text(MessageId::LibrarySelectNone))
                .clicked()
            {
                view.selection = PhotoSelection::default();
            }
            let is_smart_place = view.library.rule_of(view.place).is_some();
            if filter.is_active() && !is_smart_place && view.edited_rule.is_none() {
                let hint = localization.text(MessageId::LibrarySaveAsSmartFolderHint);
                let create = ui
                    .small_button(localization.text(MessageId::LibrarySaveAsSmartFolder))
                    .on_hover_text(hint);
                is_saving = create.clicked();
            }
            has_space = ui.available_width() >= VIEW_BUTTONS_WIDTH;
            if has_space {
                action = view.ui_view_tools(ui, &mode, &self.settings.shortcuts, &localization);
            }
        });
        if !has_space {
            ui.horizontal(|ui| {
                action = view.ui_view_tools(ui, &mode, &self.settings.shortcuts, &localization);
            });
        }
        let searches_files = view.ui_missing_filter(ui, &localization);
        if filter != view.filter {
            view.filter = filter;
            view.refresh();
        }
        if let Some(order) = chosen_order {
            view.show_in_order(order);
        }
        view.ui_elsewhere_filter(ui, &localization);
        view.ui_feedback_filter(ui, &localization);
        if let Some(order) = chosen_order.filter(|chosen| *chosen != order) {
            self.settings.library_order = order;
            self.save_settings();
        }
        if searches_files {
            self.search_folder(ui.ctx());
        }
        if let Some(travel) = travel {
            self.travel_library(travel);
        }
        if is_saving {
            self.apply_rule_action(RuleAction::Create);
        }
        match action {
            Some(ViewAction::Show(mode)) => self.show_library_as(ui.ctx(), mode),
            Some(ViewAction::FocusMode) => self.enter_focus_mode(ui.ctx()),
            Some(ViewAction::SecondWindow) => self.toggle_second_window(),
            None => {}
        }
        self.ui_rule(ui);
    }

    /// Render the buttons for the smart folder whose rule is being edited.
    fn ui_rule(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let view = &mut self.library;
        let is_smart_place = view.library.rule_of(view.place).is_some();
        let mut action = None;
        if let Some(id) = view.edited_rule {
            let name = view.folders.path(Node::Folder(id));
            ui.horizontal_wrapped(|ui| {
                let args = MessageArgs::new().with("name", name.as_str());
                ui.strong(localization.format(MessageId::LibraryRuleOf, &args));
                ui.label(localization.text(MessageId::LibraryRuleHint));
                let save = egui::Button::new(localization.text(MessageId::LibrarySaveRule));
                let hint = localization.text(MessageId::LibrarySaveRuleDisabledHint);
                let save = ui.add_enabled(!is_smart_place, save);
                if save.on_disabled_hover_text(hint).clicked() {
                    action = Some(RuleAction::Save(id));
                }
                if ui
                    .button(localization.text(MessageId::DialogCancel))
                    .clicked()
                {
                    action = Some(RuleAction::Cancel(id));
                }
            });
        }
        if let Some(action) = action {
            self.apply_rule_action(action);
        }
    }

    fn apply_rule_action(&mut self, action: RuleAction) {
        let rule = SmartRule {
            place: self.library.place,
            filter: self.library.filter.clone(),
        };
        let shown = match action {
            RuleAction::Create => {
                let name = "Smart folder";
                let id = self.change_library(|library, catalog| {
                    library.create_smart_folder(catalog, name, &rule)
                });
                if let Some(id) = id {
                    self.library.start_renaming(Node::Folder(id));
                }
                id
            }
            RuleAction::Save(id) => {
                let result =
                    self.change_library(|library, catalog| library.set_rule(catalog, id, &rule));
                result.map(|()| id)
            }
            RuleAction::Cancel(id) => Some(id),
        };
        if let Some(id) = shown {
            // The rule contains the filter now.
            let view = &mut self.library;
            view.edited_rule = None;
            view.set_filter(PhotoFilter::default());
            view.place = Place::Folder(id);
            view.refresh();
        }
    }
}

impl LibraryView {
    /// Number of photos in the current place, without the filter.
    fn count_in_place(&self) -> usize {
        let node = match self.place {
            Place::AllPhotos => return self.counts.all,
            Place::Unsorted => return self.counts.unsorted,
            Place::Folder(id) => Node::Folder(id),
            Place::Keyword(id) => Node::Keyword(id),
        };
        self.counts.nodes.get(&node).copied().unwrap_or_default()
    }

    fn set_filter(&mut self, filter: PhotoFilter) {
        let text = |day: Option<NaiveDate>| day.map(|day| day.to_string()).unwrap_or_default();
        self.dates = [text(filter.from), text(filter.to)];
        self.filter = filter;
    }

    /// Show the rule of a smart folder in the filter bar.
    pub(crate) fn start_editing_rule(&mut self, id: FolderId) {
        if let Some(rule) = self.library.rule_of(Place::Folder(id)).cloned() {
            self.place = rule.place;
            self.set_filter(rule.filter);
            self.edited_rule = Some(id);
            self.refresh();
        }
    }
}

/// Render the choice of a time before today.
/// The flag buttons of the filter.
fn ui_flag_filter(ui: &mut egui::Ui, filter: &mut PhotoFilter, localization: &Localizer) {
    for (flag, name) in [
        (Flag::Pick, MessageId::LibraryFlagPicks),
        (Flag::None, MessageId::LibraryFlagNone),
        (Flag::Reject, MessageId::LibraryFlagRejects),
    ] {
        let is_on = filter.flag == Some(flag);
        if ui
            .selectable_label(is_on, localization.text(name))
            .clicked()
        {
            filter.flag = (!is_on).then_some(flag);
        }
    }
}

fn ui_last_days(ui: &mut egui::Ui, days: &mut Option<u32>, localization: &Localizer) {
    let name = |days: Option<u32>| match days {
        None => localization.text(MessageId::LibraryAnyTime),
        Some(days) => {
            let args = MessageArgs::new().with("days", u64::from(days));
            localization.format(MessageId::LibraryLastDays, &args)
        }
    };
    egui::ComboBox::from_id_salt("last_days")
        .selected_text(name(*days))
        .width(110.0)
        .show_ui(ui, |ui| {
            for choice in [None, Some(7), Some(30), Some(90), Some(365)] {
                ui.selectable_value(days, choice, name(choice));
            }
        });
}

/// Render the choice of the order of the photos. Returns what the user clicked, which can be the
/// same order again.
fn ui_order(ui: &mut egui::Ui, order: PhotoOrder, localization: &Localizer) -> Option<PhotoOrder> {
    let mut chosen = None;
    let key_name = |key| {
        localization.text(match key {
            SortKey::CaptureTime => MessageId::LibrarySortCaptureTime,
            SortKey::ImportTime => MessageId::LibrarySortImportTime,
            SortKey::FileName => MessageId::LibrarySortFileName,
            SortKey::Rating => MessageId::LibrarySortRating,
            SortKey::ColorLabel => MessageId::LibrarySortColorLabel,
        })
    };
    let direction_name = |PhotoOrder { key, is_reversed }| {
        localization.text(match (key, is_reversed) {
            (SortKey::CaptureTime | SortKey::ImportTime, false) => MessageId::LibrarySortLatest,
            (SortKey::CaptureTime | SortKey::ImportTime, true) => MessageId::LibrarySortOldest,
            (SortKey::FileName, false) => MessageId::LibrarySortAToZ,
            (SortKey::FileName, true) => MessageId::LibrarySortZToA,
            (SortKey::Rating, false) => MessageId::LibrarySortHighest,
            (SortKey::Rating, true) => MessageId::LibrarySortLowest,
            (SortKey::ColorLabel, false) => MessageId::LibrarySortRed,
            (SortKey::ColorLabel, true) => MessageId::LibrarySortMagenta,
        })
    };
    let (key, direction) = (key_name(order.key), direction_name(order));
    let args = MessageArgs::new()
        .with("key", key.as_str())
        .with("direction", direction.as_str());
    let text = localization.format(MessageId::LibrarySortChosen, &args);
    // Another order must not move the other controls and the grid.
    let size = Vec2::new(ORDER_WIDTH, ui.spacing().interact_size.y);
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    let menu = ui.allocate_ui_with_layout(size, layout, |ui| {
        let menu = egui::ComboBox::from_id_salt("library_order")
            .selected_text(text.clone())
            .width(ORDER_WIDTH)
            .truncate();
        menu.show_ui(ui, |ui| {
            for key in SortKey::ALL {
                let is_on = order.key == key;
                if ui.selectable_label(is_on, key_name(key)).clicked() {
                    // The opposite of something else would surprise.
                    let is_reversed = is_on && order.is_reversed;
                    chosen = Some(PhotoOrder { key, is_reversed });
                }
            }
            ui.separator();
            for is_reversed in [false, true] {
                let other = PhotoOrder {
                    is_reversed,
                    ..order
                };
                if ui
                    .selectable_label(other == order, direction_name(other))
                    .clicked()
                {
                    chosen = Some(other);
                }
            }
        })
    });
    let hint = localization.text(MessageId::LibrarySortHint);
    menu.inner.response.on_hover_text(format!("{text}\n{hint}"));
    chosen
}

/// Render the choice of cameras or lenses. `salt` keeps the combo box identity
/// stable; `any_id` and `several_id` are the localized labels for none and for
/// several chosen names.
fn ui_names(
    ui: &mut egui::Ui,
    localization: &Localizer,
    salt: [&'static str; 2],
    any_id: MessageId,
    several_id: MessageId,
    names: &[String],
    chosen: &mut Vec<String>,
) {
    if names.is_empty() && chosen.is_empty() {
        return;
    }
    let any = localization.text(any_id);
    let text = match &chosen[..] {
        [] => any.clone(),
        [name] => name.clone(),
        several => {
            let args = MessageArgs::new().with("count", several.len());
            localization.format(several_id, &args)
        }
    };
    // Rules of smart folders can contain some that are not in the library any more.
    let others = chosen.iter().filter(|name| !names.contains(name));
    let choices: Vec<String> = names.iter().chain(others).cloned().collect();
    // Long names must not move the other controls.
    let size = Vec2::new(NAMES_WIDTH, ui.spacing().interact_size.y);
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    let menu = ui.allocate_ui_with_layout(size, layout, |ui| {
        egui::ComboBox::from_id_salt(salt)
            .selected_text(text.clone())
            .width(NAMES_WIDTH)
            .truncate()
            // Several can be chosen.
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show_ui(ui, |ui| {
                ui.set_min_width(200.0);
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                if ui.selectable_label(chosen.is_empty(), any).clicked() {
                    chosen.clear();
                }
                for name in choices {
                    let is_on = chosen.contains(&name);
                    if ui.selectable_label(is_on, &name).clicked() {
                        if is_on {
                            chosen.retain(|other| *other != name);
                        } else {
                            chosen.push(name);
                        }
                    }
                }
            })
    });
    menu.inner.response.on_hover_text(text);
}

/// Render the match mode toggle: AND (all conditions) or OR (any condition).
fn ui_match_mode(ui: &mut egui::Ui, match_any: &mut bool, localization: &Localizer) {
    if ui
        .selectable_label(!*match_any, localization.text(MessageId::LibraryMatchAll))
        .on_hover_text(localization.text(MessageId::LibraryMatchAllHint))
        .clicked()
    {
        *match_any = false;
    }
    if ui
        .selectable_label(*match_any, localization.text(MessageId::LibraryMatchAny))
        .on_hover_text(localization.text(MessageId::LibraryMatchAnyHint))
        .clicked()
    {
        *match_any = true;
    }
}

impl LibraryView {
    /// Render the buttons for showing photos in another way, and the size of the photos.
    fn ui_view_tools(
        &mut self,
        ui: &mut egui::Ui,
        shown: &ShownView,
        shortcuts: &Shortcuts,
        localization: &Localizer,
    ) -> Option<ViewAction> {
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        let tools = ui.with_layout(layout, |ui| {
            if shown.mode == LibraryMode::Grid {
                let slider = egui::Slider::new(&mut self.cell_width, 110.0..=380.0);
                ui.add(slider.show_value(false))
                    .on_hover_text(localization.text(MessageId::LibraryPhotoSizeHint));
                ui.separator();
            }
            ui_view_buttons(ui, shown, shortcuts, localization)
        });
        tools.inner
    }
}

/// Render the buttons for showing photos in another way, from right to left.
fn ui_view_buttons(
    ui: &mut egui::Ui,
    shown: &ShownView,
    shortcuts: &Shortcuts,
    localization: &Localizer,
) -> Option<ViewAction> {
    let mut action = None;
    ui.spacing_mut().item_spacing.x = 2.0;
    let hint = shortcuts.localized_hint(
        localization,
        MessageId::LibrarySecondWindowHint,
        ShortcutAction::ToggleSecondWindow,
    );
    let name = localization.text(MessageId::LibrarySecondWindow);
    let icon = (Icon::SecondWindow, name.as_str());
    let button = tool_button(ui, icon, shown.has_second_window, false);
    if button.on_hover_text(hint).clicked() {
        action = Some(ViewAction::SecondWindow);
    }
    ui.add_enabled_ui(shown.can_focus, |ui| {
        let hint = shortcuts.localized_hint(
            localization,
            MessageId::LibraryFocusModeHint,
            ShortcutAction::ToggleFocusMode,
        );
        let name = localization.text(MessageId::LibraryFocusMode);
        let button = tool_button(ui, (Icon::WholeWindow, name.as_str()), false, false)
            .on_hover_text(hint)
            .on_disabled_hover_text(localization.text(MessageId::LibrarySelectPhotoFirst));
        if button.clicked() {
            action = Some(ViewAction::FocusMode);
        }
    });
    ui.separator();
    for (mode, icon, name_id, hint_id, shortcut) in [
        (
            LibraryMode::Compare,
            Icon::Compare,
            MessageId::LibraryCompare,
            MessageId::LibraryCompareHint,
            ShortcutAction::ComparePhotos,
        ),
        (
            LibraryMode::Loupe,
            Icon::Loupe,
            MessageId::LibraryLoupe,
            MessageId::LibraryLoupeHint,
            ShortcutAction::ShowLoupe,
        ),
        (
            LibraryMode::Grid,
            Icon::Grid,
            MessageId::LibraryGrid,
            MessageId::LibraryGridHint,
            ShortcutAction::ShowGrid,
        ),
    ] {
        let is_enabled = mode == LibraryMode::Grid || shown.has_selection;
        ui.add_enabled_ui(is_enabled, |ui| {
            let name = localization.text(name_id);
            let hint = shortcuts.localized_hint(localization, hint_id, shortcut);
            let button = tool_button(ui, (icon, name.as_str()), shown.mode == mode, false)
                .on_hover_text(hint)
                .on_disabled_hover_text(localization.text(MessageId::LibrarySelectPhotoFirst));
            if button.clicked() {
                action = Some(ViewAction::Show(mode));
            }
        });
    }
    action
}

/// Render five stars. Returns the new rating after a click, which is 0 when the
/// user clicks the current one.
pub(crate) fn ui_stars(ui: &mut egui::Ui, rating: u8) -> Option<u8> {
    let mut clicked = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for star in 1..=MAX_RATING {
            let color = if star <= rating {
                ui.visuals().selection.bg_fill
            } else {
                ui.visuals().widgets.inactive.bg_fill
            };
            let text = RichText::new("★").size(18.0).color(color);
            let button = ui.add(egui::Button::new(text).frame(false));
            if button.on_hover_text(star.to_string()).clicked() {
                clicked = Some(if star == rating { 0 } else { star });
            }
        }
    });
    clicked
}

/// Render a color label with its hover name in the active catalog.
pub(crate) fn ui_label_button_localized(
    ui: &mut egui::Ui,
    label: ColorLabel,
    is_on: bool,
    localization: &Localizer,
) -> bool {
    // The canonical catalog value is the stable key, not translated data.
    let args = MessageArgs::new().with("color", label.as_str());
    let name = localization.format(MessageId::LibraryColorLabel, &args);
    ui_label_button_with_name(ui, label, is_on, &name)
}

fn ui_label_button_with_name(
    ui: &mut egui::Ui,
    label: ColorLabel,
    is_on: bool,
    name: &str,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
    ui.painter()
        .rect_filled(rect.shrink(3.0), 2.0, label_color(label));
    if is_on || response.hovered() {
        let stroke = egui::Stroke::new(if is_on { 2.0 } else { 1.0 }, ui.visuals().text_color());
        let inside = egui::StrokeKind::Inside;
        ui.painter().rect_stroke(rect, 3.0, stroke, inside);
    }
    response.on_hover_text(name).clicked()
}

/// Render the fields for the first and the last day, always in one line.
fn ui_dates(
    ui: &mut egui::Ui,
    filter: &mut PhotoFilter,
    [from, to]: &mut [String; 2],
    localization: &Localizer,
) {
    if ui.available_size_before_wrap().x < 260.0 {
        ui.end_row();
    } else {
        ui.separator();
    }
    ui.horizontal(|ui| {
        ui.label(localization.text(MessageId::LibraryDateFrom));
        filter.from = ui_date(ui, from, localization);
        ui.label(localization.text(MessageId::LibraryDateTo));
        filter.to = ui_date(ui, to, localization);
    });
}

/// Render a field for a date. Returns `None` while there is no valid one.
fn ui_date(ui: &mut egui::Ui, text: &mut String, localization: &Localizer) -> Option<NaiveDate> {
    let date = NaiveDate::parse_from_str(text.trim(), "%Y-%m-%d").ok();
    let mut field = egui::TextEdit::singleline(text)
        .hint_text("2025-12-31")
        .desired_width(88.0);
    if date.is_none() {
        field = field.text_color(ui.visuals().error_fg_color);
    }
    ui.add(field)
        .on_hover_text(localization.text(MessageId::LibraryDateHint));
    date
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Otherwise, choosing an order moves the controls behind it, and the grid if they need
    /// another row.
    #[test]
    fn test_the_menu_for_the_order_always_has_the_same_width() {
        let ctx = egui::Context::default();
        let localization = Localizer::bootstrap();
        for key in SortKey::ALL {
            for is_reversed in [false, true] {
                let order = PhotoOrder { key, is_reversed };
                let mut width = 0.0;
                let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                    ui.horizontal(|ui| {
                        let start = ui.cursor().left();
                        ui_order(ui, order, &localization);
                        width = ui.cursor().left() - ui.spacing().item_spacing.x - start;
                    });
                });
                output.textures_delta.clear();
                assert!((width - ORDER_WIDTH).abs() < 1.0, "{order:?}: {width}");
            }
        }
    }
}
