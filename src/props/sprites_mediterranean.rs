use super::*;

pub(super) fn pyramid(w: i32, h: i32, seed: u32) -> Sprite {
    let mut cv = Cv::new(w + 8, h + 12);
    let pal = ramp([218, 184, 120]);
    let (cx, base) = (w / 2 + 4, h + 6);
    let course = (h / 22).max(4);
    for y in 0..h {
        let c = y / course;
        // the outline steps in at every course
        let hw = ((c + 1) * course) as f32 / h as f32 * (w as f32 / 2.0);
        let hw = hw.min(w as f32 / 2.0);
        for x in (cx as f32 - hw).round() as i32..(cx as f32 + hw).round() as i32 {
            let left = x < cx;
            let seam = (x - cx).abs();
            let bw = 12;
            let joint = (x + (c % 2) * 6) % bw == 0;
            let mut t = if left { 3 } else { 1 };
            if y % course == course - 1 || (joint && rnd(x, c, seed) < 0.55) {
                t = if left { 2 } else { 0 };
            } else if y % course == 0 && left {
                t = 3;
            }
            if seam < 1 {
                t = 2;
            }
            cv.set(x, 6 + y, pal[t]);
        }
    }
    // gold capstone
    for y in 0..course {
        let hw = (y as f32 + 1.0) / h as f32 * (w as f32 / 2.0) + 1.0;
        for x in (cx as f32 - hw) as i32..(cx as f32 + hw) as i32 {
            cv.set(x, 6 + y, if x < cx { [250, 220, 110] } else { [214, 170, 70] });
        }
    }
    // doorway
    let dw = (w / 24).max(3);
    cv.rect(cx - dw, base - 6 - (h / 8).max(7), dw * 2, (h / 8).max(7), [48, 36, 34]);
    finish(cv, cx, base)
}

pub(super) fn obelisk() -> Sprite {
    let mut cv = Cv::new(30, 100);
    let pal = ramp([200, 168, 116]);
    for y in 0..82 {
        let hw = 7.0 - y as f32 * 0.02 + 0.0;
        let hw = if y < 4 { 3.0 + y as f32 } else { hw };
        for x in (15.0 - hw) as i32..(15.0 + hw) as i32 {
            cv.set(
                x,
                10 + y,
                pal[if (x as f32) < 15.0 - hw * 0.2 {
                    3
                } else if (x as f32) < 15.0 + hw * 0.5 {
                    2
                } else {
                    1
                }],
            );
        }
    }
    for y in 0..5 {
        for x in (15 - y)..(15 + y) {
            cv.set(x, 5 + y, [250, 222, 120]);
        }
    }
    cv.rect(7, 90, 16, 5, pal[1]);
    cv.rect(7, 90, 16, 1, pal[3]);
    for i in 0..7 {
        cv.set(12 + (i % 2) * 4, 20 + i * 8, pal[0]);
        cv.set(13 + (i % 2) * 4, 21 + i * 8, pal[0]);
    }
    finish(cv, 15, 95)
}

/// A fluted column from a base at `y1` up to a capital at `y0`.
pub(super) fn column_at(cv: &mut Cv, cx: i32, y0: i32, y1: i32, w: i32, pal: &[Rgb; 4], capital: bool) {
    let x0 = cx - w / 2;
    for y in y0..y1 {
        for x in x0..x0 + w {
            let u = (x - x0) as f32 / w as f32;
            let flute = (x - x0) % 3 == 2;
            let t: usize = if u < 0.3 {
                3
            } else if u < 0.62 {
                2
            } else if u < 0.85 {
                1
            } else {
                0
            };
            cv.set(x, y, pal[if flute { t.saturating_sub(1) } else { t }]);
        }
    }
    cv.rect(x0 - 2, y1 - 3, w + 4, 3, pal[2]);
    cv.rect(x0 - 2, y1 - 3, w + 4, 1, pal[3]);
    if capital {
        cv.rect(x0 - 2, y0, w + 4, 3, pal[2]);
        cv.rect(x0 - 3, y0 - 2, w + 6, 2, pal[3]);
        cv.rect(x0 - 3, y0, w + 6, 1, pal[3]);
        cv.rect(x0 - 2, y0 + 2, w + 4, 1, pal[1]);
    }
}

pub(super) fn column(broken: bool, col: [u8; 3]) -> Sprite {
    let mut cv = Cv::new(30, 74);
    let pal = ramp(col);
    if broken {
        column_at(&mut cv, 15, 40, 66, 10, &pal, false);
        // jagged top
        for x in 10..20 {
            let j = (rnd(x, 1, 2) * 4.0) as i32;
            for y in 36..36 + j {
                cv.clear(x, y);
            }
        }
        cv.rect(2, 62, 14, 3, pal[1]);
    } else {
        column_at(&mut cv, 15, 10, 66, 10, &pal, true);
    }
    finish(cv, 15, 66)
}

pub(super) fn temple(seed: u32) -> Sprite {
    let w = 200;
    let mut cv = Cv::new(w + 8, 132);
    let pal = ramp([232, 228, 214]);
    let dark = [66, 64, 76];
    let base = 124;
    // three steps
    for s in 0..3 {
        cv.bevel(4 + s * 5, base - 8 - s * 5 + 3, w - s * 10, 6, &pal);
        cv.rect(4 + s * 5, base - 3 - s * 5 + 1, w - s * 10, 1, pal[1]);
    }
    let ytop = base - 18;
    // dark cella wall behind the columns
    cv.rect(24, 40, w - 40, ytop - 40, dark);
    cv.rect(24, 40, w - 40, 2, shade(dark, 1.4));
    // columns
    let n = 8;
    for i in 0..n {
        let x = 22 + i * ((w - 36) / (n - 1));
        column_at(&mut cv, x, 40, ytop, 10, &pal, true);
    }
    // entablature: architrave, frieze with triglyphs, cornice
    cv.bevel(10, 28, w - 12, 8, &pal);
    cv.rect(10, 36, w - 12, 8, pal[2]);
    for i in 0..22 {
        let x = 14 + i * 8;
        cv.rect(x, 37, 3, 6, pal[1]);
        cv.rect(x, 37, 1, 6, pal[0]);
    }
    cv.rect(10, 28, w - 12, 1, pal[3]);
    // pediment
    let mid = w as f32 / 2.0 + 4.0;
    cv.poly(&[(6.0, 28.0), (mid, 2.0), (w as f32 + 2.0, 28.0)], pal[2]);
    cv.poly(&[(22.0, 25.0), (mid, 8.0), (w as f32 - 14.0, 25.0)], [172, 168, 160]);
    for i in 0..14 {
        cv.set(60 + (rnd(i, 1, seed) * 90.0) as i32, 18 + (rnd(i, 2, seed) * 6.0) as i32, [150, 146, 140]);
    }
    cv.line(6, 28, mid as i32, 2, pal[3]);
    finish(cv, w / 2 + 4, base)
}

pub(super) fn villa() -> Sprite {
    let mut cv = Cv::new(130, 104);
    let wall = ramp([226, 206, 160]);
    let tile = ramp([196, 92, 60]);
    cv.rect(10, 44, 110, 50, wall[2]);
    cv.rect(10, 44, 110, 3, wall[3]);
    cv.rect(114, 44, 6, 50, wall[1]);
    cv.rect(10, 90, 110, 4, wall[1]);
    // terracotta roof
    cv.poly_with(&[(2.0, 48.0), (22.0, 14.0), (108.0, 14.0), (128.0, 48.0)], |x, y| {
        let row = (y - 14) / 4;
        let off = if row % 2 == 0 { 0 } else { 3 };
        if (y - 14) % 4 == 3 {
            tile[0]
        } else if (x + off) % 6 == 0 {
            tile[1]
        } else if (x + y) % 11 == 0 {
            tile[3]
        } else {
            tile[2]
        }
    });
    cv.rect(18, 12, 94, 3, tile[3]);
    // arched door and windows, a small column porch
    cv.rect(54, 62, 22, 32, [46, 34, 34]);
    cv.ell(65.0, 62.0, 11.0, 9.0, [46, 34, 34]);
    for x in [24, 90] {
        cv.rect(x, 58, 14, 18, [46, 34, 34]);
        cv.rect(x, 58, 14, 2, wall[3]);
        cv.rect(x - 1, 76, 16, 3, wall[3]);
    }
    cv.rect(48, 56, 3, 38, wall[3]);
    cv.rect(79, 56, 3, 38, wall[1]);
    finish(cv, 65, 96)
}

pub(super) fn colosseum(w: i32) -> Sprite {
    let mut cv = Cv::new(w + 8, 130);
    let pal = ramp([210, 188, 146]);
    let dark = [58, 46, 44];
    let base = 124;
    // tiers: arcades with arched openings, an attic above
    let tiers = [(82, 40), (46, 36)];
    cv.rect(4, 30, w, base - 30, pal[2]);
    cv.rect(4, 30, w, 3, pal[3]);
    for (ty, th) in tiers {
        let n = w / 28;
        for i in 0..n {
            let x = 8 + i * 28;
            // pier
            cv.rect(x, ty, 8, th, pal[3]);
            cv.rect(x + 6, ty, 2, th, pal[1]);
            // arch opening
            cv.rect(x + 8, ty + 8, 16, th - 8, dark);
            cv.ell((x + 16) as f32, (ty + 9) as f32, 8.0, 7.0, dark);
            cv.rect(x + 8, ty + th - 2, 16, 2, [30, 24, 26]);
        }
        cv.rect(4, ty - 3, w, 3, pal[1]);
        cv.rect(4, ty - 3, w, 1, pal[3]);
    }
    // top attic with square windows
    for i in 0..(w / 14) {
        cv.rect(8 + i * 14, 36, 6, 6, dark);
    }
    // weathered stone blocks
    for i in 0..(w * 3) {
        let (x, y) = (4 + (rnd(i, 1, 6) * w as f32) as i32, 30 + (rnd(i, 2, 6) * 90.0) as i32);
        if cv.get(x, y) == Some(pal[2]) {
            cv.set(x, y, pal[if i % 3 == 0 { 1 } else { 3 }]);
        }
    }
    // ragged ruined top on the right
    for x in (w - 80)..w {
        let cut = ((x - (w - 80)) as f32 / 80.0 * 26.0) as i32 + (rnd(x, 1, 8) * 6.0) as i32;
        for y in 26..26 + cut {
            if y < base - 8 {
                cv.clear(x + 4, y);
            }
        }
    }
    finish(cv, w / 2 + 4, base)
}

pub(super) fn fountain() -> Sprite {
    let mut cv = Cv::new(64, 56);
    let stone = ramp([200, 198, 190]);
    let water = ramp([92, 160, 214]);
    cv.ell(32.0, 40.0, 28.0, 12.0, stone[1]);
    cv.ell(32.0, 38.0, 28.0, 11.0, stone[3]);
    cv.ell(32.0, 38.0, 24.0, 9.0, water[2]);
    cv.ell(30.0, 37.0, 14.0, 5.0, water[3]);
    for i in 0..8 {
        cv.set(14 + i * 5, 36 + (i % 3), water[0]);
    }
    cv.rect(29, 16, 6, 22, stone[2]);
    cv.rect(29, 16, 2, 22, stone[3]);
    cv.ell(32.0, 18.0, 8.0, 3.0, stone[3]);
    cv.rect(31, 6, 2, 10, water[3]);
    for (dx, dy) in [(-5, 8), (5, 8), (-8, 14), (8, 14)] {
        cv.set(32 + dx, 6 + dy, water[3]);
    }
    finish(cv, 32, 50)
}

pub(super) fn statue(seed: u32) -> Sprite {
    let mut cv = Cv::new(36, 70);
    let pal = ramp([218, 216, 206]);
    cv.bevel(8, 52, 20, 14, &pal);
    cv.bevel(5, 62, 26, 6, &pal);
    // a robed figure
    cv.blob(18.0, 30.0, 7.0, 18.0, &pal, seed, 0.05);
    cv.ell(18.0, 10.0, 4.5, 5.0, pal[3]);
    cv.thick(25.0, 24.0, 29.0, 10.0, 2.0, 2.0, pal[2]);
    cv.rect(27, 6, 2, 8, [150, 120, 70]);
    finish(cv, 18, 66)
}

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

// ---------------------------------------------------------------------------------------------------------------
// japan
// ---------------------------------------------------------------------------------------------------------------

pub(super) fn lighthouse() -> Sprite {
    let mut cv = Cv::new(60, 150);
    let st = ramp([232, 226, 214]);
    let red = ramp([188, 56, 48]);
    // tapering tower in bands of white and red
    for y in 40..140 {
        let t = (y - 40) as f32 / 100.0;
        let half = 9.0 + t * 8.0;
        let band = ((y - 40) / 16) % 2 == 0;
        for x in (30.0 - half) as i32..(30.0 + half) as i32 {
            let u = (x as f32 - (30.0 - half)) / (half * 2.0);
            let pal = if band { &st } else { &red };
            cv.set(
                x,
                y,
                pal[if u < 0.3 {
                    3
                } else if u < 0.65 {
                    2
                } else {
                    1
                }],
            );
        }
    }
    cv.rect(10, 138, 40, 6, st[1]);
    cv.rect(14, 132, 32, 8, st[2]);
    cv.rect(26, 120, 8, 14, [50, 36, 36]);
    // gallery, lamp room and roof
    cv.rect(16, 34, 28, 4, st[1]);
    cv.rect(18, 20, 24, 14, [250, 226, 140]);
    cv.rect(18, 20, 3, 14, st[0]);
    cv.rect(39, 20, 3, 14, st[0]);
    cv.rect(18, 26, 24, 2, st[0]);
    cv.poly(&[(14.0, 20.0), (30.0, 6.0), (46.0, 20.0)], red[2]);
    cv.rect(29, 2, 2, 5, st[0]);
    finish(cv, 30, 144)
}

pub(super) fn galley() -> Sprite {
    let mut cv = Cv::new(168, 92);
    let wood = ramp([104, 70, 44]);
    let hull: Vec<(f32, f32)> = vec![
        (10.0, 48.0),
        (30.0, 64.0),
        (70.0, 72.0),
        (112.0, 72.0),
        (148.0, 62.0),
        (162.0, 46.0),
        (130.0, 54.0),
        (80.0, 58.0),
        (40.0, 56.0),
    ];
    cv.poly_with(&hull, |_, y| {
        if y < 58 {
            wood[2]
        } else if (y / 3) % 2 == 0 {
            wood[1]
        } else {
            wood[0]
        }
    });
    cv.rect(26, 52, 120, 3, [196, 156, 70]);
    // a bronze ram at the bow and a curled stern
    cv.thick(10.0, 48.0, 2.0, 54.0, 3.0, 2.0, [196, 140, 60]);
    cv.thick(162.0, 46.0, 164.0, 30.0, 3.0, 2.0, wood[2]);
    cv.thick(164.0, 30.0, 158.0, 24.0, 2.0, 2.0, wood[3]);
    // a row of oars dipping into the water
    for i in 0..9 {
        let x = 36 + i * 12;
        cv.line(x, 56, x - 8, 80, wood[3]);
        cv.line(x + 1, 56, x - 7, 80, wood[2]);
        cv.rect(x - 11, 80, 5, 2, wood[3]);
    }
    // a square red sail on a short mast
    cv.rect(84, 8, 3, 48, wood[1]);
    cv.rect(58, 10, 56, 3, wood[0]);
    cv.rect(60, 13, 52, 26, [188, 52, 44]);
    cv.rect(60, 13, 52, 3, [220, 90, 70]);
    cv.rect(60, 36, 52, 3, [140, 36, 34]);
    for x in (62..110).step_by(8) {
        cv.rect(x, 14, 1, 24, [150, 40, 36]);
    }
    cv.rect(82, 22, 8, 8, [236, 206, 120]);
    finish(cv, 84, 70)
}

/// The back wall of a theatre stage: three doorways between columns under a flat roof.
pub(super) fn stage_wall() -> Sprite {
    let mut cv = Cv::new(212, 80);
    let st = ramp([230, 226, 214]);
    cv.rect(4, 22, 204, 52, st[2]);
    cv.rect(4, 22, 204, 3, st[3]);
    cv.rect(4, 70, 204, 4, st[1]);
    for k in 0..3 {
        let x = 36 + k * 62;
        cv.rect(x, 36, 24, 38, [48, 40, 44]);
        cv.ell((x + 12) as f32, 36.0, 12.0, 8.0, [48, 40, 44]);
    }
    for i in 0..7 {
        column_at(&mut cv, 14 + i * 31, 24, 72, 8, &st, true);
    }
    cv.rect(0, 12, 212, 10, st[3]);
    cv.rect(0, 20, 212, 2, st[0]);
    for x in (6..206).step_by(12) {
        cv.rect(x, 14, 6, 6, st[2]);
    }
    finish(cv, 106, 74)
}

pub(super) fn tholos() -> Sprite {
    let mut cv = Cv::new(100, 104);
    let st = ramp([236, 232, 220]);
    let roof = ramp([188, 96, 64]);
    cv.rect(10, 76, 80, 8, st[1]);
    cv.rect(6, 82, 88, 6, st[2]);
    cv.rect(6, 82, 88, 1, st[3]);
    cv.rect(16, 40, 68, 38, [60, 50, 52]);
    for i in 0..7 {
        let x = 16 + i * 11;
        column_at(&mut cv, x + 2, 34, 78, 7, &st, true);
    }
    cv.rect(10, 28, 80, 7, st[3]);
    cv.rect(10, 33, 80, 2, st[0]);
    cv.poly_with(&[(12.0, 30.0), (50.0, 2.0), (88.0, 30.0)], |x, y| {
        if (y / 3) % 2 == 0 {
            roof[2]
        } else if x < 50 {
            roof[3]
        } else {
            roof[1]
        }
    });
    cv.rect(49, 0, 3, 5, [214, 176, 70]);
    finish(cv, 50, 86)
}

/// A whitewashed cube house; odd variants carry a blue dome.
pub(super) fn white_house(v: u32) -> Sprite {
    let mut cv = Cv::new(60, 70);
    let wall = ramp([244, 242, 236]);
    let blue = ramp([44, 108, 190]);
    cv.rect(8, 28, 44, 34, wall[2]);
    cv.rect(8, 28, 8, 34, wall[3]);
    cv.rect(44, 28, 8, 34, wall[1]);
    cv.rect(8, 28, 44, 3, wall[3]);
    cv.rect(8, 60, 44, 2, wall[1]);
    if v % 2 == 1 {
        cv.ell(30.0, 28.0, 17.0, 14.0, blue[2]);
        cv.rect(10, 28, 40, 6, wall[2]);
        cv.ell(25.0, 22.0, 6.0, 5.0, blue[3]);
        cv.rect(29, 6, 2, 6, wall[3]);
    } else {
        cv.rect(6, 25, 48, 4, wall[3]);
        cv.rect(6, 28, 48, 1, wall[0]);
    }
    cv.rect(25, 40, 12, 22, blue[1]);
    cv.rect(25, 40, 12, 2, blue[0]);
    cv.rect(30, 40, 1, 22, blue[0]);
    cv.rect(13, 38, 8, 9, blue[1]);
    cv.rect(42, 38, 6, 9, blue[1]);
    cv.rect(11, 46, 12, 2, wall[0]);
    finish(cv, 30, 62)
}

// ---------------------------------------------------------------------------------------------------------------
// the golden river
// ---------------------------------------------------------------------------------------------------------------

/// A lion-bodied guardian with a royal head, lying with its paws out in front.
pub(super) fn sphinx() -> Sprite {
    let mut cv = Cv::new(150, 96);
    let st = ramp([218, 184, 124]);
    // long crouching body, haunch, tail and paws
    cv.blob(66.0, 60.0, 52.0, 20.0, &st, 3, 0.04);
    cv.blob(100.0, 52.0, 24.0, 22.0, &st, 4, 0.04);
    cv.thick(112.0, 64.0, 136.0, 78.0, 8.0, 8.0, st[2]);
    cv.rect(120, 74, 28, 8, st[2]);
    cv.rect(120, 74, 28, 2, st[3]);
    for x in [128, 136, 144] {
        cv.rect(x, 76, 1, 6, st[0]);
    }
    cv.thick(14.0, 70.0, 6.0, 52.0, 3.0, 2.0, st[1]);
    cv.rect(12, 80, 100, 4, st[1]);
    // chest, neck and head in a striped headdress
    cv.blob(118.0, 40.0, 14.0, 22.0, &st, 5, 0.03);
    cv.blob(122.0, 20.0, 13.0, 15.0, &st, 6, 0.03);
    for i in 0..7 {
        let c = if i % 2 == 0 { [60, 104, 176] } else { [226, 196, 90] };
        cv.rect(108 + i * 3, 10, 3, 24, c);
        cv.rect(134 - i * 2, 18 + i * 2, 2, 12, c);
    }
    cv.rect(112, 6, 24, 5, [226, 196, 90]);
    cv.rect(124, 22, 8, 12, st[2]);
    cv.set(128, 24, [40, 30, 30]);
    cv.set(126, 24, [40, 30, 30]);
    cv.rect(126, 34, 4, 2, [150, 70, 60]);
    finish(cv, 75, 84)
}

/// The great gate of a temple: two sloping towers joined by a lintel, with an open doorway beneath.
pub(super) fn pylon() -> Sprite {
    let mut cv = Cv::new(184, 150);
    let st = ramp([222, 192, 134]);
    for (x0, x1) in [(4, 64), (120, 180)] {
        let poly: Vec<(f32, f32)> =
            vec![(x0 as f32, 140.0), ((x0 + 6) as f32, 12.0), ((x1 - 6) as f32, 12.0), (x1 as f32, 140.0)];
        cv.poly_with(&poly, |x, _| {
            let u = (x - x0) as f32 / (x1 - x0) as f32;
            st[if u < 0.3 {
                3
            } else if u < 0.7 {
                2
            } else {
                1
            }]
        });
        cv.rect(x0, 10, x1 - x0, 5, st[3]);
        cv.rect(x0 + 4, 138, x1 - x0 - 8, 4, st[0]);
        // carved reliefs: rows of tiny figures and a sun disc
        for r in 0..4 {
            for i in 0..8 {
                cv.rect(x0 + 10 + i * 6, 40 + r * 18, 2, 8, st[0]);
            }
        }
        cv.ell(((x0 + x1) / 2) as f32, 28.0, 6.0, 5.0, [226, 176, 60]);
        // flag poles
        cv.rect((x0 + x1) / 2, 0, 2, 12, [120, 84, 52]);
        cv.rect((x0 + x1) / 2 + 2, 1, 8, 5, [190, 52, 44]);
    }
    // lintel over the doorway, gap beneath left open
    cv.rect(60, 12, 64, 18, st[2]);
    cv.rect(60, 12, 64, 3, st[3]);
    cv.rect(60, 28, 64, 3, st[0]);
    cv.rect(72, 17, 40, 6, [60, 104, 176]);
    cv.ell(92.0, 20.0, 9.0, 5.0, [226, 176, 60]);
    finish(cv, 92, 140)
}

pub(super) fn papyrus_column(v: u32) -> Sprite {
    let mut cv = Cv::new(36, 112);
    let st = ramp([226, 200, 146]);
    for y in 22..104 {
        for x in 12..24 {
            let u = (x - 12) as f32 / 12.0;
            cv.set(
                x,
                y,
                st[if u < 0.3 {
                    3
                } else if u < 0.65 {
                    2
                } else {
                    1
                }],
            );
        }
    }
    cv.rect(8, 100, 20, 6, st[1]);
    // painted bands
    let bands = [[196, 60, 48], [60, 120, 176], [226, 176, 60]];
    for (i, y) in [30, 56, 84].iter().enumerate() {
        cv.rect(12, *y, 12, 4, bands[(i + v as usize) % 3]);
    }
    // a papyrus-bud capital
    cv.blob(18.0, 14.0, 12.0, 14.0, &ramp([96, 150, 90]), 7 + v, 0.05);
    for x in [10, 14, 18, 22, 26] {
        cv.rect(x, 8, 1, 16, [60, 110, 70]);
    }
    cv.rect(10, 24, 16, 3, [226, 176, 60]);
    finish(cv, 18, 106)
}

/// A rock-cut tomb: a smooth cliff face with two pillars framing a dark doorway.
pub(super) fn cliff_tomb(v: u32) -> Sprite {
    let mut cv = Cv::new(176, 120);
    let st = ramp([204, 160, 104]);
    let poly: Vec<(f32, f32)> =
        vec![(2.0, 112.0), (6.0, 30.0), (30.0, 10.0), (146.0, 10.0), (170.0, 30.0), (174.0, 112.0)];
    cv.poly_with(&poly, |x, y| {
        let u = x as f32 / 176.0;
        let c = st[if u < 0.35 {
            3
        } else if u < 0.7 {
            2
        } else {
            1
        }];
        if (y + (x / 9) * 3) % 17 == 0 { shade(c, 0.9) } else { c }
    });
    for i in 0..120 {
        let (x, y) = (8 + (rnd(i, 1, 50 + v) * 160.0) as i32, 14 + (rnd(i, 2, 50) * 96.0) as i32);
        if cv.opaque(x, y) {
            cv.set(x, y, st[if i % 2 == 0 { 0 } else { 3 }]);
        }
    }
    // doorway with two columns and a carved lintel
    cv.rect(66, 52, 44, 60, [34, 26, 26]);
    cv.rect(56, 40, 64, 8, st[3]);
    cv.rect(56, 46, 64, 2, st[0]);
    cv.ell(88.0, 38.0, 10.0, 4.0, [226, 176, 60]);
    for x in [58, 108] {
        cv.rect(x, 48, 10, 64, st[2]);
        cv.rect(x, 48, 3, 64, st[3]);
        cv.rect(x + 8, 48, 2, 64, st[1]);
    }
    cv.rect(52, 108, 72, 5, st[1]);
    finish(cv, 88, 112)
}

/// A small river sailboat with a tall triangular sail.
pub(super) fn felucca() -> Sprite {
    let mut cv = Cv::new(140, 108);
    let wood = ramp([128, 88, 52]);
    let hull: Vec<(f32, f32)> =
        vec![(8.0, 70.0), (30.0, 84.0), (104.0, 84.0), (132.0, 66.0), (112.0, 74.0), (30.0, 74.0)];
    cv.poly_with(&hull, |_, y| {
        if y < 76 {
            wood[3]
        } else if y < 80 {
            wood[2]
        } else {
            wood[1]
        }
    });
    cv.rect(26, 74, 88, 2, wood[0]);
    cv.rect(66, 8, 3, 70, wood[1]);
    cv.rect(66, 8, 1, 70, wood[3]);
    // lateen sail: a long yard and a billowing triangle
    cv.thick(20.0, 62.0, 118.0, 14.0, 2.0, 2.0, wood[0]);
    cv.poly_with(&[(24.0, 62.0), (116.0, 16.0), (68.0, 70.0)], |x, y| {
        let c: Rgb = if (x + y) % 9 == 0 { [226, 218, 196] } else { [240, 234, 214] };
        if x < 58 { shade(c, 0.94) } else { c }
    });
    finish(cv, 70, 80)
}

// ---------------------------------------------------------------------------------------------------------------
// india and the himalaya
// ---------------------------------------------------------------------------------------------------------------

/// A ziggurat: three tiers of mud brick, a stair up the front and a blue-glazed shrine on top.
pub(super) fn ziggurat() -> Sprite {
    let mut cv = Cv::new(220, 176);
    let mud = ramp([198, 152, 100]);
    let dark = ramp([172, 128, 84]);
    bricks(&mut cv, 10, 110, 200, 50, &mud, 11);
    bricks(&mut cv, 40, 72, 140, 38, &dark, 12);
    bricks(&mut cv, 70, 44, 80, 28, &mud, 13);
    for (x, y, w) in [(10, 110, 200), (40, 72, 140), (70, 44, 80)] {
        cv.rect(x, y, w, 3, mud[3]);
        cv.rect(x, y + 3, w, 2, mud[0]);
    }
    // the stair, narrowing as it climbs
    for (i, (y, hw)) in [(150, 12), (130, 10), (112, 8), (96, 6), (76, 5), (60, 4)].iter().enumerate() {
        let h = if i < 2 { 10 } else { 8 };
        cv.rect(110 - hw, *y, hw * 2, h, mud[3]);
        for k in 0..h / 3 {
            cv.rect(110 - hw, *y + k * 3, hw * 2, 1, mud[1]);
        }
    }
    // the shrine
    let blue = ramp([40, 96, 184]);
    cv.rect(92, 24, 36, 22, blue[2]);
    cv.rect(92, 24, 36, 3, blue[3]);
    cv.rect(92, 43, 36, 3, blue[0]);
    cv.rect(104, 32, 12, 14, [24, 36, 76]);
    cv.rect(88, 20, 44, 5, [226, 180, 64]);
    cv.rect(100, 14, 20, 6, [226, 180, 64]);
    finish(cv, 110, 160)
}

/// A gate of glazed blue brick with towers, rows of golden beasts and a wall running to each side.
pub(super) fn glazed_gate() -> Sprite {
    let mut cv = Cv::new(204, 134);
    let blue = ramp([34, 84, 170]);
    let mud = ramp([196, 150, 100]);
    bricks(&mut cv, 0, 70, 204, 56, &mud, 21);
    for (x0, x1) in [(14, 74), (130, 190)] {
        bricks(&mut cv, x0, 22, x1 - x0, 104, &blue, 22 + x0 as u32);
        cv.rect(x0, 22, x1 - x0, 3, blue[3]);
        for i in 0..4 {
            cv.rect(x0 + i * 16, 14, 10, 9, blue[2]);
            cv.rect(x0 + i * 16, 14, 10, 2, blue[3]);
        }
        // rows of golden beasts in relief
        for r in 0..4 {
            for i in 0..3 {
                let (x, y) = (x0 + 8 + i * 17, 38 + r * 22);
                cv.rect(x, y, 10, 5, [238, 198, 92]);
                cv.rect(x + 7, y - 3, 3, 4, [238, 198, 92]);
                cv.rect(x + 1, y + 5, 2, 3, [238, 198, 92]);
                cv.rect(x + 7, y + 5, 2, 3, [238, 198, 92]);
            }
        }
        cv.rect(x0, 118, x1 - x0, 8, blue[0]);
    }
    // the arch between the towers
    cv.rect(74, 46, 56, 14, blue[2]);
    cv.rect(74, 46, 56, 2, blue[3]);
    cv.rect(74, 58, 56, 3, blue[0]);
    for i in 0..5 {
        cv.rect(80 + i * 10, 50, 6, 5, [238, 198, 92]);
    }
    finish(cv, 102, 126)
}

/// A ship-burial mound: a grassy barrow with the dragon prow and stern post of a longship rising out of it.
/// A Roman bathhouse: marble walls and arched windows under a terracotta dome, with a chimney for the steam.
pub(super) fn bathhouse() -> Sprite {
    let mut cv = Cv::new(112, 104);
    let mb = ramp([228, 218, 202]);
    let tc = ramp([190, 96, 62]);
    cv.rect(8, 50, 96, 48, mb[2]);
    cv.rect(8, 50, 12, 48, mb[3]);
    cv.rect(92, 50, 12, 48, mb[1]);
    cv.rect(8, 94, 96, 4, mb[0]);
    cv.ell(56.0, 50.0, 40.0, 26.0, tc[2]);
    cv.ell(48.0, 44.0, 26.0, 16.0, tc[3]);
    cv.rect(16, 48, 80, 3, tc[0]);
    // the chimney
    cv.rect(82, 18, 10, 34, mb[1]);
    cv.rect(80, 14, 14, 5, mb[3]);
    for i in 0..4 {
        let x = 20 + i * 20;
        cv.rect(x, 62, 10, 16, [34, 40, 66]);
        cv.ell((x + 5) as f32, 62.0, 5.0, 4.0, [34, 40, 66]);
    }
    cv.rect(48, 76, 16, 22, [28, 24, 30]);
    cv.ell(56.0, 76.0, 8.0, 6.0, [28, 24, 30]);
    // columns either side of the door
    for x in [40, 66] {
        cv.rect(x, 70, 4, 28, mb[3]);
    }
    cv.rect(38, 68, 30, 3, mb[3]);
    finish(cv, 56, 98)
}

/// The marks of chariot wheels worn into the ground: two long curving ruts. A flat decal, so its anchor is at the top.
pub(super) fn chariot_ruts() -> Sprite {
    let mut cv = Cv::new(280, 120);
    let dark = [104, 82, 56];
    let mid = [128, 102, 72];
    for (off, rr) in [(0.0, 0.0), (7.0, 3.0)] {
        let pts: Vec<(f32, f32)> = (0..=60)
            .map(|i| {
                let a = 0.15 + i as f32 / 60.0 * 2.9;
                (140.0 + a.cos() * (118.0 - off), 60.0 + a.sin() * (46.0 - rr))
            })
            .collect();
        for w in pts.windows(2) {
            cv.thick(w[0].0, w[0].1, w[1].0, w[1].1, 1.5, 1.5, dark);
        }
        for w in pts.windows(2) {
            cv.thick(w[0].0, w[0].1 - 2.0, w[1].0, w[1].1 - 2.0, 0.6, 0.6, mid);
        }
    }
    finish(cv, 140, 2)
}

/// A Greek trireme: a long dark hull with a bronze ram, three banks of oars, an eye on the bow and a striped sail.
pub(super) fn trireme() -> Sprite {
    let mut cv = Cv::new(176, 100);
    let wood = ramp([112, 76, 48]);
    cv.poly_with(&[(8.0, 70.0), (22.0, 84.0), (140.0, 84.0), (166.0, 62.0), (146.0, 72.0), (24.0, 72.0)], |_, y| {
        if y < 74 {
            wood[3]
        } else if y < 80 {
            wood[2]
        } else {
            wood[1]
        }
    });
    cv.rect(22, 72, 124, 2, wood[0]);
    // bronze ram at the bow and a curled stern
    cv.poly(&[(2.0, 80.0), (14.0, 76.0), (14.0, 84.0)], [190, 140, 70]);
    cv.thick(164.0, 62.0, 170.0, 46.0, 3.0, 2.0, wood[2]);
    cv.ell(24.0, 74.0, 3.0, 2.0, [240, 240, 232]);
    cv.set(24, 74, [30, 30, 40]);
    // three banks of oars
    for i in 0..9 {
        let x = 34 + i * 12;
        for (k, y) in [(0, 78), (1, 72)] {
            let _ = k;
            cv.thick(x as f32, y as f32, (x - 6) as f32, (y + 14) as f32, 1.0, 1.0, wood[1]);
        }
    }
    // mast and a square sail in red and cream
    cv.rect(86, 14, 3, 60, wood[1]);
    cv.rect(60, 18, 56, 2, wood[0]);
    cv.poly_with(&[(62.0, 20.0), (114.0, 20.0), (110.0, 60.0), (66.0, 60.0)], |x, _| {
        if (x / 7) % 2 == 0 { [196, 60, 48] } else { [240, 232, 208] }
    });
    finish(cv, 88, 82)
}

/// A pottery stall: a striped awning over a table crowded with amphorae, bowls and jugs.
pub(super) fn market_stall() -> Sprite {
    let mut cv = Cv::new(72, 70);
    let wood = ramp([128, 92, 58]);
    cv.rect(6, 26, 3, 40, wood[1]);
    cv.rect(63, 26, 3, 40, wood[1]);
    cv.poly_with(&[(2.0, 28.0), (70.0, 28.0), (64.0, 8.0), (8.0, 8.0)], |x, _| {
        if (x / 6) % 2 == 0 { [206, 72, 52] } else { [244, 236, 214] }
    });
    cv.rect(2, 28, 68, 3, [150, 50, 40]);
    cv.rect(8, 46, 56, 4, wood[2]);
    cv.rect(10, 50, 52, 14, wood[1]);
    let clay = ramp([196, 112, 70]);
    for (x, h) in [(14, 16), (26, 12), (44, 18), (56, 12)] {
        cv.ell(x as f32 + 4.0, 46.0 - h as f32 / 2.0, 5.0, h as f32 / 2.0, clay[2]);
        cv.rect(x + 2, 46 - h - 2, 4, 3, clay[3]);
        cv.rect(x + 1, 46 - h / 2, 6, 2, [60, 36, 30]);
    }
    cv.ell(36.0, 44.0, 6.0, 3.0, [226, 200, 160]);
    finish(cv, 36, 66)
}

/// A papyrus fishing boat: a crescent of bound reeds with upswept ends, a fisherman standing in it with a net.
pub(super) fn reed_boat() -> Sprite {
    let mut cv = Cv::new(88, 56);
    let reed = ramp([206, 178, 96]);
    cv.poly_with(&[(4.0, 28.0), (20.0, 42.0), (68.0, 42.0), (84.0, 26.0), (70.0, 36.0), (20.0, 36.0)], |x, y| {
        if y < 37 {
            reed[3]
        } else if (x / 5) % 2 == 0 {
            reed[2]
        } else {
            reed[1]
        }
    });
    for i in 0..5 {
        cv.rect(20 + i * 11, 36, 1, 6, reed[0]);
    }
    cv.rect(2, 22, 3, 8, reed[2]);
    cv.rect(83, 20, 3, 8, reed[2]);
    // the fisherman and his net
    cv.rect(40, 14, 5, 12, [150, 108, 70]);
    cv.rect(38, 24, 9, 12, [236, 228, 204]);
    cv.ell(42.0, 11.0, 4.0, 4.0, [150, 108, 70]);
    cv.thick(46.0, 22.0, 62.0, 30.0, 1.0, 1.0, [120, 84, 52]);
    for i in 0..4 {
        cv.rect(56 + i * 3, 30 + i, 2, 2, [200, 190, 160]);
    }
    finish(cv, 44, 38)
}

/// A winged, human-headed bull of stone, a guardian of palace gates.
pub(super) fn winged_bull() -> Sprite {
    let mut cv = Cv::new(84, 84);
    let st = ramp([218, 192, 150]);
    cv.ell(40.0, 52.0, 24.0, 14.0, st[2]);
    cv.ell(36.0, 47.0, 20.0, 8.0, st[3]);
    for x in [20, 30, 46, 56] {
        cv.rect(x, 58, 5, 16, st[1]);
        cv.rect(x, 72, 6, 3, st[0]);
    }
    // the wing, with feather rows
    let wing: Vec<(f32, f32)> = vec![(22.0, 46.0), (12.0, 18.0), (28.0, 8.0), (48.0, 14.0), (56.0, 40.0)];
    cv.poly_with(&wing, |_, y| if y % 6 < 2 { st[1] } else { st[3] });
    // head, crown and beard
    cv.ell(66.0, 38.0, 9.0, 10.0, st[2]);
    cv.rect(58, 22, 16, 6, [226, 180, 64]);
    cv.rect(60, 16, 12, 6, [226, 180, 64]);
    cv.rect(66, 44, 5, 12, [70, 52, 40]);
    cv.rect(66, 36, 2, 2, [30, 24, 20]);
    cv.rect(10, 48, 4, 10, st[1]);
    finish(cv, 42, 76)
}

/// A shaduf: a counterweighted lever that lifts river water in a bucket.
pub(super) fn shaduf() -> Sprite {
    let mut cv = Cv::new(64, 70);
    let wood = ramp([128, 92, 58]);
    let mud = ramp([150, 118, 84]);
    cv.rect(20, 52, 24, 14, mud[2]);
    cv.rect(20, 52, 24, 2, mud[3]);
    cv.rect(20, 64, 24, 2, mud[0]);
    cv.rect(28, 20, 4, 36, wood[2]);
    cv.rect(34, 20, 4, 36, wood[1]);
    cv.thick(8.0, 30.0, 56.0, 14.0, 2.0, 2.0, wood[3]);
    cv.ell(56.0, 18.0, 6.0, 6.0, [140, 134, 126]);
    cv.rect(7, 32, 1, 18, [74, 56, 42]);
    cv.rect(2, 50, 10, 9, wood[1]);
    cv.rect(2, 50, 10, 2, wood[3]);
    cv.rect(3, 54, 8, 4, [60, 110, 150]);
    finish(cv, 32, 66)
}

pub(super) fn bricks(cv: &mut Cv, x: i32, y: i32, w: i32, h: i32, pal: &[Rgb; 4], seed: u32) {
    for yy in y..y + h {
        for xx in x..x + w {
            let row = (yy - y) / 5;
            let off = if row % 2 == 0 { 0 } else { 5 };
            let c = if (yy - y) % 5 == 4 {
                pal[0]
            } else if (xx - x + off) % 10 == 9 {
                pal[1]
            } else if rnd(xx, yy, seed) < 0.12 {
                pal[3]
            } else {
                pal[2]
            };
            cv.set(xx, yy, c);
        }
    }
}
