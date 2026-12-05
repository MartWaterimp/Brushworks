//! The canvas: workspace, rulers, checkerboard, image, marching ants and the
//! pointer handling for every tool.

use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind,
    Vec2,
};

use crate::app::{BrushworksApp, ColorTarget, Drag, PaintMode};
use crate::paint;
use crate::tools::Tool;

const RULER: f32 = 18.0;

pub fn show(app: &mut BrushworksApp, ui: &mut egui::Ui) {
    let avail = ui.available_size();
    if avail.x < 4.0 || avail.y < 4.0 {
        return;
    }
    let (rect, response) = ui.allocate_exact_size(avail, Sense::click_and_drag());
    app.canvas_rect = rect;

    let skin = app.skin;
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0, skin.canvas_bg);

    let (w, h) = (app.doc.stack.width, app.doc.stack.height);
    if app.selection.width != w || app.selection.height != h {
        app.selection.reset(w, h);
    }

    let inset = if app.view.rulers { RULER } else { 0.0 };
    let work = Rect::from_min_max(Pos2::new(rect.left() + inset, rect.top() + inset), rect.max);
    if app.view.fit {
        // Leave a margin so the page reads as a sheet sitting on the workspace.
        app.view.fit_to(work.shrink(14.0), w, h);
    }

    let zoom = app.view.zoom;
    let origin = app.view.image_origin(work, w, h);
    let image_size = Vec2::new(w as f32, h as f32) * zoom;
    let img_rect = Rect::from_min_size(origin, image_size);

    ensure_checker(app, ui.ctx());
    let clipped = painter.with_clip_rect(work);
    // Drop shadow so the page reads as a sheet on the workspace.
    clipped.rect_filled(
        img_rect.translate(Vec2::new(0.0, 2.0)).expand(2.0),
        egui::CornerRadius::same(1),
        Color32::from_black_alpha(40),
    );
    if let Some(checker) = &app.checker {
        let tile = 16.0;
        let uv = Rect::from_min_max(
            Pos2::ZERO,
            Pos2::new(img_rect.width() / tile, img_rect.height() / tile),
        );
        clipped.image(checker.id(), img_rect, uv, Color32::WHITE);
    }

    app.ensure_texture(ui.ctx());
    if let Some(texture) = &app.texture {
        clipped.image(
            texture.id(),
            img_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }

    if app.view.grid && zoom >= 0.3 {
        let step = app.view.grid_size.max(1) as f32 * zoom;
        if step >= 6.0 {
            let stroke = Stroke::new(1.0, Color32::from_black_alpha(40));
            let mut x = origin.x;
            while x <= img_rect.right() {
                clipped.line_segment(
                    [Pos2::new(x, img_rect.top()), Pos2::new(x, img_rect.bottom())],
                    stroke,
                );
                x += step;
            }
            let mut y = origin.y;
            while y <= img_rect.bottom() {
                clipped.line_segment(
                    [Pos2::new(img_rect.left(), y), Pos2::new(img_rect.right(), y)],
                    stroke,
                );
                y += step;
            }
        }
    }

    clipped.rect_stroke(
        img_rect,
        egui::CornerRadius::same(0),
        Stroke::new(1.0, Color32::from_black_alpha(110)),
        StrokeKind::Middle,
    );

    let time = ui.input(|i| i.time) as f32;
    draw_selection(app, &clipped, origin, zoom, time);
    draw_overlay(app, &clipped, origin, zoom);

    if app.view.rulers {
        draw_rulers(app, &painter, rect, work, origin, zoom, w, h);
    }

    interact(app, ui, &response, work, origin, zoom, w, h);
}

fn ensure_checker(app: &mut BrushworksApp, ctx: &egui::Context) {
    if app.checker.is_some() {
        return;
    }
    let dark = app.skin.dark;
    let light = if dark {
        Color32::from_rgb(58, 58, 60)
    } else {
        Color32::WHITE
    };
    let mid = if dark {
        Color32::from_rgb(44, 44, 46)
    } else {
        Color32::from_rgb(204, 204, 206)
    };
    let mut pixels = vec![0u8; 16 * 16 * 4];
    for y in 0..16 {
        for x in 0..16 {
            let c = if (x / 8 + y / 8) % 2 == 0 { light } else { mid };
            let i = (y * 16 + x) * 4;
            pixels[i..i + 4].copy_from_slice(&c.to_array());
        }
    }
    let image = egui::ColorImage::from_rgba_unmultiplied([16, 16], &pixels);
    let mut options = egui::TextureOptions::NEAREST;
    options.wrap_mode = egui::TextureWrapMode::Repeat;
    app.checker = Some(ctx.load_texture("checker", image, options));
}

fn to_screen(origin: Pos2, zoom: f32, p: (f32, f32)) -> Pos2 {
    Pos2::new(origin.x + p.0 * zoom, origin.y + p.1 * zoom)
}

fn dashed_segment(p: &egui::Painter, a: Pos2, b: Pos2, color: Color32, dash: f32, offset: f32) {
    let len = (b - a).length();
    if len <= 0.01 {
        return;
    }
    let dir = (b - a) / len;
    let period = dash * 2.0;
    let mut t = -(offset.rem_euclid(period));
    while t < len {
        let s = t.max(0.0);
        let e = (t + dash).min(len);
        if e > s {
            p.line_segment([a + dir * s, a + dir * e], Stroke::new(1.0, color));
        }
        t += period;
    }
}

fn draw_selection(app: &BrushworksApp, painter: &egui::Painter, origin: Pos2, zoom: f32, time: f32) {
    if !app.selection.active || app.selection.outline.is_empty() {
        return;
    }
    let offset = time * 12.0;
    let dash = 4.0;
    for &(x0, y0, x1, y1) in &app.selection.outline {
        let a = to_screen(origin, zoom, (x0, y0));
        let b = to_screen(origin, zoom, (x1, y1));
        painter.line_segment([a, b], Stroke::new(1.0, Color32::from_black_alpha(200)));
        dashed_segment(painter, a, b, Color32::WHITE, dash, offset);
    }
}

fn draw_overlay(app: &BrushworksApp, painter: &egui::Painter, origin: Pos2, zoom: f32) {
    let accent = app.skin.accent;
    let black = Color32::from_black_alpha(190);
    let Some(drag) = &app.drag else { return };
    match drag {
        Drag::Shape { start, end } => {
            let a = to_screen(origin, zoom, (start.x, start.y));
            let b = to_screen(origin, zoom, (end.x, end.y));
            let color = app.primary.gamma_multiply(0.9);
            match app.tool {
                Tool::Line => {
                    painter.line_segment([a, b], Stroke::new(1.0, black));
                    dashed_segment(painter, a, b, Color32::WHITE, 4.0, 0.0);
                }
                Tool::Rectangle => {
                    let r = Rect::from_two_pos(a, b);
                    painter.rect_stroke(r, 0, Stroke::new(1.0, black), StrokeKind::Middle);
                    painter.rect_stroke(
                        r,
                        0,
                        Stroke::new(1.0, color),
                        StrokeKind::Middle,
                    );
                }
                Tool::Ellipse => {
                    let c = a + (b - a) * 0.5;
                    let rx = ((b.x - a.x) * 0.5).abs();
                    let ry = ((b.y - a.y) * 0.5).abs();
                    let mut prev = Pos2::new(c.x + rx, c.y);
                    for i in 1..=48 {
                        let ang = i as f32 / 48.0 * std::f32::consts::TAU;
                        let next = Pos2::new(c.x + rx * ang.cos(), c.y + ry * ang.sin());
                        painter.line_segment([prev, next], Stroke::new(1.0, black));
                        prev = next;
                    }
                }
                _ => {}
            }
        }
        Drag::SelectRect { start, end } => {
            let r = Rect::from_two_pos(
                to_screen(origin, zoom, (start.x, start.y)),
                to_screen(origin, zoom, (end.x, end.y)),
            );
            painter.rect_stroke(r, 0, Stroke::new(1.0, accent), StrokeKind::Middle);
            painter.rect_filled(r, 0, app.skin.selection.gamma_multiply(0.25));
        }
        Drag::SelectEllipse { start, end } => {
            let a = to_screen(origin, zoom, (start.x, start.y));
            let b = to_screen(origin, zoom, (end.x, end.y));
            let c = a + (b - a) * 0.5;
            let rx = ((b.x - a.x) * 0.5).abs();
            let ry = ((b.y - a.y) * 0.5).abs();
            let mut prev = Pos2::new(c.x + rx, c.y);
            for i in 1..=48 {
                let ang = i as f32 / 48.0 * std::f32::consts::TAU;
                let next = Pos2::new(c.x + rx * ang.cos(), c.y + ry * ang.sin());
                painter.line_segment([prev, next], Stroke::new(1.0, accent));
                prev = next;
            }
        }
        Drag::Lasso { points } => {
            let pts: Vec<Pos2> = points
                .iter()
                .map(|p| to_screen(origin, zoom, (p.x, p.y)))
                .collect();
            for pair in pts.windows(2) {
                painter.line_segment([pair[0], pair[1]], Stroke::new(1.0, black));
            }
        }
        Drag::Gradient { start, end } => {
            let a = to_screen(origin, zoom, (start.x, start.y));
            let b = to_screen(origin, zoom, (end.x, end.y));
            painter.circle_filled(a, 3.0, Color32::WHITE);
            painter.circle_stroke(a, 3.5, Stroke::new(1.0, black));
            painter.circle_filled(b, 3.0, Color32::WHITE);
            painter.circle_stroke(b, 3.5, Stroke::new(1.0, black));
            dashed_segment(painter, a, b, Color32::WHITE, 5.0, 0.0);
        }
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_rulers(
    app: &BrushworksApp,
    painter: &egui::Painter,
    rect: Rect,
    work: Rect,
    origin: Pos2,
    zoom: f32,
    w: u32,
    h: u32,
) {
    let skin = app.skin;
    painter.rect_filled(
        Rect::from_min_size(rect.min, Vec2::new(rect.width(), RULER)),
        0,
        skin.ruler,
    );
    painter.rect_filled(
        Rect::from_min_size(rect.min, Vec2::new(RULER, rect.height())),
        0,
        skin.ruler,
    );
    painter.rect_filled(
        Rect::from_min_size(rect.min, Vec2::splat(RULER)),
        0,
        skin.ruler,
    );
    painter.line_segment(
        [
            Pos2::new(rect.left(), rect.top() + RULER),
            Pos2::new(rect.right(), rect.top() + RULER),
        ],
        Stroke::new(1.0, skin.stroke),
    );
    painter.line_segment(
        [
            Pos2::new(rect.left() + RULER, rect.top()),
            Pos2::new(rect.left() + RULER, rect.bottom()),
        ],
        Stroke::new(1.0, skin.stroke),
    );

    let step = ruler_step(zoom);
    let font = FontId::proportional(9.0);
    let tick_color = skin.text_dim;

    // Horizontal ruler.
    let mut value = 0i64;
    while value <= w as i64 {
        let x = origin.x + value as f32 * zoom;
        if x >= work.left() - 1.0 && x <= work.right() {
            painter.line_segment(
                [
                    Pos2::new(x, rect.top() + RULER - 5.0),
                    Pos2::new(x, rect.top() + RULER),
                ],
                Stroke::new(1.0, tick_color),
            );
            painter.text(
                Pos2::new(x + 2.0, rect.top() + 1.0),
                Align2::LEFT_TOP,
                value.to_string(),
                font.clone(),
                tick_color,
            );
        }
        value += step;
    }

    // Vertical ruler.
    let mut value = 0i64;
    while value <= h as i64 {
        let y = origin.y + value as f32 * zoom;
        if y >= work.top() - 1.0 && y <= work.bottom() {
            painter.line_segment(
                [
                    Pos2::new(rect.left() + RULER - 5.0, y),
                    Pos2::new(rect.left() + RULER, y),
                ],
                Stroke::new(1.0, tick_color),
            );
            painter.text(
                Pos2::new(rect.left() + 1.0, y + 1.0),
                Align2::LEFT_TOP,
                value.to_string(),
                font.clone(),
                tick_color,
            );
        }
        value += step;
    }
}

fn ruler_step(zoom: f32) -> i64 {
    for step in [1i64, 2, 5, 10, 25, 50, 100, 250, 500, 1000, 2500, 5000, 10000, 25000, 50000] {
        if step as f32 * zoom >= 56.0 {
            return step;
        }
    }
    50000
}

#[allow(clippy::too_many_arguments)]
fn interact(
    app: &mut BrushworksApp,
    ui: &mut egui::Ui,
    response: &Response,
    work: Rect,
    origin: Pos2,
    zoom: f32,
    w: u32,
    h: u32,
) {
    let hover = response.hover_pos();
    let to_img = |p: Pos2| {
        Pos2::new(
            (p.x - origin.x) / zoom,
            (p.y - origin.y) / zoom,
        )
    };
    app.pointer = hover.filter(|p| work.contains(*p)).map(to_img);

    if hover.is_some_and(|p| work.contains(p)) {
        let cursor = match app.tool {
            Tool::Pan => CursorIcon::Grab,
            Tool::Zoom => CursorIcon::ZoomIn,
            Tool::MovePixels | Tool::MoveSelection => CursorIcon::Move,
            Tool::Bucket | Tool::ColorPicker => CursorIcon::PointingHand,
            _ => CursorIcon::Crosshair,
        };
        ui.ctx().set_cursor_icon(cursor);
    }

    let (scroll, zoom_delta, cmd, alt, space) = ui.input(|i| {
        (
            i.raw_scroll_delta,
            i.zoom_delta(),
            i.modifiers.command,
            i.modifiers.alt,
            i.key_down(egui::Key::Space),
        )
    });

    if response.hovered() {
        if let Some(p) = hover {
            let factor = if (zoom_delta - 1.0).abs() > 0.001 {
                zoom_delta
            } else if cmd && scroll.y.abs() > 0.0 {
                (scroll.y * 0.0035).exp()
            } else {
                1.0
            };
            if factor != 1.0 {
                app.view.fit = false;
                app.view.zoom_at(work, w, h, p, app.view.zoom * factor);
            } else if scroll != Vec2::ZERO {
                app.view.pan += scroll;
                app.view.fit = false;
            }
        }
    }

    let (pressed, primary_down, released, middle_pressed, middle_down, middle_released) =
        ui.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.primary_down(),
                i.pointer.primary_released(),
                i.pointer.button_pressed(egui::PointerButton::Middle),
                i.pointer.button_down(egui::PointerButton::Middle),
                i.pointer.button_released(egui::PointerButton::Middle),
            )
        });

    let hovering = response.hovered() || app.drag.is_some();
    if let Some(pos) = hover {
        let inside = work.contains(pos);
        if (middle_pressed && inside) || (pressed && inside && (space || app.tool == Tool::Pan)) {
            app.drag = Some(Drag::Pan { last: pos });
        } else if pressed && inside && hovering {
            begin(app, to_img(pos), alt);
        }
    }

    if middle_down || primary_down {
        if let Some(pos) = hover {
            update(app, to_img(pos), pos);
        }
    }

    if released || middle_released {
        finish(app);
    }
}

fn begin(app: &mut BrushworksApp, at: Pos2, alt: bool) {
    let (w, h) = (app.doc.stack.width, app.doc.stack.height);
    match app.tool {
        Tool::Zoom => {
            app.view.fit = false;
            let anchor = at;
            let canvas = app.canvas_rect;
            let screen = Pos2::new(
                canvas.center().x + (anchor.x - w as f32 * 0.5) * app.view.zoom,
                canvas.center().y + (anchor.y - h as f32 * 0.5) * app.view.zoom,
            );
            let factor = if alt { 0.5 } else { 2.0 };
            app.view.zoom_at(canvas, w, h, screen, app.view.zoom * factor);
        }
        Tool::Pan => app.drag = Some(Drag::Pan { last: app.canvas_rect.center() }),
        Tool::RectSelect => app.drag = Some(Drag::SelectRect { start: at, end: at }),
        Tool::EllipseSelect => app.drag = Some(Drag::SelectEllipse { start: at, end: at }),
        Tool::LassoSelect => {
            app.drag = Some(Drag::Lasso {
                points: vec![at],
            })
        }
        Tool::MovePixels => {
            app.push_history("Move Pixels");
            let orig = app.doc.stack.active_layer().pixels.clone();
            app.drag = Some(Drag::MoveLayer { start: at, orig });
        }
        Tool::MoveSelection => {
            if app.selection.active {
                let orig = app.selection.mask.clone();
                app.drag = Some(Drag::MoveSelection { start: at, orig });
            } else {
                app.status = "Move Selection needs an active selection".into();
            }
        }
        Tool::Bucket => {
            let mask: Option<Vec<u8>> = app.mask().map(|m| m.to_vec());
            app.push_history("Paint Bucket");
            let index = app.doc.stack.active;
            let color = app.primary_rgba();
            let tolerance = app.opts.tolerance;
            let layer = &mut app.doc.stack.layers[index];
            let filled = paint::flood_fill(
                layer.pixels_mut(),
                w,
                h,
                (at.x.floor() as i32, at.y.floor() as i32),
                tolerance,
                color,
                mask.as_deref(),
            );
            if filled {
                app.touch();
                app.status = "Filled".into();
            } else {
                app.history.undo(&app.doc.stack.clone(), &app.selection);
                app.status = "Nothing to fill there".into();
            }
        }
        Tool::MagicWand => {
            let mask: Option<Vec<u8>> = app.mask().map(|m| m.to_vec());
            let merged = app.opts.sample_merged;
            let source = if merged {
                crate::blend::composite(&app.doc.stack)
            } else {
                app.doc.stack.active_layer().pixels.to_vec()
            };
            let tolerance = app.opts.tolerance;
            let new_mask = paint::magic_wand(
                &source,
                w,
                h,
                (at.x.floor() as i32, at.y.floor() as i32),
                tolerance,
            );
            let _ = mask;
            app.selection.set_mask(new_mask);
            app.status = "Magic wand selection".into();
        }
        Tool::Gradient => {
            app.drag = Some(Drag::Gradient { start: at, end: at });
        }
        Tool::Brush | Tool::Eraser | Tool::Pencil => {
            let mode = match app.tool {
                Tool::Eraser => PaintMode::Erase,
                Tool::Pencil => PaintMode::Pencil,
                _ => PaintMode::Paint,
            };
            app.push_history(match mode {
                PaintMode::Erase => "Eraser",
                PaintMode::Pencil => "Pencil",
                _ => "Paintbrush",
            });
            app.paint_dab(at, mode);
            app.drag = Some(Drag::Paint { last: at, mode });
        }
        Tool::CloneStamp => {
            if alt {
                app.clone_anchor = Some(at);
                app.status = "Clone source set".into();
            } else if let Some(anchor) = app.clone_anchor {
                app.clone_source = Some(crate::blend::composite(&app.doc.stack));
                app.clone_offset = Vec2::new(anchor.x - at.x, anchor.y - at.y);
                app.push_history("Clone Stamp");
                app.paint_dab(at, PaintMode::Clone);
                app.drag = Some(Drag::Paint {
                    last: at,
                    mode: PaintMode::Clone,
                });
            } else {
                app.status = "Option-click to set the clone source first".into();
            }
        }
        Tool::ColorPicker => {
            let merged = app.opts.sample_merged;
            let source = if merged {
                crate::blend::composite(&app.doc.stack)
            } else {
                app.doc.stack.active_layer().pixels.to_vec()
            };
            let x = at.x.floor().max(0.0) as usize;
            let y = at.y.floor().max(0.0) as usize;
            if x < w as usize && y < h as usize {
                let i = (y * w as usize + x) * 4;
                let color = Color32::from_rgba_unmultiplied(
                    source[i],
                    source[i + 1],
                    source[i + 2],
                    source[i + 3],
                );
                let target = if alt {
                    ColorTarget::Secondary
                } else {
                    ColorTarget::Primary
                };
                app.set_color(target, color);
                app.status = format!("#{:02X}{:02X}{:02X}", color.r(), color.g(), color.b());
            }
        }
        Tool::Line | Tool::Rectangle | Tool::Ellipse => {
            app.drag = Some(Drag::Shape { start: at, end: at });
        }
        _ => {}
    }
}

fn update(app: &mut BrushworksApp, at: Pos2, screen: Pos2) {
    let Some(mut drag) = app.drag.take() else {
        return;
    };
    let (w, h) = (app.doc.stack.width, app.doc.stack.height);
    match &mut drag {
        Drag::Paint { last, mode } => {
            if *mode == PaintMode::Clone {
                app.clone_offset += at - *last;
            }
            app.paint_segment(*last, at, *mode);
            *last = at;
        }
        Drag::Shape { end, .. } => *end = at,
        Drag::SelectRect { end, .. } => *end = at,
        Drag::SelectEllipse { end, .. } => *end = at,
        Drag::Gradient { end, .. } => *end = at,
        Drag::Lasso { points } => {
            if points.last().map(|p| (at - *p).length()).unwrap_or(1.0) > 1.5 {
                points.push(at);
            }
        }
        Drag::Pan { last } => {
            app.view.pan += screen - *last;
            app.view.fit = false;
            *last = screen;
        }
        Drag::MoveLayer { start, orig } => {
            let dx = (at.x - start.x).round() as i32;
            let dy = (at.y - start.y).round() as i32;
            let orig = orig.clone();
            let BrushworksApp { doc, selection, .. } = app;
            let layer = doc.stack.active_layer_mut();
            let dst = layer.pixels_mut();
            if selection.active {
                for i in 0..w as usize * h as usize {
                    if selection.mask[i] > 0 {
                        dst[i * 4..i * 4 + 4].fill(0);
                    }
                }
                for y in 0..h as i32 {
                    for x in 0..w as i32 {
                        let si = (y as usize * w as usize + x as usize) * 4;
                        if selection.mask[si / 4] == 0 {
                            continue;
                        }
                        let tx = x + dx;
                        let ty = y + dy;
                        if tx < 0 || ty < 0 || tx >= w as i32 || ty >= h as i32 {
                            continue;
                        }
                        let di = (ty as usize * w as usize + tx as usize) * 4;
                        dst[di..di + 4].copy_from_slice(&orig[si..si + 4]);
                    }
                }
            } else {
                dst.fill(0);
                for y in 0..h as i32 {
                    let ty = y + dy;
                    if ty < 0 || ty >= h as i32 {
                        continue;
                    }
                    for x in 0..w as i32 {
                        let tx = x + dx;
                        if tx < 0 || tx >= w as i32 {
                            continue;
                        }
                        let si = (y as usize * w as usize + x as usize) * 4;
                        let di = (ty as usize * w as usize + tx as usize) * 4;
                        dst[di..di + 4].copy_from_slice(&orig[si..si + 4]);
                    }
                }
            }
            app.touch();
        }
        Drag::MoveSelection { start, orig } => {
            let dx = (at.x - start.x).round() as i32;
            let dy = (at.y - start.y).round() as i32;
            let mut moved = app.selection.clone();
            moved.mask = orig.clone();
            moved.translate(dx, dy);
            app.selection = moved;
        }
    }
    app.drag = Some(drag);
}

fn finish(app: &mut BrushworksApp) {
    let Some(drag) = app.drag.take() else {
        return;
    };
    match drag {
        Drag::Paint { .. } => {
            app.touch();
            app.status = format!("{} applied", app.tool.label());
        }
        Drag::Shape { start, end } => {
            app.push_history(app.tool.label());
            let tool = app.tool;
            app.commit_shape(tool, start, end, false);
        }
        Drag::SelectRect { start, end } => {
            app.selection.set_rect(start.x, start.y, end.x, end.y);
            report_selection(app);
        }
        Drag::SelectEllipse { start, end } => {
            app.selection.set_ellipse(start.x, start.y, end.x, end.y);
            report_selection(app);
        }
        Drag::Lasso { points } => {
            let polygon: Vec<(f32, f32)> = points.iter().map(|p| (p.x, p.y)).collect();
            app.selection.set_polygon(&polygon);
            report_selection(app);
        }
        Drag::Gradient { start, end } => {
            if (end - start).length() > 1.0 {
                app.push_history("Gradient");
                app.commit_gradient(start, end);
            }
        }
        Drag::MoveLayer { .. } => {
            app.touch();
            app.status = "Moved pixels".into();
        }
        Drag::MoveSelection { .. } => {
            app.status = "Moved selection".into();
        }
        Drag::Pan { .. } => {}
    }
}

fn report_selection(app: &mut BrushworksApp) {
    match app.selection.bounds() {
        Some((_, _, w, h)) => app.status = format!("Selection {w} × {h}"),
        None => app.status = "Selection cleared".into(),
    }
}
