//! The Rimelands' trees, halls, ships and monuments, drawn from scratch for the second pass.
//!
//! Every sprite is based on something that stood in Viking-age Scandinavia: the bow-sided hall and its crossed gable
//! beams, the clinker-built longship, the painted runestone and the Gotland picture stone, the ship buried in its mound,
//! the bloomery forge, the boat shed, the racks of drying cod. See `paint.rs` for the lighting model.

#![allow(clippy::too_many_arguments)]

mod halls;
mod ships;
pub use halls::*;
pub use ships::*;

use crate::canvas::{Cv, Rgb, mix, rnd, shade, vnoise};
use crate::hollows::{blades, clumps};
use crate::paint::{Stone, faceted, facing, lichen6, lump, put, ramp6, specks, tone};
use crate::props::{Sprite, finish};
use crate::world::smooth_path;
use std::f32::consts::{PI, TAU};

/// A trunk, limb or stem that follows a path, lit as a cylinder, with its width changing along the way. `bark` picks the
/// ramp for each point along the path (0 at the start, 1 at the end) so one stem can change from grey to orange.
fn stem(cv: &mut Cv, path: &[(f32, f32)], w0: f32, w1: f32, bark: &dyn Fn(f32) -> [Rgb; 6], seed: u32) {
    let pts = smooth_path(path);
    let n = pts.len().max(2) - 1;
    for (i, seg) in pts.windows(2).enumerate() {
        let t = i as f32 / n as f32;
        let w = w0 + (w1 - w0) * t;
        let (dx, dy) = (seg[1].0 - seg[0].0, seg[1].1 - seg[0].1);
        let len = (dx * dx + dy * dy).sqrt().max(0.001);
        let (nx, ny) = (-dy / len, dx / len);
        let pal = bark(t);
        let steps = (len * 2.0).ceil().max(1.0) as i32;
        for s in 0..steps {
            let k = s as f32 / steps as f32;
            let (cx, cy) = (seg[0].0 + dx * k, seg[0].1 + dy * k);
            let half = w / 2.0;
            let mut u = -half;
            while u <= half {
                let (px, py) = (cx + nx * u, cy + ny * u);
                let uu = u / half;
                let nz = (1.0 - uu * uu).max(0.0).sqrt();
                // the side facing the light is the one whose normal points up and to the left
                let d = facing(uu * 0.9, 0.0, nz);
                let furrow = vnoise(px * 0.9, py * 0.12, seed);
                let mut l = 0.42 + d * 0.38 - (furrow - 0.5) * 0.3;
                if furrow > 0.7 && ((px as i32) + (py as i32) / 4) % 3 == 0 {
                    l += 0.12;
                }
                cv.set(px as i32, py as i32, pal[tone(l, px as i32, py as i32, 0.5)]);
                u += 0.5;
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// trees
// ---------------------------------------------------------------------------------------------------------------

/// A Norway spruce: a dark, layered cone built of drooping boughs that turn up at their tips, with a leader on top, a bare
/// dead skirt of twigs at the foot and a few cones hanging. Every bough is its own chain of lit lumps, so the outline is
/// ragged and the tiers have gaps between them. `v` gives the number of tiers, the breadth, the tint and the lean.
pub fn spruce(v: u32) -> Sprite {
    let (w, h) = (84, 116);
    let mut cv = Cv::new(w, h);
    let tint = [[30, 88, 74], [36, 90, 60], [26, 78, 82]][(v % 3) as usize];
    let pal = ramp6(tint);
    let bark = ramp6([86, 62, 50]);
    let dead = ramp6([100, 78, 62]);
    let tiers = 6 + ((v / 3) % 3) as i32;
    let wide = 17.0 + ((v / 9) % 3) as f32 * 4.5;
    let lean = ((v / 27) % 3) as f32 - 1.0;
    let (cx, base) = (42.0f32, 106.0f32);
    let top = 12.0f32;
    for y in (base as i32 - 16)..base as i32 {
        let t = (y as f32 - (base - 16.0)) / 16.0;
        let hw = 2.2 + t * 1.8;
        for x in (cx - hw) as i32..=(cx + hw) as i32 {
            let u = (x as f32 + 0.5 - cx) / hw;
            let l = 0.38 + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.4 + (rnd(x, y / 2, v) - 0.5) * 0.15;
            cv.set(x, y, bark[tone(l, x, y, 0.5)]);
        }
    }
    for i in 0..4 {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let y = base - 12.0 - i as f32 * 3.4;
        cv.line(
            cx as i32,
            y as i32,
            (cx + side * (4.0 + rnd(i, 1, v) * 3.0)) as i32,
            y as i32 + 3,
            dead[2 + (i % 2) as usize],
        );
    }
    let step = (base - 16.0 - top) / (tiers as f32 + 0.6);
    for t in (0..tiers).rev() {
        let k = (t as f32 + 0.5) / tiers as f32;
        let reach = 3.5 + k.powf(0.9) * wide;
        let y0 = top + t as f32 * step * 0.96 + 3.0;
        let off = lean * (1.0 - k) * 2.0 + (rnd(t, 2, v) - 0.5) * 1.4;
        let nb = 4 + (k * 4.0) as i32;
        // boughs from the back of the tier to the front: the ones at the sides first
        let mut order: Vec<i32> = (0..nb * 2).collect();
        order.sort_by(|a, b| {
            let fa = ((*a as f32 + 0.5) / (nb * 2) as f32 - 0.5).abs();
            let fb = ((*b as f32 + 0.5) / (nb * 2) as f32 - 0.5).abs();
            fb.total_cmp(&fa)
        });
        for b in order {
            let f = (b as f32 + 0.5) / (nb * 2) as f32 * 2.0 - 1.0;
            let jitter = (rnd(b, t + 20, v) - 0.5) * 0.18;
            let len = reach * (0.7 + 0.45 * (1.0 - f.abs() * 0.3)) * (0.86 + rnd(b, t, v) * 0.3);
            let dirx = (f + jitter).clamp(-1.0, 1.0);
            let droop = 4.0 + step * 0.9 + k * 6.0 + f.abs() * 4.0;
            let front = 1.0 - f.abs();
            let start = (cx + off, y0 - 1.0 + front * 1.0);
            let n = 8;
            for s in 0..=n {
                let u = s as f32 / n as f32;
                let px = start.0 + dirx * len * u;
                // the bough sags, then its tip turns up
                let py = start.1 + droop * (u.powf(1.35) * 0.9 - u.powi(4) * 0.55) + front * 2.2 * u;
                let rx = (3.2 - u * 1.7 + k * 0.7).max(1.5);
                let ry = (2.0 - u * 0.7 + k * 0.4).max(1.2);
                let lit = (-0.12 + (-dirx) * 0.16 - u * 0.04).clamp(-0.3, 0.2);
                lump(&mut cv, px, py, rx, ry, &pal, v + (b * 7 + t * 13 + s) as u32, 0.22, lit, 0.2);
            }
        }
        // the dark under-side where a tier shades the one below it
        for x in (cx + off - reach) as i32..=(cx + off + reach) as i32 {
            for y in (y0 + step * 0.9) as i32..(y0 + step * 0.9 + 3.0) as i32 {
                if let Some(c) = cv.get(x, y) {
                    if pal.contains(&c) && rnd(x, y, v + 4) < 0.55 {
                        cv.set(x, y, shade(c, 0.78));
                    }
                }
            }
        }
    }
    // the leader and a handful of cones hanging at the bough tips
    cv.thick(cx + lean * 1.2, top + 4.0, cx + lean * 1.6, top - 6.0, 2.4, 0.8, pal[3]);
    cv.set(cx as i32 + lean as i32, top as i32 - 6, pal[5]);
    for i in 0..5 {
        let t = (rnd(i, 4, v) * (tiers - 3) as f32) as i32 + 3;
        let y = top + t as f32 * step * 0.96 + step * 1.3;
        let hwt = 3.5 + ((t as f32 + 0.5) / tiers as f32).powf(0.9) * wide;
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let x = cx + side * hwt * (0.35 + rnd(i, 5, v) * 0.4);
        cv.rect(x as i32, y as i32, 2, 3, [112, 76, 50]);
        cv.set(x as i32, y as i32, [170, 124, 84]);
    }
    specks(&mut cv, 8, top as i32, 76, base as i32 - 10, &pal, 90, v);
    finish(cv, 42, 106)
}

/// A Scots pine: a tall bare trunk, grey and fissured below and flaking orange above, with the crown carried high in a few
/// flat pads of blue-green needles. `v % 3` gives the straight old pine, the one bent by the wind and the one with a
/// broken top and a dead snag.
pub fn scots_pine(v: u32) -> Sprite {
    let (w, h) = (92, 124);
    let mut cv = Cv::new(w, h);
    let low = ramp6([104, 94, 92]);
    let high = ramp6([200, 108, 56]);
    let pal = ramp6([60, 112, 92]);
    let kind = v % 3;
    let (cx, base) = (46.0f32, 116.0f32);
    let lean = match kind {
        1 => 15.0 + (v / 3 % 3) as f32 * 3.0,
        _ => (rnd(1, 1, v) - 0.5) * 6.0,
    };
    let top_y = match kind {
        2 => 44.0,
        _ => 32.0,
    };
    let path = [
        (cx, base),
        (cx + lean * 0.12, base - 26.0),
        (cx + lean * 0.4, base - 52.0),
        (cx + lean * 0.78, (base + top_y) / 2.0),
        (cx + lean, top_y + 6.0),
    ];
    let bark = |t: f32| -> [Rgb; 6] {
        // grey plates up to about a third of the way, then the thin orange upper bark
        let k = ((t - 0.34) / 0.2).clamp(0.0, 1.0);
        let mut out = [[0u8; 3]; 6];
        for i in 0..6 {
            out[i] = mix(low[i], high[i], k);
        }
        out
    };
    // roots splaying at the foot
    for (dir, len) in [(-1.0f32, 7.0f32), (1.0, 6.0)] {
        cv.thick(cx + dir * 2.0, base - 3.0, cx + dir * len, base + 0.5, 3.4, 1.4, low[if dir < 0.0 { 3 } else { 1 }]);
    }
    stem(&mut cv, &path, 8.0, 4.4, &bark, v);
    // stubs of old branches up the trunk
    for i in 0..6 {
        let y = base - 20.0 - i as f32 * 7.5;
        if y < top_y + 12.0 {
            break;
        }
        let t = (base - y) / (base - top_y);
        let x = cx + lean * t.powf(1.1);
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        cv.thick(x, y, x + side * 5.0, y - 3.0, 1.8, 1.0, low[if side < 0.0 { 3 } else { 1 }]);
    }
    // the crown: pads of needles on limbs that leave the trunk near the top
    let pads: Vec<(f32, f32, f32, f32)> = match kind {
        0 => vec![
            (-20.0, 8.0, 15.0, 6.5),
            (20.0, 4.0, 16.0, 7.0),
            (-8.0, -10.0, 17.0, 7.5),
            (10.0, -6.0, 15.0, 6.5),
            (0.0, 12.0, 18.0, 7.0),
        ],
        1 => vec![
            (8.0, 10.0, 17.0, 7.0),
            (-6.0, 2.0, 15.0, 6.5),
            (22.0, 0.0, 16.0, 7.0),
            (14.0, -10.0, 15.0, 6.5),
            (-18.0, 14.0, 13.0, 5.5),
        ],
        _ => vec![(-18.0, 12.0, 14.0, 6.0), (16.0, 8.0, 15.0, 6.5), (-4.0, 0.0, 14.0, 6.0), (6.0, 18.0, 16.0, 6.5)],
    };
    let crown_x = cx + lean;
    // limbs first
    for (dx, dy, _, _) in pads.iter() {
        let (px, py) = (crown_x + dx, top_y + 10.0 + dy);
        let from = (crown_x + dx * 0.1, top_y + 14.0 + dy.max(0.0) * 0.7);
        cv.thick(from.0, from.1, px, py + 3.0, 2.8, 1.6, high[if *dx < 0.0 { 3 } else { 2 }]);
    }
    for (i, (dx, dy, rx, ry)) in pads.iter().enumerate() {
        let (px, py) = (crown_x + dx, top_y + 10.0 + dy);
        let lift = -0.1 + (*dy / 40.0) * -0.4 - (i % 2) as f32 * 0.04;
        lump(&mut cv, px, py, *rx, *ry, &pal, v + i as u32 * 5, 0.2, lift, 0.14);
        clumps(&mut cv, px, py, *rx, *ry, 7, 3.4, &pal, lift, v + 90 + i as u32 * 11);
    }
    if kind == 2 {
        // the snapped top: a pale splintered stub and a dead snag
        cv.thick(crown_x, top_y + 12.0, crown_x + 1.0, top_y - 3.0, 3.2, 1.6, [214, 196, 168]);
        cv.line(crown_x as i32, top_y as i32 - 3, crown_x as i32 + 2, top_y as i32 - 5, [236, 224, 200]);
        cv.thick(crown_x - 2.0, top_y + 4.0, crown_x - 12.0, top_y - 8.0, 1.6, 0.8, [190, 170, 146]);
    }
    specks(&mut cv, 10, top_y as i32 - 4, 82, top_y as i32 + 38, &pal, 50, v);
    finish(cv, 46, 116)
}

/// A silver birch: a slim white trunk with black lenticels, drooping twigs and a light crown of small leaf clumps whose
/// colour is the season's: green, gold or burnt orange (`v % 3`). `v / 3` chooses a single stem, a pair or a leaning one.
pub fn birch(v: u32) -> Sprite {
    let (w, h) = (80, 108);
    let mut cv = Cv::new(w, h);
    let leaf = [[104, 150, 58], [214, 168, 48], [206, 118, 44]][(v % 3) as usize];
    let leaf2 = mix(leaf, [120, 156, 60], 0.45);
    let pal = ramp6(leaf);
    let pal2 = ramp6(leaf2);
    let white = ramp6([232, 230, 224]);
    let (cx, base) = (40.0f32, 100.0f32);
    let form = (v / 3) % 3;
    let stems: Vec<(f32, f32, f32)> = match form {
        0 => vec![(cx, 3.0, 0.0)],
        1 => vec![(cx - 3.0, 3.0, -6.0), (cx + 3.0, 2.4, 7.0)],
        _ => vec![(cx, 3.2, 10.0)],
    };
    let sway = |t: f32, lean: f32| lean * t * t;
    // the trunks
    for (sx, sw, lean) in &stems {
        let path = [
            (*sx, base),
            (*sx + sway(0.3, *lean), base - 22.0),
            (*sx + sway(0.65, *lean), base - 46.0),
            (*sx + sway(1.0, *lean), base - 66.0),
        ];
        stem(&mut cv, &path, sw * 2.4, sw * 1.2, &|_| white, v);
        // lenticels: short dark dashes, thicker and darker low down
        for i in 0..22 {
            let t = i as f32 / 22.0;
            let (x, y) = (*sx + sway(t * 0.9, *lean) - 1.0 + rnd(i, 1, v) * 1.6, base - 2.0 - t * 62.0);
            let len = if t < 0.3 { 3 } else { 2 };
            for k in 0..len {
                cv.set(x as i32 + k, y as i32, [44, 42, 50]);
            }
        }
        // the dark, rough base
        for y in (base as i32 - 5)..base as i32 {
            for x in (*sx - sw * 1.4) as i32..=(*sx + sw * 1.4) as i32 {
                if cv.opaque(x, y) {
                    cv.set(x, y, [70, 62, 62]);
                }
            }
        }
    }
    // thin boughs reaching out and drooping, each ending in a spray of twigs
    let top = base - 66.0;
    let mut boughs: Vec<(f32, f32)> = Vec::new();
    for i in 0..9 {
        let t = i as f32 / 8.0;
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let (stx, sw, lean) = stems[(i as usize) % stems.len()];
        let y = base - 30.0 - t * 38.0;
        let x = stx + sway((base - y) / 66.0, lean);
        let reach = (6.0 + (1.0 - (t - 0.35).abs()) * 15.0) * (0.8 + rnd(i, 2, v) * 0.5);
        let end = (x + side * reach, y - 3.0 + reach * 0.35);
        cv.thick(x, y, (x + end.0) / 2.0, y - 3.0, sw * 0.8, 1.2, white[if side < 0.0 { 4 } else { 2 }]);
        cv.thick((x + end.0) / 2.0, y - 3.0, end.0, end.1, 1.2, 0.8, white[if side < 0.0 { 3 } else { 1 }]);
        boughs.push(end);
    }
    // the crown: small, loose clumps of leaves, back ones darker
    let mut order: Vec<(f32, f32, f32)> = boughs.iter().map(|b| (b.0, b.1, 0.0)).collect();
    for i in 0..14 {
        let a = rnd(i, 7, v) * TAU;
        let r = rnd(i, 8, v).sqrt();
        order.push((cx + a.cos() * 22.0 * r, top + 22.0 + a.sin() * 22.0 * r, -0.1));
    }
    order.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (i, (x, y, extra)) in order.iter().enumerate() {
        let p = if i % 3 == 0 { &pal2 } else { &pal };
        let r = 6.0 + rnd(i as i32, 9, v) * 3.6;
        let face = ((x - cx) / 24.0 * -0.5 + (y - top - 22.0) / 24.0 * -0.6).clamp(-1.0, 1.0);
        lump(&mut cv, *x, *y, r, r * 0.8, p, v + i as u32 * 7, 0.18, extra + face * 0.1, 0.12);
        clumps(&mut cv, *x, *y, r, r * 0.8, 4, 2.4, p, extra + face * 0.1, v + 40 + i as u32);
    }
    // catkins and falling leaves
    for i in 0..8 {
        let (x, y) = (14.0 + rnd(i, 11, v) * 52.0, top + 26.0 + rnd(i, 12, v) * 36.0);
        if !cv.opaque(x as i32, y as i32) {
            cv.set(x as i32, y as i32, leaf);
            cv.set(x as i32 + 1, y as i32, shade(leaf, 0.82));
        }
    }
    specks(&mut cv, 8, top as i32 - 4, 72, top as i32 + 48, &pal, 40, v);
    finish(cv, 40, 100)
}

// ---------------------------------------------------------------------------------------------------------------
// runestones
// ---------------------------------------------------------------------------------------------------------------

/// One rune: a staff with a branch or two, in the style of the Younger Futhark's long-branch letters.
fn rune(cv: &mut Cv, x: i32, y: i32, h: i32, seed: u32, c: Rgb) {
    cv.line(x, y, x, y + h, c);
    let g = (rnd(x, y, seed) * 7.0) as i32;
    let branch = |cv: &mut Cv, y0: i32, dir: i32, down: bool| {
        cv.line(x, y0, x + dir * 2, y0 + if down { 2 } else { -2 }, c);
    };
    match g {
        0 => branch(cv, y + 1, 1, true),
        1 => {
            branch(cv, y, 1, true);
            branch(cv, y + h / 2, 1, true);
        }
        2 => {
            branch(cv, y + h, -1, false);
            branch(cv, y + h, 1, false);
        }
        3 => branch(cv, y + h / 2, -1, true),
        4 => {
            branch(cv, y + 1, 1, true);
            branch(cv, y + h - 1, 1, false);
        }
        5 => {
            branch(cv, y + h / 2, -1, false);
            branch(cv, y + h / 2, 1, true);
        }
        _ => {
            branch(cv, y, -1, true);
            branch(cv, y, 1, true);
        }
    }
}

/// A ribbon of runes: a painted serpent band running along `path`, the letters cut and left pale inside it, ending in a
/// head with an eye. The band is red with a dark edge, as the old stones were painted.
fn serpent_band(cv: &mut Cv, path: &[(f32, f32)], width: f32, paint: Rgb, glyph: Rgb, seed: u32) {
    let pts = smooth_path(path);
    let edge = shade(paint, 0.46);
    for seg in pts.windows(2) {
        cv.thick(seg[0].0, seg[0].1, seg[1].0, seg[1].1, width + 2.0, width + 2.0, edge);
    }
    for seg in pts.windows(2) {
        cv.thick(seg[0].0, seg[0].1, seg[1].0, seg[1].1, width, width, paint);
    }
    // the lit edge of the ribbon
    for seg in pts.windows(2) {
        cv.thick(seg[0].0 - 0.7, seg[0].1 - 0.7, seg[1].0 - 0.7, seg[1].1 - 0.7, 1.0, 1.0, shade(paint, 1.28));
    }
    // letters along the band, every four pixels of length
    let mut run = 0.0;
    for (i, seg) in pts.windows(2).enumerate() {
        let (dx, dy) = (seg[1].0 - seg[0].0, seg[1].1 - seg[0].1);
        run += (dx * dx + dy * dy).sqrt();
        if run > 3.4 && i + 3 < pts.len() && i > 2 {
            run = 0.0;
            let (x, y) = (seg[0].0.round() as i32, seg[0].1.round() as i32);
            if dx.abs() > dy.abs() {
                cv.line(x, y - 1, x, y + 1, glyph);
                cv.set(x + 1, y - 1, glyph);
            } else {
                cv.line(x - 1, y, x + 1, y, glyph);
                cv.set(x - 1, y + 1, glyph);
            }
        }
    }
    // the head
    let head = pts[0];
    lump(cv, head.0, head.1, width * 0.9, width * 0.7, &ramp6(paint), seed, 0.05, 0.1, 0.0);
    cv.set(head.0 as i32 + 1, head.1 as i32 - 1, [250, 244, 220]);
}

/// A painted cross with flared arms.
fn painted_cross(cv: &mut Cv, cx: f32, cy: f32, s: f32, paint: Rgb) {
    let edge = shade(paint, 0.5);
    for (c, grow) in [(edge, 1.4f32), (paint, 0.0)] {
        cv.thick(cx, cy - s - grow, cx, cy + s + grow, 3.0 + grow, 3.0 + grow, c);
        cv.thick(cx - s - grow, cy - s * 0.2, cx + s + grow, cy - s * 0.2, 3.0 + grow, 3.0 + grow, c);
    }
    for (dx, dy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        cv.set((cx + dx * (s + 1.0)) as i32, (cy - s * 0.2 + dy * 2.0) as i32, paint);
    }
}

/// A rune cut into the stone: a dark groove with a pale lip below it.
fn incised(cv: &mut Cv, x: i32, y: i32, h: i32, seed: u32, stone: Rgb) {
    rune(cv, x, y + 1, h, seed, shade(stone, 1.25));
    rune(cv, x, y, h, seed, shade(stone, 0.36));
}

/// A filled disc ringed by `rings` rings of paint, as on the Gotland stones.
fn whorl(cv: &mut Cv, cx: f32, cy: f32, r: f32, paint: Rgb, ground: Rgb) {
    for y in (cy - r - 1.0) as i32..=(cy + r + 1.0) as i32 {
        for x in (cx - r - 1.0) as i32..=(cx + r + 1.0) as i32 {
            let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
            if d <= r + 0.5 {
                let ring = (d / 2.4) as i32;
                cv.set(x, y, if ring % 2 == 0 { paint } else { ground });
            }
        }
    }
    cv.set(cx as i32, cy as i32, shade(paint, 0.5));
}

/// A runestone. `v % 4`: an Uppland slab ringed by a serpent band round a painted cross; a squat Jelling-like stone with a
/// great serpent; a Gotland picture stone, pale limestone with a sun whorl above a sailing ship; a plain bauta stone
/// with one column of runes and a little cairn. `v / 4` changes the stone and the paint.
pub fn runestone(v: u32) -> Sprite {
    let shape = v % 4;
    let seed = v / 4 + shape * 11;
    let mut cv = Cv::new(52, 84);
    let stone_col = match (shape, seed % 3) {
        (2, _) => [196, 190, 172],
        (_, 0) => [140, 142, 154],
        (_, 1) => [150, 138, 138],
        _ => [128, 138, 146],
    };
    let pal = ramp6(stone_col);
    let moss = ramp6([84, 140, 78]);
    let red: Rgb = if seed % 2 == 0 { [176, 50, 44] } else { [150, 44, 56] };
    let blue: Rgb = [58, 92, 150];
    let glyph: Rgb = [236, 222, 190];
    let j = |i: i32| (rnd(i, 3, v) - 0.5) * 1.6;
    let pts: Vec<(f32, f32)> = match shape {
        0 => vec![
            (14.0, 76.0),
            (15.0, 56.0),
            (16.0, 34.0),
            (18.0, 14.0),
            (23.0, 6.0),
            (30.0, 8.0),
            (34.0, 20.0),
            (35.0, 44.0),
            (37.0, 62.0),
            (38.0, 76.0),
        ],
        1 => vec![
            (6.0, 76.0),
            (7.0, 60.0),
            (10.0, 42.0),
            (18.0, 26.0),
            (28.0, 16.0),
            (38.0, 20.0),
            (44.0, 36.0),
            (46.0, 58.0),
            (47.0, 76.0),
        ],
        2 => vec![
            (8.0, 76.0),
            (9.0, 56.0),
            (10.0, 34.0),
            (14.0, 16.0),
            (22.0, 7.0),
            (31.0, 7.0),
            (39.0, 16.0),
            (43.0, 34.0),
            (44.0, 56.0),
            (45.0, 76.0),
        ],
        _ => vec![
            (19.0, 76.0),
            (20.0, 58.0),
            (21.0, 36.0),
            (23.0, 14.0),
            (26.0, 5.0),
            (30.0, 12.0),
            (31.0, 34.0),
            (32.0, 56.0),
            (34.0, 76.0),
        ],
    };
    let pts: Vec<(f32, f32)> = pts
        .iter()
        .enumerate()
        .map(|(i, p)| (p.0 + j(i as i32), p.1 + if p.1 < 74.0 { j(i as i32 + 9) } else { 0.0 }))
        .collect();
    // packing stones at the foot
    for (x, y, r) in [(15.0f32, 77.0f32, 3.6f32), (40.0, 78.0, 4.2), (27.0, 80.0, 3.0)] {
        lump(&mut cv, x, y, r * 1.4, r, &pal, (x * 3.0) as u32, 0.12, -0.08, 0.2);
    }
    let st = Stone {
        pal: &pal,
        round: 5.5,
        facets: if shape == 2 { 3 } else { 5 },
        strata: if shape == 2 { 0.05 } else { 0.06 },
        grain: 0.12,
        seed: v,
        lift: 0.0,
    };
    let mf = |x: i32, y: i32| -> f32 {
        let low = ((y as f32 - 52.0) / 24.0).clamp(0.0, 1.0);
        low * 0.8 + (vnoise(x as f32 * 0.25, y as f32 * 0.25, v + 4) - 0.6).max(0.0)
    };
    faceted(&mut cv, &pts, &st, Some((&moss, &mf)));
    match shape {
        0 => {
            // an Uppland slab: rows of runes cut above a big painted cross
            for (i, y) in [20, 27, 34, 41].iter().enumerate() {
                incised(&mut cv, 22, *y, 4, v + i as u32, stone_col);
                incised(&mut cv, 30, *y, 4, v + 5 + i as u32, stone_col);
            }
            painted_cross(&mut cv, 26.0, 60.0, 7.0, red);
        }
        1 => {
            // a great beast curled in the middle of the stone, painted dark, with a ring of runes round the top
            let beast =
                [(12.0, 62.0), (18.0, 50.0), (30.0, 46.0), (38.0, 38.0), (34.0, 28.0), (26.0, 30.0), (28.0, 38.0)];
            serpent_band(&mut cv, &beast, 4.4, [34, 40, 66], [220, 210, 180], v + 2);
            for k in 0..9 {
                let t = k as f32 / 8.0;
                let (x, y) = (16.0 + t * 24.0, 34.0 - (t * PI).sin() * 12.0);
                rune(&mut cv, x as i32, y as i32, 3, v + k as u32, red);
            }
            painted_cross(&mut cv, 36.0, 62.0, 4.0, red);
        }
        2 => {
            // a Gotland picture stone: a sun whorl above a longship under a striped sail on the sea
            whorl(&mut cv, 26.0, 20.0, 8.0, red, [236, 226, 200]);
            cv.line(26, 34, 26, 56, [90, 70, 60]);
            cv.thick(16.0, 34.0, 36.0, 34.0, 1.4, 1.4, [90, 70, 60]);
            for y in 35..52 {
                for x in 14..39 {
                    let w = 16 + (y - 35) / 3;
                    if (x - 26_i32).abs() <= w / 2 {
                        cv.set(x, y, if ((y - 35) / 3) % 2 == 0 { red } else { [240, 232, 208] });
                    }
                }
            }
            cv.thick(15.0, 57.0, 37.0, 57.0, 3.2, 3.2, blue);
            cv.thick(12.0, 52.0, 15.0, 57.0, 1.8, 1.8, blue);
            cv.thick(40.0, 52.0, 37.0, 57.0, 1.8, 1.8, blue);
            for k in 0..15 {
                let x = 12 + k * 2;
                cv.set(x, 64 + (k % 2), blue);
                cv.set(x + 1, 64 + ((k + 1) % 2), shade(blue, 1.3));
            }
        }
        _ => {
            // a bauta stone: one column of runes and a cross bar scratched near the top
            for (i, y) in (16..60).step_by(6).enumerate() {
                rune(&mut cv, 26, y, 4, v + i as u32, glyph);
                cv.set(27, y, shade(stone_col, 0.5));
            }
            cv.line(26, 16, 26, 60, shade(stone_col, 0.62));
            cv.line(23, 14, 29, 14, shade(stone_col, 0.62));
            // a small cairn of fieldstones at the foot
            for (x, y, r) in [(40.0f32, 75.0f32, 4.4f32), (45.0, 77.0, 3.4), (42.0, 71.0, 3.0)] {
                lump(&mut cv, x, y, r * 1.2, r, &pal, (x * 5.0) as u32, 0.14, 0.0, 0.2);
            }
        }
    }
    lichen6(&mut cv, v, 16, (8, 8, 44, 70));
    blades(&mut cv, 26.0, 80.5, 18.0, 14, &moss, v);
    finish(cv, 26, 78)
}

// ---------------------------------------------------------------------------------------------------------------
// shared brushwork for the timber buildings
// ---------------------------------------------------------------------------------------------------------------

/// Light across a flat face: brighter to the upper left, so a whole building is lit as one object.
fn flat_light(x: f32, y: f32, w: f32, h: f32) -> f32 {
    0.52 - (x / w - 0.5) * 0.16 - (y / h - 0.5) * 0.1
}

/// Vertical boards between `x0..x1` and `y0..y1`: seams, grain, knots and a rain streak or two.
fn boards(cv: &mut Cv, x0: i32, y0: i32, x1: i32, y1: i32, pal: &[Rgb; 6], bw: i32, seed: u32) {
    for x in x0..x1 {
        let b = (x - x0) / bw;
        let off = ((rnd(b, 1, seed) - 0.5) * 0.14).max(-0.1);
        for y in y0..y1 {
            let seam = (x - x0) % bw == 0;
            let grain = vnoise(x as f32 * 0.9, y as f32 * 0.07, seed + b as u32) - 0.5;
            let mut l = flat_light(x as f32, y as f32, 160.0, 110.0) + off + grain * 0.22;
            if seam {
                l -= 0.22;
            } else if (x - x0) % bw == 1 {
                l += 0.06;
            }
            if rnd(x / 3, y / 5, seed + 9) > 0.985 {
                l -= 0.18;
            }
            put(cv, x, y, pal, l);
        }
    }
}

/// Horizontal logs, round in section, with the ends cut flush and a pale chink between them.
fn logs(cv: &mut Cv, x0: i32, y0: i32, x1: i32, y1: i32, pal: &[Rgb; 6], d: i32, seed: u32) {
    let rows = (y1 - y0) / d;
    for r in 0..rows {
        let ry = y0 + r * d;
        for y in 0..d {
            let u = (y as f32 + 0.5) / d as f32 * 2.0 - 1.0;
            let l = 0.5 + facing(0.0, u * -0.9, (1.0 - u * u).max(0.0).sqrt()) * 0.38;
            for x in x0..x1 {
                let g = vnoise(x as f32 * 0.12, (ry + y) as f32 * 0.8, seed + r as u32) - 0.5;
                put(cv, x, ry + y, pal, l + g * 0.18 + (rnd(r, 3, seed) - 0.5) * 0.12);
            }
        }
        cv.line(x0, ry + d - 1, x1 - 1, ry + d - 1, shade(pal[0], 0.9));
    }
}

/// A turf, shingle or thatch roof drawn row by row inside the trapezoid `(ridge, eave)`. `kind`: 0 turf, 1 shingle,
/// 2 sod and stone, 3 thatch.
fn roof(cv: &mut Cv, kind: u32, rx0: f32, rx1: f32, ex0: f32, ex1: f32, ry: i32, ey: i32, seed: u32) {
    let pals = [ramp6([86, 140, 62]), ramp6([108, 82, 62]), ramp6([102, 132, 70]), ramp6([196, 164, 88])];
    let pal = &pals[kind as usize];
    let flower = [[236, 214, 80], [226, 232, 240], [214, 90, 120]];
    for y in ry..=ey {
        let t = (y - ry) as f32 / (ey - ry) as f32;
        // the eave bows out a little in the middle, as a hall's ridge does
        let bow = (t * PI).sin() * 3.0;
        let xl = rx0 + (ex0 - rx0) * t.powf(0.92) - bow;
        let xr = rx1 + (ex1 - rx1) * t.powf(0.92) + bow;
        for x in xl as i32..=xr as i32 {
            let mut l = 0.55 - (x as f32 - 80.0) / 160.0 * 0.2 - t * 0.12;
            let n = vnoise(x as f32 * 0.2, y as f32 * 0.35, seed) - 0.5;
            match kind {
                0 | 2 => {
                    // strips of turf, each with its own tone, and tufts along the joints
                    let row = (y - ry) / 5;
                    let strip = ((x as f32 + row as f32 * 7.0) / 11.0).floor();
                    l += (rnd(strip as i32, row, seed) - 0.5) * 0.22 + n * 0.2;
                    if (y - ry) % 5 == 0 {
                        l -= 0.14;
                    }
                    if kind == 2 && rnd(x / 4, y / 4, seed + 3) > 0.9 {
                        l = 0.32 + rnd(x, y, seed) * 0.1;
                    }
                }
                1 => {
                    // overlapping shingle rows, each one a little different
                    let row = (y - ry) / 4;
                    let sx = x + (row % 2) * 3;
                    let sh = sx / 6;
                    l += (rnd(sh, row, seed) - 0.5) * 0.22 + n * 0.12;
                    if (y - ry) % 4 == 3 {
                        l -= 0.22;
                    } else if (y - ry) % 4 == 0 {
                        l += 0.08;
                    }
                    if sx % 6 == 0 {
                        l -= 0.14;
                    }
                }
                _ => {
                    // thatch: long vertical streaks, bound with a rope at intervals and ragged at the eave
                    let st = vnoise(x as f32 * 0.8, y as f32 * 0.05, seed) - 0.5;
                    l += st * 0.4;
                    if (y - ry) % 14 == 7 {
                        l -= 0.16;
                    }
                }
            }
            if kind == 3 && y > ey - 4 && rnd(x, y, seed + 5) < (y - (ey - 4)) as f32 * 0.25 {
                continue;
            }
            put(cv, x, y, pal, l);
        }
    }
    // grass, flowers and a few stones along the ridge
    if kind != 1 && kind != 3 {
        for x in (rx0 as i32)..(rx1 as i32) {
            let h = 2 + (rnd(x, 1, seed) * 3.0) as i32;
            for k in 0..h {
                put(cv, x, ry - k, pal, 0.6 + k as f32 * 0.1 - 0.15);
            }
            if rnd(x, 2, seed) > 0.9 {
                cv.set(x, ry - h, flower[(rnd(x, 3, seed) * 3.0) as usize]);
            }
        }
    } else {
        // the ridge piece of the shingled and thatched roof
        cv.line(rx0 as i32, ry - 1, rx1 as i32, ry - 1, pal[4]);
        cv.line(rx0 as i32, ry, rx1 as i32, ry, pal[2]);
    }
}

/// A carved door frame: two posts and a lintel with knotwork picked out in a lighter wood, and the dark opening.
fn carved_door(cv: &mut Cv, x: i32, y: i32, w: i32, h: i32, pal: &[Rgb; 6], seed: u32) {
    cv.rect(x, y, w, h, [22, 16, 18]);
    cv.rect(x + 1, y + 1, w - 2, h - 1, [32, 22, 22]);
    for k in 0..h {
        let c = if (k / 2 + (k % 4 == 0) as i32) % 2 == 0 { pal[5] } else { pal[3] };
        cv.set(x - 2, y + k, shade(c, 0.85));
        cv.set(x - 1, y + k, c);
        cv.set(x + w, y + k, shade(c, 0.7));
        cv.set(x + w + 1, y + k, shade(c, 0.55));
    }
    cv.rect(x - 3, y - 4, w + 6, 4, pal[4]);
    for k in 0..(w + 6) {
        if (k / 2 + (rnd(k, 1, seed) * 2.0) as i32) % 3 == 0 {
            cv.set(x - 3 + k, y - 3, pal[1]);
        }
    }
    cv.line(x - 3, y - 4, x + w + 2, y - 4, pal[5]);
    // the threshold stone
    cv.rect(x - 2, y + h, w + 4, 2, [150, 144, 140]);
    cv.line(x - 2, y + h, x + w + 1, y + h, [196, 188, 178]);
}

// ---------------------------------------------------------------------------------------------------------------
// the hall
// ---------------------------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use crate::props::{self, Kind};
    use crate::world::R;

    /// Every Rimelands sprite stays anchored inside its canvas, paints something in every look and is at least as wide as the
    /// ground it blocks.
    #[test]
    fn rimelands_sprites_cover_their_footprints() {
        let kinds = [
            Kind::Pine,
            Kind::Spruce,
            Kind::Birch,
            Kind::Longhouse,
            Kind::Longboat,
            Kind::Runestone,
            Kind::ShipMound,
            Kind::FeastTable,
            Kind::Smithy,
            Kind::HullOnSlip,
            Kind::Naust,
            Kind::FishRack,
            Kind::Charcoal,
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
    }

    /// The looks of one kind really differ, so a village does not repeat itself.
    #[test]
    fn the_looks_of_a_kind_differ() {
        for k in [Kind::Longhouse, Kind::Runestone, Kind::Spruce, Kind::Birch, Kind::Longboat] {
            let pics: Vec<Vec<u8>> = (0..4).map(|v| props::sprite(k, v).cv.rgba_bytes()).collect();
            for a in 0..4 {
                for b in (a + 1)..4 {
                    assert_ne!(pics[a], pics[b], "{k:?} looks {a} and {b} are the same");
                }
            }
        }
    }
}
