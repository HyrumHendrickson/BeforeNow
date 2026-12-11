//! The Marble Dominion, painted: the ground, roads, forum paving, sea and quays of Imperial Rome.
//!
//! The country is warm and dry: sun-bleached grass and golden stubble over terra rossa and pale tufa, roads of fitted
//! basalt polygons between kerbs, forum pavements of travertine slabs, a clear Mediterranean sea and stone moles. The
//! sprites live in `rome_props.rs`; the lighting model (six hue-shifted tones, light from the upper left) is the one in
//! `paint.rs`. `hollows.rs` hands the Roman theme to the painters here, so `world.rs` has one switch for every redone
//! cluster.

#![allow(clippy::too_many_arguments)]

use crate::canvas::{Cv, Rgb, dither, hash, mix, rnd, shade, vnoise};
use crate::paint::{LIGHT, lump, ramp6, tone};
use crate::world::{AH, AW, Prop};
use std::sync::OnceLock;

struct Pals {
    turf: [Rgb; 6],
    dry: [Rgb; 6],
    terra: [Rgb; 6],
    tufa: [Rgb; 6],
    scrub: [Rgb; 6],
    basalt: [Rgb; 6],
    kerb: [Rgb; 6],
    travertine: [Rgb; 6],
    marble: [Rgb; 6],
    sand: [Rgb; 6],
    blades: [Rgb; 6],
    moss: [Rgb; 6],
    sky: [Rgb; 6],
}

fn pals() -> &'static Pals {
    static P: OnceLock<Pals> = OnceLock::new();
    P.get_or_init(|| Pals {
        turf: ramp6([122, 134, 74]),
        dry: ramp6([178, 158, 86]),
        terra: ramp6([160, 106, 76]),
        tufa: ramp6([188, 172, 140]),
        scrub: ramp6([102, 116, 76]),
        basalt: ramp6([128, 120, 116]),
        kerb: ramp6([176, 170, 160]),
        travertine: ramp6([208, 192, 158]),
        marble: ramp6([226, 222, 212]),
        sand: ramp6([218, 200, 156]),
        blades: ramp6([130, 148, 72]),
        moss: ramp6([84, 124, 70]),
        sky: ramp6([140, 180, 206]),
    })
}

fn sstep(e: f32) -> f32 {
    let e = e.clamp(0.0, 1.0);
    e * e * (3.0 - 2.0 * e)
}

/// How much of each ground cover a room has, by its seed: golden dry grass, terra rossa earth, maquis scrub (0..1).
fn mood(seed: u32) -> (f32, f32, f32) {
    match seed {
        404 => (0.34, 0.22, 0.20), // the Grand Forum: trimmed grass round the paving
        414 => (0.30, 0.22, 0.10), // the Sand Arena: dusty, trodden fields
        424 => (0.42, 0.20, 0.30), // Cypress Road: open country and scrub
        434 => (0.30, 0.16, 0.34), // Lantern Harbor: salt-bitten maquis above the quay
        _ => (0.34, 0.16, 0.20),
    }
}

/// Coverage 0..1 of a ground cover whose field is `v`, when the room has `amount` of it.
fn cover(v: f32, amount: f32) -> f32 {
    sstep((v - (1.0 - amount * 0.55)) / 0.07)
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Cover {
    Terra,
    Scrub,
    Dry,
    Turf,
}

/// Which ground cover grows at a pixel: bare earth, scrub, dry grass or plain turf.
fn cover_at(x: i32, y: i32, seed: u32) -> Cover {
    let (fx, fy) = (x as f32, y as f32);
    let (dry_a, terra_a, scrub_a) = mood(seed);
    let jit = rnd(x / 2, y / 2, seed + 40);
    let dry = vnoise(fx / 54.0 + fy / 130.0, fy / 40.0, seed + 3);
    let terra = vnoise(fx / 36.0, fy / 30.0 - fx / 200.0, seed + 7);
    let scrub = vnoise(fx / 62.0, fy / 50.0, seed + 11);
    if cover(terra, terra_a) > jit * 0.9 + 0.05 {
        Cover::Terra
    } else if cover(scrub, scrub_a) > jit * 0.9 + 0.05 {
        Cover::Scrub
    } else if cover(dry, dry_a) > jit * 0.9 + 0.05 {
        Cover::Dry
    } else {
        Cover::Turf
    }
}

/// A ground pixel of the Marble Dominion: terra rossa, maquis, dry grass and turf in broad drifts, lit by hard sun.
pub fn terrain(x: i32, y: i32, seed: u32, n: f32) -> Rgb {
    let p = pals();
    let (fx, fy) = (x as f32, y as f32);
    let blade = vnoise(fx * 0.55, fy * 0.22, seed + 5) - 0.5;
    // hard Mediterranean light: broad bright patches and long soft shade
    let sun = vnoise(fx / 30.0, fy / 22.0, seed + 21) * 0.6 + vnoise(fx / 10.0, fy / 9.0, seed + 22) * 0.4;
    let l = 0.32 + n * 0.46 + blade * 0.10 + (sun - 0.5) * 0.26;
    match cover_at(x, y, seed) {
        // terra rossa: bare red earth where the turf is worn thin
        Cover::Terra => {
            let mut lum = l - 0.02;
            if rnd(x, y, seed + 18) < 0.03 {
                lum += 0.28; // a chip of limestone
            }
            let earth = mix(p.terra[tone(lum, x, y, 0.45)], p.tufa[tone(lum, x, y, 0.45)], 0.18);
            mix(earth, p.turf[tone(l, x, y, 0.6)], 0.25)
        }
        // maquis: low grey-green scrub, rosemary and myrtle
        Cover::Scrub => p.scrub[tone(l + 0.02, x, y, 0.55)],
        // golden stubble and dry grass
        Cover::Dry => mix(p.dry[tone(l + 0.05, x, y, 0.55)], p.turf[tone(l, x, y, 0.6)], 0.3),
        // plain turf, bleached a little towards the sun
        Cover::Turf => {
            let t = tone(l, x, y, 0.6);
            let bleach = vnoise(fx / 44.0, fy / 38.0, seed + 77);
            mix(p.turf[t], p.dry[t], ((0.46 - bleach) / 0.2).clamp(0.0, 1.0) * 0.4)
        }
    }
}

/// A road pixel: a Roman road of fitted basalt polygons (silex), set between kerb stones, worn smooth and a little
/// darker where the cart wheels run. `t` is the distance from the centre line as a fraction of the half width and `g`
/// points outwards, so that the bank on the upper left is in shadow.
pub fn path_pixel(t: f32, g: (f32, f32), x: i32, y: i32, seed: u32) -> Rgb {
    let p = pals();
    let s = g.0 * LIGHT.0 + g.1 * LIGHT.1;
    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
    // polygonal paving: every pixel belongs to the nearest of a jittered lattice of stones
    const S: i32 = 12;
    let (cx, cy) = (x.div_euclid(S), y.div_euclid(S));
    let (mut d1, mut d2) = (f32::MAX, f32::MAX);
    let mut best = (0.0f32, 0.0f32, 0u32);
    for j in -1..=1 {
        for i in -1..=1 {
            let (gx, gy) = (cx + i, cy + j);
            let px = (gx * S) as f32 + 1.5 + rnd(gx, gy, seed + 61) * (S as f32 - 3.0);
            let py = (gy * S) as f32 + 1.5 + rnd(gx, gy, seed + 62) * (S as f32 - 3.0);
            let d = (fx - px).hypot(fy - py);
            if d < d1 {
                d2 = d1;
                d1 = d;
                best = (px, py, hash(gx, gy, seed + 63));
            } else if d < d2 {
                d2 = d;
            }
        }
    }
    let gap = d2 - d1;
    let edge = t > 0.80;
    let bank = sstep((t - 0.62) / 0.38);
    if t > 0.94 {
        // grass creeping in over the kerb, ragged
        if rnd(x, y / 2, seed + 26) < (t - 0.94) * 9.0 {
            return p.turf[tone(0.38, x, y, 0.4)];
        }
    }
    if gap < 1.0 {
        // the joint: dark, with a little moss in the damp
        return if vnoise(fx * 0.3, fy * 0.3, seed + 2) > 0.58 && !edge {
            p.moss[tone(0.30, x, y, 0.4)]
        } else {
            p.basalt[tone(0.10, x, y, 0.3)]
        };
    }
    // the kerb: a course of pale limestone blocks along each edge, cut square
    if edge {
        let along = (fx * 0.7 + fy * 0.7) as i32;
        let blk = hash(along.div_euclid(11), (t * 0.0) as i32, seed + 70);
        let mut l = 0.54 + ((blk % 100) as f32 / 100.0 - 0.5) * 0.2 - s * 0.30 * bank;
        if along.rem_euclid(11) == 0 {
            l -= 0.22;
        }
        if t > 0.97 {
            l -= 0.2;
        }
        return p.kerb[tone(l, x, y, 0.4)];
    }
    let base = 0.40 + ((best.2 % 100) as f32 / 100.0 - 0.5) * 0.22;
    // each stone is slightly domed
    let (dx, dy) = ((fx - best.0) / 6.0, (fy - best.1) / 6.0);
    let mut l = base - (dx * LIGHT.0.abs() + dy * LIGHT.1.abs()) * 0.22 + (rnd(x, y, seed + 64) - 0.5) * 0.06;
    if gap < 2.2 {
        l += if dx + dy < 0.0 { 0.12 } else { -0.12 };
    }
    // the wheel ruts: stone polished smooth and a shade darker, with a trace of rain in the deepest
    if (t - 0.40).abs() < 0.10 {
        l -= 0.06;
        if vnoise(fx / 11.0, fy / 11.0, seed + 24) > 0.86 {
            return p.sky[tone(0.40 + (rnd(x, y, seed + 25) - 0.5) * 0.2, x, y, 0.3)];
        }
    }
    // a few stones are tinted reddish or green-grey, as they were quarried from different flows
    let c = p.basalt[tone(l, x, y, 0.4)];
    match best.2 % 7 {
        0 => mix(c, [150, 112, 100], 0.2),
        1 => mix(c, [100, 126, 120], 0.2),
        _ => c,
    }
}

/// A forum pavement pixel: square flagstones of travertine laid in a grid, each slightly domed and lit from the upper
/// left with fine joints, a darker marble border stone every few slabs. It is a floor seen from above, so the joints
/// run in a plain grid and never in courses like a wall. `edge` is the kerb round the pavement.
pub fn plaza_pixel(x: i32, y: i32, edge: bool, seed: u32) -> Rgb {
    let p = pals();
    const S: i32 = 24;
    let (col, row) = (x.div_euclid(S), y.div_euclid(S));
    let (u, v) = (x.rem_euclid(S), y.rem_euclid(S));
    let id = hash(col, row, seed + 51);
    if u == S - 1 || v == S - 1 {
        return p.travertine[tone(0.14, x, y, 0.2)];
    }
    let base = 0.54 + ((id % 100) as f32 / 100.0 - 0.5) * 0.12;
    let (dx, dy) = ((u as f32 - S as f32 / 2.0) / (S as f32 / 2.0), (v as f32 - S as f32 / 2.0) / (S as f32 / 2.0));
    let mut l = base - (dx * LIGHT.0.abs() + dy * LIGHT.1.abs()) * 0.1;
    if u == 0 || v == 0 {
        l += 0.08;
    } else if u == S - 2 || v == S - 2 {
        l -= 0.07;
    }
    l += (vnoise(x as f32 * 0.3, y as f32 * 0.3, seed + 57) - 0.5) * 0.08;
    if rnd(x, y, seed + 58) < 0.012 {
        l -= 0.12;
    }
    if edge {
        l -= 0.2;
    }
    let c = p.travertine[tone(l, x, y, 0.4)];
    // a few inlaid slabs of grey marble, and some that lean warm
    if (col + row * 3).rem_euclid(7) == 0 && u > 2 && u < S - 4 && v > 2 && v < S - 4 {
        return mix(c, [150, 156, 168], 0.5);
    }
    match id % 5 {
        0 => mix(c, [214, 172, 150], 0.12),
        1 => mix(c, [176, 180, 184], 0.12),
        _ => c,
    }
}

/// Water at depth `d` (art pixels from the shore) in animation frame `phase` of `frames`. A clear Mediterranean: pale
/// turquoise over the sand, a dense blue beyond, a net of caustic light drifting over the shallows, long swell lines
/// and a gentle lace of surf. Every term is periodic in the frame, so the loop is seamless.
pub fn water(d: f32, x: i32, y: i32, phase: u32, frames: u32, seed: u32) -> Rgb {
    let (fx, fy) = (x as f32, y as f32);
    let ph = phase as f32 * std::f32::consts::TAU / frames as f32;
    let (cs, sn) = (ph.cos(), ph.sin());
    const STOPS: [Rgb; 6] =
        [[132, 218, 204], [92, 190, 196], [60, 160, 190], [42, 128, 176], [32, 98, 156], [24, 72, 126]];
    let deep = (d / 86.0).clamp(0.0, 1.0);
    let swell = vnoise(fx / 34.0 + cs * 0.3, fy / 16.0 + sn * 0.3, seed + 31);
    let i = (deep * 4.4 + (swell - 0.5) * 0.4 + dither(x, y) * 0.55 + 0.3).floor().clamp(0.0, 5.0) as usize;
    let mut c = STOPS[i];
    // caustics: a net of bright threads where light is focused by the ripples, strongest over the sand
    if d < 70.0 {
        let a = vnoise(fx / 9.0 + cs * 1.3, fy / 7.0 + sn * 1.3, seed + 60);
        let b = vnoise(fx / 9.0 - sn * 1.3 + 40.0, fy / 7.0 + cs * 1.3 + 40.0, seed + 61);
        let net = 1.0 - ((a - b).abs() * 7.0).min(1.0);
        if net > 0.82 {
            let fade = 1.0 - (d / 70.0).clamp(0.0, 1.0);
            c = mix(c, [236, 252, 240], (net - 0.82) * 4.0 * fade * 0.65);
        }
    }
    // dark weed on the sea floor in patches
    if (10.0..40.0).contains(&d) && vnoise(fx / 17.0, fy / 12.0, seed + 62) > 0.8 {
        c = mix(c, [60, 128, 124], 0.22);
    }
    // long swell lines drifting shoreward, broken into dashes
    let w = (fy * 0.5 + (fx * 0.05 + ph).sin() * 2.0 + swell * 3.0 - ph).sin();
    if w > 0.972 && vnoise(fx / 9.0, fy / 24.0, seed + 33) > 0.54 {
        c = mix(c, [226, 244, 248], 0.4);
    } else if w < -0.975 && vnoise(fx / 11.0, fy / 24.0, seed + 34) > 0.58 {
        c = shade(c, 0.9);
    }
    // sun glints: a few bright points that live for part of the loop
    if rnd(x / 2, y / 2, seed + 35) < 0.006 && (ph + rnd(x / 2, y / 2, seed + 39) * std::f32::consts::TAU).sin() > 0.8 {
        c = [250, 252, 246];
    }
    // sand shows through the shallows, then the lace of surf
    if d < 14.0 {
        c = mix(c, [226, 210, 168], (1.0 - d / 14.0) * 0.38);
    }
    let lap = 2.0 + 1.5 * (ph + fy * 0.05 + vnoise(fy / 12.0, 4.0, seed) * 4.0).sin();
    if d < lap {
        let lace = rnd(x / 2, y / 2, seed + 36);
        c = if d < lap - 1.2 || lace < 0.7 { [244, 250, 248] } else { mix(c, [220, 242, 240], 0.7) };
    } else if d < lap + 4.0 && d > lap + 2.6 && vnoise(fx / 7.0 + cs * 0.8, fy / 7.0 + sn * 0.8, seed + 37) > 0.58 {
        c = mix(c, [230, 246, 246], 0.55);
    }
    c
}

/// The shore between the water (`d` is negative) and the ground `under` it: pale sand and rounded pebbles, a dark line of
/// posidonia weed where the tide reaches, a bleached log, and marram and thrift giving way to the ground in a dithered
/// edge.
pub fn beach(d: f32, x: i32, y: i32, seed: u32, under: Rgb) -> Rgb {
    let p = pals();
    let t = ((-d) / 9.0).clamp(0.0, 1.0);
    let wet = (1.0 - (-d / 2.6).clamp(0.0, 1.0)) * 0.2;
    let id = rnd(x.div_euclid(2), y.div_euclid(2), seed + 41);
    let grain = (rnd(x, y, seed + 42) - 0.5) * 0.12;
    let mut l = 0.58 + t * 0.14 - wet + grain;
    // pebbles are rounded knots of two pixels, a lit upper-left corner on each
    if id > 0.82 {
        l += (id - 0.82) * 0.9 - 0.06;
        if x.rem_euclid(2) == 0 && y.rem_euclid(2) == 0 {
            l += 0.1;
        } else if x.rem_euclid(2) == 1 && y.rem_euclid(2) == 1 {
            l -= 0.14;
        }
    }
    let mut c = p.sand[tone(l, x, y, 0.35)];
    if id > 0.96 {
        c = mix(c, [206, 150, 128], 0.5); // a terracotta shard worn smooth
    }
    // posidonia weed thrown up along the tide line
    if d > -2.6 && d < -0.8 && vnoise(x as f32 / 6.0, y as f32 / 2.0, seed + 43) > 0.5 {
        c = [[78, 70, 44], [102, 88, 52], [58, 56, 38]][(rnd(x, y, seed + 44) * 3.0) as usize % 3];
    }
    if t > 0.5 {
        // marram and thrift take over, then the ground
        if rnd(x, y / 2, seed + 46) < (t - 0.5) * 0.34 {
            c = p.dry[tone(0.5 + (rnd(x, y, seed + 47) - 0.5) * 0.4, x, y, 0.3)];
        }
        if ((t - 0.5) / 0.5) * 1.1 > rnd(x / 2, y / 2, seed + 48) + dither(x, y) * 0.3 {
            c = under;
        }
    }
    c
}

/// A stone mole seen from above and a little in front: a deck of travertine slabs laid across its length with a lit
/// coping on the left and a shaded one on the right, then the stone face below the near edge (the end that reaches the
/// sea, or the front of a quay), bollards with iron rings, and a soft shadow on the water to the lower right. The faces
/// are drawn only where water lies below them.
pub fn deck(cv: &mut Cv, d: (f32, f32, f32, f32), seed: u32, in_water: &dyn Fn(i32, i32) -> bool) {
    let stone = ramp6([204, 190, 158]);
    let face = ramp6([156, 146, 126]);
    let (x0, y0, x1, y1) = (d.0 as i32, d.1 as i32, d.2 as i32, d.3 as i32);
    let vertical = (y1 - y0) > (x1 - x0);
    let drop = 8;
    // the shadow on the water, to the right and below
    for y in y0..y1 + drop + 6 {
        for x in x0 + 2..x1 + 8 {
            let inside = x >= x0 && x < x1 && y >= y0 && y < y1;
            let right = vertical && x >= x1 && x < x1 + 6 && y > y0 + 4;
            let below = y >= y1 && y < y1 + drop + 4 && x > x0 + 4;
            if !inside && (right || below) && in_water(x, y) && (x + y) & 1 == 0 {
                if let Some(c) = cv.get(x, y) {
                    cv.set(x, y, shade(c, 0.64));
                }
            }
        }
    }
    // the face under the near edge: a quay's front, or a pier's end, with courses and a dark waterline
    for k in 0..drop {
        for x in x0..x1 + if vertical { 3 } else { 0 } {
            if in_water(x, y1 + k) || k == 0 {
                let course = k % 4 == 3;
                let l = 0.5 - k as f32 * 0.025 - if course { 0.08 } else { 0.0 } + (rnd(x / 3, k, seed) - 0.5) * 0.06;
                cv.set(x, y1 + k, face[tone(l, x, y1 + k, 0.4)]);
            }
        }
    }
    // the side face of a pier on its right, in shade
    if vertical {
        for y in y0..y1 + drop {
            for x in x1..x1 + 3 {
                if y < y1 + drop && (in_water(x, y) || y < y1) {
                    let t = if x == x1 { 3 } else { 1 };
                    cv.set(x, y, face[t.min(if y < y0 + 3 { 4 } else { 3 })]);
                }
            }
        }
    }
    // the deck: slabs laid across the length, each domed a little
    let width = if vertical { x1 - x0 } else { y1 - y0 };
    for y in y0..y1 {
        for x in x0..x1 {
            let (u, v) = if vertical { (y - y0, x - x0) } else { (x - x0, y - y0) };
            let slab = u / 14;
            let c = if v < 2 {
                stone[if v == 0 { 5 } else { 4 }]
            } else if v >= width - 2 {
                stone[if v == width - 1 { 2 } else { 3 }]
            } else if u % 14 == 13 {
                stone[1]
            } else {
                let l = 0.54
                    + (rnd(slab, 3, seed + 3) - 0.5) * 0.14
                    + (vnoise(x as f32 * 0.4, y as f32 * 0.4, seed) - 0.5) * 0.08
                    - (v as f32 / width as f32 - 0.5) * 0.08;
                stone[tone(l, x, y, 0.4)]
            };
            cv.set(x, y, c);
        }
    }
    // bollard stones with iron rings along the coping
    let len = if vertical { y1 - y0 } else { x1 - x0 };
    let mut k = 14;
    while k < len - 6 {
        for side in 0..2 {
            let (px, py) = if vertical {
                (if side == 0 { x0 + 4 } else { x1 - 5 }, y0 + k)
            } else {
                (x0 + k, if side == 0 { y0 + 4 } else { y1 - 5 })
            };
            lump(cv, px as f32, py as f32, 3.0, 3.0, &stone, k as u32 + side as u32 * 5, 0.05, 0.05, 0.0);
            cv.set(px - 1, py - 1, stone[5]);
            cv.set(px, py + 1, [96, 100, 112]);
        }
        k += 34;
    }
}

// ---------------------------------------------------------------------------------------------------------------
// scattered detail
// ---------------------------------------------------------------------------------------------------------------

fn tuft(cv: &mut Cv, x: i32, y: i32, pal: &[Rgb; 6], h: i32, lean: i32) {
    for k in 0..3 {
        let bx = x + k - 1;
        let bh = h - (k % 2);
        for j in 0..bh {
            let px = bx + if j >= bh - 2 { lean } else { 0 };
            let c = if j >= bh - 1 {
                pal[5]
            } else if j >= bh / 2 {
                pal[4]
            } else {
                pal[3]
            };
            cv.set(px, y - j, c);
        }
    }
    cv.set(x - 2, y, pal[1]);
    cv.set(x + 2, y, pal[1]);
}

/// A poppy: a thin green stalk and a red cup with a dark eye.
fn poppy(cv: &mut Cv, x: i32, y: i32) {
    cv.set(x, y + 3, [64, 110, 54]);
    cv.set(x, y + 2, [76, 124, 58]);
    cv.set(x, y + 1, [86, 136, 62]);
    cv.rect(x - 1, y - 1, 3, 2, [214, 44, 40]);
    cv.set(x - 1, y - 1, [240, 78, 62]);
    cv.set(x, y - 2, [226, 56, 48]);
    cv.set(x, y, [44, 30, 34]);
}

/// A tuft of wild fennel: a green haze under flat yellow umbels.
fn fennel(cv: &mut Cv, x: i32, y: i32) {
    for k in 0..6 {
        cv.set(x, y + k, if k < 2 { [210, 196, 70] } else { [102, 148, 70] });
    }
    cv.set(x - 1, y + 3, [118, 160, 78]);
    cv.set(x + 1, y + 4, [118, 160, 78]);
    cv.rect(x - 2, y - 1, 5, 1, [236, 214, 84]);
    cv.rect(x - 1, y - 2, 3, 1, [248, 230, 110]);
    cv.set(x - 2, y, [206, 184, 66]);
    cv.set(x + 2, y, [206, 184, 66]);
}

/// A cushion of wild thyme in bloom.
fn thyme(cv: &mut Cv, x: i32, y: i32, seed: u32) {
    let pal = ramp6([100, 134, 90]);
    lump(cv, x as f32, y as f32 - 1.0, 4.4, 2.8, &pal, seed, 0.2, 0.0, 0.3);
    for i in 0..5 {
        let (dx, dy) = (rnd(i, 1, seed) * 7.0 - 3.5, rnd(i, 2, seed) * 3.4 - 3.0);
        cv.set(x + dx as i32, y + dy as i32, [206, 140, 196]);
    }
}

/// A rosette of acanthus: broad lobed leaves lit from the upper left, the plant of the Corinthian capital.
fn acanthus(cv: &mut Cv, x: i32, y: i32, seed: u32) {
    let pal = ramp6([70, 130, 78]);
    for k in 0..5 {
        let a = -0.3 - k as f32 * 0.62 + rnd(k, 1, seed) * 0.2;
        let (lx, ly) = (x as f32 + a.cos() * 4.0, y as f32 + a.sin() * 2.4);
        lump(cv, lx, ly, 3.4, 1.9, &pal, seed + k as u32 * 3, 0.2, 0.0, 0.2);
    }
    // the flower spike in the middle: white and mauve hoods
    if seed % 2 == 0 {
        cv.line(x, y - 1, x, y - 8, [88, 130, 74]);
        for j in 0..4 {
            cv.set(x - 1, y - 4 - j, [236, 226, 238]);
            cv.set(x + 1, y - 5 - j, [166, 116, 140]);
        }
    }
}

/// A fallen stone pine cone.
fn cone(cv: &mut Cv, x: i32, y: i32) {
    cv.rect(x, y, 3, 2, [140, 92, 54]);
    cv.set(x, y, [190, 134, 82]);
    cv.set(x + 1, y + 1, [96, 60, 40]);
    cv.set(x + 2, y + 1, [74, 46, 34]);
}

fn pebble(cv: &mut Cv, x: i32, y: i32, base: Rgb) {
    let p = ramp6(base);
    cv.rect(x, y, 3, 2, p[3]);
    cv.set(x, y, p[5]);
    cv.set(x + 1, y, p[4]);
    cv.rect(x + 1, y + 1, 2, 1, p[1]);
    cv.rect(x + 1, y + 2, 3, 1, [48, 40, 40]);
}

/// A broken piece of marble in the grass: a fluted block with a clean break.
fn marble_chip(cv: &mut Cv, x: i32, y: i32, v: u32) {
    let p = pals();
    let w = 6 + (v % 3) as i32 * 2;
    for j in 0..4 {
        for i in 0..w {
            let l = 0.62 - (j as f32) * 0.1 + if i == 0 { 0.1 } else { 0.0 } - if i == w - 1 { 0.14 } else { 0.0 };
            cv.set(x + i, y + j, p.marble[tone(l, x + i, y + j, 0.3)]);
        }
    }
    for i in (1..w - 1).step_by(2) {
        cv.set(x + i, y + 1, p.marble[2]);
    }
    cv.rect(x, y + 4, w, 1, [44, 56, 40]);
}

/// A terracotta shard.
fn shard(cv: &mut Cv, x: i32, y: i32) {
    cv.rect(x, y, 3, 2, [186, 96, 62]);
    cv.set(x, y, [222, 134, 94]);
    cv.set(x + 2, y + 1, [120, 58, 44]);
}

/// Scattered detail on the ground of a Roman room: dry and green grass, poppies, fennel, thyme, acanthus, stone pine
/// cones, pebbles and the odd shard of marble or pottery.
pub fn decorate(seed: u32, cv: &mut Cv, ok: &dyn Fn(i32, i32) -> bool) {
    let n = |k: u32| (hash(k as i32, 7, seed) % 10_000) as f32 / 10_000.0;
    let p = pals();
    let at = |a: u32, b: u32| ((n(a) * AW as f32) as i32, (n(b) * AH as f32) as i32);
    for i in 0..1100 {
        let (x, y) = at(i * 3, i * 3 + 1);
        if ok(x, y) {
            let pal = if rnd(x / 40, y / 40, seed) < 0.5 { &p.dry } else { &p.blades };
            tuft(cv, x, y, pal, 3 + (n(i * 3 + 2) * 3.0) as i32, if i % 2 == 0 { 1 } else { -1 });
        }
    }
    // drifts of poppies and fennel in the fields
    for k in 0..12u32 {
        let (cx, cy) = (60.0 + n(900 + k) * 840.0, 70.0 + n(950 + k) * 400.0);
        let kind = hash(k as i32, 3, seed) % 3;
        for j in 0..9u32 {
            let a = n(1000 + k * 17 + j) * std::f32::consts::TAU;
            let r = n(1400 + k * 17 + j).sqrt() * 24.0;
            let (x, y) = ((cx + a.cos() * r) as i32, (cy + a.sin() * r * 0.6) as i32);
            if !ok(x, y) {
                continue;
            }
            match kind {
                0 => poppy(cv, x, y),
                1 => fennel(cv, x, y),
                _ => {
                    if j % 2 == 0 {
                        poppy(cv, x, y)
                    } else {
                        fennel(cv, x, y)
                    }
                }
            }
        }
    }
    for i in 0..30u32 {
        let (x, y) = at(i * 5 + 700, i * 5 + 701);
        if ok(x, y) {
            thyme(cv, x, y, i + seed);
        }
    }
    for i in 0..10u32 {
        let (x, y) = at(i * 11 + 2000, i * 11 + 2001);
        if ok(x, y) && ok(x + 6, y + 3) {
            acanthus(cv, x, y, i + seed);
        }
    }
    for i in 0..40u32 {
        let (x, y) = at(i * 3 + 3200, i * 3 + 3201);
        if ok(x, y) {
            cone(cv, x, y);
        }
    }
    for i in 0..30u32 {
        let (x, y) = at(i * 5 + 5000, i * 5 + 5001);
        if ok(x, y) {
            pebble(cv, x, y, if i % 4 == 0 { [214, 190, 160] } else { [164, 156, 150] });
        }
    }
    for i in 0..4u32 {
        let (x, y) = at(i * 13 + 6000, i * 13 + 6001);
        if ok(x, y) && ok(x + 10, y + 5) {
            marble_chip(cv, x, y, i + seed);
        }
    }
    for i in 0..8u32 {
        let (x, y) = at(i * 9 + 7000, i * 9 + 7001);
        if ok(x, y) {
            shard(cv, x, y);
        }
    }
}

/// Worn ground round the foot of big props: a trodden apron of earth and dust, wet stone at fountains, trampled sand at
/// the arena, steam-damp at the baths, chips of marble at the temple steps. The ground colour underneath is kept and only
/// warmed and darkened, in a dithered, irregular patch.
pub fn skirts(cv: &mut Cv, props: &[Prop], seed: u32) {
    use crate::props::Kind;
    for p in props {
        let (rx, ry, warm, k): (f32, f32, Rgb, f32) = match p.kind {
            Kind::Villa => (84.0, 12.0, [196, 168, 130], 0.5),
            Kind::RomeTemple => (118.0, 14.0, [214, 202, 176], 0.6),
            Kind::Basilica => (126.0, 14.0, [208, 196, 168], 0.6),
            Kind::Taberna => (46.0, 9.0, [176, 148, 112], 0.5),
            Kind::Arena => (194.0, 14.0, [206, 176, 130], 0.55),
            Kind::Bathhouse => (76.0, 12.0, [170, 150, 126], 0.5),
            Kind::Pharos => (28.0, 8.0, [188, 176, 150], 0.5),
            Kind::RomanTomb => (50.0, 9.0, [190, 174, 146], 0.5),
            Kind::Arch => (60.0, 10.0, [200, 186, 160], 0.5),
            Kind::RomeFountain => (40.0, 11.0, [120, 130, 140], 0.55),
            Kind::StonePine | Kind::Cypress => (20.0, 5.0, [150, 118, 84], 0.45),
            Kind::Amphora => (14.0, 5.0, [176, 130, 96], 0.5),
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
                        cv.set(x, y, shade(mix(c, warm, k * strength + 0.1), 0.94));
                    }
                }
            }
        }
        let (chips, tint): (u32, [Rgb; 3]) = match p.kind {
            Kind::RomeTemple | Kind::Basilica => (46, [[236, 232, 220], [206, 200, 186], [170, 164, 150]]),
            Kind::Taberna => (20, [[186, 96, 62], [150, 74, 50], [226, 196, 150]]),
            Kind::Arena => (60, [[236, 214, 168], [206, 178, 132], [176, 144, 104]]),
            _ => (0, [[0; 3]; 3]),
        };
        for i in 0..chips {
            let a = rnd(i as i32, 1, seed + p.x as u32) * std::f32::consts::TAU;
            let r = rnd(i as i32, 2, seed + p.y as u32).sqrt();
            let (x, y) = ((cx + a.cos() * rx * r) as i32, (cy + a.sin() * ry * r) as i32);
            if cv.opaque(x, y) {
                let c = tint[(i % 3) as usize];
                cv.set(x, y, c);
                if i % 3 != 2 {
                    cv.set(x + 1, y, shade(c, 0.86));
                }
            }
        }
    }
}

/// Cast shadows: the silhouette of each prop thrown onto the ground by light from the upper left, so a tall thing
/// throws a long shadow to its right and a little toward the viewer, in the exact shape of the thing. Every opaque
/// sprite pixel at height `h` above the foot lands `0.42 h` to the right and `0.22 h` below it.
pub fn shadows(cv: &mut Cv, props: &[Prop], seed: u32) {
    use crate::props::{Kind, sprite};
    use std::collections::HashMap;
    type Cast = (Vec<(i32, i32)>, i32);
    let mut cache: HashMap<(Kind, u32), Cast> = HashMap::new();
    for p in props {
        let casts = matches!(
            p.kind,
            Kind::Villa
                | Kind::RomeTemple
                | Kind::Basilica
                | Kind::Taberna
                | Kind::Arena
                | Kind::Bathhouse
                | Kind::Pharos
                | Kind::RomanTomb
                | Kind::Arch
                | Kind::Colonnade
                | Kind::RomeFountain
                | Kind::RomeStatue
                | Kind::ForumColumn
                | Kind::StonePine
                | Kind::Cypress
        );
        if !casts {
            continue;
        }
        let key = (p.kind, if matches!(p.kind, Kind::StonePine | Kind::Cypress) { p.v % 4 } else { p.v });
        let (pts, w) = cache.entry(key).or_insert_with(|| {
            let sp = sprite(p.kind, key.1);
            let mut pts = Vec::new();
            for y in 0..sp.cv.h {
                for x in 0..sp.cv.w {
                    let h = sp.oy - y;
                    if h > 0 && sp.cv.opaque(x, y) {
                        pts.push((x - sp.ox, h));
                    }
                }
            }
            (pts, sp.cv.w)
        });
        let _ = w;
        let mut hit: std::collections::HashSet<(i32, i32)> = std::collections::HashSet::new();
        for &(dx, h) in pts.iter() {
            let (gx, gy) = (p.x as i32 + dx + (h as f32 * 0.42) as i32, p.y as i32 + (h as f32 * 0.22) as i32);
            hit.insert((gx, gy));
            hit.insert((gx, gy - 1));
        }
        for (x, y) in hit {
            if let Some(c) = cv.get(x, y) {
                let k = 0.56 + rnd(x, y, seed + 11) * 0.04;
                cv.set(x, y, shade(mix(c, [40, 50, 86], 0.18), k + 0.16));
            }
        }
    }
}
