//! The Green Hollows, painted: trees, plants, stones and dwellings of Celtic and Neolithic Britain and Ireland.
//!
//! Every sprite keeps the canvas size and ground anchor of the one it replaced, so footprints, contact shadows and
//! saved positions are unchanged. See `paint.rs` for the lighting model.

#![allow(clippy::too_many_arguments)]

use crate::canvas::{Cv, Rgb, mix, rnd, shade, vnoise};
use crate::paint::{Stone, faceted, lichen6, lump, ramp6, rough_poly, specks, tone, trunk6};
use crate::props::{Sprite, finish};

/// Natural variety between trees of one kind: some lean yellow-green, some blue-green.
fn varied(c: Rgb, seed: u32) -> Rgb {
    // only greens vary this way; blossom and the like keep their colour
    if !(c[1] > c[0] && c[1] > c[2]) {
        return c;
    }
    let k = rnd(3, 3, seed);
    mix(mix(c, [112, 156, 34], k * 0.42), [20, 116, 96], (1.0 - k) * 0.14)
}

/// A few blades of grass seating a prop in the ground.
pub(crate) fn blades(cv: &mut Cv, cx: f32, y: f32, half: f32, n: i32, pal: &[Rgb; 6], seed: u32) {
    for i in 0..n {
        let x = (cx + (rnd(i, 1, seed) * 2.0 - 1.0) * half) as i32;
        let h = 2 + (rnd(i, 2, seed) * 4.0) as i32;
        let lean = if i % 2 == 0 { 1 } else { -1 };
        let c = pal[3 + (rnd(i, 3, seed) * 3.0) as usize % 3];
        for k in 0..h {
            let px = x + if k > 1 { lean } else { 0 };
            cv.set(px, y as i32 - k, if k == h - 1 { pal[5] } else { c });
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// trees and plants
// ---------------------------------------------------------------------------------------------------------------

/// Small lit clumps of leaves round the rim and over the face of a lump: each is its own little sphere, bright on its
/// upper left and dark on its lower right, so the crown reads as many bunches of leaves rather than as noise.
pub(crate) fn clumps(
    cv: &mut Cv,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    n: i32,
    size: f32,
    pal: &[Rgb; 6],
    lift: f32,
    seed: u32,
) {
    let tau = std::f32::consts::TAU;
    for k in 0..n {
        let a = k as f32 / n as f32 * tau + rnd(k, 1, seed) * 0.6;
        // the light comes from the upper left, which is this angle on screen
        let face = (a - 4.0).cos();
        let ring = 0.74 + rnd(k, 2, seed) * 0.18;
        let (x, y) = (cx + a.cos() * rx * ring, cy + a.sin() * ry * ring);
        let r = size * (0.8 + rnd(k, 3, seed) * 0.5);
        lump(cv, x, y, r, r * 0.88, pal, seed + k as u32 * 13, 0.2, lift + face * 0.13, 0.1);
    }
    // a few clumps over the face of the lump, lit by where they sit
    for k in 0..n / 2 {
        let a = rnd(k, 4, seed) * tau;
        let d = rnd(k, 5, seed).sqrt() * 0.5;
        let (x, y) = (cx + a.cos() * rx * d, cy + a.sin() * ry * d);
        let face = ((x - cx) / rx * -0.6 + (y - cy) / ry * -0.7).clamp(-1.0, 1.0);
        lump(cv, x, y, size * 0.9, size * 0.8, pal, seed + 500 + k as u32, 0.2, lift + face * 0.12, 0.1);
    }
}

/// A tree is four independent layers, three choices each, so one species has 81 looks: `seed` is read as base-3
/// digits for the trunk, the shape of the crown, the tint of the leaves and the extra detail (none, blossom, apples).
fn crown(seed: u32, canopy: Rgb, bark: Rgb, size: f32) -> Cv {
    let mut cv = Cv::new(84, 92);
    let (cx, base) = (42, 84);
    let (trunk_k, shape_k, tint_k, detail_k) = (seed % 3, (seed / 3) % 3, (seed / 9) % 3, (seed / 27) % 3);
    let tinted = if canopy[1] > canopy[0] && canopy[1] > canopy[2] {
        match tint_k {
            1 => mix(canopy, [126, 156, 36], 0.34),
            2 => mix(canopy, [24, 112, 100], 0.30),
            _ => canopy,
        }
    } else {
        canopy
    };
    let pal = ramp6(varied(tinted, seed / 81));
    let bk = ramp6(bark);
    let mossy = ramp6([74, 142, 52]);
    let s = size;
    let top = base as f32 - 42.0 * s;
    match trunk_k {
        0 => trunk6(&mut cv, cx, (base as f32 - 34.0 * s) as i32, base, 9, &bk, &mossy, seed),
        1 => {
            // twin stems growing from one root
            trunk6(&mut cv, cx - 3, (base as f32 - 34.0 * s) as i32, base, 6, &bk, &mossy, seed);
            trunk6(&mut cv, cx + 3, (base as f32 - 30.0 * s) as i32, base, 6, &bk, &mossy, seed + 5);
        }
        _ => {
            // a slim trunk that forks under the crown
            trunk6(&mut cv, cx, (base as f32 - 26.0 * s) as i32, base, 7, &bk, &mossy, seed);
            for dir in [-1.0f32, 1.0] {
                cv.thick(
                    cx as f32,
                    base as f32 - 24.0 * s,
                    cx as f32 + dir * 9.0,
                    base as f32 - 38.0 * s,
                    3.4,
                    2.2,
                    bk[if dir < 0.0 { 3 } else { 2 }],
                );
            }
        }
    }
    let j = |i: i32, k: i32| (rnd(i, k, seed) - 0.5) * 4.0;
    // back lumps first, front lumps last; the ones low in the crown are in its shadow
    let lumps: [(f32, f32, f32, f32, f32); 6] = match shape_k {
        0 => [
            (-17.0, 2.0, 15.0, 13.0, -0.16),
            (17.0, 3.0, 15.0, 13.0, -0.19),
            (0.0, -8.0, 18.0, 15.0, -0.04),
            (-9.0, -1.0, 16.0, 14.0, -0.02),
            (10.0, 0.0, 16.0, 14.0, -0.08),
            (0.0, 7.0, 21.0, 12.0, -0.14),
        ],
        1 => [
            (-9.0, 4.0, 13.0, 12.0, -0.16),
            (10.0, 5.0, 13.0, 12.0, -0.18),
            (0.0, -14.0, 14.0, 13.0, -0.02),
            (-6.0, -4.0, 14.0, 12.0, -0.04),
            (7.0, -3.0, 14.0, 12.0, -0.08),
            (0.0, 9.0, 17.0, 10.0, -0.14),
        ],
        _ => [
            (-25.0, 5.0, 14.0, 11.0, -0.16),
            (25.0, 6.0, 14.0, 11.0, -0.18),
            (-11.0, -5.0, 16.0, 13.0, -0.06),
            (12.0, -4.0, 16.0, 13.0, -0.08),
            (0.0, 3.0, 20.0, 13.0, -0.02),
            (0.0, 10.0, 25.0, 10.0, -0.14),
        ],
    };
    for (i, (dx, dy, rx, ry, lift)) in lumps.iter().enumerate() {
        let (x, y) = (cx as f32 + dx * s + j(i as i32, 1), top + 12.0 * s + dy * s + j(i as i32, 2));
        lump(&mut cv, x, y, rx * s, ry * s, &pal, seed + i as u32 * 7, 0.08, *lift, 0.12);
        clumps(&mut cv, x, y, rx * s, ry * s, 9, 4.6 * s, &pal, *lift, seed + i as u32 * 31);
    }
    specks(&mut cv, 10, (top - 4.0) as i32, 74, (top + 38.0 * s) as i32, &pal, (60.0 * s) as i32, seed);
    // blossom or apples scattered over the crown
    if detail_k > 0 {
        for i in 0..(if detail_k == 1 { 22 } else { 9 }) {
            let (x, y) = (14 + (rnd(i, 61, seed) * 56.0) as i32, (top + 6.0 + rnd(i, 62, seed) * 34.0 * s) as i32);
            if cv.opaque(x, y) {
                if detail_k == 1 {
                    cv.set(x, y, [252, 238, 240]);
                    cv.set(x + 1, y, [246, 200, 214]);
                } else {
                    cv.set(x, y, [214, 52, 46]);
                    cv.set(x + 1, y, [214, 52, 46]);
                    cv.set(x, y - 1, [255, 150, 120]);
                    cv.set(x, y + 1, [120, 24, 34]);
                }
            }
        }
    }
    cv
}

pub fn leafy(seed: u32, canopy: Rgb, bark: Rgb, size: f32) -> Sprite {
    finish(crown(seed, canopy, bark, size), 42, 84)
}

pub fn bush(seed: u32, col: Rgb, flower: Option<Rgb>) -> Sprite {
    let mut cv = Cv::new(36, 26);
    let pal = ramp6(varied(col, seed));
    for (i, (x, y, rx, ry, lift)) in
        [(11.0, 15.0, 9.0, 8.0, -0.1), (25.0, 15.0, 9.0, 8.0, -0.13), (18.0, 11.0, 11.0, 9.0, 0.0)]
            .into_iter()
            .enumerate()
    {
        lump(&mut cv, x, y, rx, ry, &pal, seed + i as u32, 0.1, lift, 0.1);
        clumps(&mut cv, x, y, rx, ry, 7, 3.4, &pal, lift, seed + 40 + i as u32);
    }
    specks(&mut cv, 4, 3, 32, 22, &pal, 18, seed);
    if let Some(f) = flower {
        for i in 0..8 {
            let (x, y) = (7 + (rnd(i, 1, seed) * 22.0) as i32, 6 + (rnd(i, 2, seed) * 12.0) as i32);
            if cv.opaque(x, y) {
                cv.set(x, y, f);
                cv.set(x + 1, y, shade(f, 1.18));
                cv.set(x, y + 1, shade(f, 0.78));
            }
        }
    }
    finish(cv, 18, 22)
}

pub fn fern(seed: u32) -> Sprite {
    let mut cv = Cv::new(30, 22);
    let pal = ramp6([56, 126, 58]);
    // fronds rise from the crown and arch over, back ones first
    let fronds: [(f32, f32); 7] =
        [(-1.9, 13.0), (-1.2, 12.0), (-0.4, 14.0), (0.4, 13.0), (-2.6, 12.0), (-3.2, 11.0), (0.1, 9.0)];
    let order = [4usize, 1, 5, 2, 0, 3, 6];
    for &i in &order {
        let (ang, len) = fronds[i];
        let len = len + (rnd(i as i32, 2, seed) - 0.5) * 2.0;
        // a frond leaves the crown at `ang` and bends towards the ground
        let at = |t: f32| {
            let (dx, dy) = (ang.cos(), ang.sin());
            (15.0 + dx * len * t * 1.1, 19.0 + dy * len * t * 0.95 + t * t * len * 0.55)
        };
        let lit = ang.cos() < 0.1;
        let steps = 14;
        for k in 0..steps {
            let (t0, t1) = (k as f32 / steps as f32, (k + 1) as f32 / steps as f32);
            let (p0, p1) = (at(t0), at(t1));
            cv.line(p0.0.round() as i32, p0.1.round() as i32, p1.0.round() as i32, p1.1.round() as i32, pal[2]);
            if k >= 2 {
                // leaflets in pairs that shorten towards the tip
                let l = 3.6 * (1.0 - t0 * 0.85) + 0.6;
                let (tx, ty) = (p1.0 - p0.0, p1.1 - p0.1);
                let n = (tx * tx + ty * ty).sqrt().max(0.01);
                let (px, py) = (-ty / n, tx / n);
                for side in [-1.0f32, 1.0] {
                    let tip = (p0.0 + px * side * l + tx / n * 1.2, p0.1 + py * side * l + ty / n * 1.2);
                    let up = if side * px < 0.0 { 1.0 } else { 0.0 } + if lit { 0.4 } else { 0.0 };
                    let c = pal[if up > 0.9 {
                        5
                    } else if up > 0.3 {
                        4
                    } else {
                        3
                    }];
                    cv.line(p0.0.round() as i32, p0.1.round() as i32, tip.0.round() as i32, tip.1.round() as i32, c);
                }
            }
        }
    }
    finish(cv, 15, 19)
}

// ---------------------------------------------------------------------------------------------------------------
// rocks and standing stones
// ---------------------------------------------------------------------------------------------------------------

pub fn rock(seed: u32, big: bool, col: Rgb, snow: bool) -> Sprite {
    let (w, h) = if big { (60, 44) } else { (32, 24) };
    let mut cv = Cv::new(w, h);
    let pal = ramp6(col);
    let moss = ramp6([80, 150, 56]);
    let snow_pal = ramp6([240, 246, 255]);
    let (wf, hf) = (w as f32, h as f32);
    let base = hf * 0.88;
    let pts = rough_poly(wf / 2.0, hf * 0.58, wf * 0.44, hf * 0.40, if big { 9 } else { 7 }, 0.16, base, seed);
    let st = Stone {
        pal: &pal,
        round: if big { 6.5 } else { 4.5 },
        facets: if big { 6 } else { 3 },
        strata: 0.03,
        grain: 0.14,
        seed,
        lift: 0.0,
    };
    let top = hf * 0.2;
    // moss only grows on grey stone, not on red desert rock or sandstone
    let grey = col.iter().max().unwrap_or(&0) - col.iter().min().unwrap_or(&0) < 40;
    let cover = move |x: i32, y: i32| -> f32 {
        if !grey {
            return 0.0;
        }
        let hh = (y as f32 - top) / (hf * 0.5);
        if !(0.0..=0.85).contains(&hh) {
            return 0.0;
        }
        (vnoise(x as f32 * 0.22, y as f32 * 0.22, seed) - 0.34) * 2.4 * (1.0 - hh)
    };
    if snow {
        faceted(
            &mut cv,
            &pts,
            &st,
            Some((&snow_pal, &|x, y| if (y as f32) < hf * 0.5 + rnd(x, 3, seed) * 4.0 { 1.0 } else { 0.0 })),
        );
    } else {
        faceted(&mut cv, &pts, &st, Some((&moss, &cover)));
    }
    if big {
        let pts2 = rough_poly(wf * 0.3, hf * 0.68, wf * 0.2, hf * 0.22, 6, 0.16, base, seed + 3);
        let st2 = Stone { round: 3.5, facets: 2, seed: seed + 3, ..st };
        faceted(&mut cv, &pts2, &st2, Some((&moss, &cover)));
    }
    if grey {
        lichen6(&mut cv, seed, if big { 14 } else { 5 }, (3, 3, w - 3, h - 4));
    }
    finish(cv, w / 2, (hf * 0.9) as i32)
}

// ---------------------------------------------------------------------------------------------------------------
// ground, water and decoration (themes `Forest` and `Downs`)
// ---------------------------------------------------------------------------------------------------------------

use crate::canvas::{dither, hash};
use crate::paint::{LIGHT, facing};
use crate::world::{AH, AW, Theme, smooth_path};
use std::sync::OnceLock;

/// Whether a theme is painted by the redone painters (this module for the Green Hollows, `rimelands.rs` for the Rimelands)
/// instead of the older ones in `world.rs`.
pub fn redone(theme: Theme) -> bool {
    matches!(theme, Theme::Forest | Theme::Downs | Theme::Viking | Theme::Marble)
}

struct Pals {
    forest: [Rgb; 6],
    litter: [Rgb; 6],
    meadow: [Rgb; 6],
    dry: [Rgb; 6],
    chalk: [Rgb; 6],
    earth: [Rgb; 6],
    chalk_path: [Rgb; 6],
    cobble: [Rgb; 6],
    moss: [Rgb; 6],
    sand: [Rgb; 6],
    blades_forest: [Rgb; 6],
    blades_meadow: [Rgb; 6],
}

fn pals() -> &'static Pals {
    static P: OnceLock<Pals> = OnceLock::new();
    P.get_or_init(|| Pals {
        forest: ramp6([34, 86, 54]),
        litter: ramp6([122, 88, 54]),
        meadow: ramp6([100, 154, 58]),
        dry: ramp6([150, 160, 72]),
        chalk: ramp6([230, 226, 204]),
        earth: ramp6([126, 98, 72]),
        chalk_path: ramp6([212, 206, 182]),
        cobble: ramp6([148, 148, 150]),
        moss: ramp6([68, 128, 56]),
        sand: ramp6([210, 192, 148]),
        blades_forest: ramp6([60, 120, 52]),
        blades_meadow: ramp6([120, 168, 62]),
    })
}

/// The colour of the ground at a pixel. `n` is the room's slow base noise there.
pub fn terrain(theme: Theme, x: i32, y: i32, seed: u32, n: f32) -> Rgb {
    if theme == Theme::Viking {
        return crate::rimelands::terrain(x, y, seed, n);
    }
    if theme == Theme::Marble {
        return crate::marble::terrain(x, y, seed, n);
    }
    let p = pals();
    let (fx, fy) = (x as f32, y as f32);
    // fine blade-like streaks, stretched up and down
    let blade = vnoise(fx * 0.6, fy * 0.24, seed + 5) - 0.5;
    match theme {
        Theme::Forest => {
            let mut l = 0.25 + n * 0.62 + blade * 0.08;
            // sun falling through the leaves in dappled patches, and deep shade between them
            let sun = vnoise(fx / 20.0, fy / 16.0, seed + 21) * 0.62 + vnoise(fx / 8.0, fy / 7.0, seed + 22) * 0.38;
            if sun > 0.62 {
                l += (sun - 0.62) * 1.25;
            } else if sun < 0.34 {
                l -= (0.34 - sun) * 0.9;
            }
            // drifts of fallen leaves, blended softly into the turf
            let m = (vnoise(fx / 17.0 + fy / 29.0, fy / 15.0 - fx / 33.0, seed + 7) * 0.65
                + vnoise(fx / 7.0, fy / 7.0, seed + 8) * 0.35)
                .clamp(0.0, 1.0);
            let t = tone(l, x, y, 0.45);
            let k = ((0.32 - m) / 0.14).clamp(0.0, 1.0) * 0.5;
            mix(p.forest[t], p.litter[t], k)
        }
        _ => {
            let dry = vnoise(fx / 46.0, fy / 40.0, seed + 77);
            let mut l = 0.30 + n * 0.50 + blade * 0.16;
            if dry > 0.64 {
                l += 0.05;
            }
            // chalk shows through the thin turf in small pale patches
            let ch = vnoise(fx / 7.0, fy / 7.0, seed + 13);
            if ch > 0.9 && rnd(x, y, seed + 14) < 0.5 {
                return p.chalk[tone(l + 0.12, x, y, 0.4)];
            }
            // sun-baked turf blends smoothly into the lush
            let t = tone(l, x, y, 0.6);
            mix(p.meadow[t], p.dry[t], ((0.42 - dry) / 0.2).clamp(0.0, 1.0) * 0.45)
        }
    }
}

/// A path pixel. `t` is the distance from the path's centre line as a fraction of its half width (0 centre, 1 edge) and
/// `g` the unit vector pointing outwards, so the banks can be lit: the one on the upper left is in shadow.
pub fn path_pixel(theme: Theme, t: f32, g: (f32, f32), x: i32, y: i32, seed: u32) -> Rgb {
    if theme == Theme::Viking {
        return crate::rimelands::path_pixel(t, g, x, y, seed);
    }
    if theme == Theme::Marble {
        return crate::marble::path_pixel(t, g, x, y, seed);
    }
    let p = pals();
    let pal = if theme == Theme::Downs { &p.chalk_path } else { &p.earth };
    let bank = ((t - 0.5) / 0.5).clamp(0.0, 1.0);
    let bank = bank * bank * (3.0 - 2.0 * bank);
    let s = g.0 * LIGHT.0 + g.1 * LIGHT.1;
    let mut l = 0.58 - s * 0.36 * bank + (rnd(x, y, seed + 4) - 0.5) * 0.10;
    // two shallow wheel ruts
    if (t - 0.42).abs() < 0.08 && vnoise(x as f32 / 16.0, y as f32 / 16.0, seed + 3) > 0.35 {
        l -= 0.12;
    }
    // pebbles and flints
    let pb = rnd(x / 3, y / 3, seed + 9);
    if pb < 0.06 {
        l += 0.22;
    } else if pb < 0.09 {
        l -= 0.2;
    }
    if t > 0.93 {
        l -= 0.22; // the shadow under the grass
    }
    pal[tone(l, x, y, 0.45)]
}

/// A paved plaza pixel: rounded cobbles, lit on their upper left, with moss in the joints.
pub fn plaza_pixel(x: i32, y: i32, edge: bool, seed: u32) -> Rgb {
    let p = pals();
    let (tw, th) = (11, 8);
    let row = y.div_euclid(th);
    let off = if row % 2 == 0 { 0 } else { tw / 2 };
    let (lx, ly) = ((x + off).rem_euclid(tw), y.rem_euclid(th));
    let id = hash((x + off).div_euclid(tw), row, seed);
    let base = 0.5 + ((id % 100) as f32 / 100.0 - 0.5) * 0.22;
    let mut l = base;
    let joint = lx == tw - 1 || ly == th - 1 || (lx == 0 && ly == 0);
    if joint {
        l = 0.12;
        if vnoise(x as f32 * 0.3, y as f32 * 0.3, seed + 2) > 0.55 {
            return p.moss[tone(0.45, x, y, 0.4)];
        }
    } else if lx == 0 || ly == 0 {
        l += 0.22;
    } else if lx == tw - 2 || ly == th - 2 {
        l -= 0.2;
    }
    if edge {
        l -= 0.25;
    }
    p.cobble[tone(l, x, y, 0.4)]
}

/// Water at depth `d` (art pixels from the shore), in animation frame `phase` of `frames`. Every term is periodic
/// in the frame, so the loop is seamless.
pub fn water(d: f32, x: i32, y: i32, phase: u32, frames: u32, seed: u32) -> Rgb {
    let (fx, fy) = (x as f32, y as f32);
    let ph = phase as f32 * std::f32::consts::TAU / frames as f32;
    let (cs, sn) = (ph.cos(), ph.sin());
    const STOPS: [Rgb; 6] =
        [[96, 188, 190], [64, 158, 186], [46, 128, 174], [38, 102, 154], [32, 80, 128], [28, 62, 104]];
    let deep = (d / 70.0).clamp(0.0, 1.0);
    // the depth bands barely move: a big drift here made whole patches of sea brighten and darken together
    let swell = vnoise(fx / 26.0 + cs * 0.3, fy / 14.0 + sn * 0.3, seed + 31);
    let i = (deep * 4.4 + (swell - 0.5) * 0.45 + dither(x, y) * 0.55 + 0.35).floor().clamp(0.0, 5.0) as usize;
    let mut c = STOPS[i];
    // long thin crests of light that roll slowly along the surface, broken into dashes
    let w = (fy * 0.62 + (fx * 0.06 + ph).sin() * 2.4 + swell * 3.2 - ph).sin();
    if w > 0.975 && vnoise(fx / 9.0, fy / 28.0, seed + 33) > 0.56 {
        c = mix(c, [204, 232, 240], 0.45);
    } else if w < -0.975 && vnoise(fx / 11.0, fy / 24.0, seed + 34) > 0.58 {
        c = shade(c, 0.86);
    }
    // sun glints
    // (every term changes smoothly from frame to frame, so the cross-faded frames never pulse)
    if rnd(x / 2, y / 2, seed + 35) < 0.006 && (ph + rnd(x / 2, y / 2, seed + 39) * std::f32::consts::TAU).sin() > 0.75
    {
        c = [255, 255, 238];
    }
    // sandy shallows show through, then the surf: a lapping line of foam and a thinner one behind it
    if d < 16.0 {
        c = mix(c, [214, 204, 160], (1.0 - d / 16.0) * 0.38);
    }
    let lap = 2.6 + 1.8 * (ph + fy * 0.05 + vnoise(fy / 12.0, 4.0, seed) * 4.0).sin();
    if d < lap {
        let lace = rnd(x / 2, y / 2, seed + 36);
        c = if d < lap - 1.5 || lace < 0.72 { [244, 252, 255] } else { mix(c, [220, 244, 250], 0.7) };
    } else if d < lap + 5.0 && d > lap + 3.2 && vnoise(fx / 7.0 + cs * 0.8, fy / 7.0 + sn * 0.8, seed + 37) > 0.55 {
        c = mix(c, [230, 248, 255], 0.65);
    }
    c
}

/// The wet beach and grassy fringe between the water (`d` is negative) and the meadow `under` it.
pub fn beach(d: f32, x: i32, y: i32, seed: u32, under: Rgb) -> Rgb {
    let p = pals();
    let t = ((-d) / 7.0).clamp(0.0, 1.0);
    let wet = (1.0 - (-d / 2.4).clamp(0.0, 1.0)) * 0.16;
    let mut l = 0.44 + t * 0.30 - wet + (rnd(x, y, seed + 2) - 0.5) * 0.12;
    // pebbles and a line of weed where the tide reaches
    let pb = rnd(x / 2, y / 2, seed + 41);
    if pb < 0.05 {
        l += 0.2;
    } else if pb < 0.08 {
        l -= 0.18;
    }
    let mut c = p.sand[tone(l, x, y, 0.5)];
    if d > -1.6 && d < -0.6 && rnd(x, y / 2, seed + 42) < 0.28 {
        c = p.moss[tone(0.25, x, y, 0.4)];
    }
    // the sand gives way to turf in a dithered edge
    if t > 0.55 && ((t - 0.55) / 0.45) * 1.1 > rnd(x / 2, y / 2, seed + 43) + dither(x, y) * 0.3 {
        c = under;
    }
    c
}

fn blade_clump(cv: &mut Cv, x: i32, y: i32, pal: &[Rgb; 6], h: i32, lean: i32) {
    for k in 0..3 {
        let bx = x + k - 1;
        let bh = h - (k % 2);
        for j in 0..bh {
            let px = bx + if j >= bh - 2 { lean } else { 0 };
            let c = if j >= bh - 1 {
                pal[4]
            } else if j >= bh / 2 {
                pal[3]
            } else {
                pal[2]
            };
            cv.set(px, y - j, c);
        }
    }
    cv.set(x + 2, y, pal[1]);
    cv.set(x - 2, y, pal[1]);
}

fn small_flower(cv: &mut Cv, x: i32, y: i32, petal: Rgb, heart: Rgb) {
    cv.set(x, y + 1, [38, 110, 44]);
    cv.set(x, y + 2, [30, 88, 40]);
    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        cv.set(x + dx, y + dy, petal);
    }
    cv.set(x, y, heart);
    cv.set(x - 1, y - 1, shade(petal, 1.12));
}

fn bell_flower(cv: &mut Cv, x: i32, y: i32, c: Rgb) {
    cv.set(x, y + 3, [34, 100, 42]);
    cv.set(x, y + 2, [40, 118, 46]);
    cv.set(x, y + 1, [48, 130, 50]);
    cv.set(x + 1, y, c);
    cv.set(x + 1, y + 1, shade(c, 0.78));
    cv.set(x, y - 1, shade(c, 1.15));
    cv.set(x - 1, y, c);
    cv.set(x - 1, y + 1, shade(c, 0.78));
}

fn toadstool(cv: &mut Cv, x: i32, y: i32) {
    cv.rect(x, y, 2, 3, [238, 232, 210]);
    cv.rect(x + 1, y, 1, 3, [200, 192, 172]);
    cv.rect(x - 2, y - 2, 6, 2, [214, 44, 44]);
    cv.rect(x - 1, y - 3, 4, 1, [232, 70, 60]);
    cv.rect(x - 2, y - 1, 6, 1, [150, 28, 40]);
    cv.set(x - 1, y - 2, [252, 248, 238]);
    cv.set(x + 2, y - 2, [252, 248, 238]);
    cv.set(x + 3, y + 2, [24, 56, 34]);
}

fn pebble(cv: &mut Cv, x: i32, y: i32, base: Rgb) {
    let p = ramp6(base);
    cv.rect(x, y, 3, 2, p[3]);
    cv.set(x, y, p[5]);
    cv.set(x + 1, y, p[4]);
    cv.rect(x + 1, y + 1, 2, 1, p[1]);
    cv.rect(x + 1, y + 2, 3, 1, [20, 40, 30]);
}

/// Scattered detail on the ground of a redone room: blades of grass, drifts of flowers, mushrooms, leaves and stones.
pub fn decorate(theme: Theme, seed: u32, cv: &mut Cv, ok: &dyn Fn(i32, i32) -> bool) {
    if theme == Theme::Viking {
        return crate::rimelands::decorate(seed, cv, ok);
    }
    if theme == Theme::Marble {
        return crate::marble::decorate(seed, cv, ok);
    }
    let n = |k: u32| (hash(k as i32, 7, seed) % 10_000) as f32 / 10_000.0;
    let p = pals();
    let forest = theme == Theme::Forest;
    // blades of grass in clumps
    let (count, pal) = if forest { (1100, &p.blades_forest) } else { (1500, &p.blades_meadow) };
    for i in 0..count {
        let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
        if ok(x, y) {
            let h = 3 + (n(i * 3 + 2) * 3.0) as i32;
            blade_clump(cv, x, y, pal, h, if i % 2 == 0 { 1 } else { -1 });
        }
    }
    // drifts of flowers: a few centres, each with a handful of blooms of one or two kinds
    let (drifts, per) = if forest { (9u32, 8u32) } else { (16, 10) };
    let meadow: [(Rgb, Rgb); 5] = [
        ([252, 252, 244], [250, 206, 60]),
        ([252, 214, 62], [236, 150, 30]),
        ([236, 98, 150], [252, 200, 220]),
        ([140, 150, 244], [250, 250, 255]),
        ([248, 140, 56], [252, 220, 90]),
    ];
    for k in 0..drifts {
        let (cx, cy) = (60.0 + n(900 + k) * 840.0, 70.0 + n(950 + k) * 400.0);
        let kind = (hash(k as i32, 3, seed) % 5) as usize;
        for j in 0..per {
            let a = n(1000 + k * 17 + j) * std::f32::consts::TAU;
            let r = n(1400 + k * 17 + j).sqrt() * 24.0;
            let (x, y) = ((cx + a.cos() * r) as i32, (cy + a.sin() * r * 0.6) as i32);
            if !ok(x, y) {
                continue;
            }
            if forest {
                // bluebells and wood anemones under the trees
                if kind % 2 == 0 {
                    bell_flower(cv, x, y, [112, 120, 246]);
                } else {
                    small_flower(cv, x, y, [250, 250, 246], [250, 214, 70]);
                }
            } else {
                let (petal, heart) = meadow[(kind + (j as usize % 2)) % 5];
                small_flower(cv, x, y, petal, heart);
            }
        }
    }
    if forest {
        // toadstools, fallen leaves, twigs and a few stones
        for i in 0..16 {
            let (x, y) = (60 + (n(i * 5 + 900) * 840.0) as i32, 60 + (n(i * 5 + 901) * 420.0) as i32);
            if ok(x, y) {
                toadstool(cv, x, y);
            }
        }
        let leaf: [Rgb; 4] = [[200, 138, 52], [184, 100, 48], [214, 180, 76], [150, 84, 46]];
        for i in 0..90 {
            let (x, y) = ((n(i * 3 + 3000) * AW as f32) as i32, (n(i * 3 + 3001) * AH as f32) as i32);
            if ok(x, y) {
                let c = leaf[(hash(i as i32, 1, seed) % 4) as usize];
                cv.set(x, y, c);
                cv.set(x + 1, y, shade(c, 0.8));
                if i % 3 == 0 {
                    cv.set(x, y - 1, shade(c, 1.15));
                }
            }
        }
        for i in 0..14 {
            let (x, y) = ((n(i * 5 + 4000) * AW as f32) as i32, (n(i * 5 + 4001) * AH as f32) as i32);
            if ok(x, y) && ok(x + 9, y + 3) {
                cv.line(x, y, x + 9, y + 3, [86, 56, 36]);
                cv.line(x, y - 1, x + 8, y + 2, [150, 106, 66]);
                cv.set(x + 4, y + 4, [24, 50, 34]);
            }
        }
        for i in 0..28 {
            let (x, y) = ((n(i * 5 + 5000) * AW as f32) as i32, (n(i * 5 + 5001) * AH as f32) as i32);
            if ok(x, y) {
                pebble(cv, x, y, [150, 150, 164]);
            }
        }
    } else {
        // chalk and flint
        for i in 0..44 {
            let (x, y) = ((n(i * 5 + 5000) * AW as f32) as i32, (n(i * 5 + 5001) * AH as f32) as i32);
            if ok(x, y) {
                pebble(cv, x, y, if i % 3 == 0 { [76, 80, 92] } else { [236, 230, 210] });
            }
        }
    }
}

/// The lit bank and shaded ditch of a hillfort rampart round an ellipse. Height is a ridge with a ditch beside it;
/// each pixel is lit by the slope of that height towards the light.
pub fn rampart(cv: &mut Cv, cx: f32, cy: f32, rx: f32, ry: f32, gap: f32, in_water: &dyn Fn(i32, i32) -> bool) {
    let p = pals();
    let k = rx.min(ry);
    // the rings are never true ellipses: the radius swells and shrinks as it goes round
    let t_of = |fx: f32, fy: f32| {
        let (ux, uy) = ((fx - cx) / rx, (fy - cy) / ry);
        let a = uy.atan2(ux);
        let wob = 1.0 + 0.055 * (a * 3.0 + 1.0).sin() + 0.03 * (a * 5.0 + 2.3).sin() + 0.02 * (a * 8.0).sin();
        ((ux * ux + uy * uy).sqrt() / wob - 1.0) * k
    };
    // the earthwork dies away into the ground on either side of the gate instead of stopping at a cut
    let taper = |fxx: f32| {
        let e = (((fxx - cx).abs() - gap) / 40.0).clamp(0.0, 1.0);
        e * e * (3.0 - 2.0 * e)
    };
    // a broad rounded bank with a shallow ditch outside it
    let height = |t: f32| {
        let ridge = (-(t + 1.5).powi(2) / 48.0).exp();
        let ditch = (-(t - 9.0).powi(2) / 26.0).exp();
        ridge * 1.0 - ditch * 0.5
    };
    // the bank stands up out of the ground: its screen position rises by BANK px at full height, so the near
    // (south) arc shows its whole outer face and the far (north) arc hides its back slope behind the crest
    const BANK: f32 = 5.0;
    let hgt = |fx: f32, fy: f32| height(t_of(fx, fy)) * taper(fx);
    let ground_y = |fx: f32, fy: f32| {
        let mut g = fy;
        for _ in 0..6 {
            g = 0.5 * g + 0.5 * (fy + BANK * hgt(fx, g));
        }
        g
    };
    for y in 0..AH {
        for x in 0..AW {
            let fx = x as f32;
            if taper(fx) <= 0.0 {
                continue;
            }
            let gy = ground_y(fx, y as f32);
            let t = t_of(fx, gy);
            if !(-18.0..=20.0).contains(&t) || in_water(x, y) {
                continue;
            }
            let h = |dx: f32, dy: f32| hgt(fx + dx, gy + dy);
            let (gx, gyy) = ((h(1.0, 0.0) - h(-1.0, 0.0)) * 0.5, (h(0.0, 1.0) - h(0.0, -1.0)) * 0.5);
            let (nx, ny) = (-gx * BANK, -gyy * BANK);
            let nz = (1.0 - nx * nx - ny * ny).max(0.1).sqrt();
            let lit = facing(nx, ny, nz);
            let hh = hgt(fx, gy);
            // the bank's shadow falls down-right on the ditch, as every cast shadow in the game does
            let mut shade = 0.0;
            for d in 1..=8 {
                let d = d as f32;
                if hgt(fx - 0.46 * d, gy - 0.20 * d) * BANK > hh * BANK + d * 0.9 {
                    shade = 0.2;
                    break;
                }
            }
            let mut l = 0.45 + lit * 0.38 + hh * 0.10 - shade;
            l += (vnoise(fx * 0.9, gy * 0.2, 91) - 0.5) * 0.12;
            // the crest is bare chalk where the turf has worn through
            let crest = (-(t + 1.5).powi(2) / 7.0).exp();
            if crest * taper(fx) > 0.7
                && lit > 0.2
                && vnoise(fx / 7.0, gy / 6.0, 17) > 0.56
                && rnd(x / 2, y / 2, 18) < 0.8
            {
                cv.set(x, y, p.chalk[tone(l + 0.1, x, y, 0.5)]);
            } else if hh < -0.25 || shade > 0.0 {
                cv.set(x, y, p.forest[tone(l + 0.05, x, y, 0.5)]);
            } else if hh.abs() > 0.04 {
                cv.set(x, y, p.meadow[tone(l, x, y, 0.5)]);
            }
        }
    }
}

/// A white horse cut into the hill: an abstract, flowing figure in the manner of the Uffington horse, cut as a
/// trench of chalk whose upper-left wall is in shadow.
pub fn chalk_horse(cv: &mut Cv, x: f32, y: f32, s: f32) {
    let p = pals();
    let mut mask = Cv::new(AW, AH);
    let mut stroke = |pts: &[(f32, f32)], w0: f32, w1: f32| {
        let pts: Vec<(f32, f32)> = pts.iter().map(|q| (x + q.0 * s, y + q.1 * s)).collect();
        let path = smooth_path(&pts);
        let n = path.len().max(2) - 1;
        for (i, seg) in path.windows(2).enumerate() {
            let w = (w0 + (w1 - w0) * i as f32 / n as f32) * s;
            mask.thick(seg[0].0, seg[0].1, seg[1].0, seg[1].1, w, w, [1, 1, 1]);
        }
    };
    stroke(&[(-38.0, 3.0), (-18.0, -2.0), (6.0, -3.0), (30.0, -8.0)], 9.0, 7.0); // body
    stroke(&[(30.0, -8.0), (40.0, -16.0), (48.0, -26.0)], 6.5, 4.6); // neck
    stroke(&[(48.0, -26.0), (58.0, -31.0), (68.0, -29.0), (77.0, -22.0)], 4.8, 2.6); // head and beak
    stroke(&[(48.0, -26.0), (51.0, -35.0)], 3.0, 2.0); // ear
    stroke(&[(-38.0, 3.0), (-46.0, 13.0), (-54.0, 23.0)], 5.4, 3.0); // hind legs
    stroke(&[(-30.0, 2.0), (-30.0, 14.0), (-35.0, 27.0)], 5.0, 3.0);
    stroke(&[(24.0, -5.0), (32.0, 10.0), (30.0, 23.0)], 5.2, 3.0); // fore legs
    stroke(&[(28.0, -6.0), (40.0, 6.0), (47.0, 15.0)], 5.0, 3.0);
    stroke(&[(-38.0, 3.0), (-54.0, -8.0), (-65.0, -6.0), (-71.0, 3.0)], 4.2, 2.2); // tail
    let inside = |px: i32, py: i32| mask.opaque(px, py);
    for py in 0..AH {
        for px in 0..AW {
            if !inside(px, py) {
                // a little spill of chalk dust beside the figure
                if (inside(px - 1, py) || inside(px, py - 1)) && rnd(px, py, 5) < 0.3 {
                    cv.set(px, py, p.chalk[2]);
                }
                continue;
            }
            // the upper-left wall of the trench is shadowed, the lower-right lip catches the light
            let l = if !inside(px - 1, py - 1) || !inside(px - 1, py) {
                0.2
            } else if !inside(px + 1, py + 1) || !inside(px + 1, py) {
                0.86
            } else {
                0.66 + (rnd(px, py, 6) - 0.5) * 0.14
            };
            let mut c = p.chalk[tone(l, px, py, 0.4)];
            // turf grows back into the figure in places
            if rnd(px / 2, py, 7) < 0.035 {
                c = p.meadow[3];
            }
            cv.set(px, py, c);
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// piers and the ground round big props
// ---------------------------------------------------------------------------------------------------------------

/// A timber pier: cross planks of uneven length and shade with dark gaps and nail heads, a stringer along each side,
/// round piles with lit tops every few paces, a rope slung between them and a shadow on the water to the lower right.
pub fn deck(cv: &mut Cv, d: (f32, f32, f32, f32), seed: u32, in_water: &dyn Fn(i32, i32) -> bool) {
    let wood = ramp6([150, 106, 64]);
    let pile = ramp6([108, 78, 52]);
    let (x0, y0, x1, y1) = (d.0 as i32, d.1 as i32, d.2 as i32, d.3 as i32);
    let vertical = (y1 - y0) > (x1 - x0);
    let width = if vertical { x1 - x0 } else { y1 - y0 };
    // shadow first, so the deck lies over it
    for y in y0 - 1..y1 + 5 {
        for x in x0 - 1..x1 + 5 {
            let inside = x >= x0 && x < x1 && y >= y0 && y < y1;
            if !inside && in_water(x, y) && ((x + y) & 1 == 0) {
                let (dx, dy) = (x - x1, y - y1);
                let near = if vertical { x >= x1 && dx < 4 && y > y0 } else { y >= y1 && dy < 4 && x > x0 };
                if near {
                    if let Some(c) = cv.get(x, y) {
                        cv.set(x, y, shade(c, 0.62));
                    }
                }
            }
        }
    }
    for y in y0..y1 {
        for x in x0..x1 {
            let (u, v) = if vertical { (y - y0, x - x0) } else { (x - x0, y - y0) };
            let plank = u / 5;
            let wet = in_water(x + if vertical { 6 } else { 0 }, y + if vertical { 0 } else { 6 }) as i32 as f32 * 0.08;
            let c = if v < 2 || v >= width - 2 {
                // the stringers along the edges: lit on the near side, dark on the far
                wood[if v < 1 {
                    4
                } else if v < 2 {
                    3
                } else if v == width - 1 {
                    0
                } else {
                    1
                }]
            } else if u % 5 == 4 {
                wood[0]
            } else {
                let l = 0.46 + (rnd(plank, seed as i32, 3) - 0.5) * 0.3 + (rnd(plank, 1, seed) - 0.5) * 0.0 - wet
                    + (vnoise(u as f32 * 0.2, v as f32 * 1.5, seed) - 0.5) * 0.1
                    + if v < 4 { 0.06 } else { 0.0 };
                // each plank ends a little short or long of the edge, and has a nail at each end
                let nail = u % 5 == 1 && (v == 3 || v == width - 4);
                if nail { wood[1] } else { wood[tone(l, x, y, 0.4)] }
            };
            cv.set(x, y, c);
        }
    }
    // piles at both edges every 26 pixels, and a rope between neighbours
    let len = if vertical { y1 - y0 } else { x1 - x0 };
    let mut k = 6;
    while k < len - 3 {
        for side in 0..2 {
            let (px, py) = if vertical {
                (if side == 0 { x0 - 1 } else { x1 } as f32, (y0 + k) as f32)
            } else {
                ((x0 + k) as f32, if side == 0 { y0 - 1 } else { y1 } as f32)
            };
            lump(cv, px, py, 2.4, 2.4, &pile, k as u32 + side as u32 * 7, 0.05, 0.0, 0.0);
            cv.set(px as i32 - 1, py as i32 - 1, pile[5]);
            if in_water(px as i32, py as i32 + 3) || vertical {
                cv.rect(px as i32 - 1, py as i32 + 2, 3, 3, pile[1]);
            }
        }
        k += 26;
    }
    // a mooring bollard at the seaward end
    let (bx, by) = if vertical { ((x0 + x1) / 2, y1 - 3) } else { (x1 - 3, (y0 + y1) / 2) };
    lump(cv, bx as f32, by as f32, 2.6, 2.6, &pile, 5, 0.04, 0.05, 0.0);
}

/// Worn earth and flattened turf round the foot of big props, so they stand in the ground instead of on it. The ground
/// colour underneath is kept and only darkened and warmed, in a dithered, irregular patch.
pub fn skirts(cv: &mut Cv, props: &[crate::world::Prop], seed: u32) {
    use crate::props::Kind;
    for p in props {
        let (rx, ry, warm): (f32, f32, Rgb) = match p.kind {
            Kind::Roundhouse => (46.0, 11.0, [150, 118, 78]),
            Kind::Trilithon => (44.0, 9.0, [120, 112, 90]),
            Kind::StandingStone => (16.0, 5.5, [120, 112, 90]),
            Kind::Cauldron => (24.0, 8.0, [86, 70, 58]),
            Kind::Bonfire => (30.0, 10.0, [80, 66, 56]),
            Kind::AncientOak => (42.0, 11.0, [138, 104, 56]),
            Kind::Barrel => (14.0, 5.0, [140, 108, 70]),
            Kind::ForestTree => (16.0, 4.5, [118, 88, 56]),
            _ => continue,
        };
        let (cx, cy) = (p.x, p.y - 2.0);
        for y in (cy - ry - 1.0) as i32..(cy + ry + 2.0) as i32 {
            for x in (cx - rx - 1.0) as i32..(cx + rx + 2.0) as i32 {
                let (dx, dy) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry);
                let r2 = dx * dx + dy * dy + (vnoise(x as f32 * 0.2, y as f32 * 0.3, seed) - 0.5) * 0.5;
                if r2 >= 1.0 {
                    continue;
                }
                let strength = (1.0 - r2).clamp(0.0, 1.0);
                if strength * 1.1 + 0.05 > dither(x, y) + rnd(x, y, seed + 2) * 0.3 {
                    if let Some(c) = cv.get(x, y) {
                        cv.set(x, y, shade(mix(c, warm, 0.5 * strength + 0.1), 0.92));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::props::{self, Kind};

    /// The redesigned sprites must stay anchored inside their canvas, paint something in every variant, and be at
    /// least as wide as the ground they block, so that nothing solid is invisible.
    #[test]
    fn redesigned_sprites_cover_their_footprints() {
        use crate::world::R;
        let kinds = [
            Kind::AncientOak,
            Kind::StandingStone,
            Kind::Trilithon,
            Kind::Barrow,
            Kind::Roundhouse,
            Kind::Cauldron,
            Kind::Currach,
            Kind::Barrel,
            Kind::Bonfire,
        ];
        for k in kinds {
            for v in 0..8 {
                let s = props::sprite(k, v);
                assert!((0..s.cv.w).contains(&s.ox) && (0..s.cv.h).contains(&s.oy), "{k:?} {v}: anchor outside");
                let (mut x0, mut x1, mut count) = (s.cv.w, 0, 0);
                for y in 0..s.cv.h {
                    for x in 0..s.cv.w {
                        if s.cv.opaque(x, y) {
                            x0 = x0.min(x);
                            x1 = x1.max(x + 1);
                            count += 1;
                        }
                    }
                }
                assert!(count > 200, "{k:?} {v}: almost empty");
                for f in props::footprint(k) {
                    let r = R::new(f.0, f.1, f.2, f.3);
                    assert!(
                        (s.ox + r.x0 as i32) >= x0 - 1 && (s.ox + r.x1 as i32) <= x1 + 1,
                        "{k:?} {v}: its footprint is wider than its picture"
                    );
                }
            }
        }
        let t = props::sprite(Kind::ForestTree, 1);
        assert_eq!((t.cv.w, t.cv.h, t.ox, t.oy), (86, 94, 43, 85));
    }

    #[test]
    fn variants_of_the_new_designs_differ() {
        for k in [Kind::Roundhouse, Kind::StandingStone, Kind::Trilithon, Kind::Barrel, Kind::Currach] {
            let a = props::sprite(k, 0);
            let b = props::sprite(k, 1);
            assert_ne!(a.cv.px, b.cv.px, "{k:?} should have more than one look");
        }
    }

    #[test]
    fn trees_differ_from_seed_to_seed_but_not_between_runs() {
        let a = props::sprite(Kind::ForestTree, 1);
        let b = props::sprite(Kind::ForestTree, 2);
        let a2 = props::sprite(Kind::ForestTree, 1);
        assert_eq!(a.cv.px, a2.cv.px, "painting must be deterministic");
        assert_ne!(a.cv.px, b.cv.px, "two trees should not be identical");
    }

    #[test]
    fn the_light_comes_from_the_upper_left_on_stones() {
        let s = props::sprite(Kind::Trilithon, 0);
        // on the left upright the face that looks at the light is brighter than its flank
        let lum = |x: i32, y: i32| s.cv.get(x, y).map(|c| c[0] as i32 + c[1] as i32 + c[2] as i32).unwrap_or(0);
        let face: i32 = (12..16).map(|x| lum(x, 45)).sum();
        let flank: i32 = (25..29).map(|x| lum(x, 45)).sum();
        assert!(face > flank, "face {face} should be lighter than flank {flank}");
    }

    #[test]
    fn water_animates_and_stays_in_the_palette_range() {
        let frames: Vec<Vec<Rgb>> = (0..4)
            .map(|ph| (0..400).map(|i| water(10.0 + (i % 40) as f32, 100 + i, 200 + i / 3, ph, 4, 9)).collect())
            .collect();
        assert_ne!(frames[0], frames[1], "the sea should move between frames");
        assert!(frames.iter().flatten().all(|c| c.iter().all(|v| *v > 20)), "the sea should never be black");
    }

    #[test]
    fn paths_are_lit_on_the_lower_right_bank() {
        // at the edge of a path, the bank whose outward direction is lower-right faces the light
        let lit: i32 =
            (0..60).map(|i| path_pixel(Theme::Forest, 0.9, (0.7, 0.7), 100 + i, 50, 3)).map(|c| c[0] as i32).sum();
        let dark: i32 =
            (0..60).map(|i| path_pixel(Theme::Forest, 0.9, (-0.7, -0.7), 100 + i, 50, 3)).map(|c| c[0] as i32).sum();
        assert!(lit > dark, "lit {lit} should exceed shadowed {dark}");
    }

    #[test]
    fn only_the_finished_clusters_use_the_new_painters() {
        assert!(redone(Theme::Forest) && redone(Theme::Downs) && redone(Theme::Viking) && redone(Theme::Marble));
        for t in [Theme::Greece, Theme::Egypt, Theme::China, Theme::Japan, Theme::Arctic] {
            assert!(!redone(t), "{t:?} has not been redone yet");
        }
    }

    #[test]
    fn the_hillfort_paints_every_pixel() {
        let rooms = crate::rooms::build();
        let cv = crate::world::paint_ground(&rooms[crate::rooms::HILLFORT], 0);
        assert!(cv.px.iter().all(|p| p[3] == 255), "the ground must have no holes");
    }
}
