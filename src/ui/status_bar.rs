//! Status bar: hint on the left, measurements and the build number on the right.

use eframe::egui::{self, Align, Color32, FontId, Layout};
use crate::app::BrushworksApp;

pub fn show(app: &mut BrushworksApp, ui: &mut egui::Ui) {
    let skin = app.skin;
    let mut right = format!(
        "{} × {} px   ·   {} dpi",
        app.doc.stack.width, app.doc.stack.height, app.doc.dpi
    );
    if let Some(p) = app.pointer {
        right.push_str(&format!(
            "   ·   ({}, {})",
            p.x.floor() as i32,
            p.y.floor() as i32
        ));
    }
    if let Some((_, _, w, h)) = app.selection.bounds() {
        right.push_str(&format!("   ·   sel {w} × {h}"));
    }
    right.push_str(&format!(
        "   ·   {}%   ·   build {}",
        (app.view.zoom * 100.0).round() as i32,
        crate::version::build_number()
    ));

    ui.horizontal(|ui| {
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(&app.status)
                .size(11.0)
                .color(skin.text_dim),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(right)
                    .font(FontId::proportional(11.0))
                    .color(skin.text_dim),
            );
        });
    });
    let _ = Color32::WHITE;
}
