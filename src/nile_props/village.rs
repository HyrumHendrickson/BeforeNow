use super::*;

/// A house of the river villages, enterable. `v % 3`: 0 a flat-roofed brick house with an outside stair and a jar on the
/// roof; 1 a two-storey house with a small roof room and a reed awning; 2 a granary of three mud domes with a door in
/// the biggest. The door is in the middle of the south face.
pub fn nile_house(v: u32) -> Sprite {
    let seed = v * 29 + 3;
    let (mud, pl, door, reed) = (mud(), plaster(), cedar(), ramp6([196, 168, 96]));
    let mut s = Sc::new(160, 140, 70, 128);
    match v % 3 {
        0 => {
            s.block((-30.0, 30.0), (0.0, 26.0), (0.0, 38.0), &mud, Skin::Brick, seed);
            s.front(-30.0, 30.0, 32.0, 38.0, 0.0, &pl, Skin::Plaster, 0.62, seed + 1);
            s.door(0.0, 0.0, 0.0, 17.0, 27.0, &mud, &door, [176, 60, 56]);
            for x in [-21.0f32, 21.0] {
                s.window(x, 0.0, 14.0, 6.0, 9.0, &mud, &door);
            }
            // the stair up the east side to the roof
            for k in 0..5 {
                let z = 8.0 + k as f32 * 6.0;
                s.block(
                    (30.0, 36.0),
                    (2.0 + k as f32 * 4.0, 8.0 + k as f32 * 4.0),
                    (0.0, z),
                    &mud,
                    Skin::Brick,
                    seed + 2 + k,
                );
            }
            let (jx, jy) = s.p(14.0, 12.0, 38.0);
            lump(&mut s.cv, jx, jy - 5.0, 4.0, 5.0, &ramp6([190, 104, 70]), seed + 9, 0.04, 0.0, 0.0);
        }
        1 => {
            s.block((-26.0, 26.0), (0.0, 24.0), (0.0, 56.0), &mud, Skin::Brick, seed);
            s.front(-26.0, 26.0, 50.0, 56.0, 0.0, &pl, Skin::Plaster, 0.62, seed + 1);
            s.door(0.0, 0.0, 0.0, 17.0, 27.0, &mud, &door, [176, 60, 56]);
            s.window(0.0, 0.0, 36.0, 7.0, 10.0, &mud, &door);
            s.block((-14.0, 14.0), (6.0, 20.0), (56.0, 76.0), &pl, Skin::Plaster, seed + 2);
            s.door(0.0, 6.0, 56.0, 8.0, 13.0, &pl, &door, [150, 56, 48]);
            // the awning of reeds over the door, on two poles
            s.slope((-18.0, 18.0), (-18.0, 18.0), (-8.0, 26.0), (0.0, 34.0), &reed, Skin::Planks, 0.55, seed + 3);
            for x in [-17.0f32, 17.0] {
                s.block((x - 1.0, x + 1.0), (-8.0, -6.0), (0.0, 26.0), &door, Skin::Planks, seed + 4);
            }
        }
        _ => {
            s.block((-34.0, 34.0), (0.0, 10.0), (0.0, 4.0), &mud, Skin::Brick, seed);
            for (x, d, r, z) in [(-22.0, 22.0, 13.0, 24.0), (24.0, 20.0, 12.0, 22.0)] {
                s.drum(x, d, r, r * 0.4, 0.0, 14.0, &mud, Skin::Plaster, seed + 1);
                s.dome(x, d, 14.0, r, z - 14.0, r * 0.4, &mud, 0, seed + 2);
            }
            s.drum(0.0, 8.0, 22.0, 8.8, 0.0, 22.0, &mud, Skin::Plaster, seed + 3);
            s.dome(0.0, 8.0, 22.0, 22.0, 20.0, 8.8, &mud, 0, seed + 4);
            s.door(0.0, 0.0, 0.0, 15.0, 22.0, &mud, &door, [176, 60, 56]);
        }
    }
    s.finish()
}

/// A device for raising river water. `v % 3`: 0 a shaduf, a pole on a mud pillar with a clay counterweight at one end and
/// a bucket on a rope at the other, over a small trench; 1 two shadufs one above the other; 2 a water wheel with clay
/// pots on a rim, on a brick pier.
pub fn water_lift(v: u32) -> Sprite {
    let seed = v * 9 + 2;
    let mut cv = Cv::new(110, 100);
    let (mud, wood, clay) = (mud(), cedar(), ramp6([190, 104, 70]));
    let shaduf = |cv: &mut Cv, x: f32, y: f32, k: f32| {
        // pillar
        for yy in 0..(40.0 * k) as i32 {
            for px in -4..=4 {
                let l = 0.5 - px as f32 * 0.05 + (rnd(px, yy, seed) - 0.5) * 0.1;
                cv.set(x as i32 + px, y as i32 - yy, mud[tone(l, px, yy, 0.3)]);
            }
        }
        // the pole, tilted, with the weight at the left end and the rope at the right
        let (ax, ay, bx, by) = (x - 24.0 * k, y - 36.0 * k, x + 26.0 * k, y - 46.0 * k);
        cv.thick(ax, ay, bx, by, 2.2, 1.6, wood[4]);
        lump(cv, ax - 1.0, ay + 3.0, 4.0, 4.0, &mud, seed + 1, 0.06, 0.0, 0.1);
        cv.line(bx as i32, by as i32, bx as i32, (by + 20.0 * k) as i32, wood[2]);
        lump(cv, bx, by + 24.0 * k, 3.0, 3.6, &clay, seed + 2, 0.04, 0.0, 0.0);
    };
    match v % 3 {
        0 => {
            shaduf(&mut cv, 50.0, 88.0, 1.0);
            cv.rect(60, 86, 30, 3, [74, 56, 44]);
        }
        1 => {
            shaduf(&mut cv, 42.0, 90.0, 0.8);
            shaduf(&mut cv, 70.0, 62.0, 0.8);
            cv.rect(30, 62, 52, 2, mud[2]);
        }
        _ => {
            cv.rect(30, 70, 50, 18, mud[3]);
            cv.rect(30, 70, 50, 2, mud[5]);
            cv.rect(76, 72, 4, 16, mud[1]);
            // the wheel: a ring of wood with pots on its rim
            let (cx, cy, r) = (55.0, 44.0, 26.0);
            for i in 0..80 {
                let a = i as f32 / 80.0 * TAU;
                let (x, y) = (cx + a.cos() * r, cy + a.sin() * r * 0.96);
                cv.rect(x as i32, y as i32, 2, 2, wood[if a.cos() < 0.0 { 5 } else { 2 }]);
            }
            for k in 0..8 {
                let a = k as f32 / 8.0 * TAU + 0.2;
                cv.line(cx as i32, cy as i32, (cx + a.cos() * r) as i32, (cy + a.sin() * r) as i32, wood[3]);
                lump(
                    &mut cv,
                    cx + a.cos() * (r + 3.0),
                    cy + a.sin() * (r + 3.0),
                    3.0,
                    3.2,
                    &clay,
                    seed + k as u32,
                    0.04,
                    0.0,
                    0.0,
                );
            }
            lump(&mut cv, cx, cy, 3.5, 3.5, &wood, seed, 0.04, 0.0, 0.0);
        }
    }
    cv.rect(20, 90, 70, 1, [74, 56, 44]);
    finish(cv, 55, 90)
}
