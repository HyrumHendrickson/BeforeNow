//! The ancient dragon of the Dragon's Lair (the sage Liang's trial): a long jade-green Chinese dragon coiled in a great
//! arch over its own head, with a red mane, gold horns, whiskers and a pearl. Three pictures (asleep, awake, roaring) are
//! painted into canvases; the fire it breathes is drawn live in `app/dragon.rs`.

use crate::canvas::{Cv, Rgb};
use crate::paint::{lump, ramp6};

pub const W: i32 = 150;
pub const H: i32 = 104;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Mood {
    Asleep,
    Awake,
    Roar,
}

const JADE: Rgb = [42, 152, 132];
const BELLY: Rgb = [232, 192, 100];
const MANE: Rgb = [206, 52, 46];
const GOLD: Rgb = [238, 202, 92];

/// Where on the canvas the dragon's feet (its chin) rest; the picture is placed so this is at the dragon's position.
pub const FOOT: (i32, i32) = (75, 96);

pub fn dragon(mood: Mood) -> Cv {
    let mut cv = Cv::new(W, H);
    let jade = ramp6(JADE);
    let belly = ramp6(BELLY);
    let mane = ramp6(MANE);
    let gold = ramp6(GOLD);
    // the body: an arch from the tail at the lower left, over the top, and down to the neck behind the head
    let n = 26;
    let pts: Vec<(f32, f32, f32)> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let a = std::f32::consts::PI * (1.0 - t * 0.92);
            let x = 75.0 + 54.0 * a.cos() * (1.0 - 0.1 * t);
            let y = 92.0 - 54.0 * a.sin();
            let r = 2.6 + 7.6 * (t * 1.6).min(1.0);
            (x, y, r)
        })
        .collect();
    // dorsal spines first, so the body covers their feet
    for (i, &(x, y, r)) in pts.iter().enumerate().step_by(2) {
        let up = (x - 75.0) * 0.25;
        cv.thick(x, y - r * 0.6, x + up * 0.3, y - r - 5.0, 2.0, 0.6, mane[3 + i % 2]);
    }
    for (i, &(x, y, r)) in pts.iter().enumerate() {
        lump(&mut cv, x, y, r, r, &jade, 3 + i as u32 * 2, 0.06, 0.0, 0.25);
        // pale belly plates on the underside of the arch
        if i + 3 < pts.len() {
            cv.ell(x, y + r * 0.45, r * 0.55, r * 0.3, belly[3]);
        }
    }
    // the clawed forefoot planted at the end of the arch
    let (fx, fy, fr) = pts[n];
    lump(&mut cv, fx, fy + 2.0, fr * 0.9, fr * 0.8, &jade, 21, 0.06, 0.0, 0.2);
    for k in -1..=1 {
        let kx = fx + k as f32 * 4.0;
        cv.thick(kx, fy + 5.0, kx + k as f32 * 1.5, fy + 12.0, 2.4, 0.8, jade[3]);
        cv.thick(kx + k as f32 * 1.5, fy + 11.0, kx + k as f32 * 2.0, fy + 14.0, 1.6, 0.5, gold[5]);
    }
    // the tail's red tuft
    let (tx, ty, _) = pts[0];
    for k in 0..4 {
        cv.thick(tx, ty + 1.0, tx - 5.0 - k as f32 * 2.0, ty + 3.0 - k as f32 * 3.0, 2.0, 0.6, mane[2 + k % 3]);
    }
    // the neck drops from the top of the arch to the head
    let (hx, hy) = (75.0f32, if mood == Mood::Asleep { 74.0 } else { 68.0 });
    for i in 0..6 {
        let k = i as f32 / 5.0;
        lump(&mut cv, 75.0, 46.0 + (hy - 46.0) * k, 8.6, 8.0, &jade, 40 + i as u32, 0.06, 0.0, 0.2);
        cv.ell(75.0, 50.0 + (hy - 46.0) * k, 4.4, 3.4, belly[3]);
    }
    // the mane: a ruff of red flames round the head
    for (dx, dy, len) in [
        (-15.0f32, -4.0f32, 9.0f32),
        (-14.0, 4.0, 8.0),
        (15.0, -4.0, 9.0),
        (14.0, 4.0, 8.0),
        (-11.0, -10.0, 8.0),
        (11.0, -10.0, 8.0),
    ] {
        let d = dx.signum();
        cv.thick(hx + dx * 0.6, hy + dy, hx + dx + d * len, hy + dy - 3.0, 3.6, 0.8, mane[3]);
        cv.thick(hx + dx * 0.6, hy + dy + 1.0, hx + dx + d * len * 0.8, hy + dy + 2.0, 2.4, 0.6, mane[2]);
    }
    // horns, swept back and up
    for s in [-1.0f32, 1.0] {
        cv.thick(hx + s * 7.0, hy - 8.0, hx + s * 13.0, hy - 20.0, 3.0, 0.8, gold[3]);
        cv.thick(hx + s * 13.0, hy - 20.0, hx + s * 12.0, hy - 25.0, 1.8, 0.5, gold[4]);
        cv.set((hx + s * 7.0) as i32, (hy - 11.0) as i32, gold[5]);
    }
    // the head: a broad brow, a heavy muzzle and a jaw
    lump(&mut cv, hx, hy, 16.0, 12.5, &jade, 77, 0.05, 0.05, 0.2);
    lump(&mut cv, hx, hy + 10.0, 11.5, 6.5, &jade, 78, 0.04, 0.1, 0.1);
    cv.ell(hx, hy + 13.0, 7.0, 2.4, belly[3]);
    let open = if mood == Mood::Roar { 7 } else { 1 };
    cv.rect(hx as i32 - 8, hy as i32 + 13, 16, open, [60, 14, 20]);
    if mood == Mood::Roar {
        cv.rect(hx as i32 - 6, hy as i32 + 14, 12, 5, [226, 70, 40]);
        for x in [-7, -3, 2, 6] {
            cv.rect(hx as i32 + x, hy as i32 + 13, 2, 3, [250, 244, 226]);
        }
    }
    // nostrils with a trace of smoke-dark
    cv.rect(hx as i32 - 5, hy as i32 + 7, 2, 2, jade[0]);
    cv.rect(hx as i32 + 3, hy as i32 + 7, 2, 2, jade[0]);
    // eyes: shut while asleep, golden slits when awake
    for s in [-1.0f32, 1.0] {
        let (ex, ey) = (hx + s * 7.0, hy - 3.0);
        if mood == Mood::Asleep {
            cv.rect(ex as i32 - 2, ey as i32, 5, 1, jade[0]);
        } else {
            cv.rect(ex as i32 - 2, ey as i32 - 1, 5, 3, [252, 214, 70]);
            cv.rect(ex as i32 - 2, ey as i32 - 2, 5, 1, jade[0]);
            cv.rect(ex as i32, ey as i32 - 1, 1, 3, [30, 10, 10]);
        }
        // long whiskers curling out from the muzzle
        cv.thick(hx + s * 6.0, hy + 9.0, hx + s * 20.0, hy + 14.0, 1.2, 0.6, gold[4]);
        cv.thick(hx + s * 20.0, hy + 14.0, hx + s * 30.0, hy + 10.0, 0.9, 0.5, gold[4]);
    }
    // a beard under the chin and the flaming pearl held over the brow
    cv.thick(hx, hy + 14.0, hx, hy + 20.0, 2.2, 0.6, mane[3]);
    if mood != Mood::Asleep {
        lump(&mut cv, hx, 30.0, 4.0, 4.0, &ramp6([250, 244, 226]), 91, 0.02, 0.2, 0.0);
    }
    cv.outline(0.7);
    cv
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `BN_DRAGON=/tmp/dragon.ppm cargo test --release dump_dragon`: the three pictures side by side, graded.
    #[test]
    fn dump_dragon() {
        let Ok(path) = std::env::var("BN_DRAGON") else { return };
        let mut sheet = Cv::filled(W * 3, H, [96, 90, 84]);
        for (i, m) in [Mood::Asleep, Mood::Awake, Mood::Roar].iter().enumerate() {
            sheet.blit(&dragon(*m), i as i32 * W, 0);
        }
        let sheet = sheet.graded();
        let mut out = format!("P6\n{} {}\n255\n", sheet.w, sheet.h).into_bytes();
        for y in 0..sheet.h {
            for x in 0..sheet.w {
                let c = sheet.get(x, y).unwrap_or([0, 0, 0]);
                out.extend_from_slice(&c);
            }
        }
        std::fs::write(path, out).unwrap();
    }
}
