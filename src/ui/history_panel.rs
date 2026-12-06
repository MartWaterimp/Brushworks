//! History panel, drawn to match Paint.NET's History window: a row per step with
//! its action icon, the current step as a highlighted bar, and Undo/Redo below.

use eframe::egui::{self, Align2, CornerRadius, FontId, Sense, Stroke, Vec2};

use crate::app::BrushworksApp;
use crate::theme;
use crate::ui::icons;

const ROW: f32 = 22.0;
const ICON: f32 = 16.0;

pub fn show(app: &mut BrushworksApp, ui: &mut egui::Ui) {
    let skin = app.skin;
    if theme::panel_title_closable(ui, skin, "History") {
        app.show_history = false;
    }

    let steps = app.history.steps();
    let position = app.history.position();
    let initial = if app.doc.path.is_some() {
        "Open"
    } else {
        "New Image"
    };

    // Leave room for the separator, the Undo/Redo strip and the window padding, so
    // the footer stays inside the window.
    let list_height = (ui.available_height() - 66.0).max(ROW * 2.0);
    egui::ScrollArea::vertical()
        .id_salt("history_steps")
        .max_height(list_height)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            row(app, ui, 0, initial, position == 0, false);
            for (index, label) in steps.iter().enumerate() {
                let state = index + 1;
                row(app, ui, state, label, state == position, state > position);
            }
        });

    footer(app, ui);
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
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, ROW), Sense::click());

    if current && !ui.is_rect_visible(rect) {
        ui.scroll_to_rect(rect, None);
    }

    {
        let painter = ui.painter();
        if current {
            painter.rect_filled(rect, CornerRadius::ZERO, skin.accent.gamma_multiply(0.20));
            painter.rect_stroke(
                rect,
                CornerRadius::ZERO,
                Stroke::new(1.0, skin.accent),
                egui::StrokeKind::Inside,
            );
        } else if response.hovered() {
            painter.rect_filled(rect, CornerRadius::ZERO, skin.button_hover);
        }

        let faded = undone;
        let icon_color = if faded {
            skin.text_dim.gamma_multiply(0.5)
        } else {
            skin.text
        };
        let icon_rect = egui::Rect::from_min_size(
            egui::Pos2::new(rect.left() + 3.0, rect.center().y - ICON * 0.5),
            Vec2::splat(ICON),
        );
        icons::draw_history_icon(painter, icon_rect, label, icon_color, skin.accent);

        let text_color = if faded {
            skin.text_dim.gamma_multiply(0.55)
        } else {
            skin.text
        };
        painter.text(
            egui::Pos2::new(rect.left() + 24.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(11.5),
            text_color,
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

fn footer(app: &mut BrushworksApp, ui: &mut egui::Ui) {
    let skin = app.skin;
    ui.separator();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        ui.add_space(3.0);
        let mut action = None;
        for (mirrored, enabled, hint) in [
            (false, app.history.can_undo(), "Undo"),
            (true, app.history.can_redo(), "Redo"),
        ] {
            let (rect, response) = ui.allocate_exact_size(Vec2::new(24.0, 20.0), Sense::click());
            if response.hovered() && enabled {
                ui.painter()
                    .rect_filled(rect, CornerRadius::same(3), skin.button_hover);
            }
            let color = if enabled {
                skin.text
            } else {
                skin.text_dim.gamma_multiply(0.4)
            };
            icons::draw_undo_arrow(ui.painter(), rect, color, mirrored);
            if response.clicked() && enabled {
                action = Some(mirrored);
            }
            response.on_hover_text(hint);
        }
        match action {
            Some(false) => app.undo(),
            Some(true) => app.redo(),
            None => {}
        }
    });
    ui.add_space(2.0);
}
