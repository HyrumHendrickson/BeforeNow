use super::*;
use std::f32::consts::PI;

/// A butte, a great block of banded rock: the bands run red, orange, cream and brown, the top flat. `v % 3`: 0 a tall
/// single butte; 1 a mesa with a lower shoulder; 2 a low wide mesa with a spire on it.
pub fn mesa(v: u32) -> Sprite {
    let seed = v * 17 + 5;
    let bands = [
        ramp6([176, 78, 52]),
        ramp6([206, 124, 70]),
        ramp6([226, 190, 140]),
        ramp6([150, 92, 66]),
        ramp6([196, 108, 64]),
    ];
    let mut s = Sc::new(300, 230, 150, 216);
    let (n, bh, hw) = match v % 3 {
        0 => (5usize, 20.0f32, 64.0f32),
        1 => (4, 18.0, 64.0),
        _ => (3, 16.0, 66.0),
    };
    let mut z = 0.0;
    for k in 0..n {
        let (a, b) = (hw - k as f32 * 2.5, hw - (k + 1) as f32 * 2.5);
        s.frustum(
            (a, b),
            (0.0, 120.0 - k as f32 * 3.0),
            (z, z + bh),
            &bands[k % 5],
            Skin::Ashlar(36.0, 9.0),
            seed + k as u32,
        );
        z += bh;
    }
    if v % 3 == 1 {
        s.frustum((50.0, 44.0), (0.0, 70.0), (0.0, 22.0), &bands[2], Skin::Ashlar(30.0, 9.0), seed + 9);
    }
    // the talus at the foot
    s.block((-hw - 6.0, hw + 6.0), (-4.0, 6.0), (0.0, 4.0), &ramp6([170, 110, 80]), Skin::Slabs(10.0, 5.0), seed + 10);
    if v % 3 == 2 {
        s.drum(20.0, 70.0, 7.0, 4.0, z, z + 34.0, &bands[1], Skin::Ashlar(10.0, 6.0), seed + 11);
    }
    // sage and a few stunted pines on top
    for i in 0..7 {
        let (px, py) = s.p(-hw * 0.7 + rnd(i, 1, seed) * hw * 1.4, 20.0 + rnd(i, 2, seed) * 70.0, z);
        lump(&mut s.cv, px, py, 4.0, 2.4, &ramp6([112, 130, 84]), seed + i as u32, 0.1, 0.0, 0.0);
    }
    s.finish()
}

/// Hoodoos, pillars of rock capped with harder stone. `v % 3`: 0 one tall pillar; 1 a cluster of three; 2 a balanced rock
/// on a narrow neck.
pub fn hoodoo(v: u32) -> Sprite {
    let seed = v * 13 + 3;
    let (a, b) = (ramp6([196, 112, 70]), ramp6([160, 92, 62]));
    let mut s = Sc::new(120, 130, 60, 118);
    s.block((-26.0, 26.0), (-3.0, 12.0), (0.0, 2.0), &ramp6([170, 110, 80]), Skin::Slabs(10.0, 5.0), seed);
    let one = |s: &mut Sc, x: f32, h: f32, w: f32, seed: u32| {
        s.drum(x, 8.0, w + 3.0, 4.0, 0.0, h * 0.3, &a, Skin::Ashlar(10.0, 6.0), seed);
        s.drum(x, 8.0, w, w * 0.45, h * 0.3, h * 0.78, &b, Skin::Ashlar(10.0, 6.0), seed + 1);
        s.drum(x, 8.0, w + 4.0, (w + 4.0) * 0.45, h * 0.78, h, &a, Skin::Ashlar(10.0, 6.0), seed + 2);
        s.drum(x, 8.0, w + 5.0, (w + 5.0) * 0.45, h, h + 3.0, &ramp6([226, 190, 140]), Skin::Polished, seed + 3);
    };
    match v % 3 {
        0 => one(&mut s, 0.0, 84.0, 6.0, seed),
        1 => {
            one(&mut s, -16.0, 52.0, 5.0, seed);
            one(&mut s, 4.0, 76.0, 6.0, seed + 10);
            one(&mut s, 22.0, 44.0, 4.5, seed + 20);
        }
        _ => {
            s.drum(0.0, 8.0, 10.0, 5.0, 0.0, 12.0, &a, Skin::Ashlar(10.0, 6.0), seed);
            s.drum(0.0, 8.0, 4.0, 2.0, 12.0, 38.0, &b, Skin::Ashlar(10.0, 6.0), seed + 1);
            s.drum(0.0, 8.0, 15.0, 7.0, 38.0, 56.0, &a, Skin::Ashlar(12.0, 6.0), seed + 2);
        }
    }
    s.finish()
}

/// A saguaro: a tall, ribbed green column with arms that bend up. `v % 3`: 0 two arms; 1 one arm; 2 a tall column of
/// three arms.
pub fn saguaro(v: u32) -> Sprite {
    let seed = v * 11 + 4;
    let g = ramp6([70, 130, 78]);
    let mut cv = Cv::new(90, 130);
    let (cx, ground) = (45.0f32, 122.0f32);
    let col = |cv: &mut Cv, x: f32, y0: f32, y1: f32, hw: f32| {
        for y in y1 as i32..y0 as i32 {
            for px in (x - hw).floor() as i32..=(x + hw).ceil() as i32 {
                let u = ((px as f32 + 0.5 - x) / hw).clamp(-1.0, 1.0);
                let mut l = 0.46 + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.4;
                if ((px - x as i32) as f32 * 2.0).abs() as i32 % 3 == 0 {
                    l -= 0.08;
                }
                cv.set(px, y, g[tone(l, px, y, 0.4)]);
            }
        }
        lump(cv, x, y1 + 1.0, hw, hw, &g, seed, 0.04, 0.0, 0.0);
    };
    let h = if v % 3 == 2 { 104.0 } else { 90.0 };
    col(&mut cv, cx, ground, ground - h, 6.0);
    let arms: &[(f32, f32, f32)] = match v % 3 {
        0 => &[(-1.0, 50.0, 30.0), (1.0, 62.0, 36.0)],
        1 => &[(1.0, 48.0, 34.0)],
        _ => &[(-1.0, 40.0, 28.0), (1.0, 56.0, 34.0), (-1.0, 74.0, 22.0)],
    };
    for &(sg, y, up) in arms {
        let (ax, ay) = (cx + sg * 16.0, ground - y);
        for i in 0..14 {
            let x = cx + sg * (4.0 + i as f32);
            cv.rect(x as i32 - 2, ay as i32 - 2, 4, 5, g[3]);
        }
        col(&mut cv, ax, ay + 3.0, ay - up, 4.0);
    }
    for i in 0..5 {
        cv.set((cx - 3.0 + i as f32 * 1.5) as i32, (ground - h) as i32 - 2, [240, 240, 236]);
    }
    cv.rect(cx as i32 - 14, ground as i32, 28, 1, [120, 70, 50]);
    finish(cv, cx as i32, ground as i32 + 1)
}

/// A clump of sagebrush: silver-green, low, with a woody base. `v % 3` for three shapes.
pub fn sage(v: u32) -> Sprite {
    let seed = v * 5 + 2;
    let pal = ramp6([128, 146, 112]);
    let mut cv = Cv::new(50, 36);
    for (i, &(dx, dy, r)) in [(-8.0f32, 0.0f32, 8.0f32), (6.0, -2.0, 9.0), (-1.0, -7.0, 7.0), (12.0, 3.0, 5.0)]
        .iter()
        .enumerate()
        .take(3 + (v % 2) as usize)
    {
        lump(&mut cv, 25.0 + dx, 24.0 + dy, r, r * 0.6, &pal, seed + i as u32, 0.2, 0.05, 0.3);
    }
    cv.rect(10, 29, 30, 1, [90, 70, 50]);
    finish(cv, 25, 30)
}

/// A totem pole of the north-west coast: a tall cedar trunk carved with stacked animals in red, black and blue-green, with
/// wings across the top. `v % 3`: 0 a thunderbird above a bear and a frog; 1 an eagle with a hooked beak above a whale; 2 a
/// bear above a raven and a beaver.
pub fn totem(v: u32) -> Sprite {
    let seed = v * 7 + 6;
    let wood = ramp6([158, 106, 72]);
    let (red, blk, teal) = ([188, 56, 44], [40, 34, 34], [60, 130, 130]);
    let mut cv = Cv::new(90, 170);
    let (cx, ground) = (45.0f32, 160.0f32);
    for y in 36..ground as i32 {
        for px in cx as i32 - 7..=cx as i32 + 7 {
            let u = (px as f32 + 0.5 - cx) / 7.5;
            let l =
                0.5 + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.38 + (rnd(px, y / 3, seed) - 0.5) * 0.06;
            cv.set(px, y, wood[tone(l, px, y, 0.4)]);
        }
    }
    // the figures: an eye pair, a brow, a mouth, in turn
    let tiers = [(46.0f32, red), (76.0, blk), (106.0, teal), (136.0, red)];
    for (i, &(y, c)) in tiers.iter().enumerate() {
        cv.rect(cx as i32 - 7, y as i32 - 8, 15, 3, c);
        for sg in [-1.0f32, 1.0] {
            let ex = cx + sg * 3.5;
            cv.rect(ex as i32 - 2, y as i32 - 3, 4, 4, [240, 236, 224]);
            cv.set(ex as i32, y as i32 - 1, blk);
        }
        cv.rect(cx as i32 - 5, y as i32 + 5, 11, 3, c);
        cv.rect(cx as i32 - 3, y as i32 + 6, 7, 1, [236, 226, 210]);
        if (i as u32 + v) % 3 == 0 {
            cv.poly(&[(cx - 2.0, y + 1.0), (cx + 2.0, y + 1.0), (cx, y + 11.0)], [226, 176, 60]);
        }
    }
    // the crown: wings spread wide for the thunderbird, a hooked beak for the eagle, round ears for the bear
    match v % 3 {
        0 => {
            for sg in [-1.0f32, 1.0] {
                for k in 0..4 {
                    let y = 36.0 + k as f32 * 6.0;
                    cv.thick(
                        cx + sg * 6.0,
                        y + 4.0,
                        cx + sg * (26.0 - k as f32 * 3.0),
                        y - 6.0 + k as f32 * 2.0,
                        3.0,
                        2.0,
                        [red, blk, teal, red][k],
                    );
                }
            }
            cv.poly(&[(cx - 5.0, 36.0), (cx + 5.0, 36.0), (cx, 24.0)], [226, 176, 60]);
        }
        1 => {
            lump(&mut cv, cx, 30.0, 8.0, 8.0, &ramp6([236, 232, 220]), seed, 0.04, 0.0, 0.0);
            cv.poly(&[(cx - 2.0, 28.0), (cx + 10.0, 32.0), (cx + 6.0, 40.0), (cx, 34.0)], [226, 176, 60]);
            cv.rect(cx as i32 - 4, 27, 3, 3, blk);
        }
        _ => {
            lump(&mut cv, cx, 32.0, 9.0, 8.0, &ramp6([80, 60, 48]), seed, 0.04, 0.0, 0.0);
            for sg in [-1.0f32, 1.0] {
                lump(&mut cv, cx + sg * 8.0, 24.0, 3.5, 3.5, &ramp6([80, 60, 48]), seed + 1, 0.04, 0.0, 0.0);
            }
            cv.rect(cx as i32 - 4, 32, 3, 3, [236, 232, 220]);
            cv.rect(cx as i32 + 2, 32, 3, 3, [236, 232, 220]);
        }
    }
    cv.rect(cx as i32 - 11, ground as i32, 22, 3, [100, 90, 80]);
    let _ = PI;
    finish(cv, cx as i32, ground as i32 + 2)
}

/// An inukshuk, a stone figure of the north. `v % 3`: 0 a standing figure with arms out; 1 a plain cairn of five stones; 2
/// a big figure with a gap between its stones for an eye.
pub fn inukshuk(v: u32) -> Sprite {
    let seed = v * 9 + 4;
    let st = ramp6([132, 134, 144]);
    let mut s = Sc::new(100, 110, 50, 98);
    let cap = ramp6([236, 242, 250]);
    match v % 3 {
        1 => {
            for (i, (w, z0, z1)) in [
                (14.0f32, 0.0f32, 12.0f32),
                (11.0, 12.0, 22.0),
                (9.0, 22.0, 30.0),
                (7.0, 30.0, 36.0),
                (5.0, 36.0, 41.0),
            ]
            .into_iter()
            .enumerate()
            {
                s.block((-w, w), (0.0, 12.0), (z0, z1), &st, Skin::Ashlar(9.0, 6.0), seed + i as u32);
            }
        }
        _ => {
            let big = v % 3 == 2;
            let k = if big { 1.25 } else { 1.0 };
            for x in [-8.0f32, 8.0] {
                s.block(
                    ((x - 5.0) * k, (x + 5.0) * k),
                    (0.0, 12.0),
                    (0.0, 26.0 * k),
                    &st,
                    Skin::Ashlar(9.0, 6.0),
                    seed,
                );
            }
            if !big {
                s.block((-12.0, 12.0), (0.0, 12.0), (26.0, 36.0), &st, Skin::Ashlar(10.0, 6.0), seed + 1);
            } else {
                s.block((-18.0, -4.0), (0.0, 12.0), (32.0, 42.0), &st, Skin::Ashlar(10.0, 6.0), seed + 1);
                s.block((4.0, 18.0), (0.0, 12.0), (32.0, 42.0), &st, Skin::Ashlar(10.0, 6.0), seed + 2);
            }
            let z = 36.0 * k + if big { 6.0 } else { 0.0 };
            s.block((-30.0 * k, 30.0 * k), (1.0, 11.0), (z, z + 8.0), &st, Skin::Ashlar(12.0, 6.0), seed + 3);
            s.block((-6.0, 6.0), (1.0, 11.0), (z + 8.0, z + 20.0), &st, Skin::Ashlar(9.0, 6.0), seed + 4);
            s.block((-6.0, 6.0), (2.0, 10.0), (z + 20.0, z + 24.0), &cap, Skin::Polished, seed + 5);
        }
    }
    s.finish()
}
