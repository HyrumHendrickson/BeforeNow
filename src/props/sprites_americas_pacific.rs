use super::*;

pub(super) fn maya_pyramid() -> Sprite {
    let mut cv = Cv::new(250, 190);
    let pal = ramp([178, 174, 150]);
    let moss = ramp([88, 128, 66]);
    let base = 182;
    let tiers = 8;
    let (th, inset) = (15, 11);
    for t in 0..tiers {
        let w = 232 - t * inset * 2;
        let y = base - (t + 1) * th;
        let x0 = 125 - w / 2;
        for yy in 0..th {
            for xx in 0..w {
                let u = xx as f32 / w as f32;
                let mut c = if u < 0.5 { pal[3] } else { pal[1] };
                if yy == 0 {
                    c = pal[3];
                } else if yy >= th - 2 {
                    c = pal[0];
                } else if (xx + t * 5) % 16 == 0 {
                    c = if u < 0.5 { pal[2] } else { pal[0] };
                } else if u < 0.5 && yy < th / 2 {
                    c = pal[2];
                }
                // moss creeping up from below and along the corners
                let m = rnd(xx, yy + t * 20, 3);
                if m < 0.14 && yy > 4 {
                    c = moss[if u < 0.5 { 2 } else { 1 }];
                }
                cv.set(x0 + xx, y + yy, c);
            }
        }
    }
    // central stair
    let sx = 125 - 14;
    for y in 0..(tiers * th) {
        for x in 0..28 {
            let step = y % 5 == 0;
            let yy = base - 1 - y;
            cv.set(sx + x, yy, if step { pal[3] } else { pal[1] });
        }
        cv.set(sx, base - 1 - y, pal[0]);
        cv.set(sx + 27, base - 1 - y, pal[0]);
    }
    // the temple on the top
    let ty = base - tiers * th;
    cv.bevel(125 - 24, ty - 28, 48, 28, &pal);
    cv.rect(125 - 8, ty - 22, 16, 22, [36, 30, 30]);
    cv.bevel(125 - 28, ty - 34, 56, 8, &pal);
    // roof comb
    cv.bevel(125 - 16, ty - 52, 32, 18, &pal);
    for i in 0..4 {
        cv.rect(125 - 12 + i * 7, ty - 48, 4, 8, pal[0]);
    }
    finish(cv, 125, base)
}

pub(super) fn stela(seed: u32) -> Sprite {
    let mut cv = Cv::new(34, 70);
    let pal = ramp([172, 168, 146]);
    cv.bevel(8, 6, 18, 56, &pal);
    cv.rect(4, 58, 26, 6, pal[1]);
    cv.rect(4, 58, 26, 1, pal[3]);
    // a carved face and glyph blocks
    cv.rect(12, 12, 10, 12, pal[1]);
    cv.rect(14, 15, 2, 2, pal[0]);
    cv.rect(18, 15, 2, 2, pal[0]);
    cv.rect(14, 20, 6, 1, pal[0]);
    for i in 0..4 {
        let (x, y) = (12 + (i % 2) * 6, 28 + (i / 2) * 7);
        cv.rect(x, y, 5, 5, pal[0]);
        cv.set(x + 1 + (hash(i, 1, seed) % 3) as i32, y + 1, pal[3]);
    }
    cv.blob(13.0, 7.0, 6.0, 2.5, &ramp([88, 128, 66]), seed, 0.1);
    finish(cv, 17, 62)
}

/// One moai: a tall rectangular head with a heavy brow, long nose, thin lips and long ears, on a narrow body.
pub(super) fn moai_figure(cv: &mut Cv, cx: i32, base: i32, h: i32, topknot: bool, st: &[Rgb; 4]) {
    let (w, hh) = ((h as f32 * 0.34) as i32, (h as f32 * 0.62) as i32);
    let bw = w - 4;
    let by = base - (h - hh);
    cv.rect(cx - bw / 2, by, bw, h - hh, st[1]);
    cv.rect(cx - bw / 2, by, 3, h - hh, st[2]);
    cv.rect(cx + bw / 2 - 3, by, 3, h - hh, st[0]);
    cv.rect(cx - bw / 2 + 2, by + (h - hh) / 2, bw - 4, 2, st[0]);
    let y0 = base - h;
    cv.rect(cx - w / 2, y0, w, hh, st[2]);
    cv.rect(cx - w / 2, y0, w / 5, hh, st[3]);
    cv.rect(cx + w / 2 - w / 4, y0, w / 4, hh, st[1]);
    cv.rect(cx - w / 2 - 2, y0 + hh * 3 / 10, 2, hh / 2, st[1]);
    cv.rect(cx + w / 2, y0 + hh * 3 / 10, 2, hh / 2, st[0]);
    let brow = y0 + hh * 3 / 10;
    cv.rect(cx - w / 2, brow, w, 4, st[0]);
    cv.rect(cx - w / 2 + 3, brow + 4, 5, 3, [28, 24, 24]);
    cv.rect(cx + w / 2 - 8, brow + 4, 5, 3, [28, 24, 24]);
    cv.rect(cx - 2, brow + 2, 4, hh * 2 / 5, st[3]);
    cv.rect(cx + 2, brow + 2, 1, hh * 2 / 5, st[0]);
    cv.rect(cx - 4, y0 + hh * 7 / 10, 8, 2, st[1]);
    cv.rect(cx - w / 2 + 3, y0 + hh * 4 / 5, w - 6, 2, st[0]);
    cv.rect(cx - w / 2 + 2, y0 + hh * 87 / 100, w - 4, (hh * 13 / 100).max(2), st[3]);
    if topknot {
        cv.rect(cx - w / 2 + 1, y0 - 7, w - 2, 8, [176, 70, 50]);
        cv.rect(cx - w / 2 + 1, y0 - 7, w - 2, 2, [214, 108, 78]);
    }
}

/// A single moai standing in the grass, half buried.
pub(super) fn moai(v: u32) -> Sprite {
    let mut cv = Cv::new(40, 100);
    let st = ramp([128, 112, 98]);
    moai_figure(&mut cv, 20, 96, 70 + (v % 3) as i32 * 6, v % 4 == 0, &st);
    for x in 6..34 {
        cv.set(x, 96, st[0]);
        cv.set(x, 97, st[1]);
    }
    finish(cv, 20, 96)
}

/// A long ceremonial platform with a row of moai gazing inland.
pub(super) fn moai_row() -> Sprite {
    let mut cv = Cv::new(330, 150);
    let st = ramp([128, 112, 98]);
    let top = ramp([146, 130, 112]);
    cv.rect(6, 102, 318, 14, top[2]);
    cv.rect(6, 102, 318, 2, top[3]);
    blocks(&mut cv, 6, 116, 318, 26, 9, 26, &st, 77);
    cv.rect(6, 140, 318, 2, st[0]);
    for (i, h) in [74, 82, 86, 80, 76, 72].iter().enumerate() {
        moai_figure(&mut cv, 45 + i as i32 * 48, 110, *h, i == 1 || i == 4, &st);
    }
    finish(cv, 165, 142)
}

/// A tipi: a cone of painted hide on crossed poles, with a dark doorway.
pub(super) fn tipi() -> Sprite {
    let mut cv = Cv::new(60, 76);
    let hide = ramp([226, 196, 146]);
    cv.poly_with(&[(30.0, 8.0), (54.0, 68.0), (6.0, 68.0)], |x, y| {
        let band = y > 54 && y < 62;
        if band {
            [176, 64, 48]
        } else if x < 26 {
            hide[3]
        } else if x < 36 {
            hide[2]
        } else {
            hide[1]
        }
    });
    cv.poly(&[(30.0, 36.0), (38.0, 66.0), (22.0, 66.0)], [48, 30, 24]);
    cv.rect(10, 62, 40, 6, hide[0]);
    // the crossing poles and a painted band of diamonds
    cv.thick(28.0, 0.0, 26.0, 16.0, 1.0, 1.0, [120, 84, 52]);
    cv.thick(32.0, 0.0, 34.0, 16.0, 1.0, 1.0, [120, 84, 52]);
    for i in 0..4 {
        cv.rect(16 + i * 8, 44 + (i % 2) * 2, 3, 3, [60, 96, 160]);
    }
    finish(cv, 30, 68)
}

/// A bison: a huge dark head and shoulder hump, pale horns and a short tail.
pub(super) fn bison() -> Sprite {
    let mut cv = Cv::new(100, 66);
    let fur = ramp([84, 58, 40]);
    cv.blob(60.0, 30.0, 28.0, 20.0, &fur, 51, 0.12);
    cv.blob(36.0, 26.0, 18.0, 18.0, &fur, 52, 0.12);
    cv.blob(22.0, 38.0, 13.0, 13.0, &fur, 53, 0.1);
    cv.ell(60.0, 44.0, 24.0, 8.0, fur[1]);
    for x in [36, 46, 66, 78] {
        cv.rect(x, 48, 5, 12, fur[0]);
    }
    cv.rect(14, 28, 5, 3, [236, 226, 200]);
    cv.rect(24, 28, 5, 3, [236, 226, 200]);
    cv.set(17, 36, [20, 16, 14]);
    cv.rect(10, 42, 8, 8, fur[1]);
    cv.thick(86.0, 28.0, 92.0, 46.0, 2.0, 2.0, fur[0]);
    finish(cv, 50, 58)
}

/// A flat-topped red butte, banded in layers of rock.
pub(super) fn mesa() -> Sprite {
    let mut cv = Cv::new(150, 120);
    let bands = [[190, 96, 60], [206, 118, 70], [170, 80, 52], [216, 140, 88], [182, 92, 58]];
    cv.poly_with(&[(10.0, 112.0), (24.0, 46.0), (36.0, 22.0), (114.0, 22.0), (128.0, 46.0), (142.0, 112.0)], |x, y| {
        let b = bands[((y / 12) as usize + (x / 40) as usize) % bands.len()];
        if x < 50 {
            shade(b, 1.08)
        } else if x > 110 {
            shade(b, 0.8)
        } else {
            b
        }
    });
    cv.rect(34, 18, 82, 6, [214, 150, 96]);
    for i in 0..6 {
        cv.rect(22 + i * 22, 28 + (i % 3) * 14, 2, 36, [120, 56, 40]);
    }
    cv.rect(8, 108, 136, 4, [120, 60, 44]);
    finish(cv, 75, 112)
}

/// An igloo: a dome of snow blocks with a low tunnel entrance.
pub(super) fn igloo() -> Sprite {
    let mut cv = Cv::new(96, 62);
    let snow = ramp([236, 242, 250]);
    cv.ell(48.0, 46.0, 36.0, 34.0, snow[2]);
    cv.rect(10, 46, 76, 14, snow[2]);
    for r in 0..5 {
        let y = 18 + r * 8;
        cv.rect(14, y, 68, 1, snow[1]);
        for i in 0..6 {
            let x = 14 + i * 12 + (r % 2) * 6;
            cv.rect(x, y, 1, 8, snow[1]);
        }
    }
    cv.ell(38.0, 30.0, 18.0, 12.0, snow[3]);
    cv.rect(38, 46, 22, 14, snow[3]);
    cv.rect(42, 50, 14, 10, [40, 52, 80]);
    finish(cv, 48, 58)
}

/// A birchbark canoe: pale bark over a ribbed frame, pointed at both ends, with a paddle across it.
pub(super) fn canoe() -> Sprite {
    let mut cv = Cv::new(120, 56);
    let bark = ramp([226, 200, 160]);
    cv.poly_with(&[(4.0, 28.0), (20.0, 40.0), (100.0, 40.0), (116.0, 28.0), (100.0, 34.0), (20.0, 34.0)], |_, y| {
        if y < 35 {
            bark[3]
        } else if y < 38 {
            bark[2]
        } else {
            bark[1]
        }
    });
    cv.rect(20, 34, 80, 2, [96, 64, 40]);
    for i in 0..8 {
        cv.rect(26 + i * 10, 34, 1, 5, [120, 84, 52]);
    }
    cv.rect(10, 27, 6, 2, [176, 64, 48]);
    cv.rect(104, 27, 6, 2, [176, 64, 48]);
    cv.thick(40.0, 14.0, 74.0, 44.0, 1.0, 1.0, [120, 84, 52]);
    cv.ell(74.0, 44.0, 4.0, 2.0, [150, 106, 66]);
    finish(cv, 60, 38)
}

/// A cliff of red sandstone with a shallow cave, its walls painted with hand stencils, dots and animals in ochre and white.
pub(super) fn rock_art_cave() -> Sprite {
    let mut cv = Cv::new(176, 116);
    let red = ramp([176, 90, 54]);
    cv.blob(88.0, 70.0, 80.0, 40.0, &red, 61, 0.07);
    cv.blob(88.0, 50.0, 56.0, 30.0, &red, 62, 0.07);
    for i in 0..70 {
        let (x, y) = (14 + (rnd(i, 1, 9) * 148.0) as i32, 30 + (rnd(i, 2, 9) * 70.0) as i32);
        if cv.opaque(x, y) {
            cv.rect(x, y, 6 + (i % 4), 1, red[1]);
        }
    }
    // the cave mouth
    cv.ell(88.0, 92.0, 26.0, 22.0, [28, 18, 16]);
    cv.rect(62, 92, 52, 22, [28, 18, 16]);
    cv.ell(88.0, 70.0, 28.0, 8.0, red[3]);
    // hand stencils: a palm and four fingers in white
    let white = [242, 230, 210];
    for (x, y) in [(22, 62), (36, 52), (132, 58), (146, 70), (30, 82)] {
        cv.rect(x, y, 6, 6, white);
        for f in 0..4 {
            cv.rect(x + f * 2 - 1, y - 4 + (f % 2), 1, 4, white);
        }
        cv.rect(x - 3, y + 1, 3, 1, white);
    }
    // a kangaroo and a lizard in yellow ochre, and rows of dots
    let ochre = [232, 190, 80];
    cv.ell(130.0, 88.0, 7.0, 4.0, ochre);
    cv.rect(124, 90, 2, 8, ochre);
    cv.rect(133, 90, 2, 8, ochre);
    cv.rect(135, 80, 4, 6, ochre);
    cv.rect(138, 78, 3, 3, ochre);
    cv.rect(18, 96, 22, 2, ochre);
    cv.rect(26, 92, 2, 10, ochre);
    cv.rect(34, 92, 2, 10, ochre);
    for i in 0..8 {
        cv.rect(46 + i * 6, 52 + (i % 2) * 3, 2, 2, white);
    }
    finish(cv, 88, 112)
}

/// A marae atea, the open ground before a meeting house: beaten earth edged with stones, a flat decal anchored at its top.
pub(super) fn marae_ground() -> Sprite {
    let mut cv = Cv::new(200, 80);
    let earth = ramp([150, 112, 76]);
    cv.ell(100.0, 40.0, 96.0, 36.0, earth[1]);
    cv.ell(100.0, 40.0, 90.0, 32.0, earth[2]);
    for i in 0..120 {
        let (x, y) = (14 + (rnd(i, 1, 11) * 172.0) as i32, 12 + (rnd(i, 2, 11) * 56.0) as i32);
        if cv.opaque(x, y) {
            cv.set(x, y, earth[3]);
        }
    }
    let st = ramp([126, 124, 116]);
    for k in 0..22 {
        let a = k as f32 / 22.0 * std::f32::consts::TAU;
        let (x, y) = (100.0 + a.cos() * 94.0, 40.0 + a.sin() * 34.0);
        cv.rect(x as i32 - 2, y as i32 - 1, 5, 3, st[2]);
        cv.rect(x as i32 - 2, y as i32 - 1, 5, 1, st[3]);
    }
    finish(cv, 100, 2)
}

/// A great red monolith rising from the plain: fluted flanks, a rounded back and old paintings at its foot.
pub(super) fn monolith() -> Sprite {
    let mut cv = Cv::new(540, 190);
    let c = ramp([176, 78, 44]);
    let base = 176;
    for x in 8..532 {
        let u = (x as f32 - 270.0) / 262.0;
        let bump = (vnoise(x as f32 / 22.0, 1.0, 13) - 0.5) * 16.0 + ((x as f32) / 9.0).sin() * 2.0;
        let h = 128.0 * (1.0 - u * u).max(0.0).powf(0.42) + bump * (1.0 - u * u);
        let top = base - h as i32;
        for y in top..base {
            let depth = (y - top) as f32 / h.max(1.0);
            // light from the upper left; vertical flutes run down the flank
            let flute = vnoise(x as f32 / 7.0, y as f32 / 70.0, 14);
            let lit = (-u * 0.55 + 0.75 - depth * 0.3 + (flute - 0.5) * 0.6).clamp(0.0, 1.0);
            let ix = if lit > 0.72 {
                3
            } else if lit > 0.45 {
                2
            } else if lit > 0.2 {
                1
            } else {
                0
            };
            let mut col = c[ix];
            if flute > 0.78 && depth > 0.1 {
                col = shade(col, 0.82);
            }
            if y == top || y == top + 1 {
                col = shade(c[3], 1.08);
            }
            cv.set(x, y, col);
        }
    }
    // ochre paintings on the sheltered lower wall: concentric rings joined by lines, and rows of dots
    let ochre: Rgb = [232, 196, 130];
    let white: Rgb = [240, 232, 214];
    for (cx, cy) in [(180, 150), (232, 146), (300, 152)] {
        for r in [2, 4, 6] {
            for k in 0..(r * 8) {
                let a = k as f32 / (r * 8) as f32 * std::f32::consts::TAU;
                cv.set(cx + (a.cos() * r as f32).round() as i32, cy + (a.sin() * r as f32).round() as i32, ochre);
            }
        }
        cv.set(cx, cy, white);
    }
    cv.line(186, 150, 226, 146, ochre);
    cv.line(238, 146, 294, 152, ochre);
    for i in 0..14 {
        cv.set(200 + i * 5, 166 + (i % 2), white);
    }
    // scrub at the foot
    let g = ramp([96, 112, 64]);
    for i in 0..60 {
        let x = 10.0 + rnd(i, 1, 15) * 520.0;
        cv.blob(x, 176.0 - rnd(i, 2, 15) * 4.0, 8.0 + rnd(i, 3, 15) * 6.0, 4.0, &g, 140 + i as u32, 0.2);
    }
    finish(cv, 270, 180)
}

/// A sailing canoe with an outrigger float and a crab-claw sail.
pub(super) fn outrigger() -> Sprite {
    let mut cv = Cv::new(150, 100);
    let wood = ramp([132, 90, 56]);
    cv.poly_with(&[(10.0, 66.0), (24.0, 80.0), (110.0, 80.0), (136.0, 62.0), (116.0, 70.0), (26.0, 70.0)], |_, y| {
        if y < 72 {
            wood[3]
        } else if y < 77 {
            wood[2]
        } else {
            wood[1]
        }
    });
    cv.rect(24, 70, 92, 2, wood[0]);
    // outrigger: two poles to a slim float on the sea side
    cv.thick(50.0, 72.0, 46.0, 90.0, 2.0, 2.0, wood[1]);
    cv.thick(92.0, 72.0, 96.0, 90.0, 2.0, 2.0, wood[1]);
    cv.poly(&[(26.0, 90.0), (40.0, 95.0), (104.0, 95.0), (118.0, 90.0), (104.0, 92.0), (40.0, 92.0)], wood[2]);
    // mast and a crab-claw sail in rust-red and cream
    cv.rect(70, 8, 3, 64, wood[1]);
    cv.rect(70, 8, 1, 64, wood[3]);
    cv.poly_with(&[(72.0, 10.0), (110.0, 6.0), (122.0, 24.0), (96.0, 58.0), (72.0, 66.0)], |x, y| {
        if (x + y / 2) % 14 < 4 { [196, 92, 52] } else { [238, 226, 196] }
    });
    cv.poly_with(&[(70.0, 12.0), (36.0, 8.0), (26.0, 28.0), (50.0, 56.0), (70.0, 64.0)], |x, y| {
        if (x + y / 2) % 14 < 4 { [176, 78, 44] } else { [226, 212, 180] }
    });
    finish(cv, 70, 78)
}

// ---------------------------------------------------------------------------------------------------------------
// the jungle and the Pacific
// ---------------------------------------------------------------------------------------------------------------

/// A sunken ball court: two long walls at the sides, a back wall with a stone ring, a sandy floor between.
pub(super) fn ball_court() -> Sprite {
    let mut cv = Cv::new(288, 150);
    let st = ramp([196, 190, 160]);
    let moss = ramp([88, 128, 66]);
    // floor
    cv.rect(16, 82, 256, 66, [214, 190, 140]);
    for x in (16..272).step_by(8) {
        cv.rect(x, 84 + (x / 8 % 3), 4, 1, [196, 170, 120]);
    }
    cv.rect(16, 112, 256, 2, [186, 160, 112]);
    // back wall: block face with a carved band and a ring
    bricks(&mut cv, 0, 44, 288, 38, &st, 91);
    cv.rect(0, 28, 288, 16, st[3]);
    cv.rect(0, 28, 288, 2, shade(st[3], 1.1));
    for i in 0..24 {
        cv.rect(4 + i * 12, 34, 7, 6, st[1]);
    }
    for k in 0..40 {
        let a = k as f32 / 40.0 * std::f32::consts::TAU;
        for r in [8.0f32, 9.0, 10.0] {
            cv.set(144 + (a.cos() * r) as i32, 62 + (a.sin() * r) as i32, [222, 216, 190]);
        }
    }
    // side walls: sloped faces that step down toward the court
    for (x0, lit) in [(0, true), (272, false)] {
        bricks(&mut cv, x0, 44, 16, 104, &st, 92 + x0 as u32);
        cv.rect(x0, 28, 16, 18, if lit { st[3] } else { st[2] });
        cv.rect(x0 + if lit { 14 } else { 0 }, 44, 2, 104, st[0]);
    }
    for i in 0..14 {
        let (x, y) = ((rnd(i, 1, 93) * 280.0) as i32, 30 + (rnd(i, 2, 93) * 100.0) as i32);
        cv.blob(x as f32, y as f32, 6.0, 3.0, &moss, 94 + i as u32, 0.2);
    }
    finish(cv, 144, 148)
}

/// A round observatory tower on a stepped square base, with a dome and narrow sighting windows.
pub(super) fn observatory() -> Sprite {
    let mut cv = Cv::new(150, 214);
    let st = ramp([200, 194, 166]);
    let moss = ramp([88, 128, 66]);
    for (i, (x, w)) in [(0, 150), (10, 130), (22, 106)].iter().enumerate() {
        let y = 196 - i as i32 * 12;
        cv.rect(*x, y - 12, *w, 14, st[2]);
        cv.rect(*x, y - 12, *w, 2, st[3]);
        cv.rect(*x, y, *w, 2, st[0]);
    }
    // the cylinder, shaded across its width
    for x in 36..114 {
        let u = (x - 36) as f32 / 78.0;
        let c = if u < 0.25 {
            st[3]
        } else if u < 0.6 {
            st[2]
        } else if u < 0.85 {
            st[1]
        } else {
            st[0]
        };
        for y in 84..160 {
            cv.set(x, y, if (y / 6 + x / 13) % 7 == 0 { shade(c, 0.94) } else { c });
        }
    }
    cv.rect(32, 118, 86, 6, st[3]);
    cv.rect(32, 124, 86, 2, st[0]);
    // windows and a doorway
    for (x, y) in [(58, 94), (84, 94), (96, 132)] {
        cv.rect(x, y, 5, 14, [36, 30, 30]);
    }
    cv.rect(66, 134, 18, 26, [36, 30, 30]);
    // the dome
    for y in 52..86 {
        let k = (y - 52) as f32 / 34.0;
        let half = (1.0 - (1.0 - k).powi(2)).sqrt() * 42.0;
        for x in (75.0 - half) as i32..(75.0 + half) as i32 {
            let u = (x as f32 - (75.0 - half)) / (half * 2.0).max(1.0);
            cv.set(
                x,
                y,
                if u < 0.3 {
                    st[3]
                } else if u < 0.7 {
                    st[2]
                } else {
                    st[1]
                },
            );
        }
    }
    cv.rect(72, 40, 6, 14, st[1]);
    cv.rect(68, 38, 14, 4, st[3]);
    for i in 0..8 {
        let (x, y) = (30 + (rnd(i, 1, 95) * 90.0) as i32, 90 + (rnd(i, 2, 95) * 70.0) as i32);
        cv.blob(x as f32, y as f32, 5.0, 3.0, &moss, 96 + i as u32, 0.2);
    }
    finish(cv, 75, 198)
}

/// A carved meeting house seen from the front: a wide gable with red and white scrollwork on dark timber.
pub(super) fn wharenui() -> Sprite {
    let mut cv = Cv::new(240, 160);
    let wood = ramp([92, 58, 40]);
    let red = ramp([176, 48, 36]);
    // wall and porch floor
    cv.rect(8, 82, 224, 64, wood[2]);
    for x in (8..232).step_by(14) {
        cv.rect(x, 82, 2, 64, wood[0]);
    }
    cv.rect(0, 144, 240, 8, wood[1]);
    cv.rect(0, 144, 240, 2, wood[3]);
    // the gable: a steep triangle of dark timber with carved panels, framed by red bargeboards
    cv.poly_with(&[(2.0, 84.0), (120.0, 8.0), (238.0, 84.0)], |x, y| {
        if (x * 7 + y * 3) % 23 == 0 {
            wood[1]
        } else if x < 120 {
            wood[2]
        } else {
            wood[1]
        }
    });
    cv.thick(2.0, 86.0, 120.0, 8.0, 5.0, 5.0, red[2]);
    cv.thick(238.0, 86.0, 120.0, 8.0, 5.0, 5.0, red[1]);
    cv.thick(6.0, 88.0, 120.0, 14.0, 1.0, 1.0, [244, 236, 220]);
    cv.thick(234.0, 88.0, 120.0, 14.0, 1.0, 1.0, [244, 236, 220]);
    // scrollwork: spirals in a row beneath the apex and along the eaves
    let spiral = |cv: &mut Cv, cx: i32, cy: i32, r: f32, c: Rgb| {
        for k in 0..60 {
            let t = k as f32 / 60.0;
            let a = t * 9.0;
            let rr = r * (1.0 - t * 0.9);
            cv.set(cx + (a.cos() * rr) as i32, cy + (a.sin() * rr) as i32, c);
        }
    };
    for (cx, cy) in [(120, 40), (96, 56), (144, 56), (72, 68), (168, 68), (48, 76), (192, 76)] {
        spiral(&mut cv, cx, cy, 8.0, [226, 80, 60]);
        spiral(&mut cv, cx, cy + 1, 5.0, [244, 236, 220]);
    }
    // a carved central post, a doorway and two small windows, framed by porch posts
    cv.rect(116, 14, 8, 130, red[2]);
    cv.rect(116, 14, 2, 130, red[3]);
    cv.rect(100, 96, 40, 48, [30, 22, 22]);
    cv.rect(96, 92, 4, 52, red[2]);
    cv.rect(140, 92, 4, 52, red[2]);
    cv.rect(96, 90, 48, 4, red[2]);
    for x in [40, 180] {
        cv.rect(x, 100, 22, 18, [30, 22, 22]);
        cv.rect(x - 2, 98, 26, 3, red[2]);
    }
    for x in [8, 226] {
        cv.rect(x, 70, 6, 76, red[2]);
        cv.rect(x, 70, 2, 76, red[3]);
        cv.ell((x + 3) as f32, 66.0, 6.0, 7.0, wood[3]);
    }
    // a pair of white shell eyes on each face
    for x in [4, 10, 222, 228] {
        cv.rect(x, 64, 2, 2, [244, 244, 236]);
    }
    finish(cv, 120, 148)
}

/// A raised storehouse on four posts with a carved front.
pub(super) fn pataka() -> Sprite {
    let mut cv = Cv::new(92, 120);
    let wood = ramp([100, 64, 42]);
    let red = ramp([176, 48, 36]);
    for x in [12, 28, 56, 72] {
        cv.rect(x, 78, 6, 38, wood[1]);
        cv.rect(x, 78, 2, 38, wood[3]);
    }
    cv.rect(8, 70, 76, 10, wood[0]);
    cv.rect(10, 34, 72, 38, wood[2]);
    cv.rect(10, 34, 72, 2, wood[3]);
    for x in (10..82).step_by(9) {
        cv.rect(x, 36, 1, 34, wood[0]);
    }
    cv.rect(38, 46, 16, 24, [30, 22, 22]);
    cv.poly(&[(4.0, 38.0), (46.0, 8.0), (88.0, 38.0)], red[2]);
    cv.poly(&[(12.0, 38.0), (46.0, 14.0), (80.0, 38.0)], wood[2]);
    for (cx, cy) in [(46, 26), (30, 32), (62, 32)] {
        for k in 0..30 {
            let t = k as f32 / 30.0;
            let a = t * 7.0;
            cv.set(cx + (a.cos() * 5.0 * (1.0 - t)) as i32, cy + (a.sin() * 5.0 * (1.0 - t)) as i32, [244, 236, 220]);
        }
    }
    cv.rect(44, 6, 4, 10, red[2]);
    finish(cv, 46, 116)
}

/// A tall carved post: stacked faces with shell eyes and a protruding tongue.
pub(super) fn carved_pole(v: u32) -> Sprite {
    let mut cv = Cv::new(30, 96);
    let wood = ramp([108, 66, 42]);
    let red = ramp([176, 48, 36]);
    cv.rect(8, 8, 14, 84, wood[2]);
    cv.rect(8, 8, 3, 84, wood[3]);
    cv.rect(19, 8, 3, 84, wood[1]);
    for i in 0..4 {
        let y = 14 + i * 20;
        cv.rect(6, y, 18, 15, wood[if (i + v as i32) % 2 == 0 { 2 } else { 1 }]);
        cv.rect(9, y + 4, 4, 3, [244, 244, 236]);
        cv.rect(17, y + 4, 4, 3, [244, 244, 236]);
        cv.set(10, y + 5, [20, 16, 16]);
        cv.set(18, y + 5, [20, 16, 16]);
        cv.rect(11, y + 10, 8, 2, red[2]);
        cv.rect(13, y + 12, 4, 3, red[3]);
        cv.rect(6, y, 18, 1, wood[0]);
    }
    cv.ell(15.0, 8.0, 8.0, 6.0, wood[3]);
    cv.rect(10, 4, 2, 3, [244, 244, 236]);
    cv.rect(18, 4, 2, 3, [244, 244, 236]);
    finish(cv, 15, 92)
}

/// A run of pointed timber stakes lashed to a crossbeam.
pub(super) fn palisade() -> Sprite {
    let mut cv = Cv::new(164, 80);
    let wood = ramp([120, 84, 56]);
    for i in 0..14 {
        let x = 2 + i * 11;
        let top = 8 + (rnd(i, 1, 97) * 10.0) as i32;
        cv.poly(
            &[
                (x as f32, 74.0),
                (x as f32, (top + 8) as f32),
                ((x + 4) as f32, top as f32),
                ((x + 9) as f32, (top + 8) as f32),
                ((x + 9) as f32, 74.0),
            ],
            wood[2],
        );
        cv.rect(x, top + 8, 3, 66 - top, wood[3]);
        cv.rect(x + 7, top + 8, 2, 66 - top, wood[1]);
        if i % 4 == 2 {
            cv.rect(x + 2, top + 12, 5, 3, [244, 244, 236]);
            cv.rect(x + 3, top + 18, 3, 3, red_dot());
        }
    }
    cv.rect(0, 30, 164, 4, wood[0]);
    cv.rect(0, 52, 164, 4, wood[0]);
    cv.rect(0, 30, 164, 1, wood[3]);
    finish(cv, 82, 74)
}

pub(super) fn red_dot() -> Rgb {
    [176, 48, 36]
}

/// A gateway of two great coral-stone uprights capped by a single lintel.
pub(super) fn stone_gate() -> Sprite {
    let mut cv = Cv::new(180, 140);
    let st = ramp([226, 218, 196]);
    let moss = ramp([88, 128, 66]);
    for x0 in [10, 142] {
        for y in 18..134 {
            let wob = ((y as f32 / 9.0).sin() * 1.5) as i32;
            for x in (x0 + wob)..(x0 + 28 + wob) {
                let u = (x - x0 - wob) as f32 / 28.0;
                let c = if u < 0.3 {
                    st[3]
                } else if u < 0.7 {
                    st[2]
                } else {
                    st[1]
                };
                cv.set(x, y, if rnd(x, y, 103) < 0.08 { shade(c, 0.88) } else { c });
            }
        }
    }
    // lintel: a long block resting in notches cut into the uprights, with a groove along its length
    cv.rect(0, 4, 180, 22, st[2]);
    cv.rect(0, 4, 180, 3, st[3]);
    cv.rect(0, 22, 180, 4, st[1]);
    cv.rect(0, 14, 180, 2, st[0]);
    for i in 0..10 {
        let (x, y) = ((rnd(i, 1, 104) * 170.0) as i32, 8 + (rnd(i, 2, 104) * 120.0) as i32);
        cv.blob(x as f32, y as f32, 6.0, 3.0, &moss, 105 + i as u32, 0.2);
    }
    finish(cv, 90, 134)
}

/// A great war canoe: a long dark hull with a carved, curling prow, a tall stern post with feathers and a row of paddles.
pub(super) fn waka() -> Sprite {
    let mut cv = Cv::new(200, 100);
    let wood = ramp([104, 62, 40]);
    let red = ramp([176, 48, 36]);
    let hull: Vec<(f32, f32)> =
        vec![(24.0, 66.0), (44.0, 84.0), (150.0, 84.0), (180.0, 62.0), (156.0, 72.0), (46.0, 72.0)];
    cv.poly_with(&hull, |_, y| {
        if y < 74 {
            wood[3]
        } else if y < 79 {
            wood[2]
        } else {
            wood[1]
        }
    });
    cv.rect(44, 72, 110, 2, red[2]);
    cv.rect(44, 78, 110, 1, [244, 236, 220]);
    // carved prow curling up and over
    cv.thick(26.0, 66.0, 12.0, 40.0, 5.0, 4.0, wood[2]);
    cv.thick(12.0, 40.0, 24.0, 28.0, 4.0, 3.0, wood[2]);
    cv.ell(26.0, 32.0, 5.0, 5.0, red[2]);
    cv.rect(24.0 as i32, 30, 2, 2, [244, 244, 236]);
    // stern post with a plume of white feathers
    cv.thick(178.0, 62.0, 186.0, 24.0, 4.0, 3.0, wood[2]);
    for i in 0..6 {
        cv.thick(186.0, 26.0, 176.0 + i as f32 * 4.0, 6.0 + (i % 2) as f32 * 4.0, 1.5, 1.0, [244, 244, 236]);
    }
    // paddlers' blades resting along the side
    for i in 0..9 {
        let x = 54 + i * 11;
        cv.thick(x as f32, 62.0, (x + 2) as f32, 88.0, 1.5, 1.5, wood[1]);
        cv.rect(x, 86, 5, 6, wood[3]);
    }
    finish(cv, 100, 80)
}
