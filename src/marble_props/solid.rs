//! A small solid-geometry painter for the Marble Dominion's buildings.
//!
//! Every building is assembled from boxes, roofs, drums and columns that live in one coordinate frame: `x` runs east
//! from the building's centre line, `d` runs back (north) from its front face, `z` runs up. They are projected with the
//! game's oblique rule (a point `d` behind the front appears `d` pixels to the right and `d / 2` pixels higher), so the
//! south face, the shaded east face and the top of every piece line up exactly with its neighbours: no gaps, no floating
//! parts, and every receding edge has the same slope. Light comes from the upper left (see `paint.rs`), so a front face
//! is lit, a top face is brightest and an east face is always the darkest.

use super::*;

/// Pixels a point rises on screen for every pixel it lies further back.
pub(crate) const SL: f32 = 0.5;

/// Lightness of each kind of face before its surface pattern is added.
const FRONT: f32 = 0.60;
const EAST: f32 = 0.30;
const TOP: f32 = 0.72;

/// The pattern of a surface: how the lightness of a face varies across it.
#[derive(Clone, Copy)]
pub(crate) enum Skin {
    /// Cut stone in courses `bw` wide and `bh` tall.
    Ashlar(f32, f32),
    /// Small bricks.
    Brick,
    /// Smooth plaster with soft stains.
    Plaster,
    /// Square paving slabs.
    Slabs(f32, f32),
    /// Polished stone with faint veins.
    Polished,
    /// Terracotta pan-and-cover tiles.
    Tile,
    /// Planks running along the face.
    Planks,
}

/// Lightness change for `skin` at face coordinates (`u` along, `v` up), in pixels.
pub(crate) fn pat(skin: Skin, u: f32, v: f32, seed: u32) -> f32 {
    match skin {
        Skin::Ashlar(bw, bh) => {
            let row = (v / bh).floor();
            let off = if (row as i32) % 2 == 0 { 0.0 } else { bw * 0.5 };
            let col = ((u + off) / bw).floor();
            let (ry, rx) = (v - row * bh, (u + off) - col * bw);
            let id = rnd(col as i32, row as i32, seed);
            let mut l = (id - 0.5) * 0.12 + (vnoise(u * 0.3, v * 0.4, seed) - 0.5) * 0.07;
            if ry < 1.0 {
                l -= 0.20;
            } else if ry > bh - 1.2 {
                l += 0.07;
            }
            if rx < 1.0 {
                l -= 0.14;
            }
            l
        }
        Skin::Brick => {
            let (bw, bh) = (7.0, 3.0);
            let row = (v / bh).floor();
            let off = if (row as i32) % 2 == 0 { 0.0 } else { bw * 0.5 };
            let col = ((u + off) / bw).floor();
            let (ry, rx) = (v - row * bh, (u + off) - col * bw);
            let id = rnd(col as i32, row as i32, seed + 3);
            let mut l = (id - 0.5) * 0.16;
            if ry < 1.0 || rx < 1.0 {
                l -= 0.17;
            }
            l
        }
        Skin::Plaster => {
            let n = vnoise(u * 0.09, v * 0.11, seed) - 0.5;
            let fine = vnoise(u * 0.5, v * 0.5, seed + 1) - 0.5;
            let mut l = n * 0.10 + fine * 0.035;
            // a crack of fallen plaster showing the brick under it, rare
            if vnoise(u * 0.16, v * 0.16, seed + 5) > 0.86 && fine > 0.1 {
                l -= 0.12;
            }
            l
        }
        Skin::Slabs(sw, sh) => {
            let (cu, cv) = ((u / sw).floor(), (v / sh).floor());
            let (ru, rv) = (u - cu * sw, v - cv * sh);
            let id = rnd(cu as i32, cv as i32, seed + 7);
            let mut l = (id - 0.5) * 0.10;
            if ru < 1.0 || rv < 1.0 {
                l -= 0.16;
            } else if ru > sw - 1.5 || rv > sh - 1.5 {
                l += 0.05;
            }
            l
        }
        Skin::Polished => {
            let vein = (u * 0.21 + v * 0.34 + vnoise(u * 0.07, v * 0.07, seed) * 6.0).sin();
            (vnoise(u * 0.2, v * 0.2, seed + 2) - 0.5) * 0.05 - if vein > 0.93 { 0.06 } else { 0.0 }
        }
        Skin::Tile => {
            let course = 4.0;
            let row = (v / course).floor();
            let off = if (row as i32) % 2 == 0 { 0.0 } else { 3.0 };
            let uu = (u + off).rem_euclid(6.0);
            let id = rnd(((u + off) / 6.0).floor() as i32, row as i32, seed);
            let mut l = (id - 0.5) * 0.14 + (vnoise(u * 0.2, v * 0.2, seed + 4) - 0.5) * 0.08;
            if uu < 1.0 {
                l += 0.12;
            } else if uu > 4.5 {
                l -= 0.12;
            }
            let r = v - row * course;
            if r < 1.0 {
                l -= 0.18;
            } else if r > course - 1.2 {
                l += 0.05;
            }
            l
        }
        Skin::Planks => {
            let row = (v / 4.0).floor();
            let r = v - row * 4.0;
            let id = rnd(row as i32, 0, seed + 9);
            (id - 0.5) * 0.12 + if r < 1.0 { -0.16 } else { 0.0 } + (vnoise(u * 0.1, v * 1.2, seed) - 0.5) * 0.08
        }
    }
}

/// A sprite being assembled: the canvas and the screen position of the ground point under the front centre.
pub(crate) struct Sc {
    pub cv: Cv,
    pub ox: f32,
    pub oy: f32,
}

impl Sc {
    pub fn new(w: i32, h: i32, ox: i32, oy: i32) -> Sc {
        Sc { cv: Cv::new(w, h), ox: ox as f32, oy: oy as f32 }
    }

    /// Screen position of the world point (`x`, `d`, `z`).
    pub fn p(&self, x: f32, d: f32, z: f32) -> (f32, f32) {
        (self.ox + x + d, self.oy - z - d * SL)
    }

    /// Crop to what was painted (so the picture is exactly as big as the building) and add the outline.
    pub fn finish(self) -> Sprite {
        let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for y in 0..self.cv.h {
            for x in 0..self.cv.w {
                if self.cv.opaque(x, y) {
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x);
                    y1 = y1.max(y);
                }
            }
        }
        let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
        let mut out = Cv::new(w, h);
        for y in 0..h {
            for x in 0..w {
                if let Some(c) = self.cv.get(x + x0, y + y0) {
                    out.set(x, y, c);
                }
            }
        }
        finish(out, self.ox as i32 - x0, self.oy as i32 - y0)
    }

    /// A box whose walls lean in as they rise: half width `hwb` at the foot and `hwt` at the top, from depth `d0` to `d1`
    /// (the front stays upright), and from height `z0` to `z1`. The east wall leans in with it, so every receding edge still
    /// slopes by the game's one angle.
    pub fn frustum(
        &mut self,
        (hwb, hwt): (f32, f32),
        (d0, d1): (f32, f32),
        (z0, z1): (f32, f32),
        pal: &Pal,
        skin: Skin,
        seed: u32,
    ) {
        let s = self;
        let (a, b, c, d) = (s.p(hwb, d0, z0), s.p(hwb, d1, z0), s.p(hwt, d1, z1), s.p(hwt, d0, z1));
        let (ox, oy) = (s.ox, s.oy);
        s.cv.poly_with(&[a, b, c, d], |px, py| {
            let z = (z1 - (py as f32 + 0.5 - (oy - z1))).clamp(z0, z1);
            let u = px as f32 + 0.5 - ox;
            let l = 0.30 + pat(skin, u * 0.7, z - z0, seed + 11) * 0.6 - (z1 - z) / (z1 - z0).max(1.0) * 0.05;
            pal[tone(l, px, py, 0.3)]
        });
        s.top(-hwt, hwt, d0, d1, z1, pal, Skin::Polished, seed);
        s.front_poly(d0, &[(-hwt, z1), (hwt, z1), (hwb, z0), (-hwb, z0)], pal, skin, 0.60, seed);
        // a lit lip along the top of the front, a dark corner down the right, a contact line at the foot
        let (l, r) = (s.p(-hwt, d0, z1), s.p(hwt, d0, z1));
        s.cv.line(l.0 as i32, l.1 as i32, r.0 as i32 - 1, r.1 as i32, pal[5]);
        let (bl, br) = (s.p(-hwb, d0, z0), s.p(hwb, d0, z0));
        s.cv.line(r.0 as i32 - 1, r.1 as i32, br.0 as i32 - 1, br.1 as i32, pal[1]);
        s.cv.line(bl.0 as i32, bl.1 as i32, br.0 as i32 - 1, br.1 as i32, pal[1]);
        s.cv.line(l.0 as i32, l.1 as i32, bl.0 as i32, bl.1 as i32, pal[4]);
    }

    /// A face standing at depth `d`, facing south, from `x0` to `x1` and `z0` to `z1`.
    pub fn front(&mut self, x0: f32, x1: f32, z0: f32, z1: f32, d: f32, pal: &Pal, skin: Skin, base: f32, seed: u32) {
        let pts = [self.p(x0, d, z1), self.p(x1, d, z1), self.p(x1, d, z0), self.p(x0, d, z0)];
        let (ox, oy) = (self.ox, self.oy);
        self.cv.poly_with(&pts, |px, py| {
            let u = px as f32 + 0.5 - ox - d;
            let z = oy - d * SL - (py as f32 + 0.5);
            let fall = (z1 - z) / (z1 - z0).max(1.0);
            let l = base + pat(skin, u - x0, z - z0, seed) - fall * 0.07 - (u - x0) / (x1 - x0).max(1.0) * 0.05;
            pal[tone(l, px, py, 0.3)]
        });
    }

    /// A face at `x` facing east, from depth `d0` to `d1` and height `z0` to `z1`: always the dark side.
    pub fn east(&mut self, x: f32, d0: f32, d1: f32, z0: f32, z1: f32, pal: &Pal, skin: Skin, seed: u32) {
        let pts = [self.p(x, d0, z1), self.p(x, d1, z1), self.p(x, d1, z0), self.p(x, d0, z0)];
        let (ox, oy) = (self.ox, self.oy);
        self.cv.poly_with(&pts, |px, py| {
            let d = px as f32 + 0.5 - ox - x;
            let z = oy - (py as f32 + 0.5) - d * SL;
            let l = EAST + pat(skin, d - d0, z - z0, seed + 11) * 0.6 - (z1 - z) / (z1 - z0).max(1.0) * 0.05;
            pal[tone(l, px, py, 0.3)]
        });
    }

    /// A horizontal face at height `z`, from `x0` to `x1` and depth `d0` to `d1`.
    pub fn top(&mut self, x0: f32, x1: f32, d0: f32, d1: f32, z: f32, pal: &Pal, skin: Skin, seed: u32) {
        let pts = [self.p(x0, d0, z), self.p(x1, d0, z), self.p(x1, d1, z), self.p(x0, d1, z)];
        let (ox, oy) = (self.ox, self.oy);
        self.cv.poly_with(&pts, |px, py| {
            let d = 2.0 * (oy - z - (py as f32 + 0.5));
            let x = px as f32 + 0.5 - ox - d;
            let l = TOP + pat(skin, x - x0, d - d0, seed + 13) * 0.8 - (x - x0) / (x1 - x0).max(1.0) * 0.06;
            pal[tone(l, px, py, 0.3)]
        });
    }

    /// A solid box. The east face and the top are drawn with it, with a lit lip along the front edge, a contact line at
    /// the foot and a darker line down the corner.
    pub fn block(
        &mut self,
        (x0, x1): (f32, f32),
        (d0, d1): (f32, f32),
        (z0, z1): (f32, f32),
        pal: &Pal,
        skin: Skin,
        seed: u32,
    ) {
        self.east(x1, d0, d1, z0, z1, pal, skin, seed);
        self.top(x0, x1, d0, d1, z1, pal, Skin::Polished, seed);
        self.front(x0, x1, z0, z1, d0, pal, skin, FRONT, seed);
        // lit lip along the top of the front, bright edge down the left, dark edge down the right corner, contact line
        let (a, b) = (self.p(x0, d0, z1), self.p(x1, d0, z1));
        self.cv.line(a.0 as i32, a.1 as i32, b.0 as i32 - 1, b.1 as i32, pal[5]);
        let (c, e) = (self.p(x0, d0, z0), self.p(x1, d0, z0));
        self.cv.line(c.0 as i32, c.1 as i32, c.0 as i32, a.1 as i32, pal[4]);
        self.cv.line(e.0 as i32 - 1, e.1 as i32, b.0 as i32 - 1, b.1 as i32 + 1, pal[1]);
        self.cv.line(c.0 as i32, c.1 as i32, e.0 as i32 - 1, e.1 as i32, pal[1]);
        // the east face meets the ground in shadow
        let (f, g) = (self.p(x1, d0, z0), self.p(x1, d1, z0));
        self.cv.line(f.0 as i32, f.1 as i32, g.0 as i32, g.1 as i32, pal[0]);
    }

    /// A roof slope facing south: the plane rises from (`d0`, `z0`) to (`d1`, `z1`) between the x range given at each
    /// end (`xa` at the eave, `xb` at the ridge).
    pub fn slope(
        &mut self,
        xa: (f32, f32),
        xb: (f32, f32),
        (d0, z0): (f32, f32),
        (d1, z1): (f32, f32),
        pal: &Pal,
        skin: Skin,
        base: f32,
        seed: u32,
    ) {
        let m = (z1 - z0) / (d1 - d0);
        let pts = [self.p(xa.0, d0, z0), self.p(xa.1, d0, z0), self.p(xb.1, d1, z1), self.p(xb.0, d1, z1)];
        let (ox, oy) = (self.ox, self.oy);
        let len = (1.0 + m * m).sqrt();
        self.cv.poly_with(&pts, |px, py| {
            let d = (oy - (py as f32 + 0.5) - z0 + d0 * m) / (m + SL);
            let x = px as f32 + 0.5 - ox - d;
            let l = base + pat(skin, x, (d - d0) * len, seed) - (d - d0) / (d1 - d0).max(1.0) * 0.05;
            pal[tone(l, px, py, 0.25)]
        });
    }

    /// A roof slope facing east, rising westwards: its eave is the line at `x = xe` from depth `d0` to `d1` at height
    /// `z0`, its ridge the line at `x = xr` from `rd0` to `rd1` at height `z1`.
    pub fn slope_east(
        &mut self,
        (xe, xr): (f32, f32),
        (d0, d1): (f32, f32),
        (rd0, rd1): (f32, f32),
        (z0, z1): (f32, f32),
        pal: &Pal,
        skin: Skin,
        seed: u32,
    ) {
        let pts = [self.p(xe, d0, z0), self.p(xe, d1, z0), self.p(xr, rd1, z1), self.p(xr, rd0, z1)];
        let (ox, oy) = (self.ox, self.oy);
        let m = (z1 - z0) / (xe - xr).max(1.0);
        self.cv.poly_with(&pts, |px, py| {
            // solve x + d = sx, z + d/2 = sy with z = z0 + (xe - x) m
            let (a, b) = (px as f32 + 0.5 - ox, oy - (py as f32 + 0.5));
            let z = (b - (a - xe) * 0.5 + z0 / (2.0 * m)) / (1.0 + 1.0 / (2.0 * m));
            let d = a - xe + (z - z0) / m;
            let l = EAST + 0.04 + pat(skin, d, (z - z0) * (1.0 + 1.0 / (m * m)).sqrt(), seed + 2) * 0.6;
            pal[tone(l, px, py, 0.25)]
        });
    }

    /// A vertical triangle or polygon in the plane `x = x` (a gable end): corners given as (`d`, `z`).
    pub fn east_poly(&mut self, x: f32, corners: &[(f32, f32)], pal: &Pal, skin: Skin, seed: u32) {
        let pts: Vec<(f32, f32)> = corners.iter().map(|&(d, z)| self.p(x, d, z)).collect();
        let (ox, oy) = (self.ox, self.oy);
        self.cv.poly_with(&pts, |px, py| {
            let d = px as f32 + 0.5 - ox - x;
            let z = oy - (py as f32 + 0.5) - d * SL;
            pal[tone(EAST + pat(skin, d, z, seed + 15) * 0.6, px, py, 0.3)]
        });
    }

    /// A vertical polygon facing south at depth `d` (a pediment): corners given as (`x`, `z`).
    pub fn front_poly(&mut self, d: f32, corners: &[(f32, f32)], pal: &Pal, skin: Skin, base: f32, seed: u32) {
        let pts: Vec<(f32, f32)> = corners.iter().map(|&(x, z)| self.p(x, d, z)).collect();
        let (ox, oy) = (self.ox, self.oy);
        self.cv.poly_with(&pts, |px, py| {
            let u = px as f32 + 0.5 - ox - d;
            let z = oy - d * SL - (py as f32 + 0.5);
            pal[tone(base + pat(skin, u, z, seed + 17), px, py, 0.3)]
        });
    }

    /// A line along the world edge from (`x0`, `d0`, `z0`) to (`x1`, `d1`, `z1`).
    pub fn edge(&mut self, a: (f32, f32, f32), b: (f32, f32, f32), c: Rgb) {
        let (p, q) = (self.p(a.0, a.1, a.2), self.p(b.0, b.1, b.2));
        self.cv.line(p.0.round() as i32, p.1.round() as i32, q.0.round() as i32, q.1.round() as i32, c);
    }

    /// A gabled roof with its ridge running east to west. The eaves overhang by `ov`, the roof is `thick` pixels
    /// thick at its edge, and the east end is closed by a gable wall of `wall` stone.
    pub fn gable_x(
        &mut self,
        (x0, x1): (f32, f32),
        (d0, d1): (f32, f32),
        z: f32,
        rise: f32,
        ov: f32,
        thick: f32,
        roof: &Pal,
        wall: &Pal,
        seed: u32,
    ) {
        let dm = (d0 + d1) * 0.5;
        let m = rise / (dm - d0);
        // the gable wall at the east end, under the roof
        self.east_poly(x1, &[(d0, z), (d1, z), (dm, z + rise)], wall, Skin::Plaster, seed);
        // the south slope
        let ze = z - ov * m;
        self.slope((x0 - ov, x1 + ov), (x0 - ov, x1 + ov), (d0 - ov, ze), (dm, z + rise), roof, Skin::Tile, 0.60, seed);
        // the north slope shows only as the thin sliver over the ridge: a ridge cap
        let (a, b) = (self.p(x0 - ov, dm, z + rise), self.p(x1 + ov, dm, z + rise));
        self.cv.line(a.0 as i32, a.1 as i32, b.0 as i32, b.1 as i32, roof[5]);
        self.cv.line(a.0 as i32, a.1 as i32 - 1, b.0 as i32, b.1 as i32 - 1, roof[4]);
        // the edge of the roof: a fascia of real thickness under the eave and a rake at the east end
        let (e0, e1) = (self.p(x0 - ov, d0 - ov, ze), self.p(x1 + ov, d0 - ov, ze));
        for k in 0..thick as i32 {
            let t = if k == 0 { 4 } else { 2 };
            self.cv.line(e0.0 as i32, e0.1 as i32 + k, e1.0 as i32, e1.1 as i32 + k, roof[t.min(3)]);
        }
        let r0 = self.p(x1 + ov, d0 - ov, ze);
        let r1 = self.p(x1 + ov, d0 - ov + (dm - d0 + ov), ze + m * (dm - d0 + ov));
        for k in 0..2 {
            self.cv.line(r0.0 as i32 + k, r0.1 as i32, r1.0 as i32 + k, r1.1 as i32, roof[1]);
        }
        // the eave throws a shadow on the wall under it
        let (s0, s1) = (self.p(x0, d0, z - 1.0), self.p(x1, d0, z - 1.0));
        eave_shadow(&mut self.cv, s0.0 as i32, s1.0 as i32, s0.1 as i32 + 1, 4, 0.5);
    }

    /// A hipped roof over `x0..x1`, `d0..d1`: four slopes meeting at a ridge, of which the south and east are seen.
    pub fn hip(
        &mut self,
        (x0, x1): (f32, f32),
        (d0, d1): (f32, f32),
        z: f32,
        rise: f32,
        ov: f32,
        roof: &Pal,
        seed: u32,
    ) {
        let dm = (d0 + d1) * 0.5;
        let inset = (dm - d0).min((x1 - x0) * 0.5);
        let m = rise / (dm - d0);
        let ze = z - ov * m;
        // east slope first, then the south slope over it
        self.slope_east((x1 + ov, x1 - inset), (d0 - ov, d1 + ov), (dm, dm), (ze, z + rise), roof, Skin::Tile, seed);
        self.slope(
            (x0 - ov, x1 + ov),
            (x0 + inset, x1 - inset),
            (d0 - ov, ze),
            (dm, z + rise),
            roof,
            Skin::Tile,
            0.60,
            seed,
        );
        // hip ridge lines and the fascia
        let (a, b) = (self.p(x1 + ov, d0 - ov, ze), self.p(x1 - inset, dm, z + rise));
        self.cv.line(a.0 as i32, a.1 as i32, b.0 as i32, b.1 as i32, roof[1]);
        let (a, b) = (self.p(x0 - ov, d0 - ov, ze), self.p(x0 + inset, dm, z + rise));
        self.cv.line(a.0 as i32, a.1 as i32, b.0 as i32, b.1 as i32, roof[4]);
        let (e0, e1) = (self.p(x0 - ov, d0 - ov, ze), self.p(x1 + ov, d0 - ov, ze));
        for k in 0..3 {
            self.cv.line(e0.0 as i32, e0.1 as i32 + k, e1.0 as i32, e1.1 as i32 + k, roof[if k == 0 { 4 } else { 2 }]);
        }
        let (s0, s1) = (self.p(x0, d0, z - 1.0), self.p(x1, d0, z - 1.0));
        eave_shadow(&mut self.cv, s0.0 as i32, s1.0 as i32, s0.1 as i32 + 3, 4, 0.5);
    }

    /// A temple roof with its ridge running north to south and a pediment on the front: the east slope and the
    /// triangular pediment, with a raking cornice of real thickness.
    pub fn gable_d(
        &mut self,
        (x0, x1): (f32, f32),
        (d0, d1): (f32, f32),
        z: f32,
        rise: f32,
        stone: &Pal,
        roof: &Pal,
        seed: u32,
    ) {
        let xm = (x0 + x1) * 0.5;
        // the east slope: a long strip that recedes up and to the right
        self.slope_east((x1, xm), (d0, d1), (d0, d1), (z, z + rise), roof, Skin::Tile, seed);
        // the pediment: a recessed triangle (the tympanum) with a raking cornice round it
        self.front_poly(d0, &[(x0, z), (x1, z), (xm, z + rise)], stone, Skin::Polished, 0.50, seed);
        let k = 3.0;
        self.front_poly(
            d0,
            &[(x0 + k * 2.2, z + 2.5), (x1 - k * 2.2, z + 2.5), (xm, z + rise - k * 1.3)],
            stone,
            Skin::Polished,
            0.40,
            seed + 1,
        );
        // the cornice lips
        let (a, b, c) = (self.p(x0, d0, z), self.p(xm, d0, z + rise), self.p(x1, d0, z));
        for t in 0..2 {
            self.cv.line(a.0 as i32, a.1 as i32 - t, b.0 as i32, b.1 as i32 - t, stone[5 - t as usize]);
        }
        self.cv.line(b.0 as i32, b.1 as i32, c.0 as i32, c.1 as i32, stone[4]);
        self.cv.line(b.0 as i32, b.1 as i32 + 1, c.0 as i32, c.1 as i32 + 1, stone[2]);
        let _ = d1;
    }

    /// A free-standing column on the ground at (`x`, `d`), its foot at height `z0` and its top at `z1`.
    pub fn column(&mut self, x: f32, d: f32, z0: f32, z1: f32, w: i32, pal: &Pal, order: u32, seed: u32) {
        let (sx, sy) = self.p(x, d, z0);
        column(&mut self.cv, sx.round() as i32, sy.round() as i32, (z1 - z0) as i32, w, pal, order, seed);
    }

    /// A round arch opening in the south face at depth `d`: a dark opening, its left reveal in shade, a lit voussoir
    /// ring and a threshold. `x` is the centre, `w` the width, `h` the height of the crown above `z0`.
    pub fn arch_hole(&mut self, x: f32, d: f32, z0: f32, w: f32, h: f32, pal: &Pal, deep: Rgb, ring: bool) {
        let r = w * 0.5;
        let spring = z0 + h - r;
        let (cx, cy) = self.p(x, d, spring);
        let (x0, x1) = ((cx - r).round() as i32, (cx + r).round() as i32);
        let (_, base_y) = self.p(x, d, z0);
        let top = (cy - r).floor() as i32 - 1;
        for py in top..=base_y.round() as i32 {
            for px in x0..x1 {
                let (dx, dy) = (px as f32 + 0.5 - cx, py as f32 + 0.5 - cy);
                let inside = if (py as f32 + 0.5) < cy { dx * dx + dy * dy <= r * r } else { dx.abs() <= r };
                if !inside {
                    continue;
                }
                // the left reveal is the wall's own thickness seen at an angle, in shade; the rest is dark
                let reveal = (px - x0) < 3;
                let c = if reveal {
                    pal[1]
                } else {
                    mix(deep, [18, 14, 36], ((py - top) as f32 / h.max(1.0)).min(1.0) * 0.4)
                };
                self.cv.set(px, py, c);
            }
        }
        if ring {
            // a ring of voussoirs round the curve and a keystone
            for a in 0..=40 {
                let t = std::f32::consts::PI * (a as f32 / 40.0);
                let (ex, ey) = (cx - t.cos() * (r + 1.0), cy - t.sin() * (r + 1.0));
                let lit = a < 24;
                self.cv.set(ex.round() as i32, ey.round() as i32, pal[if lit { 5 } else { 2 }]);
                let (ex, ey) = (cx - t.cos() * (r + 2.0), cy - t.sin() * (r + 2.0));
                self.cv.set(ex.round() as i32, ey.round() as i32, pal[if lit { 4 } else { 1 }]);
            }
        }
        // the sill
        let by = base_y.round() as i32;
        self.cv.rect(x0 - 1, by, (x1 - x0) + 2, 1, pal[4]);
    }

    /// A rectangular door in the south face at depth `d`: a dark opening with a stone frame, a lintel, a threshold and
    /// a cloth mat in front. It is `w` wide and `h` taller than the hero, so he can walk in.
    pub fn door(&mut self, x: f32, d: f32, z0: f32, w: f32, h: f32, frame: &Pal, leaf: &Pal, mat: Rgb) {
        let (cx, by) = self.p(x, d, z0);
        let (x0, x1) = ((cx - w * 0.5).round() as i32, (cx + w * 0.5).round() as i32);
        let (by, top) = (by.round() as i32, (by - h).round() as i32);
        // frame, lintel, jambs
        self.cv.rect(x0 - 2, top - 3, x1 - x0 + 4, 3, frame[4]);
        self.cv.rect(x0 - 2, top - 3, x1 - x0 + 4, 1, frame[5]);
        self.cv.rect(x0 - 2, top, 2, by - top, frame[3]);
        self.cv.rect(x1, top, 2, by - top, frame[1]);
        // the opening: dark, the left reveal in shade, the leaf of the door folded back on the right
        for y in top..by {
            for x in x0..x1 {
                let t = (y - top) as f32 / (by - top) as f32;
                let c = if x - x0 < 2 {
                    frame[1]
                } else if x1 - x < 4 {
                    leaf[tone(0.34 + (x1 - x) as f32 * 0.03 + (y % 4 == 0) as i32 as f32 * -0.05, x, y, 0.2)]
                } else {
                    mix([38, 28, 44], [70, 52, 58], t * 0.7)
                };
                self.cv.set(x, y, c);
            }
        }
        // threshold step and mat
        self.cv.rect(x0 - 3, by, x1 - x0 + 6, 2, frame[4]);
        self.cv.rect(x0 - 3, by, x1 - x0 + 6, 1, frame[5]);
        self.cv.rect(x0 - 3, by + 1, x1 - x0 + 6, 1, frame[2]);
        self.cv.rect(x0, by + 2, x1 - x0, 3, mat);
        self.cv.rect(x0, by + 2, x1 - x0, 1, shade(mat, 1.25));
        self.cv.rect(x0, by + 4, x1 - x0, 1, shade(mat, 0.7));
    }

    /// A small square window in the south face at depth `d`, with a sill, a lintel and shutters ajar.
    pub fn window(&mut self, x: f32, d: f32, z0: f32, w: f32, h: f32, frame: &Pal, shutter: &Pal) {
        let (cx, by) = self.p(x, d, z0);
        let (x0, x1) = ((cx - w * 0.5).round() as i32, (cx + w * 0.5).round() as i32);
        let (by, top) = (by.round() as i32, (by - h).round() as i32);
        self.cv.rect(x0 - 1, top - 2, x1 - x0 + 2, 2, frame[4]);
        self.cv.rect(x0 - 1, top - 2, x1 - x0 + 2, 1, frame[5]);
        self.cv.rect(x0, top, x1 - x0, by - top, [34, 28, 48]);
        self.cv.rect(x0, top, 1, by - top, frame[1]);
        self.cv.rect(x0 - 1, by, x1 - x0 + 3, 1, frame[4]);
        self.cv.rect(x0 - 1, by + 1, x1 - x0 + 3, 1, frame[1]);
        // one shutter open on the right
        self.cv.rect(x1, top - 1, 2, by - top + 2, shutter[3]);
        self.cv.rect(x1, top - 1, 1, by - top + 2, shutter[4]);
        self.cv.rect(x0 - 2, top - 1, 1, by - top + 2, shutter[1]);
        // a pale curtain half drawn
        self.cv.rect(x1 - 2, top + 1, 2, (by - top) / 2, [196, 184, 160]);
    }

    /// A flight of `n` steps in front of the face at depth 0, from `x0` to `x1`, each `rise` high and `run` deep, the
    /// top step meeting the floor at `z_top`.
    pub fn steps(&mut self, (x0, x1): (f32, f32), n: i32, rise: f32, run: f32, z_top: f32, pal: &Pal, seed: u32) {
        for k in (0..n).rev() {
            let d = -((n - k) as f32) * run;
            let z1 = z_top - (n - 1 - k) as f32 * rise;
            let z0 = 0.0;
            let _ = rise;
            self.block((x0, x1), (d, d + run), (z0, z1), pal, Skin::Slabs(14.0, 3.0), seed + k as u32);
        }
    }

    /// A vertical drum (a round tower, a rotunda or a basin wall) whose foot is the ground ellipse `rx` by `ry` with its
    /// front point at (`x`, `d`). Painted from `z0` to `z1`; `skin` gives the surface.
    pub fn drum(&mut self, x: f32, d: f32, rx: f32, ry: f32, z0: f32, z1: f32, pal: &Pal, skin: Skin, seed: u32) {
        let (cx, cy) = self.p(x, d, 0.0);
        self.drum_c(cx - self.ox, cy - ry - self.oy, rx, ry, z0, z1, pal, skin, seed, (-1.0, 1.0));
    }

    /// A drum given by the screen position of the centre of its foot (`xs`, `ys` from the anchor), painted only
    /// where the front-half coordinate `u` (-1 west .. 1 east) lies in `urange`: (0, 1) is the east half, which is
    /// what an apse sticking out of an east wall shows.
    pub fn drum_c(
        &mut self,
        xs: f32,
        ys: f32,
        rx: f32,
        ry: f32,
        z0: f32,
        z1: f32,
        pal: &Pal,
        skin: Skin,
        seed: u32,
        urange: (f32, f32),
    ) {
        let (cx, cy) = (self.ox + xs, self.oy + ys);
        for px in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
            let u = ((px as f32 + 0.5 - cx) / rx).clamp(-1.0, 1.0);
            if u < urange.0 || u > urange.1 {
                continue;
            }
            let c = (1.0 - u * u).sqrt();
            let (yb, yt) = (cy - z0 + ry * c, cy - z1 + ry * c);
            for py in yt.round() as i32..=yb.round() as i32 {
                let z = cy + ry * c - (py as f32 + 0.5);
                let ang = u.asin();
                let l = 0.40 + facing(u * 0.95, 0.0, c * 0.9) * 0.45 + pat(skin, ang * rx, z, seed) * 0.8;
                self.cv.set(px, py, pal[tone(l, px, py, 0.3)]);
            }
        }
    }

    /// A flat ellipse lying on the ground (or on a rim) at height `z`, whose front point is at (`x`, `d`): each pixel
    /// takes the colour `f` gives for its position inside the ellipse, (-1..1, -1..1).
    pub fn disc(&mut self, x: f32, d: f32, z: f32, rx: f32, ry: f32, f: impl Fn(f32, f32, i32, i32) -> Rgb) {
        let (cx, cy) = self.p(x, d, z);
        let cy = cy - ry;
        for py in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for px in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let (u, w) = ((px as f32 + 0.5 - cx) / rx, (py as f32 + 0.5 - cy) / ry);
                if u * u + w * w <= 1.0 {
                    self.cv.set(px, py, f(u, w, px, py));
                }
            }
        }
    }

    /// A dome or a half sphere of radius `r` (wide) and `h` (tall) standing on a rim at (`x`, `d`, `z`): ribs run down it
    /// and it is lit as a ball.
    pub fn dome(&mut self, x: f32, d: f32, z: f32, rx: f32, h: f32, ry: f32, pal: &Pal, ribs: i32, seed: u32) {
        self.dome_half(x, d, z, rx, h, ry, pal, ribs, seed, false);
    }

    /// A dome, or with `east_only` just its eastern half (the roof of an apse).
    pub fn dome_half(
        &mut self,
        x: f32,
        d: f32,
        z: f32,
        rx: f32,
        h: f32,
        ry: f32,
        pal: &Pal,
        ribs: i32,
        seed: u32,
        east_only: bool,
    ) {
        // the dome is the upper half of an ellipsoid (radius `rx` across, `h` high) seen from above at the angle that makes
        // a ground circle `FLAT` as deep as it is wide; every pixel is solved exactly, so the foot is the front arc of
        // the ground ellipse and the shading follows the true surface
        let _ = ry;
        let (cx, cy) = self.p(x, d, z);
        let (sin_t, cos_t) = (FLAT, (1.0 - FLAT * FLAT).sqrt());
        let a = h * cos_t;
        let b = rx * sin_t;
        let amp = (a * a + b * b).sqrt();
        let delta = b.atan2(a);
        for py in (cy - amp).floor() as i32..=(cy + b).ceil() as i32 {
            for px in (if east_only { cx.floor() } else { (cx - rx).floor() }) as i32..=(cx + rx).ceil() as i32 {
                let u = (px as f32 + 0.5 - cx) / rx;
                let sv = cy - (py as f32 + 0.5);
                let m = 1.0 - u * u;
                if m <= 0.0 {
                    continue;
                }
                let root = m.sqrt();
                if sv < -b * root || sv > amp * root {
                    continue;
                }
                let t = delta + (sv / (amp * root)).clamp(-1.0, 1.0).asin();
                let t = t.clamp(0.0, std::f32::consts::FRAC_PI_2 + delta);
                // surface point (X, Y toward the viewer, Z up) and its normal
                let (yy, zz) = (rx * root * t.cos(), h * root * t.sin());
                let xx = u * rx;
                let (nxw, nyw, nzw) = (xx / (rx * rx), yy / (rx * rx), zz / (h * h));
                let len = (nxw * nxw + nyw * nyw + nzw * nzw).sqrt().max(1e-6);
                let (nxw, nyw, nzw) = (nxw / len, nyw / len, nzw / len);
                let up = nzw * cos_t - nyw * sin_t;
                let toward = nyw * cos_t + nzw * sin_t;
                let mut l = 0.40 + facing(nxw * 0.9, -up * 0.9, toward.max(0.0)) * 0.5;
                if ribs > 0 {
                    let az = yy.atan2(xx);
                    if (az * ribs as f32 / std::f32::consts::PI).rem_euclid(1.0) < 0.14 {
                        l -= 0.09;
                    }
                    if (zz / h * 7.0).rem_euclid(1.0) < 0.12 {
                        l -= 0.06;
                    }
                    l += (rnd(px / 3, py / 3, seed) - 0.5) * 0.06;
                }
                self.cv.set(px, py, pal[tone(l, px, py, 0.3)]);
            }
        }
    }
}

/// The ground ellipse ratio: circles on the ground are drawn this much shallower than wide.
pub(crate) const FLAT: f32 = 0.40;
