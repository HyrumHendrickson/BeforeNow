use super::*;
use crate::marble_props::solid::FLAT;

/// Where a point at angle `a` on a ground ellipse (radius `r` by `r * FLAT`) round the foot-centre (`xs`, `ys`) appears.
fn on_ring(s: &Sc, xs: f32, ys: f32, r: f32, a: f32) -> (f32, f32) {
    (s.ox + xs + a.cos() * r, s.oy + ys + a.sin() * r * FLAT)
}

/// The plan of a Doric temple with a colonnade all round.
struct Peri {
    /// Columns across the front and down each side (corners count in both).
    n: usize,
    side: usize,
    /// Spacing of the columns across and along.
    sp: f32,
    ssp: f32,
    /// Column width and height.
    w: i32,
    h: f32,
    steps: i32,
    rise: f32,
    stone: Pal,
    roof: Pal,
    /// The gable's rise.
    gable: f32,
    seed: u32,
}

/// A Doric temple in the round (peripteral): a stepped base, a cella with its door between two of the front columns, the
/// colonnade, an entablature of architrave, triglyph frieze and cornice, and a gabled roof with a sculpted blue
/// pediment. Everything is solid and every edge meets: columns stand on the stylobate, the entablature lies on their
/// capitals, the roof on the entablature.
fn peripteral(c: &Peri) -> Sprite {
    let hx = (c.n - 1) as f32 * 0.5 * c.sp + c.w as f32 * 0.5 + 3.0;
    let depth = 4.0 + (c.side - 1) as f32 * c.ssp;
    let (ox, oy) = (hx as i32 + 14, 150);
    let mut s = Sc::new(ox + hx as i32 + depth as i32 + 40, oy + 20, ox, oy);
    let zs = c.steps as f32 * c.rise;
    crepidoma(&mut s, hx, (-2.0, depth + 6.0), c.steps, c.rise, &c.stone, c.seed);
    let xs: Vec<f32> = (0..c.n).map(|i| (i as f32 - (c.n - 1) as f32 * 0.5) * c.sp).collect();
    let (xw, xe) = (xs[0], xs[c.n - 1]);
    let ds: Vec<f32> = (0..c.side).map(|k| 4.0 + k as f32 * c.ssp).collect();
    let zt = zs + c.h;
    // the back colonnade and the west flank stand behind the cella
    for &x in xs.iter().rev() {
        doric(&mut s, x, depth, zs, zt, c.w, &c.stone, c.seed + 3);
    }
    for &d in ds.iter().skip(1).rev().skip(1) {
        doric(&mut s, xw, d, zs, zt, c.w, &c.stone, c.seed + 4);
    }
    // the cella and its door, set between two columns of the front
    let cx = xe - c.sp * 1.1;
    s.block((-cx, cx), (12.0, depth - 8.0), (zs, zt + 3.0), &c.stone, Skin::Ashlar(16.0, 6.0), c.seed + 1);
    let gap = (xs[c.n / 2 - 1] + xs[c.n / 2]) * 0.5;
    s.door(gap - 8.0, 12.0, zs, 14.0, 38.0, &c.stone, &wood(), CLOTH[2]);
    // the east flank, far to near, then the front row
    for &d in ds.iter().skip(1).rev().skip(1) {
        doric(&mut s, xe, d, zs, zt, c.w, &c.stone, c.seed + 5);
    }
    for &x in &xs {
        doric(&mut s, x, ds[0], zs, zt, c.w, &c.stone, c.seed + 6);
    }
    // the entablature: architrave, frieze and cornice, each a little proud of the one beneath
    let ex = xe + c.w as f32 * 0.5 + 2.0;
    let (a0, a1, f1, k1) = (zt, zt + 5.0, zt + 12.0, zt + 15.0);
    s.block((-ex, ex), (1.0, depth + 3.0), (a0, a1), &c.stone, Skin::Polished, c.seed + 7);
    s.block((-ex + 1.0, ex - 1.0), (2.0, depth + 2.0), (a1, f1), &c.stone, Skin::Polished, c.seed + 8);
    doric_frieze(&mut s, -ex + 2.0, ex - 2.0, 2.0, a1, f1, c.sp * 0.5, &c.stone, c.seed);
    let r = red();
    // the east frieze: triglyphs at the spacing of the flank
    let mut d = 4.0;
    while d < depth {
        s.edge((ex - 1.0, d, a1), (ex - 1.0, d, f1 - 1.0), c.stone[0]);
        s.edge((ex - 1.0, d + 1.0, a1), (ex - 1.0, d + 1.0, f1 - 1.0), c.stone[1]);
        d += c.ssp * 0.5;
    }
    s.block((-ex - 2.0, ex + 2.0), (-1.0, depth + 5.0), (f1, k1), &c.stone, Skin::Polished, c.seed + 9);
    teeth(&mut s, -ex, ex, -1.0, f1 - 0.5, 5.0, 1, &r);
    // the roof, with a blue field in the pediment and its figures
    roof_d(&mut s, (-ex - 2.0, ex + 2.0), (-1.0, depth + 5.0), k1, c.gable, &c.stone, &c.roof, c.seed);
    pediment_group(&mut s, -1.0, 0.0, ex + 2.0, k1, c.gable, &c.stone, c.seed);
    let g = bronze();
    palmette(&mut s, 0.0, -1.0, k1 + c.gable, 7.0, &g);
    for x in [-ex - 2.0, ex + 2.0] {
        palmette(&mut s, x, -1.0, k1, 5.0, &g);
    }
    s.finish()
}

/// A temple. `v % 3`: 0 a Doric temple of marble with six columns across and eight along the flank, a blue sculpted
/// pediment and a terracotta roof; 1 a small Ionic temple of white marble on a high podium with a prostyle porch of
/// four slender columns, a continuous frieze and a roof of marble tiles; 2 an archaic temple of golden poros stone, short
/// and thick-columned, with the red and blue paint still bright on its entablature. The door of every cella is in the
/// middle of the south face.
pub fn greek_temple(v: u32) -> Sprite {
    let seed = v * 31 + 7;
    match v % 3 {
        0 => peripteral(&Peri {
            n: 6,
            side: 9,
            sp: 16.0,
            ssp: 10.0,
            w: 8,
            h: 40.0,
            steps: 3,
            rise: 3.0,
            stone: marble(),
            roof: tiles(),
            gable: 16.0,
            seed,
        }),
        2 => peripteral(&Peri {
            n: 6,
            side: 7,
            sp: 14.0,
            ssp: 12.0,
            w: 11,
            h: 30.0,
            steps: 3,
            rise: 3.0,
            stone: poros(),
            roof: tiles(),
            gable: 14.0,
            seed,
        }),
        _ => {
            let (lim, roof, wd) = (marble(), ramp6([226, 196, 150]), wood());
            let mut s = Sc::new(250, 190, 90, 160);
            // podium and a flight of steps up the front
            s.block((-38.0, 38.0), (-2.0, 76.0), (0.0, 10.0), &lim, Skin::Ashlar(18.0, 5.0), seed);
            s.steps((-12.0, 12.0), 5, 2.0, 3.5, 10.0, &lim, seed + 1);
            // cella: blocks of ashlar, and the engaged antae at the corners of the porch
            s.block((-26.0, 26.0), (8.0, 70.0), (10.0, 52.0), &lim, Skin::Ashlar(16.0, 6.0), seed + 2);
            for x in [-26.0, 24.0] {
                s.block((x, x + 2.0), (4.0, 8.0), (10.0, 50.0), &lim, Skin::Polished, seed + 3);
            }
            s.door(-4.0, 8.0, 10.0, 14.0, 38.0, &lim, &wd, CLOTH[2]);
            // two columns at the corners of the flank, and the four of the porch
            for x in [-21.0, -7.0, 7.0, 21.0] {
                ionic(&mut s, x, 3.0, 10.0, 48.0, 6, &lim, seed.wrapping_add(x as i32 as u32));
            }
            for d in [20.0, 38.0, 56.0] {
                ionic(&mut s, 28.0, d, 10.0, 48.0, 6, &lim, seed + d as u32);
            }
            // architrave in three bands, the frieze carved with a procession, dentils and cornice
            s.block((-30.0, 30.0), (1.0, 74.0), (48.0, 54.0), &lim, Skin::Polished, seed + 4);
            s.block((-30.0, 30.0), (1.0, 74.0), (54.0, 59.0), &lim, Skin::Polished, seed + 5);
            let b = blue();
            for k in 0..30 {
                let x = -28.0 + k as f32 * 1.9;
                let (px, py) = s.p(x, 1.0, 55.5);
                s.cv.rect(px as i32, py as i32, 1, 3, if k % 3 == 0 { b[2] } else { b[3] });
                if k % 4 == 1 {
                    s.cv.rect(px as i32, py as i32 - 1, 1, 1, lim[5]);
                }
            }
            s.block((-32.0, 32.0), (-1.0, 76.0), (59.0, 63.0), &lim, Skin::Polished, seed + 6);
            teeth(&mut s, -30.0, 30.0, -1.0, 59.0, 3.0, 2, &lim);
            roof_d(&mut s, (-32.0, 32.0), (-1.0, 76.0), 63.0, 15.0, &lim, &roof, seed);
            pediment_group(&mut s, -1.0, 0.0, 32.0, 63.0, 15.0, &lim, seed);
            let g = bronze();
            palmette(&mut s, 0.0, -1.0, 78.0, 6.0, &g);
            s.finish()
        }
    }
}

/// A round building. `v % 3`: 0 a tholos of marble, a drum of ashlar inside a ring of fourteen Doric columns under a
/// frieze and a tiled dome with a bronze finial; 1 a small drum shrine of white stone with a door and six engaged
/// Ionic pillars on a square footing and a tiled cone roof; 2 a ruined tholos, its cella standing to the lintel of its
/// door, five columns of the ring still carrying a stretch of architrave, and fallen drums lying round it.
pub fn round_temple(v: u32) -> Sprite {
    let seed = v * 17 + 4;
    let (lim, rf, wd, g) = (marble(), ramp6([164, 90, 62]), wood(), bronze());
    let por = poros();
    match v % 3 {
        0 => {
            let mut s = Sc::new(220, 220, 110, 200);
            let (xs, ys) = (0.0, -17.6);
            // stepped base
            s.drum_c(xs, ys, 46.0, 18.4, 0.0, 3.0, &lim, Skin::Slabs(14.0, 3.0), seed, (-1.0, 1.0));
            s.drum_c(xs, ys - 1.0, 43.0, 17.2, 3.0, 6.0, &lim, Skin::Slabs(14.0, 3.0), seed + 1, (-1.0, 1.0));
            s.disc(0.0, 0.0, 6.0, 42.0, 16.8, |u, w, x, y| lim[tone(0.64 - u * 0.1 - w * 0.06, x, y, 0.2)]);
            let n = 14;
            let ang = |k: i32| PI * 0.5 + (k as f32 + 0.5) * TAU / n as f32;
            let mut cols: Vec<(f32, f32, f32)> = (0..n)
                .map(|k| {
                    let a = ang(k);
                    let (px, py) = on_ring(&s, xs, ys - 6.0, 36.0, a);
                    (a.sin(), px, py)
                })
                .collect();
            cols.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            let (back, front): (Vec<_>, Vec<_>) = cols.into_iter().partition(|c| c.0 < 0.0);
            let colw = 7;
            let col = |cv: &mut Cv, px: f32, py: f32, sd: u32| {
                let mut sc = Sc { cv: std::mem::replace(cv, Cv::new(1, 1)), ox: px, oy: py };
                doric(&mut sc, 0.0, 0.0, 0.0, 34.0, colw, &lim, sd);
                *cv = sc.cv;
            };
            for (i, (_, px, py)) in back.iter().enumerate() {
                col(&mut s.cv, *px, *py, seed + i as u32);
            }
            s.drum_c(xs, ys, 26.0, 10.4, 6.0, 40.0, &por, Skin::Ashlar(14.0, 7.0), seed + 2, (-1.0, 1.0));
            s.door(0.0, 0.0, 6.0 + 17.6 - 10.4, 16.0, 36.0, &por, &wd, CLOTH[2]);
            for (i, (_, px, py)) in front.iter().enumerate() {
                col(&mut s.cv, *px, *py, seed + 20 + i as u32);
            }
            // the entablature ring and the frieze of metopes
            s.drum_c(xs, ys, 40.0, 16.0, 40.0, 46.0, &lim, Skin::Polished, seed + 3, (-1.0, 1.0));
            let b = blue();
            for k in 0..24 {
                let a = k as f32 / 24.0 * PI;
                let (px, py) = on_ring(&s, xs, ys - 41.0, 40.0, a);
                if (k % 2) == 0 {
                    s.cv.rect(px as i32 - 1, py as i32, 2, 4, b[3]);
                }
            }
            s.drum_c(xs, ys, 42.0, 16.8, 46.0, 50.0, &lim, Skin::Polished, seed + 4, (-1.0, 1.0));
            s.dome(0.0, 0.0, 50.0 + 17.6, 40.0, 22.0, 15.0, &rf, 14, seed);
            let (fx, fy) = s.p(0.0, 0.0, 50.0 + 17.6 + 22.0);
            s.cv.rect(fx as i32 - 1, fy as i32 - 8, 3, 8, g[3]);
            lump(&mut s.cv, fx, fy - 9.0, 3.0, 3.0, &g, seed, 0.03, 0.04, 0.0);
            s.finish()
        }
        1 => {
            // a small drum shrine: two round steps, a cella drum of poros with a door, six Ionic columns engaged along its
            // front half, a plain cornice ring and a tiled dome with a bronze finial
            let mut s = Sc::new(170, 190, 85, 168);
            let (xs, ys) = (0.0, -13.0);
            s.drum_c(xs, ys, 34.0, 13.6, 0.0, 3.0, &lim, Skin::Slabs(12.0, 3.0), seed, (-1.0, 1.0));
            s.drum_c(xs, ys - 1.0, 31.0, 12.4, 3.0, 6.0, &lim, Skin::Slabs(12.0, 3.0), seed + 1, (-1.0, 1.0));
            s.disc(0.0, 0.0, 6.0, 30.0, 12.0, |u, w, x, y| lim[tone(0.64 - u * 0.1 - w * 0.06, x, y, 0.2)]);
            s.drum_c(xs, ys - 1.0, 23.0, 9.2, 6.0, 46.0, &por, Skin::Ashlar(12.0, 6.0), seed + 2, (-1.0, 1.0));
            s.door(0.0, 0.0, 6.0 + 12.4 - 9.2 - 1.0, 14.0, 36.0, &por, &wd, CLOTH[0]);
            for k in [-3.0f32, -2.0, 2.0, 3.0] {
                let a = PI * 0.5 + k * 0.42;
                let (px, py) = on_ring(&s, xs, ys - 7.0, 27.0, a);
                let mut sc = Sc { cv: std::mem::replace(&mut s.cv, Cv::new(1, 1)), ox: px, oy: py };
                ionic(&mut sc, 0.0, 0.0, 0.0, 40.0, 5, &lim, seed + (k + 5.0) as u32);
                s.cv = sc.cv;
            }
            s.drum_c(xs, ys - 1.0, 29.0, 11.6, 46.0, 50.0, &lim, Skin::Polished, seed + 3, (-1.0, 1.0));
            s.dome(0.0, 0.0, 50.0 + 11.6, 27.0, 24.0, 10.0, &rf, 12, seed);
            let (fx, fy) = s.p(0.0, 0.0, 50.0 + 11.6 + 24.0);
            s.cv.rect(fx as i32, fy as i32 - 7, 1, 7, g[3]);
            lump(&mut s.cv, fx, fy - 8.0, 2.4, 3.0, &g, seed, 0.03, 0.04, 0.0);
            s.finish()
        }
        _ => {
            let mut s = Sc::new(220, 190, 110, 170);
            let (xs, ys) = (0.0, -17.6);
            s.drum_c(xs, ys, 46.0, 18.4, 0.0, 3.0, &lim, Skin::Slabs(14.0, 3.0), seed, (-1.0, 1.0));
            s.drum_c(xs, ys - 1.0, 43.0, 17.2, 3.0, 6.0, &lim, Skin::Slabs(14.0, 3.0), seed + 1, (-1.0, 1.0));
            s.disc(0.0, 0.0, 6.0, 42.0, 16.8, |u, w, x, y| lim[tone(0.60 - u * 0.1 - w * 0.06, x, y, 0.2)]);
            // the ring: columns at some places only, others broken off at different heights
            let heights = [34.0f32, 0.0, 26.0, 0.0, 34.0, 12.0, 0.0, 34.0, 0.0, 20.0, 0.0, 34.0];
            let n = heights.len();
            let mut cols: Vec<(f32, f32, f32, f32)> = (0..n)
                .map(|k| {
                    let a = PI * 0.5 + (k as f32 + 0.5) * TAU / n as f32;
                    let (px, py) = on_ring(&s, xs, ys - 6.0, 36.0, a);
                    (a.sin(), px, py, heights[k])
                })
                .collect();
            cols.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            let (back, front): (Vec<_>, Vec<_>) = cols.into_iter().partition(|c| c.0 < 0.0);
            let col = |cv: &mut Cv, px: f32, py: f32, h: f32, sd: u32| {
                if h < 4.0 {
                    return;
                }
                let mut sc = Sc { cv: std::mem::replace(cv, Cv::new(1, 1)), ox: px, oy: py };
                if h >= 34.0 {
                    doric(&mut sc, 0.0, 0.0, 0.0, h, 7, &lim, sd);
                } else {
                    // a broken shaft: the drums stop with a ragged top
                    doric(&mut sc, 0.0, 0.0, 0.0, h + 6.0, 7, &lim, sd);
                }
                *cv = sc.cv;
            };
            for (i, (_, px, py, h)) in back.iter().enumerate() {
                col(&mut s.cv, *px, *py, *h, seed + i as u32);
            }
            // the cella, only as high as the lintel of its door and broken along the top
            s.drum_c(xs, ys, 26.0, 10.4, 6.0, 34.0, &lim, Skin::Ashlar(14.0, 7.0), seed + 2, (-1.0, 1.0));
            s.door(0.0, 0.0, 6.0 + 17.6 - 10.4, 16.0, 26.0, &lim, &wd, CLOTH[2]);
            for (i, (_, px, py, h)) in front.iter().enumerate() {
                col(&mut s.cv, *px, *py, *h, seed + 20 + i as u32);
            }
            // fallen drums on the paving
            for (i, (dx, dd)) in [(-52.0f32, 4.0f32), (30.0, -9.0), (56.0, 0.0)].iter().enumerate() {
                let (px, py) = s.p(*dx, *dd, 0.0);
                lump(&mut s.cv, px, py - 3.0, 8.0, 3.6, &lim, seed + 30 + i as u32, 0.04, 0.0, 0.1);
            }
            s.finish()
        }
    }
}

/// A treasury: a small marble house of the gods' gifts with a door, dedicated by a city. `v % 3`: 0 a Doric treasury in
/// antis, two columns between the corners of its porch under a pedimented roof with blue metopes; 1 an Ionic treasury on
/// a high podium with a frieze painted blue and gold and a roof of marble tiles; 2 a treasury of golden poros stone with
/// a steep gable, a single great door in a deep frame and a carved sphinx on the roof's apex.
pub fn treasury(v: u32) -> Sprite {
    let seed = v * 13 + 9;
    let (lim, por, rf, wd, g) = (marble(), poros(), tiles(), wood(), bronze());
    match v % 3 {
        0 => {
            let mut s = Sc::new(220, 170, 80, 150);
            s.block((-30.0, 30.0), (-2.0, 56.0), (0.0, 6.0), &lim, Skin::Ashlar(18.0, 3.0), seed);
            s.steps((-12.0, 12.0), 3, 2.0, 3.5, 6.0, &lim, seed + 1);
            s.block((-24.0, 24.0), (6.0, 54.0), (6.0, 44.0), &lim, Skin::Ashlar(16.0, 6.0), seed + 2);
            s.door(-4.0, 6.0, 6.0, 14.0, 34.0, &lim, &wd, CLOTH[0]);
            for x in [-21.0, 21.0] {
                s.block((x - 3.0, x + 3.0), (1.0, 7.0), (6.0, 44.0), &lim, Skin::Polished, seed + 3);
            }
            for x in [-8.0, 8.0] {
                doric(&mut s, x, 3.0, 6.0, 44.0, 8, &lim, seed.wrapping_add(x as i32 as u32));
            }
            s.block((-26.0, 26.0), (0.0, 56.0), (44.0, 49.0), &lim, Skin::Polished, seed + 4);
            s.block((-26.0, 26.0), (0.0, 56.0), (49.0, 55.0), &lim, Skin::Polished, seed + 5);
            doric_frieze(&mut s, -24.0, 24.0, 0.0, 49.0, 55.0, 8.0, &lim, seed);
            s.block((-28.0, 28.0), (-1.0, 58.0), (55.0, 58.0), &lim, Skin::Polished, seed + 6);
            roof_d(&mut s, (-28.0, 28.0), (-1.0, 58.0), 58.0, 13.0, &lim, &rf, seed);
            pediment_group(&mut s, -1.0, 0.0, 28.0, 58.0, 13.0, &lim, seed);
            palmette(&mut s, 0.0, -1.0, 71.0, 5.0, &g);
            s.finish()
        }
        1 => {
            let mut s = Sc::new(220, 190, 80, 170);
            s.block((-28.0, 28.0), (-2.0, 54.0), (0.0, 14.0), &lim, Skin::Ashlar(16.0, 4.0), seed);
            s.steps((-10.0, 10.0), 6, 2.0, 3.0, 14.0, &lim, seed + 1);
            s.block((-22.0, 22.0), (6.0, 52.0), (14.0, 48.0), &lim, Skin::Ashlar(14.0, 5.0), seed + 2);
            s.door(-4.0, 6.0, 14.0, 14.0, 34.0, &lim, &wd, CLOTH[2]);
            for x in [-9.0, 9.0] {
                ionic(&mut s, x, 3.0, 14.0, 48.0, 6, &lim, seed.wrapping_add(x as i32 as u32));
            }
            // a deep frieze painted blue with gold figures, and a row of dentils under the cornice
            s.block((-26.0, 26.0), (0.0, 54.0), (48.0, 52.0), &lim, Skin::Polished, seed + 3);
            s.block((-26.0, 26.0), (0.0, 54.0), (52.0, 59.0), &lim, Skin::Polished, seed + 4);
            let b = blue();
            let (l, r) = (s.p(-25.0, 0.0, 52.0), s.p(25.0, 0.0, 59.0));
            s.cv.rect(l.0 as i32, r.1 as i32, (r.0 - l.0) as i32, (l.1 - r.1) as i32, b[3]);
            for k in 0..16 {
                let (px, py) = s.p(-23.0 + k as f32 * 3.0, 0.0, 55.0);
                s.cv.rect(px as i32, py as i32 - 1, 2, 3, g[4]);
            }
            s.block((-28.0, 28.0), (-1.0, 56.0), (59.0, 63.0), &lim, Skin::Polished, seed + 5);
            teeth(&mut s, -26.0, 26.0, -1.0, 59.0, 3.0, 2, &lim);
            roof_d(&mut s, (-28.0, 28.0), (-1.0, 56.0), 63.0, 14.0, &lim, &ramp6([226, 196, 150]), seed);
            let red_ = red();
            pediment_group(&mut s, -1.0, 0.0, 28.0, 63.0, 14.0, &lim, seed + 1);
            let _ = red_;
            palmette(&mut s, 0.0, -1.0, 77.0, 6.0, &g);
            s.finish()
        }
        _ => {
            let mut s = Sc::new(200, 180, 80, 160);
            s.block((-26.0, 26.0), (-2.0, 52.0), (0.0, 5.0), &por, Skin::Ashlar(16.0, 5.0), seed);
            s.steps((-10.0, 10.0), 3, 1.7, 3.5, 5.0, &por, seed + 1);
            s.block((-22.0, 22.0), (2.0, 50.0), (5.0, 46.0), &por, Skin::Ashlar(14.0, 6.0), seed + 2);
            // a great door in a deep stone frame under a lintel
            s.block((-12.0, 12.0), (-3.0, 3.0), (5.0, 44.0), &por, Skin::Polished, seed + 3);
            s.door(-3.0, 3.0, 5.0, 14.0, 36.0, &por, &wd, CLOTH[0]);
            s.block((-24.0, 24.0), (-1.0, 52.0), (46.0, 50.0), &por, Skin::Polished, seed + 4);
            let r_ = red();
            let (a, c) = (s.p(-23.0, -1.0, 46.0), s.p(23.0, -1.0, 47.5));
            s.cv.line(a.0 as i32, a.1 as i32, c.0 as i32, c.1 as i32, r_[3]);
            roof_d(&mut s, (-26.0, 26.0), (-2.0, 52.0), 50.0, 22.0, &por, &rf, seed);
            pediment_group(&mut s, -2.0, 0.0, 26.0, 50.0, 22.0, &por, seed + 2);
            // a sphinx crouching on the apex: haunch, chest, raised head and folded wing
            let (px, py) = s.p(0.0, -2.0, 72.0);
            lump(&mut s.cv, px - 2.0, py - 4.0, 5.0, 3.6, &lim, seed, 0.05, 0.05, 0.0);
            lump(&mut s.cv, px + 3.0, py - 7.0, 2.6, 4.2, &lim, seed + 1, 0.05, 0.06, 0.0);
            lump(&mut s.cv, px + 3.0, py - 12.0, 2.2, 2.2, &lim, seed + 2, 0.05, 0.08, 0.0);
            s.cv.rect(px as i32 - 7, py as i32 - 1, 12, 1, lim[1]);
            s.finish()
        }
    }
}

/// Ruins, which stand for the passing of time. `v % 3`: 0 a row of four standing Doric columns joined by a length of
/// architrave on a broken stylobate, fallen drums at the foot; 1 one tall Ionic column alone on its base with a fallen
/// capital and drums; 2 the footing of a temple, stepped and weedy, with column stumps and the broken base of an altar.
pub fn ruin(v: u32) -> Sprite {
    let seed = v * 23 + 1;
    let (lim, por) = (marble(), poros());
    match v % 3 {
        0 => {
            let mut s = Sc::new(180, 150, 70, 130);
            s.block((-44.0, 44.0), (-4.0, 22.0), (0.0, 5.0), &lim, Skin::Ashlar(18.0, 5.0), seed);
            for (i, x) in [-30.0f32, -10.0, 10.0, 30.0].iter().enumerate() {
                let h = [38.0f32, 38.0, 38.0, 22.0][i];
                doric(&mut s, *x, 8.0, 5.0, 5.0 + h, 8, &lim, seed + i as u32);
            }
            // a stretch of architrave that still bridges the first three
            s.block((-34.0, 14.0), (3.0, 13.0), (43.0, 49.0), &lim, Skin::Polished, seed + 4);
            for (i, (dx, dd)) in [(34.0f32, -2.0f32), (16.0, -4.0)].iter().enumerate() {
                let (px, py) = s.p(*dx, *dd, 0.0);
                lump(&mut s.cv, px, py - 3.0, 8.0, 3.6, &lim, seed + 10 + i as u32, 0.05, 0.0, 0.1);
            }
            s.finish()
        }
        1 => {
            let mut s = Sc::new(130, 160, 50, 140);
            s.block((-14.0, 14.0), (0.0, 20.0), (0.0, 6.0), &lim, Skin::Ashlar(14.0, 3.0), seed);
            ionic(&mut s, 0.0, 10.0, 6.0, 62.0, 8, &lim, seed + 1);
            for (i, (dx, dd)) in [(24.0f32, -2.0f32), (36.0, 4.0)].iter().enumerate() {
                let (px, py) = s.p(*dx, *dd, 0.0);
                lump(&mut s.cv, px, py - 3.0, 8.0, 3.6, &lim, seed + 10 + i as u32, 0.05, 0.0, 0.1);
            }
            let (px, py) = s.p(-26.0, -2.0, 0.0);
            lump(&mut s.cv, px, py - 4.0, 9.0, 4.4, &lim, seed + 12, 0.05, 0.0, 0.1);
            s.cv.rect(px as i32 - 6, py as i32 - 2, 12, 1, lim[5]);
            s.finish()
        }
        _ => {
            let mut s = Sc::new(190, 100, 70, 80);
            s.block((-48.0, 48.0), (-4.0, 36.0), (0.0, 4.0), &por, Skin::Ashlar(20.0, 4.0), seed);
            s.block((-44.0, 44.0), (0.0, 32.0), (4.0, 8.0), &por, Skin::Ashlar(20.0, 4.0), seed + 1);
            for (i, x) in [-32.0f32, -16.0, 0.0, 16.0, 32.0].iter().enumerate() {
                let (px, py) = s.p(*x, 6.0, 8.0);
                let h = [8.0f32, 14.0, 5.0, 11.0, 7.0][i];
                s.cv.rect(px as i32 - 4, py as i32 - h as i32, 8, h as i32, por[3]);
                s.cv.rect(px as i32 - 4, py as i32 - h as i32, 8, 2, por[5]);
                s.cv.rect(px as i32 + 3, py as i32 - h as i32 + 2, 1, h as i32 - 2, por[1]);
            }
            s.block((24.0, 36.0), (14.0, 24.0), (8.0, 14.0), &lim, Skin::Ashlar(6.0, 3.0), seed + 2);
            s.finish()
        }
    }
}
