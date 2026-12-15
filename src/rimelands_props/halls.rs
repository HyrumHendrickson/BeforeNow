//! The buildings and works of the Rimelands: the longhouse, feast table, smithy, fish rack and charcoal clamp.

use super::*;

/// A long hall, 140 pixels from wall to wall. `v % 4` picks the building: the tarred plank hall of western Norway under
/// turf; the Danish wattle-and-daub hall of the ring fortresses, braced with raking posts under shingle; the Icelandic
/// sod hall on a stone footing; the Swedish log hall under thatch. `v / 4 % 2` adds a bench with pots or a woodpile
/// and drying nets. Every one has the crossed carved beams at the gable and a smoke louvre on the ridge.
pub fn longhouse(v: u32) -> Sprite {
    let m = v % 4;
    let extra = (v / 4) % 2;
    let mut cv = Cv::new(190, 110);
    let (wx0, wx1, wy0, wy1) = (12, 152, 70, 100);
    let wood = ramp6(match m {
        0 => [92, 66, 52],
        1 => [150, 110, 80],
        2 => [118, 100, 84],
        _ => [150, 104, 64],
    });
    let seed = v * 7 + 11;
    // footing: a course of big fieldstones that carries the wall above the mud
    let foot = ramp6([128, 126, 130]);
    match m {
        0 => boards(&mut cv, wx0, wy0, wx1, wy1, &wood, 4, seed),
        1 => {
            // plaster between timber posts, braced with diagonals
            let plaster = ramp6([222, 204, 168]);
            for y in wy0..wy1 {
                for x in wx0..wx1 {
                    let n = vnoise(x as f32 * 0.3, y as f32 * 0.3, seed) - 0.5;
                    put(&mut cv, x, y, &plaster, flat_light(x as f32, y as f32, 160.0, 110.0) + n * 0.22);
                }
            }
            let mut x = wx0;
            while x <= wx1 {
                cv.thick(x as f32, wy0 as f32, x as f32, wy1 as f32, 3.0, 3.0, wood[2]);
                cv.line(x - 1, wy0, x - 1, wy1, wood[4]);
                if x + 20 <= wx1 {
                    let dir = if (x / 20) % 2 == 0 { 1.0 } else { -1.0 };
                    let (a, b) = if dir > 0.0 { (x, wy1) } else { (x + 20, wy1) };
                    cv.thick(
                        a as f32 + 0.5,
                        b as f32 - 2.0,
                        (a + 20 - (a - x) * 2) as f32 + 0.5,
                        wy0 as f32 + 2.0,
                        2.0,
                        2.0,
                        wood[1],
                    );
                }
                x += 20;
            }
            cv.rect(wx0, wy0, wx1 - wx0, 3, wood[1]);
            cv.rect(wx0, wy1 - 3, wx1 - wx0, 3, wood[1]);
        }
        2 => {
            // a stone footing high up, the sod wall over it with a ragged top
            for y in wy0..wy1 {
                for x in wx0..wx1 {
                    let row = (y - wy0) / 7;
                    let st = (x + row * 9) / 13;
                    let mut l = 0.5
                        + (rnd(st, row, seed) - 0.5) * 0.3
                        + (vnoise(x as f32 * 0.3, y as f32 * 0.3, seed) - 0.5) * 0.2;
                    if (y - wy0) % 7 == 0 || (x + row * 9) % 13 == 0 {
                        l -= 0.22;
                    }
                    l += flat_light(x as f32, y as f32, 160.0, 110.0) - 0.5;
                    put(&mut cv, x, y, if y > wy0 + 8 { &foot } else { &wood }, l);
                }
            }
        }
        _ => logs(&mut cv, wx0, wy0, wx1, wy1, &wood, 5, seed),
    }
    // the stone footing under every kind but the stone-built one
    if m != 2 {
        for x in (wx0 - 1)..(wx1 + 1) {
            for y in (wy1 - 4)..(wy1 + 1) {
                let st = (x + (y - wy1)) / 9;
                let mut l = 0.48 + (rnd(st, 4, seed) - 0.5) * 0.28;
                if (x + 4) % 9 == 0 || y == wy1 - 4 {
                    l -= 0.2;
                }
                put(&mut cv, x, y, &foot, l);
            }
        }
    }
    // raking posts of the Danish hall, outside the wall and leaning in to the eave
    if m == 1 {
        let mut x = wx0 - 2;
        while x <= wx1 + 2 {
            cv.thick(x as f32 - 3.0, wy1 as f32, x as f32, wy0 as f32 - 3.0, 3.0, 3.0, wood[3]);
            cv.line(x - 4, wy1, x - 1, wy0 - 3, wood[5]);
            x += 20;
        }
    }
    // the roof
    let ey = wy0 + 4;
    roof(&mut cv, m, 22.0, 142.0, 3.0, 161.0, 24, ey, seed);
    // the eave is a dark line with a shadow cast across the wall under it
    cv.line(4, ey + 1, 160, ey + 1, [36, 26, 30]);
    for y in (ey + 2)..(ey + 9) {
        for x in wx0..wx1 {
            if let Some(c) = cv.get(x, y) {
                let k = 0.62 + (y - ey - 2) as f32 * 0.055;
                cv.set(x, y, shade(c, k.min(1.0)));
            }
        }
    }
    // the end of the hall, seen at an angle: the gable and the wall under it recede up and to the right, in shade, which
    // is what makes the hall a solid building rather than a front elevation
    let depth = 22i32;
    let endpal = match m {
        1 => ramp6([190, 172, 142]),
        2 => foot,
        _ => wood,
    };
    for px in 0..depth {
        for y in (wy0 - px / 2 + 1)..(wy1 - px / 2 + 1) {
            let x = wx1 + px;
            let mut l = 0.27 + (vnoise(x as f32 * 0.9, y as f32 * 0.07, seed + 40) - 0.5) * 0.14;
            if m == 3 {
                if (y + px / 2 - wy0) % 5 == 4 {
                    l -= 0.1;
                }
            } else if m == 2 {
                if (y + px / 2 - wy0) % 7 == 0 || (x + (y - wy0) / 7 * 9) % 13 == 0 {
                    l -= 0.1;
                }
            } else if px % 4 == 0 {
                l -= 0.08;
            }
            put(&mut cv, x, y, &endpal, l);
        }
    }
    // the gable above it: boards under the eave, lit a little where the roof's edge catches the sky
    let top = (142.0f32, 24.0f32);
    let tri = [top, (161.0, ey as f32), (161.0 + depth as f32, ey as f32 - depth as f32 / 2.0)];
    cv.poly(&tri, [250, 0, 250]);
    for y in 20..(ey + 2) {
        for x in 141..(165 + depth) {
            if cv.get(x, y) == Some([250, 0, 250]) {
                let mut l = 0.3 + (vnoise(x as f32 * 0.9, y as f32 * 0.07, seed + 41) - 0.5) * 0.14;
                if x % 4 == 0 {
                    l -= 0.1;
                }
                put(&mut cv, x, y, &wood, l);
            }
        }
    }
    // the rafter ends along the eave, and the roof's thickness: a ragged lip of turf or a course of boards
    for x in (6..160).step_by(4) {
        cv.line(x, ey + 2, x, ey + 3, wood[1]);
    }
    cv.line(150, ey, 150 + depth, ey - depth / 2, [30, 22, 26]);
    // a corner post at the front of the end wall
    cv.line(wx1 - 1, wy0 + 3, wx1 - 1, wy1, wood[4]);
    cv.line(wx1, wy0 + 3, wx1, wy1, wood[2]);
    // gable beams: two crossed timbers rising over each end of the ridge, each ending in a carved head
    for (bx, dir) in [(24.0f32, -1.0f32), (140.0, 1.0)] {
        cv.thick(bx - 1.0 * dir, 25.0, bx + 8.0 * dir, 6.0, 2.6, 2.0, wood[3]);
        cv.thick(bx + 5.0 * dir, 25.0, bx - 4.0 * dir, 6.0, 2.6, 2.0, wood[2]);
        for hx in [bx + 8.0 * dir, bx - 4.0 * dir] {
            cv.ell(hx, 6.0, 2.2, 1.8, wood[4]);
            cv.set(hx as i32, 5, [244, 234, 200]);
        }
    }
    // the smoke louvre: a small gabled box on the ridge, its slats dark
    let lx = 70 + (v % 3) as i32 * 8;
    cv.rect(lx, 14, 18, 11, wood[2]);
    cv.rect(lx + 3, 17, 12, 6, [24, 18, 20]);
    for k in 0..4 {
        cv.line(lx + 3, 17 + k * 2, lx + 14, 17 + k * 2, wood[1]);
    }
    cv.poly(&[(lx as f32 - 2.0, 15.0), (lx as f32 + 9.0, 7.0), (lx as f32 + 20.0, 15.0)], wood[3]);
    cv.line(lx - 2, 15, lx + 9, 7, wood[5]);
    cv.line(lx + 9, 7, lx + 20, 15, wood[1]);
    // the door, and a stone step to it
    let dx = 56 + (rnd(1, 2, v) * 36.0) as i32;
    carved_door(&mut cv, dx, wy0 + 3, 15, 27, &wood, seed);
    if m == 3 {
        cv.rect(dx - 4, wy1 + 1, 24, 2, [150, 140, 130]);
    }
    // small window shutters, one of them ajar
    for wxp in [wx0 + 22, wx1 - 34] {
        cv.rect(wxp, wy0 + 8, 8, 7, [26, 18, 20]);
        cv.rect(wxp - 1, wy0 + 7, 10, 1, wood[4]);
    }
    if extra == 0 {
        // a bench under the eave, a stack of pots, and a plough leaning on the wall
        cv.rect(wx0 + 8, wy1 - 9, 30, 2, wood[4]);
        cv.line(wx0 + 8, wy1 - 9, wx0 + 37, wy1 - 9, wood[5]);
        for lx in [wx0 + 10, wx0 + 34] {
            cv.rect(lx, wy1 - 7, 2, 7, wood[2]);
        }
        for (k, px) in [wx0 + 14, wx0 + 22, wx0 + 29].iter().enumerate() {
            cv.ell(*px as f32, (wy1 - 13) as f32, 3.4, 3.0, [150 + k as u8 * 8, 104, 76]);
            cv.ell(*px as f32 - 1.0, (wy1 - 14) as f32, 1.6, 1.4, [196, 150, 114]);
        }
        cv.line(wx1 - 20, wy0 + 6, wx1 - 12, wy1 - 1, [120, 90, 66]);
        cv.line(wx1 - 12, wy1 - 1, wx1 - 4, wy1 - 3, [96, 96, 108]);
    } else {
        // firewood stacked against the wall, and cod hung to dry
        for r in 0..4 {
            for c in 0..(10 - r) {
                let x = wx1 - 22 + c * 2 + r;
                let y = wy1 - 2 - r * 4;
                cv.ell(x as f32 + 0.5, y as f32, 3.2, 2.2, [156, 108, 66]);
                cv.ell(x as f32 - 0.5, y as f32 - 0.5, 2.2, 1.5, [210, 168, 112]);
            }
        }
        for k in 0..5 {
            let x = wx0 + 6 + k * 4;
            cv.line(x, wy0 + 6, x, wy0 + 15, [220, 206, 178]);
            cv.set(x, wy0 + 16, [180, 160, 130]);
        }
    }
    finish(cv, 82, 100)
}

/// A feast table: a long trestle board under a linen cloth, benches in front and behind, with loaves, horns of mead, a roast
/// and candles. `v % 3` varies the spread.
pub fn feast_table(v: u32) -> Sprite {
    let mut cv = Cv::new(112, 60);
    let wood = ramp6([128, 90, 60]);
    let cloth = ramp6([232, 226, 210]);
    let (x0, x1) = (6, 106);
    // far bench, table, near bench
    boards(&mut cv, x0, 8, x1, 12, &wood, 6, v);
    // table top, seen from above a little
    for y in 14..30 {
        for x in x0..x1 {
            let n = vnoise(x as f32 * 0.6, y as f32 * 0.1, v) - 0.5;
            put(&mut cv, x, y, &cloth, 0.62 + n * 0.12 - (y as f32 - 14.0) * 0.004 - (x as f32 / 112.0 - 0.5) * 0.1);
        }
    }
    for x in (x0 + 3)..(x1 - 3) {
        cv.set(x, 14, wood[5]);
    }
    // the cloth hangs in a scalloped skirt
    for x in x0..x1 {
        let sag = 4 + ((x as f32 * 0.5).sin().abs() * 2.5) as i32;
        for y in 30..30 + sag {
            put(&mut cv, x, y, &cloth, 0.46 - (y - 30) as f32 * 0.04 + (rnd(x / 3, 1, v) - 0.5) * 0.06);
        }
    }
    // legs of the trestle
    for lx in [x0 + 8, x1 - 11] {
        cv.rect(lx, 34, 4, 14, wood[2]);
        cv.line(lx, 34, lx, 47, wood[4]);
    }
    boards(&mut cv, x0 - 2, 42, x1 + 2, 47, &wood, 6, v + 4);
    // the dishes
    let treat = v % 3;
    for k in 0..7 {
        let x = 14 + k * 13 + ((rnd(k, 1, v) * 4.0) as i32);
        let y = 20 + (rnd(k, 2, v) * 4.0) as i32;
        match (k as u32 + treat) % 4 {
            0 => {
                // a round loaf
                cv.ell(x as f32, y as f32, 4.4, 2.6, [190, 140, 72]);
                cv.ell(x as f32 - 1.0, y as f32 - 1.0, 2.6, 1.4, [226, 176, 100]);
            }
            1 => {
                // a horn of mead, tipped with silver
                cv.thick(x as f32 - 3.0, y as f32 - 4.0, x as f32 + 2.0, y as f32 + 1.0, 3.6, 2.0, [220, 200, 150]);
                cv.set(x - 3, y - 4, [198, 204, 214]);
                cv.set(x - 2, y - 4, [226, 150, 50]);
            }
            2 => {
                // a wooden bowl of meat
                cv.ell(x as f32, y as f32, 5.0, 2.6, [110, 76, 52]);
                cv.ell(x as f32, y as f32 - 0.6, 3.8, 1.8, [168, 78, 56]);
                cv.set(x - 1, y - 1, [214, 120, 80]);
            }
            _ => {
                // a candle in an iron stick
                cv.line(x, y - 6, x, y + 1, [226, 218, 190]);
                cv.set(x, y - 7, [255, 214, 90]);
                cv.set(x, y - 8, [255, 160, 50]);
            }
        }
    }
    // the roast on a platter in the middle
    cv.ell(56.0, 22.0, 8.0, 3.2, [166, 160, 168]);
    cv.ell(56.0, 20.0, 6.4, 3.0, [158, 86, 52]);
    cv.ell(54.0, 19.0, 3.4, 1.4, [212, 130, 74]);
    // benches
    for (y, hh) in [(0, 6), (50, 8)] {
        cv.rect(x0 - 2, y + 2, x1 - x0 + 4, hh - 2, wood[3]);
        cv.line(x0 - 2, y + 2, x1 + 1, y + 2, wood[5]);
        cv.line(x0 - 2, y + hh - 1, x1 + 1, y + hh - 1, wood[1]);
    }
    for lx in [x0 + 4, x1 - 8] {
        cv.rect(lx, 56, 3, 4, wood[2]);
    }
    finish(cv, 56, 56)
}

/// A forge house with a lean-to for the anvil: a timber building on a stone footing under turf or shingle, great doors
/// folded back on the glowing furnace, a stone chimney through the roof, the end wall shown at an angle. The fire is at
/// (ox + 28, oy - 12) and the chimney top at (ox + 28, oy - 108) for the ambient effects.
pub fn smithy(v: u32) -> Sprite {
    let mut cv = Cv::new(156, 124);
    let wood = ramp6(if v % 2 == 0 { [88, 62, 50] } else { [118, 88, 64] });
    let stone = ramp6([132, 130, 136]);
    let seed = v * 3 + 7;
    // the forge house: a timber wall on a stone footing, with a lean-to shelter for the anvil on its left
    let (wx0, wx1, wy0, wy1) = (60, 132, 52, 108);
    boards(&mut cv, wx0, wy0, wx1, wy1, &wood, 4, seed);
    for x in (wx0 - 1)..(wx1 + 1) {
        for y in (wy1 - 4)..(wy1 + 1) {
            let mut l = 0.48 + (rnd((x + (y - wy1)) / 9, 4, seed) - 0.5) * 0.28;
            if (x + 4) % 9 == 0 || y == wy1 - 4 {
                l -= 0.2;
            }
            put(&mut cv, x, y, &stone, l);
        }
    }
    // the shelter: black earth floor, the back wall in shade, two posts and a sloping roof
    for y in 70..112 {
        for x in 20..wx0 {
            let n = vnoise(x as f32 * 0.8, y as f32 * 0.07, seed) - 0.5;
            put(&mut cv, x, y, &wood, 0.17 + n * 0.14 + if (x - 20) % 5 == 0 { -0.06 } else { 0.0 });
        }
    }
    for y in 104..114 {
        for x in 14..wx0 {
            put(&mut cv, x, y, &ramp6([58, 46, 50]), 0.4 + (vnoise(x as f32 * 0.3, y as f32 * 0.3, seed) - 0.5) * 0.4);
        }
    }
    // the great doors of the forge, folded back, and the fire seen through them
    let fx = 106.0f32;
    cv.rect(94, 66, 24, 42, [20, 14, 16]);
    cv.rect(95, 67, 22, 41, [30, 20, 20]);
    cv.ell(fx, 98.0, 9.0, 8.0, [120, 34, 20]);
    cv.ell(fx, 99.0, 7.0, 6.0, [214, 78, 26]);
    cv.ell(fx, 100.0, 5.0, 4.2, [250, 150, 44]);
    cv.ell(fx, 101.0, 2.8, 2.4, [255, 230, 140]);
    for k in 0..8 {
        let (x, y) = (fx as i32 - 12 + k * 3, 105 + (k % 2));
        cv.set(x, y, [220, 96, 36]);
    }
    for (x0, dir) in [(94, -1.0f32), (118, 1.0)] {
        cv.poly(
            &[(x0 as f32, 66.0), (x0 as f32 + 10.0 * dir, 69.0), (x0 as f32 + 10.0 * dir, 108.0), (x0 as f32, 108.0)],
            [66, 46, 36],
        );
        cv.line(x0 + (10.0 * dir) as i32, 69, x0 + (10.0 * dir) as i32, 107, wood[4]);
        for y in [72, 100] {
            cv.line(x0, y, x0 + (10.0 * dir) as i32, y + 2, [50, 50, 58]);
        }
    }
    cv.rect(91, 64, 30, 3, wood[5]);
    cv.rect(91, 106, 30, 3, stone[4]);
    // the roof of the forge house
    let ey = wy0 + 4;
    roof(&mut cv, v % 2 * 2, 70.0, 120.0, 54.0, 138.0, 24, ey, seed);
    cv.line(54, ey + 1, 138, ey + 1, [36, 26, 30]);
    for y in (ey + 2)..(ey + 9) {
        for x in wx0..wx1 {
            if let Some(c) = cv.get(x, y) {
                cv.set(x, y, shade(c, (0.62 + (y - ey - 2) as f32 * 0.055).min(1.0)));
            }
        }
    }
    for x in (56..138).step_by(4) {
        cv.line(x, ey + 2, x, ey + 3, wood[1]);
    }
    // the end of the house at an angle, in shade, so the building has a body
    let depth = 16i32;
    for px in 0..depth {
        for y in (wy0 - px / 2 + 1)..(wy1 - px / 2 + 1) {
            let x = wx1 + px;
            let mut l = 0.27 + (vnoise(x as f32 * 0.9, y as f32 * 0.07, seed + 40) - 0.5) * 0.14;
            if px % 4 == 0 {
                l -= 0.08;
            }
            put(&mut cv, x, y, &wood, l);
        }
    }
    let tri = [(120.0f32, 24.0f32), (138.0, ey as f32), (138.0 + depth as f32, ey as f32 - depth as f32 / 2.0)];
    cv.poly(&tri, [250, 0, 250]);
    for y in 20..(ey + 2) {
        for x in 118..(142 + depth) {
            if cv.get(x, y) == Some([250, 0, 250]) {
                let mut l = 0.3 + (vnoise(x as f32 * 0.9, y as f32 * 0.07, seed + 41) - 0.5) * 0.14;
                if x % 4 == 0 {
                    l -= 0.1;
                }
                put(&mut cv, x, y, &wood, l);
            }
        }
    }
    cv.line(wx1 - 1, wy0 + 3, wx1 - 1, wy1, wood[4]);
    cv.line(wx1, wy0 + 3, wx1, wy1, wood[2]);
    // the stone chimney through the front slope of the roof, tapering to a smoking cap
    for y in 4..ey {
        let t = (y - 4) as f32 / (ey - 4) as f32;
        let hw = 6.0 + t * 3.0;
        for x in (fx - hw) as i32..=(fx + hw) as i32 {
            let u = (x as f32 - fx) / hw;
            let course = (y - 4) / 5;
            let mut l = 0.5
                + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.3
                + (rnd((x + course * 5) / 5, course, seed) - 0.5) * 0.22;
            if (y - 4) % 5 == 0 {
                l -= 0.16;
            }
            put(&mut cv, x, y, &stone, l);
        }
    }
    cv.rect(fx as i32 - 8, 2, 16, 3, stone[3]);
    cv.line(fx as i32 - 8, 2, fx as i32 + 7, 2, stone[5]);
    cv.rect(fx as i32 - 6, 3, 12, 1, [30, 24, 26]);
    // the shelter's sloping roof and its two posts
    cv.poly(&[(wx0 as f32 + 2.0, 60.0), (wx0 as f32 + 2.0, 70.0), (14.0, 80.0), (14.0, 71.0)], wood[3]);
    for y in 60..82 {
        for x in 14..(wx0 + 2) {
            let line_y = 60.0 + (wx0 as f32 + 2.0 - x as f32) / (wx0 as f32 - 12.0) * 11.0;
            if (y as f32) >= line_y && (y as f32) < line_y + 10.0 {
                let strip = (x + (y / 4) * 5) / 9;
                put(
                    &mut cv,
                    x,
                    y,
                    &ramp6([86, 140, 62]),
                    0.5 + (rnd(strip, y / 4, seed) - 0.5) * 0.26 - ((y as f32 - line_y) * 0.02),
                );
            }
        }
    }
    cv.line(14, 81, wx0 + 2, 70, [30, 22, 26]);
    for px in [16, 54] {
        for y in 76..112 {
            for k in 0..5 {
                let u = (k as f32 + 0.5) / 5.0 * 2.0 - 1.0;
                put(&mut cv, px + k, y, &wood, 0.46 + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.34);
            }
        }
    }
    // hammers and tongs on the back wall, the anvil on its stump, a trough of quench water
    for (k, c) in [[156u8, 160, 176], [124, 128, 140], [172, 150, 120]].iter().enumerate() {
        let x = 36 + k as i32 * 5;
        cv.line(x, 84, x, 98 + k as i32 * 2, *c);
        cv.rect(x - 2, 84, 5, 2, [90, 90, 100]);
    }
    let ax = 36.0;
    for y in 96..110 {
        for x in (ax as i32 - 8)..(ax as i32 + 8) {
            let u = (x as f32 - ax) / 8.0;
            put(
                &mut cv,
                x,
                y,
                &wood,
                0.46 + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.3 + (rnd(x, y / 2, seed) - 0.5) * 0.14,
            );
        }
    }
    cv.rect(ax as i32 - 10, 90, 20, 6, [72, 74, 86]);
    cv.rect(ax as i32 - 10, 90, 20, 1, [170, 176, 192]);
    cv.poly(&[(ax + 10.0, 90.0), (ax + 20.0, 92.0), (ax + 10.0, 95.0)], [72, 74, 86]);
    cv.rect(ax as i32 - 3, 86, 8, 3, [244, 120, 40]);
    cv.rect(ax as i32 - 1, 86, 4, 1, [255, 222, 120]);
    cv.rect(20, 104, 12, 9, [104, 74, 54]);
    cv.rect(21, 105, 10, 3, [58, 98, 124]);
    cv.line(21, 105, 30, 105, [150, 196, 214]);
    // a heap of charcoal and a few iron bars beside the house
    for i in 0..26 {
        let x = 126.0 + rnd(i, 1, v) * 18.0;
        let y = 112.0 - rnd(i, 2, v) * 8.0;
        cv.ell(x, y, 2.4, 1.8, [34 + (i % 3) as u8 * 6, 30, 34]);
    }
    for k in 0..3 {
        cv.line(wx0 + 4 + k * 3, wy1 - 1, wx0 + 6 + k * 3, wy1 - 10, [124, 128, 140]);
    }
    finish(cv, 78, 112)
}

/// A rack of stockfish: two A-frames of poles joined by a ridge pole from which pairs of split cod hang, pale and rigid,
/// each pair tied by the tail. `v % 3` how full it is; some have a gull.
pub fn fish_rack(v: u32) -> Sprite {
    let mut cv = Cv::new(112, 64);
    let wood = ramp6([140, 108, 76]);
    let (x0, x1) = (8, 104);
    for fx in [x0 + 4, x1 - 4] {
        cv.thick(fx as f32 - 5.0, 56.0, fx as f32, 8.0, 3.0, 3.0, wood[3]);
        cv.thick(fx as f32 + 5.0, 56.0, fx as f32, 8.0, 3.0, 3.0, wood[2]);
        cv.line(fx - 6, 56, fx - 1, 8, wood[5]);
        cv.line(fx - 3, 30, fx + 3, 30, wood[1]);
    }
    cv.thick(x0 as f32 + 2.0, 10.0, x1 as f32 - 2.0, 10.0, 3.4, 3.4, wood[3]);
    cv.line(x0 + 2, 8, x1 - 2, 8, wood[5]);
    cv.line(x0 + 2, 12, x1 - 2, 12, wood[1]);
    let n = 12 + (v % 3) * 3;
    for k in 0..n {
        let x = x0 as f32 + 10.0 + k as f32 * (x1 - x0 - 20) as f32 / n as f32;
        let len = 20.0 + rnd(k as i32, 1, v) * 8.0;
        for dx in [-1i32, 1] {
            let xx = x as i32 + dx;
            for y in 12..(12 + len as i32) {
                let t = (y - 12) as f32 / len;
                let w = (3.0 * (1.0 - t * 0.5)) as i32;
                for i in 0..w {
                    let l = 0.7 - i as f32 * 0.15 - t * 0.1 + (rnd(xx, y, v) - 0.5) * 0.14;
                    cv.set(xx + dx * i, y, ramp6([226, 212, 182])[tone(l, xx, y, 0.5)]);
                }
            }
            cv.set(xx, 12 + len as i32, [140, 124, 104]);
        }
        cv.line(x as i32, 12, x as i32, 15, [96, 72, 56]);
    }
    if v % 2 == 0 {
        // a gull on the ridge
        cv.ell(80.0, 6.0, 4.0, 2.6, [240, 240, 244]);
        cv.ell(84.0, 3.0, 2.0, 2.0, [250, 250, 252]);
        cv.set(86, 3, [250, 190, 50]);
        cv.set(83, 3, [24, 22, 28]);
        cv.line(76, 6, 72, 4, [160, 168, 180]);
    }
    finish(cv, 56, 58)
}

/// A charcoal clamp: a dome of logs stacked on end, sealed under turf and soil, with vents leaking blue smoke and a
/// stack of logs ready beside it. `v % 3` is the clamp's state: smoking, burnt and opened, or still being built.
pub fn charcoal(v: u32) -> Sprite {
    let mut cv = Cv::new(84, 60);
    let earth = ramp6([82, 62, 56]);
    let turf = ramp6([86, 130, 68]);
    let state = v % 3;
    // the dome
    let (cx, base) = (38.0f32, 50.0f32);
    if state == 2 {
        // staves still showing: logs standing on end in a cone
        for k in -9i32..=9 {
            let h = 24.0 - (k.abs() as f32).powf(1.5) * 0.5;
            let x = cx + k as f32 * 2.0;
            for y in (base - h) as i32..base as i32 {
                let l = 0.56 - k as f32 * 0.01 + (rnd(k, y, v) - 0.5) * 0.12;
                put(&mut cv, x as i32, y, &ramp6([160, 112, 72]), l + if (y / 6) % 2 == 0 { 0.0 } else { -0.04 });
                cv.set(x as i32 + 1, y, shade([160, 112, 72], 0.7));
            }
            cv.set(x as i32, (base - h) as i32, [226, 188, 130]);
        }
    } else {
        lump(&mut cv, cx, base - 10.0, 30.0, 22.0, if state == 1 { &earth } else { &turf }, v + 2, 0.14, -0.04, 0.0);
        for i in 0..50 {
            let a = rnd(i, 1, v) * TAU;
            let r = rnd(i, 2, v).sqrt();
            let (x, y) = (cx + a.cos() * 26.0 * r, base - 10.0 + a.sin() * 16.0 * r);
            if y < base - 2.0 {
                cv.set(x as i32, y as i32, if i % 3 == 0 { [60, 44, 44] } else { earth[3] });
            }
        }
        // the rows of vent holes round the flank, each with a thread of smoke leaking out of it
        for i in 0..5 {
            let x = cx - 16.0 + i as f32 * 8.0;
            let y = base - 14.0 + ((i as f32 - 2.0).abs() * 2.0);
            cv.rect(x as i32, y as i32, 3, 2, [20, 14, 18]);
            cv.set(x as i32 + 1, y as i32, [236, 120, 40]);
        }
        // the chimney hole at the top
        cv.ell(cx, base - 30.0, 4.0, 1.8, [20, 14, 18]);
    }
    // timber billets, split and stacked
    for r in 0..3 {
        for c in 0..(5 - r) {
            let x = 62 + c * 4 + r * 2;
            let y = 52 - r * 4;
            cv.ell(x as f32, y as f32, 2.6, 2.0, [166, 116, 72]);
            cv.set(x - 1, y - 1, [226, 186, 130]);
        }
    }
    // rakes and a bucket of charcoal
    cv.line(4, 26, 8, 52, [124, 92, 66]);
    cv.line(1, 26, 8, 28, [96, 92, 98]);
    finish(cv, 42, 50)
}
