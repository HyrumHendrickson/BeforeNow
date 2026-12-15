//! Small ground sprites that belong to no cluster: the amphora and the marae ground.

use super::*;

pub(super) fn amphora(col: [u8; 3]) -> Sprite {
    let mut cv = Cv::new(22, 30);
    let pal = ramp(col);
    cv.blob(11.0, 18.0, 7.0, 9.0, &pal, 4, 0.03);
    cv.rect(8, 6, 6, 6, pal[2]);
    cv.rect(8, 6, 6, 1, pal[3]);
    cv.thick(7.0, 8.0, 4.0, 14.0, 1.5, 1.5, pal[1]);
    cv.thick(15.0, 8.0, 18.0, 14.0, 1.5, 1.5, pal[1]);
    cv.rect(5, 15, 12, 1, pal[0]);
    finish(cv, 11, 26)
}

/// A marae atea, the open ground before a meeting house: beaten earth edged with stones, a flat decal anchored at its top.
pub(super) fn marae_ground() -> Sprite {
    let mut cv = Cv::new(200, 80);
    let earth = ramp([150, 112, 76]);
    cv.ell(100.0, 40.0, 96.0, 36.0, earth[1]);
    cv.ell(100.0, 40.0, 90.0, 32.0, earth[2]);
    for i in 0..120 {
        let (x, y) = (14 + (rnd(i, 1, 11) * 172.0) as i32, 12 + (rnd(i, 2, 11) * 56.0) as i32);
        if cv.opaque(x, y) {
            cv.set(x, y, earth[3]);
        }
    }
    let st = ramp([126, 124, 116]);
    for k in 0..22 {
        let a = k as f32 / 22.0 * std::f32::consts::TAU;
        let (x, y) = (100.0 + a.cos() * 94.0, 40.0 + a.sin() * 34.0);
        cv.rect(x as i32 - 2, y as i32 - 1, 5, 3, st[2]);
        cv.rect(x as i32 - 2, y as i32 - 1, 5, 1, st[3]);
    }
    finish(cv, 100, 2)
}
