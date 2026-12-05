//! Left tool palette in Paint.NET's two-column arrangement.

use eframe::egui::{self, Color32, CornerRadius, Sense, Vec2};
use crate::app::BrushworksApp;
use crate::tools::Tool;
use crate::ui::icons;

pub fn show(app: &mut BrushworksApp, ui: &mut egui::Ui) {
    let skin = app.skin;
    let button = 31.0;
    ui.spacing_mut().item_spacing = Vec2::new(2.0, 2.0);

    let mut seen: Vec<Tool> = Vec::new();
    for row in Tool::PALETTE {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for tool in row {
                if seen.contains(&tool) {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(button), Sense::hover());
                    let _ = rect;
                    continue;
                }
                seen.push(tool);
                tool_button(app, ui, tool, button);
            }
        });
    }

    ui.add_space(2.0);

    // Current colours, as in Paint.NET's palette footer.
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(button * 2.0 + 2.0), Sense::click());
    let p = ui.painter();
    let back = egui::Rect::from_min_size(
        rect.min + Vec2::new(button * 0.6, button * 0.6),
        Vec2::splat(button * 0.9),
    );
    let front = egui::Rect::from_min_size(rect.min, Vec2::splat(button * 0.9));
    p.rect_filled(back, 4, app.secondary);
    p.rect_stroke(
        back,
        4,
        egui::Stroke::new(1.0, skin.stroke_strong),
        egui::StrokeKind::Inside,
    );
    p.rect_filled(front, 4, app.primary);
    p.rect_stroke(
        front,
        4,
        egui::Stroke::new(1.0, skin.stroke_strong),
        egui::StrokeKind::Inside,
    );
    if resp.clicked() {
        app.open_color_picker(crate::app::ColorTarget::Primary);
    }
    resp.on_hover_text("Primary colour (X swaps with secondary)");
    let _ = Color32::WHITE;
}

fn tool_button(app: &mut BrushworksApp, ui: &mut egui::Ui, tool: Tool, size: f32) {
    let skin = app.skin;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let selected = app.tool == tool;
    let hovered = response.hovered();
    let painter = ui.painter();
    let bg = if selected {
        skin.accent
    } else if hovered && tool.available() {
        skin.button_hover
    } else {
        Color32::TRANSPARENT
    };
    painter.rect_filled(rect, CornerRadius::same(5), bg);
    if !selected && hovered && tool.available() {
        painter.rect_stroke(
            rect,
            CornerRadius::same(5),
            egui::Stroke::new(1.0, skin.stroke_strong),
            egui::StrokeKind::Inside,
        );
    }
    let fg = if selected {
        Color32::WHITE
    } else if tool.available() {
        skin.text
    } else {
        skin.text_dim.gamma_multiply(0.75)
    };
    icons::draw_tool_icon(painter, rect, tool, fg, if selected { Color32::WHITE } else { skin.accent });

    let hint = match tool.shortcut() {
        Some(key) if tool.available() => format!("{} — {}\n{}", tool.label(), tool.hint(), key),
        Some(_) => format!("{} — {}\n{}", tool.label(), tool.hint(), "Not in this beta"),
        None => tool.label().to_string(),
    };
    if response.clicked() {
        if tool.available() {
            app.set_tool(tool);
        } else {
            app.status = format!("{} arrives in v0.2", tool.label());
        }
    }
    response.on_hover_text(hint);
}
