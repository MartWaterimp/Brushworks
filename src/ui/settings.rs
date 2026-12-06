//! Settings, in a window of its own. eframe opens a real second macOS window for
//! it, with the standard title bar, so it can be moved, resized and closed like
//! any other window.

use eframe::egui::{self, RichText, Vec2};

use crate::app::BrushworksApp;
use crate::keymap::Action;

/// Stable id of the Settings window, so reopening it reuses the same one.
fn viewport_id() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("brushworks_settings")
}

pub fn show(app: &mut BrushworksApp, ctx: &egui::Context) {
    if !app.settings_open {
        return;
    }

    let builder = egui::ViewportBuilder::default()
        .with_title("Settings")
        .with_inner_size([560.0, 660.0])
        .with_min_inner_size([440.0, 360.0])
        .with_resizable(true);

    ctx.show_viewport_immediate(viewport_id(), builder, |vctx, _class| {
        // Closing the window, or pressing Esc outside a recording, dismisses it.
        let escape = vctx.input(|i| i.key_pressed(egui::Key::Escape));
        if vctx.input(|i| i.viewport().close_requested())
            || (escape && app.recording.is_none())
        {
            app.settings_open = false;
            app.recording = None;
            return;
        }

        // Keys pressed here are recorded here: this window has its own input.
        app.pump_binding_capture(vctx);

        let frame = egui::Frame::NONE
            .fill(app.skin.window_bg)
            .inner_margin(egui::Margin::symmetric(16, 12));
        egui::CentralPanel::default().frame(frame).show(vctx, |ui| {
            body(app, ui);
        });
    });
}

fn body(app: &mut BrushworksApp, ui: &mut egui::Ui) {
    let skin = app.skin;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.label(
                RichText::new("KEYBOARD SHORTCUTS")
                    .size(10.0)
                    .strong()
                    .color(skin.text_dim),
            );
            ui.add_space(8.0);

            egui::Grid::new("keymap_grid")
                .num_columns(3)
                .spacing([10.0, 5.0])
                .show(ui, |ui| {
                    for action in Action::ALL {
                        ui.add_sized(
                            [190.0, 18.0],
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
                            .min_size(Vec2::new(120.0, 20.0));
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

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(4.0);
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
            ui.add_space(4.0);
            ui.label(
                RichText::new("Shortcuts are saved to keymap.conf in Application Support.")
                    .size(10.0)
                    .color(skin.text_dim),
            );
        });
}

