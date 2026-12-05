//! Whole-document operations: resizing, rotating, flattening, merging.

use std::sync::Arc;

use crate::blend;
use crate::document::{bytes_for, BlendMode, Layer, LayerStack};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Anchor {
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

impl Anchor {
    pub const ALL: [Anchor; 9] = [
        Anchor::TopLeft,
        Anchor::Top,
        Anchor::TopRight,
        Anchor::Left,
        Anchor::Center,
        Anchor::Right,
        Anchor::BottomLeft,
        Anchor::Bottom,
        Anchor::BottomRight,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Anchor::TopLeft => "Top Left",
            Anchor::Top => "Top",
            Anchor::TopRight => "Top Right",
            Anchor::Left => "Left",
            Anchor::Center => "Center",
            Anchor::Right => "Right",
            Anchor::BottomLeft => "Bottom Left",
            Anchor::Bottom => "Bottom",
            Anchor::BottomRight => "Bottom Right",
        }
    }

    fn factors(self) -> (f32, f32) {
        let fx = match self {
            Anchor::TopLeft | Anchor::Left | Anchor::BottomLeft => 0.0,
            Anchor::Top | Anchor::Center | Anchor::Bottom => 0.5,
            _ => 1.0,
        };
        let fy = match self {
            Anchor::TopLeft | Anchor::Top | Anchor::TopRight => 0.0,
            Anchor::Left | Anchor::Center | Anchor::Right => 0.5,
            _ => 1.0,
        };
        (fx, fy)
    }
}

fn remap_bilinear(src: &[u8], sw: u32, sh: u32, dw: u32, dh: u32) -> Vec<u8> {
    let mut out = vec![0u8; bytes_for(dw, dh)];
    if sw == 0 || sh == 0 {
        return out;
    }
    let sx_scale = sw as f32 / dw as f32;
    let sy_scale = sh as f32 / dh as f32;
    for y in 0..dh {
        let sy = (y as f32 + 0.5) * sy_scale - 0.5;
        let y0 = sy.floor().max(0.0) as u32;
        let y1 = (y0 + 1).min(sh - 1);
        let fy = (sy - y0 as f32).clamp(0.0, 1.0);
        for x in 0..dw {
            let sx = (x as f32 + 0.5) * sx_scale - 0.5;
            let x0 = sx.floor().max(0.0) as u32;
            let x1 = (x0 + 1).min(sw - 1);
            let fx = (sx - x0 as f32).clamp(0.0, 1.0);
            let mut px = [0u8; 4];
            let at = |x: u32, y: u32| ((y * sw + x) as usize) * 4;
            for c in 0..4usize {
                let p00 = src[at(x0, y0) + c] as f32;
                let p10 = src[at(x1, y0) + c] as f32;
                let p01 = src[at(x0, y1) + c] as f32;
                let p11 = src[at(x1, y1) + c] as f32;
                let top = p00 + (p10 - p00) * fx;
                let bottom = p01 + (p11 - p01) * fx;
                px[c] = (top + (bottom - top) * fy).round().clamp(0.0, 255.0) as u8;
            }
            let o = ((y * dw + x) * 4) as usize;
            out[o..o + 4].copy_from_slice(&px);
        }
    }
    out
}

pub fn resize(stack: &LayerStack, width: u32, height: u32) -> LayerStack {
    let layers = stack
        .layers
        .iter()
        .map(|layer| Layer {
            pixels: Arc::new(remap_bilinear(&layer.pixels, stack.width, stack.height, width, height)),
            ..layer.clone()
        })
        .collect();
    LayerStack {
        width,
        height,
        layers,
        active: stack.active,
    }
}

pub fn resize_canvas(stack: &LayerStack, width: u32, height: u32, anchor: Anchor) -> LayerStack {
    let (fx, fy) = anchor.factors();
    let dx = ((width as f32 - stack.width as f32) * fx).round() as i32;
    let dy = ((height as f32 - stack.height as f32) * fy).round() as i32;
    let layers = stack
        .layers
        .iter()
        .map(|layer| {
            let mut out = vec![0u8; bytes_for(width, height)];
            for y in 0..stack.height as i32 {
                let ty = y + dy;
                if ty < 0 || ty >= height as i32 {
                    continue;
                }
                for x in 0..stack.width as i32 {
                    let tx = x + dx;
                    if tx < 0 || tx >= width as i32 {
                        continue;
                    }
                    let si = ((y as u32 * stack.width + x as u32) * 4) as usize;
                    let di = ((ty as u32 * width + tx as u32) * 4) as usize;
                    out[di..di + 4].copy_from_slice(&layer.pixels[si..si + 4]);
                }
            }
            Layer {
                pixels: Arc::new(out),
                ..layer.clone()
            }
        })
        .collect();
    LayerStack {
        width,
        height,
        layers,
        active: stack.active,
    }
}

pub fn crop(stack: &LayerStack, x: u32, y: u32, width: u32, height: u32) -> LayerStack {
    let x = x.min(stack.width.saturating_sub(1));
    let y = y.min(stack.height.saturating_sub(1));
    let width = width.clamp(1, stack.width - x);
    let height = height.clamp(1, stack.height - y);
    let layers = stack
        .layers
        .iter()
        .map(|layer| {
            let mut out = vec![0u8; bytes_for(width, height)];
            for row in 0..height {
                let si = (((y + row) * stack.width + x) * 4) as usize;
                let di = (row * width * 4) as usize;
                out[di..di + width as usize * 4]
                    .copy_from_slice(&layer.pixels[si..si + width as usize * 4]);
            }
            Layer {
                pixels: Arc::new(out),
                ..layer.clone()
            }
        })
        .collect();
    LayerStack {
        width,
        height,
        layers,
        active: stack.active,
    }
}

pub fn flip_horizontal(stack: &mut LayerStack) {
    let w = stack.width;
    for layer in &mut stack.layers {
        let data = layer.pixels_mut();
        for y in 0..stack.height {
            let row = (y * w) as usize * 4;
            for x in 0..(w as usize / 2) {
                let a = row + x * 4;
                let b = row + (w as usize - 1 - x) * 4;
                for c in 0..4 {
                    data.swap(a + c, b + c);
                }
            }
        }
    }
}

pub fn flip_vertical(stack: &mut LayerStack) {
    let w = stack.width;
    let h = stack.height;
    let stride = w as usize * 4;
    for layer in &mut stack.layers {
        let data = layer.pixels_mut();
        for y in 0..(h as usize / 2) {
            let top = y * stride;
            let bottom = (h as usize - 1 - y) * stride;
            for i in 0..stride {
                data.swap(top + i, bottom + i);
            }
        }
    }
}

fn rotate_90(stack: &LayerStack, clockwise: bool) -> LayerStack {
    let (w, h) = (stack.width, stack.height);
    let layers = stack
        .layers
        .iter()
        .map(|layer| {
            let mut out = vec![0u8; bytes_for(h, w)];
            for y in 0..h {
                for x in 0..w {
                    let (nx, ny) = if clockwise {
                        (h - 1 - y, x)
                    } else {
                        (y, w - 1 - x)
                    };
                    let si = ((y * w + x) * 4) as usize;
                    let di = ((ny * h + nx) * 4) as usize;
                    out[di..di + 4].copy_from_slice(&layer.pixels[si..si + 4]);
                }
            }
            Layer {
                pixels: Arc::new(out),
                ..layer.clone()
            }
        })
        .collect();
    LayerStack {
        width: h,
        height: w,
        layers,
        active: stack.active,
    }
}

pub fn rotate(stack: &LayerStack, degrees: i32) -> LayerStack {
    match degrees.rem_euclid(360) {
        90 => rotate_90(stack, true),
        180 => {
            let mut out = stack.clone();
            flip_horizontal(&mut out);
            flip_vertical(&mut out);
            out
        }
        270 => rotate_90(stack, false),
        _ => stack.clone(),
    }
}

/// Merge the active layer into the one below it, using its blend mode and opacity.
pub fn merge_down(stack: &mut LayerStack) -> Result<(), String> {
    if stack.active == 0 {
        return Err("The bottom layer cannot be merged down".into());
    }
    let idx = stack.active;
    let src_pixels = stack.layers[idx].pixels.clone();
    let opacity = stack.layers[idx].opacity;
    let blend = stack.layers[idx].blend;
    let visible = stack.layers[idx].visible;
    {
        let dst = stack.layers[idx - 1].pixels_mut();
        if visible {
            blend::blend_onto(dst, &src_pixels, stack.width, stack.height, opacity, blend);
        }
    }
    stack.layers.remove(idx);
    stack.active = idx - 1;
    Ok(())
}

pub fn flatten(stack: &mut LayerStack) {
    let flat = blend::composite(stack);
    let name = "Flattened".to_string();
    let layer = Layer {
        name,
        visible: true,
        opacity: 255,
        blend: BlendMode::Normal,
        pixels: Arc::new(flat),
    };
    stack.layers = vec![layer];
    stack.active = 0;
}

/// Small RGBA preview for the layers panel.
pub fn thumbnail(layer: &Layer, width: u32, height: u32, max: u32) -> (u32, u32, Vec<u8>) {
    let scale = (max as f32 / width.max(height) as f32).min(1.0);
    let tw = ((width as f32 * scale).round() as u32).max(1);
    let th = ((height as f32 * scale).round() as u32).max(1);
    let pixels = remap_bilinear(&layer.pixels, width, height, tw, th);
    (tw, th, pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flip_horizontal_roundtrip() {
        let mut stack = LayerStack::blank(3, 2);
        stack.layers[0].pixels_mut()[0..4].copy_from_slice(&[1, 2, 3, 255]);
        flip_horizontal(&mut stack);
        flip_horizontal(&mut stack);
        assert_eq!(&stack.layers[0].pixels[0..4], &[1, 2, 3, 255]);
    }

    #[test]
    fn rotate_swaps_dimensions() {
        let mut stack = LayerStack::blank(4, 2);
        stack.layers[0].pixels_mut()[0..4].copy_from_slice(&[9, 9, 9, 255]);
        let out = rotate(&stack, 90);
        assert_eq!((out.width, out.height), (2, 4));
        assert_eq!(&out.layers[0].pixels[0..4], &[0, 0, 0, 0]);
    }

    #[test]
    fn resize_canvas_anchors_bottom_right() {
        let mut stack = LayerStack::blank(2, 2);
        stack.layers[0].pixels_mut()[0..4].copy_from_slice(&[7, 7, 7, 255]);
        let out = resize_canvas(&stack, 4, 4, Anchor::BottomRight);
        let o = (2 * 4 + 2) * 4;
        assert_eq!(&out.layers[0].pixels[o..o + 4], &[7, 7, 7, 255]);
    }

    #[test]
    fn merge_down_composites() {
        let mut stack = LayerStack::blank(2, 2);
        stack.layers[0] = Layer::filled(2, 2, "Background", [0, 0, 0, 255]);
        stack.layers.push(Layer::filled(2, 2, "Top", [255, 255, 255, 255]));
        stack.active = 1;
        merge_down(&mut stack).unwrap();
        assert_eq!(stack.layers.len(), 1);
        assert_eq!(&stack.layers[0].pixels[0..4], &[255, 255, 255, 255]);
    }
}
