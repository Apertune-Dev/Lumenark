//! Customizable keyboard shortcuts.
//!
//! Every action that can be triggered by a keyboard shortcut is listed in
//! [`ShortcutAction`]. Users can change or remove the key of any of them in the settings;
//! changed ones are stored in the settings file.

use eframe::egui::{self, Key, Modifiers};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::localization::{Localizer, MessageArgs, MessageId};

/// An action that can be triggered by a keyboard shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ShortcutAction {
    // Edit
    Undo,
    Redo,
    CopyAdjustments,
    PasteAdjustments,
    // Layers
    NewLayer,
    GroupLayers,
    UngroupLayers,
    DuplicateLayer,
    ToggleLayer,
    // Brush
    BrushSizeDown,
    BrushSizeUp,
    // Navigation
    PreviousPhoto,
    NextPhoto,
    // View
    ShowBefore,
    ToggleCompare,
    ToggleFilmstrip,
    ToggleMaskOverlay,
    ToggleFocusPoints,
    ShowCameraJpeg,
    ToggleFocusMode,
    ToggleSecondWindow,
    // Tools
    ToolCursor,
    ToolCrop,
    ToolBrush,
    ToolDodgeBurn,
    ToolRepair,
    ToolGrey,
    // Library
    ShowGrid,
    ShowLoupe,
    ComparePhotos,
    SelectAll,
    OpenPhoto,
    Rating0,
    Rating1,
    Rating2,
    Rating3,
    Rating4,
    Rating5,
    FlagPick,
    FlagReject,
    FlagNone,
    LabelRed,
    LabelOrange,
    LabelYellow,
    LabelGreen,
    LabelBlue,
    LabelPurple,
    LabelMagenta,
    /// Take a photo with a connected camera. Exists on all systems, so that settings can be
    /// read everywhere.
    Capture,
    // General (context-dependent: deletes layers or repairs in Develop, photos in Library)
    Delete,
    Cancel,
    Import,
    Export,
    Settings,
}

/// Where a shortcut works. The same key can do different things in different places.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Context {
    Everywhere,
    Library,
    Develop,
}

impl Context {
    fn overlaps(self, other: Self) -> bool {
        self == other || self == Self::Everywhere || other == Self::Everywhere
    }

    /// Stable select key for the localized context label.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Everywhere => "everywhere",
            Self::Library => "library",
            Self::Develop => "develop",
        }
    }
}

/// Stable grouping identity for the shortcut settings page.
///
/// The legacy English name remains separate for search compatibility and for
/// the existing egui grid salt. Display text comes only from the catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ShortcutCategory {
    General,
    Library,
    RatingFlagsLabels,
    Edit,
    Tools,
    Layers,
    View,
}

impl ShortcutCategory {
    pub const ALL: [Self; 7] = [
        Self::General,
        Self::Library,
        Self::RatingFlagsLabels,
        Self::Edit,
        Self::Tools,
        Self::Layers,
        Self::View,
    ];

    /// The exact legacy English value used by the old grid identity and search.
    pub fn legacy_name(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Library => "Library",
            Self::RatingFlagsLabels => "Rating, flags, and labels",
            Self::Edit => "Edit",
            Self::Tools => "Tools",
            Self::Layers => "Layers",
            Self::View => "View",
        }
    }

    /// Stable catalog select key; this is not display text or serde data.
    pub fn key(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Library => "library",
            Self::RatingFlagsLabels => "rating-flags-labels",
            Self::Edit => "edit",
            Self::Tools => "tools",
            Self::Layers => "layers",
            Self::View => "view",
        }
    }

    pub fn label(self, localization: &Localizer) -> String {
        let args = MessageArgs::new().with("category", self.key());
        localization.format(MessageId::ShortcutCategoryName, &args)
    }
}

impl ShortcutAction {
    /// Every action, for iteration in the settings UI.
    pub const ALL: &[Self] = &[
        Self::Undo,
        Self::Redo,
        Self::CopyAdjustments,
        Self::PasteAdjustments,
        Self::NewLayer,
        Self::GroupLayers,
        Self::UngroupLayers,
        Self::DuplicateLayer,
        Self::ToggleLayer,
        Self::BrushSizeDown,
        Self::BrushSizeUp,
        Self::PreviousPhoto,
        Self::NextPhoto,
        Self::ShowBefore,
        Self::ToggleCompare,
        Self::ToggleFilmstrip,
        Self::ToggleMaskOverlay,
        Self::ToggleFocusPoints,
        Self::ShowCameraJpeg,
        Self::ToggleFocusMode,
        Self::ToggleSecondWindow,
        Self::ToolCursor,
        Self::ToolCrop,
        Self::ToolBrush,
        Self::ToolDodgeBurn,
        Self::ToolRepair,
        Self::ToolGrey,
        Self::ShowGrid,
        Self::ShowLoupe,
        Self::ComparePhotos,
        Self::SelectAll,
        Self::OpenPhoto,
        Self::Rating0,
        Self::Rating1,
        Self::Rating2,
        Self::Rating3,
        Self::Rating4,
        Self::Rating5,
        Self::FlagPick,
        Self::FlagReject,
        Self::FlagNone,
        Self::LabelRed,
        Self::LabelOrange,
        Self::LabelYellow,
        Self::LabelGreen,
        Self::LabelBlue,
        Self::LabelPurple,
        Self::LabelMagenta,
        // Tethering is not available on Windows.
        #[cfg(not(windows))]
        Self::Capture,
        Self::Delete,
        Self::Cancel,
        Self::Import,
        Self::Export,
        Self::Settings,
    ];

    /// Human-readable name shown in the settings UI.
    pub fn name(self) -> &'static str {
        match self {
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::CopyAdjustments => "Copy adjustments",
            Self::PasteAdjustments => "Paste adjustments",
            Self::NewLayer => "New layer",
            Self::GroupLayers => "Group layers",
            Self::UngroupLayers => "Ungroup layers",
            Self::DuplicateLayer => "Duplicate layer",
            Self::ToggleLayer => "Show or hide layer",
            Self::Delete => "Delete (layer, repair, or photo)",
            Self::BrushSizeDown => "Brush size down",
            Self::BrushSizeUp => "Brush size up",
            Self::PreviousPhoto => "Previous photo",
            Self::NextPhoto => "Next photo",
            Self::ShowBefore => "Show before",
            Self::ToggleCompare => "Compare before and after",
            Self::ToggleFilmstrip => "Filmstrip",
            Self::ToggleMaskOverlay => "Mask overlay",
            Self::ToggleFocusPoints => "Focus points",
            Self::ShowCameraJpeg => "Camera JPEG",
            Self::ToggleFocusMode => "Focus mode",
            Self::ToggleSecondWindow => "Second window",
            Self::ToolCursor => "Cursor tool",
            Self::ToolCrop => "Crop tool",
            Self::ToolBrush => "Brush tool",
            Self::ToolDodgeBurn => "Dodge and burn",
            Self::ToolRepair => "Repair tool",
            Self::ToolGrey => "Pick neutral gray",
            Self::ShowGrid => "Grid",
            Self::ShowLoupe => "Loupe",
            Self::ComparePhotos => "Compare two photos",
            Self::SelectAll => "Select all photos",
            Self::OpenPhoto => "Open photo",
            Self::Rating0 => "Rating: no stars",
            Self::Rating1 => "Rating: 1 star",
            Self::Rating2 => "Rating: 2 stars",
            Self::Rating3 => "Rating: 3 stars",
            Self::Rating4 => "Rating: 4 stars",
            Self::Rating5 => "Rating: 5 stars",
            Self::FlagPick => "Flag: pick",
            Self::FlagReject => "Flag: reject",
            Self::FlagNone => "Flag: none",
            Self::LabelRed => "Label: red",
            Self::LabelOrange => "Label: orange",
            Self::LabelYellow => "Label: yellow",
            Self::LabelGreen => "Label: green",
            Self::LabelBlue => "Label: blue",
            Self::LabelPurple => "Label: purple",
            Self::LabelMagenta => "Label: magenta",
            Self::Import => "Import photos",
            Self::Export => "Export photos",
            Self::Settings => "Settings",
            Self::Capture => "Take a photo with the camera",
            Self::Cancel => "Cancel or close",
        }
    }

    /// Stable catalog select key. This does not change the serde variant name.
    pub fn key(self) -> &'static str {
        match self {
            Self::Undo => "undo",
            Self::Redo => "redo",
            Self::CopyAdjustments => "copy-adjustments",
            Self::PasteAdjustments => "paste-adjustments",
            Self::NewLayer => "new-layer",
            Self::GroupLayers => "group-layers",
            Self::UngroupLayers => "ungroup-layers",
            Self::DuplicateLayer => "duplicate-layer",
            Self::ToggleLayer => "toggle-layer",
            Self::BrushSizeDown => "brush-size-down",
            Self::BrushSizeUp => "brush-size-up",
            Self::PreviousPhoto => "previous-photo",
            Self::NextPhoto => "next-photo",
            Self::ShowBefore => "show-before",
            Self::ToggleCompare => "toggle-compare",
            Self::ToggleFilmstrip => "toggle-filmstrip",
            Self::ToggleMaskOverlay => "toggle-mask-overlay",
            Self::ToggleFocusPoints => "toggle-focus-points",
            Self::ShowCameraJpeg => "show-camera-jpeg",
            Self::ToggleFocusMode => "toggle-focus-mode",
            Self::ToggleSecondWindow => "toggle-second-window",
            Self::ToolCursor => "tool-cursor",
            Self::ToolCrop => "tool-crop",
            Self::ToolBrush => "tool-brush",
            Self::ToolDodgeBurn => "tool-dodge-burn",
            Self::ToolRepair => "tool-repair",
            Self::ToolGrey => "tool-grey",
            Self::ShowGrid => "show-grid",
            Self::ShowLoupe => "show-loupe",
            Self::ComparePhotos => "compare-photos",
            Self::SelectAll => "select-all",
            Self::OpenPhoto => "open-photo",
            Self::Rating0 => "rating-0",
            Self::Rating1 => "rating-1",
            Self::Rating2 => "rating-2",
            Self::Rating3 => "rating-3",
            Self::Rating4 => "rating-4",
            Self::Rating5 => "rating-5",
            Self::FlagPick => "flag-pick",
            Self::FlagReject => "flag-reject",
            Self::FlagNone => "flag-none",
            Self::LabelRed => "label-red",
            Self::LabelOrange => "label-orange",
            Self::LabelYellow => "label-yellow",
            Self::LabelGreen => "label-green",
            Self::LabelBlue => "label-blue",
            Self::LabelPurple => "label-purple",
            Self::LabelMagenta => "label-magenta",
            Self::Capture => "capture",
            Self::Delete => "delete",
            Self::Cancel => "cancel",
            Self::Import => "import",
            Self::Export => "export",
            Self::Settings => "settings",
        }
    }

    /// Localized display name; [`Self::name`] remains the legacy English value.
    pub fn label(self, localization: &Localizer) -> String {
        let args = MessageArgs::new().with("action", self.key());
        localization.format(MessageId::ShortcutActionName, &args)
    }

    /// Stable category identity for grouping and localized display.
    pub(crate) fn category_id(self) -> ShortcutCategory {
        match self {
            Self::Undo | Self::Redo | Self::CopyAdjustments | Self::PasteAdjustments => {
                ShortcutCategory::Edit
            }
            Self::NewLayer
            | Self::GroupLayers
            | Self::UngroupLayers
            | Self::DuplicateLayer
            | Self::ToggleLayer => ShortcutCategory::Layers,
            Self::BrushSizeDown
            | Self::BrushSizeUp
            | Self::ToolCursor
            | Self::ToolCrop
            | Self::ToolBrush
            | Self::ToolDodgeBurn
            | Self::ToolRepair
            | Self::ToolGrey => ShortcutCategory::Tools,
            Self::ShowBefore
            | Self::ToggleCompare
            | Self::ToggleFilmstrip
            | Self::ToggleMaskOverlay
            | Self::ToggleFocusPoints
            | Self::ShowCameraJpeg
            | Self::ToggleFocusMode
            | Self::ToggleSecondWindow => ShortcutCategory::View,
            Self::ShowGrid
            | Self::ShowLoupe
            | Self::ComparePhotos
            | Self::SelectAll
            | Self::Capture => ShortcutCategory::Library,
            Self::Rating0
            | Self::Rating1
            | Self::Rating2
            | Self::Rating3
            | Self::Rating4
            | Self::Rating5
            | Self::FlagPick
            | Self::FlagReject
            | Self::FlagNone
            | Self::LabelRed
            | Self::LabelOrange
            | Self::LabelYellow
            | Self::LabelGreen
            | Self::LabelBlue
            | Self::LabelPurple
            | Self::LabelMagenta => ShortcutCategory::RatingFlagsLabels,
            Self::PreviousPhoto
            | Self::NextPhoto
            | Self::OpenPhoto
            | Self::Delete
            | Self::Cancel
            | Self::Import
            | Self::Export
            | Self::Settings => ShortcutCategory::General,
        }
    }

    /// Localized category display text.
    pub(crate) fn category_label(self, localization: &Localizer) -> String {
        self.category_id().label(localization)
    }

    /// Legacy English category for compatibility and English search.
    pub fn category(self) -> &'static str {
        self.category_id().legacy_name()
    }

    /// All legacy category identities, in the order in which they are shown.
    /// New rendering uses [`ShortcutCategory::ALL`] and keeps these values only
    /// for compatibility, the original egui grid salts, and the consistency
    /// tests below.
    #[cfg_attr(not(test), allow(dead_code))]
    pub const CATEGORIES: [&str; 7] = [
        "General",
        "Library",
        "Rating, flags, and labels",
        "Edit",
        "Tools",
        "Layers",
        "View",
    ];

    pub fn context(self) -> Context {
        match self {
            Self::ShowGrid
            | Self::ShowLoupe
            | Self::ComparePhotos
            | Self::SelectAll
            | Self::Capture => Context::Library,
            Self::NewLayer
            | Self::GroupLayers
            | Self::UngroupLayers
            | Self::DuplicateLayer
            | Self::ToggleLayer
            | Self::BrushSizeDown
            | Self::BrushSizeUp
            | Self::ToolCursor
            | Self::ToolCrop
            | Self::ToolBrush
            | Self::ToolDodgeBurn
            | Self::ToolRepair
            | Self::ToolGrey
            | Self::ShowBefore
            | Self::ToggleCompare
            | Self::ToggleFilmstrip
            | Self::ToggleMaskOverlay => Context::Develop,
            _ => Context::Everywhere,
        }
    }
}

/// A key combination: a key plus modifier flags.
///
/// `primary` maps to `Modifiers::COMMAND` — Cmd on macOS, Ctrl elsewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KeyBinding {
    pub key: Key,
    pub primary: bool,
    pub shift: bool,
    pub alt: bool,
}

impl KeyBinding {
    pub const fn new(key: Key) -> Self {
        Self {
            key,
            primary: false,
            shift: false,
            alt: false,
        }
    }

    pub const fn primary(key: Key) -> Self {
        Self {
            key,
            primary: true,
            shift: false,
            alt: false,
        }
    }

    pub const fn primary_shift(key: Key) -> Self {
        Self {
            key,
            primary: true,
            shift: true,
            alt: false,
        }
    }

    /// The egui modifiers for this binding.
    pub fn modifiers(&self) -> Modifiers {
        Modifiers {
            command: self.primary,
            shift: self.shift,
            alt: self.alt,
            ..Modifiers::NONE
        }
    }

    /// The key that was pressed, if the event is one.
    pub fn from_event(event: &egui::Event) -> Option<Self> {
        match event {
            // egui replaces these keys with events of their own.
            egui::Event::Copy => Some(Self::primary(Key::C)),
            egui::Event::Cut => Some(Self::primary(Key::X)),
            egui::Event::Paste(_) | egui::Event::PasteImage(_) => Some(Self::primary(Key::V)),
            egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } if !is_modifier(*key) => Some(Self {
                key: *key,
                primary: modifiers.command,
                shift: modifiers.shift,
                alt: modifiers.alt,
            }),
            _ => None,
        }
    }

    /// Whether the keys were just pressed. Nothing else gets the event then.
    fn consume(&self, input: &mut egui::InputState) -> bool {
        if input.consume_key(self.modifiers(), self.key) {
            return true;
        }
        let is_clipboard = |event: &egui::Event| {
            !matches!(event, egui::Event::Key { .. }) && Self::from_event(event) == Some(*self)
        };
        let count = input.events.len();
        input.events.retain(|event| !is_clipboard(event));
        input.events.len() < count
    }

    /// Format as a human-readable string, e.g. "Cmd+Shift+Z".
    pub fn format(&self) -> String {
        let mut parts = Vec::new();
        if self.primary {
            parts.push(if cfg!(target_os = "macos") {
                "Cmd"
            } else {
                "Ctrl"
            });
        }
        if self.shift {
            parts.push("Shift");
        }
        if self.alt {
            parts.push("Alt");
        }
        let name = key_name(self.key);
        parts.push(&name);
        parts.join("+")
    }
}

fn is_modifier(key: Key) -> bool {
    matches!(
        key,
        Key::ShiftLeft
            | Key::ShiftRight
            | Key::ControlLeft
            | Key::ControlRight
            | Key::AltLeft
            | Key::AltRight
    )
}

/// Human-readable name for a key.
fn key_name(key: Key) -> String {
    match key {
        Key::ArrowLeft => "←".to_string(),
        Key::ArrowRight => "→".to_string(),
        Key::ArrowUp => "↑".to_string(),
        Key::ArrowDown => "↓".to_string(),
        Key::OpenBracket => "[".to_string(),
        Key::CloseBracket => "]".to_string(),
        Key::Backslash => "\\".to_string(),
        Key::Delete => "Del".to_string(),
        Key::Backspace => "⌫".to_string(),
        Key::Comma => ",".to_string(),
        Key::Enter => "Enter".to_string(),
        Key::Escape => "Esc".to_string(),
        Key::Space => "Space".to_string(),
        // "Num0" would look like a key of the number pad.
        other => {
            let name = format!("{other:?}");
            name.strip_prefix("Num").unwrap_or(&name).to_string()
        }
    }
}

/// User-customizable keyboard shortcuts.
///
/// Only overridden bindings are stored; everything else uses the default.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Shortcuts {
    /// `None` for actions without a key.
    custom: HashMap<ShortcutAction, Option<KeyBinding>>,
}

impl Shortcuts {
    /// The effective binding for an action (custom or default).
    pub fn get(&self, action: ShortcutAction) -> Option<KeyBinding> {
        let custom = self.custom.get(&action).copied();
        custom.unwrap_or_else(|| default_binding(action))
    }

    /// The text with the key of the action behind it, for a tooltip. This
    /// legacy wrapper keeps the raw English formatting for owners that have
    /// not migrated to [`Self::localized_hint`] yet.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn hint(&self, text: &str, action: ShortcutAction) -> String {
        match self.get(action) {
            Some(binding) => format!("{text} ({})", binding.format()),
            None => text.to_string(),
        }
    }

    /// A registered action label with its key, formatted as one message so a
    /// translation can change the order of the action and shortcut.
    pub fn localized_hint(
        &self,
        localization: &Localizer,
        text: MessageId,
        action: ShortcutAction,
    ) -> String {
        let text = localization.text(text);
        match self.get(action) {
            Some(binding) => {
                let shortcut = binding.format();
                let args = MessageArgs::new()
                    .with("action", text.as_str())
                    .with("shortcut", shortcut.as_str());
                localization.format(MessageId::ShortcutHint, &args)
            }
            None => text,
        }
    }

    /// Change the binding for an action. `None` removes its key.
    pub fn set(&mut self, action: ShortcutAction, binding: Option<KeyBinding>) {
        if binding == default_binding(action) {
            self.custom.remove(&action);
        } else {
            self.custom.insert(action, binding);
        }
    }

    /// Use a key only for this action. Others that need it at the same place lose it.
    pub fn take(&mut self, action: ShortcutAction, binding: KeyBinding) {
        for other in self.conflicts(&binding, action) {
            self.set(other, None);
        }
        self.set(action, Some(binding));
    }

    /// Reset one action to its default binding.
    pub fn reset(&mut self, action: ShortcutAction) {
        self.custom.remove(&action);
    }

    /// Reset all actions to their default bindings.
    pub fn reset_all(&mut self) {
        self.custom.clear();
    }

    /// Whether an action has a user-customized binding.
    pub fn is_customized(&self, action: ShortcutAction) -> bool {
        self.custom.contains_key(&action)
    }

    /// Other actions that use the same binding and work at the same place.
    pub fn conflicts(&self, binding: &KeyBinding, action: ShortcutAction) -> Vec<ShortcutAction> {
        let is_conflict = |other: &ShortcutAction| {
            *other != action
                && self.get(*other) == Some(*binding)
                && other.context().overlaps(action.context())
        };
        let all = ShortcutAction::ALL.iter().copied();
        all.filter(is_conflict).collect()
    }

    /// Whether the action's binding was just pressed. The event is then marked as handled.
    pub fn consume(&self, action: ShortcutAction, ctx: &egui::Context) -> bool {
        take_pressed(action, ctx)
            || self
                .get(action)
                .is_some_and(|binding| ctx.input_mut(|input| binding.consume(input)))
    }
}

fn pressed_id(ctx: &egui::Context) -> egui::Id {
    egui::Id::unique(("pressed_actions", ctx.viewport_id()))
}

/// Do the same as if the shortcuts of these actions were pressed in the current window.
/// Actions that were not handled since the last call are forgotten.
pub fn press(actions: Vec<ShortcutAction>, ctx: &egui::Context) {
    let id = pressed_id(ctx);
    ctx.data_mut(|data| data.insert_temp(id, actions));
}

/// Whether [`press`] was called for the action, which is then marked as handled.
pub fn take_pressed(action: ShortcutAction, ctx: &egui::Context) -> bool {
    let id = pressed_id(ctx);
    ctx.data_mut(|data| {
        let actions = data.get_temp_mut_or_default::<Vec<ShortcutAction>>(id);
        let index = actions.iter().position(|pressed| *pressed == action);
        index.map(|index| actions.remove(index)).is_some()
    })
}

/// The default binding for each action.
fn default_binding(action: ShortcutAction) -> Option<KeyBinding> {
    Some(match action {
        ShortcutAction::Undo => KeyBinding::primary(Key::Z),
        ShortcutAction::Redo => KeyBinding::primary_shift(Key::Z),
        ShortcutAction::CopyAdjustments => KeyBinding::primary(Key::C),
        ShortcutAction::PasteAdjustments => KeyBinding::primary(Key::V),
        ShortcutAction::NewLayer => KeyBinding::primary_shift(Key::N),
        ShortcutAction::GroupLayers => KeyBinding::primary(Key::G),
        ShortcutAction::UngroupLayers => KeyBinding::primary_shift(Key::G),
        ShortcutAction::DuplicateLayer => KeyBinding::primary(Key::J),
        ShortcutAction::Delete => KeyBinding::new(Key::Delete),
        ShortcutAction::BrushSizeDown => KeyBinding::new(Key::OpenBracket),
        ShortcutAction::BrushSizeUp => KeyBinding::new(Key::CloseBracket),
        ShortcutAction::PreviousPhoto => KeyBinding::new(Key::ArrowLeft),
        ShortcutAction::NextPhoto => KeyBinding::new(Key::ArrowRight),
        ShortcutAction::ShowBefore => KeyBinding::new(Key::Backslash),
        ShortcutAction::ToggleCompare => KeyBinding::new(Key::Y),
        ShortcutAction::ToggleFilmstrip => KeyBinding::new(Key::T),
        ShortcutAction::ToggleMaskOverlay => KeyBinding::new(Key::O),
        ShortcutAction::ShowCameraJpeg => KeyBinding::new(Key::J),
        ShortcutAction::ToggleFocusPoints => KeyBinding {
            alt: true,
            ..KeyBinding::primary(Key::F)
        },
        ShortcutAction::ToggleFocusMode => KeyBinding::new(Key::F),
        ShortcutAction::ToggleSecondWindow => KeyBinding::primary_shift(Key::F),
        ShortcutAction::ToolCursor => KeyBinding::new(Key::H),
        ShortcutAction::ToolCrop => KeyBinding::new(Key::C),
        ShortcutAction::ToolBrush => KeyBinding::new(Key::B),
        ShortcutAction::ToolDodgeBurn => KeyBinding::new(Key::D),
        ShortcutAction::ToolRepair => KeyBinding::new(Key::Q),
        ShortcutAction::ToolGrey => KeyBinding::new(Key::W),
        ShortcutAction::SelectAll => KeyBinding::primary(Key::A),
        ShortcutAction::OpenPhoto => KeyBinding::new(Key::Enter),
        ShortcutAction::Rating0 => KeyBinding::new(Key::Num0),
        ShortcutAction::Rating1 => KeyBinding::new(Key::Num1),
        ShortcutAction::Rating2 => KeyBinding::new(Key::Num2),
        ShortcutAction::Rating3 => KeyBinding::new(Key::Num3),
        ShortcutAction::Rating4 => KeyBinding::new(Key::Num4),
        ShortcutAction::Rating5 => KeyBinding::new(Key::Num5),
        ShortcutAction::FlagPick => KeyBinding::new(Key::P),
        ShortcutAction::FlagReject => KeyBinding::new(Key::X),
        ShortcutAction::FlagNone => KeyBinding::new(Key::U),
        ShortcutAction::Capture => KeyBinding::primary(Key::T),
        ShortcutAction::Cancel => KeyBinding::new(Key::Escape),
        ShortcutAction::ToggleLayer => KeyBinding::new(Key::V),
        ShortcutAction::ShowGrid => KeyBinding::new(Key::G),
        ShortcutAction::ShowLoupe => KeyBinding::new(Key::E),
        ShortcutAction::ComparePhotos => KeyBinding::new(Key::C),
        ShortcutAction::LabelRed => KeyBinding::new(Key::Num6),
        ShortcutAction::LabelYellow => KeyBinding::new(Key::Num7),
        ShortcutAction::LabelGreen => KeyBinding::new(Key::Num8),
        ShortcutAction::LabelBlue => KeyBinding::new(Key::Num9),
        ShortcutAction::Import => KeyBinding::primary(Key::I),
        ShortcutAction::Export => KeyBinding::primary(Key::E),
        ShortcutAction::Settings => KeyBinding::primary(Key::Comma),
        // There are more labels than number keys.
        ShortcutAction::LabelOrange
        | ShortcutAction::LabelPurple
        | ShortcutAction::LabelMagenta => {
            return None;
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_bindings_have_no_conflicts() {
        let shortcuts = Shortcuts::default();
        for action in ShortcutAction::ALL.iter().copied() {
            assert!(ShortcutAction::CATEGORIES.contains(&action.category()));
            if let Some(binding) = shortcuts.get(action) {
                assert_eq!(shortcuts.conflicts(&binding, action), [], "{action:?}");
            }
        }
    }

    #[test]
    fn custom_binding_overrides_default() {
        let mut shortcuts = Shortcuts::default();
        let custom = Some(KeyBinding::primary(Key::U));
        shortcuts.set(ShortcutAction::Undo, custom);
        assert_eq!(shortcuts.get(ShortcutAction::Undo), custom);
        assert!(shortcuts.is_customized(ShortcutAction::Undo));
        assert!(
            shortcuts
                .hint("Undo", ShortcutAction::Undo)
                .ends_with("+U)")
        );
        let localization = Localizer::bootstrap();
        assert!(
            shortcuts
                .localized_hint(
                    &localization,
                    MessageId::SettingsLabel,
                    ShortcutAction::Undo
                )
                .ends_with("+U)")
        );

        shortcuts.set(ShortcutAction::Undo, None);
        assert_eq!(shortcuts.get(ShortcutAction::Undo), None);
        assert_eq!(shortcuts.hint("Undo", ShortcutAction::Undo), "Undo");
        assert_eq!(
            shortcuts.localized_hint(
                &localization,
                MessageId::SettingsLabel,
                ShortcutAction::Undo
            ),
            "Settings"
        );

        shortcuts.set(ShortcutAction::Undo, default_binding(ShortcutAction::Undo));
        assert!(!shortcuts.is_customized(ShortcutAction::Undo));
    }

    #[test]
    fn taken_key_is_removed_from_others() {
        let mut shortcuts = Shortcuts::default();
        // The crop tool uses it too, but not in the Library.
        let key = KeyBinding::new(Key::C);
        let find = |shortcuts: &Shortcuts, action| shortcuts.conflicts(&key, action);
        assert_eq!(
            find(&shortcuts, ShortcutAction::ShowGrid),
            [ShortcutAction::ComparePhotos]
        );
        assert_eq!(
            find(&shortcuts, ShortcutAction::Undo),
            [ShortcutAction::ToolCrop, ShortcutAction::ComparePhotos]
        );
        shortcuts.take(ShortcutAction::ShowGrid, key);
        assert_eq!(shortcuts.get(ShortcutAction::ShowGrid), Some(key));
        assert_eq!(shortcuts.get(ShortcutAction::ComparePhotos), None);
        assert_eq!(shortcuts.get(ShortcutAction::ToolCrop), Some(key));
        shortcuts.reset_all();
        assert_eq!(
            shortcuts.get(ShortcutAction::ShowGrid),
            default_binding(ShortcutAction::ShowGrid)
        );
    }

    #[test]
    fn copy_event_is_a_key() {
        let shortcuts = Shortcuts::default();
        let ctx = egui::Context::default();
        ctx.input_mut(|input| input.events.push(egui::Event::Copy));
        let was_pressed = [
            ShortcutAction::PasteAdjustments,
            ShortcutAction::CopyAdjustments,
            ShortcutAction::CopyAdjustments,
        ]
        .map(|action| shortcuts.consume(action, &ctx));
        assert_eq!(was_pressed, [false, true, false]);
    }

    #[test]
    fn format_shows_modifiers() {
        let primary = if cfg!(target_os = "macos") {
            "Cmd"
        } else {
            "Ctrl"
        };
        let undo = KeyBinding::primary(Key::Z).format();
        assert_eq!(undo, format!("{primary}+Z"));
        let redo = KeyBinding::primary_shift(Key::Z).format();
        assert_eq!(redo, format!("{primary}+Shift+Z"));
        assert_eq!(KeyBinding::new(Key::Delete).format(), "Del");
        assert_eq!(KeyBinding::new(Key::ArrowLeft).format(), "←");
    }

    #[test]
    fn stored_bindings_can_be_read() {
        // Written before actions could have no key.
        let old = r#"{"custom":{"Undo":{"key":"U","primary":true,"shift":false,"alt":false}}}"#;
        let mut shortcuts: Shortcuts = serde_json::from_str(old).unwrap();
        assert_eq!(
            shortcuts.get(ShortcutAction::Undo),
            Some(KeyBinding::primary(Key::U))
        );
        shortcuts.set(ShortcutAction::ToolCrop, None);
        let json = serde_json::to_string(&shortcuts).unwrap();
        let restored: Shortcuts = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.get(ShortcutAction::ToolCrop), None);
        assert!(restored.is_customized(ShortcutAction::Undo));
    }

    #[test]
    fn all_action_and_category_identities_have_exact_english_labels() {
        use std::collections::HashSet;

        // Include Capture explicitly so the catalog matrix is identical on
        // Windows, where it is intentionally absent from ShortcutAction::ALL.
        let actions: [ShortcutAction; 54] = [
            ShortcutAction::Undo,
            ShortcutAction::Redo,
            ShortcutAction::CopyAdjustments,
            ShortcutAction::PasteAdjustments,
            ShortcutAction::NewLayer,
            ShortcutAction::GroupLayers,
            ShortcutAction::UngroupLayers,
            ShortcutAction::DuplicateLayer,
            ShortcutAction::ToggleLayer,
            ShortcutAction::BrushSizeDown,
            ShortcutAction::BrushSizeUp,
            ShortcutAction::PreviousPhoto,
            ShortcutAction::NextPhoto,
            ShortcutAction::ShowBefore,
            ShortcutAction::ToggleCompare,
            ShortcutAction::ToggleFilmstrip,
            ShortcutAction::ToggleMaskOverlay,
            ShortcutAction::ToggleFocusPoints,
            ShortcutAction::ShowCameraJpeg,
            ShortcutAction::ToggleFocusMode,
            ShortcutAction::ToggleSecondWindow,
            ShortcutAction::ToolCursor,
            ShortcutAction::ToolCrop,
            ShortcutAction::ToolBrush,
            ShortcutAction::ToolDodgeBurn,
            ShortcutAction::ToolRepair,
            ShortcutAction::ToolGrey,
            ShortcutAction::ShowGrid,
            ShortcutAction::ShowLoupe,
            ShortcutAction::ComparePhotos,
            ShortcutAction::SelectAll,
            ShortcutAction::OpenPhoto,
            ShortcutAction::Rating0,
            ShortcutAction::Rating1,
            ShortcutAction::Rating2,
            ShortcutAction::Rating3,
            ShortcutAction::Rating4,
            ShortcutAction::Rating5,
            ShortcutAction::FlagPick,
            ShortcutAction::FlagReject,
            ShortcutAction::FlagNone,
            ShortcutAction::LabelRed,
            ShortcutAction::LabelOrange,
            ShortcutAction::LabelYellow,
            ShortcutAction::LabelGreen,
            ShortcutAction::LabelBlue,
            ShortcutAction::LabelPurple,
            ShortcutAction::LabelMagenta,
            ShortcutAction::Capture,
            ShortcutAction::Delete,
            ShortcutAction::Cancel,
            ShortcutAction::Import,
            ShortcutAction::Export,
            ShortcutAction::Settings,
        ];
        let localization = Localizer::bootstrap();
        let mut keys = HashSet::new();
        for action in actions {
            assert!(keys.insert(action.key()), "duplicate key {}", action.key());
            assert_eq!(action.label(&localization), action.name(), "{action:?}");
            assert_eq!(action.category(), action.category_id().legacy_name());
            // Serde unit variants remain the exact Rust variant identities.
            let json = serde_json::to_string(&action).unwrap();
            assert_eq!(json, format!("\"{action:?}\""));
            let restored: ShortcutAction = serde_json::from_str(&json).unwrap();
            assert_eq!(restored, action);
        }
        assert_eq!(keys.len(), 54);

        let mut category_keys = HashSet::new();
        for category in ShortcutCategory::ALL {
            assert!(category_keys.insert(category.key()));
            assert_eq!(category.label(&localization), category.legacy_name());
            assert!(ShortcutAction::CATEGORIES.contains(&category.legacy_name()));
        }
        assert_eq!(category_keys.len(), 7);
    }
}
