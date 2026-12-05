//! Status bar: Paint.NET's segments — hint, pointer position, selection, image
//! size, zoom control — plus the build number used for bug reports.

use eframe::egui::{self, Align, Layout, RichText};
use crate::app::BrushworksApp;

pub fn show(app: &mut BrushworksApp, ui: &mut egui::Ui) {
    let skin = app.skin;
    let dim = skin.text_dim;
    let separator = |ui: &mut egui::Ui| {
        ui.add_space(7.0);
        let height = ui.available_height() * 0.55;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(1.0, height), egui::Sense::hover());
        ui.painter().rect_filled(
            rect,
            0.0,
            skin.text_dim.gamma_multiply(0.5),
        );
        ui.add_space(7.0);
    };

    ui.horizontal_centered(|ui| {
        ui.add_space(9.0);
        ui.label(RichText::new(&app.status).size(11.0).color(dim));

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(9.0);
            ui.label(
                RichText::new(format!("build {}", crate::version::build_number()))
                    .size(10.5)
                    .color(dim.gamma_multiply(0.9)),
            );

            separator(ui);

            // Zoom slider and percentage, as at the right of Paint.NET's status bar.
            let mut percent = (app.view.zoom * 100.0).round().clamp(1.0, 3200.0);
            let before = percent;
            ui.add(
                egui::Slider::new(&mut percent, 5.0..=800.0)
                    .show_value(false)
                    .trailing_fill(false),
            );
            if (percent - before).abs() > 0.01 {
                app.view.zoom = percent / 100.0;
                app.view.fit = false;
            }
            ui.add_sized(
                [38.0, 16.0],
                egui::Label::new(RichText::new(format!("{percent:.0}%")).size(11.0).color(dim)),
            );

            separator(ui);
            ui.label(
                RichText::new(format!(
                    "{} × {} px · {} dpi",
                    app.doc.stack.width, app.doc.stack.height, app.doc.dpi
                ))
                .size(11.0)
                .color(dim),
            );

            if let Some((_, _, w, h)) = app.selection.bounds() {
                separator(ui);
                ui.label(
                    RichText::new(format!("Selection: {w} × {h}"))
                        .size(11.0)
                        .color(dim),
                );
            }

            separator(ui);
            let position = match app.pointer {
                Some(p) => format!("Position: {}, {}", p.x.floor() as i32, p.y.floor() as i32),
                None => "Position: –, –".to_string(),
            };
            ui.add_sized(
                [108.0, 16.0],
                egui::Label::new(RichText::new(position).size(11.0).color(dim)),
            );
        });
    });
}
