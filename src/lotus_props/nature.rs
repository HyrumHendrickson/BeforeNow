use super::*;

fn limb(cv: &mut Cv, a: (f32, f32), b: (f32, f32), w0: f32, w1: f32, pal: &Pal, seed: u32) {
    let n = ((b.0 - a.0).hypot(b.1 - a.1) * 1.3) as i32 + 2;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        let r = (w0 + (w1 - w0) * t) * 0.5;
        for py in (y - r).floor() as i32..=(y + r).ceil() as i32 {
            for px in (x - r).floor() as i32..=(x + r).ceil() as i32 {
                let u = (px as f32 + 0.5 - x) / r.max(0.5);
                if u.abs() > 1.0 {
                    continue;
                }
                let nz = (1.0 - u * u).max(0.0).sqrt();
                let l = 0.40
                    + facing(u * 0.9, 0.0, nz) * 0.4
                    + (vnoise(px as f32 * 0.9 + t * 7.0, py as f32 * 0.25, seed) - 0.5) * 0.3;
                cv.set(px, py, pal[tone(l, px, py, 0.4)]);
            }
        }
    }
}

/// A banyan or a peepal, the sacred fig. `v % 3`: 0 an old banyan whose hanging roots have become a colonnade of trunks
/// under a wide flat crown, 1 a young banyan with a few thin roots, 2 a peepal with a pale heart-leaved crown, red cloth
/// tied round its trunk and a row of small stones at its foot.
pub fn banyan(v: u32) -> Sprite {
    let seed = v * 13 + 3;
    let mut cv = Cv::new(200, 160);
    let (cx, ground) = (100.0, 150.0);
    let bark = ramp6([128, 112, 96]);
    let (leaf, hi) = match v % 3 {
        2 => (ramp6([104, 156, 70]), 0.06),
        _ => (ramp6([58, 112, 62]), 0.0),
    };
    match v % 3 {
        0 => {
            for (i, dx) in [-58.0f32, -34.0, -10.0, 14.0, 40.0, 62.0].into_iter().enumerate() {
                let top = 70.0 + rnd(i as i32, 1, seed) * 10.0;
                limb(
                    &mut cv,
                    (cx + dx, ground),
                    (cx + dx * 0.9, ground - top),
                    5.0 + (i % 3) as f32,
                    3.0,
                    &bark,
                    seed + i as u32,
                );
            }
            limb(&mut cv, (cx, ground), (cx - 2.0, ground - 80.0), 12.0, 8.0, &bark, seed + 9);
            for (i, (dx, dy, rx, ry)) in [
                (-60.0, 86.0, 34.0, 20.0),
                (-20.0, 100.0, 42.0, 24.0),
                (30.0, 96.0, 40.0, 22.0),
                (66.0, 84.0, 30.0, 18.0),
                (0.0, 118.0, 36.0, 20.0),
                (-38.0, 112.0, 28.0, 16.0),
            ]
            .into_iter()
            .enumerate()
            {
                lump(
                    &mut cv,
                    cx + dx,
                    ground - dy,
                    rx,
                    ry,
                    &leaf,
                    seed + 20 + i as u32,
                    0.2,
                    if dy > 100.0 { 0.1 } else { 0.0 },
                    0.34,
                );
            }
        }
        1 => {
            limb(&mut cv, (cx, ground), (cx + 2.0, ground - 54.0), 9.0, 6.0, &bark, seed);
            limb(&mut cv, (cx + 24.0, ground), (cx + 22.0, ground - 40.0), 3.0, 2.0, &bark, seed + 1);
            limb(&mut cv, (cx - 22.0, ground), (cx - 20.0, ground - 42.0), 3.0, 2.0, &bark, seed + 2);
            for (i, (dx, dy, rx, ry)) in
                [(-26.0, 66.0, 26.0, 16.0), (0.0, 82.0, 32.0, 20.0), (28.0, 64.0, 24.0, 15.0), (2.0, 62.0, 22.0, 12.0)]
                    .into_iter()
                    .enumerate()
            {
                lump(
                    &mut cv,
                    cx + dx,
                    ground - dy,
                    rx,
                    ry,
                    &leaf,
                    seed + 20 + i as u32,
                    0.2,
                    if dy > 70.0 { 0.1 } else { 0.0 },
                    0.34,
                );
            }
        }
        _ => {
            limb(&mut cv, (cx, ground), (cx - 4.0, ground - 50.0), 12.0, 8.0, &bark, seed);
            limb(&mut cv, (cx - 4.0, ground - 44.0), (cx - 26.0, ground - 66.0), 5.0, 3.0, &bark, seed + 1);
            limb(&mut cv, (cx - 3.0, ground - 48.0), (cx + 22.0, ground - 70.0), 5.0, 3.0, &bark, seed + 2);
            for (i, (dx, dy, rx, ry)) in [
                (-34.0, 78.0, 26.0, 18.0),
                (-2.0, 92.0, 34.0, 22.0),
                (34.0, 80.0, 26.0, 18.0),
                (-8.0, 74.0, 24.0, 14.0),
            ]
            .into_iter()
            .enumerate()
            {
                lump(&mut cv, cx + dx, ground - dy, rx, ry, &leaf, seed + 20 + i as u32, 0.24, 0.04 + hi, 0.4);
            }
            // red cloth tied round the trunk and stones at its foot
            for k in 0..3 {
                cv.rect(cx as i32 - 6, ground as i32 - 22 - k * 4, 11, 2, [190, 44, 44]);
            }
            for (i, dx) in [-14.0f32, -6.0, 8.0, 16.0].into_iter().enumerate() {
                lump(
                    &mut cv,
                    cx + dx,
                    ground - 1.0,
                    3.0,
                    2.0,
                    &ramp6([150, 140, 130]),
                    seed + 40 + i as u32,
                    0.1,
                    0.0,
                    0.1,
                );
                cv.set((cx + dx) as i32, ground as i32 - 3, [236, 110, 40]);
            }
        }
    }
    cv.rect(cx as i32 - 12, ground as i32, 24, 1, bark[1]);
    finish(cv, cx as i32, ground as i32 + 1)
}

/// A fruit or flowering tree of the gardens. `v % 3`: 0 a mango, a dense dark round crown hung with a few orange fruit,
/// 1 a neem, lighter and feathery, 2 a gulmohar, its flat crown aflame with red blossom.
pub fn mango_tree(v: u32) -> Sprite {
    let seed = v * 11 + 5;
    let mut cv = Cv::new(120, 130);
    let (cx, ground) = (60.0, 122.0);
    let bark = ramp6([120, 92, 70]);
    limb(&mut cv, (cx, ground), (cx + 1.0, ground - 40.0), 8.0, 5.0, &bark, seed);
    limb(&mut cv, (cx, ground - 30.0), (cx - 16.0, ground - 52.0), 4.0, 2.5, &bark, seed + 1);
    limb(&mut cv, (cx, ground - 34.0), (cx + 18.0, ground - 54.0), 4.0, 2.5, &bark, seed + 2);
    let leaf = match v % 3 {
        0 => ramp6([46, 104, 56]),
        1 => ramp6([104, 150, 84]),
        _ => ramp6([66, 126, 64]),
    };
    let crown: &[(f32, f32, f32, f32)] = if v % 3 == 2 {
        &[(-30.0, 62.0, 28.0, 14.0), (0.0, 72.0, 34.0, 16.0), (30.0, 62.0, 26.0, 13.0)]
    } else {
        &[(-24.0, 60.0, 24.0, 20.0), (4.0, 80.0, 28.0, 24.0), (26.0, 58.0, 22.0, 18.0), (-2.0, 58.0, 24.0, 16.0)]
    };
    for (i, &(dx, dy, rx, ry)) in crown.iter().enumerate() {
        lump(
            &mut cv,
            cx + dx,
            ground - dy,
            rx,
            ry,
            &leaf,
            seed + 10 + i as u32,
            0.22,
            if dy > 70.0 { 0.08 } else { 0.0 },
            0.34,
        );
    }
    for i in 0..20 {
        let (x, y) = (cx - 36.0 + rnd(i, 1, seed) * 72.0, ground - 100.0 + rnd(i, 2, seed) * 56.0);
        match v % 3 {
            0 if i < 6 => {
                cv.rect(x as i32, y as i32, 3, 3, [236, 150, 40]);
                cv.set(x as i32, y as i32, [250, 200, 70]);
            }
            2 if cv.opaque(x as i32, y as i32) && y < ground - 56.0 => {
                cv.rect(x as i32, y as i32, 3, 2, [214, 44, 36]);
                cv.set(x as i32, y as i32, [250, 110, 70]);
            }
            _ => {}
        }
    }
    cv.rect(cx as i32 - 9, ground as i32, 18, 1, bark[1]);
    let _ = (shade([0, 0, 0], 1.0), mix([0, 0, 0], [0, 0, 0], 0.0), PI);
    finish(cv, cx as i32, ground as i32 + 1)
}
