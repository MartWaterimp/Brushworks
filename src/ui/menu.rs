//! The in-window menu bar, mirroring Paint.NET's menu order.

use eframe::egui::{self, RichText};

use crate::app::{BrushworksApp, Cmd};

fn item(ui: &mut egui::Ui, app: &mut BrushworksApp, label: &str, shortcut: &str, cmd: Cmd) {
    let text = if shortcut.is_empty() {
        RichText::new(label).size(12.5)
    } else {
        RichText::new(format!("{label}\u{2003}\u{2003}{shortcut}")).size(12.5)
    };
    if ui.add(egui::Button::new(text).frame(false)).clicked() {
        ui.close();
        app.cmd(ui.ctx(), cmd);
    }
}

fn disabled(ui: &mut egui::Ui, label: &str, shortcut: &str) {
    let text = if shortcut.is_empty() {
        label.to_string()
    } else {
        format!("{label}\u{2003}\u{2003}{shortcut}")
    };
    ui.add_enabled(
        false,
        egui::Button::new(RichText::new(text).size(12.5)).frame(false),
    );
}

pub fn show(app: &mut BrushworksApp, ui: &mut egui::Ui) {
    // Paint.NET's menu bar is plain text on the chrome, not a row of buttons.
    let hover = app.skin.button_hover;
    ui.style_mut().spacing.button_padding = egui::vec2(7.0, 3.0);
    {
        let widgets = &mut ui.style_mut().visuals.widgets;
        widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
        widgets.inactive.bg_fill = egui::Color32::TRANSPARENT;
        widgets.hovered.weak_bg_fill = hover;
        widgets.open.weak_bg_fill = hover;
    }

    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = 1.0;

        ui.menu_button("File", |ui| {
            ui.set_min_width(220.0);
            item(ui, app, "New…", "⌘N", Cmd::New);
            item(ui, app, "Open…", "⌘O", Cmd::Open);
            ui.separator();
            item(ui, app, "Save", "⌘S", Cmd::Save);
            item(ui, app, "Save As…", "⇧⌘S", Cmd::SaveAs);
            item(ui, app, "Export…", "⌘E", Cmd::Export);
            ui.separator();
            item(ui, app, "Close", "", Cmd::Close);
            item(ui, app, "Quit Brushworks", "⌘Q", Cmd::Quit);
        });

        ui.menu_button("Edit", |ui| {
            ui.set_min_width(240.0);
            let undo = app
                .history
                .undo_label()
                .map(|l| format!("Undo {l}"))
                .unwrap_or_else(|| "Undo".into());
            let redo = app
                .history
                .redo_label()
                .map(|l| format!("Redo {l}"))
                .unwrap_or_else(|| "Redo".into());
            if app.history.can_undo() {
                item(ui, app, &undo, "⌘Z", Cmd::Undo);
            } else {
                disabled(ui, &undo, "⌘Z");
            }
            if app.history.can_redo() {
                item(ui, app, &redo, "⇧⌘Z", Cmd::Redo);
            } else {
                disabled(ui, &redo, "⇧⌘Z");
            }
            ui.separator();
            item(ui, app, "Cut", "⌘X", Cmd::Cut);
            item(ui, app, "Copy", "⌘C", Cmd::Copy);
            item(ui, app, "Paste", "⌘V", Cmd::Paste);
            ui.separator();
            item(ui, app, "Erase Selection", "⌫", Cmd::EraseSelection);
            item(ui, app, "Fill Selection", "", Cmd::FillSelection);
            ui.separator();
            item(ui, app, "Select All", "⌘A", Cmd::SelectAll);
            item(ui, app, "Deselect", "⌘D", Cmd::Deselect);
            item(ui, app, "Invert Selection", "⌘I", Cmd::InvertSelection);
        });

        ui.menu_button("View", |ui| {
            ui.set_min_width(220.0);
            item(ui, app, "Zoom In", "⌘+", Cmd::ZoomIn);
            item(ui, app, "Zoom Out", "⌘-", Cmd::ZoomOut);
            item(ui, app, "Actual Size", "⌘0", Cmd::ActualSize);
            item(ui, app, "Fit to Window", "⌘9", Cmd::FitWindow);
            ui.separator();
            let mut rulers = app.view.rulers;
            if ui.checkbox(&mut rulers, "Show Rulers").changed() {
                app.view.rulers = rulers;
            }
            let mut grid = app.view.grid;
            if ui.checkbox(&mut grid, "Show Pixel Grid").changed() {
                app.view.grid = grid;
            }
            ui.separator();
            let mut colors = app.show_colors;
            if ui.checkbox(&mut colors, "Colors Panel").changed() {
                app.show_colors = colors;
            }
            let mut layers = app.show_layers;
            if ui.checkbox(&mut layers, "Layers Panel").changed() {
                app.show_layers = layers;
            }
            let mut history = app.show_history;
            if ui.checkbox(&mut history, "History Panel").changed() {
                app.show_history = history;
            }
            ui.separator();
            let mut dark = app.skin.dark;
            if ui
                .checkbox(&mut dark, "Dark Appearance")
                .on_hover_text("Follows the system appearance when Brushworks starts")
                .changed()
            {
                app.cmd(ui.ctx(), Cmd::ToggleDark);
            }
        });

        ui.menu_button("Image", |ui| {
            ui.set_min_width(230.0);
            item(ui, app, "Resize Image…", "", Cmd::ResizeImage);
            item(ui, app, "Canvas Size…", "", Cmd::CanvasSize);
            ui.separator();
            item(ui, app, "Flip Horizontal", "", Cmd::FlipH);
            item(ui, app, "Flip Vertical", "", Cmd::FlipV);
            item(ui, app, "Rotate 90° Clockwise", "", Cmd::RotateCw);
            item(ui, app, "Rotate 90° Counter-Clockwise", "", Cmd::RotateCcw);
            item(ui, app, "Rotate 180°", "", Cmd::Rotate180);
            ui.separator();
            item(ui, app, "Crop to Selection", "", Cmd::CropToSelection);
            item(ui, app, "Flatten", "⇧⌘F", Cmd::Flatten);
        });

        ui.menu_button("Layers", |ui| {
            ui.set_min_width(230.0);
            item(ui, app, "Add New Layer", "⇧⌘N", Cmd::AddLayer);
            item(ui, app, "Duplicate Layer", "⇧⌘D", Cmd::DuplicateLayer);
            item(ui, app, "Delete Layer", "", Cmd::DeleteLayer);
            item(ui, app, "Merge Layer Down", "", Cmd::MergeDown);
            ui.separator();
            item(ui, app, "Move Layer Up", "", Cmd::MoveLayerUp);
            item(ui, app, "Move Layer Down", "", Cmd::MoveLayerDown);
            ui.separator();
            item(ui, app, "Import from File…", "", Cmd::ImportLayer);
            item(ui, app, "Layer Properties…", "F4", Cmd::LayerProperties);
        });

        ui.menu_button("Adjustments", |ui| {
            ui.set_min_width(200.0);
            item(ui, app, "Invert Colors", "⇧⌘I", Cmd::InvertColors);
            item(ui, app, "Black and White", "", Cmd::BlackAndWhite);
            item(ui, app, "Brightness / Contrast…", "", Cmd::BrightnessContrast);
        });

        ui.menu_button("Effects", |ui| {
            ui.set_min_width(190.0);
            item(ui, app, "Gaussian Blur", "", Cmd::GaussianBlur);
            item(ui, app, "Sharpen", "", Cmd::Sharpen);
            ui.separator();
            disabled(ui, "Distort / Render (v0.2)", "");
        });

        ui.menu_button("Window", |ui| {
            ui.set_min_width(190.0);
            let mut colors = app.show_colors;
            if ui.checkbox(&mut colors, "Colors").changed() {
                app.show_colors = colors;
            }
            let mut layers = app.show_layers;
            if ui.checkbox(&mut layers, "Layers").changed() {
                app.show_layers = layers;
            }
            let mut history = app.show_history;
            if ui.checkbox(&mut history, "History").changed() {
                app.show_history = history;
            }
        });

        ui.menu_button("Help", |ui| {
            ui.set_min_width(230.0);
            item(ui, app, "Keyboard Shortcuts", "", Cmd::Shortcuts);
            item(ui, app, "Report a Bug…", "", Cmd::ReportBug);
            ui.separator();
            item(ui, app, "About Brushworks", "", Cmd::About);
        });

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(8.0);
            ui.label(
                RichText::new(crate::version::short_line())
                    .size(11.0)
                    .color(app.skin.text_dim),
            );
        });
    });

    let rect = ui.max_rect();
    crate::theme::panel_edge_h(ui, rect, app.skin);
}
