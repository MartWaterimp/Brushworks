//! Settings window. Currently the keyboard shortcuts, which are editable and
//! saved as soon as they change.

use eframe::egui::{self, Align2, RichText, Vec2};

use crate::app::BrushworksApp;
use crate::keymap::Action;

pub fn show(app: &mut BrushworksApp, ctx: &egui::Context) {
    if !app.settings_open {
        return;
    }
    let skin = app.skin;
    let mut open = true;

    egui::Window::new("Settings")
        .open(&mut open)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .fade_in(false)
        .show(ctx, |ui| {
            ui.set_width(440.0);
            ui.label(
                RichText::new("KEYBOARD SHORTCUTS")
                    .size(10.0)
                    .strong()
                    .color(skin.text_dim),
            );
            ui.add_space(6.0);

            egui::Grid::new("keymap_grid")
                .num_columns(3)
                .spacing([10.0, 5.0])
                .show(ui, |ui| {
                    for action in Action::ALL {
                        ui.add_sized(
                            [156.0, 18.0],
                            egui::Label::new(RichText::new(action.label()).size(11.5)),
                        );

                        let recording = app.recording == Some(action);
                        let text = if recording {
                            "Press keys…".to_string()
                        } else {
                            app.keymap
                                .get(action)
                                .map(|binding| binding.text())
                                .unwrap_or_else(|| "Unassigned".to_string())
                        };
                        let button = egui::Button::new(RichText::new(text).size(11.5).monospace())
                            .min_size(Vec2::new(116.0, 20.0));
                        if ui
                            .add(button)
                            .on_hover_text("Click, then press the new shortcut")
                            .clicked()
                        {
                            app.recording = if recording { None } else { Some(action) };
                        }

                        if ui
                            .add(egui::Button::new("×").min_size(Vec2::new(20.0, 20.0)))
                            .on_hover_text("Remove this shortcut")
                            .clicked()
                        {
                            app.keymap.set(action, None);
                            app.keymap.save();
                            app.rebuild_menu();
                            app.recording = None;
                        }
                        ui.end_row();
                    }
                });

            ui.add_space(10.0);
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Reset to Defaults").clicked() {
                    app.keymap.reset();
                    app.keymap.save();
                    app.rebuild_menu();
                    app.recording = None;
                }
                if app.recording.is_some() {
                    ui.label(
                        RichText::new("Press the new shortcut, or Esc to cancel")
                            .size(10.5)
                            .color(skin.text_dim),
                    );
                }
            });
        });

    if !open {
        app.settings_open = false;
        app.recording = None;
    }
}
