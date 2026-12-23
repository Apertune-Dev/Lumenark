//! The Library module: folders, filter, photo grid, and details.

use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use eframe::egui::{self, Align2, Color32, FontId, Rect, RichText, Sense, Vec2, pos2, vec2};
use lumenark_catalog::Catalog;
use lumenark_core::{ColorLabel, Flag, FolderId, ImageId, MAX_RATING};
use lumenark_services::{Library, PhotoFilter, Place, ServiceError};

use crate::app::LumenarkApp;
use crate::thumbnail_textures::ThumbnailTextures;

/// Space between photos in the grid.
const GAP: f32 = 8.0;
/// Height of the line below a photo.
const FOOTER: f32 = 24.0;
const REJECT_COLOR: Color32 = Color32::from_rgb(225, 75, 75);

/// State of the Library module.
pub(crate) struct LibraryView {
    pub library: Library,
    /// Whether the catalog has changed since `library` was read.
    pub is_outdated: bool,
    pub place: Place,
    filter: PhotoFilter,
    /// What the user typed as first and last day.
    dates: [String; 2],
    /// Photos in the grid.
    visible: Vec<ImageId>,
    counts: Counts,
    pub selection: PhotoSelection,
    /// Width of a photo in the grid.
    cell_width: f32,
    /// Photos next to each other, for moving with the arrow keys.
    columns: usize,
    /// Scroll to the last clicked photo.
    scroll_to_current: bool,
    pub thumbnails: ThumbnailTextures,
    closed_folders: HashSet<FolderId>,
    /// The folder being renamed, and its new name.
    renamed_folder: Option<(FolderId, String)>,
    /// The folder that the user is asked about.
    folder_to_delete: Option<FolderId>,
}

/// Numbers of photos, which are slow to calculate for every frame.
#[derive(Default)]
struct Counts {
    all: usize,
    unsorted: usize,
    folders: HashMap<FolderId, usize>,
}

/// Photos that are dragged from the grid.
struct DraggedPhotos(Vec<ImageId>);

/// Selected photos in the grid.
#[derive(Default)]
pub(crate) struct PhotoSelection {
    ids: HashSet<ImageId>,
    /// The photo that was clicked last.
    current: Option<ImageId>,
}

impl PhotoSelection {
    fn click(&mut self, visible: &[ImageId], id: ImageId, modifiers: egui::Modifiers) {
        let position = |id| visible.iter().position(|other| *other == id);
        if modifiers.shift
            && let (Some(from), Some(to)) = (self.current.and_then(position), position(id))
        {
            // The first photo stays, to change the range with another click.
            self.ids = visible[from.min(to)..=from.max(to)]
                .iter()
                .copied()
                .collect();
            return;
        }
        if modifiers.command {
            if !self.ids.remove(&id) {
                self.ids.insert(id);
            }
        } else {
            self.ids = HashSet::from([id]);
        }
        self.current = Some(id);
    }

    fn retain(&mut self, visible: &[ImageId]) {
        let visible: HashSet<_> = visible.iter().collect();
        self.ids.retain(|id| visible.contains(id));
        self.current = self.current.filter(|id| visible.contains(id));
    }
}

/// Something to do with the selected photos, chosen in a menu.
enum PhotoAction {
    Open,
    AddTo(FolderId),
    RemoveFrom(FolderId),
    AddToNewFolder,
}

/// Something to do with a folder.
enum FolderAction {
    Show(Place),
    Create(Option<FolderId>),
    StartRenaming(FolderId),
    Rename(FolderId, String),
    AskToDelete(FolderId),
    Import(Option<FolderId>),
    Toggle(FolderId),
    AddPhotos(FolderId, Vec<ImageId>),
}

impl LibraryView {
    pub fn new(thumbnails: ThumbnailTextures) -> Self {
        Self {
            library: Library::default(),
            is_outdated: true,
            place: Place::default(),
            filter: PhotoFilter::default(),
            dates: Default::default(),
            visible: Vec::new(),
            counts: Counts::default(),
            selection: PhotoSelection::default(),
            cell_width: 180.0,
            columns: 1,
            scroll_to_current: false,
            thumbnails,
            closed_folders: HashSet::new(),
            renamed_folder: None,
            folder_to_delete: None,
        }
    }

    /// Read everything again.
    fn reload(&mut self, catalog: &Catalog) -> Result<(), ServiceError> {
        self.is_outdated = false;
        self.library = Library::load(catalog)?;
        self.refresh();
        Ok(())
    }

    /// Update what depends on the library, the place, or the filter.
    fn refresh(&mut self) {
        let folders = self.library.folders();
        if let Place::Folder(id) = self.place
            && !folders.iter().any(|folder| folder.id == id)
        {
            self.place = Place::AllPhotos;
        }
        let count = |place| self.library.count(place);
        self.counts = Counts {
            all: count(Place::AllPhotos),
            unsorted: count(Place::Unsorted),
            folders: folders
                .iter()
                .map(|folder| (folder.id, count(Place::Folder(folder.id))))
                .collect(),
        };
        self.visible = self.library.photos(self.place, &self.filter);
        self.selection.retain(&self.visible);
    }

    /// Selected photos in the order of the grid.
    fn selected(&self) -> Vec<ImageId> {
        let is_selected = |id: &&ImageId| self.selection.ids.contains(id);
        self.visible.iter().filter(is_selected).copied().collect()
    }

    /// Move the selection by a number of photos.
    fn move_selection(&mut self, distance: isize) {
        let current = self.selection.current;
        let position = self.visible.iter().position(|id| Some(*id) == current);
        let position = position.map_or(0, |position| {
            let last = self.visible.len().saturating_sub(1);
            position.saturating_add_signed(distance).min(last)
        });
        if let Some(&id) = self.visible.get(position) {
            let none = egui::Modifiers::NONE;
            self.selection.click(&self.visible, id, none);
            self.scroll_to_current = true;
        }
    }
}

impl LumenarkApp {
    /// Render the whole Library module, except for the toolbar and the status bar.
    pub(crate) fn ui_library(&mut self, ui: &mut egui::Ui) {
        if self.library.is_outdated
            && let Some(catalog) = &self.catalog
            && let Err(e) = self.library.reload(catalog)
        {
            self.show_error("Failed to read the library", &e);
        }

        egui::Panel::left("library_folders")
            .default_size(220.0)
            .size_range(160.0..=400.0)
            .show(ui, |ui| self.ui_folders(ui));
        egui::Panel::right("library_details")
            .default_size(240.0)
            .size_range(200.0..=400.0)
            .show(ui, |ui| self.ui_details(ui));
        egui::Panel::top("library_filter").show(ui, |ui| {
            ui.add_space(4.0);
            self.ui_filter(ui);
            ui.add_space(4.0);
        });
        egui::CentralPanel::default().show(ui, |ui| self.ui_grid(ui));
        self.ui_delete_folder(ui.ctx());
    }

    /// Change the library and the catalog, and update what is shown.
    fn change_library<T>(
        &mut self,
        change: impl FnOnce(&mut Library, &Catalog) -> Result<T, ServiceError>,
    ) -> Option<T> {
        let catalog = self.catalog.as_ref()?;
        let result = change(&mut self.library.library, catalog);
        self.library.refresh();
        match result {
            Ok(value) => Some(value),
            Err(e) => {
                self.show_error("Failed to change the library", &e);
                None
            }
        }
    }

    /// Open a photo from the grid.
    fn open_from_library(&mut self, ctx: &egui::Context, id: ImageId) {
        let Some(image) = self.library.library.image(id) else {
            return;
        };
        let path = image.path.clone();
        self.open(ctx, path, Some(id));
    }

    pub(crate) fn handle_library_shortcuts(&mut self, ctx: &egui::Context) {
        const NUMBERS: [egui::Key; 6] = [
            egui::Key::Num0,
            egui::Key::Num1,
            egui::Key::Num2,
            egui::Key::Num3,
            egui::Key::Num4,
            egui::Key::Num5,
        ];
        let pressed = |modifiers, key| ctx.input_mut(|i| i.consume_key(modifiers, key));
        let none = egui::Modifiers::NONE;

        if pressed(egui::Modifiers::COMMAND, egui::Key::A) {
            self.library.selection.ids = self.library.visible.iter().copied().collect();
        }
        let columns = self.library.columns as isize;
        for (key, distance) in [
            (egui::Key::ArrowLeft, -1),
            (egui::Key::ArrowRight, 1),
            (egui::Key::ArrowUp, -columns),
            (egui::Key::ArrowDown, columns),
        ] {
            if pressed(none, key) {
                self.library.move_selection(distance);
            }
        }

        let ids = self.library.selected();
        if ids.is_empty() {
            return;
        }
        for (rating, key) in (0..).zip(NUMBERS) {
            if pressed(none, key) {
                self.change_library(|library, catalog| library.set_rating(catalog, &ids, rating));
            }
        }
        for (key, flag) in [
            (egui::Key::P, Flag::Pick),
            (egui::Key::X, Flag::Reject),
            (egui::Key::U, Flag::None),
        ] {
            if pressed(none, key) {
                self.change_library(|library, catalog| library.set_flag(catalog, &ids, flag));
            }
        }
        if pressed(none, egui::Key::Enter)
            && let Some(id) = self.library.selection.current.or(ids.first().copied())
        {
            self.open_from_library(ctx, id);
        }
    }

    /// Render the tree of virtual folders.
    fn ui_folders(&mut self, ui: &mut egui::Ui) {
        let mut action = None;
        ui.add_space(6.0);
        ui.add_enabled_ui(self.catalog.is_some(), |ui| {
            let button = egui::Button::new("Import photos…");
            if ui.add_sized([ui.available_width(), 26.0], button).clicked() {
                let folder = match self.library.place {
                    Place::Folder(id) => Some(id),
                    _ => None,
                };
                action = Some(FolderAction::Import(folder));
            }
        });
        ui.separator();

        let view = &mut self.library;
        for (place, name, count) in [
            (Place::AllPhotos, "All photos", view.counts.all),
            (Place::Unsorted, "In no folder", view.counts.unsorted),
        ] {
            let row = FolderRow::new(ui, 0, view.place == place);
            if row.paint(ui, name, count).clicked() {
                action = Some(FolderAction::Show(place));
            }
        }

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.strong("Folders").on_hover_text(
                "Folders exist only in Lumenark. A photo can be in several of them, \
                 and its file is never moved",
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let selected = match view.place {
                    Place::Folder(id) => Some(id),
                    _ => None,
                };
                ui.add_enabled_ui(selected.is_some(), |ui| {
                    ui.menu_button("…", |ui| {
                        if let Some(id) = selected {
                            ui_folder_menu(ui, id, &mut action);
                        }
                    })
                    .response
                    .on_hover_text("Selected folder")
                    .on_disabled_hover_text("Select a folder first");
                });
                if ui.button("+").on_hover_text("New folder").clicked() {
                    action = Some(FolderAction::Create(None));
                }
            });
        });

        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                view.ui_subfolders(ui, None, 0, &mut action);
                if view.library.folders().is_empty() {
                    ui.weak("Create a folder, then drag photos onto it.");
                }
            });
        if let Some(action) = action {
            self.apply_folder_action(ui.ctx(), action);
        }
    }

    fn apply_folder_action(&mut self, ctx: &egui::Context, action: FolderAction) {
        let view = &mut self.library;
        match action {
            FolderAction::Show(place) => {
                view.place = place;
                view.refresh();
            }
            FolderAction::Create(parent) => {
                let name = "New folder";
                let id = self.change_library(|library, catalog| {
                    library.create_folder(catalog, parent, name)
                });
                if let Some(id) = id {
                    self.rename_folder_inline(id);
                }
            }
            FolderAction::StartRenaming(id) => self.rename_folder_inline(id),
            FolderAction::Rename(id, name) => {
                self.change_library(|library, catalog| library.rename_folder(catalog, id, &name));
            }
            FolderAction::AskToDelete(id) => view.folder_to_delete = Some(id),
            FolderAction::Import(folder) => self.open_import_dialog(ctx, folder),
            FolderAction::Toggle(id) => {
                if !view.closed_folders.remove(&id) {
                    view.closed_folders.insert(id);
                }
            }
            FolderAction::AddPhotos(id, photos) => self.add_to_folder(id, &photos),
        }
    }

    /// Show the text field for the name of a folder.
    fn rename_folder_inline(&mut self, id: FolderId) {
        let view = &mut self.library;
        let folders = view.library.folders();
        if let Some(folder) = folders.iter().find(|folder| folder.id == id) {
            view.renamed_folder = Some((id, folder.name.clone()));
            if let Some(parent) = folder.parent {
                view.closed_folders.remove(&parent);
            }
        }
    }

    fn add_to_folder(&mut self, folder: FolderId, ids: &[ImageId]) {
        let added = ids.len() - self.library.library.count_in_folder(folder, ids);
        let result =
            self.change_library(|library, catalog| library.add_to_folder(catalog, folder, ids));
        if result.is_some() {
            let folders = self.library.library.folders();
            let name = folders.iter().find(|f| f.id == folder).map(|f| &f.name);
            let name = name.cloned().unwrap_or_default();
            self.show_status(match added {
                0 => format!("Already in {name}"),
                _ => format!("Added {} to {name}", photo_count(added)),
            });
        }
    }

    /// Ask before deleting a folder.
    fn ui_delete_folder(&mut self, ctx: &egui::Context) {
        let Some(id) = self.library.folder_to_delete else {
            return;
        };
        let folders = self.library.library.folders();
        let name = folders.iter().find(|f| f.id == id).map(|f| f.name.clone());
        let mut is_confirmed = false;
        let modal = egui::Modal::new(egui::Id::unique("delete_folder")).show(ctx, |ui| {
            ui.set_width(320.0);
            ui.heading(format!("Delete {}?", name.unwrap_or_default()));
            ui.label("Its subfolders are deleted as well. All photos stay in the library.");
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                is_confirmed = ui.button("Delete folder").clicked();
                if ui.button("Cancel").clicked() {
                    ui.close();
                }
            });
        });
        if is_confirmed {
            self.change_library(|library, catalog| library.delete_folder(catalog, id));
        }
        if is_confirmed || modal.should_close() {
            self.library.folder_to_delete = None;
        }
    }

    /// Render the conditions for the photos in the grid.
    fn ui_filter(&mut self, ui: &mut egui::Ui) {
        let view = &mut self.library;
        let mut filter = view.filter.clone();
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut filter.text)
                    .hint_text("File name")
                    .desired_width(120.0),
            );
            ui.label("At least");
            if let Some(rating) = ui_stars(ui, filter.min_rating) {
                filter.min_rating = rating;
            }
            ui.separator();
            for (flag, name) in [
                (Flag::Pick, "Picks"),
                (Flag::None, "No flag"),
                (Flag::Reject, "Rejects"),
            ] {
                let is_on = filter.flag == Some(flag);
                if ui.selectable_label(is_on, name).clicked() {
                    filter.flag = (!is_on).then_some(flag);
                }
            }
            ui.separator();
            for label in ColorLabel::ALL {
                let is_on = filter.labels.contains(&label);
                if ui_label_button(ui, label, is_on) {
                    if is_on {
                        filter.labels.retain(|other| *other != label);
                    } else {
                        filter.labels.push(label);
                    }
                }
            }
            ui.separator();
            let [from, to] = &mut view.dates;
            // Keep the dates in one line.
            if ui.available_size_before_wrap().x < 260.0 {
                ui.end_row();
            }
            ui.horizontal(|ui| {
                ui.label("From");
                filter.from = ui_date(ui, from);
                ui.label("to");
                filter.to = ui_date(ui, to);
            });
            let is_active = filter.is_active() || view.dates.iter().any(|text| !text.is_empty());
            let clear = egui::Button::new("Clear filter");
            if ui.add_enabled(is_active, clear).clicked() {
                filter = PhotoFilter::default();
                view.dates = Default::default();
            }
        });
        ui.horizontal(|ui| {
            let total = match view.place {
                Place::AllPhotos => view.counts.all,
                Place::Unsorted => view.counts.unsorted,
                Place::Folder(id) => view.counts.folders.get(&id).copied().unwrap_or_default(),
            };
            let selected = view.selection.ids.len();
            let shown = view.visible.len();
            ui.weak(format!("{shown} of {total} shown, {selected} selected"));
            if ui.small_button("Select all").clicked() {
                view.selection.ids = view.visible.iter().copied().collect();
            }
            if ui.small_button("Select none").clicked() {
                view.selection = PhotoSelection::default();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let slider = egui::Slider::new(&mut view.cell_width, 110.0..=380.0);
                ui.add(slider.show_value(false))
                    .on_hover_text("Size of the photos");
            });
        });
        if filter != view.filter {
            view.filter = filter;
            view.refresh();
        }
    }

    /// Render the photos.
    fn ui_grid(&mut self, ui: &mut egui::Ui) {
        if self.library.visible.is_empty() {
            self.ui_empty_grid(ui);
            return;
        }
        let mut action = None;
        let view = &mut self.library;
        let columns = ((ui.available_width() + GAP) / (view.cell_width + GAP)).max(1.0) as usize;
        view.columns = columns;
        let cell = vec2(view.cell_width, view.cell_width * 0.75 + FOOTER);
        let step = cell + Vec2::splat(GAP);
        let rows = view.visible.len().div_ceil(columns);

        let mut shown = Vec::new();
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show_viewport(ui, |ui, viewport| {
                ui.set_height(rows as f32 * step.y);
                ui.set_width(ui.available_width());
                let origin = ui.max_rect().min;
                let rect_of = |index: usize| {
                    let position = vec2((index % columns) as f32, (index / columns) as f32);
                    Rect::from_min_size(origin + position * step, cell)
                };
                if std::mem::take(&mut view.scroll_to_current)
                    && let current = view.selection.current
                    && let Some(index) = view.visible.iter().position(|id| Some(*id) == current)
                {
                    ui.scroll_to_rect(rect_of(index), None);
                }
                let first = (viewport.top() / step.y).max(0.0) as usize * columns;
                let last = (viewport.bottom() / step.y).ceil().max(0.0) as usize * columns;
                for index in first..last.min(view.visible.len()) {
                    shown.push(view.visible[index]);
                    view.ui_photo(ui, index, rect_of(index), &mut action);
                }
            });
        self.request_thumbnails(ui.ctx(), &shown);
        ui_dragged_photos(ui.ctx());
        if let Some(action) = action {
            self.apply_photo_action(ui.ctx(), action);
        }
    }

    fn ui_empty_grid(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.35);
            if self.catalog.is_none() {
                ui.label("The library is not available. You can still open single photos.");
            } else if self.library.filter.is_active() {
                ui.label("No photo matches the filter.");
            } else if self.library.counts.all > 0 {
                ui.label("No photos here. Drag some onto a folder to add them.");
            } else {
                ui.heading("Your library is empty");
                ui.add_space(8.0);
                if ui.button("Import photos…").clicked() {
                    self.open_import_dialog(ui.ctx(), None);
                }
            }
        });
    }

    fn apply_photo_action(&mut self, ctx: &egui::Context, action: PhotoAction) {
        let ids = self.library.selected();
        match action {
            PhotoAction::Open => {
                let current = self.library.selection.current;
                let current = current.filter(|id| ids.contains(id));
                if let Some(id) = current.or(ids.first().copied()) {
                    self.open_from_library(ctx, id);
                }
            }
            PhotoAction::AddTo(folder) => self.add_to_folder(folder, &ids),
            PhotoAction::RemoveFrom(folder) => {
                let result = self.change_library(|library, catalog| {
                    library.remove_from_folder(catalog, folder, &ids)
                });
                if result.is_some() {
                    let count = photo_count(ids.len());
                    self.show_status(format!("Removed {count} from the folder"));
                }
            }
            PhotoAction::AddToNewFolder => {
                let id = self.change_library(|library, catalog| {
                    let id = library.create_folder(catalog, None, "New folder")?;
                    library.add_to_folder(catalog, id, &ids)?;
                    Ok(id)
                });
                if let Some(id) = id {
                    self.rename_folder_inline(id);
                }
            }
        }
    }

    /// Render what is known about the selected photos, and controls to change it.
    fn ui_details(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        let ids = self.library.selected();
        let library = &self.library.library;
        let images: Vec<_> = ids.iter().filter_map(|id| library.image(*id)).collect();
        let Some(&first) = images.first() else {
            ui.weak("Select a photo to rate it or to add it to folders.");
            ui.weak("Double-click a photo to edit it.");
            return;
        };

        let mut action = None;
        if images.len() == 1 {
            ui.strong(&first.filename);
        } else {
            ui.strong(photo_count(images.len()));
        }
        if ui.button("Open").on_hover_text("Edit this photo").clicked() {
            action = Some(PhotoAction::Open);
        }

        // Shows a value only if all photos have it.
        let same = |equal: &dyn Fn(&&lumenark_core::ImageRef) -> bool| images.iter().all(equal);
        let rating = same(&|i| i.rating == first.rating).then_some(first.rating);
        let label = same(&|i| i.label == first.label).then_some(first.label);
        let flag = same(&|i| i.flag == first.flag).then_some(first.flag);
        ui.separator();
        let new_rating = ui
            .horizontal(|ui| ui_stars(ui, rating.unwrap_or_default()))
            .inner;
        let mut new_flag = None;
        ui.horizontal(|ui| {
            for (value, name, key) in [
                (Flag::Pick, "Pick", "P"),
                (Flag::None, "No flag", "U"),
                (Flag::Reject, "Reject", "X"),
            ] {
                let button = ui.selectable_label(flag == Some(value), name);
                if button.on_hover_text(key).clicked() {
                    new_flag = Some(value);
                }
            }
        });
        let mut new_label = None;
        ui.horizontal(|ui| {
            for value in ColorLabel::ALL {
                let is_on = label == Some(Some(value));
                if ui_label_button(ui, value, is_on) {
                    new_label = Some((!is_on).then_some(value));
                }
            }
        });

        ui.separator();
        let config = egui::containers::menu::MenuConfig::new()
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
        egui::containers::menu::MenuButton::new("Folders ⏷")
            .config(config)
            .ui(ui, |ui| {
                self.library.ui_folder_choice(ui, &ids, &mut action)
            });
        self.library.ui_remove_from_folder(ui, &mut action);

        if images.len() == 1 {
            ui.separator();
            if self.library.thumbnails.is_missing(first.id) {
                ui.colored_label(ui.visuals().error_fg_color, "The file is missing")
                    .on_hover_text("Import the folder it is in now to find it again");
            }
            ui.weak("Location");
            ui.label(first.path.display().to_string());
            if let Some(time) = first.captured_at {
                ui.weak("Date");
                ui.label(time.format("%Y-%m-%d %H:%M").to_string());
            }
            ui.weak("Size");
            ui.label(format!("{}×{}", first.width, first.height));
        }

        if let Some(rating) = new_rating {
            self.change_library(|library, catalog| library.set_rating(catalog, &ids, rating));
        }
        if let Some(flag) = new_flag {
            self.change_library(|library, catalog| library.set_flag(catalog, &ids, flag));
        }
        if let Some(label) = new_label {
            self.change_library(|library, catalog| library.set_label(catalog, &ids, label));
        }
        if let Some(action) = action {
            self.apply_photo_action(ui.ctx(), action);
        }
    }
}

impl LibraryView {
    /// Render the folders in `parent`, and their subfolders.
    fn ui_subfolders(
        &mut self,
        ui: &mut egui::Ui,
        parent: Option<FolderId>,
        depth: usize,
        action: &mut Option<FolderAction>,
    ) {
        let all = self.library.folders();
        let folders: Vec<_> = all.iter().filter(|f| f.parent == parent).cloned().collect();
        for folder in folders {
            let id = folder.id;
            if let Some((_, name)) = self.renamed_folder.as_mut().filter(|(r, _)| *r == id) {
                if let Some(is_accepted) = ui_folder_name(ui, id, name) {
                    let name = name.trim().to_string();
                    if is_accepted && !name.is_empty() && name != folder.name {
                        *action = Some(FolderAction::Rename(id, name));
                    }
                    self.renamed_folder = None;
                }
            } else {
                self.ui_folder(ui, &folder, depth, action);
            }
            if !self.closed_folders.contains(&id) {
                self.ui_subfolders(ui, Some(id), depth + 1, action);
            }
        }
    }

    fn ui_folder(
        &self,
        ui: &mut egui::Ui,
        folder: &lumenark_core::Folder,
        depth: usize,
        action: &mut Option<FolderAction>,
    ) {
        let id = folder.id;
        let row = FolderRow::new(ui, depth, self.place == Place::Folder(id));
        let count = self.counts.folders.get(&id).copied().unwrap_or_default();
        let has_subfolders = |f: &lumenark_core::Folder| f.parent == Some(id);
        let arrow = row.arrow;
        let response = row.paint(ui, &folder.name, count);
        if self.library.folders().iter().any(has_subfolders) {
            let is_open = !self.closed_folders.contains(&id);
            let arrow_id = ui.scope_id().with(("folder arrow", id));
            let response = ui.interact(arrow, arrow_id, Sense::click());
            let openness = if is_open { 1.0 } else { 0.0 };
            let shape = response.clone().with_new_rect(arrow.shrink(4.0));
            egui::collapsing_header::paint_default_icon(ui, openness, &shape);
            if response.clicked() {
                *action = Some(FolderAction::Toggle(id));
            }
        }

        if response.clicked() {
            *action = Some(FolderAction::Show(Place::Folder(id)));
        }
        if response.dnd_hover_payload::<DraggedPhotos>().is_some() {
            let stroke = egui::Stroke::new(2.0, ui.visuals().selection.bg_fill);
            let inside = egui::StrokeKind::Inside;
            ui.painter().rect_stroke(response.rect, 3.0, stroke, inside);
        }
        if let Some(photos) = response.dnd_release_payload::<DraggedPhotos>() {
            *action = Some(FolderAction::AddPhotos(id, photos.0.clone()));
        }
        response.context_menu(|ui| ui_folder_menu(ui, id, action));
    }

    /// Render one photo of the grid.
    fn ui_photo(
        &mut self,
        ui: &mut egui::Ui,
        index: usize,
        rect: Rect,
        action: &mut Option<PhotoAction>,
    ) {
        let id = self.visible[index];
        let Some(image) = self.library.image(id) else {
            return;
        };
        let response = ui.interact(rect, ui.scope_id().with(id), Sense::click_and_drag());
        let is_selected = self.selection.ids.contains(&id);
        let visuals = ui.visuals();
        let painter = ui.painter_at(rect.expand(1.0));

        let highlight = visuals.selection.bg_fill;
        painter.rect_filled(rect, 4.0, visuals.widgets.inactive.weak_bg_fill);
        let area = Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - FOOTER));
        let area = area.shrink(4.0);
        let weak = visuals.weak_text_color();
        if let Some(texture) = self.thumbnails.get(id) {
            let size = texture.resolution_vec2();
            let scale = (area.width() / size.x).min(area.height() / size.y);
            let photo = Rect::from_center_size(area.center(), size * scale);
            let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            let tint = match image.flag {
                Flag::Reject => Color32::from_gray(90),
                _ => Color32::WHITE,
            };
            painter.image(texture.id(), photo, whole, tint);
        } else if self.thumbnails.has_failed(id) {
            let font = FontId::proportional(12.0);
            painter.text(
                area.center(),
                Align2::CENTER_CENTER,
                "No preview",
                font,
                weak,
            );
        }

        // Badges on top of the photo.
        let badge = |position: egui::Pos2, align: Align2, text: &str, color| {
            let galley = painter.layout_no_wrap(text.into(), FontId::proportional(12.0), color);
            let badge = align.anchor_size(position, galley.size() + vec2(8.0, 4.0));
            painter.rect_filled(badge, 3.0, Color32::from_black_alpha(190));
            painter.galley(badge.min + vec2(4.0, 2.0), galley, color);
        };
        match image.flag {
            Flag::Pick => badge(area.min, Align2::LEFT_TOP, "⚑", Color32::WHITE),
            Flag::Reject => badge(area.min, Align2::LEFT_TOP, "✖", REJECT_COLOR),
            Flag::None => {}
        }
        if image.variant > 0 {
            let text = format!("Copy {}", image.variant);
            badge(area.right_top(), Align2::RIGHT_TOP, &text, Color32::WHITE);
        }
        if self.thumbnails.is_missing(id) {
            badge(
                area.right_bottom(),
                Align2::RIGHT_BOTTOM,
                "Missing",
                REJECT_COLOR,
            );
        }

        // The line below the photo.
        let line = rect.bottom() - FOOTER / 2.0;
        let mut right = rect.right() - 8.0;
        if let Some(label) = image.label {
            let dot = Rect::from_center_size(pos2(right - 5.0, line), Vec2::splat(10.0));
            painter.rect_filled(dot, 2.0, label_color(label));
            right -= 16.0;
        }
        if image.rating > 0 {
            let stars = "★".repeat(image.rating.into());
            let font = FontId::proportional(11.0);
            let end = pos2(right, line);
            let color = visuals.text_color();
            right = painter
                .text(end, Align2::RIGHT_CENTER, stars, font, color)
                .left()
                - 6.0;
        }
        let name = Rect::from_min_max(
            pos2(rect.left() + 8.0, rect.bottom() - FOOTER),
            pos2(right, rect.bottom()),
        );
        let start = name.left_center();
        let font = FontId::proportional(12.0);
        ui.painter_at(name.intersect(ui.clip_rect())).text(
            start,
            Align2::LEFT_CENTER,
            &image.filename,
            font,
            weak,
        );
        if is_selected {
            let stroke = egui::Stroke::new(2.0, highlight);
            painter.rect_stroke(rect, 4.0, stroke, egui::StrokeKind::Inside);
        }

        self.handle_photo_input(ui, &response, id, action);
    }

    fn handle_photo_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        id: ImageId,
        action: &mut Option<PhotoAction>,
    ) {
        if response.double_clicked() {
            self.selection
                .click(&self.visible, id, egui::Modifiers::NONE);
            *action = Some(PhotoAction::Open);
        } else if response.clicked() {
            let modifiers = ui.input(|i| i.modifiers);
            self.selection.click(&self.visible, id, modifiers);
        }
        // Dragging or right-clicking another photo is not about the selected ones.
        if (response.drag_started() || response.secondary_clicked())
            && !self.selection.ids.contains(&id)
        {
            self.selection
                .click(&self.visible, id, egui::Modifiers::NONE);
        }
        if response.drag_started() {
            response.dnd_set_drag_payload(DraggedPhotos(self.selected()));
        }
        response.context_menu(|ui| {
            let ids = self.selected();
            if ui.button("Open").clicked() {
                *action = Some(PhotoAction::Open);
            }
            ui.menu_button("Folders", |ui| self.ui_folder_choice(ui, &ids, action));
            self.ui_remove_from_folder(ui, action);
        });
        if let Some(image) = self.library.image(id)
            && !response.context_menu_opened()
        {
            response
                .clone()
                .on_hover_text_at_pointer(image.path.display().to_string());
        }
    }

    /// Render a check box for each folder, to choose where photos are shown.
    fn ui_folder_choice(
        &self,
        ui: &mut egui::Ui,
        ids: &[ImageId],
        action: &mut Option<PhotoAction>,
    ) {
        egui::ScrollArea::vertical()
            .max_height(320.0)
            .show(ui, |ui| self.ui_folder_checks(ui, None, 0, ids, action));
        if !self.library.folders().is_empty() {
            ui.separator();
        }
        if ui.button("+ New folder").clicked() {
            *action = Some(PhotoAction::AddToNewFolder);
            ui.close();
        }
    }

    fn ui_folder_checks(
        &self,
        ui: &mut egui::Ui,
        parent: Option<FolderId>,
        depth: usize,
        ids: &[ImageId],
        action: &mut Option<PhotoAction>,
    ) {
        let folders = self.library.folders().iter();
        for folder in folders.filter(|folder| folder.parent == parent) {
            let count = self.library.count_in_folder(folder.id, ids);
            let mut is_checked = count == ids.len();
            let is_mixed = count > 0 && !is_checked;
            ui.horizontal(|ui| {
                ui.add_space(depth as f32 * 14.0);
                let check = egui::Checkbox::new(&mut is_checked, &folder.name);
                if ui.add(check.indeterminate(is_mixed)).changed() {
                    *action = Some(if is_checked {
                        PhotoAction::AddTo(folder.id)
                    } else {
                        PhotoAction::RemoveFrom(folder.id)
                    });
                }
            });
            self.ui_folder_checks(ui, Some(folder.id), depth + 1, ids, action);
        }
    }

    fn ui_remove_from_folder(&self, ui: &mut egui::Ui, action: &mut Option<PhotoAction>) {
        if let Place::Folder(id) = self.place
            && ui
                .button("Remove from this folder")
                .on_hover_text("The photo stays in the library and in its other folders")
                .clicked()
        {
            *action = Some(PhotoAction::RemoveFrom(id));
        }
    }
}

/// A line in the list of folders.
struct FolderRow {
    response: egui::Response,
    /// Space for the arrow that shows subfolders.
    arrow: Rect,
    is_selected: bool,
}

impl FolderRow {
    const HEIGHT: f32 = 22.0;
    const INDENT: f32 = 14.0;

    fn new(ui: &mut egui::Ui, depth: usize, is_selected: bool) -> Self {
        let size = vec2(ui.available_width(), Self::HEIGHT);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        let start = rect.min + vec2(depth as f32 * Self::INDENT, 0.0);
        let arrow = Rect::from_min_size(start, vec2(18.0, Self::HEIGHT));
        Self {
            response,
            arrow,
            is_selected,
        }
    }

    fn paint(self, ui: &egui::Ui, name: &str, count: usize) -> egui::Response {
        let rect = self.response.rect;
        let visuals = ui.visuals();
        let color = if self.is_selected {
            ui.painter()
                .rect_filled(rect, 3.0, visuals.selection.bg_fill);
            visuals.selection.stroke.color
        } else {
            if self.response.hovered() {
                let hovered = visuals.widgets.inactive.weak_bg_fill;
                ui.painter().rect_filled(rect, 3.0, hovered);
            }
            visuals.text_color()
        };
        let end = rect.right_center() - vec2(6.0, 0.0);
        let font = FontId::proportional(12.0);
        let align = Align2::RIGHT_CENTER;
        let count = ui.painter().text(end, align, count, font, color);
        let start = pos2(self.arrow.right() + 2.0, rect.center().y);
        let space = Rect::from_min_max(
            pos2(start.x, rect.top()),
            pos2(count.left() - 6.0, rect.bottom()),
        );
        let font = egui::TextStyle::Body.resolve(ui.style());
        ui.painter_at(space.intersect(ui.clip_rect())).text(
            start,
            Align2::LEFT_CENTER,
            name,
            font,
            color,
        );
        self.response
    }
}

fn ui_folder_menu(ui: &mut egui::Ui, id: FolderId, action: &mut Option<FolderAction>) {
    if ui.button("Import into folder…").clicked() {
        *action = Some(FolderAction::Import(Some(id)));
    }
    if ui.button("New subfolder").clicked() {
        *action = Some(FolderAction::Create(Some(id)));
    }
    if ui.button("Rename").clicked() {
        *action = Some(FolderAction::StartRenaming(id));
    }
    if ui.button("Delete…").clicked() {
        *action = Some(FolderAction::AskToDelete(id));
    }
}

/// Edit the name of a folder. Returns whether to use it once the user is done.
fn ui_folder_name(ui: &mut egui::Ui, id: FolderId, name: &mut String) -> Option<bool> {
    let field = ui.make_persistent_id(("folder name", id));
    let is_new = ui.ctx().memory(|memory| !memory.has_focus(field))
        && egui::TextEdit::load_state(ui.ctx(), field).is_none();
    let width = ui.available_width();
    let mut output = egui::TextEdit::singleline(name)
        .id(field)
        .desired_width(width)
        .show(ui);
    if is_new {
        // Typing replaces the old name.
        let range = egui::text::CCursorRange::two(
            egui::text::CCursor::new(0),
            egui::text::CCursor::new(name.chars().count()),
        );
        output.state.cursor.set_char_range(Some(range));
        output.state.store(ui.ctx(), field);
        output.response.request_focus();
        return None;
    }
    if output.response.lost_focus() {
        ui.ctx()
            .data_mut(|data| data.remove::<egui::text_edit::TextEditState>(field));
        return Some(!ui.input(|i| i.key_pressed(egui::Key::Escape)));
    }
    None
}

/// Show the number of dragged photos next to the pointer.
fn ui_dragged_photos(ctx: &egui::Context) {
    let Some(photos) = egui::DragAndDrop::payload::<DraggedPhotos>(ctx) else {
        return;
    };
    let Some(pointer) = ctx.pointer_interact_pos() else {
        return;
    };
    egui::Area::new(egui::Id::unique("dragged photos"))
        .order(egui::Order::Tooltip)
        .interactable(false)
        .fixed_pos(pointer + vec2(14.0, 10.0))
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| ui.label(photo_count(photos.0.len())));
        });
}

/// Render five stars. Returns the new rating after a click, which is 0 when the
/// user clicks the current one.
fn ui_stars(ui: &mut egui::Ui, rating: u8) -> Option<u8> {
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

/// Render a color label. Returns whether it was clicked.
fn ui_label_button(ui: &mut egui::Ui, label: ColorLabel, is_on: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
    ui.painter()
        .rect_filled(rect.shrink(3.0), 2.0, label_color(label));
    if is_on || response.hovered() {
        let stroke = egui::Stroke::new(if is_on { 2.0 } else { 1.0 }, ui.visuals().text_color());
        let inside = egui::StrokeKind::Inside;
        ui.painter().rect_stroke(rect, 3.0, stroke, inside);
    }
    let name = label.as_str();
    let name = name[..1].to_uppercase() + &name[1..];
    response.on_hover_text(name).clicked()
}

/// Render a field for a date. Returns `None` while there is no valid one.
fn ui_date(ui: &mut egui::Ui, text: &mut String) -> Option<NaiveDate> {
    let date = NaiveDate::parse_from_str(text.trim(), "%Y-%m-%d").ok();
    let mut field = egui::TextEdit::singleline(text)
        .hint_text("2025-12-31")
        .desired_width(88.0);
    if date.is_none() {
        field = field.text_color(ui.visuals().error_fg_color);
    }
    ui.add(field).on_hover_text("Year-month-day");
    date
}

fn label_color(label: ColorLabel) -> Color32 {
    match label {
        ColorLabel::Red => Color32::from_rgb(225, 75, 75),
        ColorLabel::Orange => Color32::from_rgb(240, 145, 50),
        ColorLabel::Yellow => Color32::from_rgb(230, 200, 60),
        ColorLabel::Green => Color32::from_rgb(80, 180, 95),
        ColorLabel::Blue => Color32::from_rgb(75, 130, 225),
        ColorLabel::Purple => Color32::from_rgb(145, 95, 215),
        ColorLabel::Magenta => Color32::from_rgb(215, 85, 175),
    }
}

fn photo_count(count: usize) -> String {
    format!("{count} photo{}", if count == 1 { "" } else { "s" })
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
