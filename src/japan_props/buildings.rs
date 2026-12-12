use super::*;

/// A shrine hall, enterable. `v % 3`: 0 a great hall of raw cypress on a stone footing with a deep veranda and a
/// bark-shingled hip roof crowned by crossed ridge-ends; 1 a lacquered vermilion hall with white walls and a grey
/// tile roof; 2 a small hall, a hokora, raised on stilts with a short stair. The door is in the middle of the south wall.
pub fn shrine_hall(v: u32) -> Sprite {
    let seed = v * 19 + 5;
    let (cy, lq, wd, st) = (cypress(), lacquer(), wood(), granite());
    let mut s = Sc::new(260, 180, 120, 166);
    let (hw, wall, rp, walls) = match v % 3 {
        0 => (62.0f32, 30.0f32, hinoki(), cy),
        1 => (54.0, 28.0, kawara(), plaster()),
        _ => (30.0, 20.0, hinoki(), cypress()),
    };
    let base = if v % 3 == 2 { 12.0 } else { 6.0 };
    s.block((-hw - 8.0, hw + 8.0), (-10.0, 40.0), (0.0, base), &st, Skin::Slabs(14.0, 6.0), seed);
    s.block((-hw, hw), (0.0, 32.0), (base, base + wall), &walls, Skin::Plaster, seed + 1);
    // the veranda: a rail at the front and posts under the eave
    let n = (hw / 14.0) as i32;
    let xs: Vec<f32> = (-n..=n).map(|i| i as f32 * hw / n as f32).collect();
    let post = if v % 3 == 1 { lq } else { wd };
    posts(&mut s, &xs, -4.0, base, base + wall, &post, seed + 2);
    s.block((-hw - 4.0, hw + 4.0), (-8.0, -2.0), (base, base + 3.0), &wd, Skin::Planks, seed + 3);
    for x in &xs {
        s.block((x - 1.0, x + 1.0), (-8.0, -6.0), (base + 3.0, base + 8.0), &wd, Skin::Polished, seed + 4);
    }
    for pair in xs.windows(2) {
        let x = (pair[0] + pair[1]) * 0.5;
        if x.abs() < 10.0 {
            continue;
        }
        s.front(x - 4.0, x + 4.0, base + 8.0, base + wall - 6.0, 0.0, &wd, Skin::Planks, 0.36, seed + 5);
    }
    s.door(0.0, 0.0, base, 16.0, wall - 8.0, &post, &wd, [236, 190, 70]);
    roof(&mut s, (-hw, hw), (0.0, 32.0), base + wall, 18.0, 14.0, &rp, seed + 6);
    // chigi, the crossed ridge-ends
    for x in [-hw * 0.4, hw * 0.4] {
        let (a, b) = s.p(x, 16.0, base + wall + 18.0);
        s.cv.line(a as i32 - 3, b as i32 - 6, a as i32 + 3, b as i32, [236, 200, 90]);
        s.cv.line(a as i32 + 3, b as i32 - 6, a as i32 - 3, b as i32, [236, 200, 90]);
    }
    s.steps((-10.0, 10.0), 2, 3.0, 4.0, base, &st, seed + 7);
    s.finish()
}

/// A castle keep, enterable. `v % 3`: 0 five storeys of white plaster, each under a grey tile roof with curved gable ends,
/// on a leaning stone base; 1 three storeys with a lower turret wing; 2 a squat two-storey turret on a high stone base.
/// The door is in the stone base, in the middle.
pub fn tenshu(v: u32) -> Sprite {
    let seed = v * 23 + 3;
    let (pl, tl, st, wd) = (plaster(), kawara(), granite(), wood());
    let mut s = Sc::new(300, 340, 140, 326);
    let (n, hw0, bh, th) = match v % 3 {
        0 => (5usize, 60.0f32, 40.0f32, 26.0f32),
        1 => (3, 50.0, 34.0, 28.0),
        _ => (2, 40.0, 40.0, 26.0),
    };
    s.frustum((hw0 + 18.0, hw0 + 4.0), (-6.0, 2.0 * hw0 * 0.7 + 6.0), (0.0, bh), &st, Skin::Ashlar(16.0, 8.0), seed);
    s.door(0.0, -6.0, 0.0, 16.0, 26.0, &st, &wd, [236, 190, 70]);
    if v % 3 == 1 {
        // a lower turret wing to the east
        s.block((hw0 + 4.0, hw0 + 40.0), (4.0, 36.0), (0.0, bh), &st, Skin::Ashlar(16.0, 8.0), seed + 1);
        s.block((hw0 + 6.0, hw0 + 38.0), (6.0, 34.0), (bh, bh + 22.0), &pl, Skin::Plaster, seed + 2);
        roof(&mut s, (hw0 + 6.0, hw0 + 38.0), (6.0, 34.0), bh + 22.0, 12.0, 8.0, &tl, seed + 3);
    }
    let mut z = bh;
    for k in 0..n {
        let hw = hw0 - k as f32 * (hw0 * 0.62 / n as f32);
        let d1 = 2.0 * hw * 0.7;
        s.block((-hw, hw), (0.0, d1), (z, z + th), &pl, Skin::Plaster, seed + 4 + k as u32);
        // a lower band of black timbering and little windows
        s.front(-hw, hw, z, z + 5.0, 0.0, &wd, Skin::Planks, 0.3, seed + 5);
        let m = (hw / 16.0).max(1.0) as i32;
        for i in -m..=m {
            let x = i as f32 * hw / m as f32 * 0.7;
            s.window(x, 0.0, z + 9.0, 7.0, 9.0, &wd, &wd);
        }
        roof(&mut s, (-hw, hw), (0.0, d1), z + th, 10.0, 11.0, &tl, seed + 9 + k as u32);
        // the gold gable ornament
        let (gx, gy) = s.p(0.0, -2.0, z + th + 4.0);
        s.cv.rect(gx as i32 - 3, gy as i32 - 4, 7, 4, [236, 196, 80]);
        z += th + 6.0;
    }
    // the shachi on the top ridge
    let hwt = hw0 - hw0 * 0.62;
    let (a, b) = s.p(-hwt, hwt * 0.7, z - 4.0);
    let (c, d) = s.p(hwt, hwt * 0.7, z - 4.0);
    s.cv.rect(a as i32 - 2, b as i32 - 8, 4, 8, [236, 196, 80]);
    s.cv.rect(c as i32 - 2, d as i32 - 8, 4, 8, [236, 196, 80]);
    s.finish()
}

/// A town house or tea house, enterable. `v % 3`: 0 a tea house on a low platform with a veranda, sliding paper doors and a
/// hip roof of grey tile; 1 a two-storey town house with a wooden lattice at the upper floor and a dark tile roof; 2 a
/// farmhouse under a steep, thick thatch. The door is in the middle of the south wall.
pub fn minka(v: u32) -> Sprite {
    let seed = v * 29 + 4;
    let (pl, wd, cy) = (plaster(), wood(), cypress());
    let mut s = Sc::new(200, 190, 90, 176);
    let shoji = ramp6([250, 244, 224]);
    match v % 3 {
        0 => {
            s.block((-48.0, 48.0), (-8.0, 34.0), (0.0, 5.0), &wd, Skin::Planks, seed);
            s.block((-40.0, 40.0), (0.0, 28.0), (5.0, 33.0), &pl, Skin::Plaster, seed + 1);
            posts(&mut s, &[-38.0, -19.0, 19.0, 38.0], -1.0, 5.0, 33.0, &wd, seed + 2);
            for x in [-28.0f32, 28.0] {
                s.front(x - 7.0, x + 7.0, 9.0, 29.0, 0.0, &shoji, Skin::Plaster, 0.62, seed + 3);
                s.front(x - 0.5, x + 0.5, 9.0, 29.0, 0.0, &wd, Skin::Polished, 0.4, seed + 4);
            }
            s.door(0.0, 0.0, 5.0, 18.0, 24.0, &wd, &shoji, [236, 190, 70]);
            roof(&mut s, (-40.0, 40.0), (0.0, 28.0), 33.0, 16.0, 12.0, &kawara(), seed + 5);
        }
        1 => {
            s.block((-34.0, 34.0), (0.0, 30.0), (0.0, 26.0), &pl, Skin::Plaster, seed);
            s.front(-34.0, 34.0, 0.0, 5.0, 0.0, &wd, Skin::Planks, 0.3, seed + 1);
            s.door(0.0, 0.0, 0.0, 16.0, 22.0, &wd, &wd, [236, 190, 70]);
            roof(&mut s, (-38.0, 38.0), (-2.0, 32.0), 26.0, 5.0, 8.0, &kawara(), seed + 2);
            s.block((-30.0, 30.0), (2.0, 26.0), (30.0, 56.0), &wd, Skin::Planks, seed + 3);
            // the upper lattice
            for x in [-20.0f32, -10.0, 0.0, 10.0, 20.0] {
                s.front(x - 3.0, x + 3.0, 36.0, 52.0, 2.0, &cy, Skin::Planks, 0.5, seed + 4);
            }
            roof(&mut s, (-34.0, 34.0), (0.0, 28.0), 56.0, 16.0, 9.0, &kawara(), seed + 5);
        }
        _ => {
            s.block((-34.0, 34.0), (0.0, 32.0), (0.0, 24.0), &cypress(), Skin::Plaster, seed);
            s.front(-34.0, 34.0, 18.0, 24.0, 0.0, &pl, Skin::Plaster, 0.62, seed + 1);
            s.door(0.0, 0.0, 0.0, 17.0, 20.0, &wd, &wd, [236, 190, 70]);
            s.window(-22.0, 0.0, 10.0, 8.0, 8.0, &wd, &wd);
            s.window(22.0, 0.0, 10.0, 8.0, 8.0, &wd, &wd);
            roof(&mut s, (-34.0, 34.0), (0.0, 32.0), 24.0, 30.0, 5.0, &thatch(), seed + 2);
        }
    }
    s.finish()
}

/// A pagoda, enterable. `v % 3`: 0 five storeys of vermilion with dark roofs of falling width, a finial of nine rings on
/// the top; 1 three storeys of raw cypress; 2 a two-storey tahoto with a round lower roof. A door in the lowest storey.
pub fn five_pagoda(v: u32) -> Sprite {
    let seed = v * 31 + 9;
    let (wd, st) = (wood(), granite());
    let mut s = Sc::new(220, 300, 100, 286);
    let (n, hw0, walls) = match v % 3 {
        0 => (5usize, 30.0f32, lacquer()),
        1 => (3, 32.0, cypress()),
        _ => (2, 32.0, plaster()),
    };
    s.block((-hw0 - 10.0, hw0 + 10.0), (-6.0, 2.0 * hw0 * 0.8 + 6.0), (0.0, 6.0), &st, Skin::Slabs(14.0, 6.0), seed);
    let mut z = 6.0;
    for k in 0..n {
        let hw = hw0 - k as f32 * (hw0 * 0.5 / n as f32);
        let d1 = 2.0 * hw * 0.8;
        let th = if v % 3 == 2 && k == 0 { 20.0 } else { 22.0 };
        s.block((-hw, hw), (0.0, d1), (z, z + th), &walls, Skin::Plaster, seed + 1 + k as u32);
        if k == 0 {
            s.door(0.0, 0.0, z, 12.0, 17.0, &wd, &wd, [236, 190, 70]);
        } else {
            s.front(-5.0, 5.0, z + 5.0, z + th - 4.0, 0.0, &wd, Skin::Planks, 0.3, seed + 3);
        }
        posts(&mut s, &[-hw + 3.0, hw - 3.0], -1.0, z, z + th, &wd, seed + 4);
        roof(&mut s, (-hw, hw), (0.0, d1), z + th, 8.0, 13.0 - k as f32, &kawara(), seed + 5 + k as u32);
        z += th + 7.0;
    }
    // the sorin: a mast of rings above the top roof
    let hwt = hw0 - hw0 * 0.5;
    let (cx, cy) = s.p(0.0, hwt * 0.8, z);
    s.cv.rect(cx as i32, cy as i32 - 30, 1, 30, [236, 196, 80]);
    for k in 0..7 {
        s.cv.rect(cx as i32 - 2 + (k % 2), cy as i32 - 4 - k * 4, 5 - (k % 2) * 2, 2, [236, 196, 80]);
    }
    s.finish()
}

/// A length of castle or temple wall. `v % 3`: 0 a plain white plastered wall on a leaning stone footing with a tile cap
/// and square loopholes; 1 the same with a small tiled corner turret at the east end; 2 the wall with a gable cap and
/// round loopholes. A wall: it has no door.
pub fn castle_wall(v: u32) -> Sprite {
    let seed = v * 13 + 7;
    let (pl, tl, st) = (plaster(), kawara(), granite());
    let mut s = Sc::new(260, 130, 130, 120);
    s.frustum((100.0, 96.0), (0.0, 12.0), (0.0, 24.0), &st, Skin::Ashlar(16.0, 8.0), seed);
    s.block((-96.0, 96.0), (1.0, 11.0), (24.0, 44.0), &pl, Skin::Plaster, seed + 1);
    for i in -4..=4 {
        let x = i as f32 * 20.0;
        let (px, py) = s.p(x, 1.0, 34.0);
        if v % 3 == 2 {
            for dy in -2..=2i32 {
                for dx in -2..=2i32 {
                    if dx * dx + dy * dy <= 5 {
                        s.cv.set(px as i32 + dx, py as i32 + dy, [40, 40, 48]);
                    }
                }
            }
        } else {
            s.cv.rect(px as i32 - 2, py as i32 - 2, 4, 4, [40, 40, 48]);
        }
    }
    roof(&mut s, (-98.0, 98.0), (0.0, 12.0), 44.0, 6.0, 5.0, &tl, seed + 2);
    if v % 3 == 1 {
        s.block((70.0, 100.0), (-4.0, 20.0), (24.0, 56.0), &pl, Skin::Plaster, seed + 3);
        roof(&mut s, (70.0, 100.0), (-4.0, 20.0), 56.0, 14.0, 8.0, &tl, seed + 4);
    }
    s.finish()
}
