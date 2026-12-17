use super::*;

/// One stone_head on `s` standing with its foot at (`x`, `d`, `z`): a long torso, a long head with a heavy brow, a long nose,
/// thin lips and a firm chin, and when `knot` a red topknot. `k` scales the height.
pub(super) fn statue(s: &mut Sc, x: f32, d: f32, z: f32, k: f32, knot: bool, pal: &Pal, seed: u32) {
    let dark = ramp6([30, 28, 30]);
    s.block((x - 9.0, x + 9.0), (d, d + 8.0), (z, z + 30.0 * k), pal, Skin::Polished, seed);
    let hz = z + 30.0 * k;
    s.block((x - 8.0, x + 8.0), (d, d + 9.0), (hz, hz + 40.0 * k), pal, Skin::Polished, seed + 1);
    // the brow, over deep eye sockets
    s.block((x - 8.5, x + 8.5), (d - 3.0, d + 1.0), (hz + 26.0 * k, hz + 30.0 * k), pal, Skin::Polished, seed + 2);
    s.front(x - 6.0, x - 1.5, hz + 21.0 * k, hz + 26.0 * k, d - 2.0, &dark, Skin::Plaster, 0.3, seed + 3);
    s.front(x + 1.5, x + 6.0, hz + 21.0 * k, hz + 26.0 * k, d - 2.0, &dark, Skin::Plaster, 0.3, seed + 4);
    // the long nose
    s.block((x - 2.0, x + 2.0), (d - 5.0, d), (hz + 12.0 * k, hz + 26.0 * k), pal, Skin::Polished, seed + 5);
    // the lips and the chin
    s.block((x - 5.0, x + 5.0), (d - 2.0, d), (hz + 8.0 * k, hz + 11.0 * k), pal, Skin::Polished, seed + 6);
    s.block((x - 4.0, x + 4.0), (d - 3.0, d), (hz, hz + 6.0 * k), pal, Skin::Polished, seed + 7);
    // the ears
    for sg in [-1.0f32, 1.0] {
        s.block(
            (x + sg * 8.0 - 1.0, x + sg * 8.0 + 1.0),
            (d + 2.0, d + 6.0),
            (hz + 12.0 * k, hz + 30.0 * k),
            pal,
            Skin::Polished,
            seed + 8,
        );
    }
    if knot {
        s.drum(x, d + 4.0, 7.0, 4.0, hz + 40.0 * k, hz + 48.0 * k, &ramp6([168, 70, 52]), Skin::Plaster, seed + 9);
    }
    // the arms across the belly
    s.front(x - 9.0, x + 9.0, z + 10.0 * k, z + 12.0 * k, d - 0.5, pal, Skin::Polished, 0.3, seed + 10);
}

/// A stone_head. `v % 3`: 0 grey basalt, bare headed; 1 with a red topknot; 2 old and mossy, a little sunk in the ground.
pub fn stone_head(v: u32) -> Sprite {
    let seed = v * 7 + 3;
    let pal = if v % 3 == 2 { ramp6([108, 118, 100]) } else { ramp6([112, 108, 106]) };
    let mut s = Sc::new(70, 150, 35, 138);
    s.block((-12.0, 12.0), (-3.0, 11.0), (0.0, 2.0), &ramp6([150, 150, 140]), Skin::Slabs(8.0, 4.0), seed);
    statue(&mut s, 0.0, 0.0, 2.0 - if v % 3 == 2 { 6.0 } else { 0.0 }, 1.0, v % 3 == 1, &pal, seed);
    s.finish()
}

/// The platform (ahu) of the stone_head: a long wall of fitted basalt with a ramp, and five statues standing on it facing
/// inland. `v % 3`: 0 five bare heads; 1 three with topknots; 2 four, one toppled at the foot of the wall.
pub fn stone_head_row(v: u32) -> Sprite {
    let seed = v * 19 + 4;
    let (pal, wall) = (ramp6([112, 108, 106]), ramp6([98, 98, 102]));
    let mut s = Sc::new(420, 190, 200, 178);
    s.block((-150.0, 150.0), (0.0, 34.0), (0.0, 16.0), &wall, Skin::Ashlar(18.0, 8.0), seed);
    s.block((-152.0, 152.0), (-1.0, 36.0), (16.0, 19.0), &wall, Skin::Polished, seed + 1);
    // the ramp in front
    s.steps((-18.0, 18.0), 3, 5.0, 5.0, 16.0, &ramp6([150, 150, 140]), seed + 2);
    let xs = [-104.0f32, -52.0, 0.0, 52.0, 104.0];
    let n = if v % 3 == 2 { 4 } else { 5 };
    for (i, &x) in xs.iter().enumerate().take(n) {
        let knot = match v % 3 {
            1 => i % 2 == 0,
            _ => false,
        };
        statue(&mut s, x, 8.0, 19.0, 1.0 - 0.08 * ((i % 3) as f32 - 1.0).abs(), knot, &pal, seed + 10 * i as u32);
    }
    s.finish()
}

/// A trilithon of Tonga: two great uprights of coral stone and a lintel set in notches across them. `v % 3`: 0 bare;
/// 1 mossy with ferns growing on the lintel; 2 with a row of carved marks along the lintel. The way between the
/// uprights is open.
pub fn stone_gate(v: u32) -> Sprite {
    let seed = v * 23 + 6;
    let pal = if v % 3 == 1 { ramp6([164, 168, 140]) } else { ramp6([206, 198, 176]) };
    let mut s = Sc::new(220, 190, 110, 176);
    s.block((-94.0, 94.0), (-4.0, 22.0), (0.0, 3.0), &ramp6([150, 150, 134]), Skin::Slabs(18.0, 8.0), seed);
    for (x0, x1) in [(-72.0f32, -48.0f32), (48.0, 72.0)] {
        s.block((x0, x1), (0.0, 14.0), (3.0, 92.0), &pal, Skin::Ashlar(26.0, 22.0), seed + 1);
    }
    s.block((-78.0, 78.0), (-2.0, 16.0), (92.0, 112.0), &pal, Skin::Ashlar(40.0, 20.0), seed + 2);
    match v % 3 {
        1 => {
            for i in 0..6 {
                let (px, py) = s.p(-60.0 + i as f32 * 24.0, 8.0, 114.0);
                for k in 0..4 {
                    let a = -PI * 0.5 + (k as f32 - 1.5) * 0.7;
                    s.cv.line(
                        px as i32,
                        py as i32,
                        (px + a.sin() * 7.0) as i32,
                        (py - a.cos() * 7.0) as i32,
                        [60, 140, 66],
                    );
                }
            }
        }
        2 => {
            for i in 0..8 {
                let x = -62.0 + i as f32 * 17.0;
                s.front(x, x + 7.0, 98.0, 106.0, -2.0, &ramp6([120, 114, 98]), Skin::Plaster, 0.4, seed + 3);
            }
        }
        _ => {}
    }
    s.finish()
}

/// A carved post (pou). `v % 3`: 0 three stacked figures with shell eyes and out-thrust tongues; 1 a squat post with one
/// great head and a koru below; 2 a post topped with a bird and a figure below it.
pub fn carved_pole(v: u32) -> Sprite {
    let seed = v * 11 + 5;
    let wood = if v % 3 == 1 { ramp6([104, 72, 48]) } else { ramp6([158, 54, 42]) };
    let (w, h) = (54, 130);
    let mut cv = Cv::new(w, h);
    let (cx, ground) = (27.0f32, 120.0f32);
    let top = match v % 3 {
        0 => 22.0,
        1 => 62.0,
        _ => 30.0,
    };
    for y in top as i32..ground as i32 {
        for px in cx as i32 - 4..=cx as i32 + 4 {
            let u = (px as f32 + 0.5 - cx) / 4.5;
            let l =
                0.5 + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.38 + (rnd(px, y / 2, seed) - 0.5) * 0.06;
            cv.set(px, y, wood[tone(l, px, y, 0.4)]);
        }
    }
    let face = |cv: &mut Cv, y: f32, r: f32| {
        lump(cv, cx, y, r, r * 1.05, &wood, seed, 0.06, 0.0, 0.0);
        for sg in [-1.0f32, 1.0] {
            let (ex, ey) = (cx + sg * r * 0.45, y - r * 0.2);
            cv.rect(ex as i32 - 1, ey as i32 - 1, 3, 3, [236, 236, 226]);
            cv.set(ex as i32, ey as i32, [24, 24, 24]);
        }
        cv.rect(cx as i32 - 2, (y + r * 0.45) as i32, 5, 2, [30, 20, 20]);
        cv.rect(cx as i32 - 1, (y + r * 0.45) as i32 + 2, 3, 3, [206, 60, 60]);
    };
    match v % 3 {
        0 => {
            for (i, y) in [32.0f32, 62.0, 92.0].into_iter().enumerate() {
                face(&mut cv, y, 7.5 - i as f32 * 0.5);
                koru(&mut cv, cx - 8.0, y + 14.0, 3.0, [236, 224, 190]);
                koru(&mut cv, cx + 8.0, y + 14.0, 3.0, [236, 224, 190]);
            }
        }
        1 => {
            face(&mut cv, 74.0, 11.0);
            koru(&mut cv, cx - 7.0, 98.0, 4.0, [236, 224, 190]);
            koru(&mut cv, cx + 7.0, 98.0, 4.0, [236, 224, 190]);
        }
        _ => {
            face(&mut cv, 66.0, 8.0);
            face(&mut cv, 96.0, 7.0);
            lump(&mut cv, cx, 22.0, 6.0, 5.0, &ramp6([236, 230, 212]), seed, 0.06, 0.0, 0.0);
            cv.poly(&[(cx + 5.0, 21.0), (cx + 12.0, 23.0), (cx + 5.0, 25.0)], [232, 176, 60]);
            cv.set(cx as i32 - 2, 21, [20, 20, 20]);
        }
    }
    cv.rect(cx as i32 - 9, ground as i32, 18, 3, [90, 90, 94]);
    cv.rect(cx as i32 - 7, ground as i32 - 1, 14, 1, [120, 120, 124]);
    finish(cv, cx as i32, ground as i32 + 2)
}
