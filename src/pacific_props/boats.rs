use super::*;

/// The hull of a canoe on `cv`: `bow` and `stern` are the heights the ends rise to, `len` the length from x=`x0`.
fn hull(
    cv: &mut Cv,
    x0: i32,
    len: i32,
    y: f32,
    bow: f32,
    stern: f32,
    pal: &Pal,
    stripe: Option<([u8; 3], [u8; 3])>,
    seed: u32,
) {
    for xi in x0..x0 + len {
        let t = (xi - x0) as f32 / len as f32;
        let k = (2.0 * t - 1.0).powi(2);
        let rise = if t < 0.5 { bow } else { stern };
        let top = y - 6.0 - rise * k.powf(1.6);
        let bot = y + 6.0 - k * 4.0;
        for yi in top as i32..=bot as i32 {
            let f = (yi as f32 - top) / (bot - top).max(1.0);
            let mut l = 0.58 - f * 0.3 + (rnd(xi / 4, yi, seed) - 0.5) * 0.08;
            if yi == top as i32 {
                l += 0.16;
            }
            let c = match stripe {
                Some((a, b)) if f > 0.3 && f < 0.44 => {
                    if (xi / 4) % 2 == 0 {
                        a
                    } else {
                        b
                    }
                }
                _ => pal[tone(l, xi, yi, 0.3)],
            };
            cv.set(xi, yi, c);
        }
    }
}

/// A war canoe (waka taua): a long, painted hull, a tall carved prow with a head and tongue, and a tall, flat, carved
/// stern post. `v % 3`: 0 red and black; 1 all black with a white frieze; 2 red with a bundle of paddles. Bow on the left.
pub fn waka(v: u32) -> Sprite {
    let seed = v * 9 + 4;
    let (red, blk) = (ochre(), black());
    let mut cv = Cv::new(220, 110);
    let y = 78.0f32;
    let pal = if v % 3 == 1 { &blk } else { &red };
    hull(
        &mut cv,
        24,
        172,
        y,
        26.0,
        34.0,
        pal,
        if v % 3 == 1 { Some(([236, 230, 212], [52, 46, 46])) } else { Some(([236, 230, 212], [158, 54, 42])) },
        seed,
    );
    // the prow head and tongue
    lump(&mut cv, 24.0, y - 38.0, 7.0, 8.0, pal, seed, 0.06, 0.0, 0.0);
    for sg in [-1.0f32, 1.0] {
        cv.rect((26.0 + sg * 3.0) as i32, (y - 40.0) as i32, 3, 3, [236, 236, 226]);
    }
    cv.poly(&[(19.0, y - 32.0), (11.0, y - 28.0), (19.0, y - 27.0)], [206, 60, 60]);
    // the stern post: tall and flat, carved with koru
    cv.poly(&[(190.0, y - 12.0), (200.0, y - 52.0), (206.0, y - 52.0), (204.0, y - 10.0)], pal[3]);
    for i in 0..3 {
        koru(&mut cv, 199.0 + i as f32 * 0.5, y - 44.0 + i as f32 * 11.0, 3.0, [236, 224, 190]);
    }
    // the thwarts
    for i in 0..9 {
        cv.rect(42 + i * 16, y as i32 - 6, 12, 2, pale()[3]);
    }
    if v % 3 == 2 {
        for i in 0..6 {
            cv.line(70 + i * 4, y as i32 - 8, 82 + i * 4, y as i32 - 24, pale()[4]);
        }
    }
    cv.rect(20, y as i32 + 10, 188, 1, [26, 70, 100]);
    finish(cv, 110, y as i32 + 8)
}

/// A voyaging outrigger canoe: a slim hull, a float on two booms, a mast with a crab-claw sail. `v % 3`: 0 sail furled
/// along the boom; 1 sail up, pale; 2 sail up, red-brown. Bow on the left.
pub fn outrigger(v: u32) -> Sprite {
    let seed = v * 7 + 2;
    let wd = pale();
    let mut cv = Cv::new(220, 150);
    let y = 112.0f32;
    hull(&mut cv, 30, 140, y, 14.0, 10.0, &wd, Some(([158, 54, 42], [236, 230, 212])), seed);
    // the float, lower and further out, joined by two booms
    for xi in 56..150 {
        let t = (xi - 56) as f32 / 94.0;
        let k = (2.0 * t - 1.0).powi(2);
        let fy = y + 20.0 - k * 3.0;
        for yi in fy as i32 - 3..=fy as i32 + 2 {
            let l = 0.6 - (yi as f32 - fy) * 0.1 + (rnd(xi / 3, yi, seed + 1) - 0.5) * 0.06;
            cv.set(xi, yi, wd[tone(l, xi, yi, 0.3)]);
        }
    }
    for x in [74, 130] {
        cv.line(x, y as i32 + 2, x + 4, y as i32 + 18, ramp6([110, 78, 52])[3]);
        cv.line(x + 1, y as i32 + 2, x + 5, y as i32 + 18, ramp6([110, 78, 52])[4]);
    }
    // the mast and sail
    cv.rect(100, y as i32 - 66, 2, 66, ramp6([110, 78, 52])[3]);
    let sail = if v % 3 == 2 { ramp6([176, 96, 62]) } else { ramp6([232, 220, 190]) };
    if v % 3 == 0 {
        cv.line(60, y as i32 - 12, 150, y as i32 - 14, sail[3]);
        cv.line(60, y as i32 - 11, 150, y as i32 - 13, sail[2]);
    } else {
        let pts = [(102.0, y - 64.0), (150.0, y - 14.0), (104.0, y - 12.0)];
        cv.poly_with(&pts, |px, py| {
            sail[tone(0.62 - (px as f32 - 102.0) * 0.003 + (rnd(px / 3, py, seed) - 0.5) * 0.06, px, py, 0.3)]
        });
        cv.line(102, y as i32 - 64, 150, y as i32 - 14, ramp6([110, 78, 52])[4]);
    }
    cv.rect(24, y as i32 + 30, 160, 1, [26, 70, 100]);
    finish(cv, 110, y as i32 + 26)
}
