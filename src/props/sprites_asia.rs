use super::*;

pub(super) fn torii() -> Sprite {
    let mut cv = Cv::new(100, 96);
    let red = ramp([196, 48, 38]);
    // pillars
    for x in [20, 70] {
        for y in 22..88 {
            for xx in x..x + 9 {
                let u = xx - x;
                cv.set(
                    xx,
                    y,
                    red[if u < 2 {
                        3
                    } else if u < 6 {
                        2
                    } else {
                        1
                    }],
                );
            }
        }
        cv.rect(x - 1, 84, 11, 6, [34, 30, 34]);
    }
    // lower beam (nuki) and the curved top beam (kasagi)
    cv.rect(14, 38, 72, 6, red[2]);
    cv.rect(14, 38, 72, 1, red[3]);
    cv.rect(14, 43, 72, 1, red[1]);
    cv.rect(30, 26, 40, 10, red[1]);
    for x in 4..96 {
        let k = (x as f32 - 50.0) / 46.0;
        let lift = (k * k * 7.0) as i32;
        cv.rect(x, 18 - lift, 1, 8, red[2]);
        cv.set(x, 18 - lift, red[3]);
        cv.set(x, 25 - lift, red[1]);
        cv.set(x, 17 - lift, [28, 26, 30]);
    }
    cv.rect(4, 16, 92, 0, red[0]);
    finish(cv, 50, 90)
}

pub(super) fn pagoda() -> Sprite {
    let mut cv = Cv::new(96, 150);
    let wall = ramp([196, 60, 44]);
    let roof = ramp([88, 92, 104]);
    let wood = ramp([92, 62, 44]);
    let base = 142;
    // stone base
    cv.rect(10, base - 10, 76, 10, [150, 148, 144]);
    cv.rect(10, base - 10, 76, 2, [190, 188, 182]);
    let mut y = base - 10;
    for (i, w) in [64, 52, 40].iter().enumerate() {
        let x0 = 48 - w / 2;
        cv.rect(x0, y - 26, *w, 26, wall[2]);
        cv.rect(x0, y - 26, *w, 2, wall[3]);
        cv.rect(x0 + w - 4, y - 26, 4, 26, wall[1]);
        for k in 1..4 {
            cv.rect(x0 + k * w / 4 - 1, y - 24, 3, 22, wood[1]);
        }
        cv.rect(x0 + w / 2 - 5, y - 18, 10, 14, [40, 28, 26]);
        // sweeping roof with upturned corners
        let rw = w + 20;
        let rx = 48 - rw / 2;
        for x in 0..rw {
            let k = (x as f32 - rw as f32 / 2.0) / (rw as f32 / 2.0);
            let lift = (k * k * 6.0) as i32;
            for yy in 0..9 {
                let t = if yy < 2 {
                    3
                } else if yy < 6 {
                    2
                } else {
                    1
                };
                cv.set(rx + x, y - 34 - lift + yy, roof[t]);
            }
            cv.set(rx + x, y - 25 - lift, roof[0]);
        }
        y -= 34;
        let _ = i;
    }
    // finial
    cv.rect(47, y - 22, 2, 24, wood[1]);
    for i in 0..4 {
        cv.rect(44, y - 20 + i * 4, 8, 1, [210, 178, 80]);
    }
    cv.ell(48.0, (y - 24) as f32, 2.0, 2.0, [230, 196, 90]);
    finish(cv, 48, base)
}

pub(super) fn lantern() -> Sprite {
    let mut cv = Cv::new(30, 50);
    let st = ramp([158, 156, 150]);
    cv.rect(11, 38, 8, 8, st[1]);
    cv.rect(13, 22, 4, 16, st[2]);
    cv.bevel(7, 12, 16, 10, &st);
    cv.rect(10, 15, 10, 5, [255, 220, 130]);
    cv.rect(10, 15, 10, 1, [255, 244, 190]);
    cv.poly(&[(3.0, 12.0), (15.0, 3.0), (27.0, 12.0)], st[2]);
    cv.poly(&[(5.0, 12.0), (15.0, 5.0), (15.0, 12.0)], st[3]);
    cv.rect(13, 1, 4, 3, st[3]);
    cv.rect(8, 44, 14, 3, st[1]);
    finish(cv, 15, 46)
}

// ---------------------------------------------------------------------------------------------------------------
// himalayas
// ---------------------------------------------------------------------------------------------------------------

pub(super) fn stupa() -> Sprite {
    let mut cv = Cv::new(84, 112);
    let white = ramp([240, 238, 232]);
    let gold = ramp([226, 184, 70]);
    let base = 104;
    // stepped plinth
    for (i, w) in [64, 54, 44].iter().enumerate() {
        let y = base - 8 - i as i32 * 7;
        cv.bevel(42 - w / 2, y, *w, 8, &white);
    }
    // dome
    cv.blob(42.0, 64.0, 24.0, 22.0, &white, 8, 0.0);
    for y in 0..60 {
        for x in 0..84 {
            if cv.opaque(x, y) && y > 66 && y < 70 {
                cv.set(x, y, white[1]);
            }
        }
    }
    cv.rect(38, 38, 8, 7, gold[2]);
    // harmika with painted eyes, then the thirteen rings of the spire
    cv.bevel(32, 28, 20, 12, &gold);
    cv.rect(35, 32, 3, 2, [30, 40, 120]);
    cv.rect(46, 32, 3, 2, [30, 40, 120]);
    cv.poly(&[(36.0, 28.0), (42.0, 6.0), (48.0, 28.0)], gold[2]);
    cv.poly(&[(38.0, 28.0), (42.0, 10.0), (42.0, 28.0)], gold[3]);
    for i in 0..5 {
        cv.rect(37 + i / 2, 12 + i * 3, 10 - i, 1, gold[0]);
    }
    cv.ell(42.0, 5.0, 2.5, 2.5, [250, 232, 120]);
    // a red door on the plinth
    cv.rect(38, base - 6, 8, 6, [150, 40, 36]);
    finish(cv, 42, base)
}

pub(super) fn flags() -> Sprite {
    let mut cv = Cv::new(140, 74);
    let pole = ramp([124, 88, 56]);
    for x in [10, 126] {
        cv.rect(x, 8, 3, 62, pole[2]);
        cv.rect(x, 8, 1, 62, pole[3]);
    }
    // the sagging string; the cloth is drawn by `ambient::flutter` so that it can move
    for i in 0..110 {
        let k = i as f32 / 109.0;
        let x = 12.0 + k * 116.0;
        let y = 12.0 + 10.0 * (1.0 - (k * 2.0 - 1.0).powi(2));
        cv.set(x as i32, y as i32 - 1, [70, 56, 48]);
    }
    finish(cv, 70, 70)
}

pub(super) fn mani() -> Sprite {
    let mut cv = Cv::new(108, 36);
    let pal = ramp([156, 152, 144]);
    blocks(&mut cv, 4, 6, 100, 22, 7, 14, &pal, 12);
    cv.rect(4, 4, 100, 3, pal[3]);
    for i in 0..9 {
        let x = 8 + i * 11;
        cv.rect(x, 12, 6, 4, [220, 214, 200]);
        cv.set(x + 2, 13, [170, 50, 44]);
        cv.set(x + 3, 14, [50, 80, 160]);
    }
    finish(cv, 54, 30)
}

// ---------------------------------------------------------------------------------------------------------------
// maya
// ---------------------------------------------------------------------------------------------------------------

/// A hill monastery: stacked whitewashed terraces with a deep red band and golden roofs.
pub(super) fn monastery() -> Sprite {
    let mut cv = Cv::new(280, 204);
    let wall = ramp([240, 236, 226]);
    let red = ramp([150, 40, 36]);
    let gold = ramp([226, 176, 60]);
    // three terraces, each narrower and higher
    let tiers = [(10, 130, 260, 64), (50, 76, 180, 56), (92, 26, 100, 54)];
    for (x, y, w, h) in tiers {
        cv.rect(x, y, w, h, wall[2]);
        cv.rect(x, y, w, 3, wall[3]);
        cv.rect(x + w - 8, y, 8, h, wall[1]);
        cv.rect(x, y + h - 4, w, 4, wall[1]);
        cv.rect(x, y + 6, w, 8, red[2]);
        cv.rect(x, y + 6, w, 2, red[3]);
        // trapezoid windows
        for i in 0..(w / 22) {
            let wx = x + 10 + i * 22;
            cv.rect(wx, y + 22, 10, 14, [48, 38, 40]);
            cv.rect(wx - 1, y + 20, 12, 2, red[1]);
        }
        // prayer-flag line under the eaves
        cv.rect(x - 2, y - 3, w + 4, 3, red[1]);
    }
    // golden roof on the top terrace, with finials
    cv.poly(&[(90.0, 28.0), (110.0, 8.0), (166.0, 8.0), (186.0, 28.0)], gold[2]);
    cv.rect(110, 8, 56, 3, gold[3]);
    cv.rect(136, 0, 4, 10, gold[3]);
    for x in [92, 176] {
        cv.rect(x, 22, 6, 8, gold[3]);
    }
    // doorway, with steps
    cv.rect(124, 154, 32, 40, [60, 36, 30]);
    cv.rect(120, 150, 40, 5, red[2]);
    for i in 0..4 {
        cv.rect(112 - i * 2, 194 + i, 56 + i * 4, 1, wall[1]);
    }
    // rows of prayer flags across the terraces
    let cols = [[196, 40, 40], [240, 240, 240], [60, 120, 200], [60, 160, 80], [240, 200, 60]];
    for i in 0..30 {
        cv.rect(20 + i * 8, 126 + ((i % 6) - 3).abs(), 4, 4, cols[(i % 5) as usize]);
    }
    finish(cv, 140, 198)
}

pub(super) fn pearl_tomb() -> Sprite {
    let mut cv = Cv::new(268, 208);
    let m = ramp([246, 244, 238]);
    // platform
    cv.rect(10, 172, 248, 22, m[2]);
    cv.rect(10, 172, 248, 3, m[3]);
    cv.rect(10, 190, 248, 4, m[1]);
    // four slender minarets
    for x in [16, 232] {
        for y in 60..172 {
            for xx in x..x + 18 {
                let u = (xx - x) as f32 / 18.0;
                cv.set(
                    xx,
                    y,
                    m[if u < 0.3 {
                        3
                    } else if u < 0.7 {
                        2
                    } else {
                        1
                    }],
                );
            }
        }
        for y in [90, 124] {
            cv.rect(x - 3, y, 24, 3, m[3]);
        }
        cv.rect(x - 2, 54, 22, 6, m[3]);
        cv.ell((x + 9) as f32, 52.0, 9.0, 8.0, m[2]);
        cv.rect(x + 8, 40, 2, 10, [226, 176, 60]);
    }
    // main block with a tall central arch and side arches
    cv.rect(58, 96, 152, 76, m[2]);
    cv.rect(58, 96, 152, 3, m[3]);
    cv.rect(198, 96, 12, 76, m[1]);
    cv.rect(112, 106, 44, 66, [96, 108, 140]);
    cv.ell(134.0, 106.0, 22.0, 16.0, [96, 108, 140]);
    cv.rect(110, 104, 3, 68, m[3]);
    cv.rect(155, 104, 3, 68, m[1]);
    for x in [72, 178] {
        cv.rect(x, 118, 20, 44, [112, 122, 152]);
        cv.ell((x + 10) as f32, 118.0, 10.0, 8.0, [112, 122, 152]);
    }
    // the great onion dome on its drum, flanked by four small domes
    cv.rect(92, 78, 84, 22, m[2]);
    cv.blob(134.0, 54.0, 36.0, 34.0, &m, 11, 0.01);
    cv.poly(&[(122.0, 24.0), (134.0, 0.0), (146.0, 24.0)], m[3]);
    cv.rect(133, 0, 2, 8, [226, 176, 60]);
    for x in [70, 198] {
        cv.blob(x as f32, 90.0, 14.0, 12.0, &m, 12, 0.01);
        cv.rect(x - 1, 74, 2, 8, [226, 176, 60]);
    }
    finish(cv, 134, 194)
}

/// A temple with a curved, ribbed spire rising like a beehive.
pub(super) fn shikhara() -> Sprite {
    let mut cv = Cv::new(96, 164);
    let st = ramp([226, 184, 126]);
    cv.rect(14, 108, 68, 46, st[2]);
    cv.rect(14, 108, 68, 3, st[3]);
    cv.rect(74, 108, 8, 46, st[1]);
    cv.rect(38, 124, 20, 30, [52, 36, 32]);
    cv.rect(10, 152, 76, 4, st[1]);
    // the spire: a curved taper cut with horizontal courses
    for y in 14..110 {
        let t = (y - 14) as f32 / 96.0;
        let half = 8.0 + (t.powf(0.7)) * 28.0;
        for x in (48.0 - half) as i32..(48.0 + half) as i32 {
            let u = (x as f32 - (48.0 - half)) / (half * 2.0);
            let mut c = st[if u < 0.3 {
                3
            } else if u < 0.7 {
                2
            } else {
                1
            }];
            if y % 6 == 0 {
                c = shade(c, 0.82);
            }
            if (x - 48).abs() < 1 {
                c = shade(c, 0.88);
            }
            cv.set(x, y, c);
        }
    }
    cv.rect(34, 8, 28, 7, st[3]);
    cv.ell(48.0, 8.0, 8.0, 5.0, st[2]);
    cv.rect(47, 0, 2, 8, [226, 176, 60]);
    cv.rect(49, 1, 10, 5, [226, 110, 40]);
    finish(cv, 48, 154)
}

/// A gilded roof with upturned corners, centred on `cx`.
pub(super) fn gold_roof(cv: &mut Cv, cx: f32, y: f32, w: f32, gold: &[Rgb; 4]) {
    cv.poly(&[(cx - w, y), (cx + w, y), (cx + w - 7.0, y + 13.0), (cx - w + 7.0, y + 13.0)], gold[2]);
    cv.poly(&[(cx - w, y), (cx - w - 9.0, y - 8.0), (cx - w + 9.0, y)], gold[3]);
    cv.poly(&[(cx + w, y), (cx + w + 9.0, y - 8.0), (cx + w - 9.0, y)], gold[3]);
    cv.rect((cx - w + 8.0) as i32, y as i32, (w * 2.0 - 16.0) as i32, 2, gold[3]);
    cv.rect((cx - w + 7.0) as i32, y as i32 + 11, (w * 2.0 - 14.0) as i32, 2, gold[0]);
    for i in 0..(w as i32 / 5) {
        cv.rect((cx - w) as i32 + 10 + i * 10, y as i32 + 4, 1, 7, gold[1]);
    }
}

/// A fortress-monastery stacked up a cliff: battered white walls, a red band under every roofline,
/// trapezoid windows, hanging banners and a gilded temple on top.
pub(super) fn dzong() -> Sprite {
    let mut cv = Cv::new(320, 236);
    let wall = ramp([238, 234, 224]);
    let red = ramp([132, 36, 36]);
    let gold = ramp([228, 178, 62]);
    let rock = ramp([128, 112, 98]);
    cv.blob(160.0, 226.0, 156.0, 12.0, &rock, 5, 0.05);
    let cx = 160.0;
    let tiers = [(150.0, 80.0, 262.0, 296.0), (98.0, 54.0, 190.0, 214.0), (54.0, 46.0, 120.0, 138.0)];
    for (i, &(y, h, wt, wb)) in tiers.iter().enumerate() {
        let (l0, r0, l1, r1) = (cx - wt / 2.0, cx + wt / 2.0, cx - wb / 2.0, cx + wb / 2.0);
        cv.poly(&[(l0, y), (r0, y), (r1, y + h), (l1, y + h)], wall[2]);
        cv.poly(&[(r0 - 16.0, y), (r0, y), (r1, y + h), (r1 - 16.0, y + h)], wall[1]);
        cv.poly(&[(l0, y), (l0 + 8.0, y), (l1 + 8.0, y + h), (l1, y + h)], wall[3]);
        cv.poly(&[(l0 - 1.0, y), (r0 + 1.0, y), (r0 + 2.0, y + 11.0), (l0 - 2.0, y + 11.0)], red[2]);
        cv.rect(l0 as i32 - 1, y as i32, wt as i32 + 2, 2, red[3]);
        cv.rect(l0 as i32 - 2, y as i32 + 11, wt as i32 + 4, 2, gold[2]);
        let rows: &[f32] = if i == 0 { &[24.0, 54.0] } else { &[24.0] };
        let n = (wt / 30.0) as i32;
        for &ry in rows {
            for k in 0..n {
                let wx = l0 + 18.0 + k as f32 * (wt - 36.0) / (n - 1).max(1) as f32;
                let wy = y + ry;
                cv.poly(&[(wx - 5.0, wy), (wx + 5.0, wy), (wx + 6.0, wy + 14.0), (wx - 6.0, wy + 14.0)], [44, 34, 38]);
                cv.rect(wx as i32 - 6, wy as i32 - 3, 12, 3, red[1]);
                cv.rect(wx as i32 - 6, wy as i32 + 14, 12, 1, wall[0]);
            }
        }
        for j in 0..90 {
            let (px, py) = (
                l0 as i32 + (rnd(j, i as i32, 31) * wt) as i32,
                y as i32 + 14 + (rnd(j, 7, 31 + i as u32) * (h - 16.0)) as i32,
            );
            if cv.opaque(px, py) {
                cv.set(px, py, wall[if j % 2 == 0 { 1 } else { 3 }]);
            }
        }
    }
    // great doorway on the lowest terrace
    cv.poly(&[(146.0, 188.0), (174.0, 188.0), (176.0, 230.0), (144.0, 230.0)], [40, 28, 30]);
    cv.rect(142, 184, 36, 4, red[2]);
    cv.rect(140, 180, 40, 4, gold[2]);
    // hanging banners on the middle terrace
    for x in [124, 148, 172, 196] {
        cv.rect(x - 4, 114, 8, 26, [240, 240, 244]);
        cv.rect(x - 4, 122, 8, 3, [40, 70, 160]);
        cv.rect(x - 4, 130, 8, 3, [40, 70, 160]);
        cv.rect(x - 4, 114, 8, 2, [60, 60, 72]);
    }
    // the temple at the top, under two gilded roofs
    cv.rect(122, 30, 76, 24, red[2]);
    cv.rect(122, 30, 76, 2, red[3]);
    for x in [132, 150, 168, 182] {
        cv.rect(x, 38, 8, 14, [236, 190, 70]);
    }
    gold_roof(&mut cv, cx, 22.0, 52.0, &gold);
    gold_roof(&mut cv, cx, 8.0, 34.0, &gold);
    cv.ell(cx, 4.0, 3.0, 3.0, gold[3]);
    cv.rect(cx as i32, 0, 1, 4, gold[1]);
    finish(cv, 160, 232)
}

/// A row of brass prayer wheels under a small red roof, each with a painted band.
pub(super) fn prayer_wheels() -> Sprite {
    let mut cv = Cv::new(150, 64);
    let red = ramp([140, 40, 36]);
    let gold = ramp([226, 176, 60]);
    let stone = ramp([156, 152, 144]);
    cv.rect(4, 52, 142, 8, stone[2]);
    cv.rect(4, 52, 142, 2, stone[3]);
    cv.rect(8, 18, 134, 34, red[1]);
    for k in 0..7 {
        let x = 14 + k * 19;
        cv.rect(x, 22, 13, 28, gold[2]);
        cv.rect(x, 22, 4, 28, gold[3]);
        cv.rect(x + 9, 22, 4, 28, gold[1]);
        cv.rect(x, 22, 13, 3, [48, 76, 170]);
        cv.rect(x, 33, 13, 4, [150, 36, 34]);
        cv.rect(x, 47, 13, 3, [48, 76, 170]);
        cv.rect(x + 5, 15, 3, 7, [60, 46, 40]);
    }
    cv.poly(&[(0.0, 18.0), (150.0, 18.0), (142.0, 6.0), (8.0, 6.0)], red[2]);
    cv.rect(0, 16, 150, 3, gold[2]);
    cv.rect(8, 6, 134, 2, red[3]);
    finish(cv, 75, 60)
}

/// A shaggy yak: dark coat hanging almost to the ground, pale horns and a white blaze.
pub(super) fn yak() -> Sprite {
    let mut cv = Cv::new(96, 64);
    let fur = ramp([66, 50, 42]);
    cv.blob(52.0, 30.0, 28.0, 18.0, &fur, 41, 0.12);
    cv.blob(22.0, 28.0, 13.0, 12.0, &fur, 42, 0.08);
    // the long skirt of hair
    cv.poly(
        &[
            (24.0, 36.0),
            (80.0, 36.0),
            (78.0, 54.0),
            (70.0, 50.0),
            (62.0, 55.0),
            (52.0, 50.0),
            (42.0, 55.0),
            (32.0, 50.0),
            (26.0, 54.0),
        ],
        fur[1],
    );
    cv.rect(30, 52, 6, 6, fur[0]);
    cv.rect(66, 52, 6, 6, fur[0]);
    cv.rect(18, 50, 6, 6, fur[0]);
    cv.rect(44, 52, 6, 6, fur[0]);
    // horns, ear, blaze and eye
    cv.thick(12.0, 20.0, 6.0, 10.0, 3.0, 1.0, [236, 228, 204]);
    cv.thick(28.0, 20.0, 34.0, 10.0, 3.0, 1.0, [236, 228, 204]);
    cv.rect(18, 22, 3, 6, [226, 220, 208]);
    cv.set(17, 24, [20, 16, 16]);
    cv.rect(10, 36, 8, 5, [40, 30, 28]);
    cv.thick(80.0, 30.0, 88.0, 46.0, 3.0, 2.0, fur[0]);
    finish(cv, 48, 56)
}

/// A southern temple gateway: a tall tapering tower of painted tiers over a dark doorway.
pub(super) fn gopuram() -> Sprite {
    let mut cv = Cv::new(150, 176);
    let cream = ramp([240, 226, 196]);
    let cols: [Rgb; 4] = [[200, 84, 60], [232, 170, 64], [186, 64, 92], [64, 150, 176]];
    cv.rect(10, 138, 130, 34, cream[2]);
    cv.rect(10, 138, 130, 3, cream[3]);
    cv.rect(132, 138, 8, 34, cream[1]);
    cv.rect(10, 168, 130, 4, cream[1]);
    for i in 0..7 {
        let w = 126 - i * 14;
        let (x, y) = (75 - w / 2, 124 - i * 16);
        let c = cols[i as usize % 4];
        cv.rect(x, y, w, 15, c);
        cv.rect(x, y, w, 2, shade(c, 1.25));
        cv.rect(x, y + 13, w, 2, shade(c, 0.7));
        cv.rect(x + w - 5, y, 5, 15, shade(c, 0.8));
        for k in 0..(w / 10) {
            cv.rect(x + 5 + k * 10, y + 4, 4, 7, cream[2 + (k as usize % 2)]);
        }
        cv.rect(x - 2, y + 15, w + 4, 2, cream[2]);
    }
    cv.ell(75.0, 22.0, 24.0, 10.0, cols[1]);
    cv.rect(51, 22, 48, 4, cols[0]);
    for k in 0..5 {
        let x = 55 + k * 10;
        cv.rect(x, 10, 2, 10, [240, 200, 80]);
        cv.ell(x as f32 + 1.0, 9.0, 2.5, 3.0, [250, 220, 100]);
    }
    cv.poly(&[(64.0, 172.0), (66.0, 148.0), (84.0, 148.0), (86.0, 172.0)], [40, 28, 30]);
    cv.rect(62, 144, 26, 4, cols[0]);
    finish(cv, 75, 172)
}

/// Terraced tea gardens: three tiers of stone-walled beds planted in rows of clipped bushes, with a picker's hut on top.
pub(super) fn tea_terrace() -> Sprite {
    let mut cv = Cv::new(180, 112);
    let stone = ramp([150, 144, 128]);
    let soil = [112, 84, 56];
    let leaf = ramp([66, 148, 70]);
    for (w, yb) in [(168, 106), (132, 82), (96, 58)] {
        let x = 90 - w / 2;
        cv.rect(x, yb - 12, w, 12, stone[2]);
        cv.rect(x, yb - 12, w, 2, stone[3]);
        cv.rect(x, yb - 2, w, 2, stone[0]);
        for j in 0..w / 12 {
            cv.rect(x + j * 12 + (yb / 3 % 5), yb - 10, 1, 8, stone[1]);
        }
        cv.rect(x, yb - 28, w, 16, soil);
        for row in 0..2 {
            for j in 0..w / 9 {
                let (bx, by) = (x + 5 + j * 9 + row * 4, yb - 24 + row * 7);
                cv.ell(bx as f32, by as f32, 4.5, 3.2, leaf[2]);
                cv.ell(bx as f32 - 1.0, by as f32 - 1.5, 3.0, 1.8, leaf[3]);
            }
        }
    }
    // the picker's hut
    cv.rect(72, 22, 36, 18, [214, 196, 160]);
    cv.rect(72, 22, 5, 18, [232, 216, 184]);
    cv.rect(84, 28, 10, 12, [60, 44, 36]);
    cv.poly(&[(66.0, 24.0), (114.0, 24.0), (104.0, 8.0), (76.0, 8.0)], [162, 66, 48]);
    cv.rect(66, 23, 48, 2, [112, 40, 32]);
    finish(cv, 90, 106)
}

/// A Chinese junk: a dark red hull, a stern castle and three masts hung with ribbed ochre sails.
pub(super) fn junk() -> Sprite {
    let mut cv = Cv::new(184, 116);
    let hull = ramp([128, 52, 36]);
    cv.poly_with(&[(8.0, 80.0), (24.0, 98.0), (152.0, 98.0), (178.0, 70.0), (156.0, 84.0), (26.0, 84.0)], |_, y| {
        if y < 86 {
            hull[3]
        } else if y < 93 {
            hull[2]
        } else {
            hull[1]
        }
    });
    cv.rect(26, 84, 128, 2, hull[0]);
    cv.rect(138, 66, 34, 16, hull[2]);
    cv.rect(138, 66, 34, 3, hull[3]);
    cv.ell(28.0, 86.0, 3.0, 2.0, [240, 236, 220]);
    for (mx, top, h) in [(48, 20, 62), (88, 8, 74), (128, 22, 60)] {
        cv.rect(mx, top, 3, h, [88, 60, 40]);
        let sail: Vec<(f32, f32)> = vec![
            (mx as f32 + 3.0, top as f32 + 2.0),
            (mx as f32 + 34.0, top as f32 + 8.0),
            (mx as f32 + 34.0, top as f32 + h as f32 - 8.0),
            (mx as f32 + 3.0, top as f32 + h as f32 - 12.0),
        ];
        cv.poly_with(&sail, |x, y| {
            if y % 9 == 0 {
                [112, 68, 36]
            } else if (x / 11) % 2 == 0 {
                [214, 156, 76]
            } else {
                [200, 142, 66]
            }
        });
    }
    finish(cv, 92, 94)
}

/// A snow monkey (macaque) sitting in the water with its red face and thick grey coat.
pub(super) fn snow_monkey() -> Sprite {
    let mut cv = Cv::new(40, 44);
    let fur = ramp([168, 162, 156]);
    cv.ell(20.0, 28.0, 10.0, 11.0, fur[2]);
    cv.ell(17.0, 25.0, 6.0, 7.0, fur[3]);
    cv.ell(20.0, 15.0, 8.0, 8.0, fur[2]);
    cv.ell(20.0, 16.0, 5.0, 5.0, [226, 120, 108]);
    cv.rect(17, 14, 2, 2, [24, 20, 20]);
    cv.rect(22, 14, 2, 2, [24, 20, 20]);
    cv.rect(18, 18, 5, 1, [140, 60, 56]);
    cv.rect(10, 26, 4, 10, fur[1]);
    cv.rect(27, 26, 4, 10, fur[1]);
    cv.ell(20.0, 40.0, 11.0, 3.0, [180, 214, 224]);
    finish(cv, 20, 40)
}

pub(super) fn elephant() -> Sprite {
    let mut cv = Cv::new(104, 84);
    let sk = ramp([132, 130, 134]);
    cv.blob(46.0, 40.0, 34.0, 24.0, &sk, 21, 0.03);
    cv.blob(78.0, 32.0, 17.0, 17.0, &sk, 22, 0.03);
    // trunk, tusk and ear
    cv.thick(86.0, 38.0, 92.0, 66.0, 6.0, 3.0, sk[2]);
    cv.thick(84.0, 42.0, 98.0, 48.0, 2.0, 1.0, [244, 240, 226]);
    cv.blob(70.0, 30.0, 11.0, 13.0, &sk, 23, 0.04);
    cv.set(84, 26, [30, 26, 30]);
    // legs
    for x in [24, 36, 56, 68] {
        cv.rect(x - 4, 56, 9, 22, sk[1]);
        cv.rect(x - 4, 56, 3, 22, sk[2]);
        cv.rect(x - 4, 76, 9, 2, [210, 204, 190]);
    }
    cv.thick(14.0, 36.0, 10.0, 62.0, 2.0, 1.0, sk[0]);
    // a richly coloured cloth and a canopy
    cv.rect(26, 22, 40, 26, [186, 44, 60]);
    cv.rect(26, 22, 40, 3, [226, 176, 60]);
    cv.rect(26, 46, 40, 3, [226, 176, 60]);
    for i in 0..6 {
        cv.rect(30 + i * 6, 30, 3, 3, [226, 176, 60]);
    }
    finish(cv, 52, 78)
}

/// Broad stone steps running down into the river.
pub(super) fn ghat_steps() -> Sprite {
    let mut cv = Cv::new(212, 56);
    let st = ramp([218, 186, 132]);
    for i in 0..6 {
        let y = i * 8;
        let inset = i * 3;
        cv.rect(inset, y, 212 - inset * 2, 8, st[if i % 2 == 0 { 2 } else { 1 }]);
        cv.rect(inset, y, 212 - inset * 2, 2, st[3]);
        cv.rect(inset, y + 6, 212 - inset * 2, 2, st[0]);
    }
    for i in 0..80 {
        let (x, y) = (8 + (rnd(i, 1, 70) * 196.0) as i32, (rnd(i, 2, 70) * 48.0) as i32);
        if cv.opaque(x, y) {
            cv.set(x, y, st[if i % 2 == 0 { 0 } else { 3 }]);
        }
    }
    finish(cv, 106, 52)
}

// ---------------------------------------------------------------------------------------------------------------
// china and japan
// ---------------------------------------------------------------------------------------------------------------

/// A stretch of the great wall: brick face, a walkway and a row of battlements.
pub(super) fn wall_section() -> Sprite {
    let mut cv = Cv::new(250, 92);
    let br = ramp([150, 140, 126]);
    bricks(&mut cv, 0, 26, 250, 62, &br, 31);
    cv.rect(0, 26, 250, 3, br[3]);
    cv.rect(0, 85, 250, 3, br[0]);
    // battlements along the front edge
    for i in 0..16 {
        let x = 2 + i * 15;
        bricks(&mut cv, x, 10, 10, 18, &br, 40 + i as u32);
        cv.rect(x, 10, 10, 2, br[3]);
    }
    cv.rect(0, 26, 250, 2, br[3]);
    // the stone walkway behind
    cv.rect(0, 4, 250, 6, br[1]);
    finish(cv, 125, 88)
}

pub(super) fn watchtower() -> Sprite {
    let mut cv = Cv::new(88, 150);
    let br = ramp([150, 140, 126]);
    let roof = ramp([70, 118, 104]);
    bricks(&mut cv, 8, 64, 72, 78, &br, 33);
    cv.rect(8, 64, 72, 3, br[3]);
    cv.rect(66, 64, 14, 78, br[1]);
    // arched windows
    for x in [22, 52] {
        cv.rect(x, 84, 14, 22, [34, 30, 32]);
        cv.ell((x + 7) as f32, 84.0, 7.0, 6.0, [34, 30, 32]);
    }
    cv.rect(34, 116, 20, 26, [34, 30, 32]);
    // upper room with red pillars and a green-tiled roof with upturned eaves
    cv.rect(14, 38, 60, 28, [150, 44, 38]);
    for x in [14, 36, 58, 70] {
        cv.rect(x, 38, 4, 28, [196, 62, 50]);
    }
    cv.rect(16, 46, 56, 12, [226, 176, 70]);
    cv.poly_with(&[(0.0, 40.0), (22.0, 16.0), (66.0, 16.0), (88.0, 40.0), (80.0, 36.0), (8.0, 36.0)], |x, y| {
        if (y / 3) % 2 == 0 {
            roof[2]
        } else if x % 6 < 3 {
            roof[3]
        } else {
            roof[1]
        }
    });
    cv.rect(20, 10, 48, 8, roof[2]);
    cv.rect(40, 4, 8, 8, roof[3]);
    finish(cv, 44, 142)
}

/// An imperial hall on a white marble terrace: red pillars, golden doors and a double yellow roof.
pub(super) fn palace_hall() -> Sprite {
    let mut cv = Cv::new(308, 214);
    let mb = ramp([242, 238, 228]);
    let yel = ramp([226, 178, 56]);
    // three-step marble terrace
    for (i, (x, w)) in [(0, 308), (14, 280), (28, 252)].iter().enumerate() {
        let y = 176 + i as i32 * 12 - 12;
        cv.rect(*x, y + 12, *w, 12, mb[2]);
        cv.rect(*x, y + 12, *w, 2, mb[3]);
        cv.rect(*x, y + 22, *w, 2, mb[1]);
    }
    // red walls, pillars and golden doors
    cv.rect(34, 104, 240, 66, [164, 40, 36]);
    for i in 0..9 {
        let x = 34 + i * 30;
        cv.rect(x, 100, 8, 74, [206, 58, 46]);
        cv.rect(x, 100, 2, 74, [236, 100, 74]);
        cv.rect(x + 6, 100, 2, 74, [130, 28, 28]);
    }
    for x in [104, 130, 156, 182] {
        cv.rect(x, 124, 22, 46, [226, 176, 60]);
        cv.rect(x + 10, 124, 2, 46, [150, 100, 30]);
    }
    cv.rect(30, 94, 248, 8, [60, 120, 150]);
    for i in 0..30 {
        cv.rect(32 + i * 8, 95, 4, 5, [226, 176, 60]);
    }
    // lower and upper roofs with upturned corners
    let roof = |cv: &mut Cv, x0: f32, x1: f32, y0: f32, y1: f32| {
        cv.poly_with(
            &[(x0 - 8.0, y1), (x0 + 16.0, y0), (x1 - 16.0, y0), (x1 + 8.0, y1), (x1, y1 - 4.0), (x0, y1 - 4.0)],
            |x, y| {
                let row = ((y as f32 - y0) / 4.0) as i32;
                if (x + row * 3) % 8 == 7 {
                    yel[1]
                } else if row % 2 == 0 {
                    yel[2]
                } else {
                    yel[3]
                }
            },
        );
        cv.rect(x0 as i32 + 14, y0 as i32 - 3, (x1 - x0) as i32 - 28, 4, yel[3]);
    };
    roof(&mut cv, 20.0, 288.0, 72.0, 98.0);
    roof(&mut cv, 70.0, 238.0, 34.0, 62.0);
    cv.rect(72, 52, 164, 14, [164, 40, 36]);
    for i in 0..6 {
        cv.rect(80 + i * 26, 52, 6, 14, [206, 58, 46]);
    }
    cv.rect(150, 22, 8, 14, yel[3]);
    cv.ell(154.0, 20.0, 6.0, 5.0, yel[2]);
    finish(cv, 154, 200)
}

/// A ceremonial gate: two great posts, a high crossbeam and little tiled roofs. The middle is open.
pub(super) fn pailou() -> Sprite {
    let mut cv = Cv::new(176, 120);
    let red = ramp([176, 44, 38]);
    let tile = ramp([70, 118, 104]);
    for x in [10, 142] {
        cv.rect(x, 36, 24, 78, red[2]);
        cv.rect(x, 36, 5, 78, red[3]);
        cv.rect(x + 20, 36, 4, 78, red[0]);
        cv.rect(x - 2, 108, 28, 6, [150, 146, 138]);
    }
    cv.rect(8, 36, 160, 12, red[2]);
    cv.rect(8, 36, 160, 2, red[3]);
    cv.rect(24, 40, 128, 6, [226, 176, 60]);
    for (x0, x1) in [(0, 44), (66, 110), (132, 176)] {
        let top = if x0 == 66 { 6 } else { 22 };
        cv.poly_with(
            &[(x0 as f32, 36.0), ((x0 + 12) as f32, top as f32), ((x1 - 12) as f32, top as f32), (x1 as f32, 36.0)],
            |x, y| {
                if (y / 3) % 2 == 0 {
                    tile[2]
                } else if x % 6 < 3 {
                    tile[3]
                } else {
                    tile[1]
                }
            },
        );
    }
    cv.rect(66, 36, 44, 8, red[2]);
    cv.rect(72, 44, 32, 4, [226, 176, 60]);
    finish(cv, 88, 114)
}

pub(super) fn guardian_lion() -> Sprite {
    let mut cv = Cv::new(48, 66);
    let st = ramp([214, 208, 192]);
    cv.rect(6, 48, 36, 14, st[1]);
    cv.rect(6, 48, 36, 3, st[3]);
    cv.blob(24.0, 34.0, 12.0, 14.0, &st, 61, 0.04);
    cv.blob(24.0, 18.0, 11.0, 11.0, &st, 62, 0.04);
    for x in [16, 20, 24, 28, 32] {
        cv.rect(x, 8, 2, 4, st[3]);
    }
    cv.rect(18, 16, 3, 3, [40, 36, 36]);
    cv.rect(27, 16, 3, 3, [40, 36, 36]);
    cv.rect(20, 24, 8, 4, st[0]);
    cv.ell(34.0, 44.0, 4.0, 4.0, [140, 150, 130]);
    finish(cv, 24, 62)
}

/// One terracotta soldier, standing to attention.
pub(super) fn warrior(v: u32) -> Sprite {
    let mut cv = Cv::new(30, 66);
    let cl = ramp([176, 128, 94]);
    let h = (v % 3) as i32;
    cv.rect(10, 46 + h, 4, 14 - h, cl[1]);
    cv.rect(16, 46 + h, 4, 14 - h, cl[2]);
    cv.rect(8, 58, 8, 3, cl[0]);
    cv.rect(15, 58, 8, 3, cl[0]);
    cv.rect(8, 22, 15, 26, cl[2]);
    cv.rect(8, 22, 5, 26, cl[3]);
    cv.rect(20, 22, 3, 26, cl[1]);
    // armour plates
    for y in (26..46).step_by(5) {
        cv.rect(9, y, 13, 1, cl[0]);
    }
    cv.rect(5, 24, 4, 20, cl[1]);
    cv.rect(23, 24, 4, 14, cl[1]);
    cv.rect(11, 8, 9, 14, cl[2]);
    cv.rect(11, 8, 3, 14, cl[3]);
    cv.rect(10, 6, 11, 4, cl[1]);
    cv.rect(13, 4, 5, 3, cl[0]);
    cv.rect(13, 12, 2, 1, cl[0]);
    cv.rect(17, 12, 2, 1, cl[0]);
    finish(cv, 15, 60)
}

/// A steep limestone peak crowned with greenery.
pub(super) fn karst(v: u32) -> Sprite {
    let mut cv = Cv::new(132, 224);
    let st = ramp([150, 150, 138]);
    let top = 26 + (v % 4) as i32 * 10;
    let pts: Vec<(f32, f32)> = vec![
        (12.0, 214.0),
        (22.0, 120.0),
        (34.0, 70.0),
        (52.0, top as f32 + 20.0),
        (66.0, top as f32),
        (86.0, top as f32 + 26.0),
        (98.0, 80.0),
        (112.0, 130.0),
        (122.0, 214.0),
    ];
    cv.poly_with(&pts, |x, y| {
        let u = (x - 12) as f32 / 110.0;
        let c = st[if u < 0.3 {
            3
        } else if u < 0.65 {
            2
        } else {
            1
        }];
        if (x * 3 + y / 3 + (x / 7) * 5) % 13 == 0 { shade(c, 0.82) } else { c }
    });
    // greenery on the ledges and the summit
    let g = ramp([70, 130, 74]);
    cv.blob(66.0, (top + 6) as f32, 22.0, 9.0, &g, 71 + v, 0.1);
    cv.blob(30.0, 120.0, 8.0, 5.0, &g, 72, 0.1);
    cv.blob(104.0, 140.0, 8.0, 5.0, &g, 73, 0.1);
    cv.blob(50.0, 176.0, 10.0, 5.0, &g, 74, 0.1);
    // a tiny pavilion on top
    cv.rect(62, top - 8, 8, 6, [176, 44, 38]);
    cv.rect(58, top - 11, 16, 3, [70, 118, 104]);
    finish(cv, 66, 214)
}

pub(super) fn raft() -> Sprite {
    let mut cv = Cv::new(124, 70);
    let bam = ramp([188, 176, 84]);
    for i in 0..6 {
        let y = 34 + i * 4;
        cv.rect(8 + i, y, 100, 4, bam[if i % 2 == 0 { 2 } else { 1 }]);
        cv.rect(8 + i, y, 100, 1, bam[3]);
        for x in (20..108).step_by(22) {
            cv.rect(x + i, y, 1, 4, bam[0]);
        }
    }
    for y in [38, 50] {
        cv.rect(14, y, 96, 2, [120, 84, 52]);
    }
    // a pole, a low canopy of woven bamboo and a lantern
    cv.rect(108, 6, 2, 50, [110, 80, 50]);
    cv.poly(&[(30.0, 30.0), (46.0, 14.0), (84.0, 14.0), (100.0, 30.0)], [150, 130, 60]);
    for x in (40..92).step_by(6) {
        cv.rect(x, 16, 1, 14, [110, 94, 44]);
    }
    cv.rect(100, 12, 6, 8, [196, 50, 40]);
    finish(cv, 62, 52)
}

/// A snowcapped cone of a mountain above a belt of forest.
pub(super) fn fuji() -> Sprite {
    let mut cv = Cv::new(430, 258);
    let slope = ramp([104, 120, 160]);
    let snow = ramp([236, 242, 252]);
    for y in 16..244 {
        let t = (y - 16) as f32 / 228.0;
        let half = 10.0 + t.powf(1.45) * 204.0;
        for x in (215.0 - half) as i32..(215.0 + half) as i32 {
            let u = (x as f32 - (215.0 - half)) / (half * 2.0);
            let mut c = slope[if u < 0.3 {
                3
            } else if u < 0.62 {
                2
            } else {
                1
            }];
            // the snow line is ragged and comes down in streaks
            let line =
                74.0 + (vnoise(x as f32 / 9.0, 1.0, 5) - 0.5) * 36.0 + ((x as f32 / 6.0).sin() * 6.0).max(0.0) * 2.0;
            if (y as f32) < line {
                c = snow[if u < 0.35 {
                    3
                } else if u < 0.65 {
                    2
                } else {
                    1
                }];
            } else if y < 200 && vnoise(x as f32 / 5.0, y as f32 / 30.0, 9) > 0.7 {
                c = shade(c, 0.88);
            }
            cv.set(x, y, c);
        }
    }
    // dark pine forest hugging the base
    let g = ramp([40, 90, 70]);
    for i in 0..44 {
        let x = 12.0 + i as f32 * 9.4;
        cv.blob(x, 232.0 - rnd(i, 1, 81) * 8.0, 11.0, 12.0, &g, 80 + i as u32, 0.1);
    }
    // a band of mist across the foot of the slope
    for y in 200..230 {
        for x in 0..430 {
            if vnoise(x as f32 / 20.0, y as f32 / 4.0, 6) > 0.62 && cv.opaque(x, y) {
                cv.set(x, y, [214, 226, 238]);
            }
        }
    }
    finish(cv, 215, 244)
}

/// A white castle: a steep stone base and tiers of whitewashed walls under dark gabled roofs.
pub(super) fn castle() -> Sprite {
    let mut cv = Cv::new(292, 240);
    let wh = ramp([248, 246, 240]);
    let gr = ramp([88, 92, 104]);
    let st = ramp([140, 134, 124]);
    // base: a battered stone wall
    cv.poly_with(&[(0.0, 234.0), (14.0, 176.0), (278.0, 176.0), (292.0, 234.0)], |x, y| {
        let row = (y - 176) / 6;
        let off = if row % 2 == 0 { 0 } else { 6 };
        if (y - 176) % 6 == 5 {
            st[0]
        } else if (x + off) % 12 == 11 {
            st[1]
        } else if x < 100 {
            st[3]
        } else {
            st[2]
        }
    });
    let tiers = [(24, 128, 244, 50), (62, 84, 168, 46), (98, 42, 96, 44)];
    for (x, y, w, h) in tiers {
        cv.rect(x, y, w, h, wh[2]);
        cv.rect(x, y, 6, h, wh[3]);
        cv.rect(x + w - 8, y, 8, h, wh[1]);
        for i in 0..(w / 40) {
            cv.rect(x + 14 + i * 40, y + 18, 12, 14, [52, 52, 64]);
            cv.rect(x + 14 + i * 40, y + 18, 12, 2, wh[0]);
        }
        // a dark curved-gable roof
        cv.poly_with(
            &[
                ((x - 12) as f32, (y + 2) as f32),
                ((x + 8) as f32, (y - 20) as f32),
                ((x + w - 8) as f32, (y - 20) as f32),
                ((x + w + 12) as f32, (y + 2) as f32),
            ],
            |xx, yy| {
                if (yy / 3) % 2 == 0 {
                    gr[2]
                } else if xx % 6 < 3 {
                    gr[3]
                } else {
                    gr[1]
                }
            },
        );
        cv.rect(x - 12, y, w + 24, 3, gr[0]);
    }
    // the gold dolphin finials on the top ridge
    cv.rect(100, 12, 90, 3, gr[3]);
    for x in [96, 188] {
        cv.rect(x, 4, 4, 10, [226, 176, 60]);
    }
    cv.rect(138, 186, 20, 48, [52, 40, 40]);
    finish(cv, 146, 232)
}

pub(super) fn tea_house() -> Sprite {
    let mut cv = Cv::new(128, 96);
    let wood = ramp([128, 92, 60]);
    let thatch = ramp([200, 170, 90]);
    cv.rect(12, 46, 104, 38, wood[2]);
    cv.rect(12, 46, 104, 3, wood[3]);
    cv.rect(12, 80, 104, 4, wood[0]);
    for x in (12..116).step_by(26) {
        cv.rect(x, 48, 3, 34, wood[0]);
    }
    // paper sliding doors
    for x in [20, 46, 72, 92] {
        cv.rect(x, 54, 20, 26, [246, 238, 214]);
        cv.rect(x + 10, 54, 1, 26, wood[1]);
        for y in [60, 68, 74] {
            cv.rect(x, y, 20, 1, wood[1]);
        }
    }
    cv.poly_with(&[(2.0, 50.0), (24.0, 14.0), (104.0, 14.0), (126.0, 50.0)], |x, y| {
        let row = (y - 14) / 4;
        let off = if row % 2 == 0 { 0 } else { 3 };
        if (y - 14) % 4 == 3 {
            thatch[0]
        } else if (x + off) % 7 == 0 {
            thatch[1]
        } else if x < 60 {
            thatch[3]
        } else {
            thatch[2]
        }
    });
    cv.rect(22, 12, 84, 3, thatch[3]);
    finish(cv, 64, 88)
}

// ---------------------------------------------------------------------------------------------------------------
// the southern lands
// ---------------------------------------------------------------------------------------------------------------
