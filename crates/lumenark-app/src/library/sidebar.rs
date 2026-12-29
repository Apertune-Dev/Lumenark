//! The sidebar of the Library module: virtual folders and keywords.
//!
//! Both are trees that work in the same way, so they share this code.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use eframe::egui::{self, Align2, Color32, FontId, Rect, Sense, pos2, vec2};
use lumenark_core::{FolderId, ImageId, KeywordId, MemberRights, Place};
use lumenark_services::Library;
use uuid::Uuid;

use crate::app::LumenarkApp;
use crate::export::presets::builtin_preset_name;
use crate::library::shared_projects::{SIGN_SIZE, ui_sign};
use crate::library::view::{DraggedPhotos, LibraryView, ProjectSettingsDialog};
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::theme;
use crate::toggle::ToggleUi;

/// A folder or a keyword.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Node {
    Folder(FolderId),
    Keyword(KeywordId),
}

impl Node {
    fn of_place(place: Place) -> Option<Self> {
        match place {
            Place::Folder(id) => Some(Self::Folder(id)),
            Place::Keyword(id) => Some(Self::Keyword(id)),
            Place::AllPhotos | Place::Unsorted => None,
        }
    }

    fn place(self) -> Place {
        match self {
            Self::Folder(id) => Place::Folder(id),
            Self::Keyword(id) => Place::Keyword(id),
        }
    }

    fn is_folder(self) -> bool {
        matches!(self, Self::Folder(_))
    }
}

/// What the sidebar shows about a node.
#[derive(Debug, Clone)]
pub(crate) struct Entry {
    pub node: Node,
    pub name: String,
    pub is_smart: bool,
    pub is_project: bool,
}

/// Folders or keywords by their parent, in the order in which they are shown.
#[derive(Default)]
pub(crate) struct NodeTree {
    children: HashMap<Option<Node>, Vec<Entry>>,
    parents: HashMap<Node, (Option<Node>, String)>,
    projects: HashSet<Node>,
}

impl NodeTree {
    pub fn of_folders(library: &Library) -> Self {
        let mut tree = Self::default();
        for folder in library.folders() {
            let entry = Entry {
                node: Node::Folder(folder.id),
                name: folder.name.clone(),
                is_smart: folder.rule.is_some(),
                is_project: folder.is_project,
            };
            tree.insert(folder.parent.map(Node::Folder), entry);
        }
        tree
    }

    pub fn of_keywords(library: &Library) -> Self {
        let mut tree = Self::default();
        for keyword in library.keywords() {
            let entry = Entry {
                node: Node::Keyword(keyword.id),
                name: keyword.name.clone(),
                is_smart: false,
                is_project: false,
            };
            tree.insert(keyword.parent.map(Node::Keyword), entry);
        }
        tree
    }

    fn insert(&mut self, parent: Option<Node>, entry: Entry) {
        self.parents
            .insert(entry.node, (parent, entry.name.clone()));
        if entry.is_project {
            self.projects.insert(entry.node);
        }
        self.children.entry(parent).or_default().push(entry);
    }

    pub fn children(&self, parent: Option<Node>) -> &[Entry] {
        self.children.get(&parent).map_or(&[], Vec::as_slice)
    }

    fn name(&self, node: Node) -> Option<&str> {
        self.parents.get(&node).map(|(_, name)| name.as_str())
    }

    /// Names of a node and the nodes around it.
    pub fn path(&self, node: Node) -> String {
        let mut names = Vec::new();
        let mut next = Some(node);
        while let Some((parent, name)) = next.and_then(|node| self.parents.get(&node)) {
            names.push(name.as_str());
            next = *parent;
        }
        names.reverse();
        names.join("/")
    }

    /// Whether `inner` is `outer` or somewhere inside of it.
    fn contains(&self, outer: Node, inner: Node) -> bool {
        let mut next = Some(inner);
        while let Some(node) = next {
            if node == outer {
                return true;
            }
            next = self.parents.get(&node).and_then(|(parent, _)| *parent);
        }
        false
    }

    /// All entries, with everything inside of an entry directly after it.
    pub fn all(&self) -> Vec<&Entry> {
        let mut all = Vec::new();
        let mut next: Vec<_> = self.children(None).iter().rev().collect();
        while let Some(entry) = next.pop() {
            all.push(entry);
            next.extend(self.children(Some(entry.node)).iter().rev());
        }
        all
    }

    /// Whether `node` can be put into `target`, where `None` is the top level.
    fn accepts(&self, node: Node, target: Option<&Entry>) -> bool {
        // Projects must stay at the top level.
        if self.projects.contains(&node) && target.is_some() {
            return false;
        }
        target.is_none_or(|target| {
            target.node.is_folder() == node.is_folder()
                && !target.is_smart
                && !self.contains(node, target.node)
        })
    }
}

/// A folder or keyword that is dragged in the sidebar.
struct DraggedNode(Node);

/// Something to do with a folder or keyword.
enum Action {
    Show(Place),
    CreateFolder(Option<FolderId>),
    CreateProject,
    CreateKeyword(Option<KeywordId>),
    StartRenaming(Node),
    Rename(Node, String),
    AskToDelete(Node),
    Import(Option<FolderId>),
    Watch,
    /// Compare how the photos of the grid look.
    FindSimilar,
    EditRule(FolderId),
    ProjectSettings(FolderId),
    /// Share a project with other computers.
    Share(FolderId),
    /// Show what a shared project needs.
    OpenShared(Uuid),
    Members(Uuid),
    SyncNow(Uuid),
    StopSharing(Uuid),
    Leave(Uuid),
    Toggle(Node),
    AddPhotos(Node, Vec<ImageId>),
    Move(Node, Option<Node>),
    Merge(KeywordId, KeywordId),
}

impl LumenarkApp {
    /// Render the places, folders, and keywords.
    pub(crate) fn ui_sidebar(&mut self, ui: &mut egui::Ui) {
        let mut action = None;
        let localization = self.localization.clone();
        ui.add_space(6.0);
        ui.add_enabled_ui(self.catalog.is_some(), |ui| {
            let button = egui::Button::new(localization.text(MessageId::LibraryImportPhotos));
            if ui.add_sized([ui.available_width(), 26.0], button).clicked() {
                action = Some(Action::Import(self.library.folder_for_import()));
            }
            if !self.watch.is_running() {
                self.ui_tether_button(ui);
                let button = egui::Button::new(localization.text(MessageId::LibraryWatchFolder));
                let button = ui.add_sized([ui.available_width(), 22.0], button);
                let hint = localization.text(MessageId::LibraryWatchFolderHint);
                if button.on_hover_text(hint).clicked() {
                    action = Some(Action::Watch);
                }
            }
            let hint = localization.text(MessageId::LibraryFindSimilarHint);
            let can_search = !self.similar.is_running() && self.library.visible.len() > 1;
            ui.add_enabled_ui(can_search, |ui| {
                let button = egui::Button::new(localization.text(MessageId::LibraryFindSimilar));
                let button = ui.add_sized([ui.available_width(), 22.0], button);
                if button.on_hover_text(hint).clicked() {
                    action = Some(Action::FindSimilar);
                }
            });
        });
        ui.separator();

        let view = &mut self.library;
        for (place, name, count) in [
            (
                Place::AllPhotos,
                localization.text(MessageId::LibraryAllPhotos),
                view.counts.all,
            ),
            (
                Place::Unsorted,
                localization.text(MessageId::LibraryUnsorted),
                view.counts.unsorted,
            ),
        ] {
            let row = Row::new(ui, 0, view.place == place, Sense::click());
            if row.paint(ui, &name, count, false).0.clicked() {
                action = Some(Action::Show(place));
            }
        }

        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                let folders = Rc::clone(&view.folders);
                // Projects section: top-level folders with is_project = true.
                // The salt keeps the widget identity stable across languages.
                let create = Action::CreateProject;
                view.ui_header(
                    ui,
                    &folders,
                    &localization,
                    MessageId::LibraryProjects,
                    "Projects",
                    create,
                    &mut action,
                );
                view.ui_nodes(
                    ui,
                    &folders,
                    None,
                    0,
                    &localization,
                    &mut action,
                    Some(true),
                );
                if folders.children(None).iter().all(|e| !e.is_project) {
                    ui.weak(localization.text(MessageId::LibraryProjectsEmpty));
                }
                // Folders section: top-level folders with is_project = false.
                let create = Action::CreateFolder(None);
                view.ui_header(
                    ui,
                    &folders,
                    &localization,
                    MessageId::LibraryFolders,
                    "Folders",
                    create,
                    &mut action,
                );
                view.ui_nodes(
                    ui,
                    &folders,
                    None,
                    0,
                    &localization,
                    &mut action,
                    Some(false),
                );
                if folders.children(None).iter().all(|e| e.is_project) {
                    ui.weak(localization.text(MessageId::LibraryFoldersEmpty));
                }
                let keywords = Rc::clone(&view.keywords);
                let create = Action::CreateKeyword(None);
                view.ui_header(
                    ui,
                    &keywords,
                    &localization,
                    MessageId::LibraryKeywords,
                    "Keywords",
                    create,
                    &mut action,
                );
                view.ui_nodes(ui, &keywords, None, 0, &localization, &mut action, None);
                if keywords.children(None).is_empty() {
                    ui.weak(localization.text(MessageId::LibraryKeywordsEmpty));
                }
            });
        ui_dragged_node(ui.ctx(), view);
        if let Some(action) = action {
            self.apply_node_action(ui.ctx(), action);
        }
    }

    fn apply_node_action(&mut self, ctx: &egui::Context, action: Action) {
        let view = &mut self.library;
        match action {
            Action::Show(place) => {
                view.place = place;
                view.refresh();
            }
            Action::CreateFolder(parent) => {
                let id = self.change_library(|library, catalog| {
                    library.create_folder(catalog, parent, "New folder")
                });
                if let Some(id) = id {
                    self.library.start_renaming(Node::Folder(id));
                }
            }
            Action::CreateProject => {
                let id = self.change_library(|library, catalog| {
                    library.create_project(catalog, "New project")
                });
                if let Some(id) = id {
                    self.library.start_renaming(Node::Folder(id));
                }
            }
            Action::CreateKeyword(parent) => {
                let id = self.change_library(|library, catalog| {
                    library.create_keyword(catalog, parent, "New keyword")
                });
                if let Some(id) = id {
                    self.library.start_renaming(Node::Keyword(id));
                }
            }
            Action::StartRenaming(node) => view.start_renaming(node),
            Action::Rename(node, name) => {
                self.change_library(|library, catalog| match node {
                    Node::Folder(id) => library.rename_folder(catalog, id, &name),
                    Node::Keyword(id) => library.rename_keyword(catalog, id, &name),
                });
            }
            Action::AskToDelete(node) => view.node_to_delete = Some(node),
            Action::FindSimilar => self.find_similar(ctx, false),
            Action::Import(folder) => self.open_import_view(ctx, folder),
            Action::Watch => self.open_watch_dialog(),
            Action::EditRule(id) => view.start_editing_rule(id),
            Action::ProjectSettings(id) => self.start_editing_project_settings(id),
            Action::Share(id) => self.ask_to_share(id),
            Action::OpenShared(id) => self.open_shared_project(ctx, id),
            Action::Members(id) => self.open_members(ctx, id),
            Action::SyncNow(id) => self.sync_project_now(id),
            Action::StopSharing(id) => self.ask_to_stop_sharing(id),
            Action::Leave(id) => self.ask_to_leave(id),
            Action::Toggle(node) => {
                if !view.closed_nodes.remove(&node) {
                    view.closed_nodes.insert(node);
                }
            }
            Action::AddPhotos(node, photos) => self.add_to_node(node, &photos),
            Action::Move(node, parent) => self.move_node(node, parent),
            Action::Merge(from, into) => {
                self.change_library(|library, catalog| library.merge_keyword(catalog, from, into));
            }
        }
    }

    fn move_node(&mut self, node: Node, parent: Option<Node>) {
        let result = self.change_library(|library, catalog| match (node, parent) {
            (Node::Folder(id), Some(Node::Folder(parent))) => {
                library.move_folder(catalog, id, Some(parent))
            }
            (Node::Folder(id), _) => library.move_folder(catalog, id, None),
            (Node::Keyword(id), Some(Node::Keyword(parent))) => {
                library.move_keyword(catalog, id, Some(parent))
            }
            (Node::Keyword(id), _) => library.move_keyword(catalog, id, None),
        });
        if result.is_some()
            && let Some(parent) = parent
        {
            self.library.closed_nodes.remove(&parent);
        }
    }

    /// Open the settings dialog of a project.
    fn start_editing_project_settings(&mut self, id: FolderId) {
        let Some(catalog) = &self.catalog else {
            return;
        };
        let settings = self
            .library
            .library
            .project_settings(catalog, id)
            .ok()
            .flatten()
            .unwrap_or_default();
        // Parse the stored watermark JSON into editable fields.
        let watermark = settings
            .watermark
            .as_deref()
            .and_then(|json| serde_json::from_str::<lumenark_core::WatermarkConfig>(json).ok());
        let watermark = watermark.unwrap_or_default();
        self.library.project_settings_dialog = Some(ProjectSettingsDialog {
            folder_id: id,
            develop_preset: settings.default_develop_preset.unwrap_or_default(),
            export_preset: settings.export_preset.unwrap_or_default(),
            watermark_enabled: !watermark.is_empty(),
            watermark,
        });
    }

    /// Render the project settings dialog.
    pub(crate) fn ui_project_settings_dialog(&mut self, ctx: &egui::Context) {
        if self.library.project_settings_dialog.is_none() {
            return;
        }
        // Collect the choices before borrowing the dialog state. Values remain
        // raw persisted names; only their display labels are localized.
        let develop_presets: Vec<OptionalChoice> = self
            .preset_store
            .presets()
            .iter()
            .map(|preset| OptionalChoice {
                value: preset.name.clone(),
                label: preset.name.clone(),
            })
            .collect();
        let localization = self.localization.clone();
        let mut export_presets: Vec<OptionalChoice> =
            lumenark_services::builtin_preset_descriptors()
                .into_iter()
                .map(|builtin| OptionalChoice {
                    value: builtin.preset.name.clone(),
                    label: builtin_preset_name(&localization, &builtin),
                })
                .collect();
        export_presets.extend(
            self.export_presets
                .presets()
                .iter()
                .map(|preset| OptionalChoice {
                    value: preset.name.clone(),
                    label: preset.name.clone(),
                }),
        );

        let mut open = true;
        let mut save = false;
        let mut cancel = false;

        {
            let Some(dialog) = &mut self.library.project_settings_dialog else {
                return;
            };
            egui::Window::new(localization.text(MessageId::LibraryProjectSettingsTitle))
                // The title is display-only; this salt preserves the window
                // identity when its translation changes.
                .id(egui::Id::unique("Project settings"))
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.label(localization.text(MessageId::LibraryDefaultDevelopPreset));
                    ui_optional_choice(
                        ui,
                        "develop_preset",
                        &mut dialog.develop_preset,
                        &develop_presets,
                        &localization,
                    )
                    .on_hover_text(localization.text(MessageId::LibraryDefaultDevelopPresetHint));
                    ui.label(localization.text(MessageId::LibraryExportPreset));
                    ui_optional_choice(
                        ui,
                        "export_preset",
                        &mut dialog.export_preset,
                        &export_presets,
                        &localization,
                    )
                    .on_hover_text(localization.text(MessageId::LibraryExportPresetHint));

                    ui.separator();
                    ui.toggle(
                        &mut dialog.watermark_enabled,
                        localization.text(MessageId::SettingsWatermarkEnabled),
                    );
                    if dialog.watermark_enabled {
                        crate::settings::ui_watermark_fields(
                            ui,
                            "project_watermark",
                            &mut dialog.watermark,
                            &localization,
                        );
                    }

                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui
                            .button(localization.text(MessageId::ActionSave))
                            .clicked()
                        {
                            save = true;
                        }
                        if ui
                            .button(localization.text(MessageId::DialogCancel))
                            .clicked()
                        {
                            cancel = true;
                        }
                    });
                });
        }

        if save {
            let Some(dialog) = self.library.project_settings_dialog.take() else {
                return;
            };
            // Serialize the watermark to JSON when enabled with text.
            let watermark = if dialog.watermark_enabled && !dialog.watermark.is_empty() {
                serde_json::to_string(&dialog.watermark).ok()
            } else {
                None
            };
            let cleaned = lumenark_core::ProjectSettings {
                default_develop_preset: (!dialog.develop_preset.is_empty())
                    .then_some(dialog.develop_preset),
                export_preset: (!dialog.export_preset.is_empty()).then_some(dialog.export_preset),
                watermark,
            };
            self.change_library(|library, catalog| {
                library.set_project_settings(catalog, dialog.folder_id, &cleaned)
            });
        }
        if !open || save || cancel {
            self.library.project_settings_dialog = None;
        }
    }

    /// Show photos in a folder as well, or give them a keyword.
    pub(crate) fn add_to_node(&mut self, node: Node, ids: &[ImageId]) {
        let library = &self.library.library;
        let existing = match node {
            Node::Folder(id) => library.count_in_folder(id, ids),
            Node::Keyword(id) => library.count_with_keyword(id, ids),
        };
        let result = self.change_library(|library, catalog| match node {
            Node::Folder(id) => library.add_to_folder(catalog, id, ids),
            Node::Keyword(id) => library.add_keyword(catalog, id, ids),
        });
        if result.is_some() {
            // Owned, so the arguments do not borrow the library across the call.
            let name = self
                .library
                .tree_of(node)
                .name(node)
                .unwrap_or_default()
                .to_string();
            let added = ids.len() - existing;
            if added == 0 {
                let args = MessageArgs::new().with("name", name.as_str());
                self.show_message(MessageId::StatusAlreadyInNode, &args);
            } else {
                let args = MessageArgs::new()
                    .with("count", added)
                    .with("name", name.as_str());
                self.show_message(MessageId::StatusAddedToNode, &args);
            }
        }
    }

    /// Ask before deleting a folder or keyword.
    pub(crate) fn ui_delete_node(&mut self, ctx: &egui::Context) {
        let Some(node) = self.library.node_to_delete else {
            return;
        };
        let localization = self.localization.clone();
        let name = self.library.tree_of(node).name(node).unwrap_or_default();
        let is_shared = self.is_shared_node(node);
        let shared = if is_shared { "yes" } else { "no" };
        let (title_id, text_id) = match node {
            Node::Folder(id) if self.library.library.rule_of(Place::Folder(id)).is_some() => (
                MessageId::LibraryDeleteSmartFolderTitle,
                MessageId::LibraryDeleteSmartFolderText,
            ),
            Node::Folder(_) => (
                MessageId::LibraryDeleteFolderTitle,
                MessageId::LibraryDeleteFolderText,
            ),
            Node::Keyword(_) => (
                MessageId::LibraryDeleteKeywordTitle,
                MessageId::LibraryDeleteKeywordText,
            ),
        };
        let title = {
            let args = MessageArgs::new().with("name", name);
            localization.format(title_id, &args)
        };
        let text = match text_id {
            MessageId::LibraryDeleteKeywordText => localization.text(text_id),
            _ => {
                let args = MessageArgs::new().with("shared", shared);
                localization.format(text_id, &args)
            }
        };
        let accept = localization.text(MessageId::ActionDelete);
        if let Some(is_confirmed) = ui_confirm_localized(ctx, &localization, &title, &text, &accept)
        {
            self.library.node_to_delete = None;
            if is_confirmed {
                self.change_library(|library, catalog| match node {
                    Node::Folder(id) => library.delete_folder(catalog, id),
                    Node::Keyword(id) => library.delete_keyword(catalog, id),
                });
            }
        }
    }
}

impl LibraryView {
    pub(crate) fn tree_of(&self, node: Node) -> &NodeTree {
        if node.is_folder() {
            &self.folders
        } else {
            &self.keywords
        }
    }

    /// The selected folder, if photos can be put into it.
    pub(crate) fn folder_for_import(&self) -> Option<FolderId> {
        match self.place {
            Place::Folder(id) if self.library.rule_of(self.place).is_none() => {
                self.may_add_to(id).then_some(id)
            }
            _ => None,
        }
    }

    /// Whether photos and folders can be added to a folder. Not in projects of others that the
    /// user cannot edit.
    fn may_add_to(&self, folder: FolderId) -> bool {
        let mut node = Some(Node::Folder(folder));
        while let Some(Node::Folder(id)) = node {
            if let Some(project) = self.shared.of_folder(id) {
                return project.has_ended || project.rights.may_change_all();
            }
            let parents = &self.tree_of(Node::Folder(id)).parents;
            node = parents
                .get(&Node::Folder(id))
                .and_then(|(parent, _)| *parent);
        }
        true
    }

    /// Show the text field for the name of a folder or keyword.
    pub(crate) fn start_renaming(&mut self, node: Node) {
        let Some((parent, name)) = self.tree_of(node).parents.get(&node).cloned() else {
            return;
        };
        self.renamed_node = Some((node, name));
        if let Some(parent) = parent {
            self.closed_nodes.remove(&parent);
        }
    }

    /// Render the title of a tree with its buttons. Nodes that are dropped on it
    /// move to the top level. `salt` is the legacy English title and keeps the
    /// widget identity stable when the translated title changes.
    fn ui_header(
        &self,
        ui: &mut egui::Ui,
        tree: &NodeTree,
        localization: &Localizer,
        title_id: MessageId,
        salt: &'static str,
        create: Action,
        action: &mut Option<Action>,
    ) {
        ui.add_space(8.0);
        let is_folders = matches!(create, Action::CreateFolder(_));
        let row = ui.horizontal(|ui| {
            let hint = if is_folders {
                localization.text(MessageId::LibraryFoldersHint)
            } else {
                localization.text(MessageId::LibraryKeywordsHint)
            };
            ui.strong(localization.text(title_id)).on_hover_text(hint);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let selected = Node::of_place(self.place);
                let selected = selected.filter(|node| node.is_folder() == is_folders);
                let entry = tree.all().into_iter().find(|e| Some(e.node) == selected);
                ui.add_enabled_ui(entry.is_some(), |ui| {
                    ui.menu_button("…", |ui| {
                        if let Some(entry) = entry {
                            self.ui_entry_menu(ui, tree, entry, localization, action);
                        }
                    })
                    .response
                    .on_hover_text(localization.text(MessageId::LibraryHeaderMenuHint))
                    .on_disabled_hover_text(
                        localization.text(MessageId::LibraryHeaderMenuDisabledHint),
                    );
                });
                let hint = if is_folders {
                    localization.text(MessageId::LibraryNewFolderHint)
                } else {
                    localization.text(MessageId::LibraryNewKeywordHint)
                };
                if ui.button("+").on_hover_text(hint).clicked() {
                    *action = Some(create);
                }
            });
        });
        let target = ui.interact(
            row.response.rect,
            ui.scope_id().with(("header", salt)),
            Sense::hover(),
        );
        if let Some(dragged) = target.dnd_hover_payload::<DraggedNode>()
            && dragged.0.is_folder() == is_folders
        {
            paint_target(ui, target.rect);
            if target.dnd_release_payload::<DraggedNode>().is_some() {
                *action = Some(Action::Move(dragged.0, None));
            }
        }
    }

    /// Render the nodes in `parent`, and everything inside of them.
    fn ui_nodes(
        &mut self,
        ui: &mut egui::Ui,
        tree: &NodeTree,
        parent: Option<Node>,
        depth: usize,
        localization: &Localizer,
        action: &mut Option<Action>,
        root_project_filter: Option<bool>,
    ) {
        for entry in tree.children(parent) {
            // At the root level, optionally filter by is_project.
            // Children of a node are always shown regardless of the filter.
            if depth == 0
                && let Some(filter) = root_project_filter
                && entry.is_project != filter
            {
                continue;
            }
            let node = entry.node;
            if let Some((_, name)) = self.renamed_node.as_mut().filter(|(r, _)| *r == node) {
                if let Some(is_accepted) = ui_node_name(ui, node, name) {
                    let name = name.trim().to_string();
                    if is_accepted && !name.is_empty() && name != entry.name {
                        *action = Some(Action::Rename(node, name));
                    }
                    self.renamed_node = None;
                }
            } else {
                self.ui_node(ui, tree, entry, depth, localization, action);
            }
            if !self.closed_nodes.contains(&node) {
                self.ui_nodes(ui, tree, Some(node), depth + 1, localization, action, None);
            }
        }
    }

    fn ui_node(
        &self,
        ui: &mut egui::Ui,
        tree: &NodeTree,
        entry: &Entry,
        depth: usize,
        localization: &Localizer,
        action: &mut Option<Action>,
    ) {
        let node = entry.node;
        let is_selected = self.place == node.place();
        let row = Row::new(ui, depth, is_selected, Sense::click_and_drag());
        let count = self.counts.nodes.get(&node).copied().unwrap_or_default();
        let arrow = row.arrow;
        let shared = match node {
            Node::Folder(id) => self.shared.of_folder(id),
            Node::Keyword(_) => None,
        };
        let mark = match entry {
            entry if entry.is_project => "★ ",
            entry if entry.is_smart => "⚡ ",
            _ => "",
        };
        let name = format!("{mark}{}", entry.name);
        let (response, sign) = row.paint(ui, &name, count, shared.is_some());
        if let (Some(project), Some((rect, colors))) = (shared, sign) {
            let (sign, text) = self.shared.sign_of(project, localization);
            let id = ui.scope_id().with(("shared", node));
            if ui_sign(ui, rect, id, (sign, &text), colors, localization).clicked() {
                *action = Some(Action::OpenShared(project.id));
            }
        }
        if !tree.children(Some(node)).is_empty() {
            let is_open = !self.closed_nodes.contains(&node);
            let arrow_id = ui.scope_id().with(("node arrow", node));
            let response = ui.interact(arrow, arrow_id, Sense::click());
            let openness = if is_open { 1.0 } else { 0.0 };
            let shape = response.clone().with_new_rect(arrow.shrink(4.0));
            egui::collapsing_header::paint_default_icon(ui, openness, &shape);
            if response.clicked() {
                *action = Some(Action::Toggle(node));
            }
        }

        if response.clicked() {
            *action = Some(Action::Show(node.place()));
        }
        response.dnd_set_drag_payload(DraggedNode(node));
        if response.dnd_hover_payload::<DraggedPhotos>().is_some() {
            if entry.is_smart {
                ui.set_cursor_icon(egui::CursorIcon::NotAllowed);
            } else {
                paint_target(ui, response.rect);
                if let Some(photos) = response.dnd_release_payload::<DraggedPhotos>() {
                    *action = Some(Action::AddPhotos(node, photos.0.clone()));
                }
            }
        }
        if let Some(dragged) = response.dnd_hover_payload::<DraggedNode>()
            && tree.accepts(dragged.0, Some(entry))
        {
            paint_target(ui, response.rect);
            if response.dnd_release_payload::<DraggedNode>().is_some() {
                *action = Some(Action::Move(dragged.0, Some(node)));
            }
        }
        response.context_menu(|ui| {
            self.ui_entry_menu(ui, tree, entry, localization, action);
        });
    }

    /// Render everything that can be done with a folder or a keyword.
    fn ui_entry_menu(
        &self,
        ui: &mut egui::Ui,
        tree: &NodeTree,
        entry: &Entry,
        localization: &Localizer,
        action: &mut Option<Action>,
    ) {
        self.ui_share(ui, entry, localization, action);
        let mut is_locked = false;
        if let Node::Folder(id) = entry.node {
            is_locked = !self.may_add_to(id);
            // The user can still call the project itself something else, or delete it here.
            if is_locked && self.shared.of_folder(id).is_none() {
                ui.weak(localization.text(MessageId::LibrarySharedProjectLocked));
                return;
            }
        }
        ui_node_menu(ui, tree, entry, is_locked, localization, action);
    }

    /// Render what can be done to share a project.
    fn ui_share(
        &self,
        ui: &mut egui::Ui,
        entry: &Entry,
        localization: &Localizer,
        action: &mut Option<Action>,
    ) {
        let Node::Folder(id) = entry.node else {
            return;
        };
        if let Some(project) = self.shared.of_folder(id) {
            if ui
                .button(localization.text(MessageId::LibrarySharedProjectMenu))
                .clicked()
            {
                *action = Some(Action::OpenShared(project.id));
            }
            if project.has_ended {
                return;
            }
            let is_owner = project.rights == MemberRights::Owner;
            let people = if is_owner {
                localization.text(MessageId::LibraryInviteMembers)
            } else {
                localization.text(MessageId::LibraryMembers)
            };
            if ui.button(people).clicked() {
                *action = Some(Action::Members(project.id));
            }
            if ui
                .button(localization.text(MessageId::LibrarySyncNow))
                .clicked()
            {
                *action = Some(Action::SyncNow(project.id));
            }
            if is_owner {
                if ui
                    .button(localization.text(MessageId::LibraryStopSharing))
                    .clicked()
                {
                    *action = Some(Action::StopSharing(project.id));
                }
            } else if ui
                .button(localization.text(MessageId::LibraryLeave))
                .clicked()
            {
                *action = Some(Action::Leave(project.id));
            }
            ui.separator();
        } else if entry.is_project
            && self.shared.can_share()
            && ui
                .button(localization.text(MessageId::LibraryShare))
                .clicked()
        {
            *action = Some(Action::Share(id));
        }
    }
}

/// A line in the sidebar.
struct Row {
    response: egui::Response,
    /// Space for the arrow that shows what is inside.
    arrow: Rect,
    is_selected: bool,
}

impl Row {
    const INDENT: f32 = 14.0;

    fn new(ui: &mut egui::Ui, depth: usize, is_selected: bool, sense: Sense) -> Self {
        let height = theme::sized(ui.ctx(), 22.0, 18.0);
        let size = vec2(ui.available_width(), height);
        let (rect, response) = ui.allocate_exact_size(size, sense);
        let start = rect.min + vec2(depth as f32 * Self::INDENT, 0.0);
        let arrow = Rect::from_min_size(start, vec2(18.0, height));
        Self {
            response,
            arrow,
            is_selected,
        }
    }

    /// Returns also the place and the colors of a sign next to the number, if there is one.
    fn paint(
        self,
        ui: &egui::Ui,
        name: &str,
        count: usize,
        has_sign: bool,
    ) -> (egui::Response, Option<(Rect, [Color32; 2])>) {
        let rect = self.response.rect;
        let visuals = ui.visuals();
        let mut background = visuals.panel_fill;
        let color = if self.is_selected {
            background = visuals.selection.bg_fill;
            ui.painter()
                .rect_filled(rect, 3.0, visuals.selection.bg_fill);
            visuals.selection.stroke.color
        } else {
            if self.response.hovered() {
                let hovered = visuals.widgets.inactive.weak_bg_fill;
                ui.painter().rect_filled(rect, 3.0, hovered);
                background = background.blend(hovered);
            }
            visuals.text_color()
        };
        let end = rect.right_center() - vec2(6.0, 0.0);
        let font = FontId::proportional(12.0);
        let align = Align2::RIGHT_CENTER;
        let count = ui.painter().text(end, align, count, font, color);
        let start = pos2(self.arrow.right() + 2.0, rect.center().y);
        let mut end = count.left() - 6.0;
        let sign = has_sign.then(|| {
            end -= SIGN_SIZE.x + 4.0;
            let center = pos2(end + 2.0 + SIGN_SIZE.x / 2.0, rect.center().y);
            let place = Rect::from_center_size(center, SIGN_SIZE);
            (place, [color, background])
        });
        let space = Rect::from_min_max(pos2(start.x, rect.top()), pos2(end, rect.bottom()));
        let font = egui::TextStyle::Body.resolve(ui.style());
        ui.painter_at(space.intersect(ui.clip_rect())).text(
            start,
            Align2::LEFT_CENTER,
            name,
            font,
            color,
        );
        (self.response, sign)
    }
}

fn paint_target(ui: &egui::Ui, rect: Rect) {
    let stroke = egui::Stroke::new(2.0, ui.visuals().selection.bg_fill);
    let inside = egui::StrokeKind::Inside;
    ui.painter().rect_stroke(rect, 3.0, stroke, inside);
}

/// A raw persisted choice and its display label. Keeping these separate lets
/// built-in preset names be localized without translating the stored value.
#[derive(Debug, Clone)]
struct OptionalChoice {
    value: String,
    label: String,
}

/// A dropdown with a "none" choice (empty string) and one entry per name.
fn ui_optional_choice(
    ui: &mut egui::Ui,
    id: &str,
    value: &mut String,
    choices: &[OptionalChoice],
    localization: &Localizer,
) -> egui::Response {
    let none = localization.text(MessageId::LibraryNoneChoice);
    let text = if value.is_empty() {
        none.clone()
    } else {
        choices
            .iter()
            .find(|choice| choice.value == *value)
            .map(|choice| choice.label.clone())
            .unwrap_or_else(|| value.clone())
    };
    egui::ComboBox::from_id_salt(id)
        .selected_text(text)
        .show_ui(ui, |ui| {
            ui.selectable_value(value, String::new(), none);
            for choice in choices {
                ui.selectable_value(value, choice.value.clone(), choice.label.clone());
            }
        })
        .response
}

/// `is_locked` for a folder that nothing can be added to.
fn ui_node_menu(
    ui: &mut egui::Ui,
    tree: &NodeTree,
    entry: &Entry,
    is_locked: bool,
    localization: &Localizer,
    action: &mut Option<Action>,
) {
    let node = entry.node;
    match node {
        Node::Folder(id) if entry.is_smart => {
            if ui
                .button(localization.text(MessageId::LibraryEditRule))
                .clicked()
            {
                *action = Some(Action::EditRule(id));
            }
        }
        Node::Folder(id) => {
            if entry.is_project
                && ui
                    .button(localization.text(MessageId::LibraryProjectSettingsMenu))
                    .clicked()
            {
                *action = Some(Action::ProjectSettings(id));
            }
            if !is_locked
                && ui
                    .button(localization.text(MessageId::LibraryImportIntoFolder))
                    .clicked()
            {
                *action = Some(Action::Import(Some(id)));
            }
            if !is_locked
                && ui
                    .button(localization.text(MessageId::LibraryNewSubfolder))
                    .clicked()
            {
                *action = Some(Action::CreateFolder(Some(id)));
            }
        }
        Node::Keyword(id) => {
            if ui
                .button(localization.text(MessageId::LibraryNewKeywordInside))
                .clicked()
            {
                *action = Some(Action::CreateKeyword(Some(id)));
            }
        }
    }
    if ui
        .button(localization.text(MessageId::ActionRename))
        .clicked()
    {
        *action = Some(Action::StartRenaming(node));
    }
    ui.menu_button(localization.text(MessageId::LibraryMoveTo), |ui| {
        if ui
            .button(localization.text(MessageId::LibraryTopLevel))
            .clicked()
        {
            *action = Some(Action::Move(node, None));
        }
        if let Some(target) = ui_target_choice(ui, tree, node) {
            *action = Some(Action::Move(node, Some(target)));
        }
    });
    if let Node::Keyword(id) = node {
        ui.menu_button(localization.text(MessageId::LibraryMergeInto), |ui| {
            if let Some(Node::Keyword(target)) = ui_target_choice(ui, tree, node) {
                *action = Some(Action::Merge(id, target));
            }
        })
        .response
        .on_hover_text(localization.text(MessageId::LibraryMergeIntoHint));
    }
    if ui
        .button(localization.text(MessageId::LibraryDeleteMenu))
        .clicked()
    {
        *action = Some(Action::AskToDelete(node));
    }
}

/// Render all places that a node can be moved to. Returns the clicked one.
fn ui_target_choice(ui: &mut egui::Ui, tree: &NodeTree, node: Node) -> Option<Node> {
    let mut chosen = None;
    egui::ScrollArea::vertical()
        .max_height(320.0)
        .show(ui, |ui| {
            for target in tree.all() {
                if tree.accepts(node, Some(target)) && ui.button(tree.path(target.node)).clicked() {
                    chosen = Some(target.node);
                }
            }
        });
    chosen
}

/// Edit the name of a node. Returns whether to use it once the user is done.
fn ui_node_name(ui: &mut egui::Ui, node: Node, name: &mut String) -> Option<bool> {
    let field = ui.make_persistent_id(("node name", node));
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
        output.response.scroll_to_me(None);
        return None;
    }
    if output.response.lost_focus() {
        ui.data_mut(|data| data.remove::<egui::text_edit::TextEditState>(field));
        return Some(!ui.input(|i| i.key_pressed(egui::Key::Escape)));
    }
    None
}

/// Show the name of a dragged folder or keyword next to the pointer.
fn ui_dragged_node(ctx: &egui::Context, view: &LibraryView) {
    if let Some(dragged) = egui::DragAndDrop::payload::<DraggedNode>(ctx)
        && let Some(name) = view.tree_of(dragged.0).name(dragged.0)
    {
        ui_drag_label(ctx, name);
    }
}

/// Show what is dragged next to the pointer.
pub(crate) fn ui_drag_label(ctx: &egui::Context, text: &str) {
    let Some(pointer) = ctx.pointer_interact_pos() else {
        return;
    };
    egui::Area::new(egui::Id::unique("drag label"))
        .order(egui::Order::Tooltip)
        .interactable(false)
        .fixed_pos(pointer + vec2(14.0, 10.0))
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| ui.label(text));
        });
}

/// Ask the user for a confirmation. Returns the answer once there is one.
///
/// Legacy English "Cancel" button; retained for out-of-scope owners and the
/// final all-area audit.
#[allow(dead_code)]
pub(crate) fn ui_confirm(
    ctx: &egui::Context,
    title: &str,
    text: &str,
    accept: &str,
) -> Option<bool> {
    ui_confirm_with(ctx, title, text, accept, |_| {})
}

/// Like [`ui_confirm`], with more controls between the text and the buttons.
/// Legacy English "Cancel" button, as [`ui_confirm`].
#[allow(dead_code)]
pub(crate) fn ui_confirm_with(
    ctx: &egui::Context,
    title: &str,
    text: &str,
    accept: &str,
    ui_more: impl FnOnce(&mut egui::Ui),
) -> Option<bool> {
    ui_confirm_impl(ctx, title, text, accept, "Cancel", ui_more)
}

/// Ask the user for a confirmation, with the buttons in the active catalog.
pub(crate) fn ui_confirm_localized(
    ctx: &egui::Context,
    localization: &Localizer,
    title: &str,
    text: &str,
    accept: &str,
) -> Option<bool> {
    ui_confirm_with_localized(ctx, localization, title, text, accept, |_| {})
}

/// Like [`ui_confirm_localized`], with more controls between the text and the
/// buttons.
pub(crate) fn ui_confirm_with_localized(
    ctx: &egui::Context,
    localization: &Localizer,
    title: &str,
    text: &str,
    accept: &str,
    ui_more: impl FnOnce(&mut egui::Ui),
) -> Option<bool> {
    let cancel = localization.text(MessageId::DialogCancel);
    ui_confirm_impl(ctx, title, text, accept, &cancel, ui_more)
}

fn ui_confirm_impl(
    ctx: &egui::Context,
    title: &str,
    text: &str,
    accept: &str,
    cancel: &str,
    ui_more: impl FnOnce(&mut egui::Ui),
) -> Option<bool> {
    let mut answer = None;
    let modal = egui::Modal::new(egui::Id::unique("confirm")).show(ctx, |ui| {
        ui.set_width(340.0);
        ui.heading(title);
        ui.label(text);
        ui_more(ui);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button(accept).clicked() {
                answer = Some(true);
            }
            if ui.button(cancel).clicked() {
                answer = Some(false);
            }
        });
    });
    answer.or(modal.should_close().then_some(false))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_node_tree() {
        let node = |id| Node::Folder(FolderId(id));
        let mut tree = NodeTree::default();
        for (id, parent, name, is_smart) in [
            (1, None, "Best", true),
            (3, Some(2), "Italy", false),
            (2, None, "Trips", false),
            (4, Some(3), "Rome", false),
        ] {
            let entry = Entry {
                node: node(id),
                name: name.into(),
                is_smart,
                is_project: false,
            };
            tree.insert(parent.map(node), entry);
        }
        assert_eq!(tree.path(node(4)), "Trips/Italy/Rome");
        let names: Vec<_> = tree.all().iter().map(|e| e.name.clone()).collect();
        assert_eq!(names, ["Best", "Trips", "Italy", "Rome"]);

        let accepts = |id, target: usize| tree.accepts(node(id), Some(tree.all()[target]));
        assert!(accepts(4, 1));
        assert!(!accepts(4, 0), "smart folders contain nothing");
        assert!(!accepts(2, 3), "nothing is inside itself");
        assert!(!accepts(2, 1));
        assert!(tree.accepts(node(4), None));
        let keyword = Node::Keyword(KeywordId(9));
        assert!(!tree.accepts(keyword, Some(tree.all()[1])));
    }

    #[test]
    fn test_project_cannot_nest() {
        let node = |id| Node::Folder(FolderId(id));
        let mut tree = NodeTree::default();
        for (id, parent, name, is_project) in [
            (1, None, "Wedding", true),
            (2, None, "Trips", false),
            (3, Some(2), "Italy", false),
        ] {
            let entry = Entry {
                node: node(id),
                name: name.into(),
                is_smart: false,
                is_project,
            };
            tree.insert(parent.map(node), entry);
        }

        // A project cannot be moved into a folder.
        assert!(
            !tree.accepts(node(1), Some(tree.all()[1])),
            "project into folder"
        );
        assert!(
            !tree.accepts(node(1), Some(tree.all()[2])),
            "project into subfolder"
        );
        // But it can stay at the top level.
        assert!(tree.accepts(node(1), None));
        // A regular folder can be moved into a project.
        assert!(
            tree.accepts(node(2), Some(tree.all()[0])),
            "folder into project"
        );
        // A regular folder can be moved into another regular folder.
        assert!(
            tree.accepts(node(3), Some(tree.all()[1])),
            "folder into folder"
        );
    }
}
