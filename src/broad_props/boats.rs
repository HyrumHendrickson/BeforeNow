use super::*;

/// A birchbark canoe: a pale, sharp-ended hull rising to a point at both ends, the gunwales dark, ribs showing, painted
/// with a band. `v % 3`: 0 empty; 1 with bundles of furs; 2 with two paddles across it. The bow is on the left.
pub fn lake_canoe(v: u32) -> Sprite {
    let seed = v * 9 + 4;
    let bark = ramp6([220, 190, 140]);
    let mut cv = Cv::new(200, 100);
    let y = 70.0f32;
    for xi in 34..166 {
        let t = (xi as f32 - 34.0) / 132.0;
        let k = (2.0 * t - 1.0).powi(2);
        let top = y - 4.0 - 14.0 * k.powf(2.2);
        let bot = y + 6.0 - k * 3.0;
        for yi in top as i32..=bot as i32 {
            let f = (yi as f32 - top) / (bot - top).max(1.0);
            let mut l = 0.64 - f * 0.28 + (rnd(xi / 3, yi, seed) - 0.5) * 0.08;
            if yi == top as i32 {
                cv.set(xi, yi, [84, 60, 44]);
                continue;
            }
            if (xi % 8) == 0 {
                l -= 0.08;
            }
            let c = if f > 0.3 && f < 0.4 { [176, 70, 52] } else { bark[tone(l, xi, yi, 0.3)] };
            cv.set(xi, yi, c);
        }
    }
    match v % 3 {
        1 => {
            for (i, x) in [78.0f32, 92.0, 106.0].into_iter().enumerate() {
                lump(&mut cv, x, y - 9.0, 6.0, 4.5, &ramp6([100, 76, 56]), seed + i as u32, 0.12, 0.0, 0.0);
            }
        }
        2 => {
            for x in [80.0f32, 114.0] {
                cv.line(x as i32, y as i32 - 18, x as i32 + 14, y as i32 - 2, [150, 112, 74]);
                cv.rect(x as i32 - 2, y as i32 - 21, 5, 5, [150, 112, 74]);
            }
        }
        _ => {}
    }
    cv.rect(30, y as i32 + 10, 140, 1, [40, 90, 110]);
    finish(cv, 100, y as i32 + 8)
}

/// A kayak: a long, slim hull of sealskin over a frame, a round hatch in the middle, a double paddle. `v % 3`: 0 dark skin; 1
/// pale skin with a stripe; 2 dark with a harpoon laid along the deck. The bow is on the left.
pub fn kayak(v: u32) -> Sprite {
    let seed = v * 7 + 3;
    let sk = if v % 3 == 1 { ramp6([210, 190, 150]) } else { ramp6([84, 76, 72]) };
    let mut cv = Cv::new(200, 100);
    let y = 72.0f32;
    for xi in 30..170 {
        let t = (xi as f32 - 30.0) / 140.0;
        let k = (2.0 * t - 1.0).powi(2);
        let top = y - 3.0 - 6.0 * k.powf(2.0);
        let bot = y + 5.0 - k * 3.0;
        for yi in top as i32..=bot as i32 {
            let f = (yi as f32 - top) / (bot - top).max(1.0);
            let l = 0.62 - f * 0.3 + (rnd(xi / 3, yi, seed) - 0.5) * 0.06 + if yi == top as i32 { 0.14 } else { 0.0 };
            let c = if v % 3 == 1 && f > 0.4 && f < 0.55 { [176, 70, 52] } else { sk[tone(l, xi, yi, 0.3)] };
            cv.set(xi, yi, c);
        }
    }
    cv.ell(100.0, y - 5.0, 8.0, 3.0, [30, 28, 30]);
    cv.line(70, y as i32 - 14, 130, y as i32 + 4, [190, 160, 110]);
    cv.rect(66, y as i32 - 18, 8, 5, [190, 160, 110]);
    cv.rect(126, y as i32 + 2, 8, 5, [190, 160, 110]);
    if v % 3 == 2 {
        cv.line(44, y as i32 - 6, 150, y as i32 - 6, [196, 190, 176]);
        cv.poly(&[(40.0, y - 6.0), (48.0, y - 9.0), (48.0, y - 3.0)], [140, 140, 150]);
    }
    cv.rect(28, y as i32 + 9, 144, 1, [40, 90, 130]);
    finish(cv, 100, y as i32 + 7)
}
