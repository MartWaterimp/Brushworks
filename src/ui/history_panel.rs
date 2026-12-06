//! History panel: Paint.NET's list of steps, where clicking a step rewinds or
//! re-applies edits.

use eframe::egui::{self, Align2, CornerRadius, FontId, Sense, Stroke, Vec2};

use crate::app::BrushworksApp;
use crate::theme;

pub fn show(app: &mut BrushworksApp, ui: &mut egui::Ui) {
    let skin = app.skin;
    theme::panel_title(ui, skin, "History");

    let steps = app.history.steps();
    let position = app.history.position();
    let initial = if app.doc.path.is_some() {
        "Open"
    } else {
        "New Image"
    };

    egui::Frame::NONE
        .inner_margin(egui::Margin {
            left: 0,
            right: 0,
            top: 2,
            bottom: 2,
        })
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("history_steps")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    row(app, ui, 0, initial, position == 0, false);
                    for (index, label) in steps.iter().enumerate() {
                        let state = index + 1;
                        row(app, ui, state, label, state == position, state > position);
                    }
                });
        });
}

fn row(
    app: &mut BrushworksApp,
    ui: &mut egui::Ui,
    state: usize,
    label: &str,
    current: bool,
    undone: bool,
) {
    let skin = app.skin;
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 21.0), Sense::click());

    {
        let painter = ui.painter();
        if current {
            painter.rect_filled(rect, CornerRadius::ZERO, skin.accent.gamma_multiply(0.30));
            painter.rect_stroke(
                rect,
                CornerRadius::ZERO,
                Stroke::new(1.0, skin.accent),
                egui::StrokeKind::Inside,
            );
        } else if response.hovered() {
            painter.rect_filled(rect, CornerRadius::ZERO, skin.button_hover);
        }

        let marker = egui::pos2(rect.left() + 12.0, rect.center().y);
        let muted = skin.text_dim.gamma_multiply(0.5);
        if current {
            painter.circle_filled(marker, 3.0, skin.accent);
        } else {
            painter.circle_stroke(
                marker,
                2.5,
                Stroke::new(1.0, if undone { muted } else { skin.text_dim }),
            );
        }

        let color = if current {
            skin.text
        } else if undone {
            skin.text_dim.gamma_multiply(0.6)
        } else {
            skin.text
        };
        painter.text(
            egui::pos2(rect.left() + 22.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(11.0),
            color,
        );
    }

    if response.clicked() {
        app.jump_history(state);
    }
    response.on_hover_text(if undone {
        "Click to re-apply up to this step"
    } else {
        "Click to return to this step"
    });
}
