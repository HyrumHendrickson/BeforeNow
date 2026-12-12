//! The Indian half of the Lotus Heights, painted: clipped garden lawns, gravel walks between red sandstone kerbs, white
//! marble terraces, the green water of the sacred river and the stone landings on its bank.
//!
//! The same ten painters as every redone cluster (`look.rs`); sea, shore, jetty and cliff come from `kit.rs`.

#![allow(clippy::too_many_arguments)]

use crate::canvas::{Cv, Rgb, dither, hash, mix, rnd, shade, vnoise};
use crate::kit::{self, Crag, Jetty, Sea, Shore};
use crate::paint::{LIGHT, lump, ramp6, tone};
use crate::props::Kind;
use crate::world::{AH, AW, Prop};
use std::sync::OnceLock;

struct Pals {
    lawn: [Rgb; 6],
    dry: [Rgb; 6],
    gravel: [Rgb; 6],
    sandstone: [Rgb; 6],
    marble: [Rgb; 6],
    grey: [Rgb; 6],
    earth: [Rgb; 6],
    blades: [Rgb; 6],
}

fn pals() -> &'static Pals {
    static P: OnceLock<Pals> = OnceLock::new();
    P.get_or_init(|| Pals {
        lawn: ramp6([110, 154, 70]),
        dry: ramp6([172, 164, 92]),
        gravel: ramp6([226, 208, 170]),
        sandstone: ramp6([184, 96, 66]),
        marble: ramp6([238, 234, 226]),
        grey: ramp6([150, 160, 156]),
        earth: ramp6([196, 150, 104]),
        blades: ramp6([112, 156, 70]),
    })
}

fn sstep(e: f32) -> f32 {
    let e = e.clamp(0.0, 1.0);
    e * e * (3.0 - 2.0 * e)
}

/// A ground pixel: a rich clipped lawn with very wide, faint mowing bands and, away from the gardens, a drift of
/// sun-dried grass. Calm: the garden is a floor, not a meadow.
pub fn terrain(x: i32, y: i32, seed: u32, n: f32) -> Rgb {
    let p = pals();
    let (fx, fy) = (x as f32, y as f32);
    let broad = vnoise(fx / 130.0, fy / 90.0, seed + 3) * 0.6 + vnoise(fx / 50.0, fy / 38.0, seed + 4) * 0.4;
    let blade = vnoise(fx * 0.5, fy * 0.2, seed + 5) - 0.5;
    let band = if ((fy / 26.0).floor() as i32) % 2 == 0 { 0.02 } else { -0.02 };
    let l = 0.50 + (n - 0.5) * 0.12 + (broad - 0.5) * 0.16 + blade * 0.04 + band;
    let t = tone(l, x, y, 0.25);
    let dry = sstep((vnoise(fx / 170.0 + 3.0, fy / 120.0, seed + 9) - 0.5) / 0.3);
    mix(p.lawn[t], p.dry[t], dry * 0.5)
}

/// A walk of pale gravel between kerbs of red sandstone: the kerb is a row of cut blocks, lit at its upper left.
pub fn path_pixel(t: f32, g: (f32, f32), x: i32, y: i32, seed: u32) -> Rgb {
    let p = pals();
    let s = g.0 * LIGHT.0 + g.1 * LIGHT.1;
    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
    if t > 0.97 && rnd(x, y / 2, seed + 26) < (t - 0.97) * 14.0 {
        return p.lawn[tone(0.46, x, y, 0.3)];
    }
    if t > 0.8 {
        let along = if g.0.abs() > g.1.abs() { y } else { x };
        let id = hash(along.div_euclid(11), (t * 3.0) as i32, seed + 61);
        let joint = along.rem_euclid(11) == 0;
        let l = 0.52 + (id % 100) as f32 / 100.0 * 0.12 - s * 0.16 - if joint { 0.18 } else { 0.0 }
            + if t < 0.84 { 0.1 } else { 0.0 };
        return p.sandstone[tone(l, x, y, 0.3)];
    }
    let mut l = 0.60 + (vnoise(fx / 5.0, fy / 3.0, seed + 30) - 0.5) * 0.08 - ((t - 0.5).max(0.0) * 0.2);
    if rnd(x, y, seed + 31) < 0.05 {
        l -= 0.1;
    }
    p.gravel[tone(l, x, y, 0.3)]
}

/// A marble terrace: slabs in a plain grid laid as a chequer of white and a soft grey-green stone, each domed a little,
/// with a fine joint and a lit upper left edge. `edge` is the kerb.
pub fn plaza_pixel(x: i32, y: i32, edge: bool, seed: u32) -> Rgb {
    let p = pals();
    const SX: i32 = 26;
    const SY: i32 = 14;
    let (col, row) = (x.div_euclid(SX), y.div_euclid(SY));
    let (u, v) = (x.rem_euclid(SX), y.rem_euclid(SY));
    let id = hash(col, row, seed + 51);
    let dark = (col + row).rem_euclid(2) == 1;
    let pal = if dark { &p.grey } else { &p.marble };
    if u == SX - 1 || v == SY - 1 {
        return pal[tone(0.34, x, y, 0.2)];
    }
    let base = if dark { 0.62 } else { 0.66 } + ((id % 100) as f32 / 100.0 - 0.5) * 0.06;
    let (dx, dy) = ((u as f32 - SX as f32 / 2.0) / (SX as f32 / 2.0), (v as f32 - SY as f32 / 2.0) / (SY as f32 / 2.0));
    let mut l = base - (dx * LIGHT.0.abs() + dy * LIGHT.1.abs()) * 0.07;
    if u == 0 || v == 0 {
        l += 0.07;
    }
    if edge {
        l += 0.08;
    }
    l += (vnoise(x as f32 * 0.25, y as f32 * 0.25, seed + 57) - 0.5) * 0.05;
    pal[tone(l, x, y, 0.4)]
}

/// The front face of a raised terrace: a plinth of white marble with a band of red sandstone at its foot.
pub fn plaza_front(cv: &mut Cv, r: (f32, f32, f32, f32), seed: u32) {
    let p = pals();
    let (x0, x1, top, depth) = (r.0 as i32, r.2 as i32, r.3 as i32 + 1, 8);
    for y in top..top + depth {
        for x in x0..=x1 {
            let rel = y - top;
            let id = hash(x.div_euclid(20), rel / 4, seed + 53);
            let seam = x.rem_euclid(20) == 0 || rel % 4 == 3;
            let pal = if rel >= depth - 2 { &p.sandstone } else { &p.marble };
            let l = 0.42 + ((id % 100) as f32 / 100.0 - 0.5) * 0.06 + if rel == 0 { 0.25 } else { 0.0 }
                - if seam { 0.12 } else { 0.0 };
            cv.set(x, y, pal[tone(l, x, y, 0.3)]);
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

/// The sacred river and the garden pools: a clear green-blue over pale sand falling away to a deep teal, with a slow
/// swell and a few glints.
pub fn water(d: f32, x: i32, y: i32, phase: u32, frames: u32, seed: u32) -> Rgb {
    static SEA: Sea = Sea {
        stops: [[176, 224, 196], [120, 198, 190], [74, 166, 182], [52, 136, 164], [40, 108, 142], [32, 82, 120]],
        deep: 48.0,
        net: [236, 250, 232],
        weed: [60, 120, 100],
        crest: [226, 244, 240],
        glint: [252, 252, 244],
        sand: [226, 206, 160],
        foam: [246, 250, 246],
        foam_soft: [222, 240, 232],
    };
    kit::sea(&SEA, d, x, y, phase, frames, seed)
}

/// A bank of sandy earth and red sandstone chips.
pub fn beach(d: f32, x: i32, y: i32, seed: u32, under: Rgb) -> Rgb {
    let p = pals();
    let s = Shore {
        sand: p.gravel,
        rock: p.sandstone,
        turf: p.lawn,
        dark_stone: [120, 80, 70],
        weed: [[80, 100, 56], [100, 120, 64], [70, 88, 52]],
    };
    kit::shore(&s, d, x, y, seed, under)
}

/// A wooden landing on stone piles.
pub fn deck(cv: &mut Cv, d: (f32, f32, f32, f32), seed: u32, in_water: &dyn Fn(i32, i32) -> bool) {
    kit::jetty(&Jetty::new([156, 108, 72], [200, 170, 140]), cv, d, seed, in_water)
}

/// A terrace wall of red sandstone blocks with a lit rim, and a flight of steps where `stair` crosses it.
pub fn cliff(cv: &mut Cv, x0: f32, x1: f32, y_top: f32, h: f32, polygonal: bool, stair: Option<(f32, f32)>, seed: u32) {
    let p = pals();
    let c = Crag { face: p.sandstone, stair: p.gravel, plant: ramp6([80, 130, 70]) };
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

fn marigold(cv: &mut Cv, x: i32, y: i32, c: Rgb) {
    cv.set(x, y, [60, 110, 56]);
    cv.rect(x - 1, y - 3, 3, 2, c);
    cv.set(x, y - 3, shade(c, 1.2));
    cv.set(x + 1, y - 2, shade(c, 0.8));
}

fn jasmine(cv: &mut Cv, x: i32, y: i32) {
    cv.set(x, y, [70, 120, 62]);
    cv.set(x, y - 1, [250, 250, 240]);
    cv.set(x - 1, y - 2, [246, 246, 236]);
    cv.set(x + 1, y - 2, [236, 238, 226]);
}

fn petals(cv: &mut Cv, x: i32, y: i32, c: Rgb) {
    cv.set(x, y, c);
    cv.set(x + 2, y + 1, shade(c, 0.9));
    cv.set(x - 2, y + 1, shade(c, 1.1));
}

fn shrub(cv: &mut Cv, x: i32, y: i32, seed: u32) {
    let pal = ramp6([70, 120, 64]);
    lump(cv, x as f32, y as f32, 5.0, 3.2, &pal, seed, 0.2, 0.0, 0.3);
}

/// Scattered detail: grass tufts, marigolds, jasmine, fallen petals and the odd clipped shrub. Little, and soft.
pub fn decorate(seed: u32, cv: &mut Cv, ok: &dyn Fn(i32, i32) -> bool) {
    let p = pals();
    let n = |k: u32| (hash(k as i32, 7, seed) % 10_000) as f32 / 10_000.0;
    for i in 0..1100u32 {
        let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
        if !ok(x, y) || y < 80 {
            continue;
        }
        let k = n(i * 3 + 2);
        if k < 0.58 {
            tuft(cv, x, y, &p.blades, 2 + (k * 9.0) as i32 % 3, (i % 3) as i32 - 1);
        } else if k < 0.7 {
            marigold(cv, x, y, if i % 2 == 0 { [244, 160, 30] } else { [250, 200, 50] });
        } else if k < 0.78 {
            jasmine(cv, x, y);
        } else if k < 0.9 {
            petals(cv, x, y, if i % 3 == 0 { [236, 120, 170] } else { [250, 214, 120] });
        } else if k < 0.94 {
            shrub(cv, x, y, i);
        } else {
            cv.rect(x, y, 3, 2, shade(p.gravel[3], 0.9));
        }
    }
}

/// Worn ground round the big props: a pale gravel apron before gates and temples.
pub fn skirts(cv: &mut Cv, props: &[Prop], seed: u32) {
    let p = pals();
    for pr in props {
        let (rx, ry, k) = match pr.kind {
            Kind::Vimana => (60.0, 9.0, 0.5),
            Kind::Gopura => (74.0, 10.0, 0.5),
            Kind::Darwaza => (66.0, 9.0, 0.45),
            Kind::Mausoleum => (80.0, 11.0, 0.3),
            Kind::Chhatri => (34.0, 7.0, 0.35),
            _ => continue,
        };
        let (cx, cy) = (pr.x, pr.y - 2.0);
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
                        cv.set(x, y, shade(mix(c, p.earth[4], k * strength + 0.1), 0.98));
                    }
                }
            }
        }
    }
}
