use super::*;

/// A hull between x = `x0` (the bow, on the left) and `x1`: its sheer line sweeps up at both ends, its bottom is round,
/// each plank a line of its own. `lift` is how much the ends rise, `depth` the hull's depth amidships. The waterline is
/// at `y`. Lit along the top planks and shaded below.
fn hull(cv: &mut Cv, x0: f32, x1: f32, y: f32, lift: f32, depth: f32, pal: &Pal, stern_lift: f32, seed: u32) {
    for xi in x0 as i32..=x1 as i32 {
        let t = (xi as f32 - x0) / (x1 - x0);
        let k = (2.0 * t - 1.0).powi(2);
        let top = y - depth * 0.5 - lift * k * if t < 0.5 { 1.0 } else { stern_lift };
        let bot = y + depth * 0.5 * (1.0 - 0.55 * k) + 1.0;
        // the bow is pointed: the first few columns are short
        let (top, bot) = if t < 0.05 { (top + (0.05 - t) * 80.0, bot - (0.05 - t) * 60.0) } else { (top, bot) };
        for yi in top as i32..=bot as i32 {
            let f = (yi as f32 - top) / (bot - top).max(1.0);
            let plank = ((yi as f32 - top) / 3.0).floor();
            let mut l = 0.62 - f * 0.36 + (rnd(plank as i32, xi / 9, seed) - 0.5) * 0.08;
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

/// A boat of the river. `v % 3`: 0 a felucca, a lean hull under a great three-cornered sail on a long slanting yard; 1 a
/// reed skiff, a crescent of lashed bundles with both ends curling up; 2 a royal barge with a gilded prow and stern
/// like papyrus heads, a shrine amidships and rows of oars. The bow is on the left; the dock draws the first.
pub fn barque(v: u32) -> Sprite {
    let seed = v * 15 + 3;
    let mut cv = Cv::new(260, 150);
    let (wood, reed, gd, sail) = (cedar(), ramp6([206, 176, 98]), gold(), ramp6([246, 238, 214]));
    let y = 110.0;
    match v % 3 {
        0 => {
            hull(&mut cv, 40.0, 220.0, y, 14.0, 20.0, &wood, 1.0, seed);
            // the mast, leaning forward, and the yard slanting up to it
            cv.thick(110.0, y - 8.0, 106.0, y - 82.0, 2.4, 1.6, wood[4]);
            cv.thick(60.0, y - 14.0, 190.0, y - 98.0, 2.0, 1.4, wood[3]);
            // the sail: a triangle between the yard and the stern
            let tri = [(64.0, y - 17.0), (190.0, y - 96.0), (206.0, y - 14.0)];
            cv.poly_with(&tri.map(|p| p), |px, py| {
                let u = (px as f32 - 64.0) / 140.0;
                let l = 0.78 - u * 0.2 - ((py as f32 * 0.4 + px as f32 * 0.03).sin()).abs() * 0.04;
                sail[tone(l, px, py, 0.3)]
            });
            cv.line(64, (y - 17.0) as i32, 206, (y - 14.0) as i32, wood[2]);
            // a little deck house aft
            cv.rect(170, y as i32 - 20, 28, 12, reed[3]);
            cv.rect(170, y as i32 - 20, 28, 2, reed[5]);
        }
        1 => {
            hull(&mut cv, 50.0, 210.0, y, 20.0, 12.0, &reed, 1.0, seed);
            for i in 0..7 {
                let x = 66 + i * 22;
                cv.rect(x, y as i32 - 8, 2, 14, reed[1]);
            }
            // canopy of reed mats
            cv.poly_with(&[(100.0, y - 12.0), (170.0, y - 12.0), (160.0, y - 32.0), (110.0, y - 32.0)], |px, py| {
                reed[tone(0.55 + ((px / 3) % 2) as f32 * 0.05, px, py, 0.3)]
            });
            cv.rect(100, y as i32 - 14, 70, 2, reed[2]);
        }
        _ => {
            hull(&mut cv, 36.0, 224.0, y, 22.0, 18.0, &gd, 1.0, seed);
            // the prow and stern: tall papyrus heads
            for (x, dir) in [(40.0f32, -1.0f32), (222.0, 1.0)] {
                cv.thick(x, y - 20.0, x + dir * 4.0, y - 52.0, 3.0, 2.2, gd[4]);
                for k in 0..7 {
                    let a = k as f32 / 7.0 * PI + PI;
                    cv.line(
                        (x + dir * 4.0) as i32,
                        (y - 52.0) as i32,
                        (x + dir * 4.0 + a.cos() * 8.0) as i32,
                        (y - 52.0 + a.sin() * 5.0) as i32,
                        vermilion()[4],
                    );
                }
            }
            // the shrine amidships
            cv.rect(110, y as i32 - 40, 52, 28, lapis()[3]);
            cv.rect(110, y as i32 - 40, 52, 3, gd[5]);
            cv.rect(116, y as i32 - 32, 14, 20, [30, 22, 36]);
            cv.rect(112, y as i32 - 14, 48, 2, vermilion()[3]);
            // the oars, a row of them slanting down into the water
            for i in 0..9 {
                let x = 66.0 + i as f32 * 17.0;
                cv.thick(x, y - 4.0, x - 10.0, y + 20.0, 1.6, 1.2, wood[3]);
            }
        }
    }
    // the shadow of the hull on the water line
    cv.rect(46, y as i32 + 14, 170, 1, [30, 56, 80]);
    finish(cv, 130, y as i32 + 12)
}
