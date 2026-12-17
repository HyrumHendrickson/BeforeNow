use super::*;

/// A boab, the bottle tree. `v % 3`: 0 a swollen grey trunk with a few thick, bare limbs and a scatter of leaf; 1 a
/// smaller squat tree with a wide crown; 2 two trees together, one tall, one young.
pub fn boab(v: u32) -> Sprite {
    let seed = v * 11 + 4;
    let bark = ramp6([142, 130, 116]);
    let leaf = ramp6([96, 138, 82]);
    let mut cv = Cv::new(170, 150);
    let tree = |cv: &mut Cv, cx: f32, ground: f32, h: f32, w: f32, seed: u32| {
        for y in (ground - h) as i32..ground as i32 {
            let t = (ground - y as f32) / h;
            // a bottle: fat at the foot, belly at a third, narrow to the neck
            let hw = w * (0.62 + 0.38 * (1.0 - (t * 2.6 - 0.5).abs().min(1.0)) - 0.34 * t.powi(2)).max(0.2);
            for px in (cx - hw).floor() as i32..=(cx + hw).ceil() as i32 {
                let u = ((px as f32 + 0.5 - cx) / hw).clamp(-1.0, 1.0);
                let l = 0.44
                    + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.4
                    + (rnd(px / 2, y, seed) - 0.5) * 0.14;
                cv.set(px, y, bark[tone(l, px, y, 0.35)]);
            }
        }
        // the limbs and the crown
        let top = ground - h;
        for k in 0..5 {
            let a = (k as f32 - 2.0) * 0.5;
            let (ex, ey) = (cx + a.sin() * h * 0.5, top - a.cos() * h * 0.3);
            cv.thick(cx, top + 4.0, ex, ey, 3.2, 1.6, bark[3]);
            lump(cv, ex, ey - 2.0, 11.0, 7.0, &leaf, seed + k, 0.2, 0.0, 0.3);
        }
    };
    match v % 3 {
        0 => tree(&mut cv, 85.0, 140.0, 84.0, 24.0, seed),
        1 => tree(&mut cv, 85.0, 140.0, 56.0, 28.0, seed),
        _ => {
            tree(&mut cv, 62.0, 140.0, 84.0, 22.0, seed);
            tree(&mut cv, 118.0, 142.0, 46.0, 14.0, seed + 5);
        }
    }
    cv.rect(50, 140, 70, 1, [90, 76, 60]);
    finish(cv, 85, 141)
}

/// A ghost gum, a tall white-trunked eucalypt. `v % 3`: 0 a single trunk forking high, a spare crown of blue-green leaf
/// clusters; 1 a leaning tree with a wide, flat crown; 2 a young slim tree. The old kind name `Gum` is kept.
pub fn ghost_gum(v: u32) -> Sprite {
    let seed = v * 7 + 6;
    let tr = ghost();
    let leaf = gumleaf();
    let mut cv = Cv::new(170, 190);
    let (cx, ground) = (85.0f32, 180.0f32);
    let (top, lean, w) = match v % 3 {
        0 => (70.0, 6.0, 5.0),
        1 => (82.0, 28.0, 6.0),
        _ => (60.0, 4.0, 3.2),
    };
    for y in top as i32..ground as i32 {
        let t = (ground - y as f32) / (ground - top);
        let x = cx + lean * t * t;
        let hw = w * (1.0 - t * 0.35);
        for px in (x - hw).floor() as i32..=(x + hw).ceil() as i32 {
            let u = ((px as f32 + 0.5 - x) / hw).clamp(-1.0, 1.0);
            let l =
                0.5 + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.38 + (rnd(px, y / 3, seed) - 0.5) * 0.08;
            cv.set(px, y, tr[tone(l, px, y, 0.3)]);
        }
    }
    let tx = cx + lean;
    // the forks and the crown
    let n = if v % 3 == 2 { 3 } else { 5 };
    for k in 0..n {
        let a = (k as f32 - (n as f32 - 1.0) * 0.5) * 0.55;
        let len = 24.0 + rnd(k, 1, seed) * 18.0;
        let (ex, ey) = (tx + a.sin() * len, top - a.cos() * len * 0.7 + 8.0);
        cv.thick(tx, top + 6.0, ex, ey, 2.6, 1.4, tr[4]);
        lump(&mut cv, ex, ey - 4.0, 16.0, 9.0, &leaf, seed + k as u32, 0.18, 0.0, 0.3);
        lump(&mut cv, ex + 6.0, ey + 4.0, 11.0, 6.0, &leaf, seed + k as u32 + 9, 0.18, 0.0, 0.3);
    }
    cv.rect(70, ground as i32, 30, 1, [110, 90, 66]);
    finish(cv, cx as i32, ground as i32 + 1)
}

/// A pandanus, the screw palm of the coast. `v % 3`: 0 a forked crown of long spiralled leaves on a stilt of prop roots; 1
/// a clump of three small plants; 2 a tall single stem with a heavy crown and a hanging fruit.
pub fn pandanus(v: u32) -> Sprite {
    let seed = v * 13 + 2;
    let bark = ramp6([128, 108, 84]);
    let leaf = ramp6([92, 144, 74]);
    let mut cv = Cv::new(140, 140);
    let crown = |cv: &mut Cv, cx: f32, cy: f32, r: f32, seed: u32| {
        for k in 0..22 {
            let a = k as f32 / 22.0 * TAU;
            let len = r * (0.8 + rnd(k, 1, seed) * 0.4);
            let (ex, ey) = (cx + a.cos() * len, cy + a.sin() * len * 0.6 + if a.sin() > 0.0 { 6.0 } else { 0.0 });
            cv.thick(cx, cy, ex, ey, 1.8, 0.6, leaf[if a.cos() < 0.0 { 4 } else { 2 }]);
        }
        lump(cv, cx, cy, 5.0, 4.0, &leaf, seed, 0.1, 0.0, 0.0);
    };
    let stem = |cv: &mut Cv, x0: f32, x1: f32, ground: f32, top: f32| {
        for y in top as i32..ground as i32 {
            let t = (ground - y as f32) / (ground - top);
            let x = x0 + (x1 - x0) * t;
            let hw = 3.0 + (1.0 - t) * 3.0;
            for px in (x - hw).floor() as i32..=(x + hw).ceil() as i32 {
                let u = ((px as f32 + 0.5 - x) / hw).clamp(-1.0, 1.0);
                let l = 0.4
                    + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.4
                    + if y % 5 == 0 { -0.12 } else { 0.0 };
                cv.set(px, y, bark[tone(l, px, y, 0.4)]);
            }
        }
        for k in -2..=2 {
            cv.line(x0 as i32, (ground - 12.0) as i32, (x0 + k as f32 * 5.0) as i32, ground as i32, bark[2]);
        }
    };
    match v % 3 {
        0 => {
            stem(&mut cv, 70.0, 70.0, 130.0, 60.0);
            crown(&mut cv, 70.0, 54.0, 38.0, seed);
        }
        1 => {
            for (x, top) in [(40.0f32, 96.0f32), (70.0, 84.0), (100.0, 98.0)] {
                stem(&mut cv, x, x, 130.0, top);
                crown(&mut cv, x, top - 6.0, 22.0, seed + x as u32);
            }
        }
        _ => {
            stem(&mut cv, 70.0, 72.0, 130.0, 40.0);
            crown(&mut cv, 72.0, 34.0, 36.0, seed);
            lump(&mut cv, 84.0, 60.0, 6.0, 7.0, &ramp6([226, 128, 50]), seed + 3, 0.1, 0.0, 0.0);
        }
    }
    cv.rect(46, 130, 48, 1, [96, 80, 60]);
    finish(cv, 70, 131)
}
