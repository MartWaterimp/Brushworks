//! Left tool palette in Paint.NET's two-column arrangement.

use eframe::egui::{self, Color32, CornerRadius, Sense, Vec2};

use crate::app::BrushworksApp;
use crate::theme;
use crate::tools::Tool;
use crate::ui::icons;

const BUTTON: f32 = 30.0;

pub fn show(app: &mut BrushworksApp, ui: &mut egui::Ui) {
    let skin = app.skin;
    theme::panel_title(ui, skin, "Tools");

    egui::Frame::NONE
        .inner_margin(egui::Margin {
            left: 7,
            right: 4,
            top: 6,
            bottom: 7,
        })
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(2.0, 2.0);
            let mut seen: Vec<Tool> = Vec::new();
            for row in Tool::PALETTE {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for tool in row {
                        if seen.contains(&tool) {
                            ui.allocate_exact_size(Vec2::splat(BUTTON), Sense::hover());
                            continue;
                        }
                        seen.push(tool);
                        tool_button(app, ui, tool);
                    }
                });
            }
        });

}

fn tool_button(app: &mut BrushworksApp, ui: &mut egui::Ui, tool: Tool) {
    let skin = app.skin;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(BUTTON), Sense::click());
    let selected = app.tool == tool;
    let enabled = tool.available();
    let hovered = response.hovered() && enabled;
    let painter = ui.painter();

    if selected {
        painter.rect_filled(rect, CornerRadius::same(4), skin.accent);
    } else if hovered {
        painter.rect_filled(rect, CornerRadius::same(4), skin.button_hover);
        painter.rect_stroke(
            rect,
            CornerRadius::same(4),
            egui::Stroke::new(1.0, skin.stroke_strong),
            egui::StrokeKind::Inside,
        );
    }

    let fg = if selected {
        Color32::WHITE
    } else if enabled {
        skin.text
    } else {
        skin.text_dim.gamma_multiply(0.7)
    };
    icons::draw_tool_icon(
        painter,
        rect,
        tool,
        fg,
        if selected { Color32::WHITE } else { skin.accent },
    );

    let hint = match tool.shortcut() {
        Some(key) if enabled => format!("{} — {}\n{key}", tool.label(), tool.hint()),
        Some(_) => format!("{} — {}\nnot in this beta", tool.label(), tool.hint()),
        None => format!("{} — {}", tool.label(), tool.hint()),
    };
    if response.clicked() {
        if enabled {
            app.set_tool(tool);
        } else {
            app.status = format!("{} arrives in v0.2", tool.label());
        }
    }
    response.on_hover_text(hint);
}
