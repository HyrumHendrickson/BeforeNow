//! The Green Hollows' buildings, boats and monuments, designed from scratch for the second pass: each one has its own
//! silhouette and construction rather than being a recolour of the old sprite. See `paint.rs` for the lighting model.

#![allow(clippy::too_many_arguments)]

mod more;
pub use more::*;

use crate::canvas::{Cv, Rgb, mix, rnd, shade, vnoise};
use crate::hollows::blades;
use crate::paint::{facing, lump, ramp6, specks, tone};
use crate::props::{Sprite, finish};

fn disc(cv: &mut Cv, cx: f32, cy: f32, r: f32, pal: &[Rgb; 6], lift: f32) {
    lump(cv, cx, cy, r, r, pal, (cx * 7.0 + cy * 13.0) as u32, 0.03, lift, 0.0);
}

/// An Iron Age roundhouse: a thick bell of thatch with a smoke cap, a lime-washed wattle wall on a stone plinth, and a
/// gabled porch over the door. `v` picks what leans against it: a woodpile, a drying rack, clay pots, or nothing.
pub fn roundhouse(v: u32) -> Sprite {
    let (w, h) = (116, 92);
    let mut cv = Cv::new(w, h);
    let cx = 58.0f32;
    let daub = ramp6([238, 216, 174]);
    let wood = ramp6([120, 78, 46]);
    let straw = ramp6([214, 166, 66]);
    let plinth = ramp6([142, 146, 156]);
    let moss = ramp6([86, 150, 54]);
    let earth = ramp6([120, 92, 64]);

    // the drip ring round the foot: trodden earth and pebbles where the thatch sheds its water
    for y in 70..90 {
        for x in 14..102 {
            let (dx, dy) = ((x as f32 + 0.5 - cx) / 37.0, (y as f32 + 0.5 - 80.0) / 10.5);
            let r = dx * dx + dy * dy;
            if r < 1.0 && (r > 0.62 || rnd(x, y, 3) < 0.3) {
                let l = 0.38 + (1.0 - r) * 0.2 + (rnd(x / 2, y / 2, 5) - 0.5) * 0.3;
                cv.set(x, y, earth[tone(l, x, y, 0.5)]);
            }
        }
    }
    for i in 0..26 {
        let a = i as f32 / 26.0 * std::f32::consts::TAU;
        let (x, y) = (cx + a.cos() * 34.5, 80.0 + a.sin() * 9.0);
        if a.sin() > -0.1 {
            disc(&mut cv, x, y, 1.7 + rnd(i, 1, 6) * 1.2, &plinth, -0.05);
        }
    }

    // the wall: lime-washed daub between oak posts, with bare wattle where the daub has fallen, on a stone plinth
    for y in 40..90 {
        for x in 26..91 {
            let u = (x as f32 + 0.5 - cx) / 31.0;
            if u.abs() > 1.0 {
                continue;
            }
            let bottom = 79.0 + 6.5 * (1.0 - u * u).sqrt();
            let yf = y as f32;
            if yf > bottom {
                continue;
            }
            let nz = (1.0 - u * u).max(0.0).sqrt();
            let d = facing(u * 0.85, 0.0, nz);
            let mut l = 0.44 + d * 0.34;
            let c;
            if yf > bottom - 8.0 {
                // plinth, in rough courses
                let row = ((yf - (bottom - 8.0)) / 3.0) as i32;
                let joint = ((x + row * 5) % 9 == 0) || ((yf - (bottom - 8.0)) as i32) % 3 == 2;
                l += if joint { -0.22 } else { 0.0 } + (rnd((x + row * 5) / 9, row, 3) - 0.5) * 0.24;
                let mut pc = plinth[tone(l, x, y, 0.4)];
                if vnoise(x as f32 * 0.3, y as f32 * 0.3, 7) > 0.6 && u > -0.3 {
                    pc = moss[tone(l, x, y, 0.4)];
                }
                c = pc;
            } else {
                // posts at even angles round the drum, narrowing towards the edge
                let ang = (u.clamp(-1.0, 1.0)).asin();
                let post_at = (ang / 0.42).round() * 0.42;
                let near = ((ang - post_at) * 31.0 * nz).abs();
                if near < 1.5 + nz * 0.6 {
                    let edge = if ang - post_at < 0.0 { 0.1 } else { -0.06 };
                    c = wood[tone(l - 0.02 + edge, x, y, 0.4)];
                } else {
                    // streaks of lime wash, hairline cracks and bare wattle
                    l += (vnoise(x as f32 * 0.5, y as f32 * 0.05, 11) - 0.5) * 0.14;
                    if vnoise(x as f32 * 0.19, y as f32 * 0.23, 5) > 0.69 {
                        // the wattle: woven hazel rods, light on top and dark in the gaps
                        let weave = ((x + y) % 4 < 2) ^ ((x - y).rem_euclid(4) < 2);
                        c = if weave { wood[tone(l + 0.1, x, y, 0.3)] } else { wood[tone(l - 0.3, x, y, 0.3)] };
                    } else {
                        c = daub[tone(l, x, y, 0.5)];
                    }
                }
            }
            cv.set(x, y, c);
        }
    }

    // the roof: a bell of thatch, steep at the top and flaring at the eaves
    let roof_hw = |y: f32| 47.0 * ((y - 12.0) / 38.0).clamp(0.0, 1.0).powf(1.12);
    let eave_y = |dx: f32| 50.0 + 9.0 * (1.0 - (dx / 47.0).powi(2)).max(0.0).sqrt();
    for y in 6..66 {
        for x in 8..108 {
            let dx = x as f32 + 0.5 - cx;
            let yf = y as f32;
            let inside = if yf <= 50.0 {
                dx.abs() <= roof_hw(yf)
            } else {
                dx.abs() < 47.0 && yf < eave_y(dx) + (rnd(x, 2, 8) - 0.5) * 2.4
            };
            if !inside || y < 12 {
                continue;
            }
            let hw = if yf <= 50.0 { roof_hw(yf).max(1.0) } else { 47.0 };
            let u = (dx / hw).clamp(-1.0, 1.0);
            // courses of thatch curve round the cone; each bundle is a streak running down the slope
            let curve = u * u * 3.5;
            let rows = (yf - 12.0 + curve) / 4.4;
            let (course, within) = (rows.floor() as i32, rows.fract());
            let bundle = (dx / hw.max(6.0) * 13.0 + (course % 2) as f32 * 0.5).floor() as i32;
            let d = facing(u * 0.95, -0.18, 0.45);
            let mut l = 0.46 + d * 0.38 + (rnd(bundle, course, 4) - 0.5) * 0.26;
            if within > 0.78 {
                l -= 0.16; // the shadow under each course
            } else if within < 0.16 {
                l += 0.08;
            }
            // weathering: a slow darkening, and a seam between neighbouring bundles
            l -= (vnoise(x as f32 * 0.09, yf * 0.11, 21) - 0.5) * 0.16;
            let seam = (dx / hw.max(6.0) * 13.0 + (course % 2) as f32 * 0.5).fract();
            if !(0.1..=0.9).contains(&seam) {
                l -= 0.12;
            }
            let mut c = straw[tone(l, x, y, 0.5)];
            // moss in the damp, shaded lower part
            if u > -0.15 && yf > 30.0 && within > 0.3 && vnoise(x as f32 * 0.3, yf * 0.35, 17) > 0.78 {
                c = moss[tone(l - 0.04, x, y, 0.5)];
            }
            cv.set(x, y, c);
        }
    }
    // hazel rods lashed along the thatch every few courses
    for k in 0..4 {
        let y0 = 21.0 + k as f32 * 8.0;
        for x in 8..108 {
            let dx = x as f32 + 0.5 - cx;
            if dx.abs() < roof_hw(y0) - 1.0 {
                let u = dx / roof_hw(y0).max(1.0);
                let yy = (y0 + u * u * 3.5) as i32;
                if cv.opaque(x, yy) {
                    cv.set(x, yy, wood[if dx < 0.0 { 4 } else { 2 }]);
                }
            }
        }
    }
    // the shadow of the eaves on the wall below them
    for x in 26..91 {
        let dx = x as f32 + 0.5 - cx;
        let e = eave_y(dx);
        for y in (e as i32 + 1)..(e as i32 + 5) {
            if let Some(c) = cv.get(x, y) {
                if !straw.contains(&c) {
                    cv.set(x, y, shade(c, 0.7 + (y as f32 - e) * 0.04));
                }
            }
        }
    }

    // the smoke cap: a little thatched turret on the ridge with a dark mouth, and crossed finials
    for y in 6..19 {
        let hw = 2.0 + (y as f32 - 6.0) * 0.4;
        for x in (cx - hw) as i32..=(cx + hw) as i32 {
            let u = (x as f32 + 0.5 - cx) / hw.max(1.0);
            let l = 0.46 + facing(u * 0.85, -0.2, 0.5) * 0.34 + ((y / 3) % 2) as f32 * 0.06;
            cv.set(x, y, straw[tone(l, x, y, 0.5)]);
        }
    }
    cv.rect(55, 13, 7, 4, wood[0]);
    cv.rect(56, 13, 5, 1, wood[2]);
    cv.line(54, 7, 51, 2, wood[3]);
    cv.line(62, 7, 65, 2, wood[2]);
    cv.line(52, 4, 56, 7, wood[4]);

    // the porch: a gabled frame of oak and shingle over the door, standing out in front of the eaves
    let shingle = ramp6([158, 98, 56]);
    for y in 50..74 {
        for x in (cx as i32 - 21)..=(cx as i32 + 21) {
            let (xf, yf) = (x as f32 + 0.5, y as f32);
            let dxp = (xf - cx).abs();
            let slope = 51.0 + dxp * 0.62;
            if dxp > 21.0 {
                continue;
            }
            if yf >= slope && yf < slope + 6.0 {
                // two bands of oak shingles, lit on the left
                let row = ((yf - slope) / 2.0) as i32;
                let l = 0.5 + if xf < cx { 0.08 } else { -0.06 } + (rnd((x + row * 3) / 3, row, 7) - 0.5) * 0.2
                    - ((yf - slope) / 6.0) * 0.16;
                cv.set(x, y, shingle[tone(l, x, y, 0.5)]);
            } else if yf >= slope + 6.0 && yf < 70.0 && dxp < 16.5 {
                // the gable end: lime-washed daub in an oak frame with a cross brace
                let brace = ((xf - cx).abs() - (yf - 56.0).abs()).abs() < 0.9;
                let c = if brace || dxp > 15.0 {
                    wood[tone(0.4, x, y, 0.3)]
                } else {
                    daub[tone(0.42 + (rnd(x / 2, y / 2, 4) - 0.5) * 0.1, x, y, 0.4)]
                };
                cv.set(x, y, c);
            }
        }
    }
    cv.rect(cx as i32 - 1, 51, 2, 2, wood[4]);
    // door posts, lintel and the recessed door
    cv.rect(cx as i32 - 14, 72, 4, 14, wood[3]);
    cv.rect(cx as i32 - 14, 72, 1, 14, wood[5]);
    cv.rect(cx as i32 + 10, 72, 4, 14, wood[2]);
    cv.rect(cx as i32 - 17, 69, 34, 3, wood[4]);
    cv.rect(cx as i32 - 17, 71, 34, 1, wood[1]);
    for x in cx as i32 - 10..cx as i32 + 10 {
        for y in 73..86 {
            let ember = ((x as f32 - (cx - 10.0)) / 20.0).clamp(0.0, 1.0);
            let c = if (x - (cx as i32 - 10)) < 8 {
                mix([40, 22, 20], [238, 150, 60], (0.5 - ember * 1.6).max(0.0) * 0.5)
            } else {
                [26, 18, 20]
            };
            cv.set(x, y, c);
        }
    }
    // the door, standing ajar on its left hinge
    for y in 73..86 {
        for x in cx as i32 + 3..cx as i32 + 10 {
            let plank = (x - (cx as i32 + 3)) / 2;
            cv.set(x, y, wood[tone(0.34 + plank as f32 * 0.04 + (rnd(x, y / 3, 2) - 0.5) * 0.1, x, y, 0.4)]);
        }
    }
    cv.rect(cx as i32 + 4, 78, 5, 1, [58, 60, 70]);
    // a worn stone threshold and a step
    cv.rect(cx as i32 - 14, 86, 28, 2, plinth[4]);
    cv.rect(cx as i32 - 14, 88, 28, 1, plinth[1]);
    cv.rect(cx as i32 - 12, 85, 24, 1, plinth[3]);

    // what leans against it
    match v % 4 {
        0 => {
            // a stacked woodpile: split logs with pale ends
            for row in 0..3 {
                for i in 0..(5 - row) {
                    let (x, y) = (91.0 + i as f32 * 4.6 + row as f32 * 2.3, 86.0 - row as f32 * 4.2);
                    disc(&mut cv, x, y, 2.5, &wood, if (i + row) % 2 == 0 { 0.0 } else { -0.08 });
                    cv.set(x as i32 - 1, y as i32 - 1, [226, 192, 138]);
                    cv.set(x as i32, y as i32 - 1, [214, 176, 120]);
                }
            }
            cv.line(90, 74, 90, 87, wood[1]);
            cv.line(113, 74, 113, 87, wood[1]);
        }
        1 => {
            // a drying rack: a frame with bundles of herbs and strings of fish
            cv.line(12, 88, 14, 62, wood[3]);
            cv.line(34, 88, 32, 62, wood[2]);
            cv.line(11, 64, 35, 64, wood[4]);
            for i in 0..5 {
                let x = 15 + i * 4;
                let herb = ramp6(if i % 2 == 0 { [92, 150, 60] } else { [186, 168, 88] });
                cv.line(x, 65, x, 69, wood[1]);
                lump(&mut cv, x as f32, 72.0, 1.8, 3.4, &herb, i as u32 + 3, 0.1, 0.0, 0.2);
            }
        }
        2 => {
            // three clay pots and a sack of grain
            let clay = ramp6([188, 104, 62]);
            for (x, y, r) in [(94.0f32, 82.0f32, 4.6f32), (102.0, 84.0, 5.4), (108.0, 79.0, 3.8)] {
                lump(&mut cv, x, y, r, r * 1.08, &clay, x as u32, 0.03, 0.0, 0.0);
                cv.ell(x, y - r * 0.8, r * 0.55, 1.1, [34, 22, 24]);
                cv.line(x as i32 - r as i32 + 1, y as i32 - 1, x as i32 + r as i32 - 1, y as i32 - 1, clay[1]);
            }
            let sack = ramp6([208, 186, 138]);
            lump(&mut cv, 96.0, 74.0, 5.0, 5.8, &sack, 9, 0.06, 0.0, 0.1);
            cv.line(93, 69, 99, 69, sack[1]);
        }
        _ => {}
    }
    let g = ramp6([84, 152, 58]);
    blades(&mut cv, cx, 88.5, 40.0, 26, &g, 5);
    specks(&mut cv, 10, 8, 106, 86, &straw, 30, 8);
    finish(cv, 58, 84)
}

// ---------------------------------------------------------------------------------------------------------------
// shared helpers
// ---------------------------------------------------------------------------------------------------------------

/// Linear interpolation of a left-to-right path at `x`.
fn edge_y(path: &[(f32, f32)], x: f32) -> f32 {
    for w in path.windows(2) {
        if (x >= w[0].0 && x <= w[1].0) || (x <= w[0].0 && x >= w[1].0) {
            let t = if (w[1].0 - w[0].0).abs() < 1e-3 { 0.0 } else { (x - w[0].0) / (w[1].0 - w[0].0) };
            return w[0].1 + (w[1].1 - w[0].1) * t;
        }
    }
    path.last().map_or(0.0, |p| p.1)
}

/// A thick limb or pole lit as a cylinder: three parallel strokes, light on the upper left.
fn pole(cv: &mut Cv, a: (f32, f32), b: (f32, f32), w: f32, pal: &[Rgb; 6]) {
    cv.thick(a.0 + 0.6, a.1 + 0.6, b.0 + 0.6, b.1 + 0.6, w, w * 0.9, pal[1]);
    cv.thick(a.0, a.1, b.0, b.1, w * 0.8, w * 0.7, pal[3]);
    cv.thick(a.0 - 0.5, a.1 - 0.5, b.0 - 0.5, b.1 - 0.5, w * 0.35, w * 0.3, pal[5]);
}

// ---------------------------------------------------------------------------------------------------------------
// the hide boat
// ---------------------------------------------------------------------------------------------------------------

/// A currach: a hide-skinned boat on a frame of bent laths, with a high prow, thwarts and a pair of oars.
pub fn currach(v: u32) -> Sprite {
    use crate::world::smooth_path;
    let (w, h) = (104, 60);
    let mut cv = Cv::new(w, h);
    let hide = ramp6([164, 108, 60]);
    let inner = ramp6([150, 100, 62]);
    let ash = ramp6([206, 160, 96]);
    let rope = ramp6([196, 176, 120]);
    // shadow on the water: a dithered patch under the hull
    for y in 30..52 {
        for x in 8..98 {
            let (dx, dy) = ((x as f32 - 52.0) / 46.0, (y as f32 - 42.0) / 9.0);
            if dx * dx + dy * dy < 1.0 && (x + y) % 2 == 0 {
                cv.set(x, y, [24, 74, 112]);
            }
        }
    }
    let top_near =
        smooth_path(&[(6.0, 24.0), (16.0, 31.0), (34.0, 36.0), (54.0, 37.0), (74.0, 34.0), (88.0, 25.0), (96.0, 11.0)]);
    let top_far = smooth_path(&[(8.0, 22.0), (26.0, 25.0), (52.0, 26.0), (76.0, 23.0), (90.0, 16.0), (96.0, 9.0)]);
    let bottom =
        smooth_path(&[(8.0, 27.0), (18.0, 38.0), (36.0, 46.0), (56.0, 47.0), (74.0, 43.0), (88.0, 32.0), (96.0, 14.0)]);
    // the inside of the far wall and the floor: dark hide between the ribs
    let mut inside: Vec<(f32, f32)> = top_far.clone();
    inside.extend(top_near.iter().rev());
    cv.poly_with(&inside, |x, y| {
        let t = ((y as f32 - edge_y(&top_far, x as f32)) / 12.0).clamp(0.0, 1.0);
        inner[tone(0.12 + t * 0.3, x, y, 0.4)]
    });
    // ribs: bent laths across the inside
    for k in 0..12 {
        let x = 14.0 + k as f32 * 6.4;
        let (y0, y1) = (edge_y(&top_far, x), edge_y(&top_near, x));
        for s in 0..=8 {
            let t = s as f32 / 8.0;
            let bow = (t * std::f32::consts::PI).sin() * 1.6;
            cv.set((x + bow) as i32, (y0 + (y1 - y0) * t) as i32, ash[if t < 0.5 { 4 } else { 3 }]);
        }
    }
    // thwarts: three planks across the boat, with a lit top edge
    for tx in [30.0f32, 52.0, 72.0] {
        let (y0, y1) = (edge_y(&top_far, tx) - 1.0, edge_y(&top_near, tx) - 1.0);
        cv.thick(tx, y0, tx + 1.0, y1, 3.0, 3.0, ash[2]);
        cv.thick(tx - 1.0, y0, tx, y1, 1.0, 1.0, ash[5]);
    }
    // a coil of rope and a net in the bottom of the boat
    if v % 2 == 0 {
        for r in 0..3 {
            cv.ell(41.0, 33.0 - r as f32 * 0.4, 5.0 - r as f32, 2.0, rope[2 + r % 2]);
        }
    } else {
        lump(&mut cv, 62.0, 31.0, 6.0, 3.4, &ramp6([186, 170, 120]), 3, 0.2, 0.0, 0.4);
    }
    // the hull seen from outside: taut hide from the gunwale down to the waterline
    let mut hull: Vec<(f32, f32)> = top_near.clone();
    hull.extend(bottom.iter().rev());
    cv.poly_with(&hull, |x, y| {
        let (yt, yb) = (edge_y(&top_near, x as f32), edge_y(&bottom, x as f32));
        let t = ((y as f32 - yt) / (yb - yt).max(1.0)).clamp(0.0, 1.0);
        // lit along the top, shadowed underneath, brighter towards the stern where the light comes from
        let mut l = 0.64 - t * 0.5 + (0.5 - x as f32 / 104.0) * 0.14 + (rnd(x / 2, y / 2, 5) - 0.5) * 0.08;
        // seams of the hide, sewn with thread
        let seam = (x * 7 + (y as f32 * 0.3) as i32 * 3) % 31 == 0;
        if seam {
            l -= 0.16;
        }
        // tar patches over the old repairs
        let tar = vnoise(x as f32 * 0.16, y as f32 * 0.3, 4 + v) > 0.74;
        if tar {
            return [48, 36, 30];
        }
        hide[tone(l, x, y, 0.5)]
    });
    // the gunwale: a rail of ash along the top edge, and the lashings that bind it
    for x in 6..96 {
        let y = edge_y(&top_near, x as f32);
        cv.set(x, y as i32 - 1, ash[5]);
        cv.set(x, y as i32, ash[3]);
        cv.set(x, y as i32 + 1, ash[1]);
        if x % 9 == 0 {
            cv.set(x, y as i32 + 2, rope[4]);
            cv.set(x, y as i32 + 3, rope[2]);
        }
    }
    // foam and a wet line at the waterline
    for x in 10..96 {
        let y = edge_y(&bottom, x as f32) as i32;
        if rnd(x, 3, 9 + v) < 0.6 {
            cv.set(x, y, [236, 248, 252]);
        }
        if rnd(x, 4, 9) < 0.3 {
            cv.set(x, y + 1, [176, 226, 240]);
        }
    }
    // the prow: a stem post that curls over, wrapped in rope
    cv.thick(94.0, 14.0, 98.0, 4.0, 3.0, 2.0, ash[3]);
    cv.thick(97.0, 5.0, 94.0, 2.0, 2.0, 1.4, ash[4]);
    for k in 0..3 {
        cv.line(93, 10 - k * 2, 97, 9 - k * 2, rope[3 + (k % 2) as usize]);
    }
    cv.set(94, 3, ash[5]);
    // the stern: a short post and a steering oar
    cv.thick(7.0, 22.0, 4.0, 14.0, 2.4, 2.0, ash[3]);
    // two oars at the rowlocks, blades dipped in the water
    for (x0, x1) in [(36.0f32, 26.0f32), (66.0, 56.0)] {
        pole(&mut cv, (x0, 33.0), (x1, 54.0), 1.8, &ash);
        lump(&mut cv, x1 - 1.0, 55.0, 3.6, 2.2, &ash, x0 as u32, 0.05, 0.0, 0.0);
        cv.set(x0 as i32, 33, rope[4]);
    }
    finish(cv, 52, 38)
}

// ---------------------------------------------------------------------------------------------------------------
// the chambered barrow
// ---------------------------------------------------------------------------------------------------------------
