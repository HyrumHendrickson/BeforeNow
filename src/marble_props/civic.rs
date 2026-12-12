use super::*;

/// A column ring helper: the screen position of the point at angle `a` on an ellipse centred on the anchor-relative
/// (`xs`, `ys`) with radii `r` by `r * FLAT`.
fn on_ring(s: &Sc, xs: f32, ys: f32, r: f32, a: f32) -> (f32, f32) {
    (s.ox + xs + a.cos() * r, s.oy + ys + a.sin() * r * FLAT)
}

/// A temple of the forum. `v % 3`: 0 a Corinthian temple on a podium with a pedimented front and a colonnade along the
/// side, 1 a round temple of marble under a conical tiled roof, 2 a small shrine with two columns and an altar. The
/// door of the cella is in the middle of the south face.
pub fn forum_temple(v: u32) -> Sprite {
    let seed = v * 19 + 3;
    let (tr, mar, roof, wd) = (travertine(), marble(), terracotta(), wood());
    match v % 3 {
        0 => {
            let mut s = Sc::new(320, 270, 150, 246);
            s.block((-48.0, 48.0), (0.0, 74.0), (0.0, 16.0), &tr, Skin::Ashlar(18.0, 5.5), seed);
            s.steps((-17.0, 17.0), 5, 3.2, 4.0, 16.0, &tr, seed);
            s.block((-34.0, 34.0), (14.0, 70.0), (16.0, 62.0), &mar, Skin::Ashlar(16.0, 7.0), seed + 1);
            s.door(-8.0, 14.0, 16.0, 22.0, 40.0, &mar, &wd, CLOTH[0]);
            for d in [68.0, 47.0, 26.0] {
                s.column(38.0, d, 16.0, 62.0, 8, &mar, 2, seed + d as u32);
            }
            s.column(38.0, 5.0, 16.0, 62.0, 8, &mar, 2, seed + 4);
            for x in [13.0, -13.0, -38.0] {
                s.column(x, 5.0, 16.0, 62.0, 8, &mar, 2, seed + 7 + x as i32 as u32);
            }
            s.block((-44.0, 44.0), (0.0, 74.0), (62.0, 71.0), &mar, Skin::Polished, seed + 2);
            // a row of dentils under the cornice, and the frieze a shade darker
            for x in (-42..44).step_by(3) {
                let (a, b) = (s.p(x as f32, 0.0, 63.0), s.p(x as f32, 0.0, 65.0));
                s.cv.line(a.0 as i32, a.1 as i32, b.0 as i32, b.1 as i32, mar[2]);
            }
            s.gable_d((-46.0, 46.0), (-1.0, 75.0), 71.0, 26.0, &mar, &roof, seed);
            // acroteria: a palmette on the apex and a block at each corner
            for x in [-44.0, 0.0, 44.0] {
                let rise = if x == 0.0 { 98.0 } else { 74.0 };
                s.block((x - 3.0, x + 3.0), (-1.0, 4.0), (rise - 1.0, rise + 7.0), &tr, Skin::Polished, seed);
            }
            s.finish()
        }
        1 => {
            // a round temple: a stylobate, a cella drum, a ring of columns, a ring architrave and a conical roof
            let mut s = Sc::new(220, 230, 110, 214);
            let (xs, ys) = (0.0, -17.6);
            s.drum_c(xs, ys, 44.0, 17.6, 0.0, 6.0, &tr, Skin::Slabs(14.0, 4.0), seed, (-1.0, 1.0));
            s.disc(0.0, 0.0, 6.0, 43.0, 17.2, |u, w, x, y| {
                mar[tone(0.62 - u * 0.1 - w * 0.06 + (x / 12 + y / 6 % 2) as f32 * 0.0, x, y, 0.2)]
            });
            let n = 14;
            let ang = |k: i32| std::f32::consts::FRAC_PI_2 + (k as f32 + 0.5) * TAU / n as f32;
            let mut cols: Vec<(f32, f32, f32)> = (0..n)
                .map(|k| {
                    let a = ang(k);
                    let (px, py) = on_ring(&s, xs, ys - 6.0, 35.0, a);
                    (a.sin(), px, py)
                })
                .collect();
            cols.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            let (back, front): (Vec<_>, Vec<_>) = cols.into_iter().partition(|c| c.0 < 0.0);
            for (i, (_, px, py)) in back.iter().enumerate() {
                column(&mut s.cv, *px as i32, *py as i32, 48, 7, &mar, 2, seed + i as u32);
            }
            s.drum_c(xs, ys, 25.0, 10.0, 6.0, 54.0, &mar, Skin::Ashlar(14.0, 7.0), seed + 1, (-1.0, 1.0));
            s.door(0.0, 0.0, 6.0 + 17.6 - 10.0 + 0.0, 20.0, 38.0, &mar, &wd, CLOTH[0]);
            for (i, (_, px, py)) in front.iter().enumerate() {
                column(&mut s.cv, *px as i32, *py as i32, 48, 7, &mar, 2, seed + 20 + i as u32);
            }
            s.drum_c(xs, ys, 38.0, 15.2, 54.0, 62.0, &mar, Skin::Polished, seed + 2, (-1.0, 1.0));
            s.dome(0.0, 0.0, 62.0 + 17.6, 40.0, 26.0, 15.0, &roof, 14, seed);
            let (fx, fy) = s.p(0.0, 0.0, 62.0 + 17.6 + 26.0);
            lump(&mut s.cv, fx, fy - 2.0, 3.0, 3.0, &bronze(), seed, 0.03, 0.04, 0.0);
            s.finish()
        }
        _ => {
            let mut s = Sc::new(220, 200, 100, 184);
            s.block((-32.0, 32.0), (0.0, 46.0), (0.0, 12.0), &mar, Skin::Ashlar(16.0, 6.0), seed);
            s.steps((-12.0, 12.0), 4, 3.0, 4.0, 12.0, &mar, seed);
            s.block((-24.0, 24.0), (10.0, 46.0), (12.0, 50.0), &mar, Skin::Ashlar(14.0, 6.0), seed + 1);
            s.door(-4.0, 10.0, 12.0, 22.0, 38.0, &mar, &wd, CLOTH[2]);
            for x in [22.0, -22.0] {
                s.column(x, 4.0, 12.0, 50.0, 8, &mar, 1, seed + x as i32 as u32);
            }
            s.block((-30.0, 30.0), (0.0, 46.0), (50.0, 56.0), &mar, Skin::Polished, seed + 2);
            s.gable_d((-32.0, 32.0), (-1.0, 47.0), 56.0, 18.0, &mar, &roof, seed);
            // an altar before the steps, with a bronze brazier
            s.block((-9.0, 9.0), (-30.0, -18.0), (0.0, 12.0), &tr, Skin::Ashlar(9.0, 4.0), seed + 5);
            s.block((-11.0, 11.0), (-31.0, -17.0), (12.0, 15.0), &tr, Skin::Polished, seed + 5);
            let (bx, by) = s.p(0.0, -24.0, 15.0);
            lump(&mut s.cv, bx, by - 3.0, 5.0, 3.0, &bronze(), seed, 0.05, 0.0, 0.0);
            s.finish()
        }
    }
}

/// A basilica, the hall of law and trade. `v % 3`: 0 a stone hall with an apse at its east end and a gabled porch, 1 a
/// brick hall between two towers, 2 a marble hall whose front is a two-storey arcade. The door is in the middle of
/// the south face.
pub fn basilica(v: u32) -> Sprite {
    let seed = v * 23 + 6;
    let (tr, mar, roof, br, tuf, wd) = (travertine(), marble(), terracotta(), brick(), tufa(), wood());
    let mut s = Sc::new(360, 280, 170, 258);
    match v % 3 {
        0 => {
            s.block((-90.0, 90.0), (-2.0, 66.0), (0.0, 7.0), &tuf, Skin::Ashlar(20.0, 6.0), seed);
            s.block((-90.0, 90.0), (0.0, 64.0), (7.0, 50.0), &tr, Skin::Ashlar(18.0, 7.0), seed + 1);
            // the apse: a half drum standing against the east wall, under a half dome
            s.drum_c(122.0, -23.0, 24.0, 9.6, 0.0, 43.0, &tr, Skin::Ashlar(14.0, 6.0), seed, (0.0, 1.0));
            s.dome_half(90.0, 32.0, 50.0, 24.0, 16.0, 9.6, &roof, 8, seed, true);
            s.block((-66.0, 66.0), (8.0, 56.0), (50.0, 82.0), &tr, Skin::Ashlar(18.0, 7.0), seed + 2);
            s.gable_x((-66.0, 66.0), (8.0, 56.0), 82.0, 26.0, 6.0, 3.0, &roof, &tr, seed);
            s.hip((-92.0, 92.0), (-2.0, 12.0), 50.0, 8.0, 3.0, &roof, seed + 4);
            for x in [-50.0, -26.0, 26.0, 50.0] {
                s.arch_hole(x, 8.0, 56.0, 12.0, 20.0, &tr, [30, 34, 70], true);
            }
            for x in [-64.0, -40.0, 40.0, 64.0] {
                s.arch_hole(x, 0.0, 14.0, 12.0, 24.0, &tr, [30, 34, 70], true);
            }
            // the porch: a gabled doorway on two columns
            s.door(0.0, 0.0, 7.0, 26.0, 44.0, &tr, &wd, CLOTH[0]);
            s.steps((-22.0, 22.0), 2, 3.5, 4.0, 7.0, &tr, seed);
            s.column(-22.0, -12.0, 7.0, 54.0, 8, &mar, 0, seed);
            s.column(22.0, -12.0, 7.0, 54.0, 8, &mar, 0, seed + 1);
            s.block((-28.0, 28.0), (-16.0, 0.0), (54.0, 60.0), &mar, Skin::Polished, seed);
            s.gable_d((-30.0, 30.0), (-17.0, 1.0), 60.0, 14.0, &mar, &roof, seed);
        }
        1 => {
            s.block((-84.0, 84.0), (-2.0, 62.0), (0.0, 7.0), &tuf, Skin::Ashlar(20.0, 6.0), seed);
            s.block((-60.0, 60.0), (4.0, 60.0), (7.0, 66.0), &br, Skin::Brick, seed);
            s.gable_x((-60.0, 60.0), (4.0, 60.0), 66.0, 28.0, 6.0, 3.0, &roof, &br, seed);
            // two towers frame the front, each with a pyramid roof and a pair of windows
            for (i, &tx) in [-74.0f32, 74.0].iter().enumerate() {
                s.block((tx - 16.0, tx + 16.0), (0.0, 34.0), (7.0, 96.0), &br, Skin::Brick, seed + 3 + i as u32);
                s.block((tx - 18.0, tx + 18.0), (-2.0, 36.0), (92.0, 98.0), &tr, Skin::Polished, seed + 3);
                s.hip((tx - 18.0, tx + 18.0), (-2.0, 36.0), 98.0, 28.0, 0.0, &roof, seed + 5 + i as u32);
                s.arch_hole(tx, 0.0, 60.0, 10.0, 22.0, &tr, [30, 34, 70], true);
                s.window(tx, 0.0, 28.0, 8.0, 14.0, &tr, &wd);
            }
            s.block((-60.0, 60.0), (-3.0, 4.0), (7.0, 44.0), &br, Skin::Brick, seed + 1);
            s.front(-58.0, 58.0, 7.0, 44.0, -3.0, &br, Skin::Brick, 0.58, seed + 1);
            for x in [-36.0, -16.0, 16.0, 36.0] {
                s.arch_hole(x, -3.0, 22.0, 12.0, 22.0, &tr, [30, 34, 70], true);
            }
            s.door(0.0, -3.0, 7.0, 26.0, 46.0, &tr, &wd, CLOTH[2]);
            s.steps((-18.0, 18.0), 2, 3.5, 4.0, 7.0, &tr, seed);
        }
        _ => {
            // a two-storey arcade: an order of arches above an order of arches, a flat parapet and a low roof behind
            s.block((-92.0, 92.0), (-6.0, 60.0), (0.0, 7.0), &tr, Skin::Slabs(18.0, 5.0), seed);
            s.block((-84.0, 84.0), (0.0, 56.0), (7.0, 86.0), &mar, Skin::Ashlar(20.0, 8.0), seed);
            s.block((-88.0, 88.0), (-3.0, 56.0), (80.0, 88.0), &tr, Skin::Polished, seed + 2);
            s.block((-88.0, 88.0), (-3.0, 56.0), (40.0, 44.0), &tr, Skin::Polished, seed + 2);
            s.block((-70.0, 70.0), (14.0, 52.0), (88.0, 100.0), &mar, Skin::Ashlar(20.0, 8.0), seed + 1);
            s.gable_x((-70.0, 70.0), (14.0, 52.0), 100.0, 20.0, 5.0, 3.0, &roof, &mar, seed);
            for x in (-70..=70).step_by(28) {
                let x = x as f32;
                s.arch_hole(x, 0.0, 49.0, 16.0, 26.0, &tr, [30, 34, 70], true);
                if x.abs() > 1.0 {
                    s.arch_hole(x, 0.0, 7.0, 16.0, 30.0, &tr, [30, 34, 70], true);
                }
            }
            for x in (-56..=56).step_by(28) {
                let x = x as f32;
                s.column(x, -3.0, 44.0, 80.0, 6, &mar, 1, seed + x as i32 as u32);
                s.column(x, -3.0, 7.0, 40.0, 6, &mar, 0, seed + 9);
            }
            s.door(0.0, 0.0, 7.0, 26.0, 46.0, &tr, &wd, CLOTH[1]);
            s.steps((-20.0, 20.0), 2, 3.5, 4.0, 7.0, &tr, seed);
        }
    }
    s.finish()
}

/// A stoa or colonnade. `v % 3`: 0 a roofed portico of six columns before a wall of doors, 1 a Corinthian colonnade
/// with a balustrade, 2 a ruin of broken columns with a piece of architrave.
pub fn colonnade(v: u32) -> Sprite {
    let seed = v * 31 + 5;
    let (tr, mar, roof, wd) = (travertine(), marble(), terracotta(), wood());
    let mut s = Sc::new(300, 190, 140, 170);
    let xs = [-75.0f32, -45.0, -15.0, 15.0, 45.0, 75.0];
    s.block((-88.0, 88.0), (-4.0, 26.0), (0.0, 4.0), &tr, Skin::Slabs(18.0, 5.0), seed);
    match v % 3 {
        0 | 1 => {
            let pal = if v % 3 == 0 { &tr } else { &mar };
            s.block((-86.0, 86.0), (18.0, 28.0), (4.0, 62.0), &plaster(1), Skin::Plaster, seed);
            for x in [-50.0f32, 0.0, 50.0] {
                s.arch_hole(x, 18.0, 4.0, 16.0, 34.0, pal, [26, 22, 44], true);
            }
            for (k, &x) in xs.iter().enumerate() {
                s.column(x, 2.0, 4.0, 54.0, 8, pal, if v % 3 == 0 { 0 } else { 2 }, seed + k as u32);
            }
            s.block((-86.0, 86.0), (0.0, 28.0), (54.0, 62.0), pal, Skin::Polished, seed + 1);
            if v % 3 == 0 {
                s.slope((-90.0, 90.0), (-90.0, 90.0), (-3.0, 60.0), (24.0, 76.0), &roof, Skin::Tile, 0.60, seed);
                let (a, b) = s.p(90.0, -3.0, 60.0);
                s.cv.rect(a as i32 - 180, b as i32, 180, 2, roof[4]);
                s.east_poly(86.0, &[(0.0, 62.0), (28.0, 62.0), (24.0, 76.0), (0.0, 62.0)], pal, Skin::Plaster, seed);
            } else {
                s.block((-88.0, 88.0), (0.0, 28.0), (62.0, 65.0), pal, Skin::Polished, seed + 2);
                for k in 0..30 {
                    let x = -84.0 + k as f32 * 5.8;
                    s.block((x - 1.0, x + 1.0), (0.0, 2.0), (65.0, 74.0), pal, Skin::Polished, seed);
                }
                s.block((-88.0, 88.0), (0.0, 2.0), (74.0, 76.0), pal, Skin::Polished, seed + 3);
                let _ = wd;
            }
        }
        _ => {
            for (k, &x) in xs.iter().enumerate() {
                let h = [54.0, 30.0, 54.0, 14.0, 44.0, 22.0][k];
                s.column(x, 2.0, 4.0, 4.0 + h, 8, &tr, 0, seed + k as u32);
                if h < 50.0 {
                    let (cx, cy) = s.p(x, 2.0, 4.0 + h);
                    for dx in -5i32..5 {
                        let j = ((dx as f32 * 1.9).sin() * 2.0) as i32 + dx.abs() / 2;
                        for y in cy as i32 - 4..cy as i32 + j {
                            s.cv.clear(cx as i32 + dx, y);
                        }
                    }
                }
            }
            s.block((-80.0, -40.0), (0.0, 12.0), (58.0, 66.0), &tr, Skin::Polished, seed + 4);
            s.block((-36.0, -12.0), (-6.0, 8.0), (4.0, 14.0), &tr, Skin::Ashlar(10.0, 5.0), seed + 5);
            s.block((52.0, 70.0), (-8.0, 6.0), (4.0, 12.0), &tr, Skin::Ashlar(10.0, 5.0), seed + 6);
        }
    }
    s.finish()
}

/// A wayside tomb, entered by a door in its base. `v % 3`: 0 a round mausoleum on a square base with a frieze of
/// garlands and a grassy cone, 1 a white pyramid on a plinth, 2 a small temple-tomb with a gable.
pub fn wayside_tomb(v: u32) -> Sprite {
    let seed = v * 17 + 12;
    let (tr, mar, roof, tuf, wd) = (travertine(), marble(), terracotta(), tufa(), wood());
    let mut s = Sc::new(260, 250, 120, 232);
    match v % 3 {
        0 => {
            s.block((-40.0, 40.0), (0.0, 60.0), (0.0, 44.0), &tr, Skin::Ashlar(18.0, 7.0), seed);
            s.door(0.0, 0.0, 0.0, 22.0, 38.0, &tr, &wd, CLOTH[0]);
            s.block((-42.0, 42.0), (-2.0, 62.0), (44.0, 48.0), &mar, Skin::Polished, seed);
            // the drum stands on the middle of the base: its foot centre is 30 back, which is 30 right and 15 up
            let (cx, cy) = (30.0, -44.0 - 15.0);
            s.drum_c(cx, cy, 31.0, 12.4, 0.0, 34.0, &tr, Skin::Ashlar(16.0, 6.0), seed + 1, (-1.0, 1.0));
            // a frieze of garlands under the cornice, looped between ox-heads
            for k in 0..17 {
                let u = -0.94 + k as f32 * 0.118;
                let c = (1.0 - u * u).max(0.0).sqrt();
                let (gx, gy) = (s.ox + cx + u * 31.0, s.oy + cy + 12.4 * c - 26.0);
                s.cv.rect(gx as i32, gy as i32 + ((k as f32 * 1.3).sin().abs() * 3.0) as i32, 3, 2, tr[5]);
                s.cv.rect(gx as i32, gy as i32 - 1, 1, 2, tr[1]);
            }
            s.drum_c(cx, cy, 33.0, 13.2, 34.0, 39.0, &mar, Skin::Polished, seed + 2, (-1.0, 1.0));
            s.dome(cx, 0.0, 44.0 + 15.0 + 39.0, 31.0, 20.0, 12.0, &ramp6([112, 134, 76]), 0, seed);
        }
        1 => {
            s.block((-46.0, 46.0), (0.0, 60.0), (0.0, 40.0), &tr, Skin::Ashlar(18.0, 7.0), seed);
            s.door(0.0, 0.0, 0.0, 22.0, 36.0, &tr, &wd, CLOTH[1]);
            s.block((-48.0, 48.0), (-2.0, 62.0), (40.0, 44.0), &mar, Skin::Polished, seed);
            // the pyramid: east face in shade, south face lit, each laid in courses
            let (x0, x1, d0, d1, z0, zt) = (-38.0, 38.0, 4.0, 56.0, 44.0, 112.0);
            let apex = s.p(0.0, 30.0, zt);
            let east = [s.p(x1, d0, z0), s.p(x1, d1, z0), apex];
            let south = [s.p(x0, d0, z0), s.p(x1, d0, z0), apex];
            let (ox, oy) = (s.ox, s.oy);
            s.cv.poly_with(&east, |px, py| {
                let z = oy - py as f32 - 0.5;
                mar[tone(0.26 + pat(Skin::Ashlar(18.0, 6.0), px as f32 - ox + z * 0.5, z, seed) * 0.5, px, py, 0.3)]
            });
            s.cv.poly_with(&south, |px, py| {
                let z = oy - py as f32 - 0.5;
                mar[tone(
                    0.62 + pat(Skin::Ashlar(18.0, 6.0), px as f32 - ox, z, seed + 1) * 0.8 - (px as f32 - ox) * 0.002,
                    px,
                    py,
                    0.3,
                )]
            });
            s.edge((x1, d0, z0), (0.0, 30.0, zt), mar[5]);
            s.edge((x0, d0, z0), (0.0, 30.0, zt), mar[4]);
        }
        _ => {
            s.block((-40.0, 40.0), (0.0, 50.0), (0.0, 8.0), &tuf, Skin::Ashlar(16.0, 6.0), seed);
            s.steps((-16.0, 16.0), 3, 2.7, 4.0, 8.0, &tuf, seed);
            s.block((-34.0, 34.0), (6.0, 50.0), (8.0, 58.0), &tr, Skin::Ashlar(16.0, 7.0), seed + 1);
            s.door(0.0, 6.0, 8.0, 22.0, 38.0, &mar, &wd, CLOTH[2]);
            for x in [-33.0, 33.0] {
                s.column(x, 4.0, 8.0, 56.0, 7, &tr, 1, seed + x as i32 as u32);
            }
            s.block((-38.0, 38.0), (0.0, 50.0), (56.0, 62.0), &mar, Skin::Polished, seed + 2);
            s.gable_d((-40.0, 40.0), (-1.0, 51.0), 62.0, 22.0, &mar, &roof, seed);
            // a garland on the door lintel
            let (gx, gy) = s.p(0.0, 6.0, 8.0 + 42.0);
            for k in 0..9 {
                s.cv.rect(
                    gx as i32 - 12 + k * 3,
                    gy as i32 + ((k as f32 * 0.7).sin().abs() * 3.0) as i32,
                    3,
                    2,
                    [76, 128, 70],
                );
            }
        }
    }
    s.finish()
}
