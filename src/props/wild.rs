//! The shared wild growth: the broadleaf tree, bush, fern and rock, and the grass blades and clumps.

#![allow(clippy::too_many_arguments)]

use super::*;
use crate::paint::{Stone, faceted, lichen6, lump, ramp6, rough_poly, specks, trunk6};

/// Natural variety between trees of one kind: some lean yellow-green, some blue-green.
pub(super) fn varied(c: Rgb, seed: u32) -> Rgb {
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
pub(super) fn crown(seed: u32, canopy: Rgb, bark: Rgb, size: f32) -> Cv {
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
