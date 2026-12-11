//! Painterly helpers for the redone clusters.
//!
//! Everything here paints into a `Cv` at art resolution (one art pixel is 2x2 render pixels), so the result stays
//! pixel art: a few flat tones per surface, ordered dithering where two tones meet, and a light that always comes
//! from the upper left. What makes it look painted rather than flat is that every surface is lit as a volume
//! (a sphere, a cylinder, a faceted block) and that shadows lean cool while lights lean warm.

#![allow(clippy::too_many_arguments)]

use crate::canvas::{Cv, Rgb, dither, hash, mix, rnd, shade, vnoise};

/// Direction towards the light: from the upper left and a little towards the viewer.
pub const LIGHT: (f32, f32, f32) = (-0.56, -0.64, 0.52);

/// Six tones from one colour: darkest, shadow, core shadow, base, light and highlight. Shadows are pulled towards
/// violet-blue and lights towards warm yellow, which keeps even a green or a grey vivid.
pub fn ramp6(c: Rgb) -> [Rgb; 6] {
    [
        shade(mix(c, [20, 14, 58], 0.62), 0.9),
        shade(mix(c, [34, 26, 88], 0.40), 0.88),
        shade(mix(c, [46, 44, 112], 0.16), 0.95),
        c,
        shade(mix(c, [255, 238, 150], 0.2), 1.04),
        mix(c, [255, 248, 196], 0.46),
    ]
}

/// Set one pixel from a ramp at lightness `l` (0..1), dithered a little between tones.
pub fn put(cv: &mut Cv, x: i32, y: i32, pal: &[Rgb; 6], l: f32) {
    cv.set(x, y, pal[tone(l, x, y, 0.5)]);
}

/// Which of the six tones a lighting value `l` (0..1) falls on, with an ordered dither of `amount` tones.
pub fn tone(l: f32, x: i32, y: i32, amount: f32) -> usize {
    ((l * 6.0 + dither(x, y) * amount).floor() as i32).clamp(0, 5) as usize
}

/// How much a surface with unit normal (nx, ny, nz) faces the light, -1..1.
pub fn facing(nx: f32, ny: f32, nz: f32) -> f32 {
    nx * LIGHT.0 + ny * LIGHT.1 + nz * LIGHT.2
}

/// A rounded, scalloped lump lit as a sphere. `scallop` is the raggedness of the rim (0.05 smooth .. 0.25 leafy),
/// `lift` brightens or darkens the whole lump (back lumps are darker) and `tex` is the strength of the leaf-sized
/// blocks of light and dark on its surface.
pub fn lump(
    cv: &mut Cv,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    pal: &[Rgb; 6],
    seed: u32,
    scallop: f32,
    lift: f32,
    tex: f32,
) {
    let tau = std::f32::consts::TAU;
    let (p1, p2) = (rnd(1, 1, seed) * tau, rnd(2, 2, seed) * tau);
    let n1 = (rx.max(ry) * 0.5).round().max(3.0);
    let n2 = (n1 * 1.9).round();
    for y in (cy - ry * 1.35).floor() as i32..=(cy + ry * 1.35).ceil() as i32 {
        for x in (cx - rx * 1.35).floor() as i32..=(cx + rx * 1.35).ceil() as i32 {
            let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
            let r = (dx * dx + dy * dy).sqrt();
            let a = dy.atan2(dx);
            let edge = 1.0 + scallop * ((a * n1 + p1).sin() * 0.6 + (a * n2 + p2).sin() * 0.4);
            if r > edge {
                continue;
            }
            let rr = (r / edge).min(1.0);
            let nz = (1.0 - rr * rr).max(0.0).sqrt();
            let d = facing(dx / edge, dy / edge, nz);
            let leaf = rnd(x.div_euclid(3), y.div_euclid(2), seed) - 0.5;
            let l = 0.45 + d * 0.38 + lift + leaf * tex;
            cv.set(x, y, pal[tone(l, x, y, 0.55)]);
        }
    }
}

/// Sparkles of light and dark on top of what is painted: lit pixels pick a lighter tone, shaded pixels a darker one.
pub fn specks(cv: &mut Cv, x0: i32, y0: i32, x1: i32, y1: i32, pal: &[Rgb; 6], n: i32, seed: u32) {
    for i in 0..n {
        let x = x0 + (rnd(i, 1, seed) * (x1 - x0) as f32) as i32;
        let y = y0 + (rnd(i, 2, seed) * (y1 - y0) as f32) as i32;
        let Some(c) = cv.get(x, y) else { continue };
        let Some(t) = pal.iter().position(|p| *p == c) else { continue };
        if t >= 3 {
            let up = pal[(t + 1).min(5)];
            cv.set(x, y, up);
            if rnd(i, 3, seed) < 0.6 {
                cv.set(x + 1, y, up);
            }
        } else if t >= 1 {
            let dn = pal[t - 1];
            cv.set(x, y, dn);
            if rnd(i, 3, seed) < 0.5 {
                cv.set(x - 1, y, dn);
            }
        }
    }
}

/// A standing trunk lit as a cylinder, with bark furrows, a flared root and a patch of moss on its shaded side.
pub fn trunk6(cv: &mut Cv, cx: i32, y0: i32, y1: i32, w: i32, pal: &[Rgb; 6], moss: &[Rgb; 6], seed: u32) {
    for y in y0..y1 {
        let t = (y - y0) as f32 / (y1 - y0).max(1) as f32;
        let flare = (t * t * t * 7.0) as i32;
        let ww = w + flare;
        let x0 = cx - ww / 2;
        for x in x0..x0 + ww {
            let u = ((x - x0) as f32 + 0.5) / ww as f32 * 2.0 - 1.0;
            let nz = (1.0 - u * u).max(0.0).sqrt();
            let d = facing(u * 0.9, 0.0, nz);
            let furrow = vnoise(x as f32 * 0.8, y as f32 * 0.09, seed);
            let mut l = 0.40 + d * 0.40 - (furrow - 0.5) * 0.35;
            if furrow > 0.7 && (x + y / 5) % 3 == 0 {
                l += 0.14;
            }
            let mut c = pal[tone(l, x, y, 0.5)];
            // moss climbs the shaded side from the ground
            let mossy = vnoise(x as f32 * 0.4, y as f32 * 0.3, seed + 9) + t * 0.5 - (u + 1.0) * 0.12;
            if mossy > 1.02 {
                c = moss[tone(l, x, y, 0.5)];
            }
            cv.set(x, y, c);
        }
    }
    // roots reaching out at the foot
    for (dir, len) in [(-1.0f32, 5.0 + rnd(1, 3, seed) * 3.0), (1.0, 4.0 + rnd(2, 3, seed) * 3.0)] {
        let base = (cx as f32 + dir * (w as f32 * 0.5 + 2.0), y1 as f32 - 2.0);
        cv.thick(
            base.0,
            base.1,
            base.0 + dir * len,
            y1 as f32 + 0.5,
            3.0,
            1.0,
            if dir < 0.0 { pal[3] } else { pal[1] },
        );
    }
}

/// Tiny pseudo-random helper in 0..1 for a cell, used for facets and flecks.
fn cell(a: i32, b: i32, seed: u32) -> f32 {
    (hash(a, b, seed) & 0xFFFF) as f32 / 65535.0
}

fn point_in_poly(pts: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut inside = false;
    let mut j = pts.len() - 1;
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[j]);
        if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Distance from a point to a segment.
fn seg_dist(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 == 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0) };
    ((p.0 - a.0 - t * dx).powi(2) + (p.1 - a.1 - t * dy).powi(2)).sqrt()
}

/// What `faceted` should do besides lighting the block.
pub struct Stone<'a> {
    pub pal: &'a [Rgb; 6],
    /// Width in pixels of the lit and shadowed bevel round the edge.
    pub round: f32,
    /// Number of tilted planes the block is broken into (0 for none).
    pub facets: usize,
    /// Strength of the layered bands across the stone.
    pub strata: f32,
    /// Strength of the fine speckle.
    pub grain: f32,
    pub seed: u32,
    /// Lifts the whole block (a top face catches more light).
    pub lift: f32,
}

/// Paints a block of stone inside a polygon: a bevel lit on the upper left and shadowed on the lower right, flat
/// planes tilted at random, hairline cracks where planes meet, layered bands and a fine grain. `moss` says where a
/// green cover grows (and which ramp it uses).
/// A ramp for a green (or white) cover and where, 0..1, it grows.
pub type Cover<'a> = Option<(&'a [Rgb; 6], &'a dyn Fn(i32, i32) -> f32)>;

pub fn faceted(cv: &mut Cv, pts: &[(f32, f32)], st: &Stone, moss: Cover) {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in pts {
        x0 = x0.min(p.0);
        y0 = y0.min(p.1);
        x1 = x1.max(p.0);
        y1 = y1.max(p.1);
    }
    // outward normal of every edge
    let n = pts.len();
    let mut normals = Vec::with_capacity(n);
    for i in 0..n {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        let (ex, ey) = (b.0 - a.0, b.1 - a.1);
        let len = (ex * ex + ey * ey).sqrt().max(0.001);
        let mut nrm = (ey / len, -ex / len);
        let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        if point_in_poly(pts, mid.0 + nrm.0 * 0.6, mid.1 + nrm.1 * 0.6) {
            nrm = (-nrm.0, -nrm.1);
        }
        normals.push(nrm);
    }
    // plane seeds: each owns a patch of the block and tilts it a little
    let seeds: Vec<(f32, f32, f32, f32)> = (0..st.facets)
        .map(|i| {
            (
                x0 + cell(i as i32, 1, st.seed) * (x1 - x0),
                y0 + cell(i as i32, 2, st.seed) * (y1 - y0),
                (cell(i as i32, 3, st.seed) - 0.5) * 0.9,
                (cell(i as i32, 4, st.seed) - 0.5) * 0.9,
            )
        })
        .collect();
    for y in y0.floor() as i32..=y1.ceil() as i32 {
        for x in x0.floor() as i32..=x1.ceil() as i32 {
            let p = (x as f32 + 0.5, y as f32 + 0.5);
            if !point_in_poly(pts, p.0, p.1) {
                continue;
            }
            // nearest edge
            let (mut de, mut ne) = (f32::MAX, (0.0, 0.0));
            for i in 0..n {
                let d = seg_dist(p, pts[i], pts[(i + 1) % n]);
                if d < de {
                    de = d;
                    ne = normals[i];
                }
            }
            let t = (de / st.round).min(1.0);
            // the normal leans outwards at the rim and straight at the viewer in the middle
            let rim = (1.0 - t) * (1.0 - t);
            let (mut nx, mut ny) = (ne.0 * rim * 0.95, ne.1 * rim * 0.95);
            // tilted planes
            let (mut best, mut second) = (f32::MAX, f32::MAX);
            let mut plane = (0.0, 0.0);
            for s in &seeds {
                let d = (p.0 - s.0).hypot(p.1 - s.1);
                if d < best {
                    second = best;
                    best = d;
                    plane = (s.2, s.3);
                } else if d < second {
                    second = d;
                }
            }
            nx += plane.0;
            ny += plane.1;
            let nz = (1.0 - nx * nx - ny * ny).max(0.08).sqrt();
            let d = facing(nx, ny, nz);
            let band = ((p.1 * 0.62 + p.0 * 0.21 + vnoise(p.0 * 0.12, p.1 * 0.12, st.seed) * 4.0).sin()) * st.strata;
            let grain = (cell(x, y, st.seed + 3) - 0.5) * st.grain;
            let l = 0.42 + d * 0.42 + st.lift + band + grain;
            let mut c = st.pal[tone(l, x, y, 0.45)];
            // a hairline crack where two planes meet
            if st.facets > 1 && second - best < 0.9 && de > 1.5 {
                c = st.pal[tone(l - 0.3, x, y, 0.0).min(2)];
            }
            if let Some((mpal, f)) = &moss {
                let w = f(x, y);
                if w > 0.0 && cell(x, y / 2, st.seed + 11) < w.clamp(0.0, 1.0) {
                    c = mpal[tone(l + 0.04, x, y, 0.45)];
                }
            }
            cv.set(x, y, c);
        }
    }
}

/// Little flecks of lichen: orange, pale green and grey, two pixels each, on stone that is already painted.
pub fn lichen6(cv: &mut Cv, seed: u32, n: i32, region: (i32, i32, i32, i32)) {
    let cols: [Rgb; 3] = [[232, 168, 56], [170, 196, 104], [200, 204, 190]];
    for i in 0..n {
        let x = region.0 + (rnd(i, 1, seed) * (region.2 - region.0) as f32) as i32;
        let y = region.1 + (rnd(i, 2, seed) * (region.3 - region.1) as f32) as i32;
        if cv.opaque(x, y) && cv.opaque(x + 1, y) {
            let c = cols[(rnd(i, 3, seed) * 3.0) as usize % 3];
            cv.set(x, y, c);
            if rnd(i, 4, seed) < 0.6 {
                cv.set(x + 1, y, shade(c, 0.86));
            }
            if rnd(i, 5, seed) < 0.3 {
                cv.set(x, y + 1, shade(c, 0.74));
            }
        }
    }
}

/// An irregular polygon round (cx, cy): `n` corners with radii varying by `jag`, flattened at the bottom so the
/// shape sits on the ground.
pub fn rough_poly(cx: f32, cy: f32, rx: f32, ry: f32, n: usize, jag: f32, base_y: f32, seed: u32) -> Vec<(f32, f32)> {
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU + (cell(i as i32, 9, seed) - 0.5) * 0.35;
            let k = 1.0 - jag + cell(i as i32, 7, seed) * jag * 2.0;
            ((cx + a.cos() * rx * k), (cy + a.sin() * ry * k).min(base_y))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ramps_get_lighter_and_stay_in_range() {
        let r = ramp6([60, 120, 60]);
        let lum = |c: Rgb| 0.3 * c[0] as f32 + 0.59 * c[1] as f32 + 0.11 * c[2] as f32;
        for i in 1..6 {
            assert!(lum(r[i]) > lum(r[i - 1]), "tone {i} is not lighter than {}", i - 1);
        }
        // shadows lean cool: more blue relative to red than the base
        assert!(r[1][2] as i32 - r[1][0] as i32 > r[3][2] as i32 - r[3][0] as i32);
    }

    #[test]
    fn tone_is_clamped() {
        assert_eq!(tone(-3.0, 0, 0, 0.5), 0);
        assert_eq!(tone(9.0, 1, 1, 0.5), 5);
    }

    #[test]
    fn a_lump_is_lit_from_the_upper_left() {
        let mut cv = Cv::new(40, 40);
        let pal = ramp6([60, 130, 60]);
        lump(&mut cv, 20.0, 20.0, 12.0, 12.0, &pal, 3, 0.05, 0.0, 0.0);
        let lum = |c: Rgb| c[0] as i32 + c[1] as i32 + c[2] as i32;
        let (ul, lr) = (cv.get(14, 14).unwrap(), cv.get(26, 26).unwrap());
        assert!(lum(ul) > lum(lr), "upper left {ul:?} should be lighter than lower right {lr:?}");
    }

    #[test]
    fn a_stone_fills_its_polygon_only() {
        let mut cv = Cv::new(40, 40);
        let pal = ramp6([130, 132, 140]);
        let pts = [(8.0, 30.0), (10.0, 8.0), (26.0, 6.0), (30.0, 30.0)];
        let st = Stone { pal: &pal, round: 4.0, facets: 4, strata: 0.04, grain: 0.1, seed: 5, lift: 0.0 };
        faceted(&mut cv, &pts, &st, None);
        assert!(cv.opaque(18, 18));
        assert!(!cv.opaque(2, 2));
        assert!(!cv.opaque(36, 36));
    }
}
