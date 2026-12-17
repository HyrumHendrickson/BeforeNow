//! The Green Hollows' ground (themes `Forest` and `Downs`): grass, paths, water, decoration, ramparts and piers.

#![allow(clippy::too_many_arguments)]

use crate::canvas::{Cv, Rgb, mix, rnd, shade, vnoise};
use crate::paint::{lump, ramp6, tone};

use crate::canvas::{dither, hash};
use crate::paint::{LIGHT, facing};
use crate::world::{AH, AW, Theme, smooth_path};
use std::sync::OnceLock;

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
    if let Some(l) = crate::look::of(theme) {
        return (l.terrain)(x, y, seed, n);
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
    if let Some(l) = crate::look::of(theme) {
        return (l.path)(t, g, x, y, seed);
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
    if let Some(l) = crate::look::of(theme) {
        return (l.decorate)(seed, cv, ok);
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
            Kind::Bonfire => (30.0, 10.0, [80, 66, 56]),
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
