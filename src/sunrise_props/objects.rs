use super::*;

/// A torii you walk through. `v % 3`: 0 a great vermilion gate with a black-capped, up-curved lintel; 1 a grey stone gate
/// of heavier posts; 2 a double gate of cypress with extra supporting posts. The pillars stand at x = ±28.
pub fn torii_gate(v: u32) -> Sprite {
    let seed = v * 9 + 2;
    let (post, cap) = match v % 3 {
        0 => (lacquer(), ramp6([40, 36, 40])),
        1 => (granite(), ramp6([120, 122, 124])),
        _ => (cypress(), ramp6([60, 44, 36])),
    };
    let mut s = Sc::new(150, 140, 75, 130);
    let w = if v % 3 == 1 { 5.0 } else { 4.0 };
    for x in [-28.0f32, 28.0] {
        s.block((x - w - 2.0, x + w + 2.0), (-w - 2.0, w + 2.0), (0.0, 3.0), &granite(), Skin::Slabs(8.0, 4.0), seed);
        s.block((x - w, x + w), (-w, w), (3.0, 78.0), &post, Skin::Polished, seed + 1);
    }
    // the lower tie beam and the lintel with its up-curved ends
    s.block((-34.0, 34.0), (-2.0, 2.0), (56.0, 61.0), &post, Skin::Polished, seed + 2);
    s.block((-44.0, 44.0), (-4.0, 4.0), (76.0, 80.0), &cap, Skin::Polished, seed + 3);
    for dir in [-1.0f32, 1.0] {
        let (px, py) = s.p(dir * 44.0, 0.0, 78.0);
        for k in 1..6 {
            s.cv.set(px as i32 + (dir * k as f32) as i32, py as i32 - k / 3 - 1, cap[3]);
        }
    }
    s.block((-38.0, 38.0), (-3.0, 3.0), (72.0, 76.0), &post, Skin::Polished, seed + 4);
    s.front(-6.0, 6.0, 62.0, 72.0, -3.0, &ramp6([40, 36, 40]), Skin::Polished, 0.4, seed + 5);
    if v % 3 == 2 {
        for x in [-36.0f32, 36.0] {
            s.block((x - 2.0, x + 2.0), (-2.0, 2.0), (3.0, 56.0), &post, Skin::Polished, seed + 6);
        }
    }
    s.finish()
}

/// A stone lantern. `v % 3`: 0 a tall lantern with a base, a shaft, a fire box with a lit window, a curved roof and a
/// jewel; 1 a low lantern on three legs; 2 a lantern of a wide round cap on a slim post. The window is the flame's place.
pub fn stone_lantern(v: u32) -> Sprite {
    let seed = v * 5 + 3;
    let mut cv = Cv::new(60, 100);
    let st = ramp6([156, 156, 150]);
    let glow = [252, 214, 120];
    let col = |cv: &mut Cv, x0: i32, x1: i32, y0: i32, y1: i32, pal: &Pal| {
        for y in y0..y1 {
            for x in x0..x1 {
                let u = (x - x0) as f32 / (x1 - x0).max(1) as f32;
                let l = 0.62 - u * 0.3 + (rnd(x, y, seed) - 0.5) * 0.06;
                cv.set(x, y, pal[tone(l, x, y, 0.3)]);
            }
        }
    };
    match v % 3 {
        0 => {
            col(&mut cv, 18, 42, 92, 98, &st);
            col(&mut cv, 25, 35, 52, 92, &st);
            col(&mut cv, 18, 42, 42, 52, &st);
            cv.rect(24, 44, 12, 7, glow);
            cv.rect(24, 44, 12, 1, st[1]);
            cv.rect(29, 44, 2, 7, st[1]);
            col(&mut cv, 10, 50, 36, 42, &st);
            col(&mut cv, 15, 45, 31, 36, &st);
            col(&mut cv, 22, 38, 26, 31, &st);
            lump(&mut cv, 30.0, 22.0, 4.0, 4.0, &st, seed, 0.05, 0.0, 0.0);
        }
        1 => {
            for x in [16, 28, 40] {
                col(&mut cv, x, x + 5, 84, 98, &st);
            }
            col(&mut cv, 14, 46, 72, 84, &st);
            col(&mut cv, 20, 40, 60, 72, &st);
            cv.rect(24, 62, 12, 7, glow);
            cv.rect(29, 62, 2, 7, st[1]);
            col(&mut cv, 8, 52, 52, 60, &st);
            col(&mut cv, 14, 46, 46, 52, &st);
            lump(&mut cv, 30.0, 42.0, 4.0, 4.0, &st, seed, 0.05, 0.0, 0.0);
        }
        _ => {
            col(&mut cv, 20, 40, 92, 98, &st);
            col(&mut cv, 27, 33, 40, 92, &st);
            col(&mut cv, 22, 38, 34, 42, &st);
            cv.rect(24, 36, 12, 4, glow);
            col(&mut cv, 8, 52, 24, 34, &st);
            col(&mut cv, 16, 44, 18, 24, &st);
            lump(&mut cv, 30.0, 14.0, 4.0, 4.0, &st, seed, 0.05, 0.0, 0.0);
        }
    }
    finish(cv, 30, 97)
}

/// Stones of a dry garden. `v % 3`: 0 three upright rocks of unequal height, green with moss, standing in a raked ring; 1
/// one big rock in a raked circle that spreads out round it in rings; 2 a short path of flat stepping stones laid on gravel.
pub fn raked_stones(v: u32) -> Sprite {
    let seed = v * 7 + 2;
    let mut cv = Cv::new(130, 90);
    let rock = ramp6([112, 112, 116]);
    let moss = ramp6([88, 132, 80]);
    let gravel = ramp6([226, 222, 206]);
    let stone = |cv: &mut Cv, x: f32, y: f32, rx: f32, ry: f32, seed: u32| {
        lump(cv, x, y, rx, ry, &rock, seed, 0.14, 0.06, 0.3);
        // moss on the shoulders
        for dy in -(ry as i32)..0 {
            for dx in -(rx as i32)..=rx as i32 {
                let (px, py) = (x as i32 + dx, y as i32 + dy);
                if cv.opaque(px, py) && vnoise(px as f32 * 0.4, py as f32 * 0.4, seed) > 0.55 && dy < -(ry as i32) / 2 {
                    cv.set(px, py, moss[tone(0.55, px, py, 0.3)]);
                }
            }
        }
    };
    // the raked bed: an ellipse of pale gravel combed in rings
    for y in 40..86 {
        for x in 6..124 {
            let (dx, dy) = ((x as f32 - 65.0) / 58.0, (y as f32 - 63.0) / 23.0);
            let r = (dx * dx + dy * dy).sqrt();
            if r < 1.0 {
                let ring = ((r * 14.0).sin() * 0.5 + 0.5) * 0.08;
                cv.set(x, y, gravel[tone(0.62 + ring - r * 0.05, x, y, 0.3)]);
            }
        }
    }
    match v % 3 {
        0 => {
            stone(&mut cv, 50.0, 68.0, 11.0, 24.0, seed);
            stone(&mut cv, 72.0, 66.0, 9.0, 16.0, seed + 1);
            stone(&mut cv, 88.0, 70.0, 7.0, 10.0, seed + 2);
        }
        1 => stone(&mut cv, 65.0, 66.0, 20.0, 24.0, seed),
        _ => {
            for (i, (x, y)) in
                [(30.0, 76.0), (46.0, 68.0), (64.0, 62.0), (82.0, 57.0), (98.0, 52.0)].into_iter().enumerate()
            {
                lump(&mut cv, x, y, 8.0, 3.5, &rock, seed + i as u32, 0.08, 0.04, 0.3);
            }
        }
    }
    finish(cv, 65, 84)
}

/// A boat of the islands. `v % 3`: 0 a fune with a square white sail marked with a red sun, on a slender hull curving up
/// at the bow; 1 a skiff with a lantern at the stern and a long oar; 2 a houseboat with a thatched roof. Bow on the left.
pub fn fune(v: u32) -> Sprite {
    let seed = v * 15 + 3;
    let mut cv = Cv::new(200, 140);
    let wd = ramp6([150, 106, 70]);
    let y = 104.0f32;
    let lift = if v % 3 == 2 { 8.0 } else { 14.0 };
    let (x0, x1) = if v % 3 == 1 { (50.0f32, 150.0f32) } else { (36.0, 164.0) };
    for xi in x0 as i32..=x1 as i32 {
        let t = (xi as f32 - x0) / (x1 - x0);
        let k = (2.0 * t - 1.0).powi(2);
        let top = y - 8.0 - lift * k * if t < 0.5 { 1.4 } else { 0.7 };
        let bot = y + 6.0 - k * 4.0;
        for yi in top as i32..=bot as i32 {
            let f = (yi as f32 - top) / (bot - top).max(1.0);
            let mut l = 0.6 - f * 0.34 + (rnd(yi / 3, xi / 9, seed) - 0.5) * 0.08;
            if yi == top as i32 {
                l += 0.16;
            }
            cv.set(xi, yi, wd[tone(l, xi, yi, 0.3)]);
        }
    }
    match v % 3 {
        0 => {
            cv.rect(98, 18, 2, 80, [96, 66, 44]);
            for yy in 22..80 {
                for xx in 60..130 {
                    let l = 0.82 - (xx - 60) as f32 / 70.0 * 0.12 + ((yy / 8) % 2) as f32 * 0.02;
                    cv.set(xx, yy, ramp6([248, 244, 232])[tone(l, xx, yy, 0.3)]);
                }
            }
            lump(&mut cv, 95.0, 50.0, 10.0, 10.0, &ramp6([210, 50, 44]), seed, 0.04, 0.0, 0.0);
            cv.rect(60, 22, 70, 1, [96, 66, 44]);
            cv.rect(60, 80, 70, 1, [96, 66, 44]);
        }
        1 => {
            cv.line(60, 80, 120, 112, [96, 66, 44]);
            cv.rect(142, 70, 2, 24, [96, 66, 44]);
            lump(&mut cv, 143.0, 68.0, 4.0, 5.0, &ramp6([210, 50, 44]), seed, 0.04, 0.0, 0.0);
            cv.rect(142, 66, 3, 4, [252, 214, 120]);
        }
        _ => {
            for yy in 66..96 {
                for xx in 72..128 {
                    cv.set(xx, yy, plaster()[tone(0.7 - (xx - 72) as f32 / 56.0 * 0.2, xx, yy, 0.3)]);
                }
            }
            cv.rect(92, 78, 14, 18, [96, 66, 44]);
            roof_thatch(&mut cv, 62, 40, 76, 28, seed);
        }
    }
    cv.rect(34, y as i32 + 10, 134, 1, [30, 58, 80]);
    finish(cv, 100, y as i32 + 8)
}

fn roof_thatch(cv: &mut Cv, x: i32, y: i32, w: i32, h: i32, seed: u32) {
    let th = thatch();
    for yy in 0..h {
        let inset = (h - yy) * w / (h * 2) / 2;
        for xx in inset..w - inset {
            cv.set(x + xx, y + yy, th[tone(0.55 + (rnd(xx, yy, seed) - 0.5) * 0.1, xx, yy, 0.3)]);
        }
    }
}
