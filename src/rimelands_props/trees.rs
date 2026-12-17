//! The Rimelands' trees: spruce, Scots pine and birch.

use super::*;

/// A trunk, limb or stem that follows a path, lit as a cylinder, with its width changing along the way. `bark` picks the
/// ramp for each point along the path (0 at the start, 1 at the end) so one stem can change from grey to orange.
pub(super) fn stem(cv: &mut Cv, path: &[(f32, f32)], w0: f32, w1: f32, bark: &dyn Fn(f32) -> [Rgb; 6], seed: u32) {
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
