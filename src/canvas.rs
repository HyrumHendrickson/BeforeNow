//! A small pixel canvas for painting sprites and room backgrounds at art resolution.
//!
//! One art pixel is a 2x2 block on the 1920x1080 render target, the same size as the hero's pixels, so
//! everything in the world shares one pixel grid. Nothing here touches the GPU, which keeps it testable.

#![allow(clippy::too_many_arguments)]

pub type Rgb = [u8; 3];

pub fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h =
        (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA6B) ^ seed.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// Random number in 0..1 for a lattice point.
pub fn rnd(x: i32, y: i32, seed: u32) -> f32 {
    (hash(x, y, seed) & 0xFFFF) as f32 / 65535.0
}

/// Smooth value noise in 0..1.
pub fn vnoise(x: f32, y: f32, seed: u32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (ix, iy) = (x0 as i32, y0 as i32);
    let a = rnd(ix, iy, seed);
    let b = rnd(ix + 1, iy, seed);
    let c = rnd(ix, iy + 1, seed);
    let d = rnd(ix + 1, iy + 1, seed);
    let top = a + (b - a) * sx;
    let bot = c + (d - c) * sx;
    top + (bot - top) * sy
}

/// Three octaves of value noise, roughly 0..1, with features about `scale` pixels wide.
pub fn fbm(x: f32, y: f32, scale: f32, seed: u32) -> f32 {
    0.50 * vnoise(x / scale, y / scale, seed)
        + 0.32 * vnoise(x / (scale * 0.28), y / (scale * 0.28), seed + 1)
        + 0.18 * vnoise(x / (scale * 0.1), y / (scale * 0.1), seed + 2)
}

pub const BAYER: [[f32; 4]; 4] = [
    [0.0 / 16.0, 8.0 / 16.0, 2.0 / 16.0, 10.0 / 16.0],
    [12.0 / 16.0, 4.0 / 16.0, 14.0 / 16.0, 6.0 / 16.0],
    [3.0 / 16.0, 11.0 / 16.0, 1.0 / 16.0, 9.0 / 16.0],
    [15.0 / 16.0, 7.0 / 16.0, 13.0 / 16.0, 5.0 / 16.0],
];

/// Ordered-dither threshold for a pixel, centred on zero.
pub fn dither(x: i32, y: i32) -> f32 {
    BAYER[(y & 3) as usize][(x & 3) as usize] - 0.5
}

pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
}

pub fn shade(c: Rgb, k: f32) -> Rgb {
    c.map(|v| (v as f32 * k).clamp(0.0, 255.0) as u8)
}

/// Four tones from one colour: darkest, shadow, base, light. Shadows lean cool and lights lean warm.
pub fn ramp(c: Rgb) -> [Rgb; 4] {
    [
        shade(mix(c, [14, 16, 44], 0.45), 0.68),
        shade(mix(c, [30, 30, 72], 0.20), 0.86),
        c,
        shade(mix(c, [255, 240, 190], 0.20), 1.02),
    ]
}

/// The final colour grade of the world: a little more saturation and a little less brightness than the raw
/// palettes, so colours read rich instead of washed out.
pub const GRADE_SATURATION: f32 = 1.3;
pub const GRADE_BRIGHTNESS: f32 = 0.95;

pub fn grade(c: Rgb) -> Rgb {
    let l = 0.3 * c[0] as f32 + 0.59 * c[1] as f32 + 0.11 * c[2] as f32;
    // vibrance: dull colours gain more saturation than ones that are already rich
    let (hi, lo) = (c[0].max(c[1]).max(c[2]) as f32, c[0].min(c[1]).min(c[2]) as f32);
    let sat = GRADE_SATURATION + (1.0 - (hi - lo) / hi.max(1.0)) * 0.55;
    c.map(|v| {
        let v = l + (v as f32 - l) * sat;
        // a gentle S-curve deepens the shadows a touch more than the lights
        let n = (v / 255.0).clamp(0.0, 1.0);
        let curved = n + (n * n * (3.0 - 2.0 * n) - n) * 0.32;
        (curved * 255.0 * GRADE_BRIGHTNESS).clamp(0.0, 255.0) as u8
    })
}

#[derive(Clone)]
pub struct Cv {
    pub w: i32,
    pub h: i32,
    pub px: Vec<[u8; 4]>,
}

impl Cv {
    pub fn new(w: i32, h: i32) -> Cv {
        Cv { w, h, px: vec![[0; 4]; (w * h) as usize] }
    }

    pub fn filled(w: i32, h: i32, c: Rgb) -> Cv {
        Cv { w, h, px: vec![[c[0], c[1], c[2], 255]; (w * h) as usize] }
    }

    fn inside(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h
    }

    pub fn set(&mut self, x: i32, y: i32, c: Rgb) {
        if self.inside(x, y) {
            self.px[(y * self.w + x) as usize] = [c[0], c[1], c[2], 255];
        }
    }

    pub fn clear(&mut self, x: i32, y: i32) {
        if self.inside(x, y) {
            self.px[(y * self.w + x) as usize] = [0; 4];
        }
    }

    pub fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        if !self.inside(x, y) {
            return None;
        }
        let p = self.px[(y * self.w + x) as usize];
        (p[3] > 0).then_some([p[0], p[1], p[2]])
    }

    pub fn opaque(&self, x: i32, y: i32) -> bool {
        self.get(x, y).is_some()
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }

    /// Fill a rectangle with a four-tone bevel: lit top and left edges, shadowed bottom and right edges.
    pub fn bevel(&mut self, x: i32, y: i32, w: i32, h: i32, pal: &[Rgb; 4]) {
        self.rect(x, y, w, h, pal[2]);
        self.rect(x, y, w, 1, pal[3]);
        self.rect(x, y, 1, h, pal[3]);
        self.rect(x, y + h - 1, w, 1, pal[1]);
        self.rect(x + w - 1, y, 1, h, pal[1]);
    }

    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Rgb) {
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
        let (mut x, mut y, mut err) = (x0, y0, dx + dy);
        loop {
            self.set(x, y, c);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    /// A line with a round-ish brush `t` pixels thick.
    pub fn thick(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, t0: f32, t1: f32, c: Rgb) {
        let n = ((x1 - x0).abs().max((y1 - y0).abs()) * 1.5).ceil().max(1.0) as i32;
        for i in 0..=n {
            let k = i as f32 / n as f32;
            let (x, y, t) = (x0 + (x1 - x0) * k, y0 + (y1 - y0) * k, t0 + (t1 - t0) * k);
            let r = (t / 2.0).max(0.5);
            for yy in (y - r).floor() as i32..=(y + r).ceil() as i32 {
                for xx in (x - r).floor() as i32..=(x + r).ceil() as i32 {
                    let (dx, dy) = (xx as f32 + 0.5 - x, yy as f32 + 0.5 - y);
                    if dx * dx + dy * dy <= r * r + 0.3 {
                        self.set(xx, yy, c);
                    }
                }
            }
        }
    }

    /// Fill a convex or concave polygon with an even-odd scanline fill.
    pub fn poly(&mut self, pts: &[(f32, f32)], c: Rgb) {
        self.poly_with(pts, |_, _| c);
    }

    pub fn poly_with(&mut self, pts: &[(f32, f32)], f: impl Fn(i32, i32) -> Rgb) {
        let ymin = pts.iter().map(|p| p.1).fold(f32::MAX, f32::min).floor() as i32;
        let ymax = pts.iter().map(|p| p.1).fold(f32::MIN, f32::max).ceil() as i32;
        for y in ymin..=ymax {
            let yc = y as f32 + 0.5;
            let mut xs = Vec::new();
            for i in 0..pts.len() {
                let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                if (a.1 <= yc && b.1 > yc) || (b.1 <= yc && a.1 > yc) {
                    xs.push(a.0 + (yc - a.1) / (b.1 - a.1) * (b.0 - a.0));
                }
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            for pair in xs.chunks(2) {
                if pair.len() == 2 {
                    for x in (pair[0] - 0.5).round() as i32..(pair[1] - 0.5).round() as i32 + 1 {
                        if x as f32 + 0.5 >= pair[0] - 0.01 && (x as f32 + 0.5) < pair[1] + 0.01 {
                            self.set(x, y, f(x, y));
                        }
                    }
                }
            }
        }
    }

    /// A plain ellipse.
    pub fn ell(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Rgb) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
                if dx * dx + dy * dy <= 1.0 {
                    self.set(x, y, c);
                }
            }
        }
    }

    /// A rounded, shaded lump lit from the upper left, with a ragged edge of `rag` (about 0.05..0.2).
    pub fn blob(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, pal: &[Rgb; 4], seed: u32, rag: f32) {
        let (p1, p2) = (rnd(1, 1, seed) * std::f32::consts::TAU, rnd(2, 2, seed) * std::f32::consts::TAU);
        for y in (cy - ry * 1.3).floor() as i32..=(cy + ry * 1.3).ceil() as i32 {
            for x in (cx - rx * 1.3).floor() as i32..=(cx + rx * 1.3).ceil() as i32 {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
                let r = (dx * dx + dy * dy).sqrt();
                let a = dy.atan2(dx);
                let edge = 1.0 + rag * ((a * 3.0 + p1).sin() * 0.55 + (a * 7.0 + p2).sin() * 0.45);
                if r > edge {
                    continue;
                }
                let s = (dx * 0.6 + dy * 0.8) * 0.5 + r * 0.55 + dither(x, y) * 0.16;
                let tone = if s < 0.05 {
                    3
                } else if s < 0.5 {
                    2
                } else if s < 0.85 {
                    1
                } else {
                    0
                };
                self.set(x, y, pal[tone]);
            }
        }
    }

    /// Small clumps of light and dark leaf pixels scattered over what is already painted.
    pub fn leaves(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, pal: &[Rgb; 4], n: i32, seed: u32) {
        for i in 0..n {
            let a = rnd(i, 1, seed) * std::f32::consts::TAU;
            let r = rnd(i, 2, seed).sqrt() * 0.9;
            let (x, y) = ((cx + a.cos() * r * rx) as i32, (cy + a.sin() * r * ry) as i32);
            if !self.opaque(x, y) {
                continue;
            }
            let light = rnd(i, 3, seed) < 0.55;
            if light {
                self.set(x, y, pal[3]);
                self.set(x + 1, y, pal[3]);
                self.set(x, y + 1, pal[2]);
            } else {
                self.set(x, y, pal[1]);
                self.set(x - 1, y, pal[1]);
                self.set(x, y - 1, pal[0]);
            }
        }
    }

    /// Draw `other` with its top-left corner at (x, y); transparent pixels are skipped.
    #[cfg(test)]
    pub fn blit(&mut self, other: &Cv, x: i32, y: i32) {
        for oy in 0..other.h {
            for ox in 0..other.w {
                let p = other.px[(oy * other.w + ox) as usize];
                if p[3] > 0 {
                    self.set(x + ox, y + oy, [p[0], p[1], p[2]]);
                }
            }
        }
    }

    /// Add a dark one-pixel outline around everything painted, coloured from the pixel it surrounds.
    pub fn outline(&mut self, dark: f32) {
        let mut add = Vec::new();
        for y in -1..=self.h {
            for x in -1..=self.w {
                if self.opaque(x, y) {
                    continue;
                }
                let n = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().find_map(|(dx, dy)| self.get(x + dx, y + dy));
                if let Some(c) = n {
                    add.push((x, y, shade(mix(c, [10, 12, 30], 0.35), dark)));
                }
            }
        }
        for (x, y, c) in add {
            self.set(x, y, c);
        }
    }

    /// A copy grown by a margin on every side so outlines near the edge are not cut off.
    pub fn padded(&self, m: i32) -> Cv {
        let mut c = Cv::new(self.w + 2 * m, self.h + 2 * m);
        for y in 0..self.h {
            for x in 0..self.w {
                c.px[((y + m) * c.w + x + m) as usize] = self.px[(y * self.w + x) as usize];
            }
        }
        c
    }

    pub fn rgba_bytes(&self) -> Vec<u8> {
        self.px.iter().flatten().copied().collect()
    }

    /// The same pixels with the world's colour grade applied.
    pub fn graded(&self) -> Cv {
        let mut c = self.clone();
        for p in &mut c.px {
            if p[3] > 0 {
                let g = grade([p[0], p[1], p[2]]);
                *p = [g[0], g[1], g[2], p[3]];
            }
        }
        c
    }
}
