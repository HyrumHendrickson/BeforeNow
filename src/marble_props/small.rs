use super::*;

/// A stone pine, the umbrella pine of the Roman campagna. `v % 4` changes the lean, the number of tiers and the shape
/// of the crown; `v / 4` is ignored (the room builder only passes 0..3).
pub fn stone_pine(v: u32) -> Sprite {
    let m = v % 4;
    let seed = v * 7 + 2;
    let mut cv = Cv::new(110, 150);
    let bark = ramp6([160, 96, 62]);
    let moss = ramp6([88, 108, 70]);
    let (leaf_a, leaf_b) = (ramp6([52, 112, 66]), ramp6([66, 128, 70]));
    let cx = 52;
    let lean = [-3.0f32, 2.0, 4.0, -1.0][m as usize];
    let h = [104.0f32, 96.0, 112.0, 90.0][m as usize];
    // the trunk: bare, a little curved, plated bark lit on the left, branching under the crown
    let top = 150.0 - h;
    for y in (top as i32 + 18)..146 {
        let t = (146 - y) as f32 / (h - 18.0);
        let sway = lean * (t * 1.6).powf(1.6);
        let w = 4.2 - t * 1.7 + if y > 136 { (y - 136) as f32 * 0.5 } else { 0.0 };
        let c = cx as f32 + sway;
        for x in (c - w).floor() as i32..=(c + w).ceil() as i32 {
            let u = ((x as f32 + 0.5 - c) / w).clamp(-1.0, 1.0);
            let nz = (1.0 - u * u).max(0.0).sqrt();
            let plate = vnoise(x as f32 * 0.7, y as f32 * 0.22, seed) - 0.5;
            let mut l = 0.40 + facing(u * 0.9, 0.0, nz) * 0.42 + plate * 0.3;
            if (y + (x * 3)) % 7 == 0 {
                l -= 0.14;
            }
            let pal = if (x - cx) > 2 && y > 130 { &moss } else { &bark };
            cv.set(x, y, pal[tone(l, x, y, 0.4)]);
        }
    }
    // branches fanning out of the trunk top, into the crown
    let (bx, by) = (cx as f32 + lean * 2.3, top + 22.0);
    for k in 0..5 {
        let a = -2.5 + k as f32 * 0.5;
        cv.thick(bx, by + 6.0, bx + a.cos() * 20.0 - lean, by - 4.0 - a.sin().abs() * 8.0, 2.4, 1.4, bark[2]);
    }
    // the crown: flat tiers of foliage, each a few lit lumps; the back ones darker, the front ones brighter
    let tiers = [(6.0f32, 34.0f32, 11.0f32), (-2.0, 40.0, 12.0), (-10.0, 30.0, 10.0)];
    for (ti, &(dy, rx, ry)) in tiers.iter().enumerate().take(if m == 3 { 2 } else { 3 }) {
        let cy = by - 10.0 + dy;
        let sx = bx + (ti as f32 - 1.0) * lean * 0.8;
        for k in 0..6 {
            let a = k as f32 / 6.0 * TAU + rnd(k, ti as i32, seed) * 0.6;
            let (lx, ly) = (sx + a.cos() * rx * 0.58, cy + a.sin() * ry * 0.55);
            let pal = if (k + ti as i32) % 2 == 0 { &leaf_a } else { &leaf_b };
            let lift = if a.sin() < 0.0 { -0.12 } else { 0.02 };
            lump(&mut cv, lx, ly, rx * 0.42, ry * 0.74, pal, seed + k as u32 * 3 + ti as u32, 0.18, lift, 0.34);
        }
        lump(&mut cv, sx, cy - 2.0, rx * 0.62, ry * 0.8, &leaf_b, seed + 40 + ti as u32, 0.14, 0.06, 0.32);
    }
    finish(cv, cx, 147)
}

/// A column standing alone on a pedestal. `v % 3`: 0 a tall column with a spiral frieze and a bronze figure on top, 1 an
/// honorary Corinthian column, 2 a column broken off short with a fallen drum beside it.
pub fn forum_column(v: u32) -> Sprite {
    let seed = v * 3 + 8;
    let (mar, bz, tr) = (marble(), bronze(), travertine());
    let mut s = Sc::new(120, 190, 60, 178);
    let pal = if v % 3 == 1 { &tr } else { &mar };
    s.block((-12.0, 12.0), (0.0, 12.0), (0.0, 8.0), pal, Skin::Ashlar(12.0, 4.0), seed);
    s.block((-9.0, 9.0), (1.5, 10.5), (8.0, 30.0), pal, Skin::Polished, seed);
    s.block((-11.0, 11.0), (0.0, 12.0), (30.0, 34.0), pal, Skin::Polished, seed);
    let (cx, y0) = s.p(0.0, 6.0, 34.0);
    match v % 3 {
        0 => {
            let top = y0 as i32 - 96;
            shaft(&mut s.cv, cx as i32, top, y0 as i32 - 2, 14, pal, false, seed);
            // the spiral band of relief climbing the shaft
            for y in top..y0 as i32 - 2 {
                let k = (y - top) as f32 * 0.5;
                let dx = (k.sin() * 6.0) as i32;
                if k.cos() > 0.0 {
                    for t in 0..3 {
                        s.cv.set(cx as i32 + dx, y + t, pal[if dx < 0 { 5 } else { 1 }]);
                    }
                }
            }
            capital(&mut s.cv, cx as i32, top, 14, pal, 0);
            s.cv.rect(cx as i32 - 9, top - 7, 18, 3, pal[4]);
            // a gilded bronze orb on a small stepped plinth, as on the columns of emperors
            s.cv.rect(cx as i32 - 6, top - 10, 12, 3, pal[3]);
            s.cv.rect(cx as i32 - 6, top - 10, 12, 1, pal[5]);
            lump(&mut s.cv, cx, top as f32 - 19.0, 8.0, 8.0, &bz, seed, 0.05, 0.0, 0.0);
            s.cv.rect(cx as i32 - 3, top - 24, 3, 2, bz[5]);
            s.cv.rect(cx as i32, top - 32, 1, 5, bz[4]);
        }
        1 => {
            let top = y0 as i32 - 62;
            shaft(&mut s.cv, cx as i32, top + 11, y0 as i32 - 2, 11, pal, true, seed);
            capital(&mut s.cv, cx as i32, top + 11, 11, pal, 2);
        }
        _ => {
            let top = y0 as i32 - 34;
            shaft(&mut s.cv, cx as i32, top, y0 as i32 - 2, 13, pal, true, seed);
            // the jagged break
            for x in -8i32..8 {
                let j = ((x as f32 * 1.7).sin() * 3.0) as i32 + (x.abs() / 3);
                for y in top - 3..top + j {
                    s.cv.clear(cx as i32 + x, y);
                }
            }
            s.block((16.0, 34.0), (-6.0, 10.0), (0.0, 10.0), pal, Skin::Polished, seed + 4);
        }
    }
    s.finish()
}

/// A statue on a plinth, about 100 pixels tall with its base. `v % 5`: 0 a togate senator holding a scroll, 1 an orator
/// in a himation, 2 the bronze she-wolf over the twins, 3 a winged Victory holding a wreath, 4 a cuirassed emperor.
pub fn forum_statue(v: u32) -> Sprite {
    let m = v % 5;
    let seed = v * 5 + 3;
    let pal = marble();
    let mut s = Sc::new(140, 150, 70, 138);
    let w = if m == 2 { 24.0 } else { 14.0 };
    // a stepped plinth: footing, die with a moulded foot and cap
    s.block((-w - 4.0, w + 4.0), (0.0, 18.0), (0.0, 5.0), &pal, Skin::Slabs(14.0, 5.0), seed);
    s.block((-w, w), (3.0, 15.0), (5.0, 24.0), &pal, Skin::Polished, seed);
    s.block((-w - 2.0, w + 2.0), (2.0, 16.0), (24.0, 28.0), &pal, Skin::Polished, seed + 1);
    let (cx, fy) = s.p(0.0, 9.0, 28.0);
    let (cx, fy) = (cx as i32, fy as i32);
    match m {
        0 => statuary::marble_figure(&mut s.cv, cx, fy, statuary::Dress::Toga, 0.0, &pal),
        1 => statuary::marble_figure(&mut s.cv, cx, fy, statuary::Dress::Himation, 0.25, &pal),
        2 => statuary::she_wolf(&mut s.cv, cx, fy, &bronze()),
        4 => statuary::marble_figure(&mut s.cv, cx, fy, statuary::Dress::Cuirass, -0.2, &pal),
        _ => statuary::marble_figure(&mut s.cv, cx, fy, statuary::Dress::Victory, 0.0, &pal),
    }
    s.finish()
}

/// A milestone beside the road. `v % 3`: 0 a round pillar with a rounded top, 1 a square stele with a pediment, 2 a
/// pillar with a small bronze ball.
pub fn milestone(v: u32) -> Sprite {
    let seed = v * 5 + 1;
    let pal = if v % 2 == 0 { travertine() } else { tufa() };
    let mut s = Sc::new(50, 70, 25, 62);
    s.block((-9.0, 9.0), (0.0, 12.0), (0.0, 5.0), &pal, Skin::Ashlar(10.0, 5.0), seed);
    match v % 3 {
        1 => {
            s.block((-6.0, 6.0), (2.0, 10.0), (5.0, 38.0), &pal, Skin::Polished, seed);
            s.gable_d((-7.0, 7.0), (1.0, 11.0), 38.0, 6.0, &pal, &pal, seed);
        }
        m => {
            let (cx, y0) = s.p(0.0, 6.0, 5.0);
            shaft(&mut s.cv, cx as i32, y0 as i32 - 34, y0 as i32, 11, &pal, false, seed);
            if m == 0 {
                lump(&mut s.cv, cx, y0 - 35.0, 5.6, 4.4, &pal, seed, 0.03, 0.04, 0.0);
            } else {
                lump(&mut s.cv, cx, y0 - 37.0, 3.4, 3.4, &bronze(), seed, 0.03, 0.04, 0.0);
            }
            // the number cut in the shaft
            for i in 0..3 {
                s.cv.rect(cx as i32 - 3 + i * 3, y0 as i32 - 22, 2, 5, pal[1]);
            }
        }
    }
    s.finish()
}

/// A fountain. `v % 4` selects the shape; the spray of `v % 4 == 0` is animated over the picture by `ambient.rs`. 0 a
/// round basin with a tall stem and two scalloped bowls, 1 a nymphaeum: a wall of niches with a basin before it, 2 a
/// low rectangular trough with a lion's-head spout, 3 a round basin with a tall urn.
pub fn forum_fountain(v: u32) -> Sprite {
    let seed = v * 9 + 4;
    let (mar, tr) = (marble(), travertine());
    let water = |u: f32, w: f32, x: i32, y: i32| -> Rgb {
        let r = (u * u + w * w).sqrt();
        let glint = vnoise(x as f32 * 0.5, y as f32 * 0.9, seed) > 0.78;
        let base = mix([86, 188, 196], [44, 128, 170], r);
        if glint { mix(base, [236, 252, 248], 0.55) } else { base }
    };
    let mut s = Sc::new(170, 130, 85, 118);
    match v % 4 {
        0 | 3 => {
            let (rx, ry) = (46.0, 18.0);
            s.drum(0.0, 0.0, rx, ry, 0.0, 9.0, &tr, Skin::Ashlar(14.0, 4.5), seed);
            s.disc(0.0, 2.0, 9.0, rx + 1.0, ry + 0.5, |u, w, x, y| {
                let r = (u * u + w * w).sqrt();
                if r > 0.92 { tr[tone(0.78 - u * 0.12, x, y, 0.2)] } else { water(u, w, x, y) }
            });
            // the stem and its basins, a column of carved stone
            let (cx, cy) = s.p(0.0, ry, 9.0);
            let cy = cy as i32;
            shaft(&mut s.cv, cx as i32, cy - 56, cy - 2, 10, &mar, false, seed);
            if v % 4 == 0 {
                for (z, r) in [(-16.0f32, 20.0f32), (-40.0, 12.0)] {
                    let y = cy as f32 + z;
                    for py in (y - r * 0.5) as i32..=(y + r * 0.45) as i32 {
                        for px in (cx - r) as i32..=(cx + r) as i32 {
                            let (u, w) = ((px as f32 + 0.5 - cx) / r, (py as f32 + 0.5 - y) / (r * 0.46));
                            if u * u + w * w <= 1.0 {
                                let lit = 0.42 + (-u * 0.3 - w * 0.2) + if w > 0.35 { -0.12 } else { 0.0 };
                                s.cv.set(
                                    px,
                                    py,
                                    if w < 0.1 && u * u + w * w < 0.62 {
                                        water(u, w, px, py)
                                    } else {
                                        mar[tone(lit, px, py, 0.3)]
                                    },
                                );
                            }
                        }
                    }
                }
                lump(&mut s.cv, cx, cy as f32 - 58.0, 4.0, 4.0, &mar, seed, 0.03, 0.05, 0.0);
            } else {
                // an urn on the stem, with two handles
                lump(&mut s.cv, cx, cy as f32 - 62.0, 8.0, 11.0, &mar, seed, 0.03, 0.02, 0.0);
                s.cv.rect(cx as i32 - 5, cy - 74, 10, 3, mar[4]);
                s.cv.thick(cx - 8.0, cy as f32 - 66.0, cx - 12.0, cy as f32 - 58.0, 2.0, 1.4, mar[3]);
                s.cv.thick(cx + 8.0, cy as f32 - 66.0, cx + 12.0, cy as f32 - 58.0, 2.0, 1.4, mar[2]);
            }
        }
        1 => {
            // a nymphaeum: a long wall with three niches and a statue in each, a basin along its foot
            s.block((-58.0, 58.0), (14.0, 24.0), (0.0, 56.0), &tr, Skin::Ashlar(16.0, 6.0), seed);
            s.block((-62.0, 62.0), (12.0, 26.0), (54.0, 60.0), &mar, Skin::Polished, seed);
            for x in [-34.0, 0.0, 34.0] {
                s.arch_hole(x, 14.0, 12.0, 18.0, 34.0, &mar, [30, 40, 78], true);
                let (fx, fy) = s.p(x, 16.0, 12.0);
                lump(&mut s.cv, fx, fy - 10.0, 3.6, 8.0, &mar, seed + x as u32, 0.03, 0.04, 0.0);
                lump(&mut s.cv, fx, fy - 22.0, 2.6, 2.6, &mar, seed + 3, 0.03, 0.06, 0.0);
            }
            s.block((-62.0, 62.0), (-6.0, 14.0), (0.0, 9.0), &mar, Skin::Ashlar(16.0, 4.5), seed + 2);
            s.top(-58.0, 58.0, -2.0, 10.0, 9.0, &mar, Skin::Polished, seed);
            let (a, b) = (s.p(-58.0, -2.0, 9.0), s.p(58.0, 10.0, 9.0));
            let pts = [a, (b.0, a.1), b, (a.0, b.1)];
            let _ = pts;
            for k in 0..3 {
                let (x, d) = (-40.0 + k as f32 * 40.0, 8.0);
                let (sx, sy) = s.p(x, d, 9.0);
                s.cv.rect(sx as i32 - 14, sy as i32 - 2, 28, 3, [78, 170, 190]);
                s.cv.rect(sx as i32 - 14, sy as i32 - 2, 28, 1, [200, 240, 238]);
            }
        }
        _ => {
            // a trough fed by a spout, with a stone back wall and a lion's head
            s.block((-30.0, 30.0), (0.0, 22.0), (0.0, 16.0), &tr, Skin::Ashlar(14.0, 5.0), seed);
            s.top(-26.0, 26.0, 4.0, 18.0, 16.0, &tr, Skin::Polished, seed);
            let (c, e) = (s.p(-26.0, 4.0, 15.0), s.p(26.0, 18.0, 15.0));
            s.cv.poly_with(&[(c.0 + 1.0, c.1), (e.0 - 8.0, c.1), (e.0 - 8.0 + 2.0, e.1), (c.0 + 10.0, e.1)], |x, y| {
                water(0.0, 0.0, x, y)
            });
            s.block((-6.0, 6.0), (16.0, 22.0), (16.0, 50.0), &tr, Skin::Ashlar(10.0, 5.0), seed + 2);
            let (hx, hy) = s.p(0.0, 16.0, 36.0);
            lump(&mut s.cv, hx, hy, 5.0, 5.0, &bronze(), seed, 0.1, 0.0, 0.0);
            s.cv.rect(hx as i32 - 2, hy as i32 + 3, 4, 3, [30, 24, 32]);
        }
    }
    s.finish()
}
