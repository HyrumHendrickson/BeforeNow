//! The Himalayan half of the Lotus Heights, painted: the high meadows, yak trails, flagged courts, glacial water, and the
//! great white range along the top of the pass.
//!
//! The ground is alpine: cool green turf drifting into straw-coloured dry grass, broad soft beds of grey scree and a
//! few patches of old snow. Roads are trodden earth edged with stones; courts are laid with grey flags. The same ten
//! painters as every redone cluster (`look.rs`); sea, shore, jetty and cliff come from `kit.rs`.

#![allow(clippy::too_many_arguments)]

use crate::canvas::{Cv, Rgb, dither, hash, mix, rnd, shade, vnoise};
use crate::kit::{self, Crag, Jetty, Sea, Shore};
use crate::paint::{LIGHT, lump, ramp6, tone};
use crate::props::Kind;
use crate::world::{AH, AW, Prop};
use std::sync::OnceLock;

struct Pals {
    meadow: [Rgb; 6],
    dry: [Rgb; 6],
    scree: [Rgb; 6],
    snow: [Rgb; 6],
    earth: [Rgb; 6],
    flag: [Rgb; 6],
    gravel: [Rgb; 6],
    blades: [Rgb; 6],
}

fn pals() -> &'static Pals {
    static P: OnceLock<Pals> = OnceLock::new();
    P.get_or_init(|| Pals {
        meadow: ramp6([116, 142, 78]),
        dry: ramp6([176, 156, 96]),
        scree: ramp6([150, 146, 142]),
        snow: ramp6([238, 242, 250]),
        earth: ramp6([176, 140, 104]),
        flag: ramp6([168, 160, 150]),
        gravel: ramp6([170, 164, 156]),
        blades: ramp6([122, 150, 80]),
    })
}

fn sstep(e: f32) -> f32 {
    let e = e.clamp(0.0, 1.0);
    e * e * (3.0 - 2.0 * e)
}

/// A ground pixel of the high meadows: cool green turf, a drift of straw-coloured dry grass, broad soft beds of scree
/// and, rarely, a lingering bank of snow in the lee of the rocks. All soft: no speckle, no stains.
pub fn terrain(x: i32, y: i32, seed: u32, n: f32) -> Rgb {
    let p = pals();
    let (fx, fy) = (x as f32, y as f32);
    let broad = vnoise(fx / 110.0, fy / 80.0, seed + 3) * 0.6 + vnoise(fx / 44.0, fy / 34.0, seed + 4) * 0.4;
    let blade = vnoise(fx * 0.5, fy * 0.2, seed + 5) - 0.5;
    let l = 0.48 + (n - 0.5) * 0.14 + (broad - 0.5) * 0.18 + blade * 0.04;
    let t = tone(l, x, y, 0.25);
    let dry = sstep((vnoise(fx / 150.0 + 3.0, fy / 110.0, seed + 9) - 0.45) / 0.3);
    let mut c = mix(p.meadow[t], p.dry[t], dry * 0.6);
    let bed = sstep((vnoise(fx / 90.0 + 5.0, fy / 60.0, seed + 12) - 0.6) / 0.3);
    c = mix(c, p.scree[tone(l + 0.02, x, y, 0.2)], bed * 0.28);
    let snow = sstep((vnoise(fx / 90.0 + 11.0, fy / 60.0, seed + 14) - 0.8) / 0.1);
    if snow > 0.0 {
        c = mix(c, p.snow[tone(0.68, x, y, 0.15)], snow * 0.8);
    }
    c
}

/// A trail pixel: trodden earth with a darker worn band, a lit bank on the lower right and stones set along the edges.
pub fn path_pixel(t: f32, g: (f32, f32), x: i32, y: i32, seed: u32) -> Rgb {
    let p = pals();
    let s = g.0 * LIGHT.0 + g.1 * LIGHT.1;
    let bank = sstep((t - 0.6) / 0.4);
    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
    if t > 0.94 && rnd(x, y / 2, seed + 26) < (t - 0.94) * 9.0 {
        return p.meadow[tone(0.42, x, y, 0.3)];
    }
    // the edging stones: a row of knots, each lit at its upper left
    if t > 0.72 {
        let (cx, cy) = (x.div_euclid(7), y.div_euclid(5));
        let id = hash(cx, cy, seed + 61);
        if id % 3 != 0 {
            let (u, v) = (x.rem_euclid(7), y.rem_euclid(5));
            if (1..6).contains(&u) && (1..4).contains(&v) {
                let l = 0.52 + (id % 100) as f32 / 100.0 * 0.14 - (u as f32 - 3.0) * 0.03 - (v as f32 - 2.0) * 0.05;
                return p.flag[tone(l, x, y, 0.3)];
            }
        }
    }
    let worn = ((t - 0.4).abs() < 0.15) as i32 as f32;
    let mut l = 0.56 - s * 0.30 * bank - worn * 0.05 + (vnoise(fx / 6.0, fy / 4.0, seed + 30) - 0.5) * 0.08;
    if rnd(x / 2, y / 2, seed + 31) < 0.05 {
        l += 0.12;
    }
    p.earth[tone(l, x, y, 0.3)]
}

/// A paved court: grey flags of fitted slate in a plain grid, wider than deep, each domed a little, with a lit upper
/// left edge. `edge` is the kerb.
pub fn plaza_pixel(x: i32, y: i32, edge: bool, seed: u32) -> Rgb {
    let p = pals();
    const SX: i32 = 24;
    const SY: i32 = 13;
    let (col, row) = (x.div_euclid(SX), y.div_euclid(SY));
    let (u, v) = (x.rem_euclid(SX), y.rem_euclid(SY));
    let id = hash(col, row, seed + 51);
    if u == SX - 1 || v == SY - 1 {
        return p.flag[tone(0.26, x, y, 0.2)];
    }
    let base = 0.56 + ((id % 100) as f32 / 100.0 - 0.5) * 0.16;
    let (dx, dy) = ((u as f32 - SX as f32 / 2.0) / (SX as f32 / 2.0), (v as f32 - SY as f32 / 2.0) / (SY as f32 / 2.0));
    let mut l = base - (dx * LIGHT.0.abs() + dy * LIGHT.1.abs()) * 0.08;
    if u == 0 || v == 0 {
        l += 0.08;
    }
    if edge {
        l += 0.08;
    }
    l += (vnoise(x as f32 * 0.3, y as f32 * 0.3, seed + 57) - 0.5) * 0.06;
    let c = p.flag[tone(l, x, y, 0.4)];
    if id % 7 == 0 { mix(c, [190, 160, 130], 0.18) } else { c }
}

/// The front face of a raised court: two courses of grey blocks with a lit lip and a soft contact shadow.
pub fn plaza_front(cv: &mut Cv, r: (f32, f32, f32, f32), seed: u32) {
    let p = pals();
    let (x0, x1, top, depth) = (r.0 as i32, r.2 as i32, r.3 as i32 + 1, 7);
    for y in top..top + depth {
        for x in x0..=x1 {
            let row = (y - top) / 4;
            let col = (x + if row == 1 { 9 } else { 0 }).div_euclid(18);
            let id = hash(col, row, seed + 53);
            let edge = (x + if row == 1 { 9 } else { 0 }).rem_euclid(18) == 0 || (y - top) % 4 == 3;
            let l = 0.40 + ((id % 100) as f32 / 100.0 - 0.5) * 0.1 - (y - top) as f32 * 0.012
                + if y == top { 0.2 } else { 0.0 }
                - if edge { 0.14 } else { 0.0 };
            cv.set(x, y, p.flag[tone(l, x, y, 0.3)]);
        }
    }
    for k in 0..5 {
        for x in x0 + 3..=x1 + 3 {
            if let Some(c) = cv.get(x, top + depth + k) {
                let s = 1.0 - k as f32 / 5.0;
                cv.set(x, top + depth + k, shade(mix(c, [60, 60, 110], 0.2 * s), 1.0 - 0.2 * s));
            }
        }
    }
}

/// Glacial water: a milky turquoise over pale gravel falling away to a deep, cold blue-green.
pub fn water(d: f32, x: i32, y: i32, phase: u32, frames: u32, seed: u32) -> Rgb {
    static SEA: Sea = Sea {
        stops: [[170, 224, 214], [112, 202, 206], [70, 170, 196], [48, 136, 178], [38, 104, 156], [30, 78, 128]],
        deep: 56.0,
        net: [226, 248, 244],
        weed: [60, 110, 118],
        crest: [220, 240, 248],
        glint: [250, 252, 252],
        sand: [200, 204, 196],
        foam: [244, 250, 252],
        foam_soft: [214, 236, 242],
    };
    kit::sea(&SEA, d, x, y, phase, frames, seed)
}

/// A shore of grey gravel and dry grass.
pub fn beach(d: f32, x: i32, y: i32, seed: u32, under: Rgb) -> Rgb {
    let p = pals();
    let s = Shore {
        sand: p.gravel,
        rock: p.scree,
        turf: p.dry,
        dark_stone: [96, 100, 114],
        weed: [[94, 90, 64], [112, 102, 70], [80, 78, 60]],
    };
    kit::shore(&s, d, x, y, seed, under)
}

/// A plank bridge of weathered timber on rough stone piles.
pub fn deck(cv: &mut Cv, d: (f32, f32, f32, f32), seed: u32, in_water: &dyn Fn(i32, i32) -> bool) {
    kit::jetty(&Jetty::new([138, 104, 74], [150, 146, 142]), cv, d, seed, in_water)
}

/// The rock of a crag: grey granite in broken strata, the stair cut into it in paler stone, and juniper in the cracks.
pub fn cliff(cv: &mut Cv, x0: f32, x1: f32, y_top: f32, h: f32, polygonal: bool, stair: Option<(f32, f32)>, seed: u32) {
    let p = pals();
    let c = Crag { face: ramp6([150, 142, 136]), stair: p.flag, plant: ramp6([70, 100, 70]) };
    kit::cliff(&c, cv, x0, x1, y_top, h, polygonal, stair, seed)
}

// ---------------------------------------------------------------------------------------------------------------
// ground detail
// ---------------------------------------------------------------------------------------------------------------

fn tuft(cv: &mut Cv, x: i32, y: i32, pal: &[Rgb; 6], h: i32, lean: i32) {
    for i in 0..h {
        let off = lean * i / h.max(1);
        cv.set(x + off, y - i, pal[(2 + i * 3 / h.max(1)).min(5) as usize]);
    }
    cv.set(x - 1, y, pal[1]);
    cv.set(x + 1, y, pal[1]);
}

fn gentian(cv: &mut Cv, x: i32, y: i32) {
    cv.set(x, y, [60, 120, 70]);
    cv.set(x, y - 1, [60, 120, 70]);
    cv.rect(x - 1, y - 3, 3, 2, [60, 90, 210]);
    cv.set(x, y - 3, [140, 170, 250]);
}

fn edelweiss(cv: &mut Cv, x: i32, y: i32) {
    cv.set(x, y, [140, 150, 120]);
    cv.rect(x - 1, y - 2, 3, 2, [232, 232, 220]);
    cv.set(x, y - 2, [250, 250, 238]);
}

fn primula(cv: &mut Cv, x: i32, y: i32) {
    cv.set(x, y, [70, 120, 70]);
    cv.rect(x - 1, y - 2, 3, 2, [214, 96, 150]);
    cv.set(x, y - 2, [244, 190, 214]);
}

fn cushion(cv: &mut Cv, x: i32, y: i32, seed: u32) {
    let pal = ramp6([84, 130, 84]);
    lump(cv, x as f32, y as f32, 4.0, 2.4, &pal, seed, 0.2, 0.0, 0.3);
    for i in 0..3 {
        cv.set(x - 2 + i * 2, y - 2, [230, 150, 190]);
    }
}

fn pebble(cv: &mut Cv, x: i32, y: i32, base: Rgb) {
    cv.rect(x, y, 3, 2, shade(base, 0.9));
    cv.set(x, y, shade(base, 1.2));
    cv.set(x + 2, y + 1, shade(base, 0.7));
}

fn cairn(cv: &mut Cv, x: i32, y: i32) {
    let p = pals();
    for (i, w) in [6, 4, 3].into_iter().enumerate() {
        let yy = y - i as i32 * 2;
        cv.rect(x - w / 2, yy - 1, w, 2, p.flag[3]);
        cv.set(x - w / 2, yy - 1, p.flag[5]);
        cv.set(x + w / 2 - 1, yy, p.flag[1]);
    }
}

/// Scattered detail: grass tufts, gentian, edelweiss, primula, cushion plants, pebbles and the odd tiny cairn.
pub fn decorate(seed: u32, cv: &mut Cv, ok: &dyn Fn(i32, i32) -> bool) {
    let p = pals();
    let n = |k: u32| (hash(k as i32, 7, seed) % 10_000) as f32 / 10_000.0;
    for i in 0..1400u32 {
        let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
        if !ok(x, y) || y < 100 {
            continue;
        }
        let k = n(i * 3 + 2);
        let drift = vnoise(x as f32 / 70.0, y as f32 / 50.0, seed + 90);
        if k < 0.5 {
            tuft(cv, x, y, &p.blades, 2 + (k * 8.0) as i32 % 3, (i % 3) as i32 - 1);
        } else if k < 0.64 && drift > 0.5 {
            gentian(cv, x, y);
        } else if k < 0.74 && drift < 0.45 {
            primula(cv, x, y);
        } else if k < 0.8 {
            edelweiss(cv, x, y);
        } else if k < 0.86 {
            cushion(cv, x, y, i);
        } else if k < 0.99 {
            pebble(cv, x, y, p.scree[3]);
        } else {
            cairn(cv, x, y);
        }
    }
}

/// Worn ground round the big props: trodden earth in front of the monasteries and chortens.
pub fn skirts(cv: &mut Cv, props: &[Prop], seed: u32) {
    let p = pals();
    for pr in props {
        let (dx, rx, ry, k) = match pr.kind {
            Kind::Gompa => (0.0, 90.0, 12.0, 0.4),
            Kind::Chorten => (0.0, 36.0, 7.0, 0.35),
            Kind::WheelHouse => (0.0, 34.0, 7.0, 0.35),
            Kind::ManiRow => (0.0, 40.0, 6.0, 0.25),
            _ => continue,
        };
        let (cx, cy) = (pr.x + dx, pr.y - 2.0);
        for y in (cy - ry - 1.0) as i32..(cy + ry + 2.0) as i32 {
            for x in (cx - rx - 1.0) as i32..(cx + rx + 2.0) as i32 {
                let (ddx, ddy) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry);
                let r2 = ddx * ddx + ddy * ddy + (vnoise(x as f32 * 0.2, y as f32 * 0.3, seed) - 0.5) * 0.4;
                if r2 >= 1.0 {
                    continue;
                }
                let strength = (1.0 - r2).clamp(0.0, 1.0);
                if strength * 1.1 + 0.05 > dither(x, y) + rnd(x, y, seed + 2) * 0.3 {
                    if let Some(c) = cv.get(x, y) {
                        cv.set(x, y, shade(mix(c, p.earth[3], k * strength + 0.1), 0.97));
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// the range
// ---------------------------------------------------------------------------------------------------------------

/// The great range along the top of the pass: a pale sky, three ridges one behind the other (far peaks hazed blue, a
/// middle range of violet-grey rock under snow, near hills in dark forest), each face lit on the left and shaded on the
/// right, with a bank of cloud lying in the valleys.
pub fn range(cv: &mut Cv, seed: u32) {
    let ridge = |x: f32, layer: u32| -> f32 {
        let (freq, amp, base) = match layer {
            0 => (170.0, 66.0, 74.0),
            1 => (120.0, 48.0, 84.0),
            _ => (70.0, 20.0, 96.0),
        };
        let s = seed + layer * 17;
        let peaks = (x / freq + layer as f32 * 1.7 + 0.6).sin().abs().powf(0.75) * 0.55
            + (x / (freq * 0.55) + 2.0 + layer as f32).sin().abs().powf(1.2) * 0.3
            + vnoise(x / (freq * 0.22), 3.0, s) * 0.35;
        base - peaks * amp
    };
    for y in 0..100 {
        let t = y as f32 / 100.0;
        for x in 0..AW {
            cv.set(x, y, mix([88, 138, 214], [196, 220, 244], t * t));
        }
    }
    for layer in 0..3u32 {
        for x in 0..AW {
            let fx = x as f32;
            let top = ridge(fx, layer);
            let slope = ridge(fx + 6.0, layer) - ridge(fx - 6.0, layer);
            for y in top.max(0.0) as i32..100 {
                let fy = y as f32;
                let depth = fy - top;
                let lit = slope > 1.2;
                let dim = slope < -1.2;
                let c: Rgb = match layer {
                    0 => {
                        let snow_line = 20.0 + vnoise(fx / 12.0, fy / 8.0, seed + 2) * 20.0;
                        let (rock, snow): (Rgb, Rgb) = if lit {
                            ([150, 164, 206], [250, 252, 255])
                        } else if dim {
                            ([102, 116, 168], [190, 204, 236])
                        } else {
                            ([126, 140, 188], [224, 232, 250])
                        };
                        let hz = mix(if depth < snow_line { snow } else { rock }, [186, 208, 240], 0.35);
                        // gullies running down the face
                        if vnoise(fx / 5.0, fy / 22.0, seed + 6) > 0.74 { shade(hz, 0.92) } else { hz }
                    }
                    1 => {
                        let snow_line = 8.0 + vnoise(fx / 10.0, fy / 7.0, seed + 4) * 14.0;
                        let base: Rgb = if depth < snow_line {
                            if lit {
                                [244, 248, 255]
                            } else if dim {
                                [170, 184, 220]
                            } else {
                                [210, 220, 242]
                            }
                        } else if lit {
                            [136, 130, 150]
                        } else if dim {
                            [76, 74, 104]
                        } else {
                            [104, 100, 126]
                        };
                        if vnoise(fx / 4.0, fy / 18.0, seed + 8) > 0.76 { shade(base, 0.9) } else { base }
                    }
                    _ => {
                        let c: Rgb =
                            if fy > 88.0 + vnoise(fx / 8.0, 1.0, seed) * 6.0 { [28, 58, 54] } else { [40, 76, 66] };
                        let sp = rnd(x / 2, y / 2, seed + 12);
                        if depth < 3.0 && sp < 0.5 {
                            shade(c, 1.3)
                        } else if sp < 0.12 {
                            shade(c, 0.8)
                        } else {
                            c
                        }
                    }
                };
                cv.set(x, y, c);
            }
        }
        // a bank of cloud lying in the valleys in front of the far and middle ridges
        if layer < 2 {
            for x in 0..AW {
                let fx = x as f32;
                let cloud = vnoise(fx / 60.0 + layer as f32 * 9.0, 2.0, seed + 33);
                let cy = 78.0 + layer as f32 * 8.0 - cloud * 12.0;
                for y in cy as i32..(cy + 9.0) as i32 {
                    if y >= 100 {
                        break;
                    }
                    let a = (1.0 - ((y as f32 - cy) / 9.0)).clamp(0.0, 1.0) * 0.55 * sstep((cloud - 0.35) / 0.3);
                    if let Some(c) = cv.get(x, y) {
                        cv.set(x, y, mix(c, [246, 248, 252], a));
                    }
                }
            }
        }
    }
}
