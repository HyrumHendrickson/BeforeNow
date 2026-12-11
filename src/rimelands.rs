//! The Rimelands, painted: the ground, roads, sea and shore of Viking-age Scandinavia.
//!
//! The country is cold and bright: wind-cut turf and heather over granite, spruce litter and peat, a green-grey fjord
//! with a shingle beach, tarred timber jetties. The sprites live in `rimelands_props.rs`; the lighting model (six
//! hue-shifted tones, light from the upper left) is the one in `paint.rs`. `hollows.rs` hands the Rimelands' themes to
//! the painters here, so `world.rs` has one switch for every redone cluster.

#![allow(clippy::too_many_arguments)]

use crate::canvas::{Cv, Rgb, dither, hash, mix, rnd, shade, vnoise};
use crate::paint::{LIGHT, lump, ramp6, tone};
use crate::world::{AH, AW, Prop};
use std::sync::OnceLock;

struct Pals {
    turf: [Rgb; 6],
    dry: [Rgb; 6],
    moss: [Rgb; 6],
    bog: [Rgb; 6],
    heath: [Rgb; 6],
    litter: [Rgb; 6],
    granite: [Rgb; 6],
    earth: [Rgb; 6],
    gravel: [Rgb; 6],
    shingle: [Rgb; 6],
    flag: [Rgb; 6],
    blades: [Rgb; 6],
    bloom: [Rgb; 6],
    sky: [Rgb; 6],
}

fn pals() -> &'static Pals {
    static P: OnceLock<Pals> = OnceLock::new();
    P.get_or_init(|| Pals {
        turf: ramp6([72, 118, 76]),
        dry: ramp6([146, 148, 84]),
        moss: ramp6([70, 128, 86]),
        bog: ramp6([112, 140, 70]),
        heath: ramp6([110, 98, 92]),
        litter: ramp6([104, 80, 62]),
        granite: ramp6([146, 143, 146]),
        earth: ramp6([126, 100, 76]),
        gravel: ramp6([168, 156, 132]),
        shingle: ramp6([164, 160, 154]),
        flag: ramp6([134, 138, 146]),
        blades: ramp6([84, 134, 80]),
        bloom: ramp6([156, 110, 138]),
        sky: ramp6([138, 170, 190]),
    })
}

fn sstep(e: f32) -> f32 {
    let e = e.clamp(0.0, 1.0);
    e * e * (3.0 - 2.0 * e)
}

/// How much of each ground cover a room has, by its seed: heather, bare granite, spruce litter, bog moss (0..1).
fn mood(seed: u32) -> (f32, f32, f32, f32) {
    match seed {
        202 => (0.38, 0.36, 0.30, 0.30), // Gale Harbor: wind-cut heath and rock above the shingle
        212 => (0.20, 0.10, 0.34, 0.50), // the Mead Hall: lush home pasture
        222 => (0.34, 0.60, 0.28, 0.18), // Rune Ridge: open granite
        232 => (0.16, 0.26, 0.5, 0.20),  // the Ember Forge: needles, charcoal and bare stone
        _ => (0.40, 0.40, 0.40, 0.30),
    }
}

/// Coverage 0..1 of a ground cover whose field is `v`, when the room has `amount` of it.
fn cover(v: f32, amount: f32) -> f32 {
    sstep((v - (1.0 - amount * 0.55)) / 0.07)
}

/// The colour of the ground at a pixel. `n` is the room's slow base noise there.
pub fn terrain(x: i32, y: i32, seed: u32, n: f32) -> Rgb {
    let p = pals();
    let (fx, fy) = (x as f32, y as f32);
    let (heath_a, rock_a, litter_a, bog_a) = mood(seed);
    let blade = vnoise(fx * 0.55, fy * 0.22, seed + 5) - 0.5;
    // sun through broken cloud: patches of light and cool shade
    let sun = vnoise(fx / 26.0, fy / 19.0, seed + 21) * 0.6 + vnoise(fx / 9.0, fy / 8.0, seed + 22) * 0.4;
    let l = 0.30 + n * 0.50 + blade * 0.10 + (sun - 0.5) * 0.30;
    let jit = rnd(x / 2, y / 2, seed + 40);
    let rock = vnoise(fx / 46.0 + fy / 140.0, fy / 38.0, seed + 9);
    let heath = vnoise(fx / 60.0 - fy / 110.0, fy / 46.0, seed + 3);
    let litter = vnoise(fx / 34.0, fy / 28.0 + fx / 180.0, seed + 7);
    let bog = vnoise(fx / 64.0, fy / 52.0, seed + 11);

    // bare granite: glacier-smoothed slabs with cracks, lichen and moss in the hollows
    let wr = cover(rock, rock_a);
    if wr > jit * 0.9 + 0.05 {
        let h = |dx: f32, dy: f32| vnoise((fx + dx) / 9.0, (fy + dy) / 7.0, seed + 13);
        let lit = h(1.0, 1.0) - h(-1.0, -1.0);
        let mut lum = 0.50 + lit * 3.2 + (rnd(x, y, seed + 14) - 0.5) * 0.14 + (sun - 0.5) * 0.2;
        let crack = vnoise(fx / 17.0 + fy / 31.0, fy / 13.0 - fx / 43.0, seed + 15);
        if (crack - 0.5).abs() < 0.011 {
            lum = 0.10;
        } else if (crack - 0.5).abs() < 0.02 {
            lum -= 0.16;
        }
        let m = vnoise(fx / 8.0, fy / 8.0, seed + 16) + (0.5 - (crack - 0.5).abs()) * 0.4;
        if m > 0.78 {
            return p.moss[tone(lum + 0.02, x, y, 0.45)];
        }
        let r = rnd(x, y, seed + 17);
        if r < 0.012 {
            return [190, 198, 120]; // lichen
        } else if r < 0.017 {
            return [220, 160, 70];
        }
        return p.granite[tone(lum, x, y, 0.4)];
    }
    // spruce litter and peat
    let wl = cover(litter, litter_a);
    if wl > jit * 0.9 + 0.05 {
        let mut lum = l * 0.9 - 0.04;
        if (x + y * 2) % 7 == 0 && rnd(x, y, seed + 18) < 0.5 {
            lum -= 0.16; // fallen needles
        }
        if rnd(x, y, seed + 19) < 0.02 {
            lum += 0.3;
        }
        return p.litter[tone(lum, x, y, 0.45)];
    }
    // heather moor
    let wh = cover(heath, heath_a);
    if wh > jit * 0.9 + 0.05 {
        let r = rnd(x, y, seed + 44);
        if r < 0.07 {
            return p.bloom[tone(0.62 + (sun - 0.5) * 0.4, x, y, 0.3)];
        }
        return p.heath[tone(l + 0.04, x, y, 0.55)];
    }
    // bog moss, yellower and brighter than the turf
    let wb = cover(bog, bog_a);
    if wb > jit * 0.9 + 0.05 {
        let t = tone(l + 0.06, x, y, 0.55);
        return mix(p.bog[t], p.moss[t], 0.25 + 0.3 * vnoise(fx / 7.0, fy / 7.0, seed + 12));
    }
    // plain turf, sun-bleached into dry grass here and there
    let dry = vnoise(fx / 46.0, fy / 40.0, seed + 77);
    let t = tone(l, x, y, 0.6);
    mix(p.turf[t], p.dry[t], ((0.44 - dry) / 0.2).clamp(0.0, 1.0) * 0.5)
}

/// A road pixel. `t` is the distance from the centre line as a fraction of the half width and `g` points outwards, so
/// that the bank on the upper left is in shadow. Roads are trodden earth with patches of gravel, two wheel ruts that
/// hold rain, and turf creeping in from the edge.
pub fn path_pixel(t: f32, g: (f32, f32), x: i32, y: i32, seed: u32) -> Rgb {
    let p = pals();
    let bank = sstep((t - 0.5) / 0.5);
    let s = g.0 * LIGHT.0 + g.1 * LIGHT.1;
    let (fx, fy) = (x as f32, y as f32);
    let mut l = 0.56 - s * 0.34 * bank + (rnd(x, y, seed + 4) - 0.5) * 0.10;
    let gravel = vnoise(fx / 15.0, fy / 13.0, seed + 23) > 0.56 && t < 0.78;
    let rut = (t - 0.40).abs() < 0.085 && vnoise(fx / 17.0, fy / 17.0, seed + 3) > 0.30;
    if rut {
        l -= 0.12;
        // rain stands in the deepest ruts and holds the sky
        if vnoise(fx / 9.0, fy / 9.0, seed + 24) > 0.70 {
            return p.sky[tone(0.5 + (rnd(x, y, seed + 25) - 0.5) * 0.2 - s * 0.1, x, y, 0.3)];
        }
    }
    let pb = rnd(x / 3, y / 3, seed + 9);
    if pb < 0.07 {
        l += 0.24;
    } else if pb < 0.10 {
        l -= 0.2;
    }
    if t > 0.90 {
        // turf creeping in over the edge, ragged
        if rnd(x, y / 2, seed + 26) < (t - 0.90) * 6.0 {
            return p.turf[tone(0.36, x, y, 0.4)];
        }
        l -= 0.18;
    }
    let pal = if gravel { &p.gravel } else { &p.earth };
    pal[tone(l, x, y, 0.45)]
}

/// A paved yard pixel: irregular flagstones of granite, lit on their upper left, with turf and earth in the joints.
pub fn plaza_pixel(x: i32, y: i32, edge: bool, seed: u32) -> Rgb {
    let p = pals();
    const S: i32 = 15;
    let (cx, cy) = (x.div_euclid(S), y.div_euclid(S));
    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
    let (mut d1, mut d2) = (f32::MAX, f32::MAX);
    let mut best = (0.0f32, 0.0f32, 0u32);
    for j in -1..=1 {
        for i in -1..=1 {
            let (gx, gy) = (cx + i, cy + j);
            let px = (gx * S) as f32 + 2.0 + rnd(gx, gy, seed + 51) * (S as f32 - 4.0);
            let py = (gy * S) as f32 + 2.0 + rnd(gx, gy, seed + 52) * (S as f32 - 4.0);
            // slabs are wider than they are deep
            let d = ((fx - px) * 0.8).hypot((fy - py) * 1.25);
            if d < d1 {
                d2 = d1;
                d1 = d;
                best = (px, py, hash(gx, gy, seed + 53));
            } else if d < d2 {
                d2 = d;
            }
        }
    }
    let gap = d2 - d1;
    if gap < 1.1 {
        // the joint: dark earth, with turf where it is damp
        return if vnoise(fx * 0.3, fy * 0.3, seed + 2) > 0.52 {
            p.moss[tone(0.40, x, y, 0.4)]
        } else {
            p.earth[tone(0.18, x, y, 0.3)]
        };
    }
    let base = 0.5 + ((best.2 % 100) as f32 / 100.0 - 0.5) * 0.24;
    // each slab is slightly domed: lit on its upper left, shaded on its lower right
    let (dx, dy) = ((fx - best.0) / 9.0, (fy - best.1) / 7.0);
    let mut l = base - (dx * LIGHT.0.abs() + dy * LIGHT.1.abs()) * 0.28;
    l += (rnd(x, y, seed + 54) - 0.5) * 0.08;
    if gap < 2.4 {
        l += if dx + dy < 0.0 { 0.2 } else { -0.2 };
    }
    if edge {
        l -= 0.22;
    }
    // a few slabs are tinted warm, with a fleck of lichen
    if rnd(x, y, seed + 55) < 0.01 {
        return [200, 190, 110];
    }
    let c = p.flag[tone(l, x, y, 0.4)];
    if best.2 % 5 == 0 { mix(c, [150, 130, 120], 0.22) } else { c }
}

/// Water at depth `d` (art pixels from the shore) in animation frame `phase` of `frames`. A cold green-grey fjord:
/// shallow over pale shingle, deep and blue-black beyond, with wind-driven crests, drifting kelp and a lapping surf.
/// Every term is periodic in the frame, so the loop is seamless.
pub fn water(d: f32, x: i32, y: i32, phase: u32, frames: u32, seed: u32) -> Rgb {
    let (fx, fy) = (x as f32, y as f32);
    let ph = phase as f32 * std::f32::consts::TAU / frames as f32;
    let (cs, sn) = (ph.cos(), ph.sin());
    const STOPS: [Rgb; 6] =
        [[118, 184, 182], [86, 158, 172], [62, 130, 154], [46, 104, 134], [34, 82, 110], [26, 62, 90]];
    let deep = (d / 74.0).clamp(0.0, 1.0);
    let swell = vnoise(fx / 28.0 + cs * 0.3, fy / 15.0 + sn * 0.3, seed + 31);
    let i = (deep * 4.4 + (swell - 0.5) * 0.45 + dither(x, y) * 0.55 + 0.35).floor().clamp(0.0, 5.0) as usize;
    let mut c = STOPS[i];
    // kelp forests swaying over the shallows
    if (6.0..40.0).contains(&d) {
        let k = vnoise(fx / 11.0 + cs * 0.7, fy / 8.0 + sn * 0.7, seed + 60);
        if k > 0.66 {
            let fade = 1.0 - ((d - 6.0) / 34.0).clamp(0.0, 1.0);
            c = mix(c, [38, 72, 58], (0.25 + (k - 0.66) * 3.0).min(0.7) * fade);
        }
    }
    // a steady wind drives short white crests across the water, broken into dashes
    let w = (fy * 0.7 + (fx * 0.07 + ph).sin() * 2.2 + swell * 3.0 - ph).sin();
    if w > 0.968 && vnoise(fx / 8.0, fy / 22.0, seed + 33) > 0.52 {
        c = mix(c, [226, 240, 244], 0.55);
    } else if w < -0.975 && vnoise(fx / 11.0, fy / 24.0, seed + 34) > 0.58 {
        c = shade(c, 0.86);
    }
    if rnd(x / 2, y / 2, seed + 35) < 0.005 && (ph + rnd(x / 2, y / 2, seed + 39) * std::f32::consts::TAU).sin() > 0.78
    {
        c = [244, 250, 250];
    }
    // grey shingle shows through the shallows, then the surf
    if d < 16.0 {
        c = mix(c, [176, 168, 148], (1.0 - d / 16.0) * 0.34);
    }
    let lap = 2.6 + 1.8 * (ph + fy * 0.05 + vnoise(fy / 12.0, 4.0, seed) * 4.0).sin();
    if d < lap {
        let lace = rnd(x / 2, y / 2, seed + 36);
        c = if d < lap - 1.5 || lace < 0.72 { [240, 248, 250] } else { mix(c, [214, 238, 244], 0.7) };
    } else if d < lap + 5.0 && d > lap + 3.2 && vnoise(fx / 7.0 + cs * 0.8, fy / 7.0 + sn * 0.8, seed + 37) > 0.55 {
        c = mix(c, [226, 244, 248], 0.65);
    }
    c
}

/// The shingle shore between the water (`d` is negative) and the turf `under` it: grey pebbles, a line of dark wrack
/// where the tide reaches, driftwood and sea-grass, giving way to turf in a dithered edge.
pub fn beach(d: f32, x: i32, y: i32, seed: u32, under: Rgb) -> Rgb {
    let p = pals();
    let t = ((-d) / 8.0).clamp(0.0, 1.0);
    let wet = (1.0 - (-d / 2.6).clamp(0.0, 1.0)) * 0.18;
    // pebbles are knots of two by two pixels, each with its own tone and a lit upper-left corner
    let id = rnd(x.div_euclid(2), y.div_euclid(2), seed + 41);
    let mut l = 0.44 + t * 0.24 - wet + (id - 0.5) * 0.34;
    if x.rem_euclid(2) == 0 && y.rem_euclid(2) == 0 {
        l += 0.1;
    } else if x.rem_euclid(2) == 1 && y.rem_euclid(2) == 1 {
        l -= 0.12;
    }
    let mut c = p.shingle[tone(l, x, y, 0.35)];
    if id > 0.93 {
        c = mix(c, [190, 150, 120], 0.5); // a red pebble
    }
    // wrack and kelp thrown up along the tide line
    if d > -2.4 && d < -0.8 && vnoise(x as f32 / 5.0, y as f32 / 2.0, seed + 42) > 0.5 {
        c = [[62, 64, 40], [88, 80, 46], [44, 52, 36]][(rnd(x, y, seed + 43) * 3.0) as usize % 3];
    }
    // a bleached log or two
    if d > -6.0 && d < -3.0 && vnoise(x as f32 / 14.0, y as f32 / 3.0, seed + 45) > 0.8 && y % 3 != 0 {
        c = p.litter[tone(0.62 - (y % 3) as f32 * 0.14, x, y, 0.3)];
        c = mix(c, [214, 204, 186], 0.42);
    }
    if t > 0.5 {
        // marram and sea-grass take over
        if rnd(x, y / 2, seed + 46) < (t - 0.5) * 0.34 {
            c = p.dry[tone(0.5 + (rnd(x, y, seed + 47) - 0.5) * 0.4, x, y, 0.3)];
        }
        if ((t - 0.5) / 0.5) * 1.1 > rnd(x / 2, y / 2, seed + 48) + dither(x, y) * 0.3 {
            c = under;
        }
    }
    c
}

/// A timber jetty: broad grey-brown planks of uneven length with dark gaps and nail heads, a stringer along each side,
/// tarred piles every few paces with an iron ring, a rope slung between them, a carved mooring post at the seaward end
/// and a shadow on the water to the lower right.
pub fn deck(cv: &mut Cv, d: (f32, f32, f32, f32), seed: u32, in_water: &dyn Fn(i32, i32) -> bool) {
    let wood = ramp6([138, 108, 80]);
    let pile = ramp6([86, 68, 58]);
    let rope = ramp6([190, 168, 120]);
    let (x0, y0, x1, y1) = (d.0 as i32, d.1 as i32, d.2 as i32, d.3 as i32);
    let vertical = (y1 - y0) > (x1 - x0);
    let width = if vertical { x1 - x0 } else { y1 - y0 };
    for y in y0 - 1..y1 + 5 {
        for x in x0 - 1..x1 + 5 {
            let inside = x >= x0 && x < x1 && y >= y0 && y < y1;
            if !inside && in_water(x, y) && ((x + y) & 1 == 0) {
                let (dx, dy) = (x - x1, y - y1);
                let near = if vertical { x >= x1 && dx < 4 && y > y0 } else { y >= y1 && dy < 4 && x > x0 };
                if near {
                    if let Some(c) = cv.get(x, y) {
                        cv.set(x, y, shade(c, 0.6));
                    }
                }
            }
        }
    }
    for y in y0..y1 {
        for x in x0..x1 {
            let (u, v) = if vertical { (y - y0, x - x0) } else { (x - x0, y - y0) };
            let plank = u / 6;
            // the end grain of each plank is staggered, so the joints do not line up
            let stagger = (rnd(plank, v / 5, seed + 3) * 5.0) as i32;
            let c = if v < 2 || v >= width - 2 {
                wood[if v < 1 {
                    4
                } else if v < 2 {
                    3
                } else if v == width - 1 {
                    0
                } else {
                    1
                }]
            } else if (u + stagger) % 6 == 5 {
                wood[0]
            } else {
                let l = 0.46
                    + (rnd(plank, seed as i32, 3) - 0.5) * 0.3
                    + (vnoise(u as f32 * 0.18, v as f32 * 1.4, seed) - 0.5) * 0.14
                    + if v < 4 { 0.06 } else { 0.0 }
                    - if (u + stagger) % 6 == 0 { 0.1 } else { 0.0 };
                let nail = (u + stagger) % 6 == 1 && (v == 3 || v == width - 4);
                if nail { wood[1] } else { wood[tone(l, x, y, 0.4)] }
            };
            cv.set(x, y, c);
        }
    }
    let len = if vertical { y1 - y0 } else { x1 - x0 };
    let mut k = 6;
    while k < len - 3 {
        let mut ends = [(0.0f32, 0.0f32); 2];
        for (side, slot) in ends.iter_mut().enumerate() {
            let (px, py) = if vertical {
                (if side == 0 { x0 - 1 } else { x1 } as f32, (y0 + k) as f32)
            } else {
                ((x0 + k) as f32, if side == 0 { y0 - 1 } else { y1 } as f32)
            };
            *slot = (px, py);
            lump(cv, px, py, 2.6, 2.6, &pile, k as u32 + side as u32 * 7, 0.05, 0.0, 0.0);
            cv.set(px as i32 - 1, py as i32 - 1, pile[5]);
            cv.set(px as i32, py as i32 + 1, [120, 126, 140]); // an iron ring
            if in_water(px as i32, py as i32 + 3) || vertical {
                cv.rect(px as i32 - 1, py as i32 + 2, 3, 3, pile[1]);
            }
        }
        if k > 6 {
            // a rope sags between this pile and the last one on each side
            for (s, end) in ends.iter().enumerate() {
                let _ = s;
                for i in 0..=26 {
                    let tt = i as f32 / 26.0;
                    let (rx, ry) = if vertical {
                        (end.0, (y0 + k - 26) as f32 + 26.0 * tt)
                    } else {
                        ((x0 + k - 26) as f32 + 26.0 * tt, end.1 + (tt * std::f32::consts::PI).sin() * 1.6)
                    };
                    cv.set(rx as i32, ry as i32, rope[if i % 3 == 0 { 2 } else { 3 }]);
                }
            }
        }
        k += 26;
    }
    // a carved mooring post at the seaward end: a stout post with a knob head and a coil of rope round it
    let (bx, by) = if vertical { ((x0 + x1) / 2, y1 - 3) } else { (x1 - 3, (y0 + y1) / 2) };
    lump(cv, bx as f32, by as f32, 3.0, 3.0, &pile, 5, 0.04, 0.05, 0.0);
    cv.set(bx - 1, by - 1, pile[5]);
    cv.rect(bx - 2, by + 1, 5, 1, rope[3]);
    cv.rect(bx - 2, by + 2, 5, 1, rope[1]);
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

/// A low dome of heather in bloom.
fn heather(cv: &mut Cv, x: i32, y: i32, seed: u32) {
    let pal = ramp6([112, 82, 118]);
    lump(cv, x as f32, y as f32 - 1.0, 4.6, 3.0, &pal, seed, 0.2, 0.0, 0.3);
    for i in 0..5 {
        let (dx, dy) = (rnd(i, 1, seed) * 7.0 - 3.5, rnd(i, 2, seed) * 3.6 - 3.0);
        cv.set(x + dx as i32, y + dy as i32, [182, 122, 186]);
    }
}

/// A patch of bilberry or lingonberry: dark leaves with a few bright berries.
fn berries(cv: &mut Cv, x: i32, y: i32, seed: u32) {
    let pal = ramp6([54, 104, 66]);
    lump(cv, x as f32, y as f32 - 1.0, 4.0, 2.6, &pal, seed, 0.2, -0.04, 0.2);
    let c: Rgb = if seed % 2 == 0 { [196, 40, 54] } else { [58, 60, 130] };
    for i in 0..4 {
        let (dx, dy) = (rnd(i, 3, seed) * 6.0 - 3.0, rnd(i, 4, seed) * 3.0 - 2.5);
        cv.set(x + dx as i32, y + dy as i32, c);
        cv.set(x + dx as i32, y + dy as i32 - 1, shade(c, 1.25));
    }
}

/// Bog cotton: a white tuft on a thin stalk.
fn cotton(cv: &mut Cv, x: i32, y: i32) {
    cv.line(x, y + 3, x, y, [76, 128, 78]);
    cv.set(x, y + 3, [60, 110, 70]);
    cv.set(x, y + 2, [76, 130, 80]);
    cv.rect(x - 1, y - 2, 3, 3, [246, 248, 250]);
    cv.set(x - 1, y - 2, [255, 255, 255]);
    cv.set(x + 1, y, [206, 214, 226]);
}

fn harebell(cv: &mut Cv, x: i32, y: i32) {
    cv.set(x, y + 3, [40, 96, 56]);
    cv.set(x, y + 2, [50, 112, 62]);
    cv.set(x, y + 1, [60, 120, 66]);
    cv.set(x + 1, y, [120, 130, 220]);
    cv.set(x + 1, y + 1, [88, 96, 180]);
    cv.set(x, y - 1, [150, 160, 240]);
    cv.set(x - 1, y, [120, 130, 220]);
    cv.set(x - 1, y + 1, [88, 96, 180]);
}

fn fireweed(cv: &mut Cv, x: i32, y: i32) {
    for k in 0..7 {
        cv.set(x, y + k, if k < 4 { [196, 90, 150] } else { [60, 112, 60] });
    }
    for (dx, dy) in [(-1, 1), (1, 2), (-1, 3), (1, 0), (0, -1)] {
        cv.set(x + dx, y + dy, [226, 116, 176]);
    }
}

fn thrift(cv: &mut Cv, x: i32, y: i32) {
    tuft(cv, x, y + 2, &pals().blades, 3, 0);
    cv.set(x - 1, y - 1, [236, 150, 180]);
    cv.set(x, y - 1, [248, 176, 200]);
    cv.set(x + 1, y - 1, [226, 130, 164]);
    cv.set(x, y - 2, [250, 200, 214]);
    cv.set(x, y, [200, 100, 140]);
}

fn cloudberry(cv: &mut Cv, x: i32, y: i32) {
    cv.set(x, y + 1, [52, 108, 56]);
    cv.set(x - 1, y + 1, [64, 124, 62]);
    cv.set(x + 1, y + 1, [64, 124, 62]);
    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 0)] {
        cv.set(x + dx, y + dy, [252, 252, 244]);
    }
    cv.set(x, y, [244, 196, 70]);
}

fn mushroom(cv: &mut Cv, x: i32, y: i32, v: u32) {
    if v % 3 == 0 {
        // fly agaric
        cv.rect(x, y, 2, 3, [238, 232, 210]);
        cv.rect(x + 1, y, 1, 3, [200, 192, 172]);
        cv.rect(x - 2, y - 2, 6, 2, [206, 52, 46]);
        cv.rect(x - 1, y - 3, 4, 1, [226, 76, 62]);
        cv.rect(x - 2, y - 1, 6, 1, [146, 30, 40]);
        cv.set(x - 1, y - 2, [252, 248, 238]);
        cv.set(x + 2, y - 2, [252, 248, 238]);
    } else {
        // a chanterelle: a golden trumpet
        cv.rect(x, y - 1, 2, 3, [232, 180, 70]);
        cv.rect(x - 1, y - 2, 4, 1, [246, 202, 86]);
        cv.set(x - 1, y - 1, [250, 214, 110]);
        cv.set(x + 2, y, [196, 140, 50]);
    }
}

fn cone(cv: &mut Cv, x: i32, y: i32) {
    cv.rect(x, y, 3, 2, [128, 88, 56]);
    cv.set(x, y, [176, 128, 84]);
    cv.set(x + 1, y + 1, [86, 58, 40]);
    cv.set(x + 2, y + 1, [66, 44, 34]);
}

fn pebble(cv: &mut Cv, x: i32, y: i32, base: Rgb) {
    let p = ramp6(base);
    cv.rect(x, y, 3, 2, p[3]);
    cv.set(x, y, p[5]);
    cv.set(x + 1, y, p[4]);
    cv.rect(x + 1, y + 1, 2, 1, p[1]);
    cv.rect(x + 1, y + 2, 3, 1, [22, 36, 40]);
}

/// A fallen birch: a pale log with dark flecks and a cut end.
fn birch_log(cv: &mut Cv, x: i32, y: i32, len: i32) {
    for k in 0..len {
        let sag = (k as f32 / len as f32 * 3.0) as i32;
        cv.set(x + k, y + sag, [236, 234, 224]);
        cv.set(x + k, y + sag + 1, [206, 204, 196]);
        cv.set(x + k, y + sag + 2, [128, 124, 128]);
        if k % 4 == 1 {
            cv.set(x + k, y + sag, [52, 48, 52]);
        }
    }
    cv.set(x - 1, y, [214, 176, 126]);
    cv.set(x - 1, y + 1, [190, 148, 100]);
    cv.set(x, y + 3, [28, 52, 44]);
}

/// A fallen yellow birch leaf.
fn leaf(cv: &mut Cv, x: i32, y: i32, c: Rgb) {
    cv.set(x, y, c);
    cv.set(x + 1, y, shade(c, 0.82));
    cv.set(x, y - 1, shade(c, 1.12));
}

/// Scattered detail on the ground of a Rimelands room: wiry grass, heather and berries, bog cotton, flowers, mushrooms,
/// cones, stones and fallen birch.
pub fn decorate(seed: u32, cv: &mut Cv, ok: &dyn Fn(i32, i32) -> bool) {
    let n = |k: u32| (hash(k as i32, 7, seed) % 10_000) as f32 / 10_000.0;
    let p = pals();
    let at = |a: u32, b: u32| ((n(a) * AW as f32) as i32, (n(b) * AH as f32) as i32);
    // wiry grass in clumps
    for i in 0..1250 {
        let (x, y) = at(i * 3, i * 3 + 1);
        if ok(x, y) {
            tuft(cv, x, y, &p.blades, 3 + (n(i * 3 + 2) * 3.0) as i32, if i % 2 == 0 { 1 } else { -1 });
        }
    }
    // drifts of flowers: harebell and cloudberry in the turf, fireweed along the edges of the woods
    for k in 0..14u32 {
        let (cx, cy) = (60.0 + n(900 + k) * 840.0, 70.0 + n(950 + k) * 400.0);
        let kind = hash(k as i32, 3, seed) % 4;
        for j in 0..9u32 {
            let a = n(1000 + k * 17 + j) * std::f32::consts::TAU;
            let r = n(1400 + k * 17 + j).sqrt() * 24.0;
            let (x, y) = ((cx + a.cos() * r) as i32, (cy + a.sin() * r * 0.6) as i32);
            if !ok(x, y) {
                continue;
            }
            match kind {
                0 => harebell(cv, x, y),
                1 => cloudberry(cv, x, y),
                2 => fireweed(cv, x, y),
                _ => {
                    if j % 2 == 0 {
                        harebell(cv, x, y)
                    } else {
                        cloudberry(cv, x, y)
                    }
                }
            }
        }
    }
    // heather and berry patches
    for i in 0..44u32 {
        let (x, y) = at(i * 5 + 700, i * 5 + 701);
        if ok(x, y) {
            if i % 3 == 0 {
                berries(cv, x, y, i + seed);
            } else {
                heather(cv, x, y, i + seed);
            }
        }
    }
    for i in 0..22u32 {
        let (x, y) = at(i * 5 + 2000, i * 5 + 2001);
        if ok(x, y) && ok(x, y + 4) {
            cotton(cv, x, y);
            if ok(x + 4, y + 1) {
                cotton(cv, x + 4, y + 1);
            }
        }
    }
    // mushrooms, cones and the first yellow leaves
    for i in 0..18u32 {
        let (x, y) = (60 + (n(i * 5 + 900) * 840.0) as i32, 60 + (n(i * 5 + 901) * 420.0) as i32);
        if ok(x, y) {
            mushroom(cv, x, y, i);
        }
    }
    for i in 0..60u32 {
        let (x, y) = at(i * 3 + 3200, i * 3 + 3201);
        if ok(x, y) {
            cone(cv, x, y);
        }
    }
    let gold: [Rgb; 4] = [[236, 190, 66], [220, 150, 50], [244, 214, 96], [196, 120, 48]];
    for i in 0..80u32 {
        let (x, y) = at(i * 3 + 3000, i * 3 + 3001);
        if ok(x, y) {
            leaf(cv, x, y, gold[(hash(i as i32, 1, seed) % 4) as usize]);
        }
    }
    for i in 0..5u32 {
        let (x, y) = at(i * 7 + 4000, i * 7 + 4001);
        if ok(x, y) && ok(x + 13, y + 4) {
            birch_log(cv, x, y, 12 + (n(i + 77) * 6.0) as i32);
        }
    }
    for i in 0..34u32 {
        let (x, y) = at(i * 5 + 5000, i * 5 + 5001);
        if ok(x, y) {
            pebble(cv, x, y, if i % 4 == 0 { [188, 176, 166] } else { [138, 140, 154] });
        }
    }
    // thrift along the water's edge is placed by the sea-side check in `ok`
    for i in 0..22u32 {
        let (x, y) = at(i * 9 + 6000, i * 9 + 6001);
        if ok(x, y) {
            thrift(cv, x, y);
        }
    }
}

/// Worn ground round the foot of big props: trodden earth, soot at the forge, wood chips at the slip, ash at a fire. The
/// ground colour underneath is kept and only darkened and warmed, in a dithered, irregular patch.
pub fn skirts(cv: &mut Cv, props: &[Prop], seed: u32) {
    use crate::props::Kind;
    for p in props {
        let (rx, ry, warm, k): (f32, f32, Rgb, f32) = match p.kind {
            Kind::Longhouse => (92.0, 12.0, [146, 116, 82], 0.5),
            Kind::Naust => (46.0, 10.0, [112, 96, 80], 0.5),
            Kind::FishRack => (54.0, 8.0, [140, 120, 96], 0.4),
            Kind::Smithy => (82.0, 16.0, [44, 38, 40], 0.78),
            Kind::HullOnSlip => (86.0, 14.0, [176, 140, 96], 0.55),
            Kind::Charcoal => (36.0, 11.0, [34, 28, 30], 0.8),
            Kind::FeastTable => (56.0, 9.0, [146, 120, 86], 0.4),
            Kind::ShipMound => (66.0, 11.0, [136, 126, 104], 0.4),
            Kind::Runestone => (14.0, 5.0, [110, 108, 100], 0.4),
            Kind::Bonfire => (30.0, 10.0, [64, 56, 52], 0.6),
            Kind::Barrel => (14.0, 5.0, [140, 110, 76], 0.5),
            Kind::Spruce | Kind::Pine | Kind::Birch => (16.0, 4.5, [110, 84, 60], 0.5),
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
                        cv.set(x, y, shade(mix(c, warm, k * strength + 0.1), 0.92));
                    }
                }
            }
        }
        // what lies on the trodden ground: chips of new wood at the slip, slag and charcoal at the forge
        let (chips, tint): (u32, [Rgb; 3]) = match p.kind {
            Kind::HullOnSlip => (70, [[236, 206, 150], [214, 172, 110], [190, 142, 86]]),
            Kind::Smithy => (46, [[96, 92, 100], [58, 54, 60], [150, 70, 40]]),
            Kind::Charcoal => (40, [[58, 52, 56], [36, 32, 36], [84, 70, 64]]),
            Kind::FishRack => (24, [[226, 220, 200], [190, 186, 170], [150, 146, 134]]),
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
                    cv.set(x + 1, y, shade(c, 0.84));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lum(c: Rgb) -> f32 {
        0.3 * c[0] as f32 + 0.59 * c[1] as f32 + 0.11 * c[2] as f32
    }

    #[test]
    fn every_room_has_at_least_three_ground_covers() {
        for seed in [202u32, 212, 222, 232] {
            let mut kinds = std::collections::HashSet::new();
            for y in (0..540).step_by(3) {
                for x in (0..960).step_by(3) {
                    let c = terrain(x, y, seed, 0.5);
                    let p = pals();
                    for (name, pal) in [
                        ("turf", &p.turf),
                        ("heath", &p.heath),
                        ("granite", &p.granite),
                        ("litter", &p.litter),
                        ("bog", &p.bog),
                    ] {
                        if pal.contains(&c) {
                            kinds.insert(name);
                        }
                    }
                }
            }
            assert!(kinds.len() >= 3, "room seed {seed} has only {kinds:?}");
        }
    }

    #[test]
    fn the_fjord_moves_and_is_never_black() {
        let frames: Vec<Vec<Rgb>> = (0..4)
            .map(|ph| (0..400).map(|i| water(10.0 + (i % 40) as f32, 100 + i, 200 + i / 3, ph, 4, 9)).collect())
            .collect();
        assert_ne!(frames[0], frames[1]);
        assert!(frames.iter().flatten().all(|c| c.iter().all(|v| *v > 20)));
    }

    #[test]
    fn roads_are_lit_on_the_lower_right_bank() {
        let lit: f32 = (0..60).map(|i| lum(path_pixel(0.9, (0.7, 0.7), 100 + i, 50, 3))).sum();
        let dark: f32 = (0..60).map(|i| lum(path_pixel(0.9, (-0.7, -0.7), 100 + i, 50, 3))).sum();
        assert!(lit > dark, "lit {lit} should exceed shadowed {dark}");
    }

    #[test]
    fn the_yard_is_paved_with_more_than_one_stone() {
        let tones: std::collections::HashSet<Rgb> =
            (0..400).map(|i| plaza_pixel(100 + i % 40, 100 + i / 40, false, 5)).collect();
        assert!(tones.len() > 6);
    }
}
