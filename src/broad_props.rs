//! Props of the Broad Lands: a birchbark wigwam, a wild rice rack, a burial scaffold, a kiva, the cliff dwelling, an
//! inuksuk and an arch of whale bone. Painted with the six-tone ramps and lit from the upper left like the redone clusters.

use crate::canvas::*;
use crate::paint::{lump, put, ramp6};
use crate::props::{Sprite, finish};

/// A wall of laid stones in rows of uneven blocks; `lit` picks the lit face (true) or the face in shade.
#[allow(clippy::too_many_arguments)]
fn masonry(cv: &mut Cv, x0: i32, y0: i32, w: i32, h: i32, pal: &[Rgb; 6], seed: u32, lit: bool) {
    let mut y = y0;
    let mut row = 0;
    while y < y0 + h {
        let rh = 4 + (hash(row, 1, seed) % 2) as i32;
        let mut x = x0 - (hash(row, 2, seed) % 6) as i32;
        while x < x0 + w {
            let bw = 6 + (hash(x, y, seed) % 6) as i32;
            let tone =
                if lit { 3 + (hash(x, y, seed + 3) % 2) as usize } else { 1 + (hash(x, y, seed + 3) % 2) as usize };
            for yy in y..(y + rh).min(y0 + h) {
                for xx in x.max(x0)..(x + bw).min(x0 + w) {
                    let edge = yy == y + rh - 1 || xx == x + bw - 1;
                    let top = yy == y && lit;
                    let c = if edge {
                        pal[if lit { 1 } else { 0 }]
                    } else if top {
                        pal[(tone + 1).min(5)]
                    } else {
                        pal[tone]
                    };
                    cv.set(xx, yy, c);
                }
            }
            x += bw;
        }
        y += rh;
        row += 1;
    }
}

/// A dome of overlapping birchbark sheets over bent saplings, with a doorway hung with a hide.
pub fn wigwam(v: u32) -> Sprite {
    let mut cv = Cv::new(92, 70);
    let bark = ramp6([[220, 196, 150], [206, 180, 134], [214, 188, 142]][(v % 3) as usize]);
    let (cx, base, rx, ry) = (46.0f32, 64.0f32, 40.0f32, 52.0f32);
    cv.ell(cx, base + 1.0, rx + 3.0, 6.0, [74, 58, 40]);
    for y in 0..=base as i32 {
        for x in 0..92 {
            let (u, w) = ((x as f32 + 0.5 - cx) / rx, (base - y as f32) / ry);
            let r2 = u * u + w * w;
            if r2 > 1.0 {
                continue;
            }
            let nz = (1.0 - r2).sqrt();
            let l = 0.45 + (-u * 0.5 + w * 0.3 + nz * 0.45) * 0.55;
            // sheets of bark laid in courses; each course overlaps the one below, with a dark seam and a lighter lip
            let course = (y + 3) % 6;
            let sheet = hash((x + (y / 6) * 11) / 14, y / 6, 7);
            let mut l = l + (sheet % 5) as f32 * 0.025 - 0.05;
            if course == 0 {
                l -= 0.2;
            } else if course == 1 {
                l += 0.07;
            }
            put(&mut cv, x, y, &bark, l.clamp(0.0, 1.0));
        }
    }
    // lashings of root over the courses and the sapling ribs showing at the crown
    for k in [-26i32, -12, 0, 13, 27] {
        for y in (8..62).step_by(1) {
            let x = cx as i32 + k + ((y as f32 * 0.5).sin() * (1.0 + k.abs() as f32 * 0.05)) as i32;
            let (u, w) = ((x as f32 - cx) / rx, (base - y as f32) / ry);
            if u * u + w * w < 0.96 && y % 3 != 0 {
                cv.set(x, y, bark[0]);
            }
        }
    }
    for dx in [-3.0f32, 0.0, 3.0] {
        cv.thick(cx + dx * 0.6, 14.0, cx + dx * 1.4, 4.0, 1.4, 1.0, [96, 70, 44]);
    }
    // the doorway, hung with a hide and a flap of it rolled up
    cv.poly(
        &[(cx - 8.0, base), (cx - 8.0, 44.0), (cx - 4.0, 38.0), (cx + 4.0, 38.0), (cx + 8.0, 44.0), (cx + 8.0, base)],
        [34, 24, 22],
    );
    cv.poly(&[(cx - 9.0, 40.0), (cx + 9.0, 40.0), (cx + 7.0, 47.0), (cx - 7.0, 47.0)], [150, 108, 70]);
    cv.rect(cx as i32 - 7, 47, 14, 1, [104, 72, 46]);
    cv.rect(cx as i32 - 9, 38, 18, 2, [190, 150, 100]);
    finish(cv, 46, 64)
}

/// A wild rice rack: bundles of ripened rice hung by their heads along a pole, a mat of grain spread under it.
pub fn rice_rack(v: u32) -> Sprite {
    let mut cv = Cv::new(84, 56);
    let wood = ramp6([140, 100, 62]);
    let gold = ramp6([218, 184, 92]);
    let straw = ramp6([196, 168, 104]);
    // the mat on the ground
    cv.ell(42.0, 50.0, 38.0, 5.0, [86, 66, 44]);
    cv.ell(41.0, 49.0, 34.0, 4.0, straw[3]);
    for i in 0..40 {
        let (x, y) = (10 + (hash(i, 3, 9) % 62) as i32, 46 + (hash(i, 4, 9) % 6) as i32);
        cv.set(x, y, gold[(2 + hash(i, 5, 9) % 3) as usize]);
    }
    // two forked posts and the cross pole
    for x in [8.0f32, 76.0] {
        cv.thick(x, 52.0, x, 12.0, 3.4, 2.8, wood[2]);
        cv.thick(x - 1.0, 52.0, x - 1.0, 12.0, 1.2, 1.0, wood[4]);
        cv.thick(x, 14.0, x - 4.0, 6.0, 2.0, 1.4, wood[3]);
        cv.thick(x, 14.0, x + 4.0, 6.0, 2.0, 1.4, wood[2]);
    }
    cv.thick(4.0, 9.0, 80.0, 9.0, 3.0, 3.0, wood[3]);
    cv.thick(4.0, 8.0, 80.0, 8.0, 1.0, 1.0, wood[5]);
    // the hanging bundles, each tied at the top, heavy-headed and fringed at the foot
    let n = 6 + (v % 2) as i32;
    for i in 0..n {
        let x = 14.0 + i as f32 * (56.0 / (n - 1) as f32);
        let len = 28.0 + (hash(i, 1, 4) % 6) as f32;
        let sway = (hash(i, 2, 4) % 3) as f32 - 1.0;
        lump(&mut cv, x + sway * 0.4, 9.0 + len * 0.5, 4.6, len * 0.5, &gold, i as u32 + 3, 0.1, 0.0, 0.25);
        cv.thick(x, 10.0, x + sway, 10.0 + len, 1.0, 0.8, gold[1]);
        cv.rect(x as i32 - 2, 12, 5, 2, [168, 52, 40]);
        for k in -2..=2 {
            cv.thick(x + k as f32, 10.0 + len * 0.8, x + k as f32 * 1.6 + sway, 11.0 + len + 3.0, 1.0, 0.5, gold[2]);
        }
    }
    finish(cv, 42, 52)
}

/// A burial scaffold of the Plains: four forked poles, a platform and a bundle in a painted robe, feathers, a painted
/// skull below. `v`: 0 a feather fan, 1 a hung shield, 2 a hoop with feathers.
pub fn burial_scaffold(v: u32) -> Sprite {
    let mut cv = Cv::new(80, 112);
    let wood = ramp6([132, 92, 58]);
    let robe = ramp6([128, 82, 52]);
    cv.ell(40.0, 102.0, 34.0, 6.0, [70, 56, 40]);
    // back poles first (a little higher on the screen), then the platform, then the front poles
    for x in [24.0f32, 56.0] {
        cv.thick(x, 94.0, x, 40.0, 3.2, 2.6, wood[1]);
        cv.thick(x - 0.8, 94.0, x - 0.8, 40.0, 1.0, 1.0, wood[3]);
    }
    cv.poly_with(&[(14.0, 58.0), (66.0, 58.0), (72.0, 50.0), (20.0, 50.0)], |x, y| {
        if (y + x / 5) % 4 == 0 { wood[1] } else { wood[3] }
    });
    cv.poly(&[(14.0, 58.0), (66.0, 58.0), (66.0, 62.0), (14.0, 62.0)], wood[1]);
    cv.rect(14, 58, 52, 1, wood[5]);
    for x in [14.0f32, 66.0] {
        cv.thick(x, 100.0, x, 52.0, 4.0, 3.4, wood[2]);
        cv.thick(x - 1.0, 100.0, x - 1.0, 52.0, 1.4, 1.2, wood[4]);
        cv.thick(x, 54.0, x - 3.0, 46.0, 2.0, 1.4, wood[3]);
        // lashings of red cloth
        cv.rect(x as i32 - 3, 62, 7, 2, [176, 48, 38]);
        cv.rect(x as i32 - 3, 80, 7, 2, [176, 48, 38]);
    }
    cv.thick(14.0, 82.0, 66.0, 82.0, 1.4, 1.4, wood[1]);
    // the bundle: a body wrapped in a robe, bound with red and white bands, lying along the platform
    lump(&mut cv, 41.0, 46.0, 24.0, 6.4, &robe, 4, 0.06, 0.0, 0.2);
    for x in [30, 42, 54] {
        cv.rect(x, 40, 3, 11, if x == 42 { [236, 230, 214] } else { [176, 48, 38] });
    }
    lump(&mut cv, 19.0, 45.0, 5.0, 4.4, &ramp6([198, 140, 102]), 6, 0.05, 0.0, 0.0);
    match v % 3 {
        0 => {
            for k in 0..5 {
                let a = -0.9 + k as f32 * 0.45;
                cv.thick(41.0, 40.0, 41.0 + a * 22.0, 14.0 - (a.abs()) * 6.0, 2.2, 0.8, [236, 232, 220]);
            }
            cv.rect(38, 38, 7, 3, [176, 48, 38]);
        }
        1 => {
            lump(&mut cv, 41.0, 20.0, 9.0, 9.0, &ramp6([212, 176, 120]), 8, 0.05, 0.0, 0.0);
            cv.thick(41.0, 12.0, 41.0, 28.0, 1.2, 1.2, [176, 48, 38]);
            cv.thick(33.0, 20.0, 49.0, 20.0, 1.2, 1.2, [176, 48, 38]);
            cv.thick(41.0, 28.0, 41.0, 40.0, 0.8, 0.8, wood[1]);
        }
        _ => {
            for i in 0..16 {
                let a = i as f32 / 16.0 * std::f32::consts::TAU;
                cv.thick(
                    41.0 + a.cos() * 8.0,
                    20.0 + a.sin() * 8.0,
                    41.0 + (a + 0.4).cos() * 8.0,
                    20.0 + (a + 0.4).sin() * 8.0,
                    1.4,
                    1.4,
                    wood[3],
                );
            }
            cv.thick(41.0, 12.0, 41.0, 28.0, 0.8, 0.8, [226, 220, 204]);
            cv.thick(33.0, 20.0, 49.0, 20.0, 0.8, 0.8, [226, 220, 204]);
            for (dx, c) in [(-5.0f32, [56, 96, 160]), (0.0, [176, 48, 38]), (5.0, [236, 232, 220])] {
                cv.thick(41.0 + dx, 28.0, 41.0 + dx * 1.2, 38.0, 1.6, 0.6, c);
            }
        }
    }
    // feathers tied to the front poles
    for x in [14.0f32, 66.0] {
        cv.thick(x + 1.0, 64.0, x + 2.0, 74.0, 2.2, 0.8, [236, 232, 220]);
        cv.set(x as i32 + 2, 75, [30, 26, 34]);
    }
    // a buffalo skull painted red, lying in the grass in front
    let bone = ramp6([232, 222, 196]);
    cv.thick(28.0, 94.0, 22.0, 90.0, 2.4, 1.0, bone[3]);
    cv.thick(52.0, 94.0, 58.0, 90.0, 2.4, 1.0, bone[3]);
    lump(&mut cv, 40.0, 96.0, 10.0, 5.0, &bone, 2, 0.06, 0.0, 0.0);
    cv.rect(37, 92, 6, 2, [176, 48, 38]);
    cv.set(36, 96, [30, 24, 26]);
    cv.set(44, 96, [30, 24, 26]);
    finish(cv, 40, 104)
}

/// A kiva: a round pit lined with stone, its roof open, a ladder poking out of it.
pub fn kiva() -> Sprite {
    let mut cv = Cv::new(96, 66);
    let stone = ramp6([206, 158, 104]);
    let (cx, cy) = (48.0f32, 44.0f32);
    // the outer wall: a ring of dressed stone with a lit top edge
    for y in 20..62 {
        for x in 4..92 {
            let (u, w) = ((x as f32 + 0.5 - cx) / 42.0, (y as f32 + 0.5 - cy) / 17.0);
            let r = u * u + w * w;
            if r <= 1.0 {
                let l = 0.55 + (-u * 0.35 + (-w) * 0.3) * 0.6;
                let seam = (x / 7 + (y / 5) * 3) % 4 == 0 && y % 5 == 0 || (x + (y / 5) * 3) % 7 == 0;
                put(&mut cv, x, y, &stone, if seam { l - 0.2 } else { l }.clamp(0.0, 1.0));
            }
        }
    }
    for y in 20..62 {
        for x in 4..92 {
            let (u, w) = ((x as f32 + 0.5 - cx) / 42.0, (y as f32 + 0.5 - (cy + 6.0)) / 17.0);
            if u * u + w * w > 1.0
                && ((x as f32 + 0.5 - cx) / 42.0).powi(2) + ((y as f32 + 0.5 - cy) / 17.0).powi(2) <= 1.0
            {
                // the front face of the wall under the rim
            }
        }
    }
    // the sunken floor, dark, with the rim of the opening
    cv.ell(cx, cy - 3.0, 32.0, 11.0, stone[5]);
    cv.ell(cx, cy - 2.0, 30.0, 10.0, [40, 26, 24]);
    cv.ell(cx, cy, 24.0, 7.0, [60, 40, 34]);
    cv.ell(cx, cy - 1.0, 12.0, 3.0, [106, 78, 56]);
    // the ladder
    for x in [54.0f32, 61.0] {
        cv.thick(x, cy + 2.0, x + 1.0, 8.0, 2.4, 2.0, [150, 106, 66]);
        cv.thick(x - 0.6, cy + 2.0, x + 0.4, 8.0, 0.8, 0.8, [200, 154, 100]);
    }
    for i in 0..5 {
        let y = 14.0 + i as f32 * 6.0;
        cv.thick(54.0, y, 61.0, y, 1.6, 1.6, [120, 84, 52]);
    }
    finish(cv, 48, 58)
}

/// The cliff dwelling: a great arched alcove in a sandstone cliff, with towers and rooms of laid stone, beams, doorways
/// and a ladder.
pub fn cliff_house() -> Sprite {
    let (w, h) = (230, 170);
    let mut cv = Cv::new(w, h);
    let rock = ramp6([204, 140, 90]);
    let stone = ramp6([224, 178, 120]);
    let (cx, base) = (115.0f32, 160.0f32);
    // the cliff: a tall face with a ragged top, streaked with desert varnish
    cv.poly_with(
        &[
            (6.0, base),
            (14.0, 40.0),
            (30.0, 18.0),
            (70.0, 8.0),
            (120.0, 14.0),
            (172.0, 6.0),
            (210.0, 22.0),
            (222.0, 52.0),
            (226.0, base),
        ],
        |x, y| {
            let streak = vnoise(x as f32 * 0.35, y as f32 * 0.04, 5);
            let band = ((y + (x / 23) * 3) / 9) % 3;
            let mut c = rock[[3, 4, 3][band as usize]];
            if x < 80 {
                c = rock[(rock.iter().position(|&r| r == c).unwrap_or(3) + 1).min(5)];
            } else if x > 160 {
                c = rock[(rock.iter().position(|&r| r == c).unwrap_or(3)).saturating_sub(1)];
            }
            if streak > 0.62 && y < 120 {
                c = rock[1];
            }
            c
        },
    );
    // crumbs of rock and scrub along the top and the talus below
    for i in 0..30 {
        let (x, y) = (12 + (hash(i, 1, 21) % 206) as i32, 12 + (hash(i, 2, 21) % 28) as i32);
        cv.set(x, y, rock[2]);
    }
    // the alcove: a deep arch, dark under the overhang, its lip catching the light
    cv.ell(cx, 100.0, 92.0, 62.0, rock[0]);
    cv.rect(23, 100, 184, 60, rock[0]);
    cv.ell(cx, 99.0, 88.0, 58.0, [74, 40, 34]);
    cv.rect(27, 100, 176, 60, [74, 40, 34]);
    for i in 0..60 {
        let a = std::f32::consts::PI + i as f32 / 60.0 * std::f32::consts::PI;
        let (x, y) = (cx + a.cos() * 92.0, 100.0 + a.sin() * 62.0);
        cv.thick(x, y, x, y + 1.0, 3.0, 3.0, rock[if a.cos() < 0.0 { 5 } else { 2 }]);
    }
    // the back wall of the alcove, a shade lighter than the roof, then the buildings
    cv.rect(26, 120, 178, 40, [112, 66, 50]);
    // left house: two storeys with a T-shaped door and a window
    masonry(&mut cv, 36, 96, 44, 64, &stone, 31, true);
    masonry(&mut cv, 80, 100, 8, 60, &stone, 33, false);
    cv.rect(36, 94, 52, 3, stone[5]);
    cv.rect(36, 97, 52, 1, stone[0]);
    for x in [40, 52, 64, 76] {
        cv.rect(x, 90, 4, 5, [96, 62, 40]); // beam ends under the roof edge
        cv.rect(x, 90, 4, 1, [150, 108, 70]);
    }
    cv.rect(48, 132, 8, 14, [30, 20, 20]);
    cv.rect(46, 132, 12, 4, [30, 20, 20]);
    cv.rect(52, 106, 8, 8, [30, 20, 20]);
    // the round tower in the middle: stone laid in courses on a cylinder
    for y in 66..160 {
        for x in 98..138 {
            let u = (x as f32 + 0.5 - 118.0) / 20.0;
            if u.abs() > 1.0 {
                continue;
            }
            let l = (0.5 + (-u * 0.55) * 0.6 + 0.12).clamp(0.0, 1.0);
            let course = (y - 66) / 5;
            let off = (course * 7) % 9;
            let seam = (y - 66) % 5 == 4 || (x + off) % 10 == 0;
            put(&mut cv, x, y, &stone, if seam { l - 0.22 } else { l }.clamp(0.0, 1.0));
        }
    }
    cv.ell(118.0, 66.0, 20.0, 4.0, stone[5]);
    cv.ell(118.0, 66.0, 18.0, 3.0, stone[3]);
    for (dx, y) in [(-14i32, 76i32), (-5, 76), (4, 76), (13, 76), (-9, 76), (9, 76)] {
        cv.rect(118 + dx - 1, y - 1, 3, 4, [96, 62, 40]);
    }
    cv.rect(112, 90, 5, 9, [30, 20, 20]); // window
    cv.rect(122, 108, 4, 7, [30, 20, 20]);
    cv.rect(112, 134, 9, 18, [30, 20, 20]); // doorway of the tower, T shaped
    cv.rect(110, 134, 13, 4, [30, 20, 20]);
    // right block: lower rooms stepping down, each with a low door
    masonry(&mut cv, 144, 110, 40, 50, &stone, 41, true);
    masonry(&mut cv, 170, 96, 28, 64, &stone, 43, true);
    cv.rect(144, 108, 40, 3, stone[5]);
    cv.rect(170, 94, 28, 3, stone[5]);
    for x in [148, 160, 174, 186] {
        cv.rect(x, 104, 4, 4, [96, 62, 40]);
    }
    cv.rect(152, 138, 8, 12, [30, 20, 20]);
    cv.rect(150, 138, 12, 3, [30, 20, 20]);
    cv.rect(180, 118, 7, 7, [30, 20, 20]);
    cv.rect(182, 140, 8, 12, [30, 20, 20]);
    // a ladder leaning on the left house, a stack of beams, pots on the ledge
    for x in [90.0f32, 96.0] {
        cv.thick(x, 156.0, x - 3.0, 112.0, 2.0, 1.8, [160, 114, 70]);
    }
    for i in 0..7 {
        let y = 150.0 - i as f32 * 6.0;
        cv.thick(91.0 - i as f32 * 0.4, y, 97.0 - i as f32 * 0.4, y, 1.4, 1.4, [120, 84, 52]);
    }
    for (x, y, c) in [(134i32, 156i32, [176, 78, 48]), (141, 157, [226, 214, 190]), (30, 157, [176, 78, 48])] {
        lump(&mut cv, x as f32, y as f32, 4.0, 4.4, &ramp6(c), x as u32, 0.05, 0.0, 0.0);
    }
    // the ledge floor and a slope of fallen stone in front
    cv.rect(26, 158, 178, 4, rock[1]);
    cv.rect(26, 158, 178, 1, rock[4]);
    for i in 0..22 {
        let (x, y) = (14.0 + (hash(i, 7, 5) % 200) as f32, 160.0 + (hash(i, 8, 5) % 6) as f32);
        lump(&mut cv, x, y, 5.0 + (i % 3) as f32 * 1.5, 3.2, &rock, i as u32, 0.12, -0.04, 0.1);
    }
    finish(cv, 115, 164)
}

/// An inuksuk of stacked stones. `v`: 0 a figure with arms, 1 a tall pillar, 2 a squat cairn with a window.
pub fn inuksuk(v: u32) -> Sprite {
    let mut cv = Cv::new(60, 76);
    let g = ramp6([158, 162, 170]);
    let snow = ramp6([240, 246, 252]);
    cv.ell(30.0, 68.0, 22.0, 5.0, [120, 130, 150]);
    let stone = |cv: &mut Cv, x: f32, y: f32, rx: f32, ry: f32, s: u32| lump(cv, x, y, rx, ry, &g, s, 0.1, 0.0, 0.18);
    match v % 3 {
        0 => {
            // two legs, a body, an arm stone laid across, a head
            stone(&mut cv, 22.0, 60.0, 6.0, 7.0, 1);
            stone(&mut cv, 38.0, 60.0, 6.0, 7.0, 2);
            stone(&mut cv, 22.0, 49.0, 5.0, 6.0, 3);
            stone(&mut cv, 38.0, 49.0, 5.0, 6.0, 4);
            stone(&mut cv, 30.0, 41.0, 11.0, 5.0, 5);
            stone(&mut cv, 30.0, 31.0, 7.0, 6.0, 6);
            stone(&mut cv, 30.0, 22.0, 4.0, 3.6, 7);
            stone(&mut cv, 17.0, 30.0, 10.0, 3.4, 8);
            stone(&mut cv, 43.0, 30.0, 10.0, 3.4, 9);
            lump(&mut cv, 30.0, 19.0, 4.0, 1.6, &snow, 4, 0.12, 0.0, 0.0);
        }
        1 => {
            for (i, (rx, ry)) in
                [(9.0f32, 7.0f32), (7.0, 6.0), (6.0, 6.0), (5.0, 6.0), (4.4, 5.0), (3.6, 4.0)].iter().enumerate()
            {
                let y = 62.0 - i as f32 * 10.0;
                stone(&mut cv, 30.0 + [0.0, 1.0, -1.0, 0.5, -0.5, 0.0][i], y, *rx, *ry, 10 + i as u32);
            }
            lump(&mut cv, 30.0, 8.0, 3.6, 1.8, &snow, 5, 0.12, 0.0, 0.0);
        }
        _ => {
            // two pillars and a lintel making a window, a small stone on top
            for x in [14.0f32, 46.0] {
                stone(&mut cv, x, 60.0, 7.0, 7.0, 20);
                stone(&mut cv, x + 0.5, 48.0, 6.0, 6.0, 21);
                stone(&mut cv, x - 0.5, 37.0, 5.0, 5.0, 22);
            }
            stone(&mut cv, 30.0, 29.0, 20.0, 5.0, 23);
            stone(&mut cv, 30.0, 20.0, 8.0, 5.0, 24);
            lump(&mut cv, 30.0, 16.0, 6.0, 1.8, &snow, 6, 0.12, 0.0, 0.0);
            cv.ell(30.0, 60.0, 8.0, 12.0, [56, 64, 86]);
        }
    }
    // drifted snow in the cracks at the foot
    lump(&mut cv, 18.0, 67.0, 8.0, 2.4, &snow, 7, 0.1, 0.0, 0.0);
    lump(&mut cv, 44.0, 67.0, 7.0, 2.2, &snow, 8, 0.1, 0.0, 0.0);
    finish(cv, 30, 68)
}

/// An arch of two great whale jawbones set in the ground and leaning together, with vertebrae at their feet.
pub fn whale_arch() -> Sprite {
    let mut cv = Cv::new(112, 112);
    let bone = ramp6([230, 222, 200]);
    let snow = ramp6([240, 246, 252]);
    cv.ell(56.0, 102.0, 46.0, 7.0, [120, 130, 150]);
    // each jaw is a long curve, thick at the foot and thin at the tip, crossing at the top
    for (side, x0, x1) in [(0, 16.0f32, 66.0f32), (1, 96.0, 46.0)] {
        let pts: Vec<(f32, f32)> = (0..=24)
            .map(|i| {
                let t = i as f32 / 24.0;
                let x = x0 + (x1 - x0) * t
                    - (std::f32::consts::PI * t).sin() * (if side == 0 { -1.0 } else { 1.0 }) * 6.0 * (1.0 - t);
                (x + (x1 - x0) * 0.0, 100.0 - 92.0 * (t * (2.0 - t)))
            })
            .collect();
        for (i, p) in pts.windows(2).enumerate() {
            let t = i as f32 / 24.0;
            let th = 11.0 - 7.6 * t;
            cv.thick(p[0].0 + 1.2, p[0].1, p[1].0 + 1.2, p[1].1, th, th - 0.3, bone[1]);
            cv.thick(p[0].0, p[0].1, p[1].0, p[1].1, th - 1.2, th - 1.5, bone[3]);
            cv.thick(
                p[0].0 - 1.4,
                p[0].1,
                p[1].0 - 1.4,
                p[1].1,
                (th - 4.0).max(1.0),
                (th - 4.3).max(1.0),
                bone[5 - side],
            );
        }
        // the dark pits where the teeth once sat
        for k in [0.2f32, 0.34, 0.48] {
            let i = (k * 24.0) as usize;
            cv.rect(pts[i].0 as i32 + 1, pts[i].1 as i32, 2, 2, bone[0]);
        }
    }
    // vertebrae at the feet, and drifts of snow
    for (x, y, r) in [(10.0f32, 100.0f32, 6.0f32), (22.0, 104.0, 5.0), (102.0, 102.0, 6.4), (88.0, 105.0, 4.4)] {
        lump(&mut cv, x, y, r, r * 0.7, &bone, x as u32, 0.1, 0.0, 0.1);
        cv.ell(x, y, r * 0.3, r * 0.2, bone[0]);
    }
    for (x, r) in [(16.0f32, 10.0f32), (96.0, 10.0), (56.0, 8.0)] {
        lump(&mut cv, x, 103.0, r, 3.4, &snow, x as u32, 0.1, 0.0, 0.0);
    }
    finish(cv, 56, 104)
}

#[cfg(test)]
mod tests {
    /// `BN_BROAD=/tmp/b.ppm cargo test --release dump_broad`: the Broad Lands props enlarged, on snow-grey grass.
    #[test]
    fn dump_broad() {
        let Ok(path) = std::env::var("BN_BROAD") else { return };
        let all = [
            super::wigwam(0),
            super::rice_rack(0),
            super::burial_scaffold(0),
            super::burial_scaffold(1),
            super::burial_scaffold(2),
            super::kiva(),
            super::cliff_house(),
            super::inuksuk(0),
            super::inuksuk(1),
            super::inuksuk(2),
            super::whale_arch(),
        ];
        let k = 3usize;
        let total: usize = all.iter().map(|s| s.cv.w as usize + 6).sum();
        let h = all.iter().map(|s| s.cv.h as usize).max().unwrap_or(0);
        let mut out = vec![[104u8, 142, 84]; total * k * h * k];
        let mut x0 = 0usize;
        for s in &all {
            for y in 0..s.cv.h as usize * k {
                for x in 0..s.cv.w as usize * k {
                    let (sx, sy) = ((x / k) as i32, (y / k) as i32);
                    if s.cv.opaque(sx, sy) {
                        if let Some(c) = s.cv.get(sx, sy) {
                            out[(y + (h - s.cv.h as usize) * k) * total * k + x0 * k + x] = c;
                        }
                    }
                }
            }
            x0 += s.cv.w as usize + 6;
        }
        let mut b = format!("P6\n{} {}\n255\n", total * k, h * k).into_bytes();
        for c in out {
            b.extend_from_slice(&c);
        }
        std::fs::write(path, b).unwrap();
    }
}
