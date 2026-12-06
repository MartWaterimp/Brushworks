//! Layers panel: Paint.NET's caption, action strip, stack list, then blend and
//! opacity controls pinned to the bottom.

use eframe::egui::{self, Color32, CornerRadius, FontId, RichText, Sense, Shape, Stroke, Vec2};

use crate::app::{BrushworksApp, Cmd, DockPanel};
use crate::document::BlendMode;
use crate::ui::icons;

pub fn show(app: &mut BrushworksApp, ui: &mut egui::Ui) {
    let skin = app.skin;
    app.ensure_thumbs(ui.ctx());
    let ctx = ui.ctx().clone();

    crate::ui::dock::title(app, ui, DockPanel::Layers, false);

    egui::Frame::NONE
        .inner_margin(egui::Margin {
            left: 6,
            right: 6,
            top: 4,
            bottom: 6,
        })
        .show(ui, |ui| {
            // Action strip, as above Paint.NET's layer list.
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let actions: [(icons::LayerAction, Cmd, &str); 7] = [
                    (icons::LayerAction::Add, Cmd::AddLayer, "Add new layer"),
                    (icons::LayerAction::Duplicate, Cmd::DuplicateLayer, "Duplicate layer"),
                    (icons::LayerAction::Delete, Cmd::DeleteLayer, "Delete layer"),
                    (icons::LayerAction::MergeDown, Cmd::MergeDown, "Merge layer down"),
                    (icons::LayerAction::Up, Cmd::MoveLayerUp, "Move layer up"),
                    (icons::LayerAction::Down, Cmd::MoveLayerDown, "Move layer down"),
                    (
                        icons::LayerAction::Properties,
                        Cmd::LayerProperties,
                        "Layer properties",
                    ),
                ];
                let mut chosen = None;
                for (kind, cmd, hint) in actions {
                    let (rect, response) =
                        ui.allocate_exact_size(Vec2::new(23.0, 21.0), Sense::click());
                    if response.hovered() {
                        ui.painter().rect_filled(rect, CornerRadius::same(3), skin.button_hover);
                    }
                    icons::draw_layer_action(
                        ui.painter(),
                        rect,
                        kind,
                        if response.hovered() { skin.text } else { skin.text_dim },
                    );
                    if response.clicked() {
                        chosen = Some(cmd);
                    }
                    response.on_hover_text(hint);
                }
                if let Some(cmd) = chosen {
                    app.cmd(&ctx, cmd);
                }
            });

            ui.add_space(1.0);

            let list_height = (ui.available_height() - 84.0).max(60.0);
            egui::ScrollArea::vertical()
                .max_height(list_height)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let count = app.doc.stack.layers.len();
                    for index in (0..count).rev() {
                        layer_row(app, ui, index);
                    }
                });

            ui.add_space(4.0);
            ui.separator();

            let active = app.doc.stack.active.min(app.doc.stack.layers.len() - 1);
            let mut opacity = app.doc.stack.layers[active].opacity;
            let mut blend = app.doc.stack.layers[active].blend;

            egui::Grid::new("layer_props")
                .num_columns(2)
                .spacing(Vec2::new(6.0, 4.0))
                .show(ui, |ui| {
                    ui.label(RichText::new("Blend").size(11.0).color(skin.text_dim));
                    egui::ComboBox::from_id_salt("layer_blend")
                        .width(ui.available_width() - 2.0)
                        .selected_text(blend.label())
                        .show_ui(ui, |ui| {
                            for mode in BlendMode::ALL {
                                ui.selectable_value(&mut blend, mode, mode.label());
                            }
                        });
                    ui.end_row();

                    ui.label(RichText::new("Opacity").size(11.0).color(skin.text_dim));
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::Slider::new(&mut opacity, 0u8..=255)
                                .show_value(false)
                                .trailing_fill(true),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{}%",
                                (opacity as f32 / 2.55).round() as i32
                            ))
                            .size(10.5)
                            .color(skin.text_dim),
                        );
                    });
                    ui.end_row();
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
                changed
            };
            if changed {
                app.touch();
            }
        });
}

fn layer_row(app: &mut BrushworksApp, ui: &mut egui::Ui, index: usize) {
    let skin = app.skin;
    let selected = index == app.doc.stack.active;
    let row_height = 44.0;
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, row_height), Sense::click());

    let painter = ui.painter();
    if selected {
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
    painter.hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0, skin.stroke),
    );

    // Visibility checkbox.
    let visible = app.doc.stack.layers[index].visible;
    let box_rect = egui::Rect::from_min_size(
        rect.min + Vec2::new(9.0, row_height * 0.5 - 6.5),
        Vec2::splat(13.0),
    );
    let box_response = ui.interact(box_rect, ui.id().with(("vis", index)), Sense::click());
    painter.rect_filled(box_rect, CornerRadius::same(2), skin.field);
    painter.rect_stroke(
        box_rect,
        CornerRadius::same(2),
        Stroke::new(1.0, skin.stroke_strong),
        egui::StrokeKind::Inside,
    );
    if visible {
        let b = box_rect.shrink(2.5);
        painter.add(Shape::line(
            vec![
                egui::pos2(b.left() + b.width() * 0.08, b.center().y),
                egui::pos2(b.left() + b.width() * 0.38, b.bottom()),
                egui::pos2(b.right(), b.top() + b.height() * 0.1),
            ],
            Stroke::new(1.8, skin.accent),
        ));
    }

    // Thumbnail.
    let thumb_rect = egui::Rect::from_min_size(
        rect.min + Vec2::new(30.0, 6.0),
        Vec2::new(40.0, row_height - 12.0),
    );
    painter.rect_filled(thumb_rect, CornerRadius::ZERO, skin.field);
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
        CornerRadius::ZERO,
        Stroke::new(1.0, skin.stroke_strong),
        egui::StrokeKind::Inside,
    );

    // Name, with the blend mode beneath it when it is not the default.
    let layer = &app.doc.stack.layers[index];
    let name_color = if visible { skin.text } else { skin.text_dim };
    painter.text(
        rect.min + Vec2::new(77.0, 8.0),
        egui::Align2::LEFT_TOP,
        &layer.name,
        FontId::proportional(12.0),
        name_color,
    );
    let detail = if layer.blend == BlendMode::Normal {
        format!("{}%", (layer.opacity as f32 / 2.55).round() as i32)
    } else {
        format!(
            "{} · {}%",
            layer.blend.label(),
            (layer.opacity as f32 / 2.55).round() as i32
        )
    };
    painter.text(
        rect.min + Vec2::new(77.0, 25.0),
        egui::Align2::LEFT_TOP,
        detail,
        FontId::proportional(10.0),
        skin.text_dim,
    );

    if box_response.clicked() {
        app.doc.stack.layers[index].visible = !visible;
        app.touch();
    }
    if response.double_clicked() {
        app.doc.stack.active = index;
        app.open_layer_properties();
    } else if response.clicked() {
        app.doc.stack.active = index;
    }
}
