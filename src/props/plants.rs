//! The shared trees and reeds: pines, cypress, reeds, and the trunk painter they use.

use super::*;

/// A standing trunk that widens a little at the roots; left side lit, right side shaded.
pub(super) fn trunk(cv: &mut Cv, cx: i32, y0: i32, y1: i32, w: i32, pal: &[Rgb; 4]) {
    for y in y0..y1 {
        let t = (y - y0) as f32 / (y1 - y0).max(1) as f32;
        let ww = w + (t * t * 4.0) as i32;
        let x0 = cx - ww / 2;
        for x in x0..x0 + ww {
            let u = (x - x0) as f32 / ww as f32;
            let bark = rnd(x, y / 2, 5) < 0.18;
            let tone: usize = if u < 0.3 {
                3
            } else if u < 0.62 {
                2
            } else if u < 0.88 {
                1
            } else {
                0
            };
            cv.set(x, y, pal[if bark { tone.saturating_sub(1) } else { tone }]);
        }
    }
}

pub(super) fn pine(seed: u32, snow: bool, col: [u8; 3]) -> Sprite {
    let mut cv = Cv::new(60, 96);
    let (cx, base) = (30, 90);
    let pal = ramp(col);
    let bk = ramp([88, 60, 40]);
    trunk(&mut cv, cx, base - 12, base, 5, &bk);
    let tiers = 5;
    for t in 0..tiers {
        let y0 = 4 + t * 14;
        let h = 22 + t * 2;
        let hw = 7.0 + t as f32 * 4.6 + rnd(t, 0, seed) * 1.5;
        for y in 0..h {
            let k = y as f32 / h as f32;
            let w = hw * (0.18 + 0.82 * k);
            let edge = if (y / 3) % 2 == 0 { 0.0 } else { 1.2 };
            let w = w + edge * k;
            for x in (cx as f32 - w).round() as i32..=(cx as f32 + w).round() as i32 {
                let u = (x as f32 - cx as f32) / w.max(1.0);
                let seam = u + dither(x, y + y0) * 0.25;
                let mut tone: usize = if seam < -0.25 {
                    3
                } else if seam < 0.2 {
                    2
                } else if seam < 0.7 {
                    1
                } else {
                    0
                };
                if y > h - 4 {
                    tone = tone.saturating_sub(1);
                }
                let mut c = pal[tone];
                if snow && k < 0.4 + 0.15 * rnd(x, t, seed) && u < 0.55 {
                    c = if u < 0.1 { [244, 248, 255] } else { [196, 212, 238] };
                }
                cv.set(x, y0 + y, c);
            }
        }
    }
    finish(cv, cx, base)
}

pub(super) fn cypress(seed: u32) -> Sprite {
    let mut cv = Cv::new(40, 100);
    let (cx, base) = (20, 94);
    let pal = ramp([40, 88, 56]);
    trunk(&mut cv, cx, base - 8, base, 4, &ramp([92, 64, 44]));
    let h = 40.0 + rnd(1, 1, seed) * 6.0;
    cv.blob(cx as f32, base as f32 - h - 4.0, 9.5, h, &pal, seed, 0.1);
    cv.leaves(cx as f32, base as f32 - h - 4.0, 9.0, h, &pal, 60, seed);
    finish(cv, cx, base)
}

// ---------------------------------------------------------------------------------------------------------------

pub(super) fn reeds(v: u32) -> Sprite {
    let mut cv = Cv::new(48, 64);
    for i in 0..22 {
        let x = 6 + (rnd(i, 1, 60 + v) * 36.0) as i32;
        let h = 26 + (rnd(i, 2, 60 + v) * 30.0) as i32;
        let lean = ((rnd(i, 3, 60 + v) - 0.5) * 8.0) as i32;
        let c = if i % 3 == 0 { [140, 168, 80] } else { [94, 140, 70] };
        cv.line(x, 60, x + lean, 60 - h, c);
        cv.line(x + 1, 60, x + lean + 1, 60 - h, shade(c, 0.85));
        if i % 4 == 0 {
            cv.rect(x + lean - 1, 60 - h - 5, 3, 6, [150, 104, 60]);
        }
    }
    finish(cv, 24, 60)
}
