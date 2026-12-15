use super::*;

/// A bark canoe: one sheet of stringybark cut from the tree, its ends gathered and tied, riding high. `v % 3`: 0 empty,
/// ends curling up; 1 with a clay hearth and a small fire amidships; 2 with a catch of fish and a coil of line.
/// The bow is on the left.
pub fn bark_canoe(v: u32) -> Sprite {
    let seed = v * 9 + 4;
    let bk = bark();
    let mut cv = Cv::new(200, 100);
    let y = 70.0f32;
    for xi in 40..=160 {
        let t = (xi as f32 - 40.0) / 120.0;
        let k = (2.0 * t - 1.0).powi(2);
        let top = y - 6.0 - 12.0 * k;
        let bot = y + 6.0 - k * 5.0;
        for yi in top as i32..=bot as i32 {
            let f = (yi as f32 - top) / (bot - top).max(1.0);
            let mut l = 0.58 - f * 0.3 + (rnd(xi / 3, yi, seed) - 0.5) * 0.12;
            if yi == top as i32 {
                l += 0.18;
            }
            cv.set(xi, yi, bk[tone(l, xi, yi, 0.35)]);
        }
    }
    // the tied ends
    for x in [42, 158] {
        cv.rect(x - 1, (y - 20.0) as i32, 3, 14, [92, 64, 44]);
        cv.rect(x - 2, (y - 14.0) as i32, 5, 1, [196, 170, 110]);
    }
    // the inside: a darker hollow along the top edge
    cv.rect(52, (y - 6.0) as i32 - 2, 96, 2, [70, 46, 34]);
    match v % 3 {
        0 => {}
        1 => {
            lump(&mut cv, 100.0, y - 8.0, 14.0, 5.0, &ramp6([186, 120, 84]), seed, 0.1, 0.0, 0.2);
            cv.rect(94, (y - 14.0) as i32, 12, 2, [50, 40, 36]);
        }
        _ => {
            for (i, x) in [78, 94, 110, 126].into_iter().enumerate() {
                cv.rect(x, (y - 12.0) as i32 + (i % 2) as i32, 10, 3, [176, 190, 196]);
                cv.set(x + 9, (y - 12.0) as i32 + (i % 2) as i32 + 1, [220, 120, 80]);
            }
            lump(&mut cv, 140.0, y - 9.0, 7.0, 3.0, &ramp6([210, 190, 140]), seed + 1, 0.2, 0.0, 0.2);
        }
    }
    cv.rect(36, y as i32 + 10, 130, 1, [30, 70, 84]);
    finish(cv, 100, y as i32 + 8)
}
