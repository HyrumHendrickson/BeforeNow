//! The Green Hollows' buildings, boats and monuments, designed from scratch for the second pass: each one has its own
//! silhouette and construction rather than being a recolour of the old sprite. See `paint.rs` for the lighting model.

#![allow(clippy::too_many_arguments)]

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

/// A chambered long barrow: a turf mound that melts into the meadow at its foot, a curved forecourt of dry-stone
/// walling and a lintelled passage into the dark. There is no outline; the edge breaks up into tufts and earth.
pub fn barrow() -> Sprite {
    use crate::paint::{Stone, faceted, lichen6};
    let (w, h) = (136, 80);
    let mut cv = Cv::new(w, h);
    let grass = ramp6([100, 158, 62]);
    let dry = ramp6([150, 160, 78]);
    let earth = ramp6([140, 110, 78]);
    let stone = ramp6([150, 152, 160]);
    let (cx, cy) = (68.0f32, 52.0f32);
    // the cast shadow on the meadow to the lower right, as a dither of darker turf
    for y in 40..78 {
        for x in 60..134 {
            let (dx, dy) = ((x as f32 - 92.0) / 40.0, (y as f32 - 64.0) / 10.0);
            if dx * dx + dy * dy < 1.0 && (x + y) % 2 == 0 {
                cv.set(x, y, [58, 112, 50]);
            }
        }
    }
    // the mound as a lit dome whose foot is dithered into the ground
    for y in 10..76 {
        for x in 6..130 {
            let dx = (x as f32 + 0.5 - cx) / 58.0;
            let top = cy - 36.0 * (1.0 - dx * dx).max(0.0).sqrt();
            let foot = cy + 15.0 * (1.0 - dx * dx).max(0.0).sqrt() + (vnoise(x as f32 * 0.2, 3.0, 5) - 0.5) * 4.0;
            let yf = y as f32 + 0.5;
            if dx.abs() >= 1.0 || yf < top || yf > foot {
                continue;
            }
            // distance from the foot fades the mound into the meadow
            let fade = (foot - yf) / 6.0;
            if fade < 1.0 && dither_pick(x, y) > fade {
                continue;
            }
            let dy = (yf - cy) / 36.0;
            let r2 = (dx * dx + dy * dy).min(1.0);
            let nz = (1.0 - r2).sqrt();
            let d = facing(dx * 0.9, dy * 0.9, nz);
            let n = vnoise(x as f32 * 0.14, yf * 0.18, 8);
            let mut l = 0.58 + d * 0.3 + (n - 0.5) * 0.22;
            // grazing paths, and drier turf on the crown
            let pal = if n > 0.64 && yf < cy - 10.0 { &dry } else { &grass };
            if vnoise(x as f32 * 0.35, yf * 0.08, 2) > 0.76 {
                l -= 0.1;
            }
            cv.set(x, y, pal[tone(l, x, y, 0.55)]);
        }
    }
    // blades and flowers over the face of the mound
    for i in 0..150 {
        let (x, y) = (14 + (rnd(i, 7, 4) * 108.0) as i32, 18 + (rnd(i, 8, 4) * 52.0) as i32);
        let Some(t) = cv.get(x, y).and_then(|c| grass.iter().position(|p| *p == c)) else { continue };
        let up = grass[(t + 1).min(5)];
        cv.set(x, y, up);
        cv.set(x, y - 1, up);
        cv.set(x + 1, y, grass[t.saturating_sub(1)]);
    }
    for i in 0..22 {
        let (x, y) = (24 + (rnd(i, 1, 6) * 86.0) as i32, 22 + (rnd(i, 2, 6) * 26.0) as i32);
        if cv.opaque(x, y) {
            cv.set(x, y, [[252, 246, 226], [252, 214, 70], [236, 130, 168]][i as usize % 3]);
        }
    }
    // a hawthorn on the crown
    let thorn = ramp6([70, 132, 60]);
    lump(&mut cv, 82.0, 21.0, 8.0, 6.0, &thorn, 4, 0.2, -0.02, 0.2);
    for i in 0..8 {
        cv.set(77 + (rnd(i, 1, 3) * 11.0) as i32, 18 + (rnd(i, 2, 3) * 6.0) as i32, [250, 240, 236]);
    }
    cv.rect(81, 26, 2, 3, [78, 56, 42]);
    // the forecourt: curved dry-stone walls running in to the entrance, in courses
    let wall = |pts: &[(f32, f32)], seed: u32, cv: &mut Cv| {
        let st = Stone { pal: &stone, round: 3.0, facets: 3, strata: 0.08, grain: 0.14, seed, lift: 0.0 };
        faceted(cv, pts, &st, None);
    };
    wall(&[(30.0, 66.0), (36.0, 52.0), (50.0, 44.0), (56.0, 44.0), (56.0, 66.0)], 3, &mut cv);
    wall(&[(82.0, 44.0), (88.0, 44.0), (102.0, 52.0), (108.0, 66.0), (82.0, 66.0)], 4, &mut cv);
    for (x0, x1, y0, y1) in [(30, 56, 44, 66), (82, 108, 44, 66)] {
        for y in (y0..y1).step_by(4) {
            for x in x0..x1 {
                if let Some(c) = cv.get(x, y) {
                    if stone.contains(&c) {
                        cv.set(x, y, stone[1]);
                    }
                }
            }
        }
        for y in (y0..y1).step_by(4) {
            for x in (x0..x1).step_by(7) {
                let xx = x + (y / 4 % 2) * 3;
                for k in 0..4 {
                    if let Some(c) = cv.get(xx, y + k) {
                        if stone.contains(&c) {
                            cv.set(xx, y + k, stone[1]);
                        }
                    }
                }
            }
        }
    }
    // the passage: dark, with two lit jambs and a great lintel across the top
    cv.rect(56, 48, 26, 18, [16, 12, 24]);
    cv.rect(56, 48, 26, 3, [30, 24, 40]);
    for k in 0..3 {
        cv.rect(60 + k * 4, 54 + k * 2, 18 - k * 8, 1, [38, 32, 52]);
    }
    let jamb = |x0: f32| [(x0, 67.0), (x0 + 0.4, 46.0), (x0 + 7.0, 46.0), (x0 + 7.4, 67.0)];
    let st = Stone { pal: &stone, round: 3.0, facets: 2, strata: 0.04, grain: 0.12, seed: 8, lift: 0.04 };
    faceted(&mut cv, &jamb(49.0), &st, None);
    faceted(&mut cv, &jamb(82.0), &st, None);
    let st = Stone { round: 4.0, facets: 4, seed: 9, lift: -0.02, ..st };
    faceted(&mut cv, &[(46.0, 47.0), (47.0, 36.0), (91.0, 36.0), (92.0, 47.0)], &st, None);
    lichen6(&mut cv, 3, 14, (44, 36, 94, 66));
    // kerb stones round the foot, and a trodden apron of earth in front of the door
    for i in 0..9 {
        let a = i as f32 / 8.0;
        let x = 14.0 + a * 108.0;
        let y = cy + 14.0 * (1.0 - ((x - cx) / 58.0).powi(2)).max(0.0).sqrt() + 1.0;
        if (x - cx).abs() < 22.0 {
            continue;
        }
        let r = 3.2 + rnd(i, 1, 7) * 1.6;
        lump(&mut cv, x, y, r * 1.3, r * 0.8, &stone, i as u32 + 5, 0.1, -0.04, 0.2);
    }
    for y in 66..76 {
        for x in 50..90 {
            let (dx, dy) = ((x as f32 - 70.0) / 20.0, (y as f32 - 66.0) / 9.0);
            if dx * dx + dy * dy < 1.0 && dither_pick(x, y) > (dx * dx + dy * dy) * 0.9 {
                cv.set(x, y, earth[tone(0.5 + (rnd(x, y, 2) - 0.5) * 0.3, x, y, 0.4)]);
            }
        }
    }
    finish(cv, 68, 68)
}

/// An ordered-dither threshold in 0..1 for fading a pixel in or out.
fn dither_pick(x: i32, y: i32) -> f32 {
    const M: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    (M[(y & 3) as usize][(x & 3) as usize] as f32 + 0.5) / 16.0
}

// ---------------------------------------------------------------------------------------------------------------
// the druid's cauldron
// ---------------------------------------------------------------------------------------------------------------

/// A cauldron hung from a tripod of lashed poles over a ring of stones, with embers below and herbs drying above.
pub fn cauldron() -> Sprite {
    let (w, h) = (64, 64);
    let mut cv = Cv::new(w, h);
    let wood = ramp6([140, 98, 58]);
    let iron = ramp6([76, 86, 116]);
    let soot = ramp6([62, 50, 54]);
    let cx = 32.0f32;
    // the ring of stones and the bed of ash and embers
    cv.ell(cx, 54.0, 17.0, 6.6, soot[1]);
    cv.ell(cx, 54.0, 13.5, 4.8, [30, 22, 26]);
    for i in 0..9 {
        let a = i as f32 / 9.0 * std::f32::consts::TAU + 0.3;
        let (x, y) = (cx + a.cos() * 16.5, 54.0 + a.sin() * 6.2);
        if a.sin() < 0.0 {
            disc(&mut cv, x, y, 3.0, &soot, -0.06);
        }
    }
    // back leg of the tripod first
    pole(&mut cv, (cx, 9.0), (cx + 2.0, 47.0), 2.4, &wood);
    // the pot hangs on a chain from the lashing
    for k in 0..7 {
        cv.set(cx as i32 + (k % 2), 12 + k * 2, if k % 2 == 0 { iron[4] } else { iron[1] });
    }
    // flames licking up under the pot
    let flame = ramp6([255, 150, 40]);
    for (x, h) in [(-7.0f32, 7.0f32), (-3.0, 11.0), (1.0, 13.0), (5.0, 9.0), (8.0, 6.0)] {
        lump(&mut cv, cx + x, 50.0 - h * 0.5, 2.2, h * 0.55, &flame, (x * 9.0) as u32 + 40, 0.15, 0.1, 0.0);
    }
    for (x, y) in [(cx - 3.0, 52.0), (cx + 2.0, 51.0), (cx + 5.0, 53.0)] {
        cv.set(x as i32, y as i32, [255, 236, 130]);
    }
    // the pot: a squat iron sphere with a rolled rim and the brew glowing in the mouth
    lump(&mut cv, cx, 37.0, 13.0, 11.5, &iron, 5, 0.02, 0.0, 0.0);
    cv.rect(21, 31, 3, 2, iron[5]);
    cv.rect(24, 29, 3, 1, iron[5]);
    cv.ell(cx, 27.8, 12.6, 4.2, iron[2]);
    cv.ell(cx, 27.4, 11.8, 3.5, iron[0]);
    cv.ell(cx, 27.8, 10.2, 2.7, [86, 184, 80]);
    cv.ell(cx, 27.4, 7.6, 1.8, [176, 236, 96]);
    for i in 0..6 {
        cv.set(cx as i32 - 7 + i * 3, 26 + (i % 2), [252, 252, 190]);
    }
    // soot streaks and two little legs
    for x in [25, 32, 39] {
        cv.rect(x, 45, 2, 2, iron[0]);
    }
    // the two front legs, lashed together at the top with rope and crossed
    pole(&mut cv, (cx - 2.0, 8.0), (cx - 19.0, 54.0), 2.6, &wood);
    pole(&mut cv, (cx + 2.0, 8.0), (cx + 19.0, 54.0), 2.6, &wood);
    for k in 0..3 {
        cv.rect(cx as i32 - 3, 7 + k * 2, 7, 1, [214, 196, 140]);
    }
    cv.set(cx as i32 - 1, 5, wood[4]);
    cv.set(cx as i32 + 1, 5, wood[2]);
    // bundles of herbs hung from the legs, and a ladle leaning on the right
    for (x, y, c) in
        [(cx - 11.0, 28.0, [96, 150, 62]), (cx + 12.0, 32.0, [188, 170, 88]), (cx - 15.0, 40.0, [150, 90, 130])]
    {
        lump(&mut cv, x, y + 3.0, 2.0, 3.6, &ramp6(c), x as u32, 0.1, 0.0, 0.2);
        cv.line(x as i32, y as i32 - 1, x as i32, y as i32 + 1, wood[1]);
    }
    cv.thick(cx + 24.0, 42.0, cx + 21.0, 58.0, 1.4, 1.4, wood[4]);
    lump(&mut cv, cx + 25.0, 40.0, 2.6, 2.0, &iron, 2, 0.05, 0.0, 0.0);
    blades(&mut cv, cx, 60.0, 24.0, 18, &ramp6([84, 152, 58]), 7);
    finish(cv, 32, 58)
}

// ---------------------------------------------------------------------------------------------------------------
// standing stones and trilithons
// ---------------------------------------------------------------------------------------------------------------

/// A standing stone. The three shapes (`seed % 3`) are a tall blade, a broad wedge with a leaning top and a squat
/// pillar carved with a spiral; all sit in a skirt of packing stones and turf.
pub fn standing_stone(seed: u32) -> Sprite {
    use crate::paint::{Stone, faceted, lichen6};
    let mut cv = Cv::new(44, 76);
    let pal = ramp6([150, 148, 160]);
    let moss = ramp6([84, 154, 58]);
    let shape = seed % 3;
    let j = |i: i32| (rnd(i, 5, seed) - 0.5) * 2.0;
    let pts: Vec<(f32, f32)> = match shape {
        0 => vec![
            (13.0, 66.0),
            (14.0, 48.0),
            (14.5, 30.0),
            (16.0, 14.0),
            (20.0, 5.0),
            (24.0, 9.0),
            (27.0, 22.0),
            (28.5, 40.0),
            (29.0, 56.0),
            (30.0, 66.0),
        ],
        1 => vec![
            (7.0, 66.0),
            (9.0, 50.0),
            (11.0, 34.0),
            (16.0, 20.0),
            (24.0, 12.0),
            (33.0, 10.0),
            (36.0, 18.0),
            (35.0, 38.0),
            (37.0, 54.0),
            (38.0, 66.0),
        ],
        _ => vec![
            (10.0, 66.0),
            (10.5, 52.0),
            (11.0, 40.0),
            (13.0, 33.0),
            (19.0, 30.0),
            (27.0, 31.0),
            (32.0, 36.0),
            (33.0, 50.0),
            (34.0, 66.0),
        ],
    };
    let pts: Vec<(f32, f32)> = pts
        .iter()
        .enumerate()
        .map(|(i, p)| (p.0 + j(i as i32), p.1 + if p.1 < 64.0 { j(i as i32 + 9) } else { 0.0 }))
        .collect();
    // packing stones at the foot, behind the monolith
    for (x, y, r) in [(9.0f32, 66.0f32, 4.0f32), (34.0, 67.0, 4.6), (22.0, 69.0, 3.2)] {
        lump(&mut cv, x, y, r * 1.4, r, &pal, (x * 3.0) as u32, 0.12, -0.08, 0.2);
    }
    let st = Stone { pal: &pal, round: 6.0, facets: 6, strata: 0.06, grain: 0.14, seed, lift: 0.0 };
    let mf = |x: i32, y: i32| -> f32 {
        let low = ((y as f32 - 40.0) / 24.0).clamp(0.0, 1.0);
        low * 0.9 + (vnoise(x as f32 * 0.25, y as f32 * 0.25, seed + 4) - 0.55).max(0.0) * 1.2
    };
    faceted(&mut cv, &pts, &st, Some((&moss, &mf)));
    lichen6(&mut cv, seed, 22, (8, 6, 38, 62));
    if shape == 2 {
        // a spiral pecked into the face, its lower rim catching the light
        let (sx, sy) = (22.0f32, 46.0f32);
        let mut last = (sx, sy);
        for k in 1..46 {
            let t = k as f32 * 0.28;
            let r = 0.5 + t * 0.55;
            let p = (sx + t.cos() * r, sy + t.sin() * r * 0.9);
            cv.line(last.0.round() as i32, last.1.round() as i32, p.0.round() as i32, p.1.round() as i32, pal[1]);
            cv.set(p.0.round() as i32, p.1.round() as i32 + 1, pal[5]);
            last = p;
        }
    }
    blades(&mut cv, 22.0, 69.0, 18.0, 16, &moss, seed);
    finish(cv, 22, 67)
}

/// A pair of uprights capped by a lintel, seen a little from the side so that every block shows a lit top, a front
/// and a dark flank. `seed % 3` gives the whole trilithon, one with a leaning upright, or a ruin with the lintel down.
pub fn trilithon(seed: u32) -> Sprite {
    use crate::paint::{Stone, faceted, lichen6};
    let mut cv = Cv::new(84, 74);
    let pal = ramp6([148, 150, 162]);
    let moss = ramp6([84, 154, 58]);
    let kind = seed % 3;
    let j = |i: i32, s: u32| (rnd(i, 2, seed + s) - 0.5) * 1.6;
    let block = |cv: &mut Cv, front: &[(f32, f32)], top: &[(f32, f32)], side: &[(f32, f32)], s: u32| {
        let st = Stone { pal: &pal, round: 4.0, facets: 3, strata: 0.04, grain: 0.14, seed: seed + s, lift: 0.0 };
        let mf = |x: i32, y: i32| -> f32 {
            let low = ((y as f32 - 48.0) / 20.0).clamp(0.0, 1.0);
            low * 0.8 + (vnoise(x as f32 * 0.25, y as f32 * 0.25, seed + s) - 0.6).max(0.0)
        };
        faceted(cv, front, &st, Some((&moss, &mf)));
        faceted(cv, side, &Stone { lift: -0.3, round: 2.0, facets: 1, ..st }, None);
        faceted(cv, top, &Stone { lift: 0.26, round: 2.5, facets: 2, ..st }, None);
    };
    // an upright: front face, flank on its right, and the lit top; `lean` shifts the head sideways
    let upright = |cv: &mut Cv, x0: f32, top_y: f32, lean: f32, s: u32| {
        let wdt = 15.0;
        let front = [
            (x0, 66.0),
            (x0 + 0.6 + j(1, s), 46.0),
            (x0 + 1.0 + lean * 0.5, top_y + 8.0),
            (x0 + lean + 1.0, top_y + j(2, s)),
            (x0 + wdt - 1.5 + lean, top_y + 0.6),
            (x0 + wdt + lean * 0.7, top_y + 14.0),
            (x0 + wdt - 0.5, 48.0),
            (x0 + wdt, 66.0),
        ];
        let side = [
            (x0 + wdt, 66.0),
            (x0 + wdt - 0.5, 48.0),
            (x0 + wdt + lean * 0.7, top_y + 14.0),
            (x0 + wdt + 5.0 + lean, top_y + 10.0),
            (x0 + wdt + 5.0, 62.0),
        ];
        let top = [
            (x0 + lean + 1.0, top_y + j(2, s)),
            (x0 + wdt - 1.5 + lean, top_y + 0.6),
            (x0 + wdt + 5.0 + lean, top_y + 10.0),
            (x0 + wdt + lean * 0.7, top_y + 14.0),
        ];
        block(cv, &front, &top, &side, s);
    };
    let ground = |cv: &mut Cv, x: f32| {
        for (dx, r) in [(-3.0f32, 3.6f32), (8.0, 2.8), (19.0, 3.2)] {
            lump(cv, x + dx, 67.0, r * 1.4, r, &pal, (x + dx) as u32, 0.12, -0.08, 0.2);
        }
    };
    match kind {
        0 | 1 => {
            let lean = if kind == 1 { 4.0 } else { 0.0 };
            ground(&mut cv, 8.0);
            ground(&mut cv, 56.0);
            upright(&mut cv, 8.0, 22.0, 0.0, 1);
            upright(&mut cv, 56.0, 22.0 + lean * 0.5, lean, 2);
            // the lintel: front, flank and a lit top, seated on tenons
            let ly = 11.0 + lean * 0.25;
            let front = [
                (3.0, ly + 12.0),
                (2.0, ly + 2.0),
                (4.0, ly),
                (74.0 + lean, ly),
                (76.0 + lean, ly + 2.0),
                (75.0 + lean, ly + 12.0),
            ];
            let side =
                [(75.0 + lean, ly + 12.0), (76.0 + lean, ly + 2.0), (81.0 + lean, ly - 2.0), (80.0 + lean, ly + 9.0)];
            let top = [(4.0, ly), (74.0 + lean, ly), (81.0 + lean, ly - 4.0), (11.0, ly - 4.0)];
            block(&mut cv, &front, &top, &side, 3);
            // the lintel throws a shadow on the uprights under it
            for y in (ly as i32 + 12)..(ly as i32 + 17) {
                for x in 6..70 {
                    if let Some(c) = cv.get(x, y) {
                        if pal.contains(&c) || moss.contains(&c) {
                            cv.set(x, y, shade(c, 0.74 + (y - ly as i32 - 12) as f32 * 0.05));
                        }
                    }
                }
            }
        }
        _ => {
            // a ruin: one upright still stands, its lintel has slid to the ground beside it
            ground(&mut cv, 8.0);
            ground(&mut cv, 44.0);
            upright(&mut cv, 8.0, 20.0, 1.0, 1);
            upright(&mut cv, 58.0, 46.0, 0.0, 2);
            let front = [(34.0, 70.0), (33.0, 63.0), (35.0, 61.0), (70.0, 61.0), (72.0, 63.0), (71.0, 70.0)];
            let side = [(71.0, 70.0), (72.0, 63.0), (77.0, 59.0), (76.0, 66.0)];
            let top = [(35.0, 61.0), (70.0, 61.0), (77.0, 57.0), (42.0, 57.0)];
            block(&mut cv, &front, &top, &side, 3);
        }
    }
    lichen6(&mut cv, seed + 5, 30, (2, 6, 80, 66));
    blades(&mut cv, 24.0, 68.0, 22.0, 10, &moss, seed);
    blades(&mut cv, 66.0, 68.0, 18.0, 8, &moss, seed + 2);
    finish(cv, 42, 66)
}

// ---------------------------------------------------------------------------------------------------------------
// barrel, camp fire and the sacred oak
// ---------------------------------------------------------------------------------------------------------------

/// A bound oak cask with a companion: a wooden pail, a sack of grain or a second cask on its side (`v % 3`).
pub fn barrel(v: u32) -> Sprite {
    let mut cv = Cv::new(40, 34);
    let wood = ramp6([166, 110, 58]);
    let iron = ramp6([98, 108, 134]);
    let sack = ramp6([212, 190, 142]);
    // the companion goes behind the cask
    match v % 3 {
        0 => {
            // a stave pail with a rope handle
            for y in 16..29 {
                let half = 4.0 + (y - 16) as f32 * -0.1;
                for x in (28.0 - half) as i32..(28.0 + half) as i32 {
                    let u = (x as f32 + 0.5 - 28.0) / half;
                    let l = 0.44 + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.4
                        - ((x % 3 == 0) as i32 as f32) * 0.12;
                    cv.set(x, y, wood[tone(l, x, y, 0.5)]);
                }
            }
            cv.ell(28.0, 16.0, 4.2, 1.5, wood[1]);
            cv.ell(28.0, 16.0, 3.4, 1.0, [38, 62, 96]);
            cv.rect(24, 22, 9, 1, iron[3]);
            cv.line(24, 16, 28, 11, [200, 180, 130]);
            cv.line(32, 16, 28, 11, [160, 140, 100]);
        }
        1 => {
            lump(&mut cv, 29.0, 22.0, 6.4, 7.2, &sack, 4, 0.08, 0.0, 0.2);
            cv.line(26, 16, 31, 16, sack[1]);
            cv.set(28, 15, sack[4]);
            cv.set(29, 15, sack[4]);
        }
        _ => {
            // a second cask lying on its side, its end towards us
            for x in 20..38 {
                let t = (x as f32 - 20.0) / 18.0;
                let half = 4.6 + (t * std::f32::consts::PI).sin() * 1.3;
                for y in (24.0 - half) as i32..(24.0 + half) as i32 {
                    let u = (y as f32 + 0.5 - 24.0) / half;
                    let l = 0.46 + facing(0.0, u * 0.9, (1.0 - u * u).max(0.0).sqrt()) * 0.4
                        - ((x % 3 == 0) as i32 as f32) * 0.1;
                    cv.set(x, y, wood[tone(l, x, y, 0.5)]);
                }
            }
            for hx in [23, 34] {
                cv.rect(hx, 19, 1, 10, iron[3]);
            }
        }
    }
    // the upright cask: staves swelling at the belly, two iron hoops and a lid
    for y in 6..30 {
        let t = (y as f32 - 6.0) / 24.0;
        let half = 7.0 + (t * std::f32::consts::PI).sin() * 1.8;
        for x in (14.0 - half).round() as i32..(14.0 + half).round() as i32 {
            let u = (x as f32 + 0.5 - 14.0) / half;
            let nz = (1.0 - u * u).max(0.0).sqrt();
            let stave = (x + 30) % 4 == 0;
            let l = 0.44 + facing(u * 0.9, 0.0, nz) * 0.42 - if stave { 0.15 } else { 0.0 }
                + (rnd(x, y / 3, 3) - 0.5) * 0.08;
            cv.set(x, y, wood[tone(l, x, y, 0.5)]);
        }
    }
    for hy in [10, 25] {
        let t = (hy as f32 - 6.0) / 24.0;
        let half = 7.0 + (t * std::f32::consts::PI).sin() * 1.8;
        for x in (14.0 - half).round() as i32..(14.0 + half).round() as i32 {
            let u = (x as f32 + 0.5 - 14.0) / half;
            cv.set(
                x,
                hy,
                iron[if u < -0.2 {
                    4
                } else if u < 0.45 {
                    3
                } else {
                    1
                }],
            );
            cv.set(x, hy + 1, iron[if u < 0.3 { 2 } else { 0 }]);
        }
    }
    cv.ell(14.0, 7.0, 7.4, 2.8, wood[1]);
    cv.ell(14.0, 6.6, 6.6, 2.3, wood[4]);
    cv.line(9, 6, 19, 6, wood[3]);
    cv.line(10, 7, 18, 7, wood[2]);
    cv.rect(13, 5, 2, 2, wood[0]);
    finish(cv, 15, 29)
}

/// A camp fire: a ring of blackened stones round an ash bed, a tipi of charred logs, and two log seats. The flames
/// and smoke are drawn over it by `ambient`.
pub fn bonfire() -> Sprite {
    let mut cv = Cv::new(72, 48);
    let stone = ramp6([148, 144, 150]);
    let soot = ramp6([58, 46, 50]);
    let log = ramp6([132, 86, 46]);
    let char_ = ramp6([54, 40, 38]);
    // log seats either side
    for (x, y, flip) in [(10.0f32, 36.0f32, false), (60.0, 38.0, true)] {
        for k in 0..16 {
            let xx = x - 8.0 + k as f32;
            let half = 3.8;
            for yy in (y - half) as i32..(y + half) as i32 {
                let u = (yy as f32 + 0.5 - y) / half;
                let l = 0.46 + facing(0.0, u * 0.9, (1.0 - u * u).max(0.0).sqrt()) * 0.4 + (rnd(k, yy, 6) - 0.5) * 0.1;
                cv.set(xx as i32, yy, log[tone(l, xx as i32, yy, 0.5)]);
            }
        }
        let ex = if flip { x - 8.0 } else { x + 7.0 };
        cv.ell(ex, y, 1.8, 3.8, [226, 192, 138]);
        cv.ell(ex, y, 0.8, 2.0, [190, 150, 100]);
    }
    cv.ell(36.0, 35.0, 19.0, 8.0, soot[1]);
    cv.ell(36.0, 35.0, 15.0, 5.8, [24, 18, 22]);
    for i in 0..12 {
        let a = i as f32 / 12.0 * std::f32::consts::TAU + 0.2;
        let (x, y) = (36.0 + a.cos() * 18.0, 35.0 + a.sin() * 7.4);
        let pal = if a.sin() > 0.1 { &stone } else { &soot };
        lump(&mut cv, x, y, 4.6, 3.4, pal, i as u32 * 3 + 1, 0.12, if a.sin() < -0.2 { -0.1 } else { 0.0 }, 0.3);
    }
    // a tipi of seven logs leaning on one another, charred at the top
    for k in 0..7 {
        let a = k as f32 / 7.0 * std::f32::consts::TAU;
        let base = (36.0 + a.cos() * 9.0, 35.0 + a.sin() * 3.6);
        let tip = (36.0 + a.cos() * 1.6, 20.0 + a.sin() * 0.6);
        let front = a.sin() > 0.0;
        let lit = if a.cos() < 0.0 { 3 } else { 2 };
        cv.thick(base.0, base.1, tip.0, tip.1, 3.2, 2.2, log[if front { lit } else { 1 }]);
        cv.thick(base.0 - 0.8, base.1 - 0.4, tip.0 - 0.5, tip.1, 1.2, 1.0, log[if front { lit + 2 } else { 2 }]);
        cv.thick(
            tip.0 + (base.0 - tip.0) * 0.6,
            tip.1 + (base.1 - tip.1) * 0.6,
            tip.0,
            tip.1,
            2.6,
            2.0,
            char_[if front { 2 } else { 1 }],
        );
    }
    for (x, y) in [(31, 34), (36, 33), (41, 34), (34, 36), (39, 36)] {
        cv.set(x, y, [255, 150, 40]);
    }
    finish(cv, 36, 40)
}

/// The sacred oak: a vast gnarled trunk with a hollow, bare limbs reaching out, five separate masses of foliage with
/// gaps between, bunches of mistletoe and ribbons tied to a low bough.
pub fn ancient_oak(seed: u32) -> Sprite {
    let (w, h) = (128, 116);
    let mut cv = Cv::new(w, h);
    let bark = ramp6([100, 74, 52]);
    let mossy = ramp6([74, 142, 52]);
    let leaf = ramp6([36, 112, 58]);
    let mist = ramp6([140, 182, 62]);
    let cx = 64.0f32;
    // limbs first, so the foliage sits on them
    let limbs = [
        ((cx - 5.0, 74.0), (cx - 21.0, 48.0), 7.0),
        ((cx + 5.0, 74.0), (cx + 23.0, 50.0), 7.0),
        ((cx, 72.0), (cx - 2.0, 40.0), 6.0),
        ((cx - 8.0, 86.0), (cx - 24.0, 80.0), 2.6),
    ];
    for (a, b, wd) in limbs {
        pole(&mut cv, a, b, wd, &bark);
    }
    // the trunk: wide at the foot, fluted, with a hollow
    for y in 68..106 {
        let t = (y as f32 - 68.0) / 38.0;
        let half = 9.0 + t * t * 11.0 + (vnoise(0.0, y as f32 * 0.25, seed) - 0.5) * 3.0;
        for x in (cx - half).round() as i32..(cx + half).round() as i32 {
            let u = (x as f32 + 0.5 - cx) / half;
            let nz = (1.0 - u * u).max(0.0).sqrt();
            let flute = ((u * 4.2 + vnoise(x as f32 * 0.1, y as f32 * 0.12, seed) * 2.0).sin() * 0.5 + 0.5) * 0.2;
            let l = 0.42 + facing(u * 0.9, 0.0, nz) * 0.4 - flute
                + (vnoise(x as f32 * 0.7, y as f32 * 0.08, seed + 3) - 0.5) * 0.2;
            let mut c = bark[tone(l, x, y, 0.5)];
            if vnoise(x as f32 * 0.3, y as f32 * 0.3, seed + 9) + t * 0.45 - (u + 1.0) * 0.1 > 1.0 {
                c = mossy[tone(l, x, y, 0.5)];
            }
            cv.set(x, y, c);
        }
    }
    // buttress roots
    for (dir, len) in [(-1.0f32, 12.0f32), (1.0, 14.0), (-0.45, 7.0), (0.5, 8.0)] {
        pole(&mut cv, (cx + dir * 12.0, 100.0), (cx + dir * (12.0 + len), 107.0), 4.0, &bark);
    }
    // the hollow, with a few offerings left in it
    cv.ell(cx - 1.0, 92.0, 5.2, 7.6, bark[0]);
    cv.ell(cx - 1.0, 93.0, 3.8, 6.0, [16, 12, 18]);
    cv.rect(cx as i32 - 5, 86, 1, 6, bark[5]);
    cv.set(cx as i32 - 3, 98, [236, 196, 90]);
    cv.set(cx as i32 - 1, 98, [214, 70, 60]);
    // foliage masses, back ones darker, front ones lit
    let masses: [(f32, f32, f32, f32, f32); 6] = [
        (-38.0, 38.0, 24.0, 18.0, -0.2),
        (38.0, 42.0, 24.0, 17.0, -0.22),
        (-8.0, 20.0, 26.0, 19.0, -0.12),
        (18.0, 24.0, 24.0, 18.0, -0.1),
        (-20.0, 46.0, 22.0, 15.0, -0.06),
        (22.0, 50.0, 22.0, 14.0, -0.1),
    ];
    for (i, (dx, y, rx, ry, lift)) in masses.iter().enumerate() {
        let (x, y) = (cx + dx, *y);
        lump(&mut cv, x, y, *rx, *ry, &leaf, seed + i as u32 * 7, 0.08, *lift, 0.12);
        let n = 10;
        for k in 0..n {
            let a = k as f32 / n as f32 * std::f32::consts::TAU + rnd(k, i as i32, seed) * 0.5;
            let face = (a - 4.0).cos();
            let (px, py) = (x + a.cos() * rx * 0.78, y + a.sin() * ry * 0.78);
            lump(&mut cv, px, py, 5.6, 5.0, &leaf, seed + 90 + k as u32, 0.2, lift + face * 0.13, 0.1);
        }
    }
    specks(&mut cv, 8, 6, 120, 70, &leaf, 90, seed);
    // mistletoe: round bunches in the forks, pale berries and a hanging tuft
    for (i, (x, y)) in
        [(-30.0f32, 58.0f32), (-14.0, 44.0), (4.0, 50.0), (26.0, 48.0), (38.0, 60.0), (-2.0, 66.0)].iter().enumerate()
    {
        lump(&mut cv, cx + x, *y, 5.0, 4.2, &mist, seed + i as u32, 0.14, 0.04, 0.3);
        cv.set((cx + x) as i32 - 1, *y as i32 + 3, [250, 246, 232]);
        cv.set((cx + x) as i32 + 1, *y as i32 + 4, [250, 246, 232]);
    }
    // ribbons tied to a low bough
    for (k, c) in [[204, 58, 58], [236, 196, 70], [244, 244, 236]].iter().enumerate() {
        let x = cx as i32 - 26 + k as i32 * 2;
        cv.line(x, 81, x + (k as i32 - 1), 90 + k as i32, *c);
    }
    finish(cv, 64, 104)
}
