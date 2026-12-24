//! Customizable keyboard shortcuts.
//!
//! Every action that can be triggered by a keyboard shortcut is listed in
//! [`ShortcutAction`]. The default bindings match the hardcoded shortcuts
//! that were used before this module existed. Users can override any binding
//! in the settings; custom bindings are stored in the settings file.

use eframe::egui::{self, Key, Modifiers};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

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
    ToggleFocusMode,
    ToggleSecondWindow,
    // Tools
    ToolCursor,
    ToolCrop,
    ToolBrush,
    ToolRepair,
    // Library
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
    /// Take a photo with a connected camera. Exists on all systems, so that settings can be
    /// read everywhere.
    Capture,
    // General (context-dependent: deletes layers or repairs in Develop, photos in Library)
    Delete,
    Cancel,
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
        Self::Delete,
        Self::BrushSizeDown,
        Self::BrushSizeUp,
        Self::PreviousPhoto,
        Self::NextPhoto,
        Self::ShowBefore,
        Self::ToggleCompare,
        Self::ToggleFilmstrip,
        Self::ToggleMaskOverlay,
        Self::ToggleFocusPoints,
        Self::ToggleFocusMode,
        Self::ToggleSecondWindow,
        Self::ToolCursor,
        Self::ToolCrop,
        Self::ToolBrush,
        Self::ToolRepair,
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
        // Tethering is not available on Windows.
        #[cfg(not(windows))]
        Self::Capture,
        Self::Cancel,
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
            Self::Delete => "Delete (layer, repair, or photo)",
            Self::BrushSizeDown => "Brush size down",
            Self::BrushSizeUp => "Brush size up",
            Self::PreviousPhoto => "Previous photo",
            Self::NextPhoto => "Next photo",
            Self::ShowBefore => "Show before (hold)",
            Self::ToggleCompare => "Before/after compare",
            Self::ToggleFilmstrip => "Toggle filmstrip",
            Self::ToggleMaskOverlay => "Toggle mask overlay",
            Self::ToggleFocusPoints => "Toggle focus points",
            Self::ToggleFocusMode => "Focus mode",
            Self::ToggleSecondWindow => "Second window",
            Self::ToolCursor => "Cursor tool",
            Self::ToolCrop => "Crop tool",
            Self::ToolBrush => "Brush tool",
            Self::ToolRepair => "Repair tool",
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
            Self::Capture => "Take a photo with the camera",
            Self::Cancel => "Cancel / close",
        }
    }

    /// Category for grouping in the settings UI.
    pub fn category(self) -> &'static str {
        match self {
            Self::Undo | Self::Redo | Self::CopyAdjustments | Self::PasteAdjustments => "Edit",
            Self::NewLayer | Self::GroupLayers | Self::UngroupLayers | Self::DuplicateLayer => {
                "Layers"
            }
            Self::BrushSizeDown | Self::BrushSizeUp => "Brush",
            Self::PreviousPhoto | Self::NextPhoto => "Navigation",
            Self::ShowBefore
            | Self::ToggleCompare
            | Self::ToggleFilmstrip
            | Self::ToggleMaskOverlay
            | Self::ToggleFocusPoints
            | Self::ToggleFocusMode
            | Self::ToggleSecondWindow => "View",
            Self::ToolCursor | Self::ToolCrop | Self::ToolBrush | Self::ToolRepair => "Tools",
            Self::SelectAll
            | Self::OpenPhoto
            | Self::Rating0
            | Self::Rating1
            | Self::Rating2
            | Self::Rating3
            | Self::Rating4
            | Self::Rating5
            | Self::FlagPick
            | Self::FlagReject
            | Self::FlagNone => "Library",
            Self::Capture => "Tethering",
            Self::Delete | Self::Cancel => "General",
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
        Key::Enter => "Enter".to_string(),
        Key::Escape => "Esc".to_string(),
        Key::Space => "Space".to_string(),
        other => format!("{other:?}"),
    }
}

/// User-customizable keyboard shortcuts.
///
/// Only overridden bindings are stored; everything else uses the default.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Shortcuts {
    custom: HashMap<ShortcutAction, KeyBinding>,
}

impl Shortcuts {
    /// The effective binding for an action (custom or default).
    pub fn get(&self, action: ShortcutAction) -> KeyBinding {
        self.custom
            .get(&action)
            .copied()
            .unwrap_or_else(|| default_binding(action))
    }

    /// Override the binding for an action.
    pub fn set(&mut self, action: ShortcutAction, binding: KeyBinding) {
        if binding == default_binding(action) {
            self.custom.remove(&action);
        } else {
            self.custom.insert(action, binding);
        }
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

    /// Find another action that uses the same binding (for conflict warnings).
    pub fn find_conflict(
        &self,
        binding: &KeyBinding,
        exclude: ShortcutAction,
    ) -> Option<ShortcutAction> {
        ShortcutAction::ALL
            .iter()
            .copied()
            .find(|&a| a != exclude && self.get(a) == *binding)
    }

    /// Whether the action's binding was just pressed.
    ///
    /// Uses `consume_key` so the key event is marked as handled.
    pub fn consume(&self, action: ShortcutAction, ctx: &egui::Context) -> bool {
        let binding = self.get(action);
        ctx.input_mut(|i| i.consume_key(binding.modifiers(), binding.key))
    }
}

/// The default binding for each action.
fn default_binding(action: ShortcutAction) -> KeyBinding {
    match action {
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
        ShortcutAction::ToggleFocusPoints => KeyBinding {
            alt: true,
            ..KeyBinding::primary(Key::F)
        },
        ShortcutAction::ToggleFocusMode => KeyBinding::new(Key::F),
        ShortcutAction::ToggleSecondWindow => KeyBinding::primary_shift(Key::F),
        ShortcutAction::ToolCursor => KeyBinding::new(Key::H),
        ShortcutAction::ToolCrop => KeyBinding::new(Key::C),
        ShortcutAction::ToolBrush => KeyBinding::new(Key::B),
        ShortcutAction::ToolRepair => KeyBinding::new(Key::Q),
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_bindings_are_unique() {
        let shortcuts = Shortcuts::default();
        for (i, &a) in ShortcutAction::ALL.iter().enumerate() {
            for &b in &ShortcutAction::ALL[i + 1..] {
                assert_ne!(
                    shortcuts.get(a),
                    shortcuts.get(b),
                    "{:?} and {:?} share a binding",
                    a,
                    b
                );
            }
        }
    }

    #[test]
    fn custom_binding_overrides_default() {
        let mut shortcuts = Shortcuts::default();
        let custom = KeyBinding::primary(Key::U);
        shortcuts.set(ShortcutAction::Undo, custom);
        assert_eq!(shortcuts.get(ShortcutAction::Undo), custom);
        assert!(shortcuts.is_customized(ShortcutAction::Undo));
    }

    #[test]
    fn setting_default_removes_custom() {
        let mut shortcuts = Shortcuts::default();
        shortcuts.set(ShortcutAction::Undo, KeyBinding::primary(Key::U));
        shortcuts.set(ShortcutAction::Undo, default_binding(ShortcutAction::Undo));
        assert!(!shortcuts.is_customized(ShortcutAction::Undo));
    }

    #[test]
    fn reset_restores_default() {
        let mut shortcuts = Shortcuts::default();
        shortcuts.set(ShortcutAction::Undo, KeyBinding::primary(Key::U));
        shortcuts.reset(ShortcutAction::Undo);
        assert_eq!(
            shortcuts.get(ShortcutAction::Undo),
            default_binding(ShortcutAction::Undo)
        );
    }

    #[test]
    fn conflict_detection_finds_duplicate() {
        let mut shortcuts = Shortcuts::default();
        let redo_binding = shortcuts.get(ShortcutAction::Redo);
        shortcuts.set(ShortcutAction::Undo, redo_binding);
        let conflict = shortcuts.find_conflict(&redo_binding, ShortcutAction::Undo);
        assert_eq!(conflict, Some(ShortcutAction::Redo));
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
    fn serialization_roundtrip() {
        let mut shortcuts = Shortcuts::default();
        shortcuts.set(ShortcutAction::Undo, KeyBinding::primary(Key::U));
        shortcuts.set(ShortcutAction::ToolCrop, KeyBinding::new(Key::R));
        let json = serde_json::to_string(&shortcuts).unwrap();
        let restored: Shortcuts = serde_json::from_str(&json).unwrap();
        assert_eq!(
            restored.get(ShortcutAction::Undo),
            KeyBinding::primary(Key::U)
        );
        assert_eq!(
            restored.get(ShortcutAction::ToolCrop),
            KeyBinding::new(Key::R)
        );
    }
}
