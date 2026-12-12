use super::*;

/// Ochre figures on a rock wall: a hand stencil (a white disc with four finger dots), a kangaroo in outline and a row of
/// dots, painted at the screen point (`x`, `y`). `k` picks which.
fn art(cv: &mut Cv, x: i32, y: i32, k: u32) {
    let (oc, wh) = ([206, 140, 60], [244, 236, 214]);
    match k % 3 {
        0 => {
            for dy in -3..=3i32 {
                for dx in -3..=3i32 {
                    if dx * dx + dy * dy <= 8 {
                        cv.set(x + dx, y + dy, wh);
                    }
                }
            }
            for f in -2..=2 {
                cv.set(x + f, y - 5 + (f * f) / 3, wh);
            }
        }
        1 => {
            cv.rect(x, y, 8, 3, oc);
            cv.rect(x + 7, y - 4, 2, 5, oc);
            cv.rect(x + 8, y - 5, 3, 2, oc);
            cv.line(x, y + 1, x - 6, y + 4, oc);
            cv.rect(x + 2, y + 3, 1, 4, oc);
            cv.rect(x + 5, y + 3, 1, 4, oc);
            cv.set(x + 9, y - 4, [60, 30, 24]);
        }
        _ => {
            for i in 0..6 {
                cv.rect(x + i * 3, y + (i % 2), 1, 1, wh);
                cv.rect(x + i * 3, y + 4 + (i % 2), 1, 1, oc);
            }
        }
    }
}

/// A rock shelter, enterable. `v % 3`: 0 a long sandstone wall with a wide mouth under an overhang, its face painted with
/// hands and animals; 1 a cave under a roof of fallen boulders; 2 a tall narrow cleft in a cliff, the walls close
/// together. The mouth is in the middle of the south face.
pub fn rock_shelter(v: u32) -> Sprite {
    let seed = v * 23 + 5;
    let (rk, dk) = (red_rock(), ramp6([60, 36, 36]));
    let mut s = Sc::new(220, 150, 100, 138);
    match v % 3 {
        0 => {
            s.block((-72.0, 72.0), (0.0, 40.0), (0.0, 72.0), &rk, Skin::Ashlar(26.0, 13.0), seed);
            s.block((-60.0, 60.0), (-8.0, 2.0), (46.0, 54.0), &rk, Skin::Ashlar(26.0, 13.0), seed + 1);
            s.door(0.0, 0.0, 0.0, 34.0, 36.0, &rk, &dk, [200, 140, 70]);
            for (i, (x, z)) in
                [(-52.0f32, 30.0f32), (-40.0, 14.0), (46.0, 32.0), (30.0, 12.0), (-22.0, 52.0), (22.0, 52.0)]
                    .into_iter()
                    .enumerate()
            {
                let (px, py) = s.p(x, 0.0, z);
                art(&mut s.cv, px as i32, py as i32, i as u32);
            }
        }
        1 => {
            s.block((-60.0, 60.0), (0.0, 36.0), (0.0, 36.0), &rk, Skin::Ashlar(22.0, 12.0), seed);
            s.block((-70.0, 20.0), (-4.0, 38.0), (36.0, 62.0), &rk, Skin::Ashlar(30.0, 14.0), seed + 1);
            s.block((6.0, 62.0), (2.0, 34.0), (36.0, 54.0), &rk, Skin::Ashlar(26.0, 12.0), seed + 2);
            s.door(0.0, 0.0, 0.0, 30.0, 30.0, &rk, &dk, [200, 140, 70]);
            for (i, (x, z)) in [(-48.0f32, 20.0f32), (40.0, 22.0), (-30.0, 6.0)].into_iter().enumerate() {
                let (px, py) = s.p(x, 0.0, z);
                art(&mut s.cv, px as i32, py as i32, i as u32 + 1);
            }
        }
        _ => {
            s.block((-70.0, -20.0), (0.0, 46.0), (0.0, 96.0), &rk, Skin::Ashlar(22.0, 12.0), seed);
            s.block((20.0, 70.0), (0.0, 46.0), (0.0, 84.0), &rk, Skin::Ashlar(22.0, 12.0), seed + 1);
            s.block((-22.0, 22.0), (14.0, 46.0), (0.0, 110.0), &rk, Skin::Ashlar(22.0, 12.0), seed + 2);
            s.door(0.0, 14.0, 0.0, 28.0, 54.0, &rk, &dk, [200, 140, 70]);
            for (i, (x, z)) in [(-46.0f32, 44.0f32), (44.0, 40.0), (-44.0, 20.0)].into_iter().enumerate() {
                let (px, py) = s.p(x, 0.0, z);
                art(&mut s.cv, px as i32, py as i32, i as u32);
            }
        }
    }
    s.finish()
}

/// A bark hut, enterable. `v % 3`: 0 a gunyah, sheets of bark leaned together over a frame with a low doorway; 1 a
/// longer hut with a ridge pole and a bark-sheet roof that sweeps nearly to the ground; 2 a dome of bent saplings
/// thatched with grass and bark. The door is in the middle of the south face.
pub fn bark_hut(v: u32) -> Sprite {
    let seed = v * 19 + 3;
    let (bk, wd, th) = (bark(), ramp6([96, 68, 48]), straw());
    let mut s = Sc::new(150, 120, 70, 108);
    match v % 3 {
        0 => {
            s.block((-26.0, 26.0), (0.0, 22.0), (0.0, 12.0), &bk, Skin::Planks, seed);
            s.door(0.0, 0.0, 0.0, 14.0, 16.0, &bk, &wd, [60, 36, 30]);
            s.hip((-26.0, 26.0), (0.0, 22.0), 12.0, 22.0, 4.0, &bk, seed + 1);
        }
        1 => {
            s.block((-38.0, 38.0), (0.0, 28.0), (0.0, 10.0), &bk, Skin::Planks, seed);
            s.door(0.0, 0.0, 0.0, 14.0, 14.0, &bk, &wd, [60, 36, 30]);
            s.hip((-38.0, 38.0), (0.0, 28.0), 10.0, 20.0, 4.0, &bk, seed + 1);
            s.block((-38.0, -35.0), (-2.0, 30.0), (0.0, 34.0), &wd, Skin::Planks, seed + 2);
        }
        _ => {
            s.drum(0.0, 14.0, 30.0, 12.0, 0.0, 10.0, &th, Skin::Plaster, seed);
            s.dome(0.0, 14.0, 10.0, 30.0, 30.0, 12.0, &th, 0, seed + 1);
            s.door(0.0, 2.0, 0.0, 14.0, 16.0, &bk, &wd, [60, 36, 30]);
        }
    }
    s.finish()
}
