//! The macOS menu bar.
//!
//! eframe has no menu support, so the global menu bar is built with `muda` and
//! installed on `NSApplication`. Menu clicks arrive through muda's channel and
//! are polled once per frame; because AppKit handles key equivalents before
//! winit sees the key, the egui shortcut handler steps aside while this menu is
//! installed (see `active`). The menu is rebuilt from the keymap whenever a
//! shortcut changes.

use crate::app::Cmd;
use crate::keymap::Keymap;

pub fn poll() -> Vec<Cmd> {
    let mut out = Vec::new();
    #[cfg(target_os = "macos")]
    {
        while let Ok(event) = muda::MenuEvent::receiver().try_recv() {
            if let Some(cmd) = cmd_for(event.id.0.as_str()) {
                out.push(cmd);
            }
        }
    }
    out
}

/// True when the system menu bar is installed and owns the ⌘ shortcuts.
pub fn active() -> bool {
    #[cfg(target_os = "macos")]
    {
        return INSTALLED.load(std::sync::atomic::Ordering::Relaxed);
    }
    #[allow(unreachable_code)]
    false
}

pub use platform::*;

#[cfg(not(target_os = "macos"))]
mod platform {
    use super::*;

    pub struct Native;

    pub fn install(_keymap: &Keymap) -> Option<Native> {
        None
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use super::*;
    use crate::keymap::Action;
    use muda::accelerator::{Accelerator, Code, Modifiers};
    use muda::{Menu, MenuItem, PredefinedMenuItem, Submenu};

    pub struct Native {
        // Keeping the menu alive keeps the NSMenu valid.
        _menu: Menu,
    }

    pub(super) static INSTALLED: std::sync::atomic::AtomicBool =
        std::sync::atomic::AtomicBool::new(false);

    fn code_for(key: eframe::egui::Key) -> Option<Code> {
        use eframe::egui::Key;
        Some(match key {
            Key::A => Code::KeyA,
            Key::B => Code::KeyB,
            Key::C => Code::KeyC,
            Key::D => Code::KeyD,
            Key::E => Code::KeyE,
            Key::F => Code::KeyF,
            Key::G => Code::KeyG,
            Key::H => Code::KeyH,
            Key::I => Code::KeyI,
            Key::J => Code::KeyJ,
            Key::K => Code::KeyK,
            Key::L => Code::KeyL,
            Key::M => Code::KeyM,
            Key::N => Code::KeyN,
            Key::O => Code::KeyO,
            Key::P => Code::KeyP,
            Key::Q => Code::KeyQ,
            Key::R => Code::KeyR,
            Key::S => Code::KeyS,
            Key::T => Code::KeyT,
            Key::U => Code::KeyU,
            Key::V => Code::KeyV,
            Key::W => Code::KeyW,
            Key::X => Code::KeyX,
            Key::Y => Code::KeyY,
            Key::Z => Code::KeyZ,
            Key::Num0 => Code::Digit0,
            Key::Num1 => Code::Digit1,
            Key::Num2 => Code::Digit2,
            Key::Num3 => Code::Digit3,
            Key::Num4 => Code::Digit4,
            Key::Num5 => Code::Digit5,
            Key::Num6 => Code::Digit6,
            Key::Num7 => Code::Digit7,
            Key::Num8 => Code::Digit8,
            Key::Num9 => Code::Digit9,
            Key::Comma => Code::Comma,
            Key::Period => Code::Period,
            Key::Minus => Code::Minus,
            Key::Equals | Key::Plus => Code::Equal,
            Key::OpenBracket => Code::BracketLeft,
            Key::CloseBracket => Code::BracketRight,
            Key::Space => Code::Space,
            Key::Backspace => Code::Backspace,
            Key::Delete => Code::Delete,
            Key::Escape => Code::Escape,
            Key::Enter => Code::Enter,
            _ => return None,
        })
    }

    struct Builder<'a> {
        keymap: &'a Keymap,
    }

    impl Builder<'_> {
        fn accel(&self, id: &str) -> Option<Accelerator> {
            let action = if id == "app.settings" {
                Action::Settings
            } else {
                Action::from_id(id)?
            };
            let binding = self.keymap.get(action)?;
            let mut modifiers = Modifiers::empty();
            if binding.command {
                modifiers |= Modifiers::META;
            }
            if binding.shift {
                modifiers |= Modifiers::SHIFT;
            }
            if binding.alt {
                modifiers |= Modifiers::ALT;
            }
            Some(Accelerator::new(Some(modifiers), code_for(binding.key)?))
        }

        fn item(&self, id: &str, text: &str) -> MenuItem {
            MenuItem::with_id(id, text, true, self.accel(id))
        }
    }

    pub fn install(keymap: &Keymap) -> Option<Native> {
        let mk = Builder { keymap };
        let menu = Menu::new();
        let separator = || PredefinedMenuItem::separator();

        let app = Submenu::new("Brushworks", true);
        app.append_items(&[
            &MenuItem::with_id("app.about", "About Brushworks", true, None),
            &separator(),
            &mk.item("app.settings", "Settings…"),
            &separator(),
            &PredefinedMenuItem::services(Some("Services")),
            &separator(),
            &PredefinedMenuItem::hide(Some("Hide Brushworks")),
            &PredefinedMenuItem::hide_others(Some("Hide Others")),
            &PredefinedMenuItem::show_all(Some("Show All")),
            &separator(),
            &MenuItem::with_id("app.quit", "Quit Brushworks", true, None),
        ])
        .ok()?;

        let file = Submenu::new("File", true);
        file.append_items(&[
            &mk.item("new", "New…"),
            &mk.item("open", "Open…"),
            &separator(),
            &mk.item("save", "Save"),
            &mk.item("save-as", "Save As…"),
            &mk.item("export", "Export…"),
            &separator(),
            &mk.item("close", "Close"),
        ])
        .ok()?;

        let edit = Submenu::new("Edit", true);
        edit.append_items(&[
            &mk.item("undo", "Undo"),
            &mk.item("redo", "Redo"),
            &separator(),
            &mk.item("cut", "Cut"),
            &mk.item("copy", "Copy"),
            &mk.item("paste", "Paste"),
            &separator(),
            &MenuItem::with_id("erase-selection", "Erase Selection", true, None),
            &MenuItem::with_id("fill-selection", "Fill Selection", true, None),
            &separator(),
            &mk.item("select-all", "Select All"),
            &mk.item("deselect", "Deselect"),
            &mk.item("invert-selection", "Invert Selection"),
            &separator(),
            &mk.item("settings", "Settings…"),
        ])
        .ok()?;

        let view = Submenu::new("View", true);
        view.append_items(&[
            &mk.item("zoom-in", "Zoom In"),
            &mk.item("zoom-out", "Zoom Out"),
            &mk.item("actual-size", "Actual Size"),
            &mk.item("fit-window", "Fit to Window"),
            &separator(),
            &MenuItem::with_id("toggle-rulers", "Show Rulers", true, None),
            &MenuItem::with_id("toggle-grid", "Show Pixel Grid", true, None),
            &separator(),
            &MenuItem::with_id("toggle-colors", "Colors", true, None),
            &MenuItem::with_id("toggle-layers", "Layers", true, None),
            &MenuItem::with_id("toggle-history", "History", true, None),
        ])
        .ok()?;

        let image = Submenu::new("Image", true);
        image.append_items(&[
            &MenuItem::with_id("resize-image", "Resize Image…", true, None),
            &MenuItem::with_id("canvas-size", "Canvas Size…", true, None),
            &separator(),
            &MenuItem::with_id("flip-h", "Flip Horizontal", true, None),
            &MenuItem::with_id("flip-v", "Flip Vertical", true, None),
            &MenuItem::with_id("rotate-cw", "Rotate 90° Clockwise", true, None),
            &MenuItem::with_id("rotate-ccw", "Rotate 90° Counter-Clockwise", true, None),
            &MenuItem::with_id("rotate-180", "Rotate 180°", true, None),
            &separator(),
            &MenuItem::with_id("crop", "Crop to Selection", true, None),
            &mk.item("flatten", "Flatten"),
        ])
        .ok()?;

        let layers = Submenu::new("Layers", true);
        layers.append_items(&[
            &mk.item("add-layer", "Add New Layer"),
            &mk.item("duplicate-layer", "Duplicate Layer"),
            &MenuItem::with_id("delete-layer", "Delete Layer", true, None),
            &MenuItem::with_id("merge-down", "Merge Layer Down", true, None),
            &separator(),
            &MenuItem::with_id("layer-up", "Move Layer Up", true, None),
            &MenuItem::with_id("layer-down", "Move Layer Down", true, None),
            &separator(),
            &MenuItem::with_id("layer-properties", "Layer Properties…", true, None),
        ])
        .ok()?;

        let adjustments = Submenu::new("Adjustments", true);
        adjustments
            .append_items(&[
                &MenuItem::with_id("invert-colors", "Invert Colors", true, None),
                &MenuItem::with_id("black-white", "Black and White", true, None),
                &MenuItem::with_id(
                    "brightness-contrast",
                    "Brightness / Contrast…",
                    true,
                    None,
                ),
            ])
            .ok()?;

        let effects = Submenu::new("Effects", true);
        effects
            .append_items(&[
                &MenuItem::with_id("blur", "Gaussian Blur", true, None),
                &MenuItem::with_id("sharpen", "Sharpen", true, None),
            ])
            .ok()?;

        // Distinct ids from the View menu's toggles, so each item routes on its own.
        let window = Submenu::new("Window", true);
        window
            .append_items(&[
                &MenuItem::with_id("win.colors", "Colors", true, None),
                &MenuItem::with_id("win.layers", "Layers", true, None),
                &MenuItem::with_id("win.history", "History", true, None),
                &separator(),
                &PredefinedMenuItem::minimize(Some("Minimize")),
            ])
            .ok()?;

        let help = Submenu::new("Help", true);
        help.append_items(&[
            &MenuItem::with_id("shortcuts", "Keyboard Shortcuts…", true, None),
            &MenuItem::with_id("report-bug", "Report a Bug…", true, None),
        ])
        .ok()?;

        menu.append_items(&[
            &app,
            &file,
            &edit,
            &view,
            &image,
            &layers,
            &adjustments,
            &effects,
            &window,
            &help,
        ])
        .ok()?;

        menu.init_for_nsapp();
        INSTALLED.store(true, std::sync::atomic::Ordering::Relaxed);
        eprintln!("Brushworks: installed the system menu bar");
        Some(Native { _menu: menu })
    }
}

fn cmd_for(id: &str) -> Option<Cmd> {
    Some(match id {
        "app.about" => Cmd::About,
        "app.settings" | "settings" => Cmd::Settings,
        "app.quit" => Cmd::Quit,
        "new" => Cmd::New,
        "open" => Cmd::Open,
        "save" => Cmd::Save,
        "save-as" => Cmd::SaveAs,
        "export" => Cmd::Export,
        "close" => Cmd::Close,
        "undo" => Cmd::Undo,
        "redo" => Cmd::Redo,
        "cut" => Cmd::Cut,
        "copy" => Cmd::Copy,
        "paste" => Cmd::Paste,
        "erase-selection" => Cmd::EraseSelection,
        "fill-selection" => Cmd::FillSelection,
        "select-all" => Cmd::SelectAll,
        "deselect" => Cmd::Deselect,
        "invert-selection" => Cmd::InvertSelection,
        "zoom-in" => Cmd::ZoomIn,
        "zoom-out" => Cmd::ZoomOut,
        "actual-size" => Cmd::ActualSize,
        "fit-window" => Cmd::FitWindow,
        "toggle-rulers" => Cmd::ToggleRulers,
        "toggle-grid" => Cmd::ToggleGrid,
        "toggle-colors" => Cmd::ToggleColors,
        "toggle-layers" => Cmd::ToggleLayers,
        "toggle-history" | "win.history" => Cmd::ToggleHistory,
        "win.colors" => Cmd::ToggleColors,
        "win.layers" => Cmd::ToggleLayers,
        "resize-image" => Cmd::ResizeImage,
        "canvas-size" => Cmd::CanvasSize,
        "flip-h" => Cmd::FlipH,
        "flip-v" => Cmd::FlipV,
        "rotate-cw" => Cmd::RotateCw,
        "rotate-ccw" => Cmd::RotateCcw,
        "rotate-180" => Cmd::Rotate180,
        "crop" => Cmd::CropToSelection,
        "flatten" => Cmd::Flatten,
        "add-layer" => Cmd::AddLayer,
        "duplicate-layer" => Cmd::DuplicateLayer,
        "delete-layer" => Cmd::DeleteLayer,
        "merge-down" => Cmd::MergeDown,
        "layer-up" => Cmd::MoveLayerUp,
        "layer-down" => Cmd::MoveLayerDown,
        "layer-properties" => Cmd::LayerProperties,
        "invert-colors" => Cmd::InvertColors,
        "black-white" => Cmd::BlackAndWhite,
        "brightness-contrast" => Cmd::BrightnessContrast,
        "blur" => Cmd::GaussianBlur,
        "sharpen" => Cmd::Sharpen,
        "shortcuts" => Cmd::Shortcuts,
        "report-bug" => Cmd::ReportBug,
        _ => return None,
    })
}
