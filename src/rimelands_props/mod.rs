//! The Rimelands' trees, halls, ships and monuments, drawn from scratch for the second pass.
//!
//! Every sprite is based on something that stood in Viking-age Scandinavia: the bow-sided hall and its crossed gable
//! beams, the clinker-built longship, the painted runestone and the Gotland picture stone, the ship buried in its mound,
//! the bloomery forge, the boat shed, the racks of drying cod. See `paint.rs` for the lighting model.

#![allow(clippy::too_many_arguments)]

mod halls;
mod ships;
pub use halls::*;
pub use ships::*;

use crate::canvas::{Cv, Rgb, mix, rnd, shade, vnoise};
use crate::paint::{Stone, faceted, facing, lichen6, lump, put, ramp6, specks, tone};
use crate::props::{Sprite, finish};
use crate::props::{blades, clumps};
use crate::world::smooth_path;
use std::f32::consts::{PI, TAU};

mod trees;
pub use trees::*;

mod stones;
pub use stones::*;

// ---------------------------------------------------------------------------------------------------------------
// trees
// ---------------------------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------------------------
// runestones
// ---------------------------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------------------------
// shared brushwork for the timber buildings
// ---------------------------------------------------------------------------------------------------------------

/// Light across a flat face: brighter to the upper left, so a whole building is lit as one object.
fn flat_light(x: f32, y: f32, w: f32, h: f32) -> f32 {
    0.52 - (x / w - 0.5) * 0.16 - (y / h - 0.5) * 0.1
}

/// Vertical boards between `x0..x1` and `y0..y1`: seams, grain, knots and a rain streak or two.
fn boards(cv: &mut Cv, x0: i32, y0: i32, x1: i32, y1: i32, pal: &[Rgb; 6], bw: i32, seed: u32) {
    for x in x0..x1 {
        let b = (x - x0) / bw;
        let off = ((rnd(b, 1, seed) - 0.5) * 0.14).max(-0.1);
        for y in y0..y1 {
            let seam = (x - x0) % bw == 0;
            let grain = vnoise(x as f32 * 0.9, y as f32 * 0.07, seed + b as u32) - 0.5;
            let mut l = flat_light(x as f32, y as f32, 160.0, 110.0) + off + grain * 0.22;
            if seam {
                l -= 0.22;
            } else if (x - x0) % bw == 1 {
                l += 0.06;
            }
            if rnd(x / 3, y / 5, seed + 9) > 0.985 {
                l -= 0.18;
            }
            put(cv, x, y, pal, l);
        }
    }
}

/// Horizontal logs, round in section, with the ends cut flush and a pale chink between them.
fn logs(cv: &mut Cv, x0: i32, y0: i32, x1: i32, y1: i32, pal: &[Rgb; 6], d: i32, seed: u32) {
    let rows = (y1 - y0) / d;
    for r in 0..rows {
        let ry = y0 + r * d;
        for y in 0..d {
            let u = (y as f32 + 0.5) / d as f32 * 2.0 - 1.0;
            let l = 0.5 + facing(0.0, u * -0.9, (1.0 - u * u).max(0.0).sqrt()) * 0.38;
            for x in x0..x1 {
                let g = vnoise(x as f32 * 0.12, (ry + y) as f32 * 0.8, seed + r as u32) - 0.5;
                put(cv, x, ry + y, pal, l + g * 0.18 + (rnd(r, 3, seed) - 0.5) * 0.12);
            }
        }
        cv.line(x0, ry + d - 1, x1 - 1, ry + d - 1, shade(pal[0], 0.9));
    }
}

/// A turf, shingle or thatch roof drawn row by row inside the trapezoid `(ridge, eave)`. `kind`: 0 turf, 1 shingle,
/// 2 sod and stone, 3 thatch.
fn roof(cv: &mut Cv, kind: u32, rx0: f32, rx1: f32, ex0: f32, ex1: f32, ry: i32, ey: i32, seed: u32) {
    let pals = [ramp6([86, 140, 62]), ramp6([108, 82, 62]), ramp6([102, 132, 70]), ramp6([196, 164, 88])];
    let pal = &pals[kind as usize];
    let flower = [[236, 214, 80], [226, 232, 240], [214, 90, 120]];
    for y in ry..=ey {
        let t = (y - ry) as f32 / (ey - ry) as f32;
        // the eave bows out a little in the middle, as a hall's ridge does
        let bow = (t * PI).sin() * 3.0;
        let xl = rx0 + (ex0 - rx0) * t.powf(0.92) - bow;
        let xr = rx1 + (ex1 - rx1) * t.powf(0.92) + bow;
        for x in xl as i32..=xr as i32 {
            let mut l = 0.55 - (x as f32 - 80.0) / 160.0 * 0.2 - t * 0.12;
            let n = vnoise(x as f32 * 0.2, y as f32 * 0.35, seed) - 0.5;
            match kind {
                0 | 2 => {
                    // strips of turf, each with its own tone, and tufts along the joints
                    let row = (y - ry) / 5;
                    let strip = ((x as f32 + row as f32 * 7.0) / 11.0).floor();
                    l += (rnd(strip as i32, row, seed) - 0.5) * 0.22 + n * 0.2;
                    if (y - ry) % 5 == 0 {
                        l -= 0.14;
                    }
                    if kind == 2 && rnd(x / 4, y / 4, seed + 3) > 0.9 {
                        l = 0.32 + rnd(x, y, seed) * 0.1;
                    }
                }
                1 => {
                    // overlapping shingle rows, each one a little different
                    let row = (y - ry) / 4;
                    let sx = x + (row % 2) * 3;
                    let sh = sx / 6;
                    l += (rnd(sh, row, seed) - 0.5) * 0.22 + n * 0.12;
                    if (y - ry) % 4 == 3 {
                        l -= 0.22;
                    } else if (y - ry) % 4 == 0 {
                        l += 0.08;
                    }
                    if sx % 6 == 0 {
                        l -= 0.14;
                    }
                }
                _ => {
                    // thatch: long vertical streaks, bound with a rope at intervals and ragged at the eave
                    let st = vnoise(x as f32 * 0.8, y as f32 * 0.05, seed) - 0.5;
                    l += st * 0.4;
                    if (y - ry) % 14 == 7 {
                        l -= 0.16;
                    }
                }
            }
            if kind == 3 && y > ey - 4 && rnd(x, y, seed + 5) < (y - (ey - 4)) as f32 * 0.25 {
                continue;
            }
            put(cv, x, y, pal, l);
        }
    }
    // grass, flowers and a few stones along the ridge
    if kind != 1 && kind != 3 {
        for x in (rx0 as i32)..(rx1 as i32) {
            let h = 2 + (rnd(x, 1, seed) * 3.0) as i32;
            for k in 0..h {
                put(cv, x, ry - k, pal, 0.6 + k as f32 * 0.1 - 0.15);
            }
            if rnd(x, 2, seed) > 0.9 {
                cv.set(x, ry - h, flower[(rnd(x, 3, seed) * 3.0) as usize]);
            }
        }
    } else {
        // the ridge piece of the shingled and thatched roof
        cv.line(rx0 as i32, ry - 1, rx1 as i32, ry - 1, pal[4]);
        cv.line(rx0 as i32, ry, rx1 as i32, ry, pal[2]);
    }
}

/// A carved door frame: two posts and a lintel with knotwork picked out in a lighter wood, and the dark opening.
fn carved_door(cv: &mut Cv, x: i32, y: i32, w: i32, h: i32, pal: &[Rgb; 6], seed: u32) {
    cv.rect(x, y, w, h, [22, 16, 18]);
    cv.rect(x + 1, y + 1, w - 2, h - 1, [32, 22, 22]);
    for k in 0..h {
        let c = if (k / 2 + (k % 4 == 0) as i32) % 2 == 0 { pal[5] } else { pal[3] };
        cv.set(x - 2, y + k, shade(c, 0.85));
        cv.set(x - 1, y + k, c);
        cv.set(x + w, y + k, shade(c, 0.7));
        cv.set(x + w + 1, y + k, shade(c, 0.55));
    }
    cv.rect(x - 3, y - 4, w + 6, 4, pal[4]);
    for k in 0..(w + 6) {
        if (k / 2 + (rnd(k, 1, seed) * 2.0) as i32) % 3 == 0 {
            cv.set(x - 3 + k, y - 3, pal[1]);
        }
    }
    cv.line(x - 3, y - 4, x + w + 2, y - 4, pal[5]);
    // the threshold stone
    cv.rect(x - 2, y + h, w + 4, 2, [150, 144, 140]);
    cv.line(x - 2, y + h, x + w + 1, y + h, [196, 188, 178]);
}

// ---------------------------------------------------------------------------------------------------------------
// the hall
// ---------------------------------------------------------------------------------------------------------------
