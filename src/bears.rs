//! The brown bear, and the pictures of a dead animal: lying on its back with its legs in the air (`dead`) and slung limp
//! over a shoulder (`held`). Both are made from the animal's standing picture so every species gets its own.

use crate::canvas::{Cv, Rgb};
use crate::creatures::{FEET, H, Pose, Species, W, animal};
use crate::paint::{lump, ramp6};

/// A brown bear facing right: heavy shoulders, thick plantigrade legs, small round ears; `Rear` stands it on its hind
/// legs with both paws raised, which is how it strikes.
pub fn bear(pose: Pose) -> Cv {
    let mut cv = Cv::new(W, H);
    let fur = ramp6([116, 80, 54]);
    let dark = ramp6([60, 42, 32]);
    let muzzle = ramp6([178, 142, 106]);
    let cx = 28.0f32;
    if pose == Pose::Rear {
        for (x, k) in [(cx - 5.0, 1usize), (cx + 1.0, 2)] {
            cv.thick(x, 30.0, x + 0.5, FEET as f32 - 1.0, 4.6, 4.0, dark[k]);
            cv.rect(x as i32 - 3, FEET - 2, 7, 3, dark[0]);
        }
        lump(&mut cv, cx - 1.0, 23.0, 8.6, 11.0, &fur, 4, 0.05, 0.0, 0.2);
        cv.ell(cx + 2.0, 26.0, 4.0, 6.0, muzzle[2]);
        // the raised forelegs with pale claws
        for (y0, y1, k) in [(17.0f32, 9.0f32, 3usize), (20.0, 16.0, 2)] {
            cv.thick(cx + 4.0, y0, cx + 13.0, y1, 4.0, 3.2, fur[k]);
            for dy in [-1, 1] {
                cv.set(cx as i32 + 15, y1 as i32 + dy, [236, 228, 206]);
            }
        }
        lump(&mut cv, cx + 4.0, 9.5, 5.4, 5.0, &fur, 6, 0.05, 0.0, 0.1);
        lump(&mut cv, cx + 9.0, 11.0, 3.4, 2.6, &muzzle, 3, 0.05, 0.0, 0.0);
        cv.rect(cx as i32 + 11, 9, 2, 2, dark[0]);
        cv.set(cx as i32 + 8, 7, [250, 224, 150]);
        lump(&mut cv, cx + 1.0, 5.0, 1.9, 1.9, &fur, 2, 0.0, 0.0, 0.0);
        return cv;
    }
    let resting = pose == Pose::Rest;
    let by = if resting { 33.0 } else { 27.0 };
    if !resting {
        for (i, lx) in [cx + 9.0, cx + 5.5, cx - 9.0, cx - 12.5].iter().enumerate() {
            let (st, up) = if let Pose::Walk(k) = pose { crate::creatures::swing(k, i) } else { (0, false) };
            cv.thick(
                *lx,
                by + 4.0,
                *lx + st as f32,
                FEET as f32 - if up { 2.0 } else { 0.0 },
                4.4,
                3.8,
                dark[1 + i % 2],
            );
            cv.rect(*lx as i32 + st - 2, FEET - 1, 5, 2, dark[0]);
        }
    }
    lump(&mut cv, cx - 6.0, by + 1.0, 10.0, 7.6, &fur, 4, 0.05, -0.04, 0.12);
    lump(&mut cv, cx + 3.0, by - 1.0, 11.5, 8.4, &fur, 8, 0.07, 0.0, 0.18);
    lump(&mut cv, cx + 7.0, by - 6.0, 7.0, 5.0, &fur, 11, 0.08, 0.0, 0.2);
    let (hx, hy) = if pose == Pose::Graze { (cx + 17.0, by + 8.0) } else { (cx + 17.0, by + 1.0) };
    lump(&mut cv, hx, hy, 5.2, 4.8, &fur, 6, 0.05, 0.0, 0.1);
    lump(&mut cv, hx + 4.5, hy + 1.8, 3.4, 2.6, &muzzle, 3, 0.05, 0.0, 0.0);
    cv.rect(hx as i32 + 7, hy as i32, 2, 2, dark[0]);
    cv.set(hx as i32 + 2, hy as i32 - 1, [250, 224, 150]);
    lump(&mut cv, hx - 2.0, hy - 4.2, 1.9, 1.9, &fur, 2, 0.0, 0.0, 0.0);
    lump(&mut cv, hx + 2.0, hy - 4.2, 1.7, 1.7, &fur, 3, 0.0, 0.0, 0.0);
    cv
}

/// Where the eye is in the resting picture (a body with no legs, which both the dead and the held pictures start from).
fn rest_eye(s: Species) -> (i32, i32) {
    match s {
        Species::Sheep => (40, 29),
        Species::Deer => (41, 26),
        // the wild life and sharks leave no carcass; they share the hare's (unused) one
        Species::Hare | Species::Shark | Species::Wild(_) => (38, 31),
        Species::Bison => (48, 34),
        Species::Horse => (45, 23),
        Species::Goat => (40, 28),
        Species::Bear => (47, 33),
        Species::Wolf => (42, 29),
    }
}

fn cross(cv: &mut Cv, (x, y): (i32, i32)) {
    for (dx, dy) in [(-1, -1), (1, -1), (0, 0), (-1, 1), (1, 1)] {
        cv.set(x + dx, y + dy, [24, 18, 20]);
    }
}

/// A little duller than the living animal.
fn dull(c: Rgb) -> Rgb {
    let g = (c[0] as u32 + c[1] as u32 + c[2] as u32) / 3;
    [0, 1, 2].map(|i| ((c[i] as u32 * 8 + g * 2) / 10 * 9 / 10) as u8)
}

/// The legs of the standing picture: where each is (x), how thick and what colour, read off a row just above the hooves.
fn legs(s: Species) -> Vec<(f32, f32, Rgb, Rgb)> {
    let src = animal(s, Pose::Walk(0));
    let mut out = Vec::new();
    let mut x = 0;
    while x < W {
        if src.opaque(x, FEET - 4) {
            let x0 = x;
            while x < W && src.opaque(x, FEET - 4) {
                x += 1;
            }
            let col = src.get((x0 + x) / 2, FEET - 4).unwrap_or([120, 100, 80]);
            let hoof = src.get((x0 + x) / 2, FEET - 1).unwrap_or([40, 32, 30]);
            out.push(((x0 + x - 1) as f32 / 2.0, (x - x0) as f32, dull(col), dull(hoof)));
        } else {
            x += 1;
        }
    }
    out
}

/// Horizontal extent (left, right) of the animal in a picture.
fn span(cv: &Cv) -> (f32, f32) {
    let has = |x: i32| (0..H).any(|y| cv.opaque(x, y));
    let l = (0..W).find(|&x| has(x)).unwrap_or(0);
    let r = (0..W).rev().find(|&x| has(x)).unwrap_or(W - 1);
    (l as f32, r as f32)
}

/// The lowest painted row in a column of a picture.
fn bottom(cv: &Cv, x: i32) -> i32 {
    (0..H).rev().find(|&y| cv.opaque(x, y)).unwrap_or(FEET - 8)
}

fn shifted(src: &Cv, dy: i32) -> Cv {
    let mut cv = Cv::new(W, H);
    for y in 0..H {
        for x in 0..W {
            if (0..H).contains(&(y - dy)) && src.opaque(x, y - dy) {
                if let Some(c) = src.get(x, y - dy) {
                    cv.set(x, y, c);
                }
            }
        }
    }
    cv
}

/// The animal lying dead (see `carcass.rs`).
pub fn dead(s: Species) -> Cv {
    crate::carcass::carcass(s)
}

/// The animal as it is carried: lying along the shoulders with the head hanging down off one end and the legs dangling
/// limp, tied in pairs.
pub fn held(s: Species) -> Cv {
    let rest = animal(s, Pose::Rest);
    // the neck is where the head turns down about
    let pivot = match s {
        Species::Sheep => (34.0f32, 30.0f32),
        Species::Deer => (35.0, 32.0),
        Species::Hare | Species::Shark | Species::Wild(_) => (33.0, 33.0),
        Species::Bison => (41.0, 33.0),
        Species::Horse => (36.0, 31.0),
        Species::Goat => (34.0, 31.0),
        Species::Bear => (40.0, 33.0),
        Species::Wolf => (35.0, 32.0),
    };
    let ang = 1.15f32;
    let (sn, cs) = (-ang).sin_cos();
    let mut cv = Cv::new(W, H);
    for y in 0..H {
        for x in 0..W {
            // the head is the part right of the neck, swung down; the body keeps its place
            let (dx, dy) = (x as f32 - pivot.0, y as f32 - pivot.1);
            let (hx, hy) = ((pivot.0 + dx * cs - dy * sn).round() as i32, (pivot.1 + dx * sn + dy * cs).round() as i32);
            let from_head = dx > -1.0 && hx as f32 > pivot.0 && rest.opaque(hx, hy);
            let from_body = (x as f32) <= pivot.0 && rest.opaque(x, y);
            let src = if from_head {
                Some((hx, hy))
            } else if from_body {
                Some((x, y))
            } else {
                None
            };
            if let Some((sx, sy)) = src {
                if let Some(c) = rest.get(sx, sy) {
                    cv.set(x, y, dull(c));
                }
            }
        }
    }
    let (l, r) = span(&rest);
    let (mid, half) = ((l + r) / 2.0, ((r - l) / 2.0).max(8.0));
    let sample = legs(s);
    let paint =
        |i: usize| sample.get(i % sample.len().max(1)).map(|l| (l.2, l.3)).unwrap_or(([120, 100, 80], [40, 32, 30]));
    let len = if s == Species::Hare { 4.0 } else { 7.0 };
    let thick = if s == Species::Bison || s == Species::Bear { 3.6 } else { 2.0 };
    // limp legs: thigh hangs down, the shin swings out a little, the hoof turns
    for (k, (fx, out)) in [(0.40f32, 2.6f32), (0.22, 1.2), (-0.40, -2.4), (-0.58, -1.0)].iter().enumerate() {
        let x = mid + fx * half;
        let root = bottom(&cv, x.round() as i32) as f32 - 2.0;
        let (col, hoof) = paint(k);
        let knee = (x + out * 0.3, root + len * 0.55);
        cv.thick(x, root, knee.0, knee.1, thick, thick - 0.3, col);
        cv.thick(knee.0, knee.1, x + out, root + len, thick - 0.3, thick - 0.7, col);
        cv.rect((x + out) as i32 - 1, (root + len) as i32, 3, 1, hoof);
    }
    let (ex, ey) = rest_eye(s);
    let e = (
        (pivot.0 + (ex as f32 - pivot.0) * ang.cos() - (ey as f32 - pivot.1) * ang.sin()).round() as i32,
        (pivot.1 + (ex as f32 - pivot.0) * ang.sin() + (ey as f32 - pivot.1) * ang.cos()).round() as i32,
    );
    cross(&mut cv, e);
    let rest_y = match s {
        Species::Sheep | Species::Bison | Species::Bear => 33,
        Species::Hare => 35,
        _ => 34,
    };
    shifted(&cv, 24 - rest_y)
}
