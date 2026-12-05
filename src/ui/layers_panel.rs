//! Layers panel: stack list with thumbnails, blend mode and opacity.

use eframe::egui::{self, Color32, CornerRadius, FontId, RichText, Sense, Vec2};

use crate::app::{BrushworksApp, Cmd};
use crate::document::BlendMode;

pub fn show(app: &mut BrushworksApp, ui: &mut egui::Ui) {
    let skin = app.skin;
    app.ensure_thumbs(ui.ctx());
    let ctx = ui.ctx().clone();

    // Header bar with the panel title and layer actions.
    egui::Frame::NONE
        .fill(skin.header)
        .inner_margin(egui::Margin::symmetric(8, 5))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Layers").strong().size(12.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let buttons: [(&str, Cmd, &str); 6] = [
                        ("↓", Cmd::MoveLayerDown, "Move layer down"),
                        ("↑", Cmd::MoveLayerUp, "Move layer up"),
                        ("⌫", Cmd::DeleteLayer, "Delete layer"),
                        ("⤓", Cmd::MergeDown, "Merge layer down"),
                        ("⧉", Cmd::DuplicateLayer, "Duplicate layer"),
                        ("＋", Cmd::AddLayer, "Add new layer"),
                    ];
                    let mut action = None;
                    for (label, cmd, hint) in buttons {
                        if ui
                            .add(
                                egui::Button::new(RichText::new(label).size(12.0))
                                    .min_size(Vec2::new(21.0, 20.0)),
                            )
                            .on_hover_text(hint)
                            .clicked()
                        {
                            action = Some(cmd);
                        }
                    }
                    if let Some(cmd) = action {
                        app.cmd(&ctx, cmd);
                    }
                });
            });
        });

    ui.add_space(4.0);

    let list_height = (ui.available_height() - 104.0).max(80.0);
    egui::ScrollArea::vertical()
        .max_height(list_height)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let count = app.doc.stack.layers.len();
            for index in (0..count).rev() {
                layer_row(app, ui, index);
            }
        });

    ui.add_space(6.0);
    ui.separator();

    // Active layer properties.
    let active = app.doc.stack.active.min(app.doc.stack.layers.len() - 1);
    let mut opacity = app.doc.stack.layers[active].opacity;
    let mut blend = app.doc.stack.layers[active].blend;
    let mut visible = app.doc.stack.layers[active].visible;

    ui.horizontal(|ui| {
        ui.label(RichText::new("Blend").size(11.5).color(skin.text_dim));
        egui::ComboBox::from_id_salt("layer_blend")
            .width(152.0)
            .selected_text(blend.label())
            .show_ui(ui, |ui| {
                for mode in BlendMode::ALL {
                    ui.selectable_value(&mut blend, mode, mode.label());
                }
            });
    });
    ui.horizontal(|ui| {
        ui.label(RichText::new("Opacity").size(11.5).color(skin.text_dim));
        ui.add(egui::Slider::new(&mut opacity, 0u8..=255).show_value(false));
        ui.label(
            RichText::new(format!("{}%", (opacity as f32 / 2.55).round() as i32))
                .size(11.0)
                .color(skin.text_dim),
        );
    });
    ui.horizontal(|ui| {
        ui.checkbox(&mut visible, "Visible");
        if ui.button("Properties…").clicked() {
            app.open_layer_properties();
        }
    });

    let changed = {
        let layer = &mut app.doc.stack.layers[active];
        let mut changed = false;
        if opacity != layer.opacity {
            layer.opacity = opacity;
            changed = true;
        }
        if blend != layer.blend {
            layer.blend = blend;
            changed = true;
        }
        if visible != layer.visible {
            layer.visible = visible;
            changed = true;
        }
        changed
    };
    if changed {
        app.touch();
    }
}

fn layer_row(app: &mut BrushworksApp, ui: &mut egui::Ui, index: usize) {
    let skin = app.skin;
    let selected = index == app.doc.stack.active;
    let row_height = 42.0;
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, row_height), Sense::click());

    let bg = if selected {
        skin.selection.gamma_multiply(0.45)
    } else if response.hovered() {
        skin.button_hover
    } else {
        Color32::TRANSPARENT
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(5), bg);
    if selected {
        painter.rect_stroke(
            rect,
            CornerRadius::same(5),
            egui::Stroke::new(1.0, skin.accent.gamma_multiply(0.8)),
            egui::StrokeKind::Inside,
        );
    } else {
        painter.line_segment(
            [
                egui::Pos2::new(rect.left() + 2.0, rect.bottom()),
                egui::Pos2::new(rect.right() - 2.0, rect.bottom()),
            ],
            egui::Stroke::new(1.0, skin.stroke),
        );
    }

    // Visibility toggle.
    let eye = egui::Rect::from_min_size(
        rect.min + Vec2::new(6.0, row_height * 0.5 - 8.0),
        Vec2::splat(16.0),
    );
    let eye_response = ui.interact(eye, ui.id().with(("eye", index)), Sense::click());
    let visible = app.doc.stack.layers[index].visible;
    let eye_color = if visible { skin.text } else { skin.text_dim };
    painter.circle_stroke(eye.center(), 6.0, egui::Stroke::new(1.2, eye_color));
    if visible {
        painter.circle_filled(eye.center(), 3.0, eye_color);
    }
    if eye_response.clicked() {
        app.doc.stack.layers[index].visible = !visible;
        app.touch();
    }

    // Thumbnail.
    let thumb_rect = egui::Rect::from_min_size(
        rect.min + Vec2::new(28.0, 5.0),
        Vec2::new(38.0, row_height - 10.0),
    );
    painter.rect_filled(thumb_rect, CornerRadius::same(3), skin.field);
    if let Some(texture) = app.thumbs.get(index) {
        let size = texture.size_vec2();
        let scale = (thumb_rect.width() / size.x)
            .min(thumb_rect.height() / size.y)
            .min(1.0);
        let draw_rect = egui::Rect::from_center_size(thumb_rect.center(), size * scale);
        painter.image(
            texture.id(),
            draw_rect,
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    painter.rect_stroke(
        thumb_rect,
        CornerRadius::same(3),
        egui::Stroke::new(1.0, skin.stroke),
        egui::StrokeKind::Inside,
    );

    // Name and details.
    let layer = &app.doc.stack.layers[index];
    painter.text(
        rect.min + Vec2::new(74.0, 7.0),
        egui::Align2::LEFT_TOP,
        &layer.name,
        FontId::proportional(12.0),
        if layer.visible { skin.text } else { skin.text_dim },
    );
    painter.text(
        rect.min + Vec2::new(74.0, 24.0),
        egui::Align2::LEFT_TOP,
        format!(
            "{} · {}%",
            layer.blend.label(),
            (layer.opacity as f32 / 2.55).round() as i32
        ),
        FontId::proportional(10.0),
        skin.text_dim,
    );

    if response.double_clicked() {
        app.doc.stack.active = index;
        app.open_layer_properties();
    } else if response.clicked() {
        app.doc.stack.active = index;
    }
}
