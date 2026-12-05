//! Colors panel, docked below the tool palette as in Paint.NET's default layout.

use eframe::egui::{self, Color32, CornerRadius, RichText, Sense, Vec2};

use crate::app::{BrushworksApp, ColorTarget};
use crate::theme;

const SWATCH: f32 = 17.0;
const COLUMNS: usize = 8;

pub fn show(app: &mut BrushworksApp, ui: &mut egui::Ui) {
    let skin = app.skin;
    theme::panel_title(ui, skin, "Colors");

    egui::Frame::NONE
        .inner_margin(egui::Margin::symmetric(7, 6))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);

            ui.horizontal(|ui| {
                // Primary over secondary, the pair Paint.NET keeps at the top.
                let (rect, response) = ui.allocate_exact_size(Vec2::new(46.0, 38.0), Sense::click());
                let painter = ui.painter();
                let front = egui::Rect::from_min_size(rect.min, Vec2::splat(24.0));
                let back = egui::Rect::from_min_size(
                    rect.min + Vec2::new(22.0, 14.0),
                    Vec2::splat(24.0),
                );
                painter.rect_filled(back, CornerRadius::same(2), app.secondary);
                painter.rect_stroke(
                    back,
                    CornerRadius::same(2),
                    egui::Stroke::new(1.0, skin.stroke_strong),
                    egui::StrokeKind::Inside,
                );
                painter.rect_filled(front, CornerRadius::same(2), app.primary);
                painter.rect_stroke(
                    front,
                    CornerRadius::same(2),
                    egui::Stroke::new(1.0, skin.stroke_strong),
                    egui::StrokeKind::Inside,
                );
                if response.clicked() {
                    app.open_color_picker(ColorTarget::Primary);
                }
                response.on_hover_text("Primary colour — click to edit, X swaps");

                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
                    ui.label(
                        RichText::new(format!(
                            "#{:02X}{:02X}{:02X}",
                            app.primary.r(),
                            app.primary.g(),
                            app.primary.b()
                        ))
                        .size(10.5)
                        .monospace()
                        .color(skin.text_dim),
                    );
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 3.0;
                        if ui.add(egui::Button::new(RichText::new("Edit…").size(10.5))).clicked() {
                            app.open_color_picker(ColorTarget::Primary);
                        }
                        if ui.add(egui::Button::new(RichText::new("Swap").size(10.5))).clicked() {
                            app.swap_colors();
                        }
                    });
                });
            });

            ui.add_space(3.0);

            let palette = app.palette.clone();
            egui::Grid::new("palette_grid")
                .min_col_width(SWATCH)
                .min_row_height(SWATCH)
                .spacing(Vec2::new(3.0, 3.0))
                .show(ui, |ui| {
                    for (i, color) in palette.iter().enumerate() {
                        let (rect, response) =
                            ui.allocate_exact_size(Vec2::splat(SWATCH), Sense::click());
                        let selected = *color == app.primary;
                        ui.painter().rect_filled(rect, CornerRadius::same(2), *color);
                        ui.painter().rect_stroke(
                            rect,
                            CornerRadius::same(2),
                            egui::Stroke::new(
                                if selected { 2.0 } else { 1.0 },
                                if selected { skin.accent } else { skin.stroke_strong },
                            ),
                            egui::StrokeKind::Inside,
                        );
                        if response.clicked() {
                            app.primary = *color;
                        } else if response.secondary_clicked() {
                            app.secondary = *color;
                        }
                        response.on_hover_text(format!(
                            "#{:02X}{:02X}{:02X}\nclick: primary · right-click: secondary",
                            color.r(),
                            color.g(),
                            color.b()
                        ));
                        if (i + 1) % COLUMNS == 0 {
                            ui.end_row();
                        }
                    }
                });

            let _ = Color32::WHITE;
        });

}
