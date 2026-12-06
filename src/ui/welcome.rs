//! The start screen: logo, name and the ways into a document, shown on launch.

use eframe::egui::{self, Align2, Color32, RichText, Vec2};

use crate::app::{BrushworksApp, Cmd};
use crate::ui::dialogs;
use crate::version;

pub fn show(app: &mut BrushworksApp, ctx: &egui::Context) {
    if !app.welcome {
        return;
    }
    dialogs::ensure_logo(app, ctx);
    let skin = app.skin;

    egui::Window::new("Brushworks")
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .fade_in(false)
        .anchor(Align2::CENTER_CENTER, Vec2::new(0.0, -28.0))
        .show(ctx, |ui| {
            ui.set_width(396.0);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if let Some(logo) = &app.logo {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(92.0), egui::Sense::hover());
                    ui.painter().image(
                        logo.id(),
                        rect,
                        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.add_space(8.0);
                    ui.label(RichText::new("Brushworks").size(28.0).strong());
                    ui.label(
                        RichText::new(version::short_line())
                            .size(11.0)
                            .color(skin.text_dim),
                    );
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new("A Paint.NET-style layered editor for macOS")
                            .size(11.0)
                            .color(skin.text_dim),
                    );
                });
            });

            ui.add_space(14.0);
            ui.separator();
            ui.add_space(8.0);

            for (label, cmd) in [
                ("New Project…", Cmd::New),
                ("Open Project…", Cmd::Open),
                ("Settings…", Cmd::Settings),
            ] {
                if ui
                    .add_sized(
                        [ui.available_width(), 30.0],
                        egui::Button::new(RichText::new(label).size(13.0)),
                    )
                    .clicked()
                {
                    app.welcome = false;
                    app.cmd(ctx, cmd);
                }
                ui.add_space(5.0);
            }

            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "Build {} · press ⌘, for settings",
                        version::build_number()
                    ))
                    .size(10.5)
                    .color(skin.text_dim),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Close").clicked() {
                        app.welcome = false;
                    }
                });
            });
        });

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.welcome = false;
    }
}
