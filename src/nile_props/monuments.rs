use super::*;

/// A pyramid whose profile is a list of `(height, scale)` stations from the foot (scale 1) to the apex (scale 0). Both
/// visible faces are drawn: the south face lit and the east face in shade, with the courses of blocks showing and a
/// lit edge along the arris.
fn pyramid(s: &mut Sc, hw: f32, depth: f32, profile: &[(f32, f32)], pal: &Pal, cap: Option<&Pal>, seed: u32) {
    let (ox, oy) = (s.ox, s.oy);
    for pair in profile.windows(2) {
        let ((z0, f0), (z1, f1)) = (pair[0], pair[1]);
        let (d0, d1) = ((1.0 - f0) * depth * 0.5, (1.0 - f1) * depth * 0.5);
        let top_cap = cap.is_some() && z1 > profile[profile.len() - 1].0 * 0.86;
        let pl = if top_cap { cap.unwrap_or(pal) } else { pal };
        // the east face
        let e =
            [s.p(hw * f0, d0, z0), s.p(hw * f0, depth - d0, z0), s.p(hw * f1, depth - d1, z1), s.p(hw * f1, d1, z1)];
        s.cv.poly_with(&e, |px, py| {
            let row = ((oy - py as f32) / 3.4).floor() as i32;
            let id = rnd(row, ((px as f32 - ox) / 9.0) as i32, seed + 1);
            let l = 0.26 + (id - 0.5) * 0.06 - if (oy - py as f32) % 3.4 < 1.0 { 0.06 } else { 0.0 };
            pl[tone(l, px, py, 0.3)]
        });
        // the south face
        let f = [s.p(-hw * f0, d0, z0), s.p(hw * f0, d0, z0), s.p(hw * f1, d1, z1), s.p(-hw * f1, d1, z1)];
        s.cv.poly_with(&f, |px, py| {
            let row = ((oy - py as f32) / 3.4).floor() as i32;
            let id = rnd(row, ((px as f32 - ox) / 9.0) as i32, seed);
            let t = ((px as f32 - ox) / (hw * 2.0) + 0.5).clamp(0.0, 1.0);
            let mut l = 0.62 + (id - 0.5) * 0.08 - t * 0.12 - if (oy - py as f32) % 3.4 < 1.0 { 0.07 } else { 0.0 };
            if (px as f32 - ox).abs() < 1.0 + (1.0 - (oy - py as f32) / profile[profile.len() - 1].0.max(1.0)) * 0.0 {
                l += 0.0;
            }
            pl[tone(l, px, py, 0.3)]
        });
    }
    // the lit arris down the south-east corner and the foot line
    let apex = profile[profile.len() - 1];
    let (a, b) = (s.p(hw, 0.0, 0.0), s.p(0.0, depth * 0.5, apex.0));
    s.cv.line(a.0 as i32, a.1 as i32, b.0 as i32, b.1 as i32, pal[4]);
    let (c, d) = (s.p(-hw, 0.0, 0.0), s.p(hw, 0.0, 0.0));
    s.cv.line(c.0 as i32, c.1 as i32, d.0 as i32, d.1 as i32, pal[1]);
}

/// A pyramid. `v % 3`: 0 the great smooth-sided pyramid with a pale cap of casing stone and fallen blocks at its foot,
/// 1 a stepped pyramid of six tiers, 2 a bent pyramid whose slope eases half way up.
pub fn great_pyramid(v: u32) -> Sprite {
    let seed = v * 17 + 4;
    let mut s = Sc::new(300, 220, 140, 206);
    let (ls, gd) = (limestone(), sandstone());
    match v % 3 {
        0 => {
            pyramid(&mut s, 118.0, 84.0, &[(0.0, 1.0), (128.0, 0.0)], &gd, Some(&limestone()), seed);
            for (i, (x, d)) in [(-118.0, 4.0), (-96.0, -6.0), (92.0, -4.0), (122.0, 10.0)].into_iter().enumerate() {
                s.block(
                    (x - 6.0, x + 6.0),
                    (d, d + 7.0),
                    (0.0, 4.0 + (i % 2) as f32 * 2.0),
                    &gd,
                    Skin::Ashlar(6.0, 3.0),
                    seed + i as u32,
                );
            }
        }
        1 => {
            let hw = [100.0f32, 86.0, 72.0, 58.0, 44.0, 30.0];
            for (k, &w) in hw.iter().enumerate() {
                let (z, dd) = (k as f32 * 20.0, (hw[0] - w) * 0.35);
                s.block((-w, w), (dd, 84.0 - dd), (z, z + 20.0), &ls, Skin::Ashlar(10.0, 4.0), seed + k as u32);
            }
        }
        _ => {
            pyramid(&mut s, 112.0, 80.0, &[(0.0, 1.0), (70.0, 0.52), (108.0, 0.0)], &gd, None, seed);
        }
    }
    s.finish()
}

/// A sphinx. `v % 2`: 0 the great sphinx, a lion couchant with a king's head in the striped headcloth, its forepaws
/// stretched towards you; 1 a ram-headed sphinx of an avenue, smaller, with a little statue of the king between its
/// forepaws. Carved from golden stone, lit on the left.
pub fn androsphinx(v: u32) -> Sprite {
    let seed = v * 23 + 6;
    let (gd, ls) = (sandstone(), limestone());
    let mut s = Sc::new(190, 170, 70, 158);
    let k = if v % 2 == 0 { 1.0 } else { 0.78 };
    // the plinth, a low platform just wider than the beast
    s.block((-24.0 * k, 24.0 * k), (-8.0, 46.0 * k), (-0.0, 3.0), &ls, Skin::Slabs(16.0, 6.0), seed + 7);
    // the body runs back (north) from the paws; heights are generous so the lion reads from the side-on view
    s.block((-15.0 * k, 15.0 * k), (14.0 * k, 38.0 * k), (0.0, 30.0 * k), &gd, Skin::Ashlar(9.0, 5.0), seed);
    // the haunch, higher and rounder at the back
    s.block((-17.0 * k, 17.0 * k), (28.0 * k, 42.0 * k), (0.0, 38.0 * k), &gd, Skin::Ashlar(9.0, 5.0), seed + 1);
    s.block((-12.0 * k, 12.0 * k), (32.0 * k, 40.0 * k), (38.0 * k, 41.0 * k), &gd, Skin::Polished, seed + 8);
    // the forelegs stretched out front
    for x in [-11.0f32, 3.0] {
        s.block((x * k, (x + 8.0) * k), (-2.0 * k, 16.0 * k), (0.0, 10.0 * k), &gd, Skin::Ashlar(7.0, 4.0), seed + 2);
    }
    // the chest and the neck rise to the head
    s.block((-13.0 * k, 13.0 * k), (8.0 * k, 20.0 * k), (10.0 * k, 36.0 * k), &gd, Skin::Ashlar(9.0, 5.0), seed + 3);
    let (hz, hk) = (36.0 * k, 28.0 * k);
    s.block((-8.0 * k, 8.0 * k), (8.0 * k, 18.0 * k), (hz, hz + hk), &gd, Skin::Polished, seed + 4);
    s.block(
        (-13.0 * k, 13.0 * k),
        (11.0 * k, 21.0 * k),
        (hz + 5.0 * k, hz + hk - 2.0 * k),
        &gd,
        Skin::Polished,
        seed + 5,
    );
    let stripe = ramp6([52, 98, 176]);
    for i in 0..5 {
        let z = hz + 7.0 * k + i as f32 * 3.4 * k;
        s.front(-12.9 * k, -8.1 * k, z, z + 1.3 * k, 11.0 * k, &stripe, Skin::Polished, 0.5, seed);
        s.front(8.1 * k, 12.9 * k, z, z + 1.3 * k, 11.0 * k, &stripe, Skin::Polished, 0.5, seed);
    }
    // the face: eyes, a nose shadow and a mouth line
    let (fx, fy) = s.p(0.0, 8.0 * k, hz + hk * 0.55);
    let (fx, fy) = (fx as i32, fy as i32);
    s.cv.rect(fx - 5, fy - 1, 2, 2, [60, 40, 36]);
    s.cv.rect(fx + 3, fy - 1, 2, 2, [60, 40, 36]);
    s.cv.rect(fx, fy, 2, 4, gd[2]);
    s.cv.rect(fx - 3, fy + 6, 7, 1, gd[1]);
    if v % 2 == 1 {
        // the ram's horns curl at each side of the head
        for sx in [-1.0f32, 1.0] {
            let (hx, hy) = s.p(sx * 11.0 * k, 14.0 * k, hz + hk * 0.5);
            lump(&mut s.cv, hx, hy, 3.5, 4.5, &gd, seed + 8, 0.1, 0.0, 0.0);
        }
        s.block((-3.0, 3.0), (-8.0, -2.0), (0.0, 10.0), &ls, Skin::Polished, seed + 6);
    }
    s.finish()
}

/// An obelisk. `v % 3`: 0 one shaft of rose granite with a gilded tip, 1 a pair on a shared base, 2 a limestone
/// shaft with a shorter tip on three steps. The four faces are carved with columns of signs.
pub fn needle(v: u32) -> Sprite {
    let seed = v * 11 + 3;
    let (gr, ls, gd) = (granite(), limestone(), gold());
    let mut s = Sc::new(150, 190, 60, 178);
    let one = |s: &mut Sc, x: f32, h: f32, pal: &Pal, seed: u32| {
        s.frustum((8.0, 5.4), (-4.0, 4.0), (6.0, h), pal, Skin::Polished, seed);
        s.frustum((5.4, 0.8), (-2.0, 2.0), (h, h + 11.0), &gd, Skin::Polished, seed + 1);
        let (cx, _) = s.p(x, 0.0, 0.0);
        // columns of signs, a pale chisel line each
        for c in [-3.0f32, 0.0, 3.0] {
            for z in (10..h as i32 - 6).step_by(4) {
                if rnd(z, c as i32, seed) < 0.7 {
                    let (px, py) = s.p(x + c, -4.0, z as f32);
                    s.cv.rect(px as i32, py as i32, 1, 2, shade(pal[3], 1.18));
                }
            }
        }
        let _ = cx;
    };
    match v % 3 {
        0 => {
            s.block((-13.0, 13.0), (-8.0, 8.0), (0.0, 6.0), &ls, Skin::Slabs(8.0, 4.0), seed);
            one(&mut s, 0.0, 120.0, &gr, seed + 2);
        }
        1 => {
            s.block((-34.0, 34.0), (-8.0, 8.0), (0.0, 6.0), &ls, Skin::Slabs(8.0, 4.0), seed);
            for (x, h) in [(-18.0, 112.0), (18.0, 104.0)] {
                s.ox += x;
                one(&mut s, 0.0, h, &gr, seed + 2);
                s.ox -= x;
            }
        }
        _ => {
            for k in 0..3 {
                let w = 20.0 - k as f32 * 3.0;
                s.block(
                    (-w, w),
                    (-w * 0.5, w * 0.5),
                    (k as f32 * 3.0, k as f32 * 3.0 + 3.0),
                    &ls,
                    Skin::Slabs(8.0, 4.0),
                    seed + k,
                );
            }
            s.frustum((8.0, 5.6), (-4.0, 4.0), (9.0, 96.0), &ls, Skin::Polished, seed + 4);
            s.frustum((5.6, 0.8), (-2.0, 2.0), (96.0, 106.0), &gd, Skin::Polished, seed + 5);
        }
    }
    s.finish()
}

/// A colossus. `v % 3`: 0 a seated king on a throne block, hands on his knees, in the striped headcloth and the short
/// kilt; 1 a standing king with his left foot forward, arms at his sides, the double crown on his head; 2 a falcon of
/// Horus on a plinth, wings folded, the double crown above it. Sandstone, carved in large planes.
pub fn colossus(v: u32) -> Sprite {
    let seed = v * 31 + 2;
    let (gd, ls, cl) = (sandstone(), limestone(), lapis());
    let mut s = Sc::new(150, 190, 62, 178);
    let face = |s: &mut Sc, x: f32, d: f32, z: f32| {
        let (fx, fy) = s.p(x, d, z);
        let (fx, fy) = (fx as i32, fy as i32);
        s.cv.rect(fx - 3, fy, 2, 1, [60, 40, 36]);
        s.cv.rect(fx + 2, fy, 2, 1, [60, 40, 36]);
        s.cv.rect(fx, fy + 1, 1, 2, gd[2]);
        s.cv.rect(fx - 2, fy + 4, 5, 1, gd[1]);
    };
    match v % 3 {
        0 => {
            s.block((-22.0, 22.0), (-2.0, 34.0), (0.0, 34.0), &gd, Skin::Ashlar(11.0, 6.0), seed);
            // the legs forward of the throne, the torso and the arms on the knees
            s.block((-18.0, -4.0), (-8.0, 10.0), (14.0, 28.0), &gd, Skin::Ashlar(9.0, 6.0), seed + 1);
            s.block((4.0, 18.0), (-8.0, 10.0), (14.0, 28.0), &gd, Skin::Ashlar(9.0, 6.0), seed + 2);
            s.block((-14.0, 14.0), (6.0, 26.0), (34.0, 70.0), &gd, Skin::Polished, seed + 3);
            for x in [-18.0f32, 14.0] {
                s.block((x, x + 5.0), (-6.0, 8.0), (28.0, 33.0), &gd, Skin::Polished, seed + 4);
            }
            s.block((-8.0, 8.0), (10.0, 22.0), (70.0, 92.0), &gd, Skin::Polished, seed + 5);
            s.block((-13.0, 13.0), (14.0, 26.0), (74.0, 90.0), &gd, Skin::Polished, seed + 6);
            for i in 0..4 {
                let z = 76.0 + i as f32 * 3.4;
                s.front(-12.9, -8.1, z, z + 1.2, 14.0, &cl, Skin::Polished, 0.5, seed);
                s.front(8.1, 12.9, z, z + 1.2, 14.0, &cl, Skin::Polished, 0.5, seed);
            }
            face(&mut s, 0.0, 10.0, 84.0);
        }
        1 => {
            s.block((-14.0, 14.0), (-4.0, 18.0), (0.0, 6.0), &ls, Skin::Slabs(8.0, 4.0), seed);
            s.block((-10.0, -1.0), (0.0, 12.0), (6.0, 40.0), &gd, Skin::Ashlar(9.0, 6.0), seed + 1);
            s.block((1.0, 10.0), (4.0, 14.0), (6.0, 40.0), &gd, Skin::Ashlar(9.0, 6.0), seed + 2);
            s.block((-11.0, 11.0), (3.0, 15.0), (40.0, 80.0), &gd, Skin::Polished, seed + 3);
            s.block((-6.0, 6.0), (5.0, 13.0), (80.0, 94.0), &gd, Skin::Polished, seed + 4);
            s.block((-6.0, 6.0), (6.0, 12.0), (94.0, 104.0), &ls, Skin::Polished, seed + 5);
            s.block((-3.0, 3.0), (7.0, 11.0), (104.0, 112.0), &vermilion(), Skin::Polished, seed + 6);
            for x in [-15.0f32, 11.0] {
                s.block((x, x + 4.0), (4.0, 12.0), (44.0, 76.0), &gd, Skin::Polished, seed + 7);
            }
            face(&mut s, 0.0, 5.0, 88.0);
        }
        _ => {
            s.block((-18.0, 18.0), (-4.0, 16.0), (0.0, 10.0), &ls, Skin::Slabs(8.0, 4.0), seed);
            s.block((-10.0, 10.0), (0.0, 12.0), (10.0, 58.0), &gd, Skin::Polished, seed + 1);
            s.block((-7.0, 7.0), (2.0, 10.0), (58.0, 74.0), &gd, Skin::Polished, seed + 2);
            s.block((-10.0, 10.0), (0.0, 12.0), (58.0, 64.0), &cl, Skin::Polished, seed + 3);
            let (hx, hy) = s.p(0.0, 4.0, 76.0);
            lump(&mut s.cv, hx, hy - 6.0, 6.5, 6.5, &gd, seed + 4, 0.05, 0.05, 0.0);
            s.cv.thick(hx + 3.0, hy - 6.0, hx + 11.0, hy - 4.0, 3.0, 1.0, gd[4]);
            s.cv.rect(hx as i32 - 1, hy as i32 - 14, 4, 6, vermilion()[4]);
            s.cv.set(hx as i32 + 1, hy as i32 - 8, [20, 16, 20]);
        }
    }
    let _ = (PI, TAU, mix([0, 0, 0], [1, 1, 1], 0.0), vnoise(0.0, 0.0, 0), Cv::new(1, 1));
    s.finish()
}
