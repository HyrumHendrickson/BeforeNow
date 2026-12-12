use super::*;

/// A palm frond: a curved rib from (`x`, `y`) that leaves at `ang` and droops under its own weight, thick with leaflets
/// that hang from both sides. Lit on the upper side.
fn frond(cv: &mut Cv, x: f32, y: f32, ang: f32, len: f32, droop: f32, pal: &Pal) {
    let n = len as i32;
    let (mut px, mut py) = (x, y);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let a = ang + droop * t * t * if ang.cos() < 0.0 { -1.0 } else { 1.0 };
        px += a.cos();
        py += a.sin() + t * droop * 0.9;
        cv.set(px as i32, py as i32, pal[4]);
        if i % 2 == 0 && t > 0.1 {
            let l = (1.0 - t) * 4.0 + 2.0;
            for k in 1..=l as i32 {
                let sh = if k > 2 { 2 } else { 3 };
                cv.set(px as i32 - k / 2, py as i32 + k, pal[sh]);
                cv.set(px as i32 + k / 2, py as i32 + k - 1, pal[sh - 1]);
            }
        }
    }
}

/// A palm. `v % 3`: 0 a tall date palm with scarred trunk, a crown of drooping fronds and a hanging cluster of dates; 1 a
/// doum palm whose trunk forks in two, each limb with a fan of fronds; 2 a young palm, low and broad, with a few fronds.
pub fn date_palm(v: u32) -> Sprite {
    let seed = v * 13 + 5;
    let mut cv = Cv::new(140, 150);
    let (cx, ground) = (70.0, 142.0);
    let bark = ramp6([142, 110, 84]);
    let leaf = ramp6([66, 126, 70]);
    let trunk = |cv: &mut Cv, x0: f32, x1: f32, top: f32, w: f32| {
        for y in top as i32..ground as i32 {
            let t = (y as f32 - top) / (ground - top);
            let x = x0 + (x1 - x0) * (1.0 - t) + (t * 3.0).sin() * 0.0;
            let hw = w * (0.8 + 0.3 * t);
            for px in (x - hw).floor() as i32..=(x + hw).ceil() as i32 {
                let u = ((px as f32 + 0.5 - x) / hw).clamp(-1.0, 1.0);
                let nz = (1.0 - u * u).max(0.0).sqrt();
                let mut l = 0.42 + facing(u * 0.9, 0.0, nz) * 0.4;
                if (y % 4) < 1 {
                    l -= 0.14;
                }
                cv.set(px, y, bark[tone(l, px, y, 0.4)]);
            }
        }
    };
    match v % 3 {
        0 => {
            trunk(&mut cv, cx + 4.0, cx - 2.0, 40.0, 4.0);
            for (i, a) in [-3.0f32, -2.6, -2.2, -1.2, -0.7, -0.3, -1.9, -1.45].into_iter().enumerate() {
                frond(&mut cv, cx - 2.0, 42.0, a, 34.0 - (i % 3) as f32 * 3.0, 1.6, &leaf);
            }
            for (dx, dy) in [(-6.0, 6.0), (2.0, 7.0)] {
                lump(
                    &mut cv,
                    cx - 2.0 + dx,
                    46.0 + dy,
                    3.0,
                    4.0,
                    &ramp6([200, 110, 50]),
                    seed + dy as u32,
                    0.1,
                    0.0,
                    0.0,
                );
            }
        }
        1 => {
            trunk(&mut cv, cx, cx - 16.0, 70.0, 3.0);
            trunk(&mut cv, cx, cx + 18.0, 66.0, 3.0);
            for (bx, by) in [(cx - 16.0, 70.0), (cx + 18.0, 66.0)] {
                for (i, a) in [-2.9f32, -2.2, -1.57, -0.9, -0.2].into_iter().enumerate() {
                    frond(&mut cv, bx, by, a, 22.0, 1.0, &leaf);
                    let _ = i;
                }
            }
        }
        _ => {
            trunk(&mut cv, cx + 2.0, cx, 100.0, 3.5);
            for a in [-3.0f32, -2.4, -1.75, -1.1, -0.5, -0.1] {
                frond(&mut cv, cx, 102.0, a, 28.0, 1.9, &leaf);
            }
        }
    }
    cv.rect(cx as i32 - 8, ground as i32, 16, 1, bark[1]);
    finish(cv, cx as i32, ground as i32 + 1)
}

/// Plants of the river margin. `v % 3`: 0 a clump of papyrus, tall triangular stems each topped with a starburst umbel;
/// 1 blue lotus, flat round leaves floating and a few blue flowers on stems; 2 bulrushes, slender blades with brown
/// cattail heads. They have no footprint: the hero wades through.
pub fn papyrus_stand(v: u32) -> Sprite {
    let seed = v * 7 + 4;
    let mut cv = Cv::new(90, 100);
    let g = ramp6([92, 150, 70]);
    match v % 3 {
        0 => {
            for i in 0..12 {
                let x = 20.0 + rnd(i, 1, seed) * 50.0;
                let h = 50.0 + rnd(i, 2, seed) * 30.0;
                let lean = (rnd(i, 3, seed) - 0.5) * 8.0;
                for k in 0..h as i32 {
                    let t = k as f32 / h;
                    cv.set((x + lean * t) as i32, 92 - k, g[if i % 2 == 0 { 3 } else { 2 }]);
                    cv.set((x + lean * t) as i32 + 1, 92 - k, g[1]);
                }
                let (tx, ty) = (x + lean, 92.0 - h);
                for j in 0..9 {
                    let a = j as f32 / 9.0 * PI + PI;
                    cv.line(tx as i32, ty as i32, (tx + a.cos() * 9.0) as i32, (ty + a.sin() * 6.0 + 5.0) as i32, g[4]);
                }
            }
        }
        1 => {
            for i in 0..7 {
                let (x, y) = (14.0 + rnd(i, 1, seed) * 60.0, 70.0 + rnd(i, 2, seed) * 18.0);
                lump(&mut cv, x, y, 9.0, 3.6, &g, seed + i as u32, 0.06, 0.0, 0.1);
            }
            for i in 0..3 {
                let (x, y) = (22.0 + i as f32 * 22.0, 66.0 + (i % 2) as f32 * 8.0);
                cv.line(x as i32, y as i32, x as i32, y as i32 - 12, g[2]);
                for k in 0..5 {
                    let a = k as f32 / 5.0 * PI + PI;
                    cv.line(
                        x as i32,
                        y as i32 - 12,
                        (x + a.cos() * 4.0) as i32,
                        (y - 12.0 + a.sin() * 4.0) as i32,
                        [96, 140, 232],
                    );
                }
                cv.set(x as i32, y as i32 - 13, [250, 230, 120]);
            }
        }
        _ => {
            for i in 0..16 {
                let x = 16.0 + rnd(i, 1, seed) * 56.0;
                let h = 34.0 + rnd(i, 2, seed) * 30.0;
                let lean = (rnd(i, 3, seed) - 0.5) * 10.0;
                for k in 0..h as i32 {
                    let t = k as f32 / h;
                    cv.set((x + lean * t * t) as i32, 92 - k, g[if i % 3 == 0 { 4 } else { 3 }]);
                }
                if i % 3 == 0 {
                    cv.rect((x + lean) as i32 - 1, 92 - h as i32 + 2, 3, 8, [122, 78, 52]);
                    cv.set((x + lean) as i32 - 1, 92 - h as i32 + 2, [170, 120, 84]);
                }
            }
        }
    }
    cv.rect(10, 92, 70, 1, [64, 80, 56]);
    finish(cv, 45, 93)
}
