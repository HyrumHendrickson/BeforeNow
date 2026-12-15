//! The Olive Coast, painted: the ground, roads, paving, sea, shore, jetties and the great earthworks of Classical
//! Greece (the citadel rock, the theatre bowl and the gorge below the oracle).
//!
//! The country is a dry limestone land: sun-gold grass and silver-green sage over pale stony soil, red earth under the
//! olive groves, grey bedrock breaking through the turf, sacred ways of packed earth set with flags, island lanes of
//! grey slate with whitewashed joints, and a deep, clear Aegean blue. The sprites live in `olive_props/`; the lighting
//! model (six hue-shifted tones, light from the upper left) is the one in `paint.rs`. `hollows.rs` hands the Greek
//! theme to the painters here.

#![allow(clippy::too_many_arguments)]

use crate::canvas::{Cv, Rgb, dither, hash, mix, rnd, shade, vnoise};
use crate::kit::{self, Crag, Jetty, Sea, Shore};
use crate::paint::{LIGHT, lump, ramp6, tone};
use crate::world::{AH, AW, Prop};
use std::sync::OnceLock;

/// The seed of the island harbour, whose lanes and squares are Cycladic slate with whitewashed joints.
pub const HARBOUR_SEED: u32 = 535;

struct Pals {
    turf: [Rgb; 6],
    gold: [Rgb; 6],
    sage: [Rgb; 6],
    rock: [Rgb; 6],
    track: [Rgb; 6],
    flag: [Rgb; 6],
    slate: [Rgb; 6],
    marble: [Rgb; 6],
    sand: [Rgb; 6],
    blades: [Rgb; 6],
}

fn pals() -> &'static Pals {
    static P: OnceLock<Pals> = OnceLock::new();
    P.get_or_init(|| Pals {
        turf: ramp6([150, 154, 82]),
        gold: ramp6([204, 182, 102]),
        sage: ramp6([140, 154, 116]),
        rock: ramp6([216, 204, 176]),
        track: ramp6([210, 190, 150]),
        flag: ramp6([214, 206, 188]),
        slate: ramp6([132, 136, 144]),
        marble: ramp6([234, 228, 212]),
        sand: ramp6([224, 210, 172]),
        blades: ramp6([156, 158, 84]),
    })
}

fn sstep(e: f32) -> f32 {
    let e = e.clamp(0.0, 1.0);
    e * e * (3.0 - 2.0 * e)
}

/// A ground pixel of the Olive Coast: sun-gold turf that drifts towards a silver-green sage over a hundred pixels, and
/// now and then a broad bed of pale limestone breaking through it, its edge soft and its surface cracked into a few
/// lit plates. No speckle, no stains: the red earth of the groves is laid round the trees by `skirts`.
pub fn terrain(x: i32, y: i32, seed: u32, n: f32) -> Rgb {
    let p = pals();
    let (fx, fy) = (x as f32, y as f32);
    let broad = vnoise(fx / 120.0, fy / 86.0, seed + 3) * 0.6 + vnoise(fx / 46.0, fy / 36.0, seed + 4) * 0.4;
    let blade = vnoise(fx * 0.5, fy * 0.2, seed + 5) - 0.5;
    let l = 0.48 + (n - 0.5) * 0.14 + (broad - 0.5) * 0.18 + blade * 0.04;
    let t = tone(l, x, y, 0.25);
    let gold = sstep((vnoise(fx / 160.0 + 3.0, fy / 120.0, seed + 9) - 0.42) / 0.3);
    let sage = sstep((vnoise(fx / 140.0, fy / 100.0 + 7.0, seed + 10) - 0.6) / 0.2);
    let c = mix(mix(p.turf[t], p.gold[t], gold * 0.55), p.sage[t], sage * 0.45);
    // a faint pale mottle where the limestone lies close under the turf: soft, low contrast, never a patch
    let bed = vnoise(fx / 80.0 + 5.0, fy / 52.0, seed + 12);
    let pale = sstep((bed - 0.55) / 0.3) * 0.22;
    mix(c, p.rock[tone(l + 0.1, x, y, 0.3)], pale)
}

/// A road pixel. On the mainland it is a sacred way of packed pale earth with flat limestone flags set into its middle,
/// dust drifted between them and grass at the verges; in the island harbour it is a Cycladic lane of grey slate flags
/// whose joints are whitewashed. `t` is the distance from the centre line as a fraction of the half width and `g`
/// points outwards, so that the bank on the upper left is in shadow.
pub fn path_pixel(t: f32, g: (f32, f32), x: i32, y: i32, seed: u32) -> Rgb {
    let p = pals();
    let s = g.0 * LIGHT.0 + g.1 * LIGHT.1;
    let bank = sstep((t - 0.6) / 0.4);
    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
    if t > 0.94 && rnd(x, y / 2, seed + 26) < (t - 0.94) * 9.0 {
        return p.turf[tone(0.42, x, y, 0.3)];
    }
    let cell = |sx: i32, sy: i32| {
        let (cx, cy) = (x.div_euclid(sx), y.div_euclid(sy));
        let (mut d1, mut d2, mut id) = (f32::MAX, f32::MAX, 0u32);
        for j in -1..=1 {
            for i in -1..=1 {
                let (gx, gy) = (cx + i, cy + j);
                let px = (gx * sx) as f32 + 2.0 + rnd(gx, gy, seed + 61) * (sx as f32 - 4.0);
                let py = (gy * sy) as f32 + 2.0 + rnd(gx, gy, seed + 62) * (sy as f32 - 4.0);
                let d = ((fx - px) * 0.8).hypot(fy - py);
                if d < d1 {
                    d2 = d1;
                    d1 = d;
                    id = hash(gx, gy, seed + 63);
                } else if d < d2 {
                    d2 = d;
                }
            }
        }
        (d2 - d1, id)
    };
    if seed == HARBOUR_SEED {
        // slate flags with a white joint, the kerb whitewashed too
        if t > 0.86 {
            return p.marble[tone(0.62 - s * 0.2 * bank, x, y, 0.3)];
        }
        let (gap, id) = cell(16, 10);
        if gap < 1.2 {
            return p.marble[tone(0.60, x, y, 0.3)];
        }
        let l = 0.50 + ((id % 100) as f32 / 100.0 - 0.5) * 0.18 - if gap < 2.4 { 0.06 } else { 0.0 } - s * 0.1 * bank;
        let c = p.slate[tone(l, x, y, 0.3)];
        return if id % 5 == 0 { mix(c, [150, 130, 120], 0.25) } else { c };
    }
    // the earth of the track: pale, dusty, a darker trodden band on either side of the flags
    let worn = ((t - 0.55).abs() < 0.12) as i32 as f32;
    let mut l = 0.58 - s * 0.32 * bank - worn * 0.05 + (vnoise(fx / 6.0, fy / 4.0, seed + 30) - 0.5) * 0.08;
    if rnd(x / 2, y / 2, seed + 31) < 0.05 {
        l += 0.12; // grit
    }
    if t < 0.5 {
        let (gap, id) = cell(17, 11);
        let lay = vnoise(fx / 30.0, fy / 30.0, seed + 33) > 0.3;
        if lay && gap > 1.4 && id % 4 != 0 {
            let edge = gap < 2.6;
            let l2 = 0.62 + ((id % 100) as f32 / 100.0 - 0.5) * 0.14 + if edge { 0.08 } else { 0.0 };
            return p.flag[tone(l2, x, y, 0.3)];
        }
        if lay && gap <= 1.4 {
            l -= 0.12;
        }
    }
    p.track[tone(l, x, y, 0.3)]
}

/// A paved court: marble slabs set in a plain grid, each wider than deep and domed a little, with a darker course every
/// fourth row. In the island harbour the square is slate with whitewashed joints instead. `edge` is the kerb.
pub fn plaza_pixel(x: i32, y: i32, edge: bool, seed: u32) -> Rgb {
    let p = pals();
    if seed == HARBOUR_SEED {
        let (u, v) = (x.rem_euclid(18), y.rem_euclid(11));
        if edge || u == 17 || v == 10 {
            return p.marble[tone(0.62, x, y, 0.3)];
        }
        let id = hash(x.div_euclid(18), y.div_euclid(11), seed + 51);
        let l = 0.50 + ((id % 100) as f32 / 100.0 - 0.5) * 0.16 + if u == 0 || v == 0 { 0.06 } else { 0.0 };
        return p.slate[tone(l, x, y, 0.3)];
    }
    const SX: i32 = 28;
    const SY: i32 = 15;
    let (col, row) = (x.div_euclid(SX), y.div_euclid(SY));
    let (u, v) = (x.rem_euclid(SX), y.rem_euclid(SY));
    let id = hash(col, row, seed + 51);
    if u == SX - 1 || v == SY - 1 {
        return p.marble[tone(0.30, x, y, 0.2)];
    }
    let base = 0.60 + ((id % 100) as f32 / 100.0 - 0.5) * 0.10 - if row.rem_euclid(4) == 3 { 0.08 } else { 0.0 };
    let (dx, dy) = ((u as f32 - SX as f32 / 2.0) / (SX as f32 / 2.0), (v as f32 - SY as f32 / 2.0) / (SY as f32 / 2.0));
    let mut l = base - (dx * LIGHT.0.abs() + dy * LIGHT.1.abs()) * 0.08;
    if u == 0 || v == 0 {
        l += 0.08;
    }
    if edge {
        l += 0.08;
    }
    l += (vnoise(x as f32 * 0.3, y as f32 * 0.3, seed + 57) - 0.5) * 0.06;
    let c = p.marble[tone(l, x, y, 0.4)];
    if id % 6 == 0 { mix(c, [222, 196, 158], 0.14) } else { c }
}

/// The thickness of a paved court: a front face of two courses of blocks with a lit lip, the shaded end on the east and
/// a soft contact shadow on the ground below.
pub fn plaza_front(cv: &mut Cv, x0: f32, x1: f32, y1: f32, seed: u32) {
    let p = pals();
    let (x0, x1, top, depth) = (x0 as i32, x1 as i32, y1 as i32 + 1, 7);
    let stone = if seed == HARBOUR_SEED { &p.marble } else { &p.flag };
    for y in top..top + depth {
        let ry = y - top;
        for x in x0..=x1 {
            let bx = (x + (ry / 4) * 13 + (seed % 5) as i32).rem_euclid(30);
            let mut l = 0.50 - ry as f32 * 0.015;
            if ry % 4 == 3 || bx == 29 {
                l -= 0.12;
            }
            if ry == 0 {
                l += 0.14;
            }
            cv.set(x, y, stone[tone(l, x, y, 0.3)]);
        }
        for k in 0..3 {
            cv.set(x1 + 1 + k, y - k / 2, stone[1]);
        }
    }
    for y in top + depth..top + depth + 4 {
        let k = 1.0 - (y - top - depth) as f32 / 4.0;
        for x in x0 + 2..=x1 + 4 {
            if let Some(c) = cv.get(x, y) {
                cv.set(x, y, shade(mix(c, [40, 48, 96], 0.16 * k), 1.0 - 0.28 * k));
            }
        }
    }
}

/// Water at depth `d`: the Aegean, a clear aquamarine over white sand that falls away quickly to a deep, saturated blue.
pub fn water(d: f32, x: i32, y: i32, phase: u32, frames: u32, seed: u32) -> Rgb {
    static SEA: Sea = Sea {
        stops: [[136, 214, 210], [86, 182, 204], [52, 142, 196], [36, 108, 182], [30, 80, 160], [24, 58, 132]],
        deep: 64.0,
        net: [228, 250, 244],
        weed: [40, 96, 118],
        crest: [214, 236, 248],
        glint: [248, 252, 248],
        sand: [232, 222, 190],
        foam: [242, 250, 250],
        foam_soft: [218, 240, 244],
    };
    kit::sea(&SEA, d, x, y, phase, frames, seed)
}

/// The shore: a shingle of white and grey limestone pebbles, sea squill and dry grass giving way to the ground.
pub fn beach(d: f32, x: i32, y: i32, seed: u32, under: Rgb) -> Rgb {
    let p = pals();
    let s = Shore {
        sand: p.sand,
        rock: p.rock,
        turf: p.gold,
        dark_stone: [120, 124, 140],
        weed: [[96, 86, 58], [120, 104, 66], [82, 76, 54]],
    };
    kit::shore(&s, d, x, y, seed, under)
}

/// A timber jetty on stone piles.
pub fn deck(cv: &mut Cv, d: (f32, f32, f32, f32), seed: u32, in_water: &dyn Fn(i32, i32) -> bool) {
    kit::jetty(&Jetty::new([150, 112, 76], [196, 190, 176]), cv, d, seed, in_water)
}

/// A raised rock or terrace of fitted limestone with tufts of caper and fig in its cracks (see `kit::cliff`).
pub fn cliff(cv: &mut Cv, x0: f32, x1: f32, y_top: f32, h: f32, polygonal: bool, stair: Option<(f32, f32)>, seed: u32) {
    let p = pals();
    let c = Crag { face: p.rock, stair: p.marble, plant: ramp6([92, 126, 70]) };
    kit::cliff(&c, cv, x0, x1, y_top, h, polygonal, stair, seed)
}

/// The bowl of a theatre cut into the hillside north of its orchestra, which is centred on (`cx`, `cy`): rows of
/// limestone seats on concentric half ellipses rising away from the viewer (a lit tread and a shaded riser on each),
/// radial stairs dividing it into wedges, a walkway across the middle, the front row of carved thrones, and the round
/// orchestra of beaten earth with its stone kerb and the altar base in the middle. `rx` and `ry` are the outer edge.
pub fn cavea(cv: &mut Cv, cx: f32, cy: f32, rx: f32, ry: f32, seed: u32) {
    let p = pals();
    let (orx, ory) = (rx * 0.24, rx * 0.24 * 0.40);
    let rows = 22.0;
    let wedges = 12.0;
    for y in (cy - ry - 4.0) as i32..=(cy + ory + 2.0) as i32 {
        for x in (cx - rx - 2.0) as i32..=(cx + rx + 2.0) as i32 {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let (dx, dy) = ((fx - cx) / rx, (fy - cy) / ry);
            let rr = (dx * dx + dy * dy).sqrt();
            // the orchestra: a full ellipse
            let (ox, oy) = ((fx - cx) / orx, (fy - cy) / ory);
            let ro = (ox * ox + oy * oy).sqrt();
            if ro <= 1.0 {
                let c = if ro > 0.93 {
                    p.flag[tone(if oy < 0.0 { 0.66 } else { 0.40 }, x, y, 0.2)]
                } else if ro < 0.09 {
                    p.marble[tone(0.62 - ox * 0.2, x, y, 0.2)]
                } else {
                    p.track[tone(0.60 + (vnoise(fx / 5.0, fy / 3.0, seed) - 0.5) * 0.1, x, y, 0.3)]
                };
                cv.set(x, y, c);
                continue;
            }
            if fy > cy + 2.0 || rr > 1.0 {
                continue;
            }
            // where in the bowl: s 0 at the inner edge (round the orchestra) to 1 at the top
            let inner = 0.30;
            let s = ((rr - inner) / (1.0 - inner)).clamp(0.0, 1.0);
            if rr < inner {
                // the gangway round the orchestra
                cv.set(x, y, p.flag[tone(0.58 + (rnd(x / 4, y / 2, seed) - 0.5) * 0.06, x, y, 0.3)]);
                continue;
            }
            let k = s * rows;
            let f = k.fract();
            let row = k as i32;
            let ang = dy.atan2(dx); // -pi .. 0 over the bowl
            let wedge = ((ang + std::f32::consts::PI) / std::f32::consts::PI * wedges).fract();
            let stair = wedge < 0.07 || wedge > 0.965;
            let walkway = row == 11;
            let mut l = if walkway {
                0.62
            } else if stair {
                // steps of the stair: two to each row of seats
                if (k * 2.0).fract() < 0.45 { 0.70 } else { 0.42 }
            } else if f < 0.38 {
                0.46 - s * 0.04 // the riser, facing the viewer
            } else if f < 0.48 {
                0.34 // the shadow under the seat's lip
            } else {
                0.62 - (f - 0.48) * 0.12 // the seat itself, lit from above
            };
            // the further rows lie in the hill's soft haze
            l += (rnd(row, (wedge * 9.0) as i32, seed + 3) - 0.5) * 0.05 + s * 0.04;
            if row == 0 && !stair && f > 0.48 {
                l += 0.06; // the thrones of the front row
            }
            // the top: a retaining wall
            if rr > 0.975 {
                l = 0.38;
            }
            cv.set(x, y, p.flag[tone(l, x, y, 0.25)]);
        }
    }
}

/// The gorge east of `x0`: a lit rim of limestone, a sheer drop whose face is in shade, a valley floor far below covered
/// with the silver of an olive grove in terraces and a pale river winding through it, all softened by a blue haze that
/// thickens with depth, and the far wall of the gorge rising at the right in warm light.
pub fn gorge(cv: &mut Cv, x0: f32, seed: u32) {
    let p = pals();
    let green = ramp6([118, 144, 108]);
    for y in 0..AH {
        let fy = y as f32;
        let rim = x0 + (vnoise(fy / 14.0, 3.0, seed) - 0.5) * 20.0 + (fy / 37.0).sin() * 6.0;
        let far = AW as f32 - 46.0 + (vnoise(fy / 20.0, 6.0, seed) - 0.5) * 24.0;
        let river = (rim + far) * 0.5 + (fy / 60.0).sin() * 24.0 + (vnoise(fy / 30.0, 8.0, seed) - 0.5) * 18.0;
        for x in (rim - 6.0).max(0.0) as i32..AW {
            let fx = x as f32;
            let t = fx - rim;
            let c = if t < -2.0 {
                // the lit lip of the rim
                p.rock[tone(0.78 - (-t - 2.0).min(4.0) * 0.03, x, y, 0.3)]
            } else if t < 16.0 {
                // the near cliff face drops away in shade, banded
                let band = (fy * 0.21 + vnoise(fx / 9.0, fy / 20.0, seed + 8) * 3.0).sin() * 0.05;
                p.rock[tone(0.30 - t * 0.008 + band, x, y, 0.3)]
            } else if fx > far {
                let k = (fx - far) / 46.0;
                let l = 0.48 + k * 0.2 + (vnoise(fx / 5.0, fy / 14.0, seed + 4) - 0.5) * 0.10;
                mix(p.rock[tone(l, x, y, 0.3)], [170, 190, 220], 0.28)
            } else {
                let big = vnoise(fx / 36.0, fy / 26.0, seed + 5);
                let fine = vnoise(fx / 5.0, fy / 4.0, seed + 6);
                let l = 0.34 + big * 0.24 + (fine - 0.5) * 0.08;
                let mut c = green[tone(l, x, y, 0.3)];
                // terraces: long soft bands of lighter and darker grove
                if (fy * 0.3 + big * 7.0).sin() > 0.55 {
                    c = mix(c, [170, 188, 150], 0.18);
                }
                if (fx - river).abs() < 2.5 + vnoise(fy / 9.0, 2.0, seed) * 1.5 {
                    c = [176, 204, 214];
                }
                mix(c, [150, 176, 216], 0.42 + big * 0.1 + (t / 400.0).min(0.1))
            };
            cv.set(x, y, c);
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// scattered detail
// ---------------------------------------------------------------------------------------------------------------

fn tuft(cv: &mut Cv, x: i32, y: i32, pal: &[Rgb; 6], h: i32, lean: i32) {
    for k in 0..3 {
        let bh = h - (k % 2);
        for j in 0..bh {
            let px = x + k - 1 + if j >= bh - 2 { lean } else { 0 };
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

/// A cushion of grey sage or thyme, the low scrub of the hills, sometimes in flower.
fn cushion(cv: &mut Cv, x: i32, y: i32, seed: u32, bloom: Option<Rgb>) {
    let pal = ramp6(if seed % 2 == 0 { [128, 144, 112] } else { [112, 134, 88] });
    lump(cv, x as f32, y as f32 - 2.0, 5.4, 3.2, &pal, seed, 0.22, 0.0, 0.35);
    if let Some(c) = bloom {
        for i in 0..6 {
            let (dx, dy) = (rnd(i, 1, seed) * 9.0 - 4.5, rnd(i, 2, seed) * 4.0 - 4.4);
            cv.set(x + dx as i32, y + dy as i32, c);
        }
    }
    cv.rect(x - 3, y + 1, 7, 1, [70, 76, 70]);
}

/// An asphodel: a tall stem of white starry flowers over a tuft of leaves.
fn asphodel(cv: &mut Cv, x: i32, y: i32) {
    for k in 0..3 {
        cv.set(x - 1 + k, y, [104, 128, 70]);
        cv.set(x - 2 + k * 2, y - 1, [118, 142, 76]);
    }
    for j in 2..11 {
        cv.set(x, y - j, [110, 132, 80]);
    }
    for j in 0..4 {
        cv.set(x - 1, y - 7 - j * 2, [244, 238, 230]);
        cv.set(x + 1, y - 8 - j * 2, [226, 216, 214]);
    }
    cv.set(x, y - 12, [250, 246, 236]);
}

/// A red anemone.
fn anemone(cv: &mut Cv, x: i32, y: i32, c: Rgb) {
    cv.set(x, y + 2, [72, 116, 58]);
    cv.set(x, y + 1, [84, 128, 62]);
    cv.rect(x - 1, y - 1, 3, 2, c);
    cv.set(x - 1, y - 1, shade(c, 1.2));
    cv.set(x, y, [40, 30, 48]);
}

fn pebble(cv: &mut Cv, x: i32, y: i32, base: Rgb) {
    let p = ramp6(base);
    cv.rect(x, y, 3, 2, p[3]);
    cv.set(x, y, p[5]);
    cv.rect(x + 1, y + 1, 2, 1, p[1]);
    cv.rect(x + 1, y + 2, 3, 1, [60, 56, 64]);
}

/// A sherd of black-figure pottery: orange clay with a black glaze stripe.
fn sherd(cv: &mut Cv, x: i32, y: i32) {
    cv.rect(x, y, 4, 2, [204, 116, 66]);
    cv.set(x, y, [230, 152, 100]);
    cv.rect(x + 1, y + 1, 2, 1, [40, 32, 36]);
    cv.set(x + 3, y + 1, [132, 70, 46]);
}

/// Scattered detail on the ground of a Greek room: dry grass, cushions of sage and thyme, asphodel, anemones and
/// chamomile in drifts, pale stones and the odd sherd.
pub fn decorate(seed: u32, cv: &mut Cv, ok: &dyn Fn(i32, i32) -> bool) {
    let n = |k: u32| (hash(k as i32, 7, seed) % 10_000) as f32 / 10_000.0;
    let p = pals();
    let at = |a: u32, b: u32| ((n(a) * AW as f32) as i32, (n(b) * AH as f32) as i32);
    for i in 0..260 {
        let (x, y) = at(i * 3, i * 3 + 1);
        if ok(x, y) {
            let pal = if rnd(x / 50, y / 50, seed) < 0.6 { &p.gold } else { &p.blades };
            tuft(cv, x, y, pal, 3 + (n(i * 3 + 2) * 3.0) as i32, if i % 2 == 0 { 1 } else { -1 });
        }
    }
    for i in 0..22u32 {
        let (x, y) = at(i * 5 + 700, i * 5 + 701);
        if ok(x, y) && ok(x + 5, y) && ok(x - 5, y) {
            let bloom = match i % 4 {
                0 => Some([198, 150, 206]),
                1 => Some([240, 236, 226]),
                _ => None,
            };
            cushion(cv, x, y, seed + i, bloom);
        }
    }
    // drifts of flowers: anemones, chamomile, asphodel
    for k in 0..6u32 {
        let (cx, cy) = (70.0 + n(900 + k) * 820.0, 80.0 + n(950 + k) * 390.0);
        let kind = hash(k as i32, 3, seed) % 3;
        for j in 0..7u32 {
            let a = n(1000 + k * 17 + j) * std::f32::consts::TAU;
            let r = n(1400 + k * 17 + j).sqrt() * 22.0;
            let (x, y) = ((cx + a.cos() * r) as i32, (cy + a.sin() * r * 0.55) as i32);
            if !ok(x, y) {
                continue;
            }
            match kind {
                0 => anemone(cv, x, y, if j % 3 == 0 { [176, 70, 150] } else { [212, 48, 48] }),
                1 => {
                    cv.set(x, y, [248, 244, 232]);
                    cv.set(x + 1, y, [244, 236, 220]);
                    cv.set(x, y - 1, [236, 200, 72]);
                }
                _ => {
                    if j % 2 == 0 {
                        asphodel(cv, x, y)
                    }
                }
            }
        }
    }
    for i in 0..18u32 {
        let (x, y) = at(i * 5 + 5000, i * 5 + 5001);
        if ok(x, y) {
            pebble(cv, x, y, if i % 3 == 0 { [214, 208, 194] } else { [176, 172, 168] });
        }
    }
    for i in 0..3u32 {
        let (x, y) = at(i * 9 + 7000, i * 9 + 7001);
        if ok(x, y) {
            sherd(cv, x, y);
        }
    }
}

/// Worn ground round the foot of big props: red earth under the olives, trodden pale dust before the temples, gates,
/// stoas and houses, damp stone at the fountain houses, ash and dust round the altars.
pub fn skirts(cv: &mut Cv, props: &[Prop], seed: u32) {
    use crate::props::Kind;
    for p in props {
        let (rx, ry, dx, warm, k): (f32, f32, f32, Rgb, f32) = match p.kind {
            Kind::OliveTree => (26.0, 7.0, 4.0, [168, 108, 74], 0.55),
            Kind::GreekTemple => (96.0, 15.0, 14.0, [214, 202, 176], 0.55),
            Kind::RoundTemple => (64.0, 13.0, 4.0, [214, 202, 176], 0.5),
            Kind::Stoa => (110.0, 12.0, 10.0, [206, 190, 156], 0.5),
            Kind::Propylon => (80.0, 12.0, 8.0, [214, 204, 180], 0.5),
            Kind::CubeHouse => (44.0, 9.0, 8.0, [212, 204, 188], 0.45),
            Kind::Krene => (40.0, 10.0, 4.0, [132, 140, 140], 0.45),
            Kind::Altar => (40.0, 10.0, 4.0, [150, 136, 120], 0.45),
            Kind::Skene => (110.0, 12.0, 6.0, [208, 190, 154], 0.5),
            _ => continue,
        };
        let (cx, cy) = (p.x + dx, p.y - 2.0);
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
                        cv.set(x, y, shade(mix(c, warm, k * strength + 0.1), 0.97));
                    }
                }
            }
        }
    }
}
