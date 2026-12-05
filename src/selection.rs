//! Selection masks, always the size of the canvas. `255` means fully selected.

#[derive(Clone, Default)]
pub struct Selection {
    pub width: u32,
    pub height: u32,
    pub mask: Vec<u8>,
    pub active: bool,
    /// Cached pixel-space outline segments `(x0, y0, x1, y1)` for marching ants.
    pub outline: Vec<(f32, f32, f32, f32)>,
}

impl Selection {
    pub fn new(width: u32, height: u32) -> Self {
        Selection {
            width,
            height,
            mask: vec![0; width as usize * height as usize],
            active: false,
            outline: Vec::new(),
        }
    }

    pub fn reset(&mut self, width: u32, height: u32) {
        *self = Selection::new(width, height);
    }

    #[inline]
    pub fn contains(&self, x: u32, y: u32) -> bool {
        if !self.active {
            return true;
        }
        let i = y as usize * self.width as usize + x as usize;
        self.mask.get(i).copied().unwrap_or(0) > 0
    }

    pub fn mask_opt(&self) -> Option<&[u8]> {
        if self.active {
            Some(&self.mask)
        } else {
            None
        }
    }

    pub fn clear(&mut self) {
        self.mask.iter_mut().for_each(|m| *m = 0);
        self.active = false;
        self.outline.clear();
    }

    pub fn select_all(&mut self) {
        self.mask.iter_mut().for_each(|m| *m = 255);
        self.active = true;
        self.rebuild_outline();
    }

    pub fn invert(&mut self) {
        if !self.active {
            self.select_all();
            return;
        }
        self.mask.iter_mut().for_each(|m| *m = 255 - *m);
        self.active = true;
        self.rebuild_outline();
    }

    pub fn set_mask(&mut self, mask: Vec<u8>) {
        if mask.len() != self.mask.len() {
            return;
        }
        self.active = mask.iter().any(|m| *m > 0);
        self.mask = mask;
        self.rebuild_outline();
    }

    pub fn set_rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        let (x0, x1) = (x0.min(x1), x0.max(x1));
        let (y0, y1) = (y0.min(y1), y0.max(y1));
        let ix0 = x0.floor().max(0.0) as i32;
        let iy0 = y0.floor().max(0.0) as i32;
        let ix1 = x1.ceil().min(self.width as f32) as i32;
        let iy1 = y1.ceil().min(self.height as f32) as i32;
        self.mask.iter_mut().for_each(|m| *m = 0);
        if ix1 > ix0 && iy1 > iy0 {
            for y in iy0..iy1 {
                let row = y as usize * self.width as usize;
                for x in ix0..ix1 {
                    self.mask[row + x as usize] = 255;
                }
            }
            self.active = true;
        } else {
            self.active = false;
        }
        self.rebuild_outline();
    }

    pub fn set_ellipse(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        let (x0, x1) = (x0.min(x1), x0.max(x1));
        let (y0, y1) = (y0.min(y1), y0.max(y1));
        let rx = (x1 - x0) * 0.5;
        let ry = (y1 - y0) * 0.5;
        self.mask.iter_mut().for_each(|m| *m = 0);
        if rx < 0.5 || ry < 0.5 {
            self.active = false;
            self.outline.clear();
            return;
        }
        let cx = x0 + rx;
        let cy = y0 + ry;
        let ix0 = x0.floor().max(0.0) as i32;
        let iy0 = y0.floor().max(0.0) as i32;
        let ix1 = x1.ceil().min(self.width as f32) as i32;
        let iy1 = y1.ceil().min(self.height as f32) as i32;
        for y in iy0..iy1 {
            for x in ix0..ix1 {
                let dx = (x as f32 + 0.5 - cx) / rx;
                let dy = (y as f32 + 0.5 - cy) / ry;
                if dx * dx + dy * dy <= 1.0 {
                    let row = y as usize * self.width as usize;
                    self.mask[row + x as usize] = 255;
                }
            }
        }
        self.active = true;
        self.rebuild_outline();
    }

    /// Even-odd fill of a closed polygon, used by the lasso.
    pub fn set_polygon(&mut self, points: &[(f32, f32)]) {
        self.mask.iter_mut().for_each(|m| *m = 0);
        if points.len() < 3 {
            self.active = false;
            self.outline.clear();
            return;
        }
        let mut min_y = f32::MAX;
        let mut max_y = f32::MIN;
        for p in points {
            min_y = min_y.min(p.1);
            max_y = max_y.max(p.1);
        }
        let y_start = min_y.floor().max(0.0) as i32;
        let y_end = max_y.ceil().min(self.height as f32) as i32;
        for y in y_start..y_end {
            let scan_y = y as f32 + 0.5;
            let mut xs: Vec<f32> = Vec::new();
            for i in 0..points.len() {
                let (x0, y0) = points[i];
                let (x1, y1) = points[(i + 1) % points.len()];
                if (y0 <= scan_y && y1 > scan_y) || (y1 <= scan_y && y0 > scan_y) {
                    let t = (scan_y - y0) / (y1 - y0);
                    xs.push(x0 + t * (x1 - x0));
                }
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let row = y as usize * self.width as usize;
            for pair in xs.chunks_exact(2) {
                let xa = pair[0].max(0.0).min(self.width as f32) as i32;
                let xb = pair[1].max(0.0).min(self.width as f32) as i32;
                for x in xa..xb {
                    self.mask[row + x as usize] = 255;
                }
            }
        }
        self.active = true;
        self.rebuild_outline();
    }

    pub fn bounds(&self) -> Option<(i32, i32, i32, i32)> {
        if !self.active {
            return None;
        }
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for y in 0..self.height as usize {
            let row = y * self.width as usize;
            for x in 0..self.width as usize {
                if self.mask[row + x] > 0 {
                    min_x = min_x.min(x as i32);
                    max_x = max_x.max(x as i32);
                    min_y = min_y.min(y as i32);
                    max_y = max_y.max(y as i32);
                }
            }
        }
        if min_x > max_x {
            None
        } else {
            Some((min_x, min_y, max_x + 1 - min_x, max_y + 1 - min_y))
        }
    }

    pub fn translate(&mut self, dx: i32, dy: i32) {
        if !self.active {
            return;
        }
        let mut next = vec![0u8; self.mask.len()];
        for y in 0..self.height {
            let sy = y as i32 - dy;
            if sy < 0 || sy >= self.height as i32 {
                continue;
            }
            for x in 0..self.width {
                let sx = x as i32 - dx;
                if sx < 0 || sx >= self.width as i32 {
                    continue;
                }
                let v = self.mask[sy as usize * self.width as usize + sx as usize];
                if v > 0 {
                    next[y as usize * self.width as usize + x as usize] = v;
                }
            }
        }
        self.mask = next;
        self.rebuild_outline();
    }

    /// Build horizontal and vertical outline runs; merges collinear edges so the
    /// marching-ants layer stays cheap.
    pub fn rebuild_outline(&mut self) {
        self.outline.clear();
        if !self.active {
            return;
        }
        let w = self.width as i32;
        let h = self.height as i32;
        let sel = |x: i32, y: i32| -> bool {
            if x < 0 || y < 0 || x >= w || y >= h {
                false
            } else {
                self.mask[y as usize * w as usize + x as usize] > 0
            }
        };

        // Horizontal edges (top and bottom of selected runs).
        for y in 0..h {
            let mut run: Option<(i32, bool)> = None;
            for x in 0..=w {
                let top = x < w && sel(x, y) && !sel(x, y - 1);
                let bottom = x < w && sel(x, y) && !sel(x, y + 1);
                let kind = if top {
                    Some(true)
                } else if bottom {
                    Some(false)
                } else {
                    None
                };
                if let Some((start, k)) = run {
                    if kind != Some(k) {
                        let yy = if k { y } else { y + 1 } as f32;
                        self.outline.push((start as f32, yy, x as f32, yy));
                        run = None;
                    }
                }
                if run.is_none() {
                    if let Some(k) = kind {
                        run = Some((x, k));
                    }
                }
            }
        }

        // Vertical edges.
        for x in 0..w {
            let mut run: Option<(i32, bool)> = None;
            for y in 0..=h {
                let left = y < h && sel(x, y) && !sel(x - 1, y);
                let right = y < h && sel(x, y) && !sel(x + 1, y);
                let kind = if left {
                    Some(true)
                } else if right {
                    Some(false)
                } else {
                    None
                };
                if let Some((start, k)) = run {
                    if kind != Some(k) {
                        let xx = if k { x } else { x + 1 } as f32;
                        self.outline.push((xx, start as f32, xx, y as f32));
                        run = None;
                    }
                }
                if run.is_none() {
                    if let Some(k) = kind {
                        run = Some((y, k));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_selection_and_invert() {
        let mut sel = Selection::new(10, 10);
        assert!(sel.contains(0, 0));
        sel.set_rect(2.0, 2.0, 5.0, 5.0);
        assert!(sel.contains(2, 2));
        assert!(!sel.contains(0, 0));
        assert_eq!(sel.bounds(), Some((2, 2, 3, 3)));
        sel.invert();
        assert!(sel.contains(0, 0));
        assert!(!sel.contains(3, 3));
    }

    #[test]
    fn polygon_selects_center() {
        let mut sel = Selection::new(20, 20);
        sel.set_polygon(&[(4.0, 4.0), (16.0, 4.0), (16.0, 16.0), (4.0, 16.0)]);
        assert!(sel.contains(10, 10));
        assert!(!sel.contains(1, 1));
    }
}
