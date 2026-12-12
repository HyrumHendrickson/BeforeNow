use super::*;

/// A limb: a lit cylinder that follows a quadratic curve from `a` through `b` to `c`, `w0` wide at the start and `w1` at
/// the end, with bark furrows along it and a darker side where it is in the shade of the crown.
fn limb(cv: &mut Cv, a: (f32, f32), b: (f32, f32), c: (f32, f32), w0: f32, w1: f32, pal: &Pal, seed: u32) {
    let n = 40;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let (x, y) = (
            (1.0 - t) * (1.0 - t) * a.0 + 2.0 * t * (1.0 - t) * b.0 + t * t * c.0,
            (1.0 - t) * (1.0 - t) * a.1 + 2.0 * t * (1.0 - t) * b.1 + t * t * c.1,
        );
        let r = (w0 + (w1 - w0) * t) * 0.5;
        for py in (y - r).floor() as i32..=(y + r).ceil() as i32 {
            for px in (x - r).floor() as i32..=(x + r).ceil() as i32 {
                let (dx, dy) = (px as f32 + 0.5 - x, py as f32 + 0.5 - y);
                let q = (dx * dx + dy * dy).sqrt() / r;
                if q > 1.0 {
                    continue;
                }
                let u = dx / r;
                let nz = (1.0 - u * u).max(0.0).sqrt();
                let furrow = vnoise(px as f32 * 0.8 + t * 9.0, py as f32 * 0.25, seed) - 0.5;
                let l = 0.40 + facing(u * 0.9, 0.0, nz) * 0.40 + furrow * 0.34;
                cv.set(px, py, pal[tone(l, px, py, 0.4)]);
            }
        }
    }
}

/// An olive tree. `v % 4`: 0 a broad old tree whose trunk has split into three twisting stems round a hollow, 1 a
/// younger upright tree with a round crown, 2 a leaning tree propped on a stone wall's footing with a low spreading crown,
/// 3 a very old trunk twisted like a rope with only a few leafy limbs. Silver-green crowns of lit lumps, the undersides
/// of the leaves pale where the light catches them.
pub fn olive_tree(v: u32) -> Sprite {
    let m = v % 4;
    let seed = v * 11 + 5;
    let mut cv = Cv::new(130, 130);
    let bark = ramp6([128, 104, 90]);
    let dark = ramp6([84, 108, 86]);
    let silver = ramp6([168, 188, 164]);
    let sage = ramp6([120, 146, 114]);
    let cx = 62.0f32;
    let ground = 124.0f32;
    // the trunk and limbs
    let (spread, height): (f32, f32) = match m {
        0 => (52.0, 70.0),
        1 => (36.0, 88.0),
        2 => (58.0, 62.0),
        _ => (44.0, 74.0),
    };
    match m {
        0 => {
            // three stems from a gnarled root, hollow between them
            limb(
                &mut cv,
                (cx - 8.0, ground),
                (cx - 16.0, ground - 20.0),
                (cx - 22.0, ground - 40.0),
                11.0,
                6.0,
                &bark,
                seed,
            );
            limb(
                &mut cv,
                (cx + 8.0, ground),
                (cx + 14.0, ground - 22.0),
                (cx + 24.0, ground - 38.0),
                11.0,
                6.0,
                &bark,
                seed + 1,
            );
            limb(
                &mut cv,
                (cx, ground - 2.0),
                (cx + 4.0, ground - 30.0),
                (cx - 2.0, ground - 48.0),
                10.0,
                6.0,
                &bark,
                seed + 2,
            );
        }
        1 => {
            limb(&mut cv, (cx, ground), (cx - 4.0, ground - 26.0), (cx + 1.0, ground - 50.0), 9.0, 5.0, &bark, seed);
            limb(
                &mut cv,
                (cx, ground - 32.0),
                (cx + 12.0, ground - 46.0),
                (cx + 20.0, ground - 58.0),
                4.0,
                2.5,
                &bark,
                seed + 3,
            );
            limb(
                &mut cv,
                (cx, ground - 36.0),
                (cx - 12.0, ground - 48.0),
                (cx - 18.0, ground - 60.0),
                4.0,
                2.5,
                &bark,
                seed + 4,
            );
        }
        2 => {
            limb(
                &mut cv,
                (cx - 16.0, ground),
                (cx - 4.0, ground - 20.0),
                (cx + 14.0, ground - 30.0),
                10.0,
                5.0,
                &bark,
                seed,
            );
            limb(
                &mut cv,
                (cx + 2.0, ground - 22.0),
                (cx + 22.0, ground - 36.0),
                (cx + 34.0, ground - 34.0),
                5.0,
                3.0,
                &bark,
                seed + 5,
            );
            limb(
                &mut cv,
                (cx + 4.0, ground - 24.0),
                (cx - 10.0, ground - 40.0),
                (cx - 24.0, ground - 42.0),
                5.0,
                3.0,
                &bark,
                seed + 6,
            );
        }
        _ => {
            // a twisted rope of bark: two strands wound round each other
            for k in 0..2 {
                let s = if k == 0 { 1.0 } else { -1.0 };
                limb(
                    &mut cv,
                    (cx + s * 6.0, ground),
                    (cx - s * 10.0, ground - 22.0),
                    (cx + s * 8.0, ground - 44.0),
                    8.0,
                    5.0,
                    &bark,
                    seed + k,
                );
            }
            limb(
                &mut cv,
                (cx + 6.0, ground - 40.0),
                (cx + 18.0, ground - 54.0),
                (cx + 24.0, ground - 62.0),
                4.0,
                2.5,
                &bark,
                seed + 7,
            );
            limb(
                &mut cv,
                (cx - 6.0, ground - 44.0),
                (cx - 16.0, ground - 56.0),
                (cx - 26.0, ground - 60.0),
                4.0,
                2.5,
                &bark,
                seed + 8,
            );
        }
    }
    // earth knots at the foot
    for k in 0..4 {
        let x = cx + (k as f32 - 1.5) * 9.0;
        lump(&mut cv, x, ground, 5.0, 2.0, &bark, seed + k as u32, 0.1, -0.1, 0.0);
    }
    // the crown: lumps in layers, back ones dark sage, middle silver-green, the lit tops pale silver
    let top = ground - height;
    let lumps = [
        (0.0f32, 0.0f32, 1.0f32),
        (-0.55, 0.15, 0.8),
        (0.55, 0.18, 0.82),
        (-0.28, -0.35, 0.74),
        (0.3, -0.38, 0.72),
        (0.0, -0.7, 0.55),
    ];
    let thin = m == 3;
    for (i, &(lx, ly, k)) in lumps.iter().enumerate() {
        if thin && i % 2 == 1 {
            continue;
        }
        let (x, y) = (cx + lx * spread * 0.62, top + 20.0 + ly * 26.0);
        let pal = if ly > 0.1 {
            &dark
        } else if ly < -0.3 {
            &silver
        } else {
            &sage
        };
        let (rx, ry) = (spread * 0.36 * k, 12.5 * k + if m == 1 { 4.0 } else { 0.0 });
        lump(&mut cv, x, y, rx, ry, pal, seed + 20 + i as u32, 0.26, if ly < -0.3 { 0.1 } else { 0.0 }, 0.4);
    }
    // wisps of pale leaf catching the light along the top of the crown, and thin twigs showing through below
    for i in 0..26 {
        let (x, y) = (cx + (rnd(i, 3, seed) - 0.5) * spread * 1.1, top + 8.0 + rnd(i, 4, seed) * 22.0);
        cv.rect(x as i32, y as i32, 2, 1, [196, 214, 188]);
        cv.set(x as i32 + 1, y as i32 - 1, [214, 228, 206]);
    }
    // a few olives in the fruiting trees, and glints of silver leaf under the light
    if m == 0 || m == 2 {
        for i in 0..8 {
            let (x, y) = (cx + (rnd(i, 1, seed) - 0.5) * spread * 1.3, top + 22.0 + rnd(i, 2, seed) * 24.0);
            cv.set(x as i32, y as i32, [52, 52, 70]);
        }
    }
    finish(cv, cx as i32, ground as i32)
}
