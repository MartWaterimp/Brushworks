//! Floating Colors panel, anchored bottom-left like Paint.NET's default layout.

use eframe::egui::{self, Align2, Color32, CornerRadius, RichText, Sense, Vec2};

use crate::app::{BrushworksApp, ColorTarget};

pub fn show(app: &mut BrushworksApp, ctx: &egui::Context) {
    let skin = app.skin;
    egui::Window::new("Colors")
        .anchor(Align2::LEFT_BOTTOM, Vec2::new(86.0, -34.0))
        .resizable(false)
        .collapsible(true)
        .default_width(196.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                // Primary / secondary swatches.
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(52.0, 40.0), Sense::click());
                let p = ui.painter();
                let back = egui::Rect::from_min_size(
                    rect.min + Vec2::new(14.0, 12.0),
                    Vec2::new(26.0, 26.0),
                );
                let front = egui::Rect::from_min_size(rect.min, Vec2::new(26.0, 26.0));
                p.rect_filled(back, CornerRadius::same(4), app.secondary);
                p.rect_stroke(
                    back,
                    CornerRadius::same(4),
                    egui::Stroke::new(1.0, skin.stroke_strong),
                    egui::StrokeKind::Inside,
                );
                p.rect_filled(front, CornerRadius::same(4), app.primary);
                p.rect_stroke(
                    front,
                    CornerRadius::same(4),
                    egui::Stroke::new(1.0, skin.stroke_strong),
                    egui::StrokeKind::Inside,
                );
                if resp.clicked() {
                    app.open_color_picker(ColorTarget::Primary);
                }
                resp.on_hover_text("Primary colour");

                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "#{:02X}{:02X}{:02X}",
                            app.primary.r(),
                            app.primary.g(),
                            app.primary.b()
                        ))
                        .size(11.0)
                        .monospace()
                        .color(skin.text_dim),
                    );
                    ui.horizontal(|ui| {
                        if ui.small_button("Edit…").clicked() {
                            app.open_color_picker(ColorTarget::Primary);
                        }
                        if ui.small_button("Swap").clicked() {
                            app.swap_colors();
                        }
                    });
                });
            });

            ui.add_space(2.0);
            let columns = 10;
            let swatch = 16.0;
            let palette = app.palette.clone();
            egui::Grid::new("palette_grid")
                .spacing(Vec2::new(2.0, 2.0))
                .show(ui, |ui| {
                    for (i, color) in palette.iter().enumerate() {
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::splat(swatch), Sense::click());
                        ui.painter().rect_filled(rect, CornerRadius::same(3), *color);
                        ui.painter().rect_stroke(
                            rect,
                            CornerRadius::same(3),
                            egui::Stroke::new(1.0, skin.stroke),
                            egui::StrokeKind::Inside,
                        );
                        if resp.clicked() {
                            app.primary = *color;
                        }
                        resp.on_hover_text(format!(
                            "#{:02X}{:02X}{:02X}",
                            color.r(),
                            color.g(),
                            color.b()
                        ));
                        if (i + 1) % columns == 0 {
                            ui.end_row();
                        }
                    }
                });

            let _ = Color32::WHITE;
        });
}
