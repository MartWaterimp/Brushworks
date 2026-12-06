//! Vector tool icons, drawn with egui shapes so no image assets are needed.

use eframe::egui::{self, epaint::PathShape, Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke};
use crate::tools::Tool;

fn dashed_line(p: &Painter, a: Pos2, b: Pos2, color: Color32, width: f32, dash: f32) {
    let len = (b - a).length();
    if len <= 0.01 {
        return;
    }
    let dir = (b - a) / len;
    let mut t = 0.0;
    while t < len {
        let e = (t + dash).min(len);
        p.line_segment([a + dir * t, a + dir * e], Stroke::new(width, color));
        t += dash * 2.0;
    }
}

fn dashed_rect(p: &Painter, r: Rect, color: Color32, width: f32, dash: f32) {
    let c = [
        r.left_top(),
        r.right_top(),
        r.right_bottom(),
        r.left_bottom(),
        r.left_top(),
    ];
    for pair in c.windows(2) {
        dashed_line(p, pair[0], pair[1], color, width, dash);
    }
}

fn dashed_ellipse(p: &Painter, center: Pos2, rx: f32, ry: f32, color: Color32, width: f32) {
    let steps = 36;
    let mut prev = center + egui::vec2(rx, 0.0);
    for i in 1..=steps {
        let a = i as f32 / steps as f32 * std::f32::consts::TAU;
        let next = center + egui::vec2(rx * a.cos(), ry * a.sin());
        dashed_line(p, prev, next, color, width, 2.0);
        prev = next;
    }
}

fn polyline(p: &Painter, points: &[Pos2], color: Color32, width: f32) {
    if points.len() < 2 {
        return;
    }
    p.add(Shape::line(points.to_vec(), Stroke::new(width, color)));
}

fn triangle(p: &Painter, a: Pos2, b: Pos2, c: Pos2, color: Color32) {
    p.add(PathShape::convex_polygon(
        vec![a, b, c],
        color,
        Stroke::NONE,
    ));
}

#[derive(Clone, Copy)]
pub enum LayerAction {
    Add,
    Duplicate,
    Delete,
    MergeDown,
    Up,
    Down,
    Properties,
}

/// Small glyphs for the Layers action strip.
pub fn draw_layer_action(p: &Painter, rect: Rect, action: LayerAction, color: Color32) {
    let r = rect.shrink(rect.width() * 0.3);
    let stroke = Stroke::new(1.3, color);
    let pt = |x: f32, y: f32| Pos2::new(r.left() + x * r.width(), r.top() + y * r.height());
    match action {
        LayerAction::Add => {
            p.line_segment([pt(0.0, 0.5), pt(1.0, 0.5)], stroke);
            p.line_segment([pt(0.5, 0.0), pt(0.5, 1.0)], stroke);
        }
        LayerAction::Duplicate => {
            p.rect_stroke(
                Rect::from_min_max(pt(0.0, 0.0), pt(0.62, 0.62)),
                1,
                stroke,
                egui::StrokeKind::Inside,
            );
            p.rect_stroke(
                Rect::from_min_max(pt(0.38, 0.38), pt(1.0, 1.0)),
                1,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        LayerAction::Delete => {
            p.line_segment([pt(0.1, 0.12), pt(0.9, 0.12)], stroke);
            p.line_segment([pt(0.36, 0.0), pt(0.64, 0.0)], stroke);
            p.rect_stroke(
                Rect::from_min_max(pt(0.2, 0.12), pt(0.8, 1.0)),
                1,
                stroke,
                egui::StrokeKind::Inside,
            );
            p.line_segment([pt(0.42, 0.36), pt(0.42, 0.78)], Stroke::new(1.0, color));
            p.line_segment([pt(0.58, 0.36), pt(0.58, 0.78)], Stroke::new(1.0, color));
        }
        LayerAction::MergeDown => {
            p.line_segment([pt(0.5, 0.0), pt(0.5, 0.62)], stroke);
            p.line_segment([pt(0.16, 0.34), pt(0.5, 0.68)], stroke);
            p.line_segment([pt(0.84, 0.34), pt(0.5, 0.68)], stroke);
            p.line_segment([pt(0.06, 0.96), pt(0.94, 0.96)], stroke);
        }
        LayerAction::Up => {
            p.line_segment([pt(0.5, 1.0), pt(0.5, 0.24)], stroke);
            p.line_segment([pt(0.14, 0.56), pt(0.5, 0.16)], stroke);
            p.line_segment([pt(0.86, 0.56), pt(0.5, 0.16)], stroke);
        }
        LayerAction::Down => {
            p.line_segment([pt(0.5, 0.0), pt(0.5, 0.76)], stroke);
            p.line_segment([pt(0.14, 0.44), pt(0.5, 0.84)], stroke);
            p.line_segment([pt(0.86, 0.44), pt(0.5, 0.84)], stroke);
        }
        LayerAction::Properties => {
            for (y, knob) in [(0.16, 0.64), (0.5, 0.3), (0.84, 0.72)] {
                p.line_segment([pt(0.0, y), pt(1.0, y)], Stroke::new(1.1, color));
                p.circle_filled(pt(knob, y), 1.7, color);
            }
        }
    }
}

/// Icon for a History step, chosen from the action label (Paint.NET shows a
/// small icon per entry).
fn history_glyph(label: &str) -> u8 {
    let l = label.to_ascii_lowercase();
    if l.contains("new image") || l.contains("open") {
        0
    } else if l.contains("layer") {
        1
    } else if l.contains("brush") || l.contains("pencil") || l.contains("line") {
        2
    } else if l.contains("eraser") {
        3
    } else if l.contains("fill") || l.contains("bucket") || l.contains("gradient") {
        4
    } else if l.contains("select") || l.contains("wand") || l.contains("lasso") || l.contains("crop") {
        5
    } else if l.contains("flip")
        || l.contains("rotate")
        || l.contains("resize")
        || l.contains("canvas")
        || l.contains("move")
    {
        6
    } else if l.contains("paste") || l.contains("cut") || l.contains("copy") {
        7
    } else {
        8
    }
}

pub fn draw_history_icon(p: &Painter, rect: Rect, label: &str, color: Color32, accent: Color32) {
    let r = rect.shrink(rect.width() * 0.08);
    let pt = |x: f32, y: f32| Pos2::new(r.left() + x * r.width(), r.top() + y * r.height());
    let stroke = Stroke::new(1.25, color);
    match history_glyph(label) {
        0 => {
            // Page with a folded corner.
            p.add(Shape::line(
                vec![pt(0.15, 0.0), pt(0.68, 0.0), pt(0.9, 0.28), pt(0.9, 1.0), pt(0.15, 1.0), pt(0.15, 0.0)],
                stroke,
            ));
            p.line_segment([pt(0.68, 0.0), pt(0.68, 0.28)], stroke);
            p.line_segment([pt(0.68, 0.28), pt(0.9, 0.28)], stroke);
        }
        1 => {
            // Two stacked sheets, the rear one tinted.
            let back = Rect::from_min_max(pt(0.02, 0.3), pt(0.66, 0.98));
            p.rect_filled(back, 0, accent.gamma_multiply(0.45));
            p.rect_stroke(back, 0, stroke, egui::StrokeKind::Inside);
            let front = Rect::from_min_max(pt(0.32, 0.04), pt(0.98, 0.72));
            p.rect_filled(front, 0, color.gamma_multiply(0.15));
            p.rect_stroke(front, 0, stroke, egui::StrokeKind::Inside);
        }
        2 => {
            p.line_segment([pt(0.16, 0.9), pt(0.74, 0.2)], Stroke::new(2.0, color));
            triangle(p, pt(0.8, 0.06), pt(0.96, 0.3), pt(0.66, 0.34), accent);
        }
        3 => {
            p.add(Shape::line(
                vec![pt(0.35, 0.1), pt(0.95, 0.55), pt(0.62, 0.95), pt(0.05, 0.5), pt(0.35, 0.1)],
                stroke,
            ));
            p.line_segment([pt(0.2, 0.85), pt(0.75, 0.35)], Stroke::new(1.0, color));
        }
        4 => {
            p.add(Shape::line(
                vec![pt(0.1, 0.3), pt(0.55, 0.15), pt(0.95, 0.45), pt(0.5, 0.85), pt(0.1, 0.6), pt(0.1, 0.3)],
                stroke,
            ));
            p.circle_filled(pt(0.85, 0.05), 1.6, accent);
        }
        5 => {
            dashed_rect(p, Rect::from_min_max(pt(0.05, 0.1), pt(0.95, 0.9)), color, 1.1, 1.6);
        }
        6 => {
            p.line_segment([pt(0.1, 0.35), pt(0.9, 0.35)], stroke);
            p.line_segment([pt(0.76, 0.18), pt(0.92, 0.35)], stroke);
            p.line_segment([pt(0.9, 0.65), pt(0.1, 0.65)], Stroke::new(1.1, accent));
            p.line_segment([pt(0.24, 0.82), pt(0.08, 0.65)], Stroke::new(1.1, accent));
        }
        7 => {
            p.rect_stroke(
                Rect::from_min_max(pt(0.15, 0.0), pt(0.85, 0.4)),
                2,
                stroke,
                egui::StrokeKind::Inside,
            );
            p.rect_stroke(
                Rect::from_min_max(pt(0.0, 0.3), pt(0.7, 1.0)),
                1,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        _ => {
            for (y, knob) in [(0.2, 0.62), (0.52, 0.3), (0.84, 0.7)] {
                p.line_segment([pt(0.0, y), pt(1.0, y)], Stroke::new(1.0, color));
                p.circle_filled(pt(knob, y), 1.6, color);
            }
        }
    }
}

/// Curved Undo/Redo arrow for the History footer.
pub fn draw_undo_arrow(p: &Painter, rect: Rect, color: Color32, mirrored: bool) {
    let r = rect.shrink(rect.width() * 0.2);
    let c = r.center();
    let radius = r.width() * 0.42;
    let steps = 24;
    let mut points = Vec::with_capacity(steps + 1);
    let start = 0.15 * std::f32::consts::PI;
    let sweep = 1.55 * std::f32::consts::PI;
    for i in 0..=steps {
        let a = start + sweep * (i as f32 / steps as f32);
        let x = c.x + radius * a.cos();
        let y = c.y + radius * a.sin();
        points.push(if mirrored {
            Pos2::new(2.0 * c.x - x, y)
        } else {
            Pos2::new(x, y)
        });
    }
    let head = points[0];
    p.add(Shape::line(points, Stroke::new(1.3, color)));
    let tip = r.width() * 0.3;
    let dir = if mirrored { -1.0 } else { 1.0 };
    triangle(
        p,
        Pos2::new(head.x - dir * tip * 0.2, head.y + tip * 0.35),
        Pos2::new(head.x + dir * tip, head.y - tip * 0.1),
        Pos2::new(head.x - dir * tip * 0.15, head.y - tip * 0.55),
        color,
    );
}

pub fn draw_tool_icon(p: &Painter, rect: Rect, tool: Tool, color: Color32, accent: Color32) {
    let r = rect.shrink(rect.width() * 0.22);
    let pt = |x: f32, y: f32| Pos2::new(r.left() + x * r.width(), r.top() + y * r.height());
    let w = (r.width() * 0.085).max(1.0);
    let dashed = (r.width() * 0.13).max(1.6);

    match tool {
        Tool::RectSelect => {
            dashed_rect(p, Rect::from_min_max(pt(0.05, 0.12), pt(0.95, 0.88)), color, w, dashed);
        }
        Tool::LassoSelect => {
            let pts = [
                pt(0.5, 0.08),
                pt(0.9, 0.3),
                pt(0.85, 0.65),
                pt(0.45, 0.75),
                pt(0.2, 0.55),
                pt(0.25, 0.3),
                pt(0.5, 0.2),
                pt(0.7, 0.45),
                pt(0.45, 0.95),
            ];
            polyline(p, &pts, color, w);
        }
        Tool::EllipseSelect => {
            dashed_ellipse(p, r.center(), r.width() * 0.46, r.height() * 0.38, color, w);
        }
        Tool::MagicWand => {
            p.line_segment([pt(0.1, 0.92), pt(0.68, 0.28)], Stroke::new(w * 1.6, color));
            let sparks = [
                (0.78, 0.12, 0.1),
                (0.92, 0.32, 0.07),
                (0.6, 0.08, 0.06),
            ];
            for (x, y, s) in sparks {
                let c = pt(x, y);
                p.line_segment(
                    [Pos2::new(c.x - r.width() * s, c.y), Pos2::new(c.x + r.width() * s, c.y)],
                    Stroke::new(w, accent),
                );
                p.line_segment(
                    [Pos2::new(c.x, c.y - r.width() * s), Pos2::new(c.x, c.y + r.width() * s)],
                    Stroke::new(w, accent),
                );
            }
        }
        Tool::MovePixels => {
            let c = r.center();
            let arm = r.width() * 0.36;
            let head = r.width() * 0.2;
            p.line_segment(
                [Pos2::new(c.x - arm, c.y), Pos2::new(c.x + arm, c.y)],
                Stroke::new(w, color),
            );
            p.line_segment(
                [Pos2::new(c.x, c.y - arm), Pos2::new(c.x, c.y + arm)],
                Stroke::new(w, color),
            );
            triangle(p, Pos2::new(c.x - arm - head, c.y), Pos2::new(c.x - arm + head * 0.4, c.y - head * 0.7), Pos2::new(c.x - arm + head * 0.4, c.y + head * 0.7), color);
            triangle(p, Pos2::new(c.x + arm + head, c.y), Pos2::new(c.x + arm - head * 0.4, c.y - head * 0.7), Pos2::new(c.x + arm - head * 0.4, c.y + head * 0.7), color);
            triangle(p, Pos2::new(c.x, c.y - arm - head), Pos2::new(c.x - head * 0.7, c.y - arm + head * 0.4), Pos2::new(c.x + head * 0.7, c.y - arm + head * 0.4), color);
            triangle(p, Pos2::new(c.x, c.y + arm + head), Pos2::new(c.x - head * 0.7, c.y + arm - head * 0.4), Pos2::new(c.x + head * 0.7, c.y + arm - head * 0.4), color);
        }
        Tool::MoveSelection => {
            dashed_rect(p, Rect::from_min_max(pt(0.0, 0.0), pt(1.0, 1.0)), color, w, dashed);
            let c = r.center();
            let d = r.width() * 0.22;
            let s = r.width() * 0.12;
            triangle(p, Pos2::new(c.x, c.y - d - s), Pos2::new(c.x - s, c.y - d + s), Pos2::new(c.x + s, c.y - d + s), color);
            triangle(p, Pos2::new(c.x, c.y + d + s), Pos2::new(c.x - s, c.y + d - s), Pos2::new(c.x + s, c.y + d - s), color);
            triangle(p, Pos2::new(c.x - d - s, c.y), Pos2::new(c.x - d + s, c.y - s), Pos2::new(c.x - d + s, c.y + s), color);
            triangle(p, Pos2::new(c.x + d + s, c.y), Pos2::new(c.x + d - s, c.y - s), Pos2::new(c.x + d - s, c.y + s), color);
        }
        Tool::Zoom => {
            let c = pt(0.38, 0.38);
            let radius = r.width() * 0.3;
            let mut steps = Vec::new();
            for i in 0..=24 {
                let a = i as f32 / 24.0 * std::f32::consts::TAU;
                steps.push(Pos2::new(c.x + radius * a.cos(), c.y + radius * a.sin()));
            }
            polyline(p, &steps, color, w);
            p.line_segment([pt(0.6, 0.6), pt(0.95, 0.95)], Stroke::new(w * 1.8, color));
            p.line_segment(
                [Pos2::new(c.x - radius * 0.45, c.y), Pos2::new(c.x + radius * 0.45, c.y)],
                Stroke::new(w, color),
            );
            p.line_segment(
                [Pos2::new(c.x, c.y - radius * 0.45), Pos2::new(c.x, c.y + radius * 0.45)],
                Stroke::new(w, color),
            );
        }
        Tool::Pan => {
            let body = Rect::from_min_max(pt(0.18, 0.45), pt(0.82, 0.92));
            p.rect_filled(body, 3, color.gamma_multiply(0.85));
            for i in 0..3 {
                let x = 0.3 + i as f32 * 0.15;
                p.line_segment([pt(x, 0.45), pt(x, 0.16)], Stroke::new(w * 1.4, color));
            }
            p.line_segment([pt(0.14, 0.6), pt(0.32, 0.5)], Stroke::new(w * 1.4, color));
        }
        Tool::Bucket => {
            let pts = vec![pt(0.1, 0.5), pt(0.5, 0.1), pt(0.95, 0.55), pt(0.55, 0.95)];
            p.add(PathShape::convex_polygon(pts, color.gamma_multiply(0.25), Stroke::new(w, color)));
            p.line_segment([pt(0.5, 0.1), pt(0.5, 0.02)], Stroke::new(w, color));
            p.circle_filled(pt(0.82, 0.78), r.width() * 0.12, accent);
        }
        Tool::Gradient => {
            let rect = Rect::from_min_max(pt(0.05, 0.15), pt(0.95, 0.85));
            let steps = 12;
            for i in 0..steps {
                let t0 = i as f32 / steps as f32;
                let t1 = (i + 1) as f32 / steps as f32;
                let bar = Rect::from_min_max(
                    Pos2::new(rect.left() + t0 * rect.width(), rect.top()),
                    Pos2::new(rect.left() + t1 * rect.width(), rect.bottom()),
                );
                p.rect_filled(bar, 0, color.gamma_multiply(1.0 - t0 * 0.85));
            }
            p.rect_stroke(rect, 0, Stroke::new(w, color), egui::StrokeKind::Inside);
        }
        Tool::Brush => {
            p.line_segment([pt(0.18, 0.86), pt(0.62, 0.38)], Stroke::new(w * 2.4, color));
            p.line_segment([pt(0.62, 0.38), pt(0.82, 0.16)], Stroke::new(w * 3.4, color));
            triangle(p, pt(0.1, 0.94), pt(0.24, 0.9), pt(0.14, 0.8), color);
        }
        Tool::Eraser => {
            let pts = vec![pt(0.15, 0.65), pt(0.55, 0.2), pt(0.85, 0.45), pt(0.45, 0.9)];
            p.add(PathShape::convex_polygon(pts, color.gamma_multiply(0.25), Stroke::new(w, color)));
            p.line_segment([pt(0.34, 0.44), pt(0.64, 0.7)], Stroke::new(w, color));
        }
        Tool::Pencil => {
            let pts = vec![pt(0.12, 0.9), pt(0.24, 0.96), pt(0.94, 0.22), pt(0.78, 0.08)];
            p.add(PathShape::convex_polygon(pts, color.gamma_multiply(0.2), Stroke::new(w, color)));
            triangle(p, pt(0.12, 0.9), pt(0.24, 0.96), pt(0.16, 0.78), accent);
        }
        Tool::ColorPicker => {
            p.line_segment([pt(0.15, 0.92), pt(0.68, 0.32)], Stroke::new(w * 1.5, color));
            p.circle_filled(pt(0.75, 0.25), r.width() * 0.18, accent);
            triangle(p, pt(0.08, 0.98), pt(0.22, 0.94), pt(0.12, 0.83), color);
        }
        Tool::CloneStamp => {
            let c = pt(0.5, 0.55);
            let radius = r.width() * 0.32;
            let mut ring = Vec::new();
            for i in 0..=28 {
                let a = i as f32 / 28.0 * std::f32::consts::TAU;
                ring.push(Pos2::new(c.x + radius * a.cos(), c.y + radius * a.sin()));
            }
            polyline(p, &ring, color, w);
            p.line_segment([pt(0.5, 0.06), pt(0.5, 0.2)], Stroke::new(w, color));
            p.line_segment([pt(0.38, 0.13), pt(0.62, 0.13)], Stroke::new(w, color));
        }
        Tool::Recolor => {
            p.circle_stroke(r.center(), r.width() * 0.4, Stroke::new(w, color));
            p.circle_filled(r.center(), r.width() * 0.2, accent);
        }
        Tool::Text => {
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                "T",
                FontId::proportional(r.height() * 0.95),
                color,
            );
        }
        Tool::Line => {
            p.line_segment([pt(0.08, 0.92), pt(0.92, 0.1)], Stroke::new(w * 1.4, color));
            p.circle_filled(pt(0.08, 0.92), w * 1.7, color);
            p.circle_filled(pt(0.92, 0.1), w * 1.7, color);
        }
        Tool::Rectangle => {
            p.rect_stroke(
                Rect::from_min_max(pt(0.05, 0.15), pt(0.95, 0.85)),
                1,
                Stroke::new(w * 1.3, color),
                egui::StrokeKind::Inside,
            );
        }
        Tool::Ellipse => {
            let c = r.center();
            let mut pts = Vec::new();
            for i in 0..=32 {
                let a = i as f32 / 32.0 * std::f32::consts::TAU;
                pts.push(Pos2::new(
                    c.x + r.width() * 0.45 * a.cos(),
                    c.y + r.height() * 0.35 * a.sin(),
                ));
            }
            polyline(p, &pts, color, w * 1.3);
        }
        Tool::FreeformShape => {
            let pts = vec![
                pt(0.05, 0.7),
                pt(0.25, 0.25),
                pt(0.5, 0.6),
                pt(0.72, 0.2),
                pt(0.95, 0.62),
            ];
            polyline(p, &pts, color, w * 1.2);
        }
    }
}
