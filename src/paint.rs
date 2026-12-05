//! Painting kernels. Every function works on a straight-alpha RGBA8 buffer of
//! `width * height * 4` bytes and honours an optional selection mask.

pub type Rgba = [u8; 4];

#[inline]
pub fn mask_cov(mask: Option<&[u8]>, index: usize) -> f32 {
    match mask {
        None => 1.0,
        Some(m) => m.get(index).copied().unwrap_or(0) as f32 / 255.0,
    }
}

/// Straight-alpha source-over of `src` with `coverage`, no selection mask.
#[inline]
pub fn over_pixel(dst: &mut [u8], src: Rgba, coverage: f32) {
    if coverage <= 0.0 {
        return;
    }
    let sa = src[3] as f32 / 255.0 * coverage.clamp(0.0, 1.0);
    if sa <= 0.0 {
        return;
    }
    let da = dst[3] as f32 / 255.0;
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 0.0 {
        dst[3] = 0;
        return;
    }
    for c in 0..3 {
        let value = (src[c] as f32 / 255.0 * sa + dst[c] as f32 / 255.0 * da * (1.0 - sa)) / out_a;
        dst[c] = (value * 255.0 + 0.5) as u8;
    }
    dst[3] = (out_a * 255.0 + 0.5) as u8;
}

#[inline]
fn erase_pixel(dst: &mut [u8], coverage: f32) {
    if coverage <= 0.0 {
        return;
    }
    let a = dst[3] as f32 * (1.0 - coverage.clamp(0.0, 1.0));
    dst[3] = a.round().max(0.0) as u8;
}

#[allow(clippy::too_many_arguments)]
pub fn stamp(
    buf: &mut [u8],
    width: u32,
    height: u32,
    cx: f32,
    cy: f32,
    radius: f32,
    hardness: f32,
    color: Rgba,
    flow: f32,
    mask: Option<&[u8]>,
    erase: bool,
    antialias: bool,
) {
    let radius = radius.max(0.5);
    let edge = (radius * (1.0 - hardness.clamp(0.0, 1.0))).max(0.6);
    let x0 = ((cx - radius - 1.0).floor().max(0.0)) as i32;
    let y0 = ((cy - radius - 1.0).floor().max(0.0)) as i32;
    let x1 = ((cx + radius + 1.0).ceil().min(width as f32)) as i32;
    let y1 = ((cy + radius + 1.0).ceil().min(height as f32)) as i32;
    for y in y0..y1 {
        for x in x0..x1 {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > radius + 1.0 {
                continue;
            }
            let cov = if antialias {
                ((radius - dist) / edge).clamp(0.0, 1.0)
            } else if dist <= radius {
                1.0
            } else {
                0.0
            };
            if cov <= 0.0 {
                continue;
            }
            let index = y as usize * width as usize + x as usize;
            let cov = cov * mask_cov(mask, index) * flow;
            let o = index * 4;
            if erase {
                erase_pixel(&mut buf[o..o + 4], cov);
            } else {
                over_pixel(&mut buf[o..o + 4], color, cov);
            }
        }
    }
}

/// Stamp along a segment, spacing stamps by a fraction of the radius.
#[allow(clippy::too_many_arguments)]
pub fn stamp_line(
    buf: &mut [u8],
    width: u32,
    height: u32,
    from: (f32, f32),
    to: (f32, f32),
    radius: f32,
    hardness: f32,
    color: Rgba,
    flow: f32,
    mask: Option<&[u8]>,
    erase: bool,
    antialias: bool,
) {
    let dx = to.0 - from.0;
    let dy = to.1 - from.1;
    let dist = (dx * dx + dy * dy).sqrt();
    let spacing = (radius * 0.35).max(0.6);
    let steps = (dist / spacing).ceil().max(1.0) as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        stamp(
            buf,
            width,
            height,
            from.0 + dx * t,
            from.1 + dy * t,
            radius,
            hardness,
            color,
            flow,
            mask,
            erase,
            antialias,
        );
    }
}

/// Scanline flood fill. Returns true if anything was filled.
#[allow(clippy::too_many_arguments)]
pub fn flood_fill(
    buf: &mut [u8],
    width: u32,
    height: u32,
    start: (i32, i32),
    tolerance: u8,
    color: Rgba,
    mask: Option<&[u8]>,
) -> bool {
    let (sx, sy) = start;
    if sx < 0 || sy < 0 || sx >= width as i32 || sy >= height as i32 {
        return false;
    }
    let index = |x: i32, y: i32| y as usize * width as usize + x as usize;
    let seed = index(sx, sy) * 4;
    let target: Rgba = [buf[seed], buf[seed + 1], buf[seed + 2], buf[seed + 3]];
    let tol = tolerance as i32;
    let matches = |px: &[u8]| -> bool {
        let dr = (px[0] as i32 - target[0] as i32).abs();
        let dg = (px[1] as i32 - target[1] as i32).abs();
        let db = (px[2] as i32 - target[2] as i32).abs();
        let da = (px[3] as i32 - target[3] as i32).abs();
        dr.max(dg).max(db).max(da) <= tol
    };
    let allowed = |i: usize| mask_cov(mask, i) > 0.0;
    let mut visited = vec![false; width as usize * height as usize];
    let mut stack = vec![(sx, sy)];
    let mut painted = false;
    while let Some((x, y)) = stack.pop() {
        let mut left = x;
        while left >= 0 && !visited[index(left, y)] && allowed(index(left, y)) {
            let o = index(left, y) * 4;
            if !matches(&buf[o..o + 4]) {
                break;
            }
            left -= 1;
        }
        left += 1;
        let mut span_up = false;
        let mut span_down = false;
        let mut cx = left;
        while cx < width as i32 && !visited[index(cx, y)] && allowed(index(cx, y)) {
            let i = index(cx, y);
            let o = i * 4;
            if !matches(&buf[o..o + 4]) {
                break;
            }
            visited[i] = true;
            let cov = mask_cov(mask, i);
            over_pixel(&mut buf[o..o + 4], color, cov);
            painted = true;
            if y > 0 {
                let up = index(cx, y - 1);
                if !visited[up] && allowed(up) {
                    let uo = up * 4;
                    if matches(&buf[uo..uo + 4]) {
                        if !span_up {
                            stack.push((cx, y - 1));
                            span_up = true;
                        }
                    } else {
                        span_up = false;
                    }
                }
            }
            if y + 1 < height as i32 {
                let dn = index(cx, y + 1);
                if !visited[dn] && allowed(dn) {
                    let dno = dn * 4;
                    if matches(&buf[dno..dno + 4]) {
                        if !span_down {
                            stack.push((cx, y + 1));
                            span_down = true;
                        }
                    } else {
                        span_down = false;
                    }
                }
            }
            cx += 1;
        }
    }
    painted
}

/// Magic wand: returns a selection mask of the region around `start`.
pub fn magic_wand(
    buf: &[u8],
    width: u32,
    height: u32,
    start: (i32, i32),
    tolerance: u8,
) -> Vec<u8> {
    let mut mask = vec![0u8; width as usize * height as usize];
    let (sx, sy) = start;
    if sx < 0 || sy < 0 || sx >= width as i32 || sy >= height as i32 {
        return mask;
    }
    let index = |x: i32, y: i32| y as usize * width as usize + x as usize;
    let seed = index(sx, sy) * 4;
    let target: Rgba = [buf[seed], buf[seed + 1], buf[seed + 2], buf[seed + 3]];
    let tol = tolerance as i32;
    let matches = |i: usize| -> bool {
        let o = i * 4;
        let dr = (buf[o] as i32 - target[0] as i32).abs();
        let dg = (buf[o + 1] as i32 - target[1] as i32).abs();
        let db = (buf[o + 2] as i32 - target[2] as i32).abs();
        let da = (buf[o + 3] as i32 - target[3] as i32).abs();
        dr.max(dg).max(db).max(da) <= tol
    };
    let mut stack = vec![(sx, sy)];
    while let Some((x, y)) = stack.pop() {
        let i = index(x, y);
        if mask[i] > 0 || !matches(i) {
            continue;
        }
        mask[i] = 255;
        if x > 0 {
            stack.push((x - 1, y));
        }
        if y > 0 {
            stack.push((x, y - 1));
        }
        if x + 1 < width as i32 {
            stack.push((x + 1, y));
        }
        if y + 1 < height as i32 {
            stack.push((x, y + 1));
        }
    }
    mask
}

/// Linear gradient between two colours.
#[allow(clippy::too_many_arguments)]
pub fn gradient(
    buf: &mut [u8],
    width: u32,
    height: u32,
    from: (f32, f32),
    to: (f32, f32),
    a: Rgba,
    b: Rgba,
    mask: Option<&[u8]>,
) {
    let dx = to.0 - from.0;
    let dy = to.1 - from.1;
    let len_sq = dx * dx + dy * dy;
    if len_sq < 0.0001 {
        return;
    }
    for y in 0..height {
        for x in 0..width {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let t = (((px - from.0) * dx + (py - from.1) * dy) / len_sq).clamp(0.0, 1.0);
            let mut color = [0u8; 4];
            for c in 0..4 {
                color[c] = (a[c] as f32 + (b[c] as f32 - a[c] as f32) * t).round() as u8;
            }
            let i = y as usize * width as usize + x as usize;
            let cov = mask_cov(mask, i);
            over_pixel(&mut buf[i * 4..i * 4 + 4], color, cov);
        }
    }
}

#[inline]
fn dist_to_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let vx = bx - ax;
    let vy = by - ay;
    let wx = px - ax;
    let wy = py - ay;
    let len_sq = vx * vx + vy * vy;
    let t = if len_sq <= f32::EPSILON {
        0.0
    } else {
        ((wx * vx + wy * vy) / len_sq).clamp(0.0, 1.0)
    };
    let cx = ax + vx * t;
    let cy = ay + vy * t;
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}

#[allow(clippy::too_many_arguments)]
pub fn stroke_line(
    buf: &mut [u8],
    width: u32,
    height: u32,
    a: (f32, f32),
    b: (f32, f32),
    line_width: f32,
    color: Rgba,
    mask: Option<&[u8]>,
    antialias: bool,
) {
    let radius = (line_width * 0.5).max(0.5);
    let pad = radius + 1.5;
    let x0 = (a.0.min(b.0) - pad).floor().max(0.0) as i32;
    let y0 = (a.1.min(b.1) - pad).floor().max(0.0) as i32;
    let x1 = (a.0.max(b.0) + pad).ceil().min(width as f32) as i32;
    let y1 = (a.1.max(b.1) + pad).ceil().min(height as f32) as i32;
    for y in y0..y1 {
        for x in x0..x1 {
            let d = dist_to_segment(x as f32 + 0.5, y as f32 + 0.5, a.0, a.1, b.0, b.1);
            let cov = if antialias {
                (radius + 0.5 - d).clamp(0.0, 1.0)
            } else if d <= radius {
                1.0
            } else {
                0.0
            };
            if cov > 0.0 {
                let i = y as usize * width as usize + x as usize;
                let cov = cov * mask_cov(mask, i);
                over_pixel(&mut buf[i * 4..i * 4 + 4], color, cov);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn fill_rect(
    buf: &mut [u8],
    width: u32,
    height: u32,
    a: (f32, f32),
    b: (f32, f32),
    outline: bool,
    stroke: f32,
    color: Rgba,
    mask: Option<&[u8]>,
) {
    if outline {
        let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
        let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
        stroke_line(buf, width, height, (x0, y0), (x1, y0), stroke, color, mask, true);
        stroke_line(buf, width, height, (x1, y0), (x1, y1), stroke, color, mask, true);
        stroke_line(buf, width, height, (x1, y1), (x0, y1), stroke, color, mask, true);
        stroke_line(buf, width, height, (x0, y1), (x0, y0), stroke, color, mask, true);
        return;
    }
    let x0 = a.0.min(b.0).floor().max(0.0) as i32;
    let y0 = a.1.min(b.1).floor().max(0.0) as i32;
    let x1 = a.0.max(b.0).ceil().min(width as f32) as i32;
    let y1 = a.1.max(b.1).ceil().min(height as f32) as i32;
    for y in y0..y1 {
        for x in x0..x1 {
            let i = y as usize * width as usize + x as usize;
            let cov = mask_cov(mask, i);
            over_pixel(&mut buf[i * 4..i * 4 + 4], color, cov);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn fill_ellipse(
    buf: &mut [u8],
    width: u32,
    height: u32,
    a: (f32, f32),
    b: (f32, f32),
    outline: bool,
    stroke: f32,
    color: Rgba,
    mask: Option<&[u8]>,
) {
    let cx = (a.0 + b.0) * 0.5;
    let cy = (a.1 + b.1) * 0.5;
    let rx = ((a.0 - b.0) * 0.5).abs();
    let ry = ((a.1 - b.1) * 0.5).abs();
    if rx < 0.5 || ry < 0.5 {
        return;
    }
    let pad = if outline { stroke * 0.5 + 1.5 } else { 1.5 };
    let x0 = (cx - rx - pad).floor().max(0.0) as i32;
    let y0 = (cy - ry - pad).floor().max(0.0) as i32;
    let x1 = (cx + rx + pad).ceil().min(width as f32) as i32;
    let y1 = (cy + ry + pad).ceil().min(height as f32) as i32;
    let half_stroke = (stroke * 0.5).max(0.5);
    for y in y0..y1 {
        for x in x0..x1 {
            // 3x3 supersampling gives clean edges without a full rasteriser.
            let mut hits = 0;
            for sy in 0..3 {
                for sx in 0..3 {
                    let px = x as f32 + (sx as f32 + 0.5) / 3.0;
                    let py = y as f32 + (sy as f32 + 0.5) / 3.0;
                    let nx = (px - cx) / rx;
                    let ny = (py - cy) / ry;
                    let r = (nx * nx + ny * ny).sqrt();
                    let inside = r <= 1.0;
                    let on_edge = if outline {
                        (r - 1.0).abs() * rx.min(ry) <= half_stroke
                    } else {
                        false
                    };
                    if inside && !outline || on_edge {
                        hits += 1;
                    }
                }
            }
            if hits > 0 {
                let i = y as usize * width as usize + x as usize;
                let cov = hits as f32 / 9.0 * mask_cov(mask, i);
                over_pixel(&mut buf[i * 4..i * 4 + 4], color, cov);
            }
        }
    }
}

pub fn invert_colors(buf: &mut [u8], mask: Option<&[u8]>) {
    let count = buf.len() / 4;
    for i in 0..count {
        if mask_cov(mask, i) > 0.0 {
            let o = i * 4;
            buf[o] = 255 - buf[o];
            buf[o + 1] = 255 - buf[o + 1];
            buf[o + 2] = 255 - buf[o + 2];
        }
    }
}

pub fn desaturate(buf: &mut [u8], mask: Option<&[u8]>) {
    let count = buf.len() / 4;
    for i in 0..count {
        if mask_cov(mask, i) > 0.0 {
            let o = i * 4;
            let luma = (0.299 * buf[o] as f32 + 0.587 * buf[o + 1] as f32 + 0.114 * buf[o + 2] as f32)
                .round() as u8;
            buf[o] = luma;
            buf[o + 1] = luma;
            buf[o + 2] = luma;
        }
    }
}

/// `brightness` in -100..=100, `contrast` in -100..=100.
pub fn brightness_contrast(buf: &mut [u8], mask: Option<&[u8]>, brightness: f32, contrast: f32) {
    let b = brightness / 100.0;
    let c = (contrast / 100.0).clamp(-0.99, 0.99);
    let factor = (1.0 + c) / (1.0 - c);
    let count = buf.len() / 4;
    for i in 0..count {
        if mask_cov(mask, i) > 0.0 {
            let o = i * 4;
            for k in 0..3 {
                let v = buf[o + k] as f32 / 255.0;
                let v = (v + b - 0.5) * factor + 0.5;
                buf[o + k] = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }
    }
}

fn premultiply(buf: &[u8]) -> Vec<f32> {
    let count = buf.len() / 4;
    let mut out = vec![0f32; count * 4];
    for i in 0..count {
        let a = buf[i * 4 + 3] as f32 / 255.0;
        for c in 0..3 {
            out[i * 4 + c] = buf[i * 4 + c] as f32 * a;
        }
        out[i * 4 + 3] = a * 255.0;
    }
    out
}

fn unpremultiply(data: &[f32]) -> Vec<u8> {
    let count = data.len() / 4;
    let mut out = vec![0u8; data.len()];
    for i in 0..count {
        let a = data[i * 4 + 3];
        if a <= 0.0 {
            continue;
        }
        let af = a / 255.0;
        for c in 0..3 {
            out[i * 4 + c] = (data[i * 4 + c] / af).clamp(0.0, 255.0).round() as u8;
        }
        out[i * 4 + 3] = a.round().clamp(0.0, 255.0) as u8;
    }
    out
}

/// Three box passes approximate a Gaussian closely enough for editing.
pub fn gaussian_blur(buf: &mut [u8], width: u32, height: u32, radius: u32) {
    if radius == 0 {
        return;
    }
    let r = radius.min(200) as i32;
    let mut data = premultiply(buf);
    let w = width as usize;
    let h = height as usize;
    let mut tmp = vec![0f32; data.len()];
    for _ in 0..3 {
        // horizontal
        for y in 0..h {
            for x in 0..w {
                let mut acc = [0f32; 4];
                let mut n = 0f32;
                for dx in -r..=r {
                    let sx = x as i32 + dx;
                    if sx < 0 || sx >= w as i32 {
                        continue;
                    }
                    let o = (y * w + sx as usize) * 4;
                    for c in 0..4 {
                        acc[c] += data[o + c];
                    }
                    n += 1.0;
                }
                let o = (y * w + x) * 4;
                for c in 0..4 {
                    tmp[o + c] = acc[c] / n;
                }
            }
        }
        // vertical
        for y in 0..h {
            for x in 0..w {
                let mut acc = [0f32; 4];
                let mut n = 0f32;
                for dy in -r..=r {
                    let sy = y as i32 + dy;
                    if sy < 0 || sy >= h as i32 {
                        continue;
                    }
                    let o = (sy as usize * w + x) * 4;
                    for c in 0..4 {
                        acc[c] += tmp[o + c];
                    }
                    n += 1.0;
                }
                let o = (y * w + x) * 4;
                for c in 0..4 {
                    data[o + c] = acc[c] / n;
                }
            }
        }
    }
    buf.copy_from_slice(&unpremultiply(&data));
}

pub fn sharpen(buf: &mut [u8], width: u32, height: u32, amount: f32) {
    let original = buf.to_vec();
    let mut blurred = original.clone();
    gaussian_blur(&mut blurred, width, height, 1);
    for i in 0..buf.len() {
        let v = original[i] as f32 + (original[i] as f32 - blurred[i] as f32) * amount;
        buf[i] = v.clamp(0.0, 255.0) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stamp_paints_center() {
        let mut buf = vec![0u8; 32 * 32 * 4];
        stamp(&mut buf, 32, 32, 16.0, 16.0, 4.0, 1.0, [255, 0, 0, 255], 1.0, None, false, true);
        let center = (16 * 32 + 16) * 4;
        assert_eq!(&buf[center..center + 4], &[255, 0, 0, 255]);
        assert_eq!(buf[0], 0);
    }

    #[test]
    fn flood_fill_fills_uniform_area() {
        let mut buf = vec![255u8; 16 * 16 * 4];
        let filled = flood_fill(&mut buf, 16, 16, (8, 8), 0, [0, 0, 255, 255], None);
        assert!(filled);
        assert_eq!(&buf[0..4], &[0, 0, 255, 255]);
    }

    #[test]
    fn flood_fill_respects_mask() {
        let mut buf = vec![255u8; 8 * 8 * 4];
        let mut mask = vec![0u8; 64];
        for y in 0..4 {
            for x in 0..8 {
                mask[y * 8 + x] = 255;
            }
        }
        flood_fill(&mut buf, 8, 8, (1, 1), 0, [0, 0, 0, 255], Some(&mask));
        assert_eq!(&buf[0..4], &[0, 0, 0, 255]);
        let bottom = (7 * 8 + 1) * 4;
        assert_eq!(&buf[bottom..bottom + 4], &[255, 255, 255, 255]);
    }

    #[test]
    fn magic_wand_selects_matching_region() {
        let mut buf = vec![0u8; 8 * 8 * 4];
        let o = (0 * 8 + 0) * 4;
        buf[o..o + 4].copy_from_slice(&[255, 255, 255, 255]);
        let mask = magic_wand(&buf, 8, 8, (0, 0), 0);
        assert_eq!(mask[0], 255);
        assert_eq!(mask[1], 0);
    }

    #[test]
    fn blur_spreads_a_dot() {
        let mut buf = vec![0u8; 16 * 16 * 4];
        let c = (8 * 16 + 8) * 4;
        buf[c..c + 4].copy_from_slice(&[255, 255, 255, 255]);
        gaussian_blur(&mut buf, 16, 16, 2);
        let near = (8 * 16 + 9) * 4;
        assert!(buf[near + 3] > 0);
    }
}
