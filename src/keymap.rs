//! Keyboard shortcuts and their user-editable bindings.
//!
//! Bindings are stored as plain text in
//! `~/Library/Application Support/Brushworks/keymap.conf`, one `action=keys`
//! line per shortcut, so a user can repair or share them without a JSON editor.

use eframe::egui::{InputState, Key};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    New,
    Open,
    Save,
    SaveAs,
    Export,
    Close,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    Deselect,
    InvertSelection,
    ZoomIn,
    ZoomOut,
    ActualSize,
    FitWindow,
    AddLayer,
    DuplicateLayer,
    Flatten,
    Settings,
}

impl Action {
    pub const ALL: [Action; 22] = [
        Action::New,
        Action::Open,
        Action::Save,
        Action::SaveAs,
        Action::Export,
        Action::Close,
        Action::Undo,
        Action::Redo,
        Action::Cut,
        Action::Copy,
        Action::Paste,
        Action::SelectAll,
        Action::Deselect,
        Action::InvertSelection,
        Action::ZoomIn,
        Action::ZoomOut,
        Action::ActualSize,
        Action::FitWindow,
        Action::AddLayer,
        Action::DuplicateLayer,
        Action::Flatten,
        Action::Settings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Action::New => "New image",
            Action::Open => "Open",
            Action::Save => "Save",
            Action::SaveAs => "Save as",
            Action::Export => "Export",
            Action::Close => "Close image",
            Action::Undo => "Undo",
            Action::Redo => "Redo",
            Action::Cut => "Cut",
            Action::Copy => "Copy",
            Action::Paste => "Paste",
            Action::SelectAll => "Select all",
            Action::Deselect => "Deselect",
            Action::InvertSelection => "Invert selection",
            Action::ZoomIn => "Zoom in",
            Action::ZoomOut => "Zoom out",
            Action::ActualSize => "Actual size",
            Action::FitWindow => "Fit to window",
            Action::AddLayer => "Add layer",
            Action::DuplicateLayer => "Duplicate layer",
            Action::Flatten => "Flatten",
            Action::Settings => "Settings",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Action::New => "new",
            Action::Open => "open",
            Action::Save => "save",
            Action::SaveAs => "save-as",
            Action::Export => "export",
            Action::Close => "close",
            Action::Undo => "undo",
            Action::Redo => "redo",
            Action::Cut => "cut",
            Action::Copy => "copy",
            Action::Paste => "paste",
            Action::SelectAll => "select-all",
            Action::Deselect => "deselect",
            Action::InvertSelection => "invert-selection",
            Action::ZoomIn => "zoom-in",
            Action::ZoomOut => "zoom-out",
            Action::ActualSize => "actual-size",
            Action::FitWindow => "fit-window",
            Action::AddLayer => "add-layer",
            Action::DuplicateLayer => "duplicate-layer",
            Action::Flatten => "flatten",
            Action::Settings => "settings",
        }
    }

    pub fn from_id(id: &str) -> Option<Action> {
        Action::ALL.into_iter().find(|a| a.id() == id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding {
    pub key: Key,
    pub command: bool,
    pub shift: bool,
    pub alt: bool,
}

impl Binding {
    pub const fn new(key: Key, command: bool, shift: bool, alt: bool) -> Self {
        Binding {
            key,
            command,
            shift,
            alt,
        }
    }

    pub fn matches(&self, input: &InputState) -> bool {
        let modifiers = input.modifiers;
        modifiers.command == self.command
            && modifiers.shift == self.shift
            && modifiers.alt == self.alt
            && input.key_pressed(self.key)
    }

    /// How the shortcut reads in menus and the settings window.
    pub fn text(&self) -> String {
        let mut out = String::new();
        if self.command {
            out.push('⌘');
        }
        if self.shift {
            out.push('⇧');
        }
        if self.alt {
            out.push('⌥');
        }
        out.push_str(key_label(self.key));
        out
    }

    fn to_config(self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if self.command {
            parts.push("cmd");
        }
        if self.shift {
            parts.push("shift");
        }
        if self.alt {
            parts.push("alt");
        }
        parts.join("+") + "+" + self.key.name()
    }

    fn from_config(text: &str) -> Option<Binding> {
        let mut parts: Vec<&str> = text.split('+').filter(|p| !p.is_empty()).collect();
        let key = Key::from_name(parts.pop()?)?;
        let mut binding = Binding::new(key, false, false, false);
        for part in parts {
            match part.to_ascii_lowercase().as_str() {
                "cmd" | "command" | "super" | "meta" => binding.command = true,
                "shift" => binding.shift = true,
                "alt" | "option" => binding.alt = true,
                _ => return None,
            }
        }
        Some(binding)
    }
}

fn key_label(key: Key) -> &'static str {
    match key {
        Key::Comma => ",",
        Key::Period => ".",
        Key::Minus => "−",
        Key::Equals | Key::Plus => "=",
        Key::Space => "Space",
        Key::OpenBracket => "[",
        Key::CloseBracket => "]",
        Key::Backslash => "\\",
        Key::Slash => "/",
        Key::Backspace => "⌫",
        Key::Delete => "⌦",
        Key::Enter => "↩",
        Key::Escape => "Esc",
        Key::Tab => "⇥",
        other => other.symbol_or_name(),
    }
}

fn default_binding(action: Action) -> Binding {
    const C: bool = true;
    match action {
        Action::New => Binding::new(Key::N, C, false, false),
        Action::Open => Binding::new(Key::O, C, false, false),
        Action::Save => Binding::new(Key::S, C, false, false),
        Action::SaveAs => Binding::new(Key::S, C, true, false),
        Action::Export => Binding::new(Key::E, C, false, false),
        Action::Close => Binding::new(Key::W, C, false, false),
        Action::Undo => Binding::new(Key::Z, C, false, false),
        Action::Redo => Binding::new(Key::Z, C, true, false),
        Action::Cut => Binding::new(Key::X, C, false, false),
        Action::Copy => Binding::new(Key::C, C, false, false),
        Action::Paste => Binding::new(Key::V, C, false, false),
        Action::SelectAll => Binding::new(Key::A, C, false, false),
        Action::Deselect => Binding::new(Key::D, C, false, false),
        Action::InvertSelection => Binding::new(Key::I, C, true, false),
        Action::ZoomIn => Binding::new(Key::Equals, C, false, false),
        Action::ZoomOut => Binding::new(Key::Minus, C, false, false),
        Action::ActualSize => Binding::new(Key::Num0, C, false, false),
        Action::FitWindow => Binding::new(Key::Num9, C, false, false),
        Action::AddLayer => Binding::new(Key::N, C, true, false),
        Action::DuplicateLayer => Binding::new(Key::D, C, true, false),
        Action::Flatten => Binding::new(Key::F, C, true, false),
        Action::Settings => Binding::new(Key::Comma, C, false, false),
    }
}

pub struct Keymap {
    slots: Vec<(Action, Option<Binding>)>,
}

impl Default for Keymap {
    fn default() -> Self {
        Keymap {
            slots: Action::ALL
                .into_iter()
                .map(|a| (a, Some(default_binding(a))))
                .collect(),
        }
    }
}

impl Keymap {
    pub fn config_path() -> Option<PathBuf> {
        let home = std::env::var_os("HOME")?;
        let mut path = PathBuf::from(home);
        path.push("Library/Application Support/Brushworks");
        Some(path)
    }

    pub fn load() -> Keymap {
        let mut map = Keymap::default();
        let Some(dir) = Self::config_path() else {
            return map;
        };
        let Ok(text) = std::fs::read_to_string(dir.join("keymap.conf")) else {
            return map;
        };
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((id, keys)) = line.split_once('=') else {
                continue;
            };
            let (Some(action), Some(binding)) = (
                Action::from_id(id.trim()),
                Binding::from_config(keys.trim()),
            ) else {
                continue;
            };
            map.put(action, Some(binding));
        }
        map
    }

    pub fn save(&self) {
        let Some(dir) = Self::config_path() else {
            return;
        };
        if std::fs::create_dir_all(&dir).is_err() {
            return;
        }
        let mut text = String::from("# Brushworks keyboard shortcuts\n");
        for (action, binding) in &self.slots {
            text.push_str(action.id());
            text.push('=');
            if let Some(binding) = binding {
                text.push_str(&binding.to_config());
            }
            text.push('\n');
        }
        let _ = std::fs::write(dir.join("keymap.conf"), text);
    }

    pub fn get(&self, action: Action) -> Option<Binding> {
        self.slots
            .iter()
            .find(|(a, _)| *a == action)
            .and_then(|(_, b)| *b)
    }

    fn put(&mut self, action: Action, binding: Option<Binding>) {
        if let Some(slot) = self.slots.iter_mut().find(|(a, _)| *a == action) {
            slot.1 = binding;
        }
    }

    /// Bind `action`, clearing the same combination from any other action.
    pub fn set(&mut self, action: Action, binding: Option<Binding>) {
        if let Some(binding) = binding {
            for (other, slot) in self.slots.iter_mut() {
                if *other != action && *slot == Some(binding) {
                    *slot = None;
                }
            }
        }
        self.put(action, binding);
    }

    pub fn reset(&mut self) {
        for (action, slot) in self.slots.iter_mut() {
            *slot = Some(default_binding(*action));
        }
    }

    /// The action already using this combination, if any.
    pub fn conflict(&self, binding: Binding, except: Action) -> Option<Action> {
        self.slots
            .iter()
            .find(|(a, b)| *a != except && *b == Some(binding))
            .map(|(a, _)| *a)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_round_trip() {
        let defaults = Keymap::default();
        for action in Action::ALL {
            let binding = defaults.get(action).expect("every action has a default");
            let text = binding.to_config();
            assert_eq!(
                Binding::from_config(&text),
                Some(binding),
                "{action:?} lost its binding through {text}"
            );
        }
    }

    #[test]
    fn rebinding_clears_the_old_owner() {
        let mut map = Keymap::default();
        let undo = Binding::new(Key::Z, true, false, false);
        assert_eq!(map.get(Action::Undo), Some(undo));
        map.set(Action::Redo, Some(undo));
        assert_eq!(map.get(Action::Undo), None);
        assert_eq!(map.get(Action::Redo), Some(undo));
        map.reset();
        assert_eq!(map.get(Action::Undo), Some(undo));
    }

    #[test]
    fn shortcut_text_reads_like_a_mac_menu() {
        assert_eq!(
            Binding::new(Key::Z, true, true, false).text(),
            "⌘⇧Z"
        );
        assert_eq!(Binding::new(Key::Comma, true, false, false).text(), "⌘,");
    }
}
