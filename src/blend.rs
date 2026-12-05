//! Layer compositing, using Paint.NET's generalized alpha-composite formula:
//!
//! `G = (a - ab)·A + (b - ab)·B + ab·F(A, B)`, `alpha = a + b - ab`
//!
//! where A is the backdrop, B the layer, a/b their alphas and F the blend
//! function. Colours are straight alpha throughout so `.pdn` data maps directly.

use crate::document::{BlendMode, LayerStack};

#[inline]
fn blend_channel(mode: BlendMode, a: f32, b: f32) -> f32 {
    match mode {
        BlendMode::Normal => b,
        BlendMode::Multiply => a * b,
        BlendMode::Additive => (a + b).min(1.0),
        BlendMode::ColorBurn => {
            if b != 0.0 {
                (1.0 - (1.0 - a) / b).max(0.0)
            } else {
                0.0
            }
        }
        BlendMode::ColorDodge => {
            if b != 1.0 {
                (a / (1.0 - b)).min(1.0)
            } else {
                1.0
            }
        }
        BlendMode::Reflect => {
            if b != 1.0 {
                (a * a / (1.0 - b)).min(1.0)
            } else {
                1.0
            }
        }
        BlendMode::Glow => {
            if a != 1.0 {
                (b * b / (1.0 - a)).min(1.0)
            } else {
                1.0
            }
        }
        BlendMode::Overlay => {
            if a < 0.5 {
                2.0 * a * b
            } else {
                1.0 - 2.0 * (1.0 - a) * (1.0 - b)
            }
        }
        BlendMode::Difference => (a - b).abs(),
        BlendMode::Negation => 1.0 - (1.0 - a - b).abs(),
        BlendMode::Lighten => a.max(b),
        BlendMode::Darken => a.min(b),
        BlendMode::Screen => a + b - a * b,
        BlendMode::Xor => {
            let ai = (a * 255.0 + 0.5) as i32;
            let bi = (b * 255.0 + 0.5) as i32;
            ((ai ^ bi) & 0xff) as f32 / 255.0
        }
    }
}

/// Composite `src` over `dst` in place. Both buffers are straight-alpha RGBA8
/// with `width * height` pixels.
pub fn blend_onto(
    dst: &mut Vec<u8>,
    src: &[u8],
    width: u32,
    height: u32,
    opacity: u8,
    mode: BlendMode,
) {
    let count = width as usize * height as usize;
    let op = opacity as f32 / 255.0;
    if op <= 0.0 {
        return;
    }
    for i in 0..count {
        let o = i * 4;
        let b = src[o + 3] as f32 / 255.0 * op;
        if b <= 0.0 {
            continue;
        }
        let a = dst[o + 3] as f32 / 255.0;
        let ab = a * b;

        if mode == BlendMode::Normal && (b >= 1.0 || a <= 0.0) {
            dst[o] = src[o];
            dst[o + 1] = src[o + 1];
            dst[o + 2] = src[o + 2];
            dst[o + 3] = (b * 255.0 + 0.5) as u8;
            continue;
        }

        let mut out = [0f32; 3];
        for c in 0..3 {
            let ca = dst[o + c] as f32 / 255.0;
            let cb = src[o + c] as f32 / 255.0;
            let f = blend_channel(mode, ca, cb);
            out[c] = (a - ab) * ca + (b - ab) * cb + ab * f;
        }
        let alpha = a + b - ab;
        if alpha <= 0.0 {
            continue;
        }
        // The formula above yields premultiplied-ish colour weighting for the
        // F term; divide to keep the buffer straight alpha.
        for c in 0..3 {
            let v = (out[c] / alpha).clamp(0.0, 1.0);
            dst[o + c] = (v * 255.0 + 0.5) as u8;
        }
        dst[o + 3] = (alpha * 255.0 + 0.5) as u8;
    }
}

/// Flatten every visible layer, bottom first, into a new RGBA buffer.
pub fn composite(stack: &LayerStack) -> Vec<u8> {
    let mut out = vec![0u8; crate::document::bytes_for(stack.width, stack.height)];
    for layer in &stack.layers {
        if !layer.visible {
            continue;
        }
        blend_onto(
            &mut out,
            &layer.pixels,
            stack.width,
            stack.height,
            layer.opacity,
            layer.blend,
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Layer;

    #[test]
    fn normal_opaque_replaces() {
        let mut dst = vec![0, 0, 0, 255];
        blend_onto(&mut dst, &[255, 128, 0, 255], 1, 1, 255, BlendMode::Normal);
        assert_eq!(dst, vec![255, 128, 0, 255]);
    }

    #[test]
    fn half_opacity_blends() {
        let mut dst = vec![0, 0, 0, 255];
        blend_onto(&mut dst, &[255, 255, 255, 255], 1, 1, 128, BlendMode::Normal);
        let mid = dst[0];
        assert!((120..=136).contains(&mid), "got {mid}");
    }

    #[test]
    fn multiply_darkens() {
        let mut dst = vec![255, 255, 255, 255];
        blend_onto(&mut dst, &[128, 128, 128, 255], 1, 1, 255, BlendMode::Multiply);
        assert!(dst[0] <= 129, "got {}", dst[0]);
    }

    #[test]
    fn transparent_layer_is_noop() {
        let mut stack = LayerStack::blank(2, 2);
        stack.layers.push(Layer::filled(2, 2, "opaque", [10, 20, 30, 255]));
        stack.layers.insert(0, Layer::empty(2, 2, "empty"));
        let out = composite(&stack);
        assert_eq!(&out[0..4], &[10, 20, 30, 255]);
    }
}
