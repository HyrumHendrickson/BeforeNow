use super::*;

/// A karst tower: a steep, rounded limestone peak, grey and streaked, clothed in green at the top and wrapped in pale mist
/// at its foot. `v % 3`: 0 one tall tower; 1 two towers side by side; 2 a low rounded hill with a lone pine. Lit on the left.
pub fn karst_peak(v: u32) -> Sprite {
    let seed = v * 31 + 8;
    let mut cv = Cv::new(200, 230);
    let st = ramp6([156, 160, 152]);
    let green = ramp6([84, 130, 82]);
    let tower = |cv: &mut Cv, cx: f32, base: f32, h: f32, w: f32, seed: u32| {
        for y in (base - h) as i32..base as i32 {
            let t = (base - y as f32) / h;
            // a bulging, slightly leaning profile that narrows to a rounded crown
            let prof = (1.0 - t.powf(2.6)).max(0.0).sqrt() * (0.82 + 0.18 * (t * 9.0 + seed as f32).sin());
            let hw = w * prof.max(0.02);
            let lean = (t * 2.2).sin() * 4.0;
            for px in (cx + lean - hw).floor() as i32..=(cx + lean + hw).ceil() as i32 {
                let u = ((px as f32 + 0.5 - cx - lean) / hw.max(1.0)).clamp(-1.0, 1.0);
                let nz = (1.0 - u * u).max(0.0).sqrt();
                let streak = vnoise(px as f32 * 0.5, y as f32 * 0.08, seed) - 0.5;
                let l = 0.42 + facing(u * 0.95, 0.0, nz) * 0.42 + streak * 0.22;
                let mut c = st[tone(l, px, y, 0.35)];
                // green on the crown and in ledges
                if t > 0.8 || (streak > 0.25 && t > 0.3) {
                    c = mix(c, green[tone(l, px, y, 0.3)], if t > 0.8 { 0.75 } else { 0.5 });
                }
                cv.set(px, y, c);
            }
        }
    };
    match v % 3 {
        0 => tower(&mut cv, 100.0, 215.0, 196.0, 40.0, seed),
        1 => {
            tower(&mut cv, 70.0, 215.0, 150.0, 34.0, seed);
            tower(&mut cv, 128.0, 215.0, 200.0, 36.0, seed + 5);
        }
        _ => {
            tower(&mut cv, 100.0, 215.0, 110.0, 66.0, seed);
            // a lone pine on the top
            cv.rect(98, 94, 3, 12, [96, 66, 46]);
            lump(&mut cv, 99.0, 90.0, 12.0, 5.0, &green, seed + 9, 0.1, 0.0, 0.2);
        }
    }
    // the mist at the foot: a soft pale band, dithered so it blends
    for y in 190..222 {
        for x in 10..190 {
            let t = (y - 190) as f32 / 32.0;
            if let Some(c) = cv.get(x, y) {
                if rnd(x, y, seed + 3) < t * 0.7 {
                    cv.set(x, y, mix(c, [232, 238, 238], 0.5 * t));
                }
            }
        }
    }
    cv.rect(50, 216, 100, 1, [84, 100, 84]);
    finish(cv, 100, 217)
}

/// A bamboo grove. `v % 3`: 0 a dense stand of tall green culms with nodes and fine leaf tufts; 1 a slender clump of
/// yellow-green culms leaning a little, with young shoots at its foot; 2 a low clump of dwarf bamboo, thick leaves in layers.
pub fn bamboo_stand(v: u32) -> Sprite {
    let seed = v * 11 + 3;
    let mut cv = Cv::new(110, 160);
    let g = if v % 3 == 1 { ramp6([142, 168, 70]) } else { ramp6([78, 150, 90]) };
    let leaf = ramp6([62, 134, 74]);
    let (count, h0, spread) = match v % 3 {
        0 => (11, 120.0f32, 36.0f32),
        1 => (6, 130.0, 24.0),
        _ => (9, 52.0, 34.0),
    };
    for i in 0..count {
        let x = 55.0 + (rnd(i, 1, seed) - 0.5) * 2.0 * spread;
        let h = h0 * (0.7 + rnd(i, 2, seed) * 0.3);
        let lean = (rnd(i, 3, seed) - 0.5) * if v % 3 == 1 { 20.0 } else { 8.0 };
        for k in 0..h as i32 {
            let t = k as f32 / h;
            let px = x + lean * t * t;
            let node = k % 14 == 0;
            let c = if node {
                g[1]
            } else if i % 2 == 0 {
                g[3]
            } else {
                g[4]
            };
            cv.set(px as i32, 150 - k, c);
            cv.set(px as i32 + 1, 150 - k, g[if node { 1 } else { 2 }]);
        }
        // leaf tufts toward the top
        let (tx, ty) = (x + lean, 150.0 - h);
        for j in 0..(if v % 3 == 2 { 9 } else { 6 }) {
            let a = rnd(i, 10 + j, seed) * TAU;
            let r = 6.0 + rnd(i, 20 + j, seed) * 8.0;
            let (lx, ly) = (tx + a.cos() * r, ty + 14.0 * rnd(i, 30 + j, seed) + a.sin() * r * 0.4);
            cv.line(
                lx as i32,
                ly as i32,
                (lx + a.cos() * 5.0) as i32,
                (ly + 3.0) as i32,
                leaf[if a.cos() < 0.0 { 4 } else { 2 }],
            );
            cv.line(lx as i32, ly as i32, (lx - a.cos() * 3.0) as i32, (ly + 4.0) as i32, leaf[3]);
        }
    }
    if v % 3 == 1 {
        for dx in [-22.0f32, -8.0, 14.0, 26.0] {
            let (sx, sy) = (55.0 + dx, 150);
            cv.rect(sx as i32, sy - 8, 3, 8, [178, 164, 110]);
            cv.set(sx as i32 + 1, sy - 9, [128, 150, 80]);
        }
    }
    cv.rect(18, 150, 74, 1, [70, 100, 64]);
    finish(cv, 55, 151)
}

/// A flowering tree of the courts. `v % 3`: 0 a plum in pink blossom, gnarled, with petals falling; 1 a white plum; 2 an
/// old pine with a flat, layered crown of dark needles.
pub fn plum_tree(v: u32) -> Sprite {
    let seed = v * 13 + 7;
    let mut cv = Cv::new(160, 160);
    let bark = ramp6([98, 76, 64]);
    let (cx, ground) = (80.0f32, 150.0f32);
    let pal = match v % 3 {
        0 => ramp6([240, 160, 190]),
        1 => ramp6([246, 244, 238]),
        _ => ramp6([58, 112, 74]),
    };
    let twist = if v % 3 == 2 { 6.0 } else { 14.0 };
    for y in 60..ground as i32 {
        let t = (ground - y as f32) / (ground - 60.0);
        let x = cx + (t * 5.0).sin() * twist * t;
        let hw = 4.0 * (1.0 - t * 0.5);
        for px in (x - hw).floor() as i32..=(x + hw).ceil() as i32 {
            let u = ((px as f32 + 0.5 - x) / hw).clamp(-1.0, 1.0);
            let l = 0.4 + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.4 + (rnd(px, y, seed) - 0.5) * 0.1;
            cv.set(px, y, bark[tone(l, px, y, 0.4)]);
        }
    }
    let top = cx + (1.0f32 * 5.0).sin() * twist;
    let blobs: &[(f32, f32, f32, f32)] = if v % 3 == 2 {
        &[(-34.0, 62.0, 26.0, 7.0), (22.0, 52.0, 30.0, 7.0), (-8.0, 40.0, 24.0, 6.0), (14.0, 74.0, 22.0, 6.0)]
    } else {
        &[
            (-26.0, 52.0, 20.0, 15.0),
            (22.0, 48.0, 22.0, 16.0),
            (0.0, 30.0, 24.0, 17.0),
            (-12.0, 70.0, 16.0, 11.0),
            (26.0, 72.0, 15.0, 11.0),
        ]
    };
    for (i, &(dx, y, rx, ry)) in blobs.iter().enumerate() {
        lump(&mut cv, top + dx, y, rx, ry, &pal, seed + i as u32, 0.12, 0.06, 0.25);
        if v % 3 == 2 {
            for k in 0..9 {
                cv.set(
                    (top + dx - rx * 0.6 + rnd(k, i as i32, seed) * rx * 1.2) as i32,
                    (y + ry * 0.7) as i32 + (k % 3),
                    pal[0],
                );
            }
        }
    }
    if v % 3 != 2 {
        // petals in the air and on the ground
        for i in 0..14 {
            let (px, py) = (cx - 40.0 + rnd(i, 1, seed) * 80.0, 84.0 + rnd(i, 2, seed) * 64.0);
            cv.set(px as i32, py as i32, pal[1]);
        }
    }
    cv.rect(cx as i32 - 10, ground as i32, 20, 1, bark[1]);
    finish(cv, cx as i32, ground as i32 + 1)
}

/// A lantern on a post, for roads and courts. `v % 3`: 0 a red palace lantern on a lacquered post with tassels; 1 a stone
/// lamp with a pierced box and a roofed cap; 2 a pair of lanterns on a crossbar. Lamplight is a soft warm glow.
pub fn palace_lantern(v: u32) -> Sprite {
    let seed = v * 5 + 1;
    let mut cv = Cv::new(60, 110);
    let (red, tim, st) = (vermilion(), timber(), ramp6([170, 170, 162]));
    let lamp = |cv: &mut Cv, x: f32, y: f32| {
        lump(cv, x, y, 7.0, 8.0, &red, seed, 0.06, 0.04, 0.0);
        cv.rect(x as i32 - 4, y as i32 - 9, 9, 2, [236, 190, 70]);
        cv.rect(x as i32 - 4, y as i32 + 8, 9, 2, [236, 190, 70]);
        cv.rect(x as i32 - 1, y as i32 - 3, 3, 6, [250, 220, 130]);
        cv.line(x as i32, y as i32 + 10, x as i32, y as i32 + 17, [236, 190, 70]);
    };
    match v % 3 {
        0 => {
            cv.rect(28, 40, 4, 66, tim[3]);
            cv.rect(28, 40, 1, 66, tim[5]);
            cv.rect(24, 100, 12, 6, st[3]);
            lamp(&mut cv, 30.0, 32.0);
        }
        1 => {
            cv.rect(24, 96, 14, 10, st[3]);
            cv.rect(26, 56, 10, 40, st[4]);
            cv.rect(26, 56, 2, 40, st[5]);
            cv.rect(22, 40, 18, 18, st[3]);
            cv.rect(25, 44, 12, 10, [250, 214, 120]);
            cv.rect(25, 44, 12, 1, st[1]);
            cv.rect(30, 44, 1, 10, st[1]);
            for k in 0..8 {
                cv.rect(18 + k, 34 + k / 2 + 1 - 4 + 4 - k / 2, 1, 1, st[2]);
            }
            cv.rect(20, 32, 22, 8, st[4]);
            cv.rect(20, 32, 22, 2, st[5]);
            cv.rect(28, 28, 5, 4, st[3]);
        }
        _ => {
            cv.rect(28, 30, 4, 76, tim[3]);
            cv.rect(28, 30, 1, 76, tim[5]);
            cv.rect(8, 30, 44, 3, tim[4]);
            cv.rect(24, 100, 12, 6, st[3]);
            lamp(&mut cv, 12.0, 44.0);
            lamp(&mut cv, 48.0, 44.0);
        }
    }
    finish(cv, 30, 107)
}

/// A hull for the junk: `x0..x1` bow to stern, planked, with the bow rising to a blunt, square snout and the stern to a
/// high poop. The waterline is at `y`.
fn junk_hull(cv: &mut Cv, x0: f32, x1: f32, y: f32, pal: &Pal, seed: u32) {
    for xi in x0 as i32..=x1 as i32 {
        let t = (xi as f32 - x0) / (x1 - x0);
        let rise = (1.0 - t).powi(3) * 8.0 + t.powi(3) * 16.0;
        let top = y - 14.0 - rise;
        let bot = y + 8.0 - (2.0 * t - 1.0).powi(4) * 6.0;
        for yi in top as i32..=bot as i32 {
            let f = (yi as f32 - top) / (bot - top).max(1.0);
            let plank = ((yi as f32 - top) / 3.0).floor();
            let mut l = 0.6 - f * 0.34 + (rnd(plank as i32, xi / 9, seed) - 0.5) * 0.08;
            if (yi as f32 - top) % 3.0 < 1.0 {
                l -= 0.07;
            }
            if yi == top as i32 {
                l += 0.16;
            }
            cv.set(xi, yi, pal[tone(l, xi, yi, 0.3)]);
        }
    }
}

/// A boat. `v % 3`: 0 a junk with three battened sails of tan matting on bamboo masts and a high stern; 1 a small
/// sampan with a woven awning; 2 a bamboo raft with a lashed deck, a pole and a heap of nets. The bow is on the left.
pub fn junk(v: u32) -> Sprite {
    let seed = v * 17 + 2;
    let mut cv = Cv::new(220, 150);
    let (wood, mat) = (ramp6([122, 76, 50]), ramp6([212, 160, 96]));
    let y = 112.0;
    match v % 3 {
        0 => {
            junk_hull(&mut cv, 30.0, 196.0, y, &wood, seed);
            for (x, h) in [(70.0f32, 82.0f32), (108.0, 100.0), (146.0, 86.0)] {
                cv.rect(x as i32, (y - 14.0 - h) as i32, 2, h as i32 + 8, [96, 66, 44]);
                // the sail: panels between horizontal battens, belly curving aft
                for k in 0..(h / 9.0) as i32 {
                    let yy = (y - 20.0 - k as f32 * 9.0) as i32;
                    for yo in 1..9 {
                        let w = 26.0 + (k as f32 * 0.5);
                        for xi in 0..w as i32 {
                            let l = 0.62 - xi as f32 / w * 0.2 + ((k + yo) % 3) as f32 * 0.01;
                            cv.set(x as i32 + 2 + xi, yy - yo, mat[tone(l, xi, yy - yo, 0.3)]);
                        }
                    }
                    cv.rect(x as i32 + 2, yy, (26.0 + k as f32 * 0.5) as i32, 1, [96, 66, 44]);
                }
            }
            cv.rect(166, (y - 36.0) as i32, 30, 14, wood[3]);
            cv.rect(166, (y - 36.0) as i32, 30, 2, wood[5]);
            cv.set(40, (y - 24.0) as i32, [196, 52, 44]);
        }
        1 => {
            junk_hull(&mut cv, 60.0, 164.0, y, &wood, seed);
            cv.poly_with(&[(86.0, y - 16.0), (140.0, y - 16.0), (132.0, y - 38.0), (94.0, y - 38.0)], |px, py| {
                mat[tone(0.56 + ((px / 2) % 2) as f32 * 0.05, px, py, 0.3)]
            });
            cv.rect(86, y as i32 - 17, 54, 2, mat[2]);
        }
        _ => {
            for i in 0..9 {
                let x = 44 + i * 14;
                for k in 0..10 {
                    cv.rect(x + k % 2, y as i32 - 6 + k, 12, 1, ramp6([176, 190, 90])[if k < 2 { 5 } else { 3 }]);
                }
                cv.rect(x, y as i32 - 6, 12, 10, ramp6([176, 190, 90])[3]);
                cv.rect(x, y as i32 - 6, 12, 1, ramp6([176, 190, 90])[5]);
                cv.rect(x + 11, y as i32 - 6, 1, 10, ramp6([176, 190, 90])[1]);
            }
            cv.rect(60, y as i32 - 3, 110, 1, [96, 66, 44]);
            cv.line(176, y as i32 - 4, 196, y as i32 - 70, [120, 90, 56]);
            lump(&mut cv, 90.0, y - 10.0, 14.0, 5.0, &ramp6([190, 190, 170]), seed + 4, 0.2, 0.0, 0.0);
        }
    }
    cv.rect(40, y as i32 + 12, 140, 1, [30, 58, 74]);
    finish(cv, 110, y as i32 + 10)
}
