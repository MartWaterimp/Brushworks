//! Tool options strip under the menu bar, like Paint.NET's toolbar.

use eframe::egui::{self, RichText};
use crate::app::BrushworksApp;
use crate::tools::{FillStyle, Tool};

pub fn show(app: &mut BrushworksApp, ui: &mut egui::Ui) {
    let skin = app.skin;
    ui.spacing_mut().slider_width = 108.0;
    ui.spacing_mut().button_padding = egui::vec2(6.0, 3.0);
    let sep = |ui: &mut egui::Ui| {
        ui.add_space(2.0);
        ui.separator();
        ui.add_space(2.0);
    };
    ui.horizontal_centered(|ui| {
        ui.label(
            RichText::new(app.tool.label())
                .strong()
                .size(12.5)
                .color(skin.text),
        );
        ui.add_space(4.0);
        ui.separator();

        if app.tool.uses_brush_size() {
            sep(ui);
            ui.label("Size");
            ui.add(
                egui::DragValue::new(&mut app.opts.size)
                    .range(1.0..=500.0)
                    .speed(0.5)
                    .suffix(" px"),
            );
        }

        if matches!(
            app.tool,
            Tool::Brush | Tool::Eraser | Tool::CloneStamp
        ) {
            sep(ui);
            ui.label("Hardness");
            ui.add(
                egui::Slider::new(&mut app.opts.hardness, 0.0..=1.0)
                    .fixed_decimals(0)
                    .show_value(false),
            );
        }

        if app.tool.uses_tolerance() {
            sep(ui);
            ui.label("Tolerance");
            ui.add(
                egui::DragValue::new(&mut app.opts.tolerance)
                    .range(0..=255)
                    .speed(1.0)
                    .suffix("%"),
            );
        }

        if app.tool.is_shape() {
            sep(ui);
            ui.label("Fill");
            egui::ComboBox::from_id_salt("fill_style")
                .width(118.0)
                .selected_text(app.opts.fill.label())
                .show_ui(ui, |ui| {
                    for style in FillStyle::ALL {
                        ui.selectable_value(&mut app.opts.fill, style, style.label());
                    }
                });
        }

        if matches!(
            app.tool,
            Tool::Brush
                | Tool::Eraser
                | Tool::Pencil
                | Tool::Line
                | Tool::Rectangle
                | Tool::Ellipse
                | Tool::Bucket
                | Tool::MagicWand
                | Tool::Gradient
        ) {
            sep(ui);
            ui.checkbox(&mut app.opts.antialias, "Antialiasing");
        }

        if matches!(
            app.tool,
            Tool::MagicWand | Tool::ColorPicker | Tool::CloneStamp
        ) {
            ui.checkbox(&mut app.opts.sample_merged, "Sample merged");
        }

        if app.tool == Tool::Gradient {
            ui.checkbox(&mut app.opts.gradient_transparent, "Transparent ends");
        }

        if app.tool == Tool::CloneStamp && app.clone_anchor.is_none() {
            ui.label(
                RichText::new("⌥-click to set the source")
                    .size(11.0)
                    .color(skin.text_dim),
            );
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(4.0);
            // Colour chips mirror the Paint.NET toolbar's foreground/background pair.
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(46.0, 22.0), egui::Sense::click());
            let p = ui.painter();
            let back = egui::Rect::from_min_size(
                rect.min + egui::vec2(12.0, 6.0),
                egui::vec2(28.0, 14.0),
            );
            let front = egui::Rect::from_min_size(rect.min, egui::vec2(28.0, 14.0));
            p.rect_filled(back, 3, app.secondary);
            p.rect_stroke(
                back,
                3,
                egui::Stroke::new(1.0, skin.stroke_strong),
                egui::StrokeKind::Inside,
            );
            p.rect_filled(front, 3, app.primary);
            p.rect_stroke(
                front,
                3,
                egui::Stroke::new(1.0, skin.stroke_strong),
                egui::StrokeKind::Inside,
            );
            if resp.clicked() {
                app.open_color_picker(crate::app::ColorTarget::Primary);
            }
            resp.on_hover_text("Primary and secondary colours — click to edit");
        });
    });

    let rect = ui.max_rect();
    crate::theme::panel_edge_h(ui, rect, skin);
}
