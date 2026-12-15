//! The painters every redone cluster shares: sea and lake water, shingle shores and timber jetties.
//!
//! A cluster does not copy these. It gives them a palette (`Sea`, `Shore`, `Jetty`) and keeps its own character in
//! the palette: the colour of the water at each depth, the glints and the foam, the stones of the shore and the wood of
//! the piers. Everything that moves is periodic in the frame, so the water's loop is seamless (`STYLE.md` section 4).

#![allow(clippy::too_many_arguments)]

use crate::canvas::{Cv, Rgb, dither, hash, mix, rnd, shade, vnoise};
use crate::paint::{lump, ramp6, tone};

/// The colours and scale of a body of water.
pub struct Sea {
    /// The water from the shallows (0) to the deep (5).
    pub stops: [Rgb; 6],
    /// How far from the shore (in pixels) the water reaches its deepest colour.
    pub deep: f32,
    /// The net of light on the floor of the shallows.
    pub net: Rgb,
    /// Weed and rock on the floor of the shallows.
    pub weed: Rgb,
    /// The soft crests of the swell.
    pub crest: Rgb,
    /// The rare bright glint.
    pub glint: Rgb,
    /// The sand that tints the water at the very edge.
    pub sand: Rgb,
    /// The lace of foam on the shore, and its soft edge.
    pub foam: Rgb,
    pub foam_soft: Rgb,
}

/// The ground between the water and the land.
pub struct Shore {
    pub sand: [Rgb; 6],
    pub rock: [Rgb; 6],
    /// The ramp of the turf that creeps down onto the shore.
    pub turf: [Rgb; 6],
    pub dark_stone: Rgb,
    /// Three tones of dry weed along the tide line.
    pub weed: [Rgb; 3],
}

/// The timber and stone of a jetty.
pub struct Jetty {
    pub wood: [Rgb; 6],
    pub stone: [Rgb; 6],
    pub shadow: Rgb,
    pub foam: Rgb,
}

impl Jetty {
    pub fn new(wood: Rgb, stone: Rgb) -> Jetty {
        Jetty { wood: ramp6(wood), stone: ramp6(stone), shadow: [30, 40, 100], foam: [226, 244, 244] }
    }
}

/// Water at depth `d` in frame `phase` of `frames`: the Aegean, a clear aquamarine over white sand and pebbles that
/// falls away quickly to a deep, saturated blue, with soft swell bands, a fine ripple of light in the shallows, a few
/// glints and a lace of foam on the shore. Every moving term is periodic in the frame, so the loop is seamless.
pub fn sea(s: &Sea, d: f32, x: i32, y: i32, phase: u32, frames: u32, seed: u32) -> Rgb {
    let (fx, fy) = (x as f32, y as f32);
    let ph = phase as f32 * std::f32::consts::TAU / frames as f32;
    let (cs, sn) = (ph.cos(), ph.sin());
    let deep = (d / s.deep).clamp(0.0, 1.0);
    let swell = vnoise(fx / 40.0 + cs * 0.35, fy / 18.0 + sn * 0.35, seed + 31);
    let i = (deep.sqrt() * 4.6 + (swell - 0.5) * 0.45 + dither(x, y) * 0.5 + 0.25).floor().clamp(0.0, 5.0) as usize;
    let mut c = s.stops[i];
    // a fine net of light over the sand, fading as the sea deepens
    if d < 40.0 {
        let a = vnoise(fx / 7.0 + cs * 1.1, fy / 5.0 + sn * 1.1, seed + 60);
        let b = vnoise(fx / 7.0 - sn * 1.1 + 30.0, fy / 5.0 + cs * 1.1 + 30.0, seed + 61);
        let net = 1.0 - ((a - b).abs() * 6.0).min(1.0);
        if net > 0.8 {
            c = mix(c, s.net, (net - 0.8) * 3.5 * (1.0 - d / 40.0) * 0.6);
        }
    }
    // rock and weed on the floor of the shallows, dark green-blue
    if (8.0..34.0).contains(&d) && vnoise(fx / 14.0, fy / 10.0, seed + 62) > 0.78 {
        c = mix(c, s.weed, 0.28);
    }
    // swell bands moving in towards the shore, broken into soft dashes
    let w = (fy * 0.42 + (fx * 0.04 + ph).sin() * 2.4 + swell * 3.0 - ph).sin();
    if w > 0.975 && vnoise(fx / 10.0, fy / 22.0, seed + 33) > 0.55 {
        c = mix(c, s.crest, 0.36);
    } else if w < -0.97 && vnoise(fx / 12.0, fy / 22.0, seed + 34) > 0.6 {
        c = shade(c, 0.9);
    }
    if rnd(x / 2, y / 2, seed + 35) < 0.005 && (ph + rnd(x / 2, y / 2, seed + 39) * std::f32::consts::TAU).sin() > 0.82
    {
        c = s.glint;
    }
    if d < 10.0 {
        c = mix(c, s.sand, (1.0 - d / 10.0) * 0.34);
    }
    let lap = 2.0 + 1.4 * (ph + fy * 0.06 + vnoise(fy / 12.0, fx / 30.0, seed) * 4.0).sin();
    if d < lap {
        let lace = rnd(x / 2, y / 2, seed + 36);
        c = if d < lap - 1.2 || lace < 0.7 { s.foam } else { mix(c, s.foam_soft, 0.7) };
    } else if d < lap + 4.0 && d > lap + 2.4 && vnoise(fx / 6.0 + cs * 0.8, fy / 6.0 + sn * 0.8, seed + 37) > 0.6 {
        c = mix(c, s.foam_soft, 0.5);
    }
    c
}

/// The shore between the water (`d` is negative) and the ground `under` it: a shingle of white and grey limestone
/// pebbles, each a lit knot, a wet dark band at the tide line with a few dry strands of weed, and sea squill and dry
/// grass giving way to the ground in a dithered edge.
pub fn shore(p: &Shore, d: f32, x: i32, y: i32, seed: u32, under: Rgb) -> Rgb {
    let t = ((-d) / 9.0).clamp(0.0, 1.0);
    let wet = (1.0 - (-d / 2.4).clamp(0.0, 1.0)) * 0.22;
    let (cx, cy) = (x.div_euclid(3), y.div_euclid(2));
    let id = rnd(cx, cy, seed + 41);
    let (u, v) = (x.rem_euclid(3), y.rem_euclid(2));
    let mut l = 0.58 + t * 0.12 - wet + (rnd(x, y, seed + 42) - 0.5) * 0.08;
    if id > 0.55 {
        // a pebble: lit at its upper left, shaded at its lower right
        l += (id - 0.55) * 0.4
            + if u == 0 && v == 0 {
                0.12
            } else if u == 2 && v == 1 {
                -0.14
            } else {
                0.0
            };
    }
    let mut c = if id > 0.9 { p.rock[tone(l, x, y, 0.3)] } else { p.sand[tone(l, x, y, 0.35)] };
    if id > 0.97 {
        c = mix(c, p.dark_stone, 0.45);
    }
    if d > -2.4 && d < -0.9 && vnoise(x as f32 / 7.0, y as f32 / 2.0, seed + 43) > 0.62 {
        c = p.weed[(rnd(x, y, seed + 44) * 3.0) as usize % 3];
    }
    if t > 0.5 {
        if rnd(x, y / 2, seed + 46) < (t - 0.5) * 0.3 {
            c = p.turf[tone(0.5 + (rnd(x, y, seed + 47) - 0.5) * 0.4, x, y, 0.3)];
        }
        if ((t - 0.5) / 0.5) * 1.1 > rnd(x / 2, y / 2, seed + 48) + dither(x, y) * 0.3 {
            c = under;
        }
    }
    c
}

/// A timber jetty on stone piles: planks laid across its length with a lit edge on the left and a shaded one on the
/// right, the stone piles standing in the water under it with foam round their feet, the front of the deck at the
/// seaward end, mooring posts, and a soft shadow on the water to the lower right. Faces are drawn only over water.
pub fn jetty(j: &Jetty, cv: &mut Cv, d: (f32, f32, f32, f32), seed: u32, in_water: &dyn Fn(i32, i32) -> bool) {
    let (wood, stone) = (j.wood, j.stone);
    let (x0, y0, x1, y1) = (d.0 as i32, d.1 as i32, d.2 as i32, d.3 as i32);
    let vertical = (y1 - y0) > (x1 - x0);
    let (len, width) = if vertical { (y1 - y0, x1 - x0) } else { (x1 - x0, y1 - y0) };
    // shadow on the water, to the right and below
    for y in y0..y1 + 14 {
        for x in x0 + 2..x1 + 8 {
            let inside = x >= x0 && x < x1 && y >= y0 && y < y1;
            let right = vertical && x >= x1 && x < x1 + 6 && y > y0 + 3;
            let below = y >= y1 && y < y1 + 10 && x > x0 + 4;
            let horiz_below = !vertical && y >= y1 && y < y1 + 7 && x > x0 + 3;
            if !inside && (right || below || horiz_below) && in_water(x, y) && (x + y) & 1 == 0 {
                if let Some(c) = cv.get(x, y) {
                    cv.set(x, y, shade(mix(c, j.shadow, 0.2), 0.7));
                }
            }
        }
    }
    // stone piles under the deck every 22 pixels, seen below its edge
    let mut k = 10;
    while k < len - 4 {
        let (px, py) = if vertical { (x1 - 2, y0 + k) } else { (x0 + k, y1) };
        for j in 0..7 {
            for i in 0..5 {
                let (xx, yy) = (px + i - if vertical { 0 } else { 2 }, py + j);
                if in_water(xx, yy) {
                    let l = 0.48 - j as f32 * 0.04
                        + if i == 0 {
                            0.1
                        } else if i == 4 {
                            -0.14
                        } else {
                            0.0
                        };
                    cv.set(xx, yy, stone[tone(l, xx, yy, 0.3)]);
                }
            }
        }
        let (fx, fy) = (px - if vertical { 0 } else { 2 }, py + 7);
        if in_water(fx, fy) {
            cv.rect(fx, fy, 5, 1, j.foam);
        }
        k += 22;
    }
    // the deck's edge beam along the right (or the front) and at the seaward end
    if vertical {
        for y in y0..y1 + 3 {
            cv.set(x1, y, wood[1]);
            cv.set(x1 + 1, y, wood[0]);
        }
    }
    for x in x0..x1 + if vertical { 2 } else { 0 } {
        for kk in 0..3 {
            cv.set(x, y1 + kk, wood[if kk == 0 { 2 } else { 1 }]);
        }
    }
    // planks across the length, each with its own grain and a dark seam
    for y in y0..y1 {
        for x in x0..x1 {
            let (u, v) = if vertical { (y - y0, x - x0) } else { (x - x0, y - y0) };
            let plank = u / 5;
            let c = if u % 5 == 4 {
                wood[1]
            } else if v == 0 {
                wood[5]
            } else if v == width - 1 {
                wood[2]
            } else {
                let l = 0.54
                    + (rnd(plank, 3, seed + 3) - 0.5) * 0.16
                    + (vnoise(x as f32 * 0.6, y as f32 * 0.2, seed) - 0.5) * 0.08
                    - (v as f32 / width as f32 - 0.5) * 0.1;
                wood[tone(l, x, y, 0.3)]
            };
            cv.set(x, y, c);
        }
    }
    // mooring posts along the edges
    let mut k = 18;
    while k < len - 6 {
        for side in 0..2 {
            let (px, py) = if vertical {
                (if side == 0 { x0 + 2 } else { x1 - 3 }, y0 + k)
            } else {
                (x0 + k, if side == 0 { y0 + 2 } else { y1 - 3 })
            };
            lump(cv, px as f32, py as f32, 2.2, 2.2, &wood, k as u32 + side, 0.05, 0.05, 0.0);
            cv.set(px - 1, py - 1, wood[5]);
        }
        k += 44;
    }
}

/// The stone of a raised rock or terrace: the face, the dressed stone of its stair and the shrubs in its cracks.
pub struct Crag {
    pub face: [Rgb; 6],
    pub stair: [Rgb; 6],
    pub plant: [Rgb; 6],
}

/// The cliff face of a raised rock or terrace whose top edge runs along `y_top` from `x0` to `x1`: a lit stone face
/// `h` pixels tall with strata, vertical joints and tufts of shrub in its cracks, a shaded east end, a scree
/// skirt and a soft contact shadow at its foot, and a lit rim along its top. `polygonal` lays it in the fitted
/// many-sided blocks of a sanctuary terrace wall instead. Where `stair` (x0..x1) crosses it, a broad flight of steps
/// is cut into the face.
pub fn cliff(
    p: &Crag,
    cv: &mut Cv,
    x0: f32,
    x1: f32,
    y_top: f32,
    h: f32,
    polygonal: bool,
    stair: Option<(f32, f32)>,
    seed: u32,
) {
    let rim = |x: f32| y_top + (vnoise(x / 16.0, 2.0, seed + 70) - 0.5) * if polygonal { 0.0 } else { 5.0 };
    let foot = |x: f32| rim(x) + h + (vnoise(x / 11.0, 5.0, seed + 71) - 0.5) * if polygonal { 1.0 } else { 7.0 };
    for xi in x0 as i32..=x1 as i32 + 6 {
        let x = xi as f32;
        let end = x > x1;
        let (r, f) = if end {
            let k = x - x1;
            (rim(x1) - k * 0.5 + k, foot(x1) - k * 0.5)
        } else {
            (rim(x), foot(x))
        };
        let on_stair = stair.is_some_and(|(a, b)| x >= a && x <= b);
        for yi in r.round() as i32..=f.round() as i32 {
            let y = yi as f32;
            let dz = (y - r) / (f - r).max(1.0);
            if on_stair {
                // steps: a lit tread and a shaded riser, the edges of the flight in shade
                let (a, b) = stair.unwrap_or((0.0, 0.0));
                let step = ((y - r) / 5.0).floor();
                let tread = (y - r) - step * 5.0 < 2.0;
                let side = (x - a).min(b - x);
                let mut l = if tread { 0.70 } else { 0.42 } - dz * 0.06;
                if side < 3.0 {
                    l = 0.26 + side * 0.04;
                }
                cv.set(xi, yi, p.stair[tone(l, xi, yi, 0.25)]);
                continue;
            }
            let mut l = if end { 0.24 } else { 0.56 } - dz * 0.14;
            if polygonal {
                // polygonal masonry: fitted blocks, each a little domed, joined by fine dark lines
                let (gx, gy) = (x / 13.0, y / 9.0);
                let (mut d1, mut d2, mut id) = (f32::MAX, f32::MAX, 0u32);
                for j in -1..=1 {
                    for i in -1..=1 {
                        let (cx, cy) = (gx.floor() as i32 + i, gy.floor() as i32 + j);
                        let px = cx as f32 + rnd(cx, cy, seed + 72);
                        let py = cy as f32 + rnd(cx, cy, seed + 73);
                        let dd = ((gx - px) * 13.0).hypot((gy - py) * 9.0);
                        if dd < d1 {
                            d2 = d1;
                            d1 = dd;
                            id = hash(cx, cy, seed + 74);
                        } else if dd < d2 {
                            d2 = dd;
                        }
                    }
                }
                l += ((id % 100) as f32 / 100.0 - 0.5) * 0.12;
                if d2 - d1 < 1.1 {
                    l -= 0.22;
                } else if d2 - d1 < 2.4 {
                    l += 0.05;
                }
            } else {
                // strata and vertical joints, weathered
                let band = ((y - r) / 6.0 + vnoise(x / 30.0, 1.0, seed + 75) * 1.5).fract();
                if band < 0.16 {
                    l -= 0.1;
                }
                if vnoise(x / 4.0, y / 18.0, seed + 76) > 0.8 {
                    l -= 0.16;
                }
                l += (vnoise(x / 9.0, y / 6.0, seed + 77) - 0.5) * 0.12;
            }
            if yi == r.round() as i32 && !end {
                l += 0.22;
            }
            cv.set(xi, yi, p.face[tone(l, xi, yi, 0.3)]);
        }
        // the contact shadow and a little scree at the foot
        for k in 1..6 {
            let yy = f.round() as i32 + k;
            if let Some(c) = cv.get(xi, yy) {
                let s = 1.0 - k as f32 / 6.0;
                cv.set(xi, yy, shade(mix(c, [40, 48, 96], 0.18 * s), 1.0 - 0.26 * s));
            }
        }
        if !polygonal && !on_stair && rnd(xi, 3, seed + 78) < 0.18 {
            let yy = f.round() as i32 + 1 + (rnd(xi, 4, seed) * 3.0) as i32;
            cv.set(xi, yy, p.face[4]);
            cv.set(xi + 1, yy + 1, p.face[1]);
        }
    }
    // shrubs in the cracks
    if !polygonal {
        for i in 0..((x1 - x0) / 46.0) as i32 {
            let x = x0 + 12.0 + rnd(i, 9, seed) * (x1 - x0 - 24.0);
            if stair.is_some_and(|(a, b)| x > a - 8.0 && x < b + 8.0) {
                continue;
            }
            let y = rim(x) + 4.0 + rnd(i, 10, seed) * (h - 10.0);
            lump(cv, x, y, 4.0, 2.8, &p.plant, seed + i as u32, 0.24, 0.0, 0.3);
        }
    }
}
