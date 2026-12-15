use super::*;

/// A minaret: a tall round tower of marble with two balconies and a domed kiosk on top, standing at (`x`, `d`).
fn minaret(s: &mut Sc, x: f32, d: f32, z0: f32, h: f32, pal: &Pal, seed: u32) {
    s.drum(x, d, 6.5, 2.6, z0, z0 + h, pal, Skin::Polished, seed);
    for f in [0.45, 0.78] {
        let z = z0 + h * f;
        s.drum(x, d, 9.0, 3.6, z, z + 2.5, pal, Skin::Polished, seed + 1);
        s.drum(x, d, 9.4, 3.8, z + 2.5, z + 3.2, &ramp6([200, 196, 188]), Skin::Polished, seed + 2);
    }
    kiosk(s, x, d, z0 + h, 5.0, 9.0, pal, pal, seed + 3);
}

/// A mausoleum. `v % 3`: 0 a white marble tomb on a plinth, with a great pointed iwan, a swelling dome on a drum, four
/// small domed kiosks on the roof and four tall minarets at the corners of the plinth; 1 a tomb of red sandstone
/// inlaid with white marble under a white dome, three arches on its front; 2 a small marble garden tomb with a
/// kiosk on its roof and four short turrets. The door is in the middle of the south face.
pub fn mausoleum(v: u32) -> Sprite {
    let seed = v * 29 + 4;
    let (w, r, b, t, gd) = (marble(), red(), buff(), teak(), gold());
    let mat = [176, 60, 56];
    let mut s = Sc::new(340, 280, 160, 262);
    match v % 3 {
        0 => {
            // the back minarets first, then the plinth, the body and its dome, then the front minarets
            for x in [-88.0, 88.0] {
                minaret(&mut s, x, 40.0, 14.0, 78.0, &w, seed);
            }
            s.block((-98.0, 98.0), (0.0, 50.0), (0.0, 10.0), &b, Skin::Slabs(18.0, 3.0), seed);
            s.block((-90.0, 90.0), (4.0, 46.0), (10.0, 14.0), &w, Skin::Slabs(16.0, 3.0), seed + 1);
            s.steps((-20.0, 20.0), 3, 3.0, 4.0, 10.0, &b, seed + 2);
            s.block((-44.0, 44.0), (12.0, 38.0), (14.0, 66.0), &w, Skin::Polished, seed + 3);
            s.arch_hole(0.0, 12.0, 14.0, 30.0, 48.0, &w, [34, 26, 40], true);
            s.door(0.0, 12.0, 14.0, 18.0, 30.0, &w, &t, mat);
            for x in [-33.0, 33.0] {
                s.arch_hole(x, 12.0, 24.0, 12.0, 24.0, &w, [34, 26, 40], true);
            }
            s.block((-46.0, 46.0), (10.0, 40.0), (66.0, 69.0), &w, Skin::Polished, seed + 4);
            s.drum(0.0, 25.0, 22.0, 8.8, 69.0, 80.0, &w, Skin::Polished, seed + 5);
            let (cx, cy) = s.p(0.0, 25.0, 80.0);
            onion(&mut s.cv, cx, cy, 26.0, 44.0, &w, seed + 6);
            finial(&mut s.cv, cx as i32, (cy - 44.0) as i32);
            for (x, d) in [(-38.0, 16.0), (38.0, 16.0), (-38.0, 34.0), (38.0, 34.0)] {
                kiosk(&mut s, x, d, 69.0, 4.5, 11.0, &w, &w, seed + 7);
            }
            for x in [-88.0, 88.0] {
                minaret(&mut s, x, 8.0, 14.0, 78.0, &w, seed + 8);
            }
        }
        1 => {
            s.block((-100.0, 100.0), (0.0, 64.0), (0.0, 8.0), &b, Skin::Slabs(20.0, 3.0), seed);
            s.block((-92.0, 92.0), (4.0, 60.0), (8.0, 16.0), &r, Skin::Ashlar(16.0, 4.0), seed + 1);
            s.steps((-22.0, 22.0), 3, 3.0, 4.0, 8.0, &b, seed + 2);
            s.block((-58.0, 58.0), (14.0, 50.0), (16.0, 62.0), &r, Skin::Ashlar(14.0, 4.0), seed + 3);
            s.front(-58.0, 58.0, 54.0, 60.0, 14.0, &w, Skin::Polished, 0.62, seed + 4);
            for x in [-36.0, 0.0, 36.0] {
                s.arch_hole(x, 14.0, 16.0, 20.0, 34.0, &r, [34, 26, 40], true);
            }
            s.door(0.0, 14.0, 16.0, 16.0, 28.0, &w, &t, mat);
            s.block((-60.0, 60.0), (12.0, 52.0), (62.0, 65.0), &w, Skin::Polished, seed + 5);
            s.drum(0.0, 32.0, 24.0, 9.6, 65.0, 74.0, &w, Skin::Polished, seed + 6);
            s.dome(0.0, 32.0, 74.0, 26.0, 34.0, 10.4, &w, 0, seed + 7);
            let (cx, cy) = s.p(0.0, 32.0, 108.0);
            finial(&mut s.cv, cx as i32, cy as i32 + 4);
            for (x, d) in [(-50.0, 20.0), (50.0, 20.0), (-50.0, 44.0), (50.0, 44.0)] {
                kiosk(&mut s, x, d, 65.0, 4.5, 11.0, &w, &w, seed + 8);
            }
        }
        _ => {
            for x in [-52.0, 52.0] {
                s.drum(x, 36.0, 6.0, 2.4, 8.0, 60.0, &w, Skin::Polished, seed);
                kiosk(&mut s, x, 36.0, 60.0, 4.5, 8.0, &w, &w, seed + 1);
            }
            s.block((-60.0, 60.0), (0.0, 46.0), (0.0, 8.0), &b, Skin::Slabs(18.0, 3.0), seed + 2);
            s.steps((-18.0, 18.0), 3, 2.7, 4.0, 8.0, &b, seed + 3);
            s.block((-42.0, 42.0), (8.0, 38.0), (8.0, 52.0), &w, Skin::Polished, seed + 4);
            s.arch_hole(0.0, 8.0, 8.0, 24.0, 40.0, &w, [34, 26, 40], true);
            s.door(0.0, 8.0, 8.0, 17.0, 28.0, &w, &t, mat);
            for x in [-30.0, 30.0] {
                s.arch_hole(x, 8.0, 18.0, 10.0, 20.0, &w, [34, 26, 40], true);
            }
            s.front(-42.0, 42.0, 46.0, 52.0, 8.0, &r, Skin::Polished, 0.55, seed + 5);
            s.block((-44.0, 44.0), (6.0, 40.0), (52.0, 55.0), &w, Skin::Polished, seed + 6);
            kiosk(&mut s, 0.0, 22.0, 55.0, 14.0, 18.0, &w, &w, seed + 7);
            for x in [-52.0, 52.0] {
                s.drum(x, 6.0, 6.0, 2.4, 8.0, 60.0, &w, Skin::Polished, seed + 9);
                kiosk(&mut s, x, 6.0, 60.0, 4.5, 8.0, &w, &w, seed + 10);
            }
            let _ = gd;
        }
    }
    s.finish()
}

/// A gate of red sandstone. `v % 3`: 0 a broad gatehouse with a pointed passage, a band of white marble and a row of
/// five domed kiosks on its roof; 1 a tall gate of stepped wings round a deep iwan; 2 a low garden gateway with an
/// arcaded front and a row of small domes. You walk through it: the passage is open to the ground behind.
pub fn darwaza(v: u32) -> Sprite {
    let seed = v * 21 + 5;
    let (w, r, b) = (marble(), red(), buff());
    let mut s = Sc::new(260, 220, 112, 204);
    match v % 3 {
        0 => {
            s.block((-76.0, 76.0), (0.0, 16.0), (0.0, 74.0), &r, Skin::Ashlar(14.0, 4.0), seed);
            s.front(-76.0, 76.0, 62.0, 68.0, 0.0, &w, Skin::Polished, 0.64, seed + 1);
            s.front(-76.0, 76.0, 0.0, 4.0, 0.0, &b, Skin::Polished, 0.5, seed + 2);
            passage(&mut s, 0.0, 17.0, 50.0, 16.0, &r);
            for x in [-52.0, 52.0] {
                s.arch_hole(x, 0.0, 14.0, 12.0, 30.0, &r, [48, 30, 36], true);
            }
            s.block((-78.0, 78.0), (-2.0, 18.0), (74.0, 78.0), &b, Skin::Polished, seed + 3);
            for x in [-60.0, -30.0, 0.0, 30.0, 60.0] {
                kiosk(&mut s, x, 8.0, 78.0, 5.0, 10.0, &w, &w, seed + 4);
            }
        }
        1 => {
            s.block((-84.0, 84.0), (4.0, 18.0), (0.0, 62.0), &r, Skin::Ashlar(14.0, 4.0), seed);
            s.block((-54.0, 54.0), (0.0, 18.0), (0.0, 100.0), &r, Skin::Ashlar(14.0, 4.0), seed + 1);
            s.front(-54.0, 54.0, 86.0, 92.0, 0.0, &w, Skin::Polished, 0.64, seed + 2);
            passage(&mut s, 0.0, 20.0, 66.0, 18.0, &r);
            s.block((-56.0, 56.0), (-2.0, 20.0), (100.0, 104.0), &b, Skin::Polished, seed + 3);
            for x in [-40.0, 0.0, 40.0] {
                kiosk(&mut s, x, 9.0, 104.0, 5.5, 11.0, &w, &w, seed + 4);
            }
            for x in [-72.0, 72.0] {
                kiosk(&mut s, x, 10.0, 62.0, 5.0, 10.0, &w, &w, seed + 5);
            }
            s.steps((-26.0, 26.0), 3, 3.0, 4.0, 9.0, &b, seed + 6);
        }
        _ => {
            s.block((-88.0, 88.0), (0.0, 14.0), (0.0, 48.0), &b, Skin::Ashlar(16.0, 4.0), seed);
            s.front(-88.0, 88.0, 40.0, 46.0, 0.0, &r, Skin::Polished, 0.55, seed + 1);
            passage(&mut s, 0.0, 14.0, 38.0, 14.0, &b);
            for x in [-62.0, -36.0, 36.0, 62.0] {
                s.arch_hole(x, 0.0, 4.0, 14.0, 28.0, &b, [48, 34, 36], true);
            }
            s.block((-90.0, 90.0), (-2.0, 16.0), (48.0, 51.0), &w, Skin::Polished, seed + 2);
            for (i, x) in [-72.0, -36.0, 0.0, 36.0, 72.0].into_iter().enumerate() {
                s.dome(x, 7.0, 51.0, 9.0, 12.0, 3.6, &w, 0, seed + 3 + i as u32);
                let (cx, cy) = s.p(x, 7.0, 63.0);
                finial(&mut s.cv, cx as i32, cy as i32);
            }
        }
    }
    s.finish()
}

/// A garden pavilion with a dome on pillars. `v % 3`: 0 white marble, 1 red sandstone with a deep eave, 2 a wide
/// pavilion with six pillars and a gilded dome. Open on all sides; you see the sky between the pillars.
pub fn chhatri(v: u32) -> Sprite {
    let seed = v * 17 + 2;
    let (w, r, b, gd) = (marble(), red(), buff(), gold());
    let mut s = Sc::new(120, 120, 52, 104);
    match v % 3 {
        0 => {
            s.block((-18.0, 18.0), (-8.0, 12.0), (0.0, 5.0), &w, Skin::Slabs(8.0, 3.0), seed);
            kiosk(&mut s, 0.0, 2.0, 5.0, 13.0, 24.0, &w, &w, seed + 1);
        }
        1 => {
            s.block((-18.0, 18.0), (-8.0, 12.0), (0.0, 5.0), &b, Skin::Slabs(8.0, 3.0), seed);
            for (x, d) in [(-13.0, -4.0), (13.0, -4.0), (-13.0, 8.0), (13.0, 8.0)] {
                s.column(x, d, 5.0, 28.0, 4, &r, 0, seed);
            }
            s.block((-20.0, 20.0), (-10.0, 14.0), (28.0, 32.0), &r, Skin::Ashlar(8.0, 2.0), seed + 1);
            let (cx, cy) = s.p(0.0, 2.0, 32.0);
            onion(&mut s.cv, cx, cy, 11.0, 18.0, &b, seed + 2);
            finial(&mut s.cv, cx as i32, (cy - 18.0) as i32);
        }
        _ => {
            s.block((-22.0, 22.0), (-8.0, 14.0), (0.0, 5.0), &w, Skin::Slabs(8.0, 3.0), seed);
            for (x, d) in [(-18.0, -5.0), (0.0, -6.0), (18.0, -5.0), (-18.0, 9.0), (0.0, 10.0), (18.0, 9.0)] {
                s.column(x, d, 5.0, 26.0, 3, &w, 0, seed);
            }
            s.block((-24.0, 24.0), (-10.0, 16.0), (26.0, 29.0), &w, Skin::Polished, seed + 1);
            let (cx, cy) = s.p(0.0, 3.0, 29.0);
            onion(&mut s.cv, cx, cy, 15.0, 22.0, &gd, seed + 2);
            finial(&mut s.cv, cx as i32, (cy - 22.0) as i32);
        }
    }
    s.finish()
}
