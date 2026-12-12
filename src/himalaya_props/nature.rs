use super::*;

/// A conifer's drooping skirt: a lit lump, a ragged lower edge and a darker underside.
fn skirt(cv: &mut Cv, cx: f32, y: f32, w: f32, h: f32, pal: &Pal, seed: u32, snow: bool) {
    lump(cv, cx, y, w, h, pal, seed, 0.2, 0.0, 0.34);
    // drooping needles along the lower edge
    for i in 0..(w as i32 * 2) {
        let x = cx - w + i as f32 * 0.5;
        let u = (x - cx) / w;
        let base = y + h * (1.0 - u * u).max(0.0).sqrt() * 0.95;
        if rnd(i, 3, seed) < 0.55 {
            cv.set(x as i32, base as i32 + 1, pal[1]);
            if rnd(i, 4, seed) < 0.3 {
                cv.set(x as i32, base as i32 + 2, pal[0]);
            }
        }
    }
    if snow {
        for i in 0..(w as i32) {
            let x = cx - w * 0.6 + i as f32 * 1.2;
            let u = (x - cx) / w;
            let top = y - h * (1.0 - u * u).max(0.0).sqrt() * 0.9;
            if u < 0.3 && rnd(i, 7, seed) < 0.7 {
                cv.set(x as i32, top as i32 + 1, [236, 242, 250]);
            }
        }
    }
}

fn trunk(cv: &mut Cv, x: f32, y0: f32, y1: f32, w: f32, pal: &Pal, seed: u32) {
    for y in y1 as i32..y0 as i32 {
        let t = (y as f32 - y1) / (y0 - y1).max(1.0);
        let hw = w * (0.4 + 0.6 * t);
        for px in (x - hw).floor() as i32..=(x + hw).ceil() as i32 {
            let u = (px as f32 + 0.5 - x) / hw.max(0.5);
            if u.abs() > 1.0 {
                continue;
            }
            let nz = (1.0 - u * u).max(0.0).sqrt();
            let l =
                0.40 + facing(u * 0.9, 0.0, nz) * 0.4 + (vnoise(px as f32 * 0.8, y as f32 * 0.25, seed) - 0.5) * 0.3;
            cv.set(px, y, pal[tone(l, px, y, 0.4)]);
        }
    }
}

/// A tree of the high meadows. `v % 4`: 0 a tall blue pine in tiers with a dusting of snow, 1 a wide umbrella pine with
/// long drooping needles, 2 a gnarled juniper leaning out of the rock, 3 a golden larch in autumn.
pub fn alpine_pine(v: u32) -> Sprite {
    let seed = v * 13 + 7;
    let mut cv = Cv::new(120, 140);
    let (cx, ground) = (60.0, 132.0);
    let bark = ramp6([110, 80, 62]);
    match v % 4 {
        0 => {
            let pine = ramp6([66, 112, 96]);
            trunk(&mut cv, cx, ground, ground - 20.0, 3.5, &bark, seed);
            for i in 0..8 {
                let t = i as f32 / 7.0;
                let w = 24.0 - t * 18.0;
                skirt(
                    &mut cv,
                    cx + (rnd(i, 1, seed) - 0.5) * 3.0,
                    ground - 22.0 - t * 90.0,
                    w,
                    8.0 - t * 2.0,
                    &pine,
                    seed + i as u32,
                    i > 2,
                );
            }
        }
        1 => {
            let pine = ramp6([76, 124, 84]);
            trunk(&mut cv, cx, ground, ground - 52.0, 4.5, &bark, seed);
            cv.thick(cx, ground - 40.0, cx - 20.0, ground - 66.0, 3.0, 2.0, bark[3]);
            cv.thick(cx, ground - 44.0, cx + 24.0, ground - 70.0, 3.0, 2.0, bark[3]);
            for (i, (dx, dy, w)) in
                [(-24.0, 60.0, 20.0), (22.0, 66.0, 22.0), (0.0, 74.0, 26.0), (-6.0, 88.0, 20.0)].into_iter().enumerate()
            {
                skirt(&mut cv, cx + dx, ground - dy, w, 10.0, &pine, seed + i as u32, false);
            }
        }
        2 => {
            let dark = ramp6([54, 94, 72]);
            cv.thick(cx - 14.0, ground, cx - 2.0, ground - 22.0, 6.0, 4.0, bark[3]);
            cv.thick(cx - 2.0, ground - 22.0, cx + 18.0, ground - 30.0, 4.0, 3.0, bark[2]);
            cv.thick(cx - 6.0, ground - 20.0, cx - 20.0, ground - 38.0, 3.5, 2.5, bark[2]);
            for (i, (dx, dy, w, h)) in
                [(-20.0, 42.0, 14.0, 9.0), (-4.0, 36.0, 16.0, 10.0), (20.0, 34.0, 14.0, 9.0), (-10.0, 52.0, 12.0, 8.0)]
                    .into_iter()
                    .enumerate()
            {
                skirt(&mut cv, cx + dx, ground - dy, w, h, &dark, seed + i as u32, false);
            }
        }
        _ => {
            let larch = ramp6([200, 164, 50]);
            trunk(&mut cv, cx, ground, ground - 24.0, 3.2, &bark, seed);
            for i in 0..7 {
                let t = i as f32 / 6.0;
                let w = 22.0 - t * 15.0;
                skirt(
                    &mut cv,
                    cx + (rnd(i, 2, seed) - 0.5) * 4.0,
                    ground - 24.0 - t * 84.0,
                    w,
                    8.0,
                    &larch,
                    seed + i as u32,
                    false,
                );
            }
        }
    }
    // the root flare and a few needles on the ground
    cv.rect(cx as i32 - 6, ground as i32, 12, 1, bark[1]);
    finish(cv, cx as i32, ground as i32 + 1)
}

/// A rhododendron in bloom. `v % 3`: 0 crimson, 1 pink, 2 white with a yellow throat. A dark leathery mound with the
/// flowers in lit trusses on top.
pub fn rhododendron(v: u32) -> Sprite {
    let seed = v * 7 + 3;
    let mut cv = Cv::new(60, 46);
    let leaf = ramp6([50, 96, 64]);
    let bloom: Rgb = match v % 3 {
        0 => [200, 40, 70],
        1 => [236, 120, 170],
        _ => [246, 242, 236],
    };
    lump(&mut cv, 30.0, 32.0, 22.0, 11.0, &leaf, seed, 0.18, -0.04, 0.3);
    lump(&mut cv, 22.0, 26.0, 13.0, 9.0, &leaf, seed + 1, 0.2, 0.04, 0.3);
    lump(&mut cv, 40.0, 25.0, 12.0, 9.0, &leaf, seed + 2, 0.2, 0.0, 0.3);
    for i in 0..9 {
        let (x, y) = (14.0 + rnd(i, 1, seed) * 32.0, 16.0 + rnd(i, 2, seed) * 16.0);
        let pal = ramp6(bloom);
        lump(&mut cv, x, y, 4.0, 3.0, &pal, seed + 10 + i as u32, 0.25, 0.1, 0.3);
        if v % 3 == 2 {
            cv.set(x as i32, y as i32, [236, 190, 60]);
        }
    }
    finish(cv, 30, 41)
}

/// A crag rock of the meadows. `v % 4`: 0 a boulder with a cap of old snow, 1 two blocks leaning together, 2 a mossy
/// round stone, 3 a long low ledge of fractured slabs. Lit on the left, with a shaded right face and a contact shadow.
pub fn crag_rock(v: u32) -> Sprite {
    let seed = v * 17 + 9;
    let mut cv = Cv::new(90, 60);
    let rock = ramp6([150, 144, 140]);
    let moss = ramp6([96, 128, 76]);
    let block = |cv: &mut Cv, cx: f32, cy: f32, rx: f32, ry: f32, pal: &Pal, sd: u32| {
        lump(cv, cx, cy, rx, ry, pal, sd, 0.1, 0.0, 0.14);
        // facets: a crack and a shaded right face
        for y in (cy - ry) as i32..=(cy + ry) as i32 {
            for x in (cx + rx * 0.35) as i32..=(cx + rx) as i32 {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
                if dx * dx + dy * dy < 0.9 {
                    if let Some(c) = cv.get(x, y) {
                        cv.set(x, y, shade(c, 0.84));
                    }
                }
            }
        }
        cv.line(
            cx as i32 - (rx * 0.1) as i32,
            (cy - ry * 0.6) as i32,
            cx as i32 + (rx * 0.1) as i32,
            (cy + ry * 0.2) as i32,
            pal[1],
        );
    };
    match v % 4 {
        0 => {
            block(&mut cv, 44.0, 36.0, 26.0, 18.0, &rock, seed);
            for i in 0..34 {
                let a = rnd(i, 3, seed) * PI;
                let (x, y) = (44.0 - a.cos() * 22.0 * rnd(i, 4, seed), 36.0 - a.sin() * 17.0);
                if rnd(i, 5, seed) < 0.8 && x < 56.0 {
                    cv.rect(x as i32, y as i32, 3, 2, [240, 244, 252]);
                }
            }
        }
        1 => {
            block(&mut cv, 32.0, 38.0, 20.0, 14.0, &rock, seed);
            block(&mut cv, 54.0, 32.0, 18.0, 17.0, &rock, seed + 3);
        }
        2 => {
            block(&mut cv, 44.0, 36.0, 24.0, 17.0, &rock, seed);
            for i in 0..22 {
                let (x, y) = (26.0 + rnd(i, 1, seed) * 36.0, 24.0 + rnd(i, 2, seed) * 14.0);
                if rnd(i, 6, seed) < 0.7 {
                    lump(&mut cv, x, y, 3.0, 2.0, &moss, seed + i as u32, 0.2, 0.0, 0.2);
                }
            }
        }
        _ => {
            block(&mut cv, 24.0, 40.0, 18.0, 9.0, &rock, seed);
            block(&mut cv, 48.0, 38.0, 22.0, 10.0, &rock, seed + 1);
            block(&mut cv, 66.0, 40.0, 14.0, 8.0, &rock, seed + 2);
        }
    }
    cv.rect(18, 49, 56, 1, [64, 60, 80]);
    finish(cv, 45, 50)
}

/// Strings of prayer flags between poles. `v % 3`: 0 a long string of five-colour flags sagging between two poles; 1 a
/// tall single pole with strings of flags fanning down to the ground; 2 a short pair of strings between a pole and a
/// cairn. Blue, white, red, green, yellow, in that order, each flag a little rippled.
pub fn prayer_flags(v: u32) -> Sprite {
    let seed = v * 5 + 1;
    let mut cv = Cv::new(220, 120);
    let cols: [Rgb; 5] = [[52, 104, 196], [240, 240, 236], [206, 52, 48], [60, 150, 80], [238, 192, 48]];
    let pole = ramp6([150, 112, 80]);
    let string = |cv: &mut Cv, a: (f32, f32), b: (f32, f32), sag: f32, flags: bool, off: usize| {
        let n = ((b.0 - a.0).hypot(b.1 - a.1) / 3.2) as i32;
        for i in 0..=n {
            let t = i as f32 / n.max(1) as f32;
            let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t + sag * (t * PI).sin());
            cv.set(x as i32, y as i32, [92, 70, 54]);
            if flags && i % 2 == 1 && t > 0.04 && t < 0.97 {
                let c = cols[(i as usize / 2 + off) % 5];
                let wave = ((i as f32 * 0.9).sin() * 1.2) as i32;
                for k in 0..7 {
                    let w = 3 - (k > 4) as i32;
                    for dx in 0..w {
                        let shade_k = if dx == 0 { 1.08 } else { 0.92 };
                        cv.set(x as i32 + dx, y as i32 + 1 + k + if k > 3 { wave } else { 0 }, shade(c, shade_k));
                    }
                }
            }
        }
    };
    let post = |cv: &mut Cv, x: f32, top: f32, bot: f32| {
        for y in top as i32..bot as i32 {
            cv.set(x as i32, y, pole[4]);
            cv.set(x as i32 + 1, y, pole[2]);
        }
        cv.rect(x as i32 - 1, top as i32 - 3, 4, 3, [236, 210, 120]);
        cv.set(x as i32, top as i32 - 4, [250, 236, 160]);
    };
    match v % 3 {
        0 => {
            post(&mut cv, 14.0, 22.0, 108.0);
            post(&mut cv, 206.0, 22.0, 108.0);
            string(&mut cv, (14.0, 24.0), (206.0, 24.0), 22.0, true, 0);
            string(&mut cv, (14.0, 40.0), (206.0, 38.0), 18.0, true, 2);
        }
        1 => {
            post(&mut cv, 110.0, 8.0, 108.0);
            for (i, tx) in [30.0, 62.0, 158.0, 190.0].into_iter().enumerate() {
                string(&mut cv, (110.0, 12.0), (tx, 104.0), 0.0, true, i);
            }
        }
        _ => {
            post(&mut cv, 40.0, 30.0, 108.0);
            for (i, (tx, ty)) in [(180.0, 100.0), (150.0, 100.0)].into_iter().enumerate() {
                string(&mut cv, (40.0, 34.0 + i as f32 * 8.0), (tx, ty), 8.0, true, i * 2);
            }
            for (i, w) in [(0, 14), (1, 10), (2, 7)] {
                cv.rect(160 - w / 2 + 14, 108 - i * 3 - 1, w, 3, [150, 144, 140]);
            }
        }
    }
    let _ = (seed, TAU, mix([0, 0, 0], [1, 1, 1], 0.0));
    finish(cv, 110, 109)
}

/// A long low mani wall of carved stones. `v % 3`: 0 slabs carved with pale letters under a ridge of larger stones, 1 a
/// wall with a small chorten-topped end and a string of flags, 2 a loose heap of carved stones. Stepped, never straight.
pub fn mani_row(v: u32) -> Sprite {
    let seed = v * 9 + 4;
    let mut cv = Cv::new(160, 64);
    let st = ramp6([156, 150, 144]);
    let n = [11, 9, 8][v as usize % 3];
    let (x0, base) = (14.0, 50.0);
    let len = 132.0;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let (w, h) = (
            len / n as f32 + 2.0,
            12.0 + rnd(i, 1, seed) * 8.0 - if v % 3 == 2 { t.min(1.0 - t) * -12.0 } else { 0.0 },
        );
        let x = x0 + t * len;
        let top = base - h;
        for y in top as i32..base as i32 {
            for px in x as i32..(x + w) as i32 {
                let u = (px as f32 - x) / w;
                let l = 0.54 + (rnd(i, 3, seed) - 0.5) * 0.14 - u * 0.1 - (y as f32 - top) / h * 0.08
                    + if y == top as i32 { 0.14 } else { 0.0 };
                cv.set(px, y, st[tone(l, px, y, 0.3)]);
            }
        }
        // carved letters: short pale strokes
        for k in 0..3 {
            let yy = top as i32 + 3 + k * 3;
            for j in 0..(w as i32 - 4) {
                if rnd(i * 7 + k, j, seed + 5) < 0.55 {
                    cv.set(x as i32 + 2 + j, yy, [214, 206, 192]);
                }
            }
        }
        cv.line(x as i32 + w as i32 - 1, top as i32 + 1, x as i32 + w as i32 - 1, base as i32 - 1, st[1]);
    }
    // the capping stones along the ridge
    for i in 0..(n - 1) {
        let x = x0 + 6.0 + i as f32 * len / n as f32;
        lump(&mut cv, x + 5.0, base - 22.0 - rnd(i, 2, seed) * 4.0, 7.0, 3.5, &st, seed + i as u32, 0.1, 0.06, 0.15);
    }
    if v % 3 == 1 {
        let g = ramp6([226, 178, 64]);
        cv.rect(150, 22, 6, 28, wash()[3]);
        lump(&mut cv, 153.0, 20.0, 5.0, 4.0, &wash(), seed, 0.05, 0.0, 0.1);
        cv.rect(152, 12, 2, 6, g[4]);
    }
    cv.rect(10, 51, 140, 1, [70, 64, 84]);
    finish(cv, 80, 52)
}
