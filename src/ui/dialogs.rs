//! Dialog windows: new image, resize, canvas size, layer properties,
//! brightness/contrast, colour picker, about and messages.

use eframe::egui::{self, Align2, Color32, RichText, Vec2};

use crate::app::{
    BrushworksApp, BrightnessState, CanvasState, ColorPickerState, ColorTarget, Dialog,
    LayerPropsState, NewImageState, PendingAction, ResizeState,
};
use crate::document::{BlendMode, MAX_PIXELS};
use crate::ops::{self, Anchor};
use crate::paint;

pub fn show(app: &mut BrushworksApp, ctx: &egui::Context) {
    let mut dialog = std::mem::replace(&mut app.dialog, Dialog::None);
    let keep = match &mut dialog {
        Dialog::None => false,
        Dialog::New(state) => new_image(app, ctx, state),
        Dialog::Resize(state) => resize_image(app, ctx, state),
        Dialog::Canvas(state) => canvas_size(app, ctx, state),
        Dialog::LayerProperties(state) => layer_properties(app, ctx, state),
        Dialog::Brightness(state) => brightness(app, ctx, state),
        Dialog::Color(state) => color_picker(app, ctx, state),
        Dialog::About => about(app, ctx),
        Dialog::Message { title, text } => message(ctx, title, text),
        Dialog::Confirm { title, text, action } => confirm(app, ctx, title, text, *action),
    };
    if keep {
        app.dialog = dialog;
    }
}

fn window(title: &str) -> egui::Window<'static> {
    egui::Window::new(title.to_string())
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
}

fn new_image(app: &mut BrushworksApp, ctx: &egui::Context, state: &mut NewImageState) -> bool {
    let mut keep = true;
    let mut create = false;
    window("New Image").show(ctx, |ui| {
        ui.set_width(300.0);
        egui::Grid::new("new_image_grid")
            .num_columns(2)
            .spacing([12.0, 8.0])
            .show(ui, |ui| {
                ui.label("Width");
                ui.add(egui::DragValue::new(&mut state.width).range(1..=65535).suffix(" px"));
                ui.end_row();
                ui.label("Height");
                ui.add(egui::DragValue::new(&mut state.height).range(1..=65535).suffix(" px"));
                ui.end_row();
                ui.label("Resolution");
                ui.add(egui::DragValue::new(&mut state.dpi).range(10..=1200).suffix(" dpi"));
                ui.end_row();
            });
        ui.add_space(4.0);
        ui.checkbox(&mut state.white, "White background (otherwise transparent)");
        if state.width as u64 * state.height as u64 > MAX_PIXELS {
            ui.label(
                RichText::new("That canvas is too large for this beta.")
                    .size(11.0)
                    .color(Color32::from_rgb(220, 60, 60)),
            );
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("Create").clicked() {
                create = true;
            }
            if ui.button("Cancel").clicked() {
                keep = false;
            }
        });
    });
    if create {
        let w = state.width.clamp(1, 65535);
        let h = state.height.clamp(1, 65535);
        if w as u64 * h as u64 <= MAX_PIXELS {
            app.new_document(w, h, state.white);
            app.doc.dpi = state.dpi as f32;
            return false;
        }
    }
    keep
}

fn resize_image(app: &mut BrushworksApp, ctx: &egui::Context, state: &mut ResizeState) -> bool {
    let mut keep = true;
    let mut apply = false;
    let (cur_w, cur_h) = (app.doc.stack.width, app.doc.stack.height);
    window("Resize Image").show(ctx, |ui| {
        ui.set_width(300.0);
        egui::Grid::new("resize_grid")
            .num_columns(2)
            .spacing([12.0, 8.0])
            .show(ui, |ui| {
                ui.label("Width");
                let resp = ui.add(
                    egui::DragValue::new(&mut state.width)
                        .range(1..=65535)
                        .suffix(" px"),
                );
                ui.end_row();
                ui.label("Height");
                let resp2 = ui.add(
                    egui::DragValue::new(&mut state.height)
                        .range(1..=65535)
                        .suffix(" px"),
                );
                ui.end_row();
                if state.keep_aspect {
                    if resp.changed() {
                        state.height = ((state.width as f32 / state.aspect).round() as u32).max(1);
                    } else if resp2.changed() {
                        state.width = ((state.height as f32 * state.aspect).round() as u32).max(1);
                    }
                }
            });
        ui.add_space(4.0);
        ui.checkbox(&mut state.keep_aspect, "Maintain aspect ratio");
        ui.label(
            RichText::new(format!("Currently {cur_w} × {cur_h} px"))
                .size(11.0)
                .color(app.skin.text_dim),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("Resize").clicked() {
                apply = true;
            }
            if ui.button("Cancel").clicked() {
                keep = false;
            }
        });
    });
    if apply {
        app.push_history("Resize Image");
        let resized = ops::resize(&app.doc.stack, state.width, state.height);
        let (w, h) = (resized.width, resized.height);
        app.doc.stack = resized;
        app.selection.reset(w, h);
        app.view.fit = true;
        app.touch();
        app.status = format!("Resized to {w} × {h}");
        return false;
    }
    keep
}

fn canvas_size(app: &mut BrushworksApp, ctx: &egui::Context, state: &mut CanvasState) -> bool {
    let mut keep = true;
    let mut apply = false;
    window("Canvas Size").show(ctx, |ui| {
        ui.set_width(300.0);
        egui::Grid::new("canvas_grid")
            .num_columns(2)
            .spacing([12.0, 8.0])
            .show(ui, |ui| {
                ui.label("Width");
                ui.add(egui::DragValue::new(&mut state.width).range(1..=65535).suffix(" px"));
                ui.end_row();
                ui.label("Height");
                ui.add(egui::DragValue::new(&mut state.height).range(1..=65535).suffix(" px"));
                ui.end_row();
                ui.label("Anchor");
                egui::ComboBox::from_id_salt("canvas_anchor")
                    .width(150.0)
                    .selected_text(state.anchor.label())
                    .show_ui(ui, |ui| {
                        for anchor in Anchor::ALL {
                            ui.selectable_value(&mut state.anchor, anchor, anchor.label());
                        }
                    });
                ui.end_row();
            });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("Apply").clicked() {
                apply = true;
            }
            if ui.button("Cancel").clicked() {
                keep = false;
            }
        });
    });
    if apply {
        app.push_history("Canvas Size");
        let resized = ops::resize_canvas(&app.doc.stack, state.width, state.height, state.anchor);
        let (w, h) = (resized.width, resized.height);
        app.doc.stack = resized;
        app.selection.reset(w, h);
        app.view.fit = true;
        app.touch();
        app.status = format!("Canvas is now {w} × {h}");
        return false;
    }
    keep
}

fn layer_properties(app: &mut BrushworksApp, ctx: &egui::Context, state: &mut LayerPropsState) -> bool {
    let mut keep = true;
    let mut apply = false;
    window("Layer Properties").show(ctx, |ui| {
        ui.set_width(310.0);
        ui.horizontal(|ui| {
            ui.label("Name");
            ui.add(egui::TextEdit::singleline(&mut state.name).desired_width(200.0));
        });
        ui.horizontal(|ui| {
            ui.label("Opacity");
            ui.add(egui::Slider::new(&mut state.opacity, 0u8..=255).show_value(false));
            ui.label(format!("{}%", (state.opacity as f32 / 2.55).round() as i32));
        });
        ui.horizontal(|ui| {
            ui.label("Blend");
            egui::ComboBox::from_id_salt("props_blend")
                .width(150.0)
                .selected_text(state.blend.label())
                .show_ui(ui, |ui| {
                    for mode in BlendMode::ALL {
                        ui.selectable_value(&mut state.blend, mode, mode.label());
                    }
                });
        });
        ui.checkbox(&mut state.visible, "Visible");
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("OK").clicked() {
                apply = true;
            }
            if ui.button("Cancel").clicked() {
                keep = false;
            }
        });
    });
    if apply {
        app.push_history("Layer Properties");
        if let Some(layer) = app.doc.stack.layers.get_mut(state.index) {
            layer.name = if state.name.trim().is_empty() {
                "Layer".to_string()
            } else {
                state.name.clone()
            };
            layer.opacity = state.opacity;
            layer.blend = state.blend;
            layer.visible = state.visible;
        }
        app.touch();
        return false;
    }
    keep
}

fn brightness(app: &mut BrushworksApp, ctx: &egui::Context, state: &mut BrightnessState) -> bool {
    let mut keep = true;
    let mut apply = false;
    window("Brightness / Contrast").show(ctx, |ui| {
        ui.set_width(320.0);
        ui.add(egui::Slider::new(&mut state.brightness, -100.0..=100.0).text("Brightness"));
        ui.add(egui::Slider::new(&mut state.contrast, -100.0..=100.0).text("Contrast"));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("OK").clicked() {
                apply = true;
            }
            if ui.button("Cancel").clicked() {
                keep = false;
            }
        });
    });
    if apply {
        let b = state.brightness;
        let c = state.contrast;
        app.apply_pixels("Brightness / Contrast", |pixels, _, _, mask| {
            paint::brightness_contrast(pixels, mask, b, c)
        });
        app.status = format!("Brightness {b:.0}, contrast {c:.0}");
        return false;
    }
    keep
}

fn color_picker(app: &mut BrushworksApp, ctx: &egui::Context, state: &mut ColorPickerState) -> bool {
    let mut keep = true;
    let title = match state.target {
        ColorTarget::Primary => "Primary Colour",
        ColorTarget::Secondary => "Secondary Colour",
    };
    window(title).show(ctx, |ui| {
        ui.set_width(330.0);
        let (r, g, b) = crate::app::hsv_to_rgb(state.h, state.s, state.v);
        let color = Color32::from_rgba_unmultiplied(r, g, b, state.alpha);

        ui.horizontal(|ui| {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(64.0, 64.0), egui::Sense::hover());
            ui.painter().rect_filled(rect, 5, color);
            ui.painter().rect_stroke(
                rect,
                5,
                egui::Stroke::new(1.0, app.skin.stroke_strong),
                egui::StrokeKind::Inside,
            );
            let _ = resp;
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(format!("#{r:02X}{g:02X}{b:02X}"))
                        .monospace()
                        .size(13.0),
                );
                ui.label(
                    RichText::new(format!("R {r}   G {g}   B {b}   A {}", state.alpha))
                        .size(11.0)
                        .color(app.skin.text_dim),
                );
            });
        });

        ui.add(
            egui::Slider::new(&mut state.h, 0.0..=359.0)
                .text("Hue")
                .fixed_decimals(0),
        );
        ui.add(
            egui::Slider::new(&mut state.s, 0.0..=1.0)
                .text("Saturation")
                .fixed_decimals(2),
        );
        ui.add(
            egui::Slider::new(&mut state.v, 0.0..=1.0)
                .text("Value")
                .fixed_decimals(2),
        );
        ui.add(egui::Slider::new(&mut state.alpha, 0u8..=255).text("Alpha"));

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button("Done").clicked() {
                keep = false;
            }
        });

        app.set_color(state.target, color);
    });
    keep
}

fn about(app: &mut BrushworksApp, ctx: &egui::Context) -> bool {
    ensure_logo(app, ctx);
    let mut keep = true;
    egui::Window::new("About Brushworks")
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.set_width(370.0);
            ui.horizontal(|ui| {
                if let Some(logo) = &app.logo {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(84.0), egui::Sense::hover());
                    ui.painter().image(
                        logo.id(),
                        rect,
                        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Brushworks")
                            .size(24.0)
                            .strong(),
                    );
                    ui.label(
                        RichText::new(format!(
                            "Version {} (build {})",
                            crate::version::DISPLAY_VERSION,
                            crate::version::build_number()
                        ))
                        .size(12.5),
                    );
                    ui.label(
                        RichText::new(format!(
                            "commit {} · {}",
                            crate::version::commit(),
                            crate::version::build_date()
                        ))
                        .size(10.5)
                        .color(app.skin.text_dim),
                    );
                });
            });
            ui.separator();
            ui.label(
                RichText::new(
                    "A Paint.NET-style layered image editor for macOS, written in Rust.",
                )
                .size(12.0),
            );
            ui.label(
                RichText::new(
                    "Projects save as .bwp. Opens Paint.NET .pdn (3.x–5.x) plus PNG, JPEG, GIF, BMP, TIFF and WebP.",
                )
                .size(11.0)
                .color(app.skin.text_dim),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new("Quote the build number above when reporting a bug.")
                    .size(11.0)
                    .color(app.skin.text_dim),
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("Report a Bug…").clicked() {
                    app.cmd(ctx, crate::app::Cmd::ReportBug);
                }
                if ui.button("Close").clicked() {
                    keep = false;
                }
            });
        });
    keep
}

pub fn ensure_logo(app: &mut BrushworksApp, ctx: &egui::Context) {
    if app.logo.is_some() {
        return;
    }
    let bytes = include_bytes!("../../assets/appicon.png");
    if let Ok(image) = image::load_from_memory(bytes) {
        let rgba = image.to_rgba8();
        let (w, h) = rgba.dimensions();
        let color_image =
            egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
        app.logo = Some(ctx.load_texture(
            "app_icon",
            color_image,
            egui::TextureOptions::LINEAR,
        ));
    }
}

fn message(ctx: &egui::Context, title: &str, text: &str) -> bool {
    let mut keep = true;
    window(title).show(ctx, |ui| {
        ui.set_max_width(420.0);
        ui.label(text);
        ui.add_space(8.0);
        if ui.button("OK").clicked() {
            keep = false;
        }
    });
    keep
}

fn confirm(
    app: &mut BrushworksApp,
    ctx: &egui::Context,
    title: &str,
    text: &str,
    action: PendingAction,
) -> bool {
    let keep = true;
    let mut choice: Option<u8> = None;
    window(title).show(ctx, |ui| {
        ui.set_max_width(380.0);
        ui.label(text);
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button("Save…").clicked() {
                choice = Some(0);
            }
            if ui.button("Don't Save").clicked() {
                choice = Some(1);
            }
            if ui.button("Cancel").clicked() {
                choice = Some(2);
            }
        });
    });
    match choice {
        Some(0) => {
            app.save(false);
            if !app.doc.dirty {
                app.run_pending(ctx, action);
            }
            false
        }
        Some(1) => {
            app.doc.dirty = false;
            app.run_pending(ctx, action);
            false
        }
        Some(2) => false,
        _ => keep,
    }
}
