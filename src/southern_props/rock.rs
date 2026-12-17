use super::*;

/// Paint a dome of weathered red rock between `x0` and `x1` whose top follows `top(x)`, down to the ground line `base`:
/// lit on the left, streaked by vertical rain runnels, banded by faint horizontal bedding, with lichen-dark seams.
fn dome(cv: &mut Cv, x0: i32, x1: i32, base: f32, top: &dyn Fn(f32) -> f32, pal: &Pal, seed: u32) {
    for x in x0..=x1 {
        let u = (x - x0) as f32 / (x1 - x0).max(1) as f32;
        let t0 = top(u);
        for y in t0 as i32..base as i32 {
            let dh = (y as f32 - t0) / (base - t0).max(1.0);
            let slope = (top((u + 0.02).min(1.0)) - top((u - 0.02).max(0.0))) / ((x1 - x0) as f32 * 0.04);
            // a normal from the slope: slopes facing up-left are bright
            let nx = (slope).clamp(-3.0, 3.0) * 0.25;
            let runnel = vnoise(x as f32 * 0.35, y as f32 * 0.03, seed) - 0.5;
            let bed = ((y as f32 * 0.5) + vnoise(x as f32 * 0.02, 0.0, seed + 1) * 6.0).sin() * 0.03;
            let mut l = 0.5 + facing(-nx, 0.5, 0.7) * 0.28 - dh * 0.12 + runnel * 0.22 + bed - (1.0 - dh).powi(6) * 0.0;
            if runnel < -0.38 {
                l -= 0.18;
            }
            cv.set(x, y, pal[tone(l, x, y, 0.35)]);
        }
    }
    // the shadowed foot of the rock
    for x in x0..=x1 {
        for k in 0..3 {
            if let Some(c) = cv.get(x, base as i32 - k) {
                cv.set(x, base as i32 - k, mix(c, [60, 30, 28], 0.18 * (3 - k) as f32 / 3.0));
            }
        }
    }
}

/// A great red rock. `v % 3`: 0 one long dome, steep at the ends with a flat, scored crown; 1 a high dome with a lower
/// shoulder beside it; 2 a group of five rounded domes of different heights standing close together.
pub fn red_monolith(v: u32) -> Sprite {
    let seed = v * 31 + 7;
    let pal = red_rock();
    let mut cv = Cv::new(520, 150);
    let base = 140.0;
    match v % 3 {
        0 => dome(
            &mut cv,
            10,
            500,
            base,
            &|u| {
                28.0 + (1.0 - (1.0 - (u * 2.0 - 1.0).abs().powf(2.4)).max(0.0).powf(0.6)) * 112.0
                    + (u * 17.0).sin() * 1.5
            },
            &pal,
            seed,
        ),
        1 => {
            dome(
                &mut cv,
                10,
                330,
                base,
                &|u| 20.0 + (1.0 - (1.0 - (u * 2.0 - 1.0).powi(2)).max(0.0).sqrt()) * 120.0,
                &pal,
                seed,
            );
            dome(
                &mut cv,
                270,
                500,
                base,
                &|u| 74.0 + (1.0 - (1.0 - (u * 2.0 - 1.0).powi(2)).max(0.0).sqrt()) * 66.0,
                &pal,
                seed + 1,
            );
        }
        _ => {
            for (i, (a, b, h)) in
                [(10, 130, 70.0f32), (110, 250, 118.0), (230, 340, 96.0), (320, 430, 80.0), (400, 510, 56.0)]
                    .into_iter()
                    .enumerate()
            {
                dome(
                    &mut cv,
                    a,
                    b,
                    base,
                    &|u| (base - h) + (1.0 - (1.0 - (u * 2.0 - 1.0).powi(2)).max(0.0).sqrt()) * h,
                    &pal,
                    seed + i as u32,
                );
            }
        }
    }
    // a few dark shrubs clinging at the foot
    let sh = ramp6([88, 108, 70]);
    for i in 0..9 {
        let x = 30.0 + rnd(i, 1, seed) * 460.0;
        lump(&mut cv, x, base - 1.0, 6.0 + rnd(i, 2, seed) * 5.0, 3.0, &sh, seed + i as u32, 0.2, 0.0, 0.3);
    }
    finish(cv, 260, 141)
}

/// A boulder of red rock. `v % 3`: 0 a rounded boulder; 1 a tall split block with a seam; 2 a low flat slab with a smaller
/// stone before it.
pub fn outcrop(v: u32) -> Sprite {
    let seed = v * 13 + 5;
    let pal = red_rock();
    let mut cv = Cv::new(80, 70);
    match v % 3 {
        0 => lump(&mut cv, 40.0, 46.0, 28.0, 20.0, &pal, seed, 0.12, 0.08, 0.35),
        1 => {
            lump(&mut cv, 30.0, 40.0, 16.0, 26.0, &pal, seed, 0.1, 0.08, 0.35);
            lump(&mut cv, 50.0, 46.0, 15.0, 20.0, &pal, seed + 1, 0.1, 0.08, 0.35);
        }
        _ => {
            lump(&mut cv, 36.0, 50.0, 32.0, 12.0, &pal, seed, 0.1, 0.08, 0.35);
            lump(&mut cv, 62.0, 58.0, 9.0, 7.0, &pal, seed + 1, 0.1, 0.08, 0.35);
        }
    }
    cv.rect(10, 66, 60, 1, [90, 50, 40]);
    finish(cv, 40, 67)
}

/// A bough of dry grass: a hummock of spinifex, a dome of fine, sharp, pale spikes radiating from the centre. `v % 3`: 0 a
/// single hummock; 1 a ring that has died back in the middle; 2 two small hummocks.
pub fn spinifex(v: u32) -> Sprite {
    let seed = v * 7 + 3;
    let pal = straw();
    let mut cv = Cv::new(80, 46);
    let tuft = |cv: &mut Cv, cx: f32, cy: f32, r: f32, seed: u32| {
        for i in 0..(r * 3.2) as i32 {
            let a = PI + rnd(i, 1, seed) * PI;
            let len = r * (0.6 + rnd(i, 2, seed) * 0.5);
            let (ex, ey) = (cx + a.cos() * len, cy + a.sin() * len * 0.8);
            cv.line(
                cx as i32,
                cy as i32,
                ex as i32,
                ey as i32,
                pal[if a.cos() < -0.2 {
                    5
                } else if a.cos() > 0.2 {
                    2
                } else {
                    4
                }],
            );
        }
    };
    match v % 3 {
        0 => tuft(&mut cv, 40.0, 40.0, 26.0, seed),
        1 => {
            for k in 0..4 {
                tuft(&mut cv, 18.0 + k as f32 * 15.0, 40.0 - (k % 2) as f32 * 2.0, 15.0, seed + k);
            }
        }
        _ => {
            tuft(&mut cv, 22.0, 40.0, 16.0, seed);
            tuft(&mut cv, 54.0, 41.0, 19.0, seed + 1);
        }
    }
    finish(cv, 40, 42)
}

/// A cathedral termite mound: a tall, fluted spire of ochre earth. `v % 3`: 0 a single spire with a narrow tip; 1 a
/// cluster of three of unequal height; 2 a low broad mound with a ridged crown.
pub fn termite(v: u32) -> Sprite {
    let seed = v * 11 + 9;
    let pal = ochre();
    let mut cv = Cv::new(110, 120);
    let spire = |cv: &mut Cv, cx: f32, base: f32, h: f32, w: f32, seed: u32| {
        for y in (base - h) as i32..base as i32 {
            let t = (base - y as f32) / h;
            let hw = (w * (1.0 - t.powf(1.4)) + 1.5 * (1.0 - t)).max(0.5) * (0.9 + 0.1 * (t * 12.0).sin());
            for px in (cx - hw).floor() as i32..=(cx + hw).ceil() as i32 {
                let u = ((px as f32 + 0.5 - cx) / hw).clamp(-1.0, 1.0);
                let flute = ((px as f32 * 0.9 + seed as f32).sin()) * 0.08;
                let l = 0.46
                    + facing(u * 0.95, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.4
                    + flute
                    + (rnd(px, y, seed) - 0.5) * 0.08;
                cv.set(px, y, pal[tone(l, px, y, 0.4)]);
            }
        }
    };
    match v % 3 {
        0 => spire(&mut cv, 55.0, 112.0, 98.0, 16.0, seed),
        1 => {
            spire(&mut cv, 36.0, 112.0, 64.0, 13.0, seed);
            spire(&mut cv, 62.0, 114.0, 100.0, 15.0, seed + 1);
            spire(&mut cv, 84.0, 112.0, 46.0, 11.0, seed + 2);
        }
        _ => {
            spire(&mut cv, 40.0, 112.0, 40.0, 18.0, seed);
            spire(&mut cv, 66.0, 112.0, 30.0, 16.0, seed + 1);
        }
    }
    cv.rect(18, 112, 74, 1, [110, 70, 40]);
    finish(cv, 55, 113)
}

/// A mound of shells left by generations at the shore: a low heap of white and cream shells over dark earth, with a few
/// whole shells at the foot. `v % 3`: 0 a long low mound; 1 a high heap; 2 two heaps close together.
pub fn shell_midden(v: u32) -> Sprite {
    let seed = v * 17 + 4;
    let earth = ramp6([112, 80, 60]);
    let mut cv = Cv::new(110, 60);
    let heaps: &[(f32, f32, f32, f32)] = match v % 3 {
        0 => &[(55.0, 46.0, 42.0, 12.0)],
        1 => &[(55.0, 46.0, 28.0, 26.0)],
        _ => &[(36.0, 46.0, 24.0, 16.0), (72.0, 48.0, 26.0, 20.0)],
    };
    for (i, &(x, y, rx, ry)) in heaps.iter().enumerate() {
        lump(&mut cv, x, y, rx, ry, &earth, seed + i as u32, 0.05, 0.0, 0.2);
        for k in 0..(rx * ry * 0.25) as i32 {
            let a = rnd(k, 1, seed + i as u32) * TAU;
            let r = rnd(k, 2, seed + i as u32).sqrt();
            let (sx, sy) = (x + a.cos() * r * rx * 0.92, y - ry * 0.1 + a.sin() * r * ry * 0.8);
            if cv.opaque(sx as i32, sy as i32) {
                let c = if (k + a as i32) % 3 == 0 { [250, 244, 230] } else { [226, 214, 190] };
                cv.rect(sx as i32, sy as i32, 2, 1, c);
                cv.set(sx as i32, sy as i32 + 1, [168, 150, 130]);
            }
        }
    }
    cv.rect(12, 56, 86, 1, [96, 70, 54]);
    finish(cv, 55, 57)
}
