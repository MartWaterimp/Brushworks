//! Dock windows: the caption strip that can be dragged to float a panel, and the
//! dispatch used to draw a panel either in its dock column or in its floating copy.

use eframe::egui::{self, Align2, CornerRadius, CursorIcon, FontId, Rect, Sense, Stroke, Vec2};

use crate::app::{BrushworksApp, DockPanel};

/// Paint a dock window's caption. Dragging it pulls the window out of the dock,
/// double-clicking puts it back.
pub fn title(app: &mut BrushworksApp, ui: &mut egui::Ui, panel: DockPanel, closable: bool) {
    let skin = app.skin;
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 23.0), Sense::click_and_drag());

    if response.drag_started() {
        // The strip's top-left is where the floating copy should appear, so the
        // window keeps sitting under the pointer as it is dragged away.
        app.float_panel(panel, rect.min);
    }
    if response.dragged() {
        let delta = ui.ctx().input(|i| i.pointer.delta());
        app.move_panel(panel, delta);
    }
    if response.double_clicked() {
        if app.is_floating(panel) {
            app.dock_panel(panel);
            app.status = format!("{} docked", panel.label());
        }
    }

    let lit = response.hovered() || response.dragged();
    let cursor = if response.dragged() {
        CursorIcon::Grabbing
    } else {
        CursorIcon::Grab
    };
    response.on_hover_cursor(cursor);

    let mut close = false;
    let close_rect = Rect::from_center_size(
        egui::Pos2::new(rect.right() - 13.0, rect.center().y),
        Vec2::new(18.0, 17.0),
    );
    let close_response = closable.then(|| {
        ui.interact(
            close_rect,
            ui.id().with(("dock_close", panel.index())),
            Sense::click(),
        )
    });

    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::ZERO, skin.header);
    if lit {
        painter.rect_filled(rect, CornerRadius::ZERO, skin.button_hover.gamma_multiply(0.45));
    }
    painter.text(
        egui::Pos2::new(rect.left() + 8.0, rect.center().y),
        Align2::LEFT_CENTER,
        panel.label(),
        FontId::proportional(11.5),
        skin.text,
    );

    if let Some(close_response) = &close_response {
        if close_response.hovered() {
            painter.rect_filled(close_rect, CornerRadius::same(3), skin.button_hover);
        }
        let color = if close_response.hovered() {
            skin.text
        } else {
            skin.text_dim
        };
        let c = close_rect.center();
        let arm = 3.5;
        for (a, b) in [
            (
                egui::Pos2::new(c.x - arm, c.y - arm),
                egui::Pos2::new(c.x + arm, c.y + arm),
            ),
            (
                egui::Pos2::new(c.x + arm, c.y - arm),
                egui::Pos2::new(c.x - arm, c.y + arm),
            ),
        ] {
            painter.line_segment([a, b], Stroke::new(1.3, color));
        }
        close = close_response.clicked();
    }

    painter.hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0, skin.stroke_strong),
    );

    if close {
        close_panel(app, panel);
    }
}

fn close_panel(app: &mut BrushworksApp, panel: DockPanel) {
    match panel {
        DockPanel::Tools => {}
        DockPanel::Colors => app.show_colors = false,
        DockPanel::Layers => app.show_layers = false,
        DockPanel::History => app.show_history = false,
    }
}

/// Draw a panel's contents, wherever it happens to live this frame.
pub fn content(app: &mut BrushworksApp, ui: &mut egui::Ui, panel: DockPanel) {
    match panel {
        DockPanel::Tools => crate::ui::tools_panel::show(app, ui),
        DockPanel::Colors => crate::ui::colors_panel::show(app, ui),
        DockPanel::Layers => crate::ui::layers_panel::show(app, ui),
        DockPanel::History => crate::ui::history_panel::show(app, ui),
    }
}
