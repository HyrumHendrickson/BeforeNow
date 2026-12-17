//! The round solids of the shared painter: drums, discs and domes.

use super::*;

impl Sc {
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
    pub fn dome(&mut self, x: f32, d: f32, z: f32, rx: f32, h: f32, pal: &Pal, ribs: i32, seed: u32) {
        self.dome_half(x, d, z, rx, h, pal, ribs, seed, false);
    }

    /// A dome, or with `east_only` just its eastern half (the roof of an apse).
    pub fn dome_half(
        &mut self,
        x: f32,
        d: f32,
        z: f32,
        rx: f32,
        h: f32,
        pal: &Pal,
        ribs: i32,
        seed: u32,
        east_only: bool,
    ) {
        // the dome is the upper half of an ellipsoid (radius `rx` across, `h` high) seen from above at the angle that makes
        // a ground circle `FLAT` as deep as it is wide; every pixel is solved exactly, so the foot is the front arc of
        // the ground ellipse and the shading follows the true surface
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
