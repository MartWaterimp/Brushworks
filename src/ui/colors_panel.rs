//! Colors panel: Paint.NET's colour wheel with a brightness bar under it, the
//! primary and secondary pair, and a swatch palette.

use eframe::egui::{
    self, Color32, CornerRadius, Mesh, RichText, Sense, Shape, Stroke, StrokeKind, Vec2,
};

use crate::app::{self, BrushworksApp, ColorTarget, DockPanel};
use crate::theme;

const SWATCH: f32 = 17.0;
const COLUMNS: usize = 8;
const BAR: f32 = 13.0;

pub fn show(app: &mut BrushworksApp, ui: &mut egui::Ui) {
    let skin = app.skin;
    crate::ui::dock::title(app, ui, DockPanel::Colors, false);

    // The wheel keeps its own hue and saturation, so picking a grey elsewhere does
    // not snap the wheel's marker back to red.
    app.sync_primary_hsv();

    egui::Frame::NONE
        .inner_margin(egui::Margin::symmetric(7, 6))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);

            pair(app, ui);
            ui.add_space(5.0);

            let diameter = ui.available_width().min(150.0);
            if let Some((hue, sat)) = wheel(ui, skin, diameter, app.hsv) {
                let value = app.hsv.2;
                app.set_primary_hsv(hue, sat, value);
            }

            if let Some(value) = brightness(ui, skin, app.hsv) {
                let (hue, sat, _) = app.hsv;
                app.set_primary_hsv(hue, sat, value);
            }

            let percent = format!("{:02}%", (app.hsv.2 * 100.0).round() as i32);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Brightness").size(10.0).color(skin.text_dim));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(percent).size(10.0).color(skin.text_dim));
                });
            });

            ui.add_space(4.0);
            palette(app, ui);
        });
}

/// The overlapping primary/secondary pair with the hex readout and Edit/Swap.
fn pair(app: &mut BrushworksApp, ui: &mut egui::Ui) {
    let skin = app.skin;
    ui.horizontal(|ui| {
        let (rect, response) = ui.allocate_exact_size(Vec2::new(46.0, 38.0), Sense::click());
        {
            let painter = ui.painter();
            let front = egui::Rect::from_min_size(rect.min, Vec2::splat(24.0));
            let back =
                egui::Rect::from_min_size(rect.min + Vec2::new(22.0, 14.0), Vec2::splat(24.0));
            painter.rect_filled(back, CornerRadius::same(2), app.secondary);
            painter.rect_stroke(
                back,
                CornerRadius::same(2),
                Stroke::new(1.0, skin.stroke_strong),
                StrokeKind::Inside,
            );
            painter.rect_filled(front, CornerRadius::same(2), app.primary);
            painter.rect_stroke(
                front,
                CornerRadius::same(2),
                Stroke::new(1.0, skin.stroke_strong),
                StrokeKind::Inside,
            );
        }
        if response.clicked() {
            app.open_color_picker(ColorTarget::Primary);
        }
        response.on_hover_text("Primary colour — click to edit, Swap switches the pair");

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
                if ui
                    .add(egui::Button::new(RichText::new("Edit…").size(10.5)))
                    .clicked()
                {
                    app.open_color_picker(ColorTarget::Primary);
                }
                if ui
                    .add(egui::Button::new(RichText::new("Swap").size(10.5)))
                    .clicked()
                {
                    app.swap_colors();
                }
            });
        });
    });
}

/// A hue/saturation wheel at full brightness. Returns the hue (degrees) and
/// saturation under the pointer while it is being dragged.
fn wheel(
    ui: &mut egui::Ui,
    skin: theme::Skin,
    diameter: f32,
    (hue, sat, _): (f32, f32, f32),
) -> Option<(f32, f32)> {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::click_and_drag());
    let center = rect.center();
    let radius = (diameter * 0.5 - 1.0).max(1.0);
    let painter = ui.painter();

    const SEGMENTS: usize = 96;
    let mut mesh = Mesh::default();
    // Saturation falls to zero at the middle, where the wheel is white.
    mesh.colored_vertex(center, Color32::WHITE);
    for i in 0..=SEGMENTS {
        let t = i as f32 / SEGMENTS as f32;
        let angle = t * std::f32::consts::TAU;
        let pos = center + Vec2::new(angle.cos(), angle.sin()) * radius;
        let (r, g, b) = app::hsv_to_rgb(t * 360.0, 1.0, 1.0);
        mesh.colored_vertex(pos, Color32::from_rgb(r, g, b));
    }
    for i in 0..SEGMENTS as u32 {
        mesh.add_triangle(0, i + 1, i + 2);
    }
    painter.add(Shape::mesh(mesh));
    painter.circle_stroke(center, radius, Stroke::new(1.0, skin.stroke_strong));

    let angle = hue.to_radians();
    let marker = center + Vec2::new(angle.cos(), angle.sin()) * radius * sat;
    painter.circle_stroke(marker, 5.5, Stroke::new(2.0, Color32::WHITE));
    painter.circle_stroke(marker, 5.5, Stroke::new(1.0, Color32::from_black_alpha(160)));

    let mut picked = None;
    if response.clicked() || response.dragged() {
        if let Some(pointer) = response.interact_pointer_pos() {
            let offset = pointer - center;
            let saturation = (offset.length() / radius).min(1.0);
            let hue = offset.y.atan2(offset.x).to_degrees().rem_euclid(360.0);
            picked = Some((hue, saturation));
        }
    }
    response.on_hover_cursor(egui::CursorIcon::Crosshair);
    picked
}

/// The brightness (value) bar under the wheel: full colour on the left, black on
/// the right.
fn brightness(ui: &mut egui::Ui, skin: theme::Skin, (hue, sat, value): (f32, f32, f32)) -> Option<f32> {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, BAR), Sense::click_and_drag());
    let (r, g, b) = app::hsv_to_rgb(hue, sat, 1.0);
    let bright = Color32::from_rgb(r, g, b);

    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.left_top(), bright);
    mesh.colored_vertex(rect.left_bottom(), bright);
    mesh.colored_vertex(rect.right_top(), Color32::BLACK);
    mesh.colored_vertex(rect.right_bottom(), Color32::BLACK);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);

    let painter = ui.painter();
    painter.add(Shape::mesh(mesh));
    painter.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(1.0, skin.stroke_strong),
        StrokeKind::Inside,
    );

    let x = rect.left() + value * rect.width();
    painter.vline(x, rect.y_range(), Stroke::new(2.0, Color32::WHITE));

    let mut picked = None;
    if response.clicked() || response.dragged() {
        if let Some(pointer) = response.interact_pointer_pos() {
            picked = Some(((pointer.x - rect.left()) / rect.width()).clamp(0.0, 1.0));
        }
    }
    response.on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
    picked
}

fn palette(app: &mut BrushworksApp, ui: &mut egui::Ui) {
    let skin = app.skin;
    let palette = app.palette.clone();
    egui::Grid::new("palette_grid")
        .min_col_width(SWATCH)
        .min_row_height(SWATCH)
        .spacing(Vec2::new(3.0, 3.0))
        .show(ui, |ui| {
            for (i, color) in palette.iter().enumerate() {
                let (rect, response) = ui.allocate_exact_size(Vec2::splat(SWATCH), Sense::click());
                let selected = *color == app.primary;
                ui.painter().rect_filled(rect, CornerRadius::same(2), *color);
                ui.painter().rect_stroke(
                    rect,
                    CornerRadius::same(2),
                    Stroke::new(
                        if selected { 2.0 } else { 1.0 },
                        if selected {
                            skin.accent
                        } else {
                            skin.stroke_strong
                        },
                    ),
                    StrokeKind::Inside,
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
}
