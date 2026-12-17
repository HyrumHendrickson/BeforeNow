//! The furniture of each style of interior, and the small pieces it is made of.

use super::*;

/// What a style's furniture paints into and adds to: the picture, what blocks the hero, the light sources and the
/// flames, the wall and beam ramps, the theme's cloth colour and the seed.
pub(super) struct Fit {
    pub cv: Cv,
    pub solids: Vec<R>,
    pub fires: Vec<(f32, f32, f32)>,
    pub flames: Vec<(f32, f32, f32)>,
    pub wall: [Rgb; 6],
    pub beam: [Rgb; 6],
    pub cloth: Rgb,
    pub s: u32,
}

/// A wooden cylinder or post, lit from the left.
pub(super) fn post(cv: &mut Cv, x: i32, y0: i32, y1: i32, w: i32, pal: &[Rgb; 6]) {
    for y in y0..y1 {
        for k in 0..w {
            let u = (k as f32 + 0.5) / w as f32 * 2.0 - 1.0;
            put(cv, x + k, y, pal, 0.46 + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.34);
        }
    }
}

#[allow(clippy::too_many_arguments)]
/// A flat box seen from the front and a little above: top face lit, front face in shade.
pub(super) fn block(cv: &mut Cv, x: i32, y: i32, w: i32, d: i32, h: i32, pal: &[Rgb; 6], seed: u32) {
    for yy in 0..d {
        for xx in 0..w {
            let g = vnoise(xx as f32 * 0.7, yy as f32 * 0.08, seed) - 0.5;
            put(cv, x + xx, y + yy, pal, 0.62 + g * 0.2 - xx as f32 / w as f32 * 0.08);
        }
    }
    for yy in 0..h {
        for xx in 0..w {
            let g = vnoise(xx as f32 * 0.7, yy as f32 * 0.2, seed + 3) - 0.5;
            let mut l = 0.38 + g * 0.18;
            if yy == 0 {
                l += 0.14;
            }
            put(cv, x + xx, y + d + yy, pal, l);
        }
    }
    // a soft contact shadow
    for xx in 0..w + 4 {
        cv.set(x - 2 + xx, y + d + h, [30, 22, 22]);
    }
}

/// The picture so far darkened toward the edges, and lightened round a fire.
pub(super) fn light(cv: &mut Cv, fires: &[(f32, f32, f32)]) {
    for y in 0..cv.h {
        for x in 0..cv.w {
            let Some(c) = cv.get(x, y) else { continue };
            let (fx, fy) = (x as f32, y as f32);
            let dx = (fx - 480.0) / 330.0;
            let dy = (fy - 290.0) / 220.0;
            let mut k = (1.0 - (dx * dx + dy * dy * 0.9) * 0.34).clamp(0.45, 1.0);
            let mut warm = 0.0f32;
            for (cx, cy, r) in fires {
                let d = (((fx - cx) / r).powi(2) + ((fy - cy) / (r * 0.6)).powi(2)).sqrt();
                if d < 1.0 {
                    let f = (1.0 - d).powi(2);
                    k += f * 0.38;
                    warm += f;
                }
            }
            let c = mix(c, [255, 176, 84], (warm * 0.3).min(0.35));
            cv.set(x, y, shade(c, k));
        }
    }
}

/// A hearth: a ring of stones round a bed of embers. The flame above it is animated by the game.
pub(super) fn hearth(cv: &mut Cv, cx: f32, cy: f32, rx: f32, ry: f32, seed: u32) {
    cv.ell(cx, cy + 2.0, rx + 4.0, ry + 3.0, [36, 28, 30]);
    let stone = ramp6([140, 138, 144]);
    let n = ((rx + ry) * 0.7) as i32;
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        let (x, y) = (cx + a.cos() * (rx + 2.0), cy + a.sin() * (ry + 1.5));
        cv.ell(x, y, 3.4, 2.6, stone[2 + (i % 3) as usize]);
        cv.set(x as i32 - 1, y as i32 - 1, stone[5]);
    }
    cv.ell(cx, cy, rx, ry, [60, 30, 26]);
    for i in 0..(rx * ry * 0.5) as i32 {
        let a = rnd(i, 1, seed) * std::f32::consts::TAU;
        let r = rnd(i, 2, seed).sqrt();
        let (x, y) = (cx + a.cos() * rx * r, cy + a.sin() * ry * r);
        let hot = 1.0 - r;
        cv.set(x as i32, y as i32, mix([150, 40, 24], [255, 200, 90], hot));
    }
}

#[allow(clippy::too_many_arguments)]
/// A bed: a frame with straw and a folded blanket.
pub(super) fn bed(cv: &mut Cv, x: i32, y: i32, w: i32, d: i32, cloth: Rgb, wood: &[Rgb; 6], seed: u32) {
    block(cv, x, y, w, d, 8, wood, seed);
    let straw = ramp6([206, 176, 104]);
    for yy in 1..d - 1 {
        for xx in 2..w - 2 {
            put(cv, x + xx, y + yy, &straw, 0.6 + (rnd(xx, yy, seed) - 0.5) * 0.2);
        }
    }
    let c = ramp6(cloth);
    for yy in (d / 3)..d - 2 {
        for xx in 3..w - 3 {
            let stripe = if (xx / 4) % 2 == 0 { 0.0 } else { -0.1 };
            put(cv, x + xx, y + yy, &c, 0.55 + stripe - (yy - d / 3) as f32 * 0.004);
        }
    }
    // a pillow
    cv.rect(x + 3, y + 2, 10, d / 3 + 1, [232, 222, 200]);
}

/// A table with a few things on it.
pub(super) fn table(cv: &mut Cv, x: i32, y: i32, w: i32, wood: &[Rgb; 6], seed: u32) {
    block(cv, x, y, w, 18, 6, wood, seed);
    for lx in [x + 3, x + w - 7] {
        post(cv, lx, y + 24, y + 38, 4, wood);
    }
    for i in 0..(w / 22).max(1) {
        let px = x + 8 + i * 22;
        match (i + seed as i32) % 3 {
            0 => {
                cv.ell(px as f32, y as f32 + 8.0, 5.0, 3.0, [110, 76, 52]);
                cv.ell(px as f32, y as f32 + 7.0, 3.6, 2.0, [196, 150, 96]);
            }
            1 => {
                cv.ell(px as f32, y as f32 + 8.0, 4.0, 2.4, [160, 160, 168]);
                cv.set(px, y + 6, [236, 236, 244]);
            }
            _ => {
                cv.rect(px - 1, y + 2, 3, 6, [226, 218, 190]);
                cv.set(px, y + 1, [255, 200, 80]);
            }
        }
    }
}

/// Stack of barrels or a sprite from the world, anchored at its feet.
pub(super) fn sprite(cv: &mut Cv, kind: Kind, v: u32, x: i32, y: i32) {
    let s = props::sprite(kind, v);
    for yy in 0..s.cv.h {
        for xx in 0..s.cv.w {
            if s.cv.opaque(xx, yy) {
                if let Some(c) = s.cv.get(xx, yy) {
                    cv.set(x - s.ox + xx, y - s.oy + yy, c);
                }
            }
        }
    }
}

/// A sprite drawn at twice its size, for things the room is built round (a ship on its trestles).
pub(super) fn sprite_big(cv: &mut Cv, kind: Kind, v: u32, x: i32, y: i32) {
    let s = props::sprite(kind, v);
    for yy in 0..s.cv.h * 2 {
        for xx in 0..s.cv.w * 2 {
            if s.cv.opaque(xx / 2, yy / 2) {
                if let Some(c) = s.cv.get(xx / 2, yy / 2) {
                    cv.set(x - s.ox * 2 + xx, y - s.oy * 2 + yy, c);
                }
            }
        }
    }
}

pub(super) fn hall(f: &mut Fit) {
    let (cloth, s) = (f.cloth, f.s);
    let Fit { cv, solids, fires, flames, beam, .. } = f;
    // a long hearth down the middle, benches and sleeping platforms along the sides, a high seat at the back
    for sx in [BX0 + 10, BX1 - 52] {
        for i in 0..4 {
            bed(cv, sx, FLOOR_TOP + 14 + i * 56, 42, 40, cloth, beam, s + i as u32 * 3);
        }
        solids.push(R::new(sx as f32 - 2.0, FLOOR_TOP as f32 + 10.0, sx as f32 + 44.0, FLOOR_TOP as f32 + 244.0));
    }
    for k in 0..3 {
        hearth(cv, 400.0 + k as f32 * 80.0, 300.0, 30.0, 14.0, s + k as u32);
        flames.push((400.0 + k as f32 * 80.0, 298.0, 1.0));
    }
    fires.push((480.0, 300.0, 170.0));
    solids.push(R::new(358.0, 284.0, 602.0, 318.0));
    // a high seat and a table before it
    block(cv, 450, FLOOR_TOP + 6, 60, 22, 18, beam, s + 9);
    cv.rect(448, FLOOR_TOP - 14, 5, 40, beam[4]);
    cv.rect(508, FLOOR_TOP - 14, 5, 40, beam[3]);
    solids.push(R::new(446.0, FLOOR_TOP as f32 + 4.0, 514.0, FLOOR_TOP as f32 + 48.0));
    // woven hangings on the back wall, in stripes
    for (i, x) in [290, 380, 540, 630].iter().enumerate() {
        let c = ramp6(if i % 2 == 0 { cloth } else { [68, 98, 140] });
        for y in 118..172 {
            for xx in 0..38 {
                put(cv, x + xx, y, &c, 0.5 + if (y / 6) % 2 == 0 { 0.12 } else { -0.08 } + (rnd(xx, y, s) - 0.5) * 0.1);
            }
        }
        cv.rect(*x - 1, 116, 40, 2, beam[4]);
    }
    sprite(cv, Kind::Barrel, 0, 300, FLOOR_TOP + 40);
    sprite(cv, Kind::Barrel, 0, 660, FLOOR_TOP + 40);
    solids.push(R::new(280.0, FLOOR_TOP as f32 + 22.0, 320.0, FLOOR_TOP as f32 + 42.0));
    solids.push(R::new(640.0, FLOOR_TOP as f32 + 22.0, 680.0, FLOOR_TOP as f32 + 42.0));
    table(cv, 270, 360, 90, beam, s);
    table(cv, 600, 360, 90, beam, s + 1);
    solids.push(R::new(268.0, 358.0, 362.0, 392.0));
    solids.push(R::new(598.0, 358.0, 692.0, 392.0));
}

pub(super) fn hut(f: &mut Fit) {
    let (cloth, s) = (f.cloth, f.s);
    let Fit { cv, solids, fires, flames, beam, .. } = f;
    hearth(cv, 480.0, 300.0, 34.0, 16.0, s);
    flames.push((480.0, 298.0, 1.2));
    fires.push((480.0, 300.0, 190.0));
    solids.push(R::new(440.0, 282.0, 520.0, 320.0));
    bed(cv, BX0 + 16, FLOOR_TOP + 14, 70, 42, cloth, beam, s + 2);
    bed(cv, BX1 - 86, FLOOR_TOP + 14, 70, 42, [90, 130, 90], beam, s + 3);
    solids.push(R::new(BX0 as f32 + 14.0, FLOOR_TOP as f32 + 10.0, BX0 as f32 + 88.0, FLOOR_TOP as f32 + 60.0));
    solids.push(R::new(BX1 as f32 - 88.0, FLOOR_TOP as f32 + 10.0, BX1 as f32 - 14.0, FLOOR_TOP as f32 + 60.0));
    table(cv, 560, 340, 80, beam, s);
    solids.push(R::new(558.0, 338.0, 642.0, 370.0));
    // pots and bundles of herbs hung on the wall
    for i in 0..5 {
        let x = 250 + i * 90;
        cv.line(x, 118, x, 138, [150, 130, 100]);
        for k in 0..6 {
            cv.line(x + k - 3, 138, x + k - 3, 150 + (k % 3), [98 + (k as u8 * 12), 150, 84]);
        }
    }
    sprite(cv, Kind::Barrel, 0, 250, 330);
    sprite(cv, Kind::Barrel, 0, 276, 340);
    solids.push(R::new(232.0, 306.0, 292.0, 342.0));
    // a round rug
    for r in [46.0f32, 38.0, 30.0] {
        cv.ell(
            340.0,
            372.0,
            r,
            r * 0.4,
            if r > 40.0 {
                cloth
            } else if r > 34.0 {
                [226, 210, 168]
            } else {
                cloth
            },
        );
    }
}

pub(super) fn workshop(f: &mut Fit) {
    let s = f.s;
    let Fit { cv, solids, fires, flames, beam, .. } = f;
    // a stone forge with a hood and chimney breast at the back, a bellows beside it, an anvil on a stump, the quench
    // trough, tools on the wall and a heap of charcoal
    let st = ramp6([128, 126, 134]);
    for y in (WALL_TOP + 8)..(FLOOR_TOP + 6) {
        let hw = 30.0 + (y - WALL_TOP) as f32 * 0.2;
        for x in (605.0 - hw) as i32..=(605.0 + hw) as i32 {
            let row = (y - WALL_TOP) / 9;
            let mut l = 0.5 - (x as f32 - 605.0) / hw * 0.08 + (rnd((x + row * 7) / 11, row, s) - 0.5) * 0.24;
            if (y - WALL_TOP) % 9 == 0 || (x + row * 7) % 11 == 0 {
                l -= 0.16;
            }
            put(cv, x, y, &st, l);
        }
    }
    block(cv, 548, FLOOR_TOP + 6, 114, 22, 12, &st, s);
    cv.ell(605.0, FLOOR_TOP as f32 + 2.0, 30.0, 20.0, [18, 12, 14]);
    cv.ell(605.0, FLOOR_TOP as f32 + 12.0, 24.0, 9.0, [150, 44, 24]);
    cv.ell(605.0, FLOOR_TOP as f32 + 13.0, 16.0, 6.0, [240, 130, 40]);
    flames.push((605.0, FLOOR_TOP as f32 + 12.0, 1.5));
    fires.push((605.0, FLOOR_TOP as f32 + 24.0, 190.0));
    solids.push(R::new(546.0, FLOOR_TOP as f32 - 4.0, 664.0, FLOOR_TOP as f32 + 38.0));
    // the bellows: a leather bag between two boards, its nozzle in the fire
    cv.poly(
        &[
            (486.0, FLOOR_TOP as f32 - 6.0),
            (536.0, FLOOR_TOP as f32 + 4.0),
            (536.0, FLOOR_TOP as f32 + 28.0),
            (486.0, FLOOR_TOP as f32 + 32.0),
        ],
        [136, 92, 60],
    );
    for k in 0..5 {
        cv.line(488, FLOOR_TOP - 2 + k * 6, 534, FLOOR_TOP + 6 + k * 5, [92, 62, 44]);
    }
    cv.line(486, FLOOR_TOP - 6, 536, FLOOR_TOP + 4, [196, 150, 100]);
    cv.thick(536.0, FLOOR_TOP as f32 + 16.0, 580.0, FLOOR_TOP as f32 + 14.0, 3.0, 2.0, [70, 64, 70]);
    solids.push(R::new(482.0, FLOOR_TOP as f32 - 2.0, 540.0, FLOOR_TOP as f32 + 34.0));
    let iron = ramp6([100, 104, 120]);
    post(cv, 432, 322, 352, 30, beam);
    block(cv, 412, 298, 70, 16, 12, &iron, s);
    cv.poly(&[(482.0, 300.0), (506.0, 306.0), (482.0, 312.0)], iron[3]);
    cv.rect(432, 295, 28, 4, [250, 130, 44]);
    cv.rect(436, 295, 18, 1, [255, 224, 130]);
    solids.push(R::new(408.0, 294.0, 510.0, 354.0));
    block(cv, 250, 330, 90, 22, 14, beam, s + 4);
    cv.rect(254, 334, 82, 12, [58, 98, 124]);
    cv.line(254, 334, 336, 334, [150, 196, 214]);
    solids.push(R::new(246.0, 326.0, 344.0, 368.0));
    for i in 0..7 {
        let x = 300 + i * 52;
        cv.line(x, 120, x, 150 + (i % 3) * 4, [170, 174, 190]);
        cv.rect(x - 3, 118, 7, 4, [92, 92, 104]);
    }
    for i in 0..30 {
        let x = 650.0 + rnd(i, 1, s) * 70.0;
        let y = 330.0 + rnd(i, 2, s) * 40.0;
        cv.ell(x, y, 3.4, 2.4, [34 + (i % 3) as u8 * 6, 30, 36]);
    }
    solids.push(R::new(646.0, 322.0, 726.0, 376.0));
    sprite(cv, Kind::Barrel, 0, 700, FLOOR_TOP + 50);
    solids.push(R::new(680.0, FLOOR_TOP as f32 + 24.0, 720.0, FLOOR_TOP as f32 + 52.0));
}

pub(super) fn boatshed(f: &mut Fit) {
    let Fit { cv, solids, beam, .. } = f;
    // a longship on trestles in the middle of the shed, oars on the wall, rope coils
    for x in [370, 480, 590] {
        post(cv, x - 5, 330, 360, 10, beam);
    }
    sprite_big(cv, Kind::Longboat, 0, 480, 352);
    solids.push(R::new(354.0, 296.0, 606.0, 362.0));
    for i in 0..6 {
        let x = 250 + i * 96;
        cv.thick(x as f32, 118.0, x as f32 + 10.0, 176.0, 2.0, 2.0, [208, 176, 124]);
        cv.thick(x as f32 + 10.0, 176.0, x as f32 + 12.0, 184.0, 5.0, 3.0, [190, 150, 100]);
    }
    for (x, y) in [(250.0f32, 390.0f32), (700.0, 392.0)] {
        for r in 0..4 {
            cv.ell(x, y - r as f32 * 2.0, 18.0 - r as f32 * 3.0, 6.0 - r as f32, [196 - r as u8 * 12, 168, 118]);
        }
        solids.push(R::new(x - 20.0, y - 10.0, x + 20.0, y + 6.0));
    }
}

pub(super) fn mound(f: &mut Fit) {
    let s = f.s;
    let Fit { cv, solids, fires, flames, .. } = f;
    // a stone cist in the middle of the chamber under a pale shroud, grave goods about it, a torch on each wall
    let slab = ramp6([150, 148, 154]);
    block(cv, 410, 292, 140, 40, 22, &slab, s);
    for y in 296..322 {
        for x in 420..540 {
            put(cv, x, y, &ramp6([200, 190, 170]), 0.55 + (rnd(x / 3, y / 3, s) - 0.5) * 0.12);
        }
    }
    solids.push(R::new(406.0, 288.0, 556.0, 358.0));
    sprite(cv, Kind::Amphora, 0, 300, FLOOR_TOP + 46);
    sprite(cv, Kind::Amphora, 0, 660, FLOOR_TOP + 46);
    sprite(cv, Kind::Amphora, 0, 340, 396);
    solids.push(R::new(280.0, FLOOR_TOP as f32 + 22.0, 320.0, FLOOR_TOP as f32 + 48.0));
    solids.push(R::new(640.0, FLOOR_TOP as f32 + 22.0, 680.0, FLOOR_TOP as f32 + 48.0));
    solids.push(R::new(324.0, 376.0, 358.0, 398.0));
    for x in [330, 630] {
        cv.rect(x - 2, 134, 5, 30, [90, 70, 56]);
        cv.ell(x as f32, 134.0, 6.0, 3.0, [64, 54, 56]);
        flames.push((x as f32, 134.0, 0.8));
        fires.push((x as f32, 150.0, 120.0));
    }
}

pub(super) fn atrium(f: &mut Fit) {
    let (cloth, s) = (f.cloth, f.s);
    let Fit { cv, solids, fires, flames, wall, beam, .. } = f;
    // a house round an open atrium: a rain pool in the floor between four columns, couches on three sides, a hearth
    // shrine at the back with its flame, and a loom beside the wall
    let col = *wall;
    let water = ramp6([70, 150, 176]);
    cv.rect(400, 270, 160, 70, col[4]);
    cv.rect(406, 276, 148, 58, col[2]);
    for y in 278..332 {
        for x in 408..552 {
            let l = 0.52 + ((x as f32 * 0.35 + y as f32 * 0.2).sin()) * 0.08;
            put(cv, x, y, &water, l);
        }
    }
    cv.line(408, 278, 551, 278, water[5]);
    solids.push(R::new(398.0, 266.0, 562.0, 344.0));
    for x in [BX0 + 90, BX1 - 90] {
        post(cv, x - 9, FLOOR_TOP - 30, FLOOR_TOP + 128, 18, &col);
        cv.rect(x - 12, FLOOR_TOP + 124, 24, 6, col[4]);
        solids.push(R::new(x as f32 - 12.0, FLOOR_TOP as f32 + 100.0, x as f32 + 12.0, FLOOR_TOP as f32 + 132.0));
    }
    let c = ramp6(cloth);
    for (x, y) in [(300, 290), (300, 330), (600, 290), (600, 330)] {
        block(cv, x, y, 70, 22, 14, beam, s + x as u32);
        cv.rect(x + 4, y - 6, 62, 8, c[3]);
        cv.rect(x + 4, y - 6, 62, 2, c[5]);
        solids.push(R::new(x as f32 - 4.0, y as f32 - 8.0, x as f32 + 74.0, y as f32 + 34.0));
    }
    block(cv, 450, FLOOR_TOP + 4, 60, 22, 12, &col, s);
    cv.rect(472, FLOOR_TOP - 6, 16, 10, [60, 50, 50]);
    cv.ell(480.0, FLOOR_TOP as f32 - 8.0, 8.0, 3.0, [200, 70, 30]);
    flames.push((480.0, FLOOR_TOP as f32 - 8.0, 0.9));
    fires.push((480.0, FLOOR_TOP as f32 - 8.0, 120.0));
    solids.push(R::new(446.0, FLOOR_TOP as f32, 514.0, FLOOR_TOP as f32 + 34.0));
    sprite(cv, Kind::Amphora, 0, 700, FLOOR_TOP + 46);
}

pub(super) fn baths(f: &mut Fit) {
    let (cloth, s) = (f.cloth, f.s);
    let Fit { cv, solids, fires, flames, wall, beam, .. } = f;
    // a long bathing pool sunk in the floor, with steps and a rim, columns along the walls and braziers that warm it
    let col = *wall;
    let water = ramp6([76, 168, 190]);
    cv.rect(300, 262, 360, 96, col[5]);
    cv.rect(306, 268, 348, 84, col[3]);
    for y in 270..350 {
        for x in 308..652 {
            let l = 0.5 + (y - 270) as f32 / 80.0 * 0.06 + ((x as f32 * 0.22 + y as f32 * 0.3).sin()) * 0.08;
            put(cv, x, y, &water, l);
        }
    }
    for k in 0..4 {
        cv.line(308, 270 + k * 3, 652, 270 + k * 3, col[4 - k.min(2) as usize]);
    }
    solids.push(R::new(298.0, 258.0, 662.0, 362.0));
    for x in [BX0 + 40, BX0 + 140, BX1 - 140, BX1 - 40] {
        post(cv, x - 9, FLOOR_TOP - 30, FLOOR_TOP + 128, 18, &col);
        cv.rect(x - 12, FLOOR_TOP + 124, 24, 6, col[4]);
        solids.push(R::new(x as f32 - 12.0, FLOOR_TOP as f32 + 100.0, x as f32 + 12.0, FLOOR_TOP as f32 + 132.0));
    }
    for x in [360, 600] {
        cv.rect(x - 3, 126, 6, 22, [90, 80, 80]);
        cv.ell(x as f32, 124.0, 11.0, 4.0, [64, 54, 56]);
        cv.ell(x as f32, 122.0, 8.0, 3.0, [200, 70, 30]);
        flames.push((x as f32, 122.0, 0.8));
        fires.push((x as f32, 124.0, 110.0));
    }
    let c = ramp6(cloth);
    for x in [BX0 + 20, BX1 - 60] {
        block(cv, x, 344, 40, 18, 12, beam, s + x as u32);
        cv.rect(x + 4, 338, 32, 6, c[3]);
        solids.push(R::new(x as f32 - 4.0, 334.0, x as f32 + 44.0, 366.0));
    }
}

pub(super) fn shop(f: &mut Fit) {
    let (cloth, s) = (f.cloth, f.s);
    let Fit { cv, solids, fires, flames, beam, .. } = f;
    // a counter across the room with a till, shelves of jars and cloth behind it, an oven with its flame and sacks
    let c = ramp6(cloth);
    block(cv, 330, 318, 300, 22, 16, beam, s);
    cv.rect(336, 310, 288, 8, beam[4]);
    cv.rect(336, 310, 288, 2, beam[5]);
    solids.push(R::new(326.0, 304.0, 634.0, 346.0));
    for i in 0..6 {
        let x = 340 + i * 46;
        cv.rect(x, 292, 20, 18, [196, 120, 70]);
        cv.rect(x + 3, 288, 14, 5, [150, 84, 52]);
    }
    for row in 0..2 {
        cv.rect(BX0 + 40, 128 + row * 36, 360, 4, beam[3]);
        cv.rect(BX1 - 400, 128 + row * 36, 360, 4, beam[3]);
        for i in 0..9 {
            let k = (i + row * 3) as usize % 4;
            let col: Rgb = [[196, 120, 70], [150, 150, 120], [176, 60, 48], [220, 190, 120]][k];
            cv.rect(BX0 + 50 + i * 38, 112 + row * 36, 22, 16, col);
            cv.rect(BX1 - 390 + i * 38, 112 + row * 36, 22, 16, col);
        }
    }
    block(cv, 640, FLOOR_TOP + 4, 90, 30, 16, &ramp6([150, 120, 100]), s);
    cv.ell(685.0, FLOOR_TOP as f32 + 14.0, 22.0, 8.0, [24, 16, 16]);
    cv.ell(685.0, FLOOR_TOP as f32 + 14.0, 14.0, 5.0, [240, 130, 40]);
    flames.push((685.0, FLOOR_TOP as f32 + 14.0, 1.1));
    fires.push((685.0, FLOOR_TOP as f32 + 18.0, 150.0));
    solids.push(R::new(636.0, FLOOR_TOP as f32, 734.0, FLOOR_TOP as f32 + 40.0));
    for (x, y) in [(250, 296), (268, 306), (254, 322)] {
        cv.ell(x as f32, y as f32, 12.0, 9.0, c[3]);
        cv.ell(x as f32 - 2.0, y as f32 - 3.0, 8.0, 5.0, c[4]);
    }
    solids.push(R::new(230.0, 284.0, 286.0, 336.0));
    sprite(cv, Kind::Amphora, 0, 700, 340);
}

pub(super) fn cella(f: &mut Fit) {
    let s = f.s;
    let Fit { cv, solids, fires, flames, wall, beam, .. } = f;
    // the cella of a temple or the apse of a hall: a god on a plinth at the back with an altar flame before him,
    // columns down both sides and braziers by the door
    let col = *wall;
    for y in WALL_TOP + 12..FLOOR_TOP {
        for x in 410..550 {
            let hw = 70.0 - ((y - WALL_TOP) as f32 * 0.1);
            if ((x as f32) - 480.0).abs() > hw {
                continue;
            }
            put(cv, x, y, &col, 0.34 + (y - WALL_TOP) as f32 * 0.0006);
        }
    }
    cv.ell(480.0, FLOOR_TOP as f32 - 28.0, 12.0, 14.0, col[4]);
    cv.rect(466, FLOOR_TOP - 20, 28, 40, col[4]);
    cv.rect(466, FLOOR_TOP - 20, 8, 40, col[5]);
    block(cv, 440, FLOOR_TOP + 14, 80, 22, 12, &col, s);
    solids.push(R::new(436.0, FLOOR_TOP as f32 + 10.0, 524.0, FLOOR_TOP as f32 + 44.0));
    block(cv, 458, FLOOR_TOP + 74, 44, 18, 12, beam, s + 3);
    cv.ell(480.0, FLOOR_TOP as f32 + 66.0, 10.0, 4.0, [64, 54, 56]);
    cv.ell(480.0, FLOOR_TOP as f32 + 64.0, 7.0, 3.0, [200, 70, 30]);
    flames.push((480.0, FLOOR_TOP as f32 + 64.0, 1.0));
    fires.push((480.0, FLOOR_TOP as f32 + 64.0, 130.0));
    solids.push(R::new(454.0, FLOOR_TOP as f32 + 60.0, 506.0, FLOOR_TOP as f32 + 94.0));
    for x in [BX0 + 50, BX0 + 150, BX1 - 150, BX1 - 50] {
        post(cv, x - 9, FLOOR_TOP - 30, FLOOR_TOP + 128, 18, &col);
        cv.rect(x - 12, FLOOR_TOP + 124, 24, 6, col[4]);
        solids.push(R::new(x as f32 - 12.0, FLOOR_TOP as f32 + 100.0, x as f32 + 12.0, FLOOR_TOP as f32 + 132.0));
    }
    for x in [380, 580] {
        cv.rect(x - 3, 300, 6, 26, [90, 80, 80]);
        cv.ell(x as f32, 298.0, 12.0, 5.0, [64, 54, 56]);
        cv.ell(x as f32, 296.0, 9.0, 4.0, [200, 70, 30]);
        flames.push((x as f32, 296.0, 0.8));
        fires.push((x as f32, 296.0, 100.0));
        solids.push(R::new(x as f32 - 12.0, 292.0, x as f32 + 12.0, 328.0));
    }
}

pub(super) fn grand(f: &mut Fit) {
    let (cloth, s) = (f.cloth, f.s);
    let Fit { cv, solids, fires, flames, wall, beam, .. } = f;
    // a runner of cloth from the door to a low altar at the back, columns, braziers and banners
    let c = ramp6(cloth);
    for y in (FLOOR_TOP + 40)..(FRONT - 34) {
        for x in 446..514 {
            let edge = (x - 446) < 5 || (x - 446) > 62;
            put(cv, x, y, &c, 0.5 + if edge { 0.14 } else { 0.0 } + if (y / 14) % 2 == 0 { 0.04 } else { 0.0 });
        }
    }
    block(cv, 430, FLOOR_TOP + 6, 100, 26, 16, beam, s);
    solids.push(R::new(426.0, FLOOR_TOP as f32 + 2.0, 534.0, FLOOR_TOP as f32 + 52.0));
    cv.ell(480.0, FLOOR_TOP as f32 + 12.0, 8.0, 4.0, [226, 196, 96]);
    cv.rect(472, FLOOR_TOP + 2, 16, 8, [226, 196, 96]);
    for x in [BX0 + 40, BX0 + 120, BX1 - 120, BX1 - 40].iter() {
        let col = *wall;
        post(cv, *x - 9, FLOOR_TOP - 30, FLOOR_TOP + 128, 18, &col);
        cv.rect(*x - 12, FLOOR_TOP + 124, 24, 6, col[4]);
        solids.push(R::new(*x as f32 - 12.0, FLOOR_TOP as f32 + 100.0, *x as f32 + 12.0, FLOOR_TOP as f32 + 132.0));
    }
    for x in [380, 580] {
        cv.rect(x - 3, 300, 6, 26, [90, 80, 80]);
        cv.ell(x as f32, 298.0, 12.0, 5.0, [64, 54, 56]);
        cv.ell(x as f32, 296.0, 9.0, 4.0, [200, 70, 30]);
        flames.push((x as f32, 296.0, 0.8));
        fires.push((x as f32, 296.0, 100.0));
        solids.push(R::new(x as f32 - 12.0, 292.0, x as f32 + 12.0, 328.0));
    }
    for x in [330, 630] {
        let cc = ramp6(cloth);
        for y in 116..176 {
            for xx in 0..30 {
                put(cv, x + xx, y, &cc, 0.5 + if (y / 8) % 2 == 0 { 0.1 } else { -0.06 });
            }
        }
    }
    sprite(cv, Kind::Amphora, 0, 260, FLOOR_TOP + 46);
    sprite(cv, Kind::Amphora, 0, 700, FLOOR_TOP + 46);
}
