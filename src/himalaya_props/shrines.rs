use super::*;

/// The thirteen gold rings of a chorten's spire, narrowing upwards, with a parasol, a crescent and a sun on top.
fn spire(s: &mut Sc, x: f32, d: f32, z: f32, hw: f32, h: f32) {
    let g = gold();
    let n = 13;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let w = hw * (1.0 - t * 0.78);
        let z0 = z + t * h;
        s.block(
            (x - w, x + w),
            (d - w * 0.6, d + w * 0.6),
            (z0, z0 + h / n as f32 + 0.5),
            &g,
            Skin::Polished,
            3 + i as u32,
        );
    }
    let (cx, cy) = s.p(x, d, z + h + 1.0);
    s.cv.rect(cx as i32 - 3, cy as i32 - 2, 7, 2, g[4]);
    lump(&mut s.cv, cx, cy - 6.0, 3.5, 3.5, &g, 4, 0.05, 0.12, 0.0);
    s.cv.rect(cx as i32 - 2, cy as i32 - 12, 5, 1, g[3]);
    s.cv.set(cx as i32, cy as i32 - 14, g[5]);
    s.cv.set(cx as i32 - 1, cy as i32 - 13, g[5]);
    s.cv.set(cx as i32 + 1, cy as i32 - 13, g[5]);
}

/// The eyes of Boudhanath: two painted eyes with a brow, over a small question-mark nose, on every face of the harmika.
fn eyes(s: &mut Sc, hw: f32, d: f32, z: f32) {
    for sx in [-hw * 0.5, hw * 0.5] {
        let (cx, cy) = s.p(sx, d, z);
        let (x, y) = (cx as i32, cy as i32);
        s.cv.rect(x - 3, y - 3, 7, 1, [40, 30, 80]);
        s.cv.rect(x - 3, y - 2, 7, 3, [246, 244, 236]);
        s.cv.rect(x - 1, y - 2, 3, 3, [40, 90, 190]);
        s.cv.set(x, y - 1, [20, 20, 30]);
    }
    let (cx, cy) = s.p(0.0, d, z - 1.0);
    s.cv.rect(cx as i32, cy as i32 - 3, 1, 5, [196, 90, 40]);
}

/// A white chorten with a stepped base, a round vase and a golden spire. `v % 3`: 0 the great stupa with painted eyes on
/// a square harmika over a domed vase; 1 a tall chorten of four steps with a maroon-banded vase and a niche; 2 three
/// small chortens in a row, white, ochre and red. Not enterable.
pub fn chorten(v: u32) -> Sprite {
    let seed = v * 19 + 6;
    let (w, m, st) = (wash(), maroon(), granite());
    let mut s = Sc::new(200, 190, 100, 176);
    match v % 3 {
        0 => {
            for (i, hw) in [44.0, 38.0, 32.0].into_iter().enumerate() {
                s.block(
                    (-hw, hw),
                    (-hw * 0.5, hw * 0.5),
                    (i as f32 * 6.0, i as f32 * 6.0 + 6.0),
                    &w,
                    Skin::Plaster,
                    seed + i as u32,
                );
            }
            s.dome(0.0, 0.0, 18.0, 28.0, 30.0, 11.0, &w, 0, seed + 4);
            s.block((-11.0, 11.0), (-5.0, 5.0), (46.0, 64.0), &w, Skin::Plaster, seed + 5);
            eyes(&mut s, 11.0, -5.0, 56.0);
            spire(&mut s, 0.0, 0.0, 64.0, 9.0, 34.0);
            // a gold collar round the dome's neck
            s.block((-13.0, 13.0), (-6.0, 6.0), (62.0, 65.0), &gold(), Skin::Polished, seed + 6);
        }
        1 => {
            for (i, hw) in [38.0, 32.0, 26.0, 21.0].into_iter().enumerate() {
                s.block(
                    (-hw, hw),
                    (-hw * 0.4, hw * 0.4),
                    (i as f32 * 7.0, i as f32 * 7.0 + 7.0),
                    &w,
                    Skin::Plaster,
                    seed + i as u32,
                );
            }
            s.arch_hole(0.0, -8.4, 0.0, 12.0, 18.0, &w, [40, 28, 36], true);
            s.drum(0.0, 0.0, 17.0, 6.8, 28.0, 52.0, &w, Skin::Plaster, seed + 5);
            s.drum(0.0, 0.0, 17.5, 7.0, 36.0, 40.0, &m, Skin::Plaster, seed + 6);
            s.dome(0.0, 0.0, 52.0, 17.0, 12.0, 6.8, &w, 0, seed + 7);
            s.block((-8.0, 8.0), (-4.0, 4.0), (62.0, 72.0), &gold(), Skin::Polished, seed + 8);
            spire(&mut s, 0.0, 0.0, 72.0, 6.5, 30.0);
        }
        _ => {
            let wash_o = ramp6([226, 192, 130]);
            for (i, (x, pal)) in [(-50.0, &w), (0.0, &wash_o), (50.0, &m)].into_iter().enumerate() {
                for (j, hw) in [18.0, 14.0].into_iter().enumerate() {
                    s.block(
                        (x - hw, x + hw),
                        (-hw * 0.4, hw * 0.4),
                        (j as f32 * 5.0, j as f32 * 5.0 + 5.0),
                        pal,
                        Skin::Plaster,
                        seed + (i * 3 + j) as u32,
                    );
                }
                s.drum(x, 0.0, 10.0, 4.0, 10.0, 28.0, pal, Skin::Plaster, seed + 9 + i as u32);
                s.dome(x, 0.0, 28.0, 10.0, 8.0, 4.0, pal, 0, seed + 12 + i as u32);
                spire(&mut s, x, 0.0, 36.0, 4.0, 18.0);
            }
            let _ = st;
        }
    }
    s.finish()
}

/// A prayer-wheel house, small and enterable. `v % 3`: whitewashed, ochre, red. A gilded finial on a flat roof under a
/// maroon parapet, the door in the middle and, on either side of it, a niche with a row of brass prayer wheels.
pub fn wheel_house(v: u32) -> Sprite {
    let seed = v * 23 + 8;
    let m = maroon();
    let (wall, band_pal) = match v % 3 {
        0 => (wash(), m),
        1 => (ramp6([226, 192, 130]), maroon()),
        _ => (ramp6([156, 56, 48]), gold()),
    };
    let (t, g, st) = (timber(), gold(), granite());
    let mut s = Sc::new(150, 120, 68, 106);
    s.frustum((36.0, 33.0), (0.0, 26.0), (0.0, 38.0), &wall, Skin::Plaster, seed);
    s.front(-33.0, 33.0, 30.0, 38.0, 0.0, &band_pal, Skin::Plaster, 0.55, seed + 1);
    s.door(0.0, 0.0, 0.0, 17.0, 27.0, &m, &t, [176, 60, 56]);
    for side in [-1.0f32, 1.0] {
        s.front(
            side.min(0.0) * 34.0 + side.max(0.0) * 10.0,
            side.min(0.0) * 10.0 + side.max(0.0) * 34.0,
            5.0,
            25.0,
            0.0,
            &t,
            Skin::Plaster,
            0.28,
            seed,
        );
        for k in 0..3 {
            let x = side * (17.0 + k as f32 * 7.0);
            let (cx, cy) = s.p(x, 0.0, 14.0);
            lump(&mut s.cv, cx, cy, 3.2, 6.0, &g, seed + k as u32, 0.03, 0.04, 0.0);
            s.cv.rect(cx as i32 - 1, cy as i32 - 8, 3, 1, g[5]);
            s.cv.set(cx as i32, cy as i32 - 6, m[3]);
        }
    }
    s.steps((-10.0, 10.0), 2, 3.0, 4.0, 6.0, &st, seed);
    s.hip((-12.0, 12.0), (6.0, 20.0), 38.0, 12.0, 5.0, &g, seed + 3);
    s.finish()
}
