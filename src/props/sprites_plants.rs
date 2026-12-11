use super::*;

/// A standing trunk that widens a little at the roots; left side lit, right side shaded.
pub(super) fn trunk(cv: &mut Cv, cx: i32, y0: i32, y1: i32, w: i32, pal: &[Rgb; 4]) {
    for y in y0..y1 {
        let t = (y - y0) as f32 / (y1 - y0).max(1) as f32;
        let ww = w + (t * t * 4.0) as i32;
        let x0 = cx - ww / 2;
        for x in x0..x0 + ww {
            let u = (x - x0) as f32 / ww as f32;
            let bark = rnd(x, y / 2, 5) < 0.18;
            let tone: usize = if u < 0.3 {
                3
            } else if u < 0.62 {
                2
            } else if u < 0.88 {
                1
            } else {
                0
            };
            cv.set(x, y, pal[if bark { tone.saturating_sub(1) } else { tone }]);
        }
    }
}

/// Courses of blocks with mortar lines and a little variation between the blocks.
pub(super) fn blocks(cv: &mut Cv, x: i32, y: i32, w: i32, h: i32, course: i32, bw: i32, pal: &[Rgb; 4], seed: u32) {
    for yy in 0..h {
        let row = yy / course;
        let off = if row % 2 == 0 { 0 } else { bw / 2 };
        for xx in 0..w {
            let bx = (xx + off) % bw;
            let id = hash((xx + off) / bw, row, seed);
            let mut c = pal[2];
            let v = (id % 3) as i32;
            if v == 0 {
                c = pal[3];
            } else if v == 1 && id % 7 < 2 {
                c = pal[1];
            }
            if yy % course == course - 1 || bx == bw - 1 {
                c = pal[1];
            } else if yy % course == 0 {
                c = pal[3];
            }
            cv.set(x + xx, y + yy, c);
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// trees and plants
// ---------------------------------------------------------------------------------------------------------------

pub(super) fn pine(seed: u32, snow: bool, col: [u8; 3]) -> Sprite {
    let mut cv = Cv::new(60, 96);
    let (cx, base) = (30, 90);
    let pal = ramp(col);
    let bk = ramp([88, 60, 40]);
    trunk(&mut cv, cx, base - 12, base, 5, &bk);
    let tiers = 5;
    for t in 0..tiers {
        let y0 = 4 + t * 14;
        let h = 22 + t * 2;
        let hw = 7.0 + t as f32 * 4.6 + rnd(t, 0, seed) * 1.5;
        for y in 0..h {
            let k = y as f32 / h as f32;
            let w = hw * (0.18 + 0.82 * k);
            let edge = if (y / 3) % 2 == 0 { 0.0 } else { 1.2 };
            let w = w + edge * k;
            for x in (cx as f32 - w).round() as i32..=(cx as f32 + w).round() as i32 {
                let u = (x as f32 - cx as f32) / w.max(1.0);
                let seam = u + dither(x, y + y0) * 0.25;
                let mut tone: usize = if seam < -0.25 {
                    3
                } else if seam < 0.2 {
                    2
                } else if seam < 0.7 {
                    1
                } else {
                    0
                };
                if y > h - 4 {
                    tone = tone.saturating_sub(1);
                }
                let mut c = pal[tone];
                if snow && k < 0.4 + 0.15 * rnd(x, t, seed) && u < 0.55 {
                    c = if u < 0.1 { [244, 248, 255] } else { [196, 212, 238] };
                }
                cv.set(x, y0 + y, c);
            }
        }
    }
    finish(cv, cx, base)
}

pub(super) fn palm(seed: u32) -> Sprite {
    let mut cv = Cv::new(96, 104);
    let (bx, by) = (44, 98);
    let lean = (rnd(1, 1, seed) - 0.5) * 16.0;
    let (tx, ty) = (bx as f32 + lean + 6.0, 34.0);
    let bk = ramp([150, 112, 70]);
    // trunk with ring marks
    let n = 60;
    for i in 0..=n {
        let k = i as f32 / n as f32;
        let x = bx as f32 + (tx - bx as f32) * k + (k * (1.0 - k)) * 8.0;
        let y = by as f32 + (ty - by as f32) * k;
        let w = 7.0 - 2.5 * k;
        for xx in (x - w / 2.0).round() as i32..=(x + w / 2.0).round() as i32 {
            let u = (xx as f32 - (x - w / 2.0)) / w.max(1.0);
            let ring = (y as i32 / 4) % 2 == 0;
            let t: usize = if u < 0.35 {
                3
            } else if u < 0.7 {
                2
            } else {
                1
            };
            cv.set(xx, y as i32, bk[if ring { t } else { t.saturating_sub(1).max(1) }]);
        }
    }
    let gp = ramp([60, 138, 62]);
    // fronds: each a drooping arc of leaflets
    for f in 0..8 {
        let a = f as f32 / 8.0 * std::f32::consts::TAU + rnd(f, 2, seed);
        let (dx, dy) = (a.cos(), a.sin() * 0.45);
        let len = 30.0 + rnd(f, 3, seed) * 8.0;
        let steps = 22;
        let (mut px, mut py) = (tx, ty);
        for i in 0..steps {
            let k = i as f32 / steps as f32;
            let nx = tx + dx * len * k;
            let ny = ty + dy * len * k + 22.0 * k * k - 4.0 * (k * std::f32::consts::PI).sin();
            cv.thick(px, py, nx, ny, 2.6 * (1.0 - k) + 1.0, 2.6 * (1.0 - k) + 1.0, gp[if dy > 0.0 { 2 } else { 3 }]);
            if i % 2 == 0 && i > 2 {
                // leaflets hang off both sides
                cv.thick(nx, ny, nx - dy.signum() * 2.0 + dx * 2.0, ny + 5.0 * (1.0 - k) + 2.0, 1.2, 1.0, gp[1]);
                cv.thick(nx, ny, nx + dx * 2.0, ny - 2.0, 1.2, 1.0, gp[3]);
            }
            px = nx;
            py = ny;
        }
    }
    // dates
    cv.ell(tx - 2.0, ty + 3.0, 2.2, 2.2, [170, 98, 40]);
    cv.ell(tx + 2.0, ty + 4.0, 2.2, 2.2, [150, 84, 34]);
    finish(cv, bx, by)
}

pub(super) fn cypress(seed: u32) -> Sprite {
    let mut cv = Cv::new(40, 100);
    let (cx, base) = (20, 94);
    let pal = ramp([40, 88, 56]);
    trunk(&mut cv, cx, base - 8, base, 4, &ramp([92, 64, 44]));
    let h = 40.0 + rnd(1, 1, seed) * 6.0;
    cv.blob(cx as f32, base as f32 - h - 4.0, 9.5, h, &pal, seed, 0.1);
    cv.leaves(cx as f32, base as f32 - h - 4.0, 9.0, h, &pal, 60, seed);
    finish(cv, cx, base)
}

pub(super) fn olive(seed: u32) -> Sprite {
    let mut cv = Cv::new(80, 70);
    let (cx, base) = (40, 64);
    let bk = ramp([112, 92, 76]);
    // gnarled, forked trunk
    cv.thick(cx as f32, base as f32, cx as f32 - 4.0, base as f32 - 18.0, 8.0, 6.0, bk[2]);
    cv.thick(cx as f32 - 4.0, base as f32 - 16.0, cx as f32 - 12.0, base as f32 - 30.0, 5.0, 3.0, bk[1]);
    cv.thick(cx as f32 - 3.0, base as f32 - 16.0, cx as f32 + 9.0, base as f32 - 30.0, 5.0, 3.0, bk[2]);
    cv.thick(cx as f32 - 5.0, base as f32 - 10.0, cx as f32 - 5.0, base as f32 - 2.0, 3.0, 3.0, bk[3]);
    let pal = ramp([128, 150, 100]);
    for (i, (dx, dy, rx, ry)) in [
        (-18.0, 6.0, 15.0, 10.0),
        (18.0, 7.0, 15.0, 10.0),
        (0.0, 0.0, 19.0, 12.0),
        (-8.0, 9.0, 16.0, 9.0),
        (10.0, 10.0, 15.0, 9.0),
    ]
    .iter()
    .enumerate()
    {
        cv.blob(cx as f32 + dx, 24.0 + dy, *rx, *ry, &pal, seed + i as u32 * 11, 0.16);
    }
    cv.leaves(cx as f32, 28.0, 30.0, 16.0, &pal, 46, seed);
    // a few dark olives
    for i in 0..5 {
        cv.set(cx - 18 + (rnd(i, 4, seed) * 36.0) as i32, 22 + (rnd(i, 5, seed) * 16.0) as i32, [54, 56, 40]);
    }
    finish(cv, cx, base)
}

pub(super) fn bamboo(seed: u32) -> Sprite {
    let mut cv = Cv::new(48, 100);
    let (cx, base) = (24, 94);
    let pal = ramp([112, 168, 70]);
    for i in 0..5 {
        let x = cx - 14 + i * 7 + ((rnd(i, 1, seed) - 0.5) * 3.0) as i32;
        let top = 8 + (rnd(i, 2, seed) * 30.0) as i32;
        let lean = (rnd(i, 3, seed) - 0.5) * 6.0;
        let n = base - top;
        for y in 0..n {
            let k = y as f32 / n as f32;
            let xx = x + (lean * (1.0 - k)) as i32;
            let yy = top + y;
            let node = (yy % 14) == 0;
            cv.set(xx, yy, if node { pal[0] } else { pal[3] });
            cv.set(xx + 1, yy, if node { pal[1] } else { pal[2] });
            cv.set(xx + 2, yy, pal[1]);
        }
        // leaf tufts near the top
        let xt = x as f32 + lean;
        for l in 0..4 {
            let yy = top as f32 + 4.0 + l as f32 * 7.0;
            let side = if l % 2 == 0 { -1.0 } else { 1.0 };
            cv.thick(xt + 1.0, yy, xt + 1.0 + side * 9.0, yy + 4.0, 2.0, 1.0, pal[if l % 2 == 0 { 3 } else { 2 }]);
        }
    }
    finish(cv, cx, base)
}

// ---------------------------------------------------------------------------------------------------------------
// rocks
// ---------------------------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------------------------
// egypt
// ---------------------------------------------------------------------------------------------------------------

pub(super) fn jungle(seed: u32) -> Sprite {
    let mut cv = Cv::new(116, 120);
    let (cx, base) = (58, 112);
    let bk = ramp([108, 86, 62]);
    // a tall trunk with buttress roots
    trunk(&mut cv, cx, 56, base - 6, 12, &bk);
    for s in [-1.0f32, 1.0] {
        cv.thick(
            cx as f32 + s * 3.0,
            base as f32 - 22.0,
            cx as f32 + s * 14.0,
            base as f32,
            4.0,
            5.0,
            bk[if s < 0.0 { 3 } else { 1 }],
        );
    }
    let pal = ramp([62, 148, 62]);
    for (i, (dx, dy, rx, ry)) in [
        (-30.0, 14.0, 22.0, 16.0),
        (30.0, 14.0, 22.0, 16.0),
        (0.0, -10.0, 28.0, 20.0),
        (-18.0, -2.0, 24.0, 18.0),
        (18.0, -2.0, 24.0, 18.0),
        (0.0, 8.0, 30.0, 17.0),
    ]
    .iter()
    .enumerate()
    {
        cv.blob(cx as f32 + dx, 42.0 + dy, *rx, *ry, &pal, seed + i as u32 * 5, 0.14);
    }
    cv.leaves(cx as f32, 42.0, 48.0, 28.0, &pal, 110, seed);
    // a few yellow-green highlights and hanging vines
    for i in 0..18 {
        let (x, y) = (22 + (rnd(i, 1, seed) * 72.0) as i32, 22 + (rnd(i, 2, seed) * 40.0) as i32);
        if cv.opaque(x, y) {
            cv.rect(x, y, 2, 1, [150, 200, 84]);
        }
    }
    for i in 0..5 {
        let x = 30 + i * 14 + (rnd(i, 3, seed) * 6.0) as i32;
        let len = 14 + (rnd(i, 4, seed) * 22.0) as i32;
        for y in 0..len {
            cv.set(x + ((y as f32 * 0.4).sin() * 1.5) as i32, 58 + y, pal[if y % 3 == 0 { 3 } else { 1 }]);
        }
    }
    finish(cv, cx, base)
}

// ---------------------------------------------------------------------------------------------------------------
// celts and more vikings
// ---------------------------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------------------------
// romans and greeks, more
// ---------------------------------------------------------------------------------------------------------------

pub(super) fn reeds(v: u32) -> Sprite {
    let mut cv = Cv::new(48, 64);
    for i in 0..22 {
        let x = 6 + (rnd(i, 1, 60 + v) * 36.0) as i32;
        let h = 26 + (rnd(i, 2, 60 + v) * 30.0) as i32;
        let lean = ((rnd(i, 3, 60 + v) - 0.5) * 8.0) as i32;
        let c = if i % 3 == 0 { [140, 168, 80] } else { [94, 140, 70] };
        cv.line(x, 60, x + lean, 60 - h, c);
        cv.line(x + 1, 60, x + lean + 1, 60 - h, shade(c, 0.85));
        if i % 4 == 0 {
            cv.rect(x + lean - 1, 60 - h - 5, 3, 6, [150, 104, 60]);
        }
    }
    finish(cv, 24, 60)
}

/// A ghost gum: a pale, mottled trunk with crooked limbs and loose clumps of grey-green leaves.
pub(super) fn gum(v: u32) -> Sprite {
    let mut cv = Cv::new(104, 120);
    let bark = ramp([222, 214, 192]);
    let leaf = ramp([92, 134, 104]);
    let lean = (v % 3) as f32 * 3.0 - 3.0;
    let top = (52.0 + lean, 56.0);
    cv.thick(52.0, 116.0, top.0, top.1, 7.0, 4.0, bark[2]);
    cv.thick(50.0, 116.0, top.0 - 2.0, top.1, 3.0, 2.0, bark[3]);
    cv.thick(55.0, 116.0, top.0 + 2.0, top.1, 3.0, 2.0, bark[1]);
    for i in 0..12 {
        let (x, y) = (48 + (rnd(i, 1, 90 + v) * 7.0) as i32, 66 + (rnd(i, 2, 90 + v) * 46.0) as i32);
        cv.rect(x, y, 2, 3, if i % 2 == 0 { [208, 168, 138] } else { [176, 168, 148] });
    }
    let limbs = [(20.0, 38.0), (84.0, 34.0), (38.0, 20.0), (68.0, 18.0)];
    for (i, (lx, ly)) in limbs.iter().enumerate() {
        let from = (top.0, top.1 + 4.0 - (i as f32) * 3.0);
        cv.thick(from.0, from.1, *lx, *ly, 3.0, 2.0, bark[2]);
    }
    for (i, (lx, ly)) in limbs.iter().enumerate() {
        cv.blob(*lx, *ly + 2.0, 16.0, 8.0, &leaf, 100 + v + i as u32, 0.22);
        cv.blob(*lx - 5.0, *ly + 7.0, 9.0, 5.0, &leaf, 110 + v + i as u32, 0.25);
    }
    cv.blob(top.0, top.1 - 12.0, 18.0, 8.0, &leaf, 120 + v, 0.2);
    finish(cv, 52, 116)
}

/// A termite mound: a rough red spire with ribs.
pub(super) fn termite(v: u32) -> Sprite {
    let mut cv = Cv::new(44, 84);
    let c = ramp([176, 86, 48]);
    let h = 52.0 + (v % 3) as f32 * 8.0;
    let base = 80.0;
    cv.poly_with(
        &[
            (2.0, base),
            (10.0, base - h * 0.55),
            (17.0, base - h),
            (23.0, base - h * 0.85),
            (28.0, base - h * 0.5),
            (42.0, base),
        ],
        |x, y| {
            let streak = (x * 3 + y / 4) % 7;
            if x < 16 {
                c[3]
            } else if x > 28 || streak == 0 {
                c[1]
            } else {
                c[2]
            }
        },
    );
    for i in 0..9 {
        let (x, y) = (8 + (rnd(i, 1, 70 + v) * 28.0) as i32, (base - h * 0.8 + rnd(i, 2, 70 + v) * h * 0.75) as i32);
        if cv.opaque(x, y) {
            cv.rect(x, y, 3, 1, c[0]);
        }
    }
    finish(cv, 22, 80)
}

/// A tussock of spinifex: a dome of stiff spines.
pub(super) fn spinifex(v: u32) -> Sprite {
    let mut cv = Cv::new(44, 30);
    let c = ramp([190, 176, 96]);
    for i in 0..26 {
        let a = -std::f32::consts::PI * (0.08 + 0.84 * (i as f32 / 25.0));
        let len = 12.0 + rnd(i, 1, 40 + v) * 6.0;
        cv.line(22, 26, 22 + (a.cos() * len) as i32, 26 + (a.sin() * len) as i32, c[(i % 3 + 1) as usize]);
    }
    cv.rect(20, 24, 5, 3, c[0]);
    finish(cv, 22, 27)
}

/// A tree fern: a dark fibrous trunk under a wheel of arching fronds.
pub(super) fn tree_fern(v: u32) -> Sprite {
    let mut cv = Cv::new(112, 110);
    let trunk = ramp([84, 62, 44]);
    let g = ramp([46, 138, 66]);
    let h = 44 + (v % 3) as i32 * 8;
    cv.thick(56.0, 106.0, 56.0 + (v % 3) as f32 * 2.0 - 2.0, (106 - h) as f32, 5.0, 4.0, trunk[2]);
    for y in (106 - h..106).step_by(4) {
        cv.rect(52, y, 9, 1, trunk[0]);
    }
    let (cx, cy) = (56.0 + (v % 3) as f32 * 2.0 - 2.0, (106 - h) as f32);
    for k in 0..12 {
        let a = k as f32 / 12.0 * std::f32::consts::TAU;
        let len = 40.0 + rnd(k, 1, 98 + v) * 8.0;
        // each frond rises, then droops: a quadratic curve of short strokes
        let mut prev = (cx, cy);
        for step in 1..=10 {
            let t = step as f32 / 10.0;
            let (x, y) = (cx + a.cos() * len * t, cy + a.sin() * len * 0.5 * t - (t * (1.0 - t)) * 28.0 + t * t * 14.0);
            cv.thick(prev.0, prev.1, x, y, 2.0 - t * 1.0, 1.5, g[if a.cos() < 0.0 { 3 } else { 2 }]);
            // pinnae: little teeth along the frond
            if step % 2 == 0 {
                cv.line(x as i32, y as i32, x as i32 - 2, y as i32 + 3, g[1]);
                cv.line(x as i32, y as i32, x as i32 + 2, y as i32 + 3, g[1]);
            }
            prev = (x, y);
        }
    }
    cv.blob(cx, cy, 6.0, 4.0, &g, 99 + v, 0.1);
    finish(cv, 56, 106)
}

/// A giant kauri: a pale, straight, branchless column with a small dark crown very high up.
pub(super) fn kauri(v: u32) -> Sprite {
    let mut cv = Cv::new(130, 250);
    let bark = ramp([150, 140, 124]);
    let leaf = ramp([58, 112, 64]);
    for y in 40..244 {
        let t = (y - 40) as f32 / 204.0;
        let half = 9.0 + t.powi(8) * 14.0 + (vnoise(y as f32 / 6.0, 1.0, 100 + v) - 0.5) * 2.0;
        for x in (65.0 - half) as i32..(65.0 + half) as i32 {
            let u = (x as f32 - (65.0 - half)) / (half * 2.0);
            let mut c = if u < 0.25 {
                bark[3]
            } else if u < 0.6 {
                bark[2]
            } else if u < 0.85 {
                bark[1]
            } else {
                bark[0]
            };
            if rnd(x, y / 5, 101 + v) < 0.14 {
                c = shade(c, 0.86);
            }
            cv.set(x, y, c);
        }
    }
    // a few stubs and a broad crown
    cv.thick(56.0, 70.0, 34.0, 56.0, 3.0, 2.0, bark[1]);
    cv.thick(74.0, 64.0, 96.0, 50.0, 3.0, 2.0, bark[1]);
    for (dx, dy, rx, ry) in [
        (-30.0, 34.0, 26.0, 14.0),
        (30.0, 30.0, 26.0, 14.0),
        (0.0, 18.0, 34.0, 16.0),
        (-14.0, 8.0, 24.0, 12.0),
        (16.0, 6.0, 24.0, 12.0),
    ] {
        cv.blob(65.0 + dx, 22.0 + dy, rx, ry, &leaf, 102 + v + dx as u32, 0.16);
    }
    finish(cv, 65, 244)
}
