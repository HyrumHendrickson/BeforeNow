//! The painted runestone and its carving: runes, serpent bands, crosses and whorls.

use super::*;

/// One rune: a staff with a branch or two, in the style of the Younger Futhark's long-branch letters.
pub(super) fn rune(cv: &mut Cv, x: i32, y: i32, h: i32, seed: u32, c: Rgb) {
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
pub(super) fn serpent_band(cv: &mut Cv, path: &[(f32, f32)], width: f32, paint: Rgb, glyph: Rgb, seed: u32) {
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
pub(super) fn painted_cross(cv: &mut Cv, cx: f32, cy: f32, s: f32, paint: Rgb) {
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
pub(super) fn incised(cv: &mut Cv, x: i32, y: i32, h: i32, seed: u32, stone: Rgb) {
    rune(cv, x, y + 1, h, seed, shade(stone, 1.25));
    rune(cv, x, y, h, seed, shade(stone, 0.36));
}

/// A filled disc ringed by `rings` rings of paint, as on the Gotland stones.
pub(super) fn whorl(cv: &mut Cv, cx: f32, cy: f32, r: f32, paint: Rgb, ground: Rgb) {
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
