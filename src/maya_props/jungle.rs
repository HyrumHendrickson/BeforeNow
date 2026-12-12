use super::*;

/// A carved stela. `v % 3`: 0 a tall slab with a ruler in relief, a great headdress and a staff; 1 a column of glyph
/// blocks, square, with a worn cap; 2 a round altar disc on a drum, scored with a ring of signs.
pub fn stela(v: u32) -> Sprite {
    let seed = v * 7 + 3;
    let ls = limestone();
    let mut s = Sc::new(80, 120, 40, 108);
    s.block((-12.0, 12.0), (-4.0, 12.0), (0.0, 3.0), &mossy(), Skin::Slabs(8.0, 4.0), seed);
    match v % 3 {
        0 => {
            s.block((-9.0, 9.0), (0.0, 5.0), (3.0, 78.0), &ls, Skin::Polished, seed + 1);
            for (i, (x, z, w, h)) in [
                (0.0f32, 66.0f32, 5.0f32, 8.0f32),
                (0.0, 56.0, 3.0, 8.0),
                (0.0, 38.0, 4.0, 18.0),
                (-3.0, 24.0, 2.0, 12.0),
            ]
            .into_iter()
            .enumerate()
            {
                s.front(
                    x - w,
                    x + w,
                    z,
                    z + h,
                    0.0,
                    &ramp6([140, 134, 112]),
                    Skin::Polished,
                    0.35,
                    seed + 2 + i as u32,
                );
            }
        }
        1 => {
            s.block((-8.0, 8.0), (0.0, 8.0), (3.0, 70.0), &ls, Skin::Polished, seed + 1);
            for k in 0..8 {
                let z = 8.0 + k as f32 * 8.0;
                s.front(-5.0, 5.0, z, z + 5.0, 0.0, &ramp6([140, 134, 112]), Skin::Polished, 0.38, seed + 3 + k);
            }
        }
        _ => {
            s.drum(0.0, 6.0, 14.0, 6.0, 3.0, 20.0, &ls, Skin::Polished, seed + 1);
            s.drum(0.0, 6.0, 20.0, 8.0, 20.0, 26.0, &ls, Skin::Polished, seed + 2);
            let (cx, cy) = s.p(0.0, 6.0, 26.0);
            for a in 0..12 {
                let t = a as f32 / 12.0 * TAU;
                s.cv.rect((cx + t.cos() * 13.0) as i32, (cy + t.sin() * 5.0) as i32, 2, 2, [130, 124, 104]);
            }
        }
    }
    s.finish()
}

/// Paint a buttressed trunk with `cx` the centre at the ground, `h` tall, `w` wide at the foot flaring into winged roots.
fn buttress(cv: &mut Cv, cx: f32, ground: f32, h: f32, w: f32, seed: u32) {
    let bark = ramp6([128, 120, 106]);
    for y in (ground - h) as i32..ground as i32 {
        let t = (ground - y as f32) / h;
        let flare = (1.0 - t * 6.0).max(0.0).powi(2) * w * 1.1;
        let hw = w * 0.5 * (1.0 - 0.15 * t) + flare;
        for px in (cx - hw).floor() as i32..=(cx + hw).ceil() as i32 {
            let u = ((px as f32 + 0.5 - cx) / hw).clamp(-1.0, 1.0);
            let ridge = ((u * 5.0).sin() * 0.06) * (1.0 - t);
            let l = 0.44
                + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.4
                + ridge
                + (rnd(px, y / 3, seed) - 0.5) * 0.08;
            cv.set(px, y, bark[tone(l, px, y, 0.4)]);
        }
    }
}

/// A great ceiba, the sacred tree. `v % 3`: 0 a vast crown on winged buttress roots with long hanging vines; 1 a younger tree
/// with a rounder crown; 2 an old tree hung with bromeliads and with a thin crown. Tall.
pub fn ceiba(v: u32) -> Sprite {
    let seed = v * 19 + 5;
    let leaf = ramp6([52, 128, 62]);
    let mut cv = Cv::new(220, 240);
    let (cx, ground) = (110.0f32, 230.0f32);
    let (h, w, rx) = match v % 3 {
        0 => (150.0, 18.0, 84.0),
        1 => (110.0, 14.0, 62.0),
        _ => (140.0, 17.0, 66.0),
    };
    buttress(&mut cv, cx, ground, h, w, seed);
    let top = ground - h;
    let crown: &[(f32, f32, f32, f32)] = &[
        (-0.55, 0.1, 0.5, 0.7),
        (0.5, 0.05, 0.55, 0.75),
        (0.0, -0.2, 0.7, 0.8),
        (-0.3, 0.3, 0.4, 0.5),
        (0.35, 0.3, 0.45, 0.5),
    ];
    for (i, &(dx, dy, sx, sy)) in crown.iter().enumerate() {
        let (px, py) = (cx + dx * rx, top + dy * rx * 0.8);
        lump(&mut cv, px, py, sx * rx * 0.8, sy * rx * 0.5, &leaf, seed + i as u32, 0.16, 0.06, 0.3);
    }
    // hanging vines
    for i in 0..(if v % 3 == 0 { 18 } else { 8 }) {
        let x = cx - rx * 0.8 + rnd(i, 1, seed) * rx * 1.6;
        let y0 = top + rx * 0.2;
        let len = 24.0 + rnd(i, 2, seed) * 56.0;
        for k in 0..len as i32 {
            let sway = ((k as f32) * 0.2 + i as f32).sin() * 1.2;
            if cv.opaque(x as i32, y0 as i32 - 2) || k > 4 {
                cv.set((x + sway) as i32, y0 as i32 + k, leaf[if k % 7 == 0 { 4 } else { 2 }]);
            }
        }
    }
    if v % 3 == 2 {
        for i in 0..7 {
            let (px, py) = (cx - 40.0 + rnd(i, 3, seed) * 80.0, top + 6.0 + rnd(i, 4, seed) * 30.0);
            cv.rect(px as i32, py as i32, 5, 3, [210, 60, 50]);
            cv.set(px as i32 + 2, py as i32 - 1, [240, 190, 70]);
        }
    }
    cv.rect(cx as i32 - 24, ground as i32, 48, 1, [60, 70, 50]);
    finish(cv, cx as i32, ground as i32 + 1)
}

/// A cohune palm: a tall, straight trunk with a crown of huge arching fronds. `v % 3`: 0 tall; 1 a young palm with a low
/// crown; 2 two palms together.
pub fn cohune_palm(v: u32) -> Sprite {
    let seed = v * 13 + 7;
    let (bark, leaf) = (ramp6([138, 112, 84]), ramp6([56, 134, 66]));
    let mut cv = Cv::new(150, 160);
    let one = |cv: &mut Cv, x: f32, ground: f32, h: f32, r: f32, seed: u32| {
        for y in (ground - h) as i32..ground as i32 {
            for px in (x - 3.0) as i32..=(x + 3.0) as i32 {
                let u = (px as f32 + 0.5 - x) / 3.0;
                let mut l = 0.42 + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.4;
                if y % 6 == 0 {
                    l -= 0.12;
                }
                cv.set(px, y, bark[tone(l, px, y, 0.4)]);
            }
        }
        let top = ground - h;
        for k in 0..9 {
            let a = -PI + k as f32 / 8.0 * PI;
            let (ex, ey) = (x + a.cos() * r, top + a.sin() * r * 0.5 + r * 0.35 * a.cos().abs());
            cv.thick(x, top, ex, ey - r * 0.2, 2.2, 1.0, leaf[if a.cos() < 0.0 { 4 } else { 2 }]);
            // leaflets hang from the rib
            for j in 1..6 {
                let t = j as f32 / 6.0;
                let (lx, ly) = (x + (ex - x) * t, top + (ey - r * 0.2 - top) * t);
                cv.line(lx as i32, ly as i32, lx as i32 - 1, ly as i32 + 5, leaf[3]);
            }
        }
        let _ = seed;
    };
    match v % 3 {
        0 => one(&mut cv, 75.0, 148.0, 100.0, 40.0, seed),
        1 => one(&mut cv, 75.0, 148.0, 56.0, 34.0, seed),
        _ => {
            one(&mut cv, 52.0, 148.0, 88.0, 32.0, seed);
            one(&mut cv, 100.0, 150.0, 62.0, 28.0, seed + 1);
        }
    }
    cv.rect(40, 148, 70, 1, [60, 70, 50]);
    finish(cv, 75, 149)
}

/// A rainforest tree for the edge of a clearing. `v % 3`: 0 a tall straight tree with a layered dark crown; 1 a tree
/// with a spreading crown and a drape of vines; 2 a slim tree with a high, small crown and a tangle of lianas.
pub fn jungle(v: u32) -> Sprite {
    let seed = v * 9 + 4;
    let (bark, leaf) = (ramp6([112, 96, 80]), ramp6([44, 112, 58]));
    let mut cv = Cv::new(130, 170);
    let (cx, ground) = (65.0f32, 160.0f32);
    let (top, w, rx) = match v % 3 {
        0 => (40.0, 4.0, 40.0),
        1 => (62.0, 5.0, 52.0),
        _ => (30.0, 3.0, 30.0),
    };
    for y in top as i32..ground as i32 {
        let t = (ground - y as f32) / (ground - top);
        let hw = w * (1.0 + (1.0 - t) * 0.6);
        for px in (cx - hw).floor() as i32..=(cx + hw).ceil() as i32 {
            let u = ((px as f32 + 0.5 - cx) / hw).clamp(-1.0, 1.0);
            let l =
                0.42 + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.4 + (rnd(px, y / 2, seed) - 0.5) * 0.08;
            cv.set(px, y, bark[tone(l, px, y, 0.4)]);
        }
    }
    let pads: &[(f32, f32, f32, f32)] = match v % 3 {
        0 => &[(0.0, 30.0, 0.9, 0.5), (-0.4, 48.0, 0.8, 0.4), (0.4, 52.0, 0.8, 0.4), (0.0, 70.0, 0.7, 0.35)],
        1 => &[(-0.5, 62.0, 0.9, 0.55), (0.5, 60.0, 0.9, 0.55), (0.0, 46.0, 1.0, 0.6)],
        _ => &[(0.0, 26.0, 0.8, 0.5), (0.0, 40.0, 0.6, 0.4)],
    };
    for (i, &(dx, y, sx, sy)) in pads.iter().enumerate() {
        lump(&mut cv, cx + dx * rx, y, sx * rx * 0.7, sy * rx * 0.55, &leaf, seed + i as u32, 0.16, 0.06, 0.3);
    }
    if v % 3 != 0 {
        for i in 0..8 {
            let x = cx - rx * 0.6 + rnd(i, 1, seed) * rx * 1.2;
            for k in 0..(18 + (rnd(i, 2, seed) * 40.0) as i32) {
                cv.set(
                    x as i32 + ((k as f32 * 0.25 + i as f32).sin()) as i32,
                    70 + k,
                    leaf[if k % 6 == 0 { 4 } else { 2 }],
                );
            }
        }
    }
    cv.rect(cx as i32 - 10, ground as i32, 20, 1, [60, 70, 50]);
    finish(cv, cx as i32, ground as i32 + 1)
}

/// A ruin the jungle has taken. `v % 3`: 0 a corbel-arched wall with vines hanging from the broken top; 1 fallen column
/// drums and a short length of wall; 2 a mound of tumbled blocks with a small tree rooted in it.
pub fn vine_ruin(v: u32) -> Sprite {
    let seed = v * 15 + 2;
    let (ls, ms) = (limestone(), mossy());
    let leaf = ramp6([52, 124, 60]);
    let mut s = Sc::new(130, 110, 60, 98);
    match v % 3 {
        0 => {
            s.block((-34.0, -10.0), (0.0, 14.0), (0.0, 50.0), &ms, Skin::Ashlar(12.0, 6.0), seed);
            s.block((10.0, 34.0), (0.0, 14.0), (0.0, 38.0), &ms, Skin::Ashlar(12.0, 6.0), seed + 1);
            s.block((-14.0, 14.0), (0.0, 14.0), (30.0, 52.0), &ms, Skin::Ashlar(12.0, 6.0), seed + 2);
            s.front(-8.0, 8.0, 0.0, 30.0, 0.0, &gloom(), Skin::Plaster, 0.3, seed + 3);
        }
        1 => {
            s.block((-40.0, 10.0), (0.0, 12.0), (0.0, 24.0), &ms, Skin::Ashlar(12.0, 6.0), seed);
            for (i, x) in [18.0f32, 32.0, 44.0].into_iter().enumerate() {
                s.drum(
                    x,
                    14.0,
                    7.0,
                    3.5,
                    0.0,
                    10.0 + i as f32 * 2.0,
                    &ls,
                    Skin::Ashlar(10.0, 5.0),
                    seed + 1 + i as u32,
                );
            }
        }
        _ => {
            for (i, (x, d, w, h)) in [
                (-24.0f32, 4.0f32, 14.0f32, 10.0f32),
                (-4.0, 8.0, 18.0, 18.0),
                (18.0, 2.0, 12.0, 8.0),
                (4.0, 20.0, 14.0, 12.0),
            ]
            .into_iter()
            .enumerate()
            {
                s.block(
                    (x - w * 0.5, x + w * 0.5),
                    (d, d + 10.0),
                    (0.0, h),
                    &ms,
                    Skin::Ashlar(10.0, 5.0),
                    seed + i as u32,
                );
            }
        }
    }
    let mut cv = s.finish();
    // vines and moss over the top
    let (ox, oy) = (cv.ox, cv.oy);
    for i in 0..9 {
        let x = -34.0 + rnd(i, 1, seed) * 70.0;
        let y0 = cv.cv.h as f32 * 0.1;
        for k in 0..(10 + (rnd(i, 2, seed) * 24.0) as i32) {
            let (px, py) = ((ox as f32 + x) as i32, y0 as i32 + k);
            if cv.cv.opaque(px, py) || k > 3 {
                cv.cv.set(px + ((k as f32 * 0.3 + i as f32).sin()) as i32, py, leaf[if k % 5 == 0 { 4 } else { 2 }]);
            }
        }
    }
    let _ = oy;
    cv
}

/// A dugout canoe, painted: one trunk hollowed out, its prow rising to a carved head, a stripe of red and cream below the
/// rim. `v % 3`: 0 empty; 1 with a bundle of cacao pods; 2 with a woven mat awning. The bow is on the left.
pub fn maya_canoe(v: u32) -> Sprite {
    let seed = v * 9 + 4;
    let wd = ramp6([134, 94, 62]);
    let mut cv = Cv::new(200, 100);
    let y = 70.0f32;
    for xi in 36..=166 {
        let t = (xi as f32 - 36.0) / 130.0;
        let k = (2.0 * t - 1.0).powi(2);
        let top = y - 6.0 - 10.0 * k * if t < 0.5 { 1.3 } else { 0.7 };
        let bot = y + 6.0 - k * 4.0;
        for yi in top as i32..=bot as i32 {
            let f = (yi as f32 - top) / (bot - top).max(1.0);
            let mut l = 0.6 - f * 0.32 + (rnd(xi / 4, yi, seed) - 0.5) * 0.08;
            if yi == top as i32 {
                l += 0.16;
            }
            let c = if f > 0.28 && f < 0.42 {
                if (xi / 5) % 2 == 0 { [190, 60, 44] } else { [236, 224, 190] }
            } else {
                wd[tone(l, xi, yi, 0.3)]
            };
            cv.set(xi, yi, c);
        }
    }
    // the carved prow head
    lump(&mut cv, 36.0, y - 18.0, 5.0, 6.0, &wd, seed, 0.06, 0.0, 0.0);
    cv.set(34, (y - 20.0) as i32, [30, 24, 24]);
    match v % 3 {
        0 => {}
        1 => {
            for i in 0..5 {
                lump(
                    &mut cv,
                    80.0 + i as f32 * 8.0,
                    y - 10.0,
                    4.0,
                    3.2,
                    &ramp6([196, 120, 56]),
                    seed + i,
                    0.1,
                    0.0,
                    0.0,
                );
            }
        }
        _ => {
            cv.poly_with(&[(90.0, y - 8.0), (140.0, y - 8.0), (132.0, y - 28.0), (98.0, y - 28.0)], |px, py| {
                ramp6([210, 184, 110])[tone(0.55 + ((px / 2) % 2) as f32 * 0.05, px, py, 0.3)]
            });
        }
    }
    cv.rect(32, y as i32 + 10, 140, 1, [26, 66, 82]);
    finish(cv, 100, y as i32 + 8)
}
