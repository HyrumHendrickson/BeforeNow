use super::*;

/// A gilded banner (a gyaltsen) standing on a corner of a roof: a gold cylinder with a fringe and a finial.
pub(super) fn banner(s: &mut Sc, x: f32, d: f32, z: f32) {
    let g = gold();
    let (cx, cy) = s.p(x, d, z);
    lump(&mut s.cv, cx, cy - 6.0, 3.2, 6.0, &g, 3, 0.04, 0.05, 0.0);
    s.cv.rect(cx as i32 - 3, cy as i32 - 1, 7, 2, maroon()[3]);
    s.cv.set(cx as i32, cy as i32 - 14, g[5]);
    s.cv.rect(cx as i32, cy as i32 - 13, 1, 2, g[4]);
}

/// A band of maroon under a parapet, with a row of gold studs along it.
pub(super) fn band(s: &mut Sc, hw: f32, d: f32, z0: f32, z1: f32, seed: u32) {
    let m = maroon();
    s.front(-hw, hw, z0, z1, d, &m, Skin::Plaster, 0.55, seed);
    let n = (hw / 7.0) as i32;
    for i in -n..=n {
        let (x, y) = s.p(i as f32 * 7.0, d, (z0 + z1) * 0.5);
        s.cv.set(x as i32, y as i32, [234, 190, 80]);
    }
}

/// The ridge ornaments of a gilded roof: a wheel between two deer.
pub(super) fn ridge_wheel(s: &mut Sc, d: f32, z: f32) {
    let g = gold();
    let (cx, cy) = s.p(0.0, d, z);
    lump(&mut s.cv, cx, cy - 5.0, 4.5, 4.5, &g, 5, 0.06, 0.1, 0.0);
    s.cv.rect(cx as i32, cy as i32 - 11, 1, 3, g[5]);
    for sx in [-9.0, 9.0] {
        s.cv.rect(cx as i32 + sx as i32 - 2, cy as i32 - 4, 5, 3, g[4]);
        s.cv.set(cx as i32 + sx as i32 - 1, cy as i32 - 6, g[5]);
        s.cv.set(cx as i32 + sx as i32 + 2, cy as i32 - 5, g[3]);
    }
}

/// A row of windows: tall trapezoids, black with a maroon frame, each with a little awning.
fn windows(s: &mut Sc, xs: &[f32], d: f32, z0: f32, w: f32, h: f32) {
    let (f, sh) = (maroon(), timber());
    for &x in xs {
        s.window(x, d, z0, w, h, &f, &sh);
    }
}

/// A monastery or fort. `v % 3`: 0 the great gompa, three whitewashed tiers rising in steps under a gilded shrine roof,
/// a maroon band under every parapet and banners on the corners; 1 a small temple with a gilded hip roof and a
/// veranda of red posts; 2 a dzong tower with a side wing, a flat roof and a small golden roof on top. The door is in the
/// middle of the south face, with a maroon curtain and steps.
pub fn gompa(v: u32) -> Sprite {
    let seed = v * 31 + 2;
    let (w, m, g, t, st) = (wash(), maroon(), gold(), timber(), granite());
    let mat = [176, 60, 56];
    let mut s = Sc::new(300, 230, 132, 214);
    match v % 3 {
        0 => {
            s.frustum((102.0, 94.0), (0.0, 44.0), (0.0, 46.0), &w, Skin::Plaster, seed);
            s.steps((-12.0, 12.0), 2, 3.0, 4.0, 6.0, &st, seed);
            windows(&mut s, &[-76.0, -52.0, 52.0, 76.0], 0.0, 22.0, 9.0, 14.0);
            s.door(0.0, 0.0, 0.0, 22.0, 32.0, &m, &t, mat);
            band(&mut s, 94.0, 0.0, 38.0, 46.0, seed);
            s.frustum((72.0, 66.0), (8.0, 38.0), (46.0, 88.0), &w, Skin::Plaster, seed + 1);
            windows(&mut s, &[-46.0, -20.0, 20.0, 46.0], 8.0, 60.0, 9.0, 14.0);
            band(&mut s, 66.0, 8.0, 80.0, 88.0, seed + 2);
            s.frustum((40.0, 36.0), (14.0, 34.0), (88.0, 122.0), &w, Skin::Plaster, seed + 3);
            s.window(0.0, 14.0, 100.0, 12.0, 14.0, &m, &t);
            band(&mut s, 36.0, 14.0, 114.0, 122.0, seed + 4);
            s.hip((-40.0, 40.0), (10.0, 38.0), 122.0, 22.0, 8.0, &g, seed + 5);
            ridge_wheel(&mut s, 24.0, 144.0);
            for (x, d, z) in [(-92.0, 8.0, 46.0), (92.0, 8.0, 46.0), (-60.0, 14.0, 88.0), (60.0, 14.0, 88.0)] {
                banner(&mut s, x, d, z);
            }
        }
        1 => {
            s.frustum((58.0, 54.0), (0.0, 36.0), (0.0, 38.0), &w, Skin::Plaster, seed);
            band(&mut s, 54.0, 0.0, 30.0, 38.0, seed);
            // the veranda: a dark recess with four red posts and the door
            s.front(-40.0, 40.0, 4.0, 28.0, 0.0, &w, Skin::Plaster, 0.30, seed);
            s.door(0.0, 0.0, 0.0, 20.0, 28.0, &m, &t, mat);
            for x in [-38.0, -18.0, 18.0, 38.0] {
                s.column(x, -2.0, 0.0, 29.0, 4, &m, 0, seed);
            }
            s.block((-46.0, 46.0), (-4.0, 0.0), (28.0, 31.0), &m, Skin::Plaster, seed + 1);
            s.steps((-14.0, 14.0), 2, 3.0, 4.0, 6.0, &st, seed);
            s.hip((-58.0, 58.0), (-2.0, 38.0), 38.0, 24.0, 10.0, &g, seed + 2);
            ridge_wheel(&mut s, 18.0, 62.0);
            banner(&mut s, -54.0, 2.0, 38.0);
            banner(&mut s, 54.0, 2.0, 38.0);
        }
        _ => {
            // the tower
            s.frustum((34.0, 26.0), (0.0, 28.0), (0.0, 104.0), &w, Skin::Plaster, seed);
            for z in [34.0, 60.0, 84.0] {
                s.window(0.0, 0.0, z, 7.0, 13.0, &m, &t);
            }
            s.door(0.0, 0.0, 0.0, 20.0, 30.0, &m, &t, mat);
            band(&mut s, 26.0, 0.0, 96.0, 104.0, seed + 1);
            s.hip((-26.0, 26.0), (0.0, 28.0), 104.0, 18.0, 6.0, &g, seed + 2);
            ridge_wheel(&mut s, 14.0, 122.0);
            banner(&mut s, -26.0, 2.0, 104.0);
            banner(&mut s, 26.0, 2.0, 104.0);
            // the wing: a long low block west of the tower, its roof flat under a maroon parapet
            s.block((-96.0, -34.0), (4.0, 30.0), (0.0, 42.0), &w, Skin::Plaster, seed + 3);
            s.front(-96.0, -34.0, 34.0, 42.0, 4.0, &m, Skin::Plaster, 0.55, seed + 4);
            for x in [-84.0, -64.0, -46.0] {
                s.window(x, 4.0, 14.0, 8.0, 13.0, &m, &t);
            }
            banner(&mut s, -96.0, 6.0, 42.0);
        }
    }
    s.finish()
}
