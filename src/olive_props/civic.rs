use super::*;

/// A stoa, the long roofed walk of an agora or a sanctuary: a back wall, a row of columns along the front, a shallow
/// roof sloping back from the architrave and an end wall on the east. `v % 3`: 0 a two-storey stoa, Doric columns below
/// and slender Ionic above, with a row of shops behind; 1 a single-storey Doric stoa with projecting wings at both ends;
/// 2 a long low stoa of golden stone whose roof rests on a central row of columns and a back wall of polygonal
/// blocks. Nothing here is a door: the shops are dark bays you cannot enter.
pub fn stoa(v: u32) -> Sprite {
    let seed = v * 19 + 2;
    let (lim, por, rf) = (marble(), poros(), tiles());
    match v % 3 {
        0 => {
            let mut s = Sc::new(330, 190, 150, 164);
            // stylobate, back wall to the first floor, the floor itself, the upper wall
            s.block((-112.0, 112.0), (-3.0, 34.0), (0.0, 4.0), &lim, Skin::Ashlar(24.0, 4.0), seed);
            s.block((-110.0, 110.0), (22.0, 32.0), (4.0, 78.0), &lim, Skin::Ashlar(18.0, 6.0), seed + 1);
            // the dark bays of the shops in the lower back wall, each under a lintel
            for k in 0..9 {
                let x = -92.0 + k as f32 * 22.0;
                let (a, b) = (s.p(x, 22.0, 14.0), s.p(x + 9.0, 22.0, 28.0));
                s.cv.rect(a.0 as i32, b.1 as i32, (b.0 - a.0) as i32, (a.1 - b.1) as i32, [58, 48, 72]);
                s.cv.rect(a.0 as i32, b.1 as i32 - 1, (b.0 - a.0) as i32, 1, lim[5]);
                s.cv.rect(a.0 as i32, a.1 as i32, (b.0 - a.0) as i32, 1, lim[4]);
            }
            // lower Doric colonnade (11 columns), floor slab, upper Ionic colonnade
            for i in 0..11 {
                doric(&mut s, -100.0 + i as f32 * 20.0, 6.0, 4.0, 40.0, 8, &lim, seed + i);
            }
            s.block((-108.0, 108.0), (0.0, 30.0), (40.0, 46.0), &lim, Skin::Polished, seed + 2);
            doric_frieze(&mut s, -106.0, 106.0, 0.0, 40.0, 46.0, 10.0, &lim, seed);
            s.block((-108.0, 108.0), (2.0, 30.0), (46.0, 49.0), &lim, Skin::Polished, seed + 3);
            for i in 0..11 {
                ionic(&mut s, -100.0 + i as f32 * 20.0, 6.0, 49.0, 79.0, 5, &lim, seed + 30 + i);
            }
            // balustrade between the upper columns
            for i in 0..10 {
                let (a, b) =
                    (s.p(-100.0 + i as f32 * 20.0 + 5.0, 6.0, 49.0), s.p(-100.0 + i as f32 * 20.0 + 15.0, 6.0, 55.0));
                s.cv.rect(a.0 as i32, b.1 as i32, (b.0 - a.0) as i32, (a.1 - b.1) as i32, lim[2]);
                s.cv.rect(a.0 as i32, b.1 as i32, (b.0 - a.0) as i32, 1, lim[5]);
            }
            s.block((-110.0, 110.0), (-1.0, 34.0), (79.0, 84.0), &lim, Skin::Polished, seed + 4);
            // the shallow lean-to roof, rising towards the back wall
            s.slope((-112.0, 112.0), (-112.0, 112.0), (-3.0, 82.0), (32.0, 100.0), &rf, Skin::Tile, 0.60, seed);
            s.block((110.0, 114.0), (-3.0, 34.0), (0.0, 80.0), &lim, Skin::Ashlar(18.0, 6.0), seed + 5);
            s.finish()
        }
        1 => {
            let mut s = Sc::new(330, 150, 150, 126);
            s.block((-110.0, 110.0), (-3.0, 38.0), (0.0, 4.0), &lim, Skin::Ashlar(24.0, 4.0), seed);
            s.block((-104.0, 104.0), (24.0, 34.0), (4.0, 52.0), &lim, Skin::Ashlar(18.0, 6.0), seed + 1);
            // the wings: shallow rooms at both ends, each with a pedimented front
            for sd in [-1.0f32, 1.0] {
                let x = sd * 88.0;
                s.block((x - 18.0, x + 18.0), (0.0, 36.0), (4.0, 52.0), &lim, Skin::Ashlar(16.0, 6.0), seed + 2);
                for k in [-1.0f32, 1.0] {
                    let (a, b) = (s.p(x + k * 6.0 - 3.0, 0.0, 14.0), s.p(x + k * 6.0 + 3.0, 0.0, 32.0));
                    s.cv.rect(a.0 as i32, b.1 as i32, (b.0 - a.0) as i32, (a.1 - b.1) as i32, [40, 32, 52]);
                }
                s.block((x - 20.0, x + 20.0), (-1.0, 38.0), (52.0, 56.0), &lim, Skin::Polished, seed + 3);
                roof_d(&mut s, (x - 20.0, x + 20.0), (-1.0, 38.0), 56.0, 11.0, &lim, &rf, seed + 4);
                pediment_group(&mut s, -1.0, x, 20.0, 56.0, 11.0, &lim, seed + 5);
            }
            for i in 0..8 {
                let x = -56.0 + i as f32 * 16.0;
                if x.abs() < 70.0 {
                    doric(&mut s, x, 8.0, 4.0, 46.0, 8, &lim, seed + i);
                }
            }
            s.block((-70.0, 70.0), (2.0, 34.0), (46.0, 52.0), &lim, Skin::Polished, seed + 6);
            doric_frieze(&mut s, -68.0, 68.0, 2.0, 46.0, 52.0, 8.0, &lim, seed);
            s.slope((-72.0, 72.0), (-72.0, 72.0), (-1.0, 52.0), (34.0, 70.0), &rf, Skin::Tile, 0.60, seed);
            s.finish()
        }
        _ => {
            let mut s = Sc::new(310, 130, 140, 108);
            s.block((-100.0, 100.0), (-3.0, 34.0), (0.0, 4.0), &por, Skin::Ashlar(24.0, 4.0), seed);
            s.block((-98.0, 98.0), (26.0, 34.0), (4.0, 46.0), &por, Skin::Ashlar(14.0, 5.0), seed + 1);
            for i in 0..9 {
                doric(&mut s, -88.0 + i as f32 * 22.0, 6.0, 4.0, 40.0, 10, &por, seed + i);
            }
            // a second row of slim columns down the middle bears the ridge
            for i in 0..5 {
                doric(&mut s, -66.0 + i as f32 * 33.0, 18.0, 4.0, 46.0, 6, &por, seed + 10 + i);
            }
            s.block((-100.0, 100.0), (0.0, 34.0), (40.0, 46.0), &por, Skin::Polished, seed + 2);
            let r = red();
            let (a, b) = (s.p(-99.0, 0.0, 43.0), s.p(99.0, 0.0, 43.0));
            s.cv.line(a.0 as i32, a.1 as i32, b.0 as i32, b.1 as i32, r[3]);
            s.slope((-102.0, 102.0), (-102.0, 102.0), (-3.0, 46.0), (34.0, 64.0), &rf, Skin::Tile, 0.60, seed);
            s.finish()
        }
    }
}

/// A monumental gateway to a sanctuary. `v % 3`: 0 a propylon with a central passage between tall Doric columns, five
/// openings in the cross wall and two projecting wings, one with a pediment; 1 a plain arch-less gate: two piers
/// carrying a great lintel with a dedication cut in it, flanked by low terrace walls; 2 a gate of two squat columns
/// between walls, with a cornice of red and blue. The way through is always open in the middle.
pub fn propylon(v: u32) -> Sprite {
    let seed = v * 29 + 5;
    let (lim, por, rf) = (marble(), poros(), tiles());
    match v % 3 {
        0 => {
            let mut s = Sc::new(300, 180, 140, 150);
            s.block((-70.0, 70.0), (-3.0, 40.0), (0.0, 5.0), &lim, Skin::Ashlar(22.0, 5.0), seed);
            // the cross wall with five gateways of which the middle is the widest, left as a dark passage
            s.block((-48.0, -12.0), (20.0, 30.0), (5.0, 50.0), &lim, Skin::Ashlar(16.0, 6.0), seed + 1);
            s.block((12.0, 48.0), (20.0, 30.0), (5.0, 50.0), &lim, Skin::Ashlar(16.0, 6.0), seed + 2);
            // the wings: a pedimented block on the left, a plain block on the right
            s.block((-70.0, -48.0), (10.0, 44.0), (5.0, 44.0), &lim, Skin::Ashlar(14.0, 6.0), seed + 3);
            s.block((48.0, 70.0), (10.0, 44.0), (5.0, 44.0), &lim, Skin::Ashlar(14.0, 6.0), seed + 4);
            // front: six columns, the central two spaced widely
            for (i, x) in [-44.0f32, -30.0, -14.0, 14.0, 30.0, 44.0].iter().enumerate() {
                let z = 5.0;
                doric(&mut s, *x, 6.0, z, 49.0, 9, &lim, seed + i as u32);
            }
            s.block((-52.0, 52.0), (0.0, 36.0), (49.0, 54.0), &lim, Skin::Polished, seed + 5);
            s.block((-52.0, 52.0), (0.0, 36.0), (54.0, 60.0), &lim, Skin::Polished, seed + 6);
            doric_frieze(&mut s, -50.0, 50.0, 0.0, 54.0, 60.0, 9.0, &lim, seed);
            s.block((-54.0, 54.0), (-1.0, 38.0), (60.0, 63.0), &lim, Skin::Polished, seed + 7);
            roof_d(&mut s, (-54.0, 54.0), (-1.0, 38.0), 63.0, 13.0, &lim, &rf, seed);
            pediment_group(&mut s, -1.0, 0.0, 54.0, 63.0, 13.0, &lim, seed);
            s.finish()
        }
        1 => {
            let mut s = Sc::new(260, 130, 110, 110);
            s.block((-60.0, 60.0), (0.0, 18.0), (0.0, 12.0), &por, Skin::Ashlar(18.0, 6.0), seed);
            s.block((-34.0, -20.0), (0.0, 12.0), (0.0, 60.0), &lim, Skin::Ashlar(14.0, 6.0), seed + 1);
            s.block((20.0, 34.0), (0.0, 12.0), (0.0, 60.0), &lim, Skin::Ashlar(14.0, 6.0), seed + 2);
            s.block((-38.0, 38.0), (-2.0, 14.0), (60.0, 70.0), &lim, Skin::Polished, seed + 3);
            // the lintel's dedication: a row of cut letters
            for k in 0..14 {
                let (px, py) = s.p(-30.0 + k as f32 * 4.4, -2.0, 63.0);
                s.cv.rect(px as i32, py as i32, 2, 4, lim[1]);
            }
            s.block((-38.0, 38.0), (-3.0, 15.0), (70.0, 74.0), &lim, Skin::Polished, seed + 4);
            s.finish()
        }
        _ => {
            let mut s = Sc::new(250, 140, 110, 120);
            s.block((-56.0, 56.0), (0.0, 22.0), (0.0, 6.0), &por, Skin::Ashlar(18.0, 6.0), seed);
            s.block((-56.0, -30.0), (4.0, 20.0), (6.0, 40.0), &por, Skin::Ashlar(14.0, 6.0), seed + 1);
            s.block((30.0, 56.0), (4.0, 20.0), (6.0, 40.0), &por, Skin::Ashlar(14.0, 6.0), seed + 2);
            for x in [-20.0f32, 20.0] {
                doric(&mut s, x, 8.0, 6.0, 44.0, 12, &por, seed.wrapping_add(x as i32 as u32));
            }
            s.block((-58.0, 58.0), (0.0, 22.0), (44.0, 48.0), &por, Skin::Polished, seed + 3);
            let (r, b) = (red(), blue());
            for k in 0..28 {
                let (px, py) = s.p(-56.0 + k as f32 * 4.0, 0.0, 49.0);
                s.cv.rect(px as i32, py as i32, 3, 2, if k % 2 == 0 { r[3] } else { b[3] });
            }
            s.block((-60.0, 60.0), (-1.0, 24.0), (48.0, 52.0), &por, Skin::Polished, seed + 4);
            s.finish()
        }
    }
}

/// The stage building of a theatre, a long two-storey front with a colonnade of pillars carrying painted panels.
/// `v % 3`: 0 a proskenion of slender pillars on a stage platform with a tiled roof; 1 a stone stage wall with a row of
/// shallow pilasters and an upper gallery; 2 a low wooden-looking stage with painted panels on a stone base.
pub fn skene(v: u32) -> Sprite {
    let seed = v * 7 + 3;
    let (lim, por, rf, wd) = (marble(), poros(), tiles(), wood());
    let (b, r) = (blue(), red());
    match v % 3 {
        0 => {
            let mut s = Sc::new(310, 150, 140, 132);
            s.block((-100.0, 100.0), (-4.0, 28.0), (0.0, 14.0), &por, Skin::Ashlar(22.0, 5.0), seed);
            s.steps((-20.0, 20.0), 4, 3.5, 4.0, 14.0, &por, seed + 1);
            s.block((-96.0, 96.0), (16.0, 26.0), (14.0, 52.0), &lim, Skin::Ashlar(18.0, 6.0), seed + 2);
            // the painted panels between the pillars: blue fields with a pale scene
            for i in 0..8 {
                let x = -84.0 + i as f32 * 24.0;
                let (a, c) = (s.p(x, 12.0, 20.0), s.p(x + 18.0, 12.0, 40.0));
                s.cv.rect(
                    a.0 as i32,
                    c.1 as i32,
                    (c.0 - a.0) as i32,
                    (a.1 - c.1) as i32,
                    if i % 2 == 0 { b[3] } else { r[3] },
                );
                s.cv.rect(a.0 as i32, c.1 as i32, (c.0 - a.0) as i32, 1, lim[5]);
                s.cv.rect((a.0 + c.0) as i32 / 2 - 2, (a.1 + c.1) as i32 / 2 - 2, 4, 4, lim[4]);
            }
            for i in 0..9 {
                pier(&mut s, -96.0 + i as f32 * 24.0 - 2.0, 6.0, 14.0, 44.0, 4.0, &lim, seed + i);
            }
            s.block((-100.0, 100.0), (0.0, 28.0), (44.0, 50.0), &lim, Skin::Polished, seed + 3);
            s.slope((-102.0, 102.0), (-102.0, 102.0), (-3.0, 50.0), (26.0, 70.0), &rf, Skin::Tile, 0.60, seed);
            let _ = wd;
            s.finish()
        }
        1 => {
            let mut s = Sc::new(310, 170, 140, 146);
            s.block((-100.0, 100.0), (-2.0, 30.0), (0.0, 10.0), &por, Skin::Ashlar(22.0, 5.0), seed);
            s.block((-96.0, 96.0), (0.0, 28.0), (10.0, 66.0), &lim, Skin::Ashlar(18.0, 6.0), seed + 1);
            for i in 0..11 {
                s.block(
                    (-92.0 + i as f32 * 18.4, -90.0 + i as f32 * 18.4),
                    (-2.0, 0.0),
                    (10.0, 64.0),
                    &lim,
                    Skin::Polished,
                    seed + 2 + i,
                );
            }
            // an upper gallery: a row of tall slits, each framed
            for i in 0..10 {
                let x = -83.0 + i as f32 * 18.4;
                let (a, c) = (s.p(x, -2.0, 38.0), s.p(x + 6.0, -2.0, 58.0));
                s.cv.rect(a.0 as i32, c.1 as i32, (c.0 - a.0) as i32, (a.1 - c.1) as i32, [38, 32, 56]);
                s.cv.rect(a.0 as i32 - 1, c.1 as i32 - 1, (c.0 - a.0) as i32 + 2, 1, lim[5]);
            }
            s.block((-100.0, 100.0), (-3.0, 31.0), (66.0, 72.0), &lim, Skin::Polished, seed + 20);
            s.finish()
        }
        _ => {
            let mut s = Sc::new(290, 120, 130, 100);
            s.block((-90.0, 90.0), (-3.0, 24.0), (0.0, 10.0), &por, Skin::Ashlar(20.0, 5.0), seed);
            s.block((-86.0, 86.0), (6.0, 22.0), (10.0, 40.0), &por, Skin::Polished, seed + 1);
            for i in 0..8 {
                let x = -80.0 + i as f32 * 21.0;
                let (a, c) = (s.p(x, 6.0, 14.0), s.p(x + 17.0, 6.0, 36.0));
                s.cv.rect(
                    a.0 as i32,
                    c.1 as i32,
                    (c.0 - a.0) as i32,
                    (a.1 - c.1) as i32,
                    if i % 3 == 1 { r[3] } else { b[2] },
                );
                s.cv.rect(a.0 as i32, c.1 as i32, (c.0 - a.0) as i32, 1, lim[5]);
            }
            s.block((-88.0, 88.0), (2.0, 24.0), (40.0, 44.0), &lim, Skin::Polished, seed + 2);
            s.finish()
        }
    }
}

/// A fountain house (krene): a spring caught in a stone basin under a shelter. `v % 3`: 0 a Doric front of three
/// bays with lion-head spouts pouring into a long basin; 1 a niche of dressed stone with a bronze spout and a round
/// basin; 2 a plain trough fed by a single spout from a stone wall, with an amphora waiting on its rim. Water is
/// painted still; the spouts are drawn pouring.
pub fn krene(v: u32) -> Sprite {
    let seed = v * 5 + 6;
    let (lim, por, rf, g) = (marble(), poros(), tiles(), bronze());
    let water = ramp6([70, 150, 196]);
    let stream = |s: &mut Sc, x: f32, d: f32, z: f32| {
        let (px, py) = s.p(x, d, z);
        for k in 0..8 {
            s.cv.set(px as i32, py as i32 + k, if k % 2 == 0 { [150, 220, 240] } else { [96, 184, 220] });
        }
    };
    match v % 3 {
        0 => {
            let mut s = Sc::new(220, 130, 100, 104);
            s.block((-48.0, 48.0), (-2.0, 22.0), (0.0, 4.0), &lim, Skin::Ashlar(18.0, 4.0), seed);
            s.block((-44.0, 44.0), (12.0, 22.0), (4.0, 38.0), &lim, Skin::Ashlar(14.0, 6.0), seed + 1);
            for i in 0..4 {
                doric(&mut s, -33.0 + i as f32 * 22.0, 6.0, 4.0, 36.0, 7, &lim, seed + i);
            }
            // three spouts, each a lion's head in bronze, pouring into the basin
            for x in [-22.0f32, 0.0, 22.0] {
                let (px, py) = s.p(x, 12.0, 14.0);
                lump(&mut s.cv, px, py, 2.4, 2.2, &g, seed, 0.05, 0.05, 0.0);
                stream(&mut s, x, 12.5, 12.0);
            }
            s.block((-40.0, 40.0), (-4.0, 10.0), (4.0, 14.0), &lim, Skin::Polished, seed + 2);
            top_disc(&mut s, 0.0, 3.0, 14.0, 36.0, 3.0, |_, w, x, y| water[tone(0.55 + w * 0.12, x, y, 0.3)]);
            s.block((-46.0, 46.0), (0.0, 22.0), (38.0, 42.0), &lim, Skin::Polished, seed + 3);
            s.slope((-48.0, 48.0), (-48.0, 48.0), (-2.0, 42.0), (20.0, 54.0), &rf, Skin::Tile, 0.60, seed);
            s.finish()
        }
        1 => {
            let mut s = Sc::new(160, 130, 70, 104);
            s.block((-30.0, 30.0), (0.0, 18.0), (0.0, 6.0), &lim, Skin::Ashlar(16.0, 3.0), seed);
            s.block((-24.0, 24.0), (4.0, 18.0), (6.0, 56.0), &lim, Skin::Ashlar(12.0, 6.0), seed + 1);
            // a niche, darker, with a spout of bronze at its heart
            let (a, c) = (s.p(-10.0, 4.0, 14.0), s.p(10.0, 4.0, 46.0));
            s.cv.rect(a.0 as i32, c.1 as i32, (c.0 - a.0) as i32, (a.1 - c.1) as i32, [58, 54, 76]);
            let (px, py) = s.p(0.0, 4.0, 30.0);
            lump(&mut s.cv, px, py, 2.8, 2.6, &g, seed, 0.05, 0.05, 0.0);
            stream(&mut s, 0.0, 4.5, 28.0);
            s.block((-28.0, 28.0), (-1.0, 20.0), (56.0, 62.0), &lim, Skin::Polished, seed + 2);
            s.block((-10.0, 10.0), (-8.0, 4.0), (6.0, 14.0), &lim, Skin::Polished, seed + 3);
            top_disc(&mut s, 0.0, -2.0, 14.0, 8.0, 3.2, |_, w, x, y| water[tone(0.55 + w * 0.12, x, y, 0.3)]);
            s.finish()
        }
        _ => {
            let mut s = Sc::new(150, 100, 70, 80);
            s.block((-26.0, 26.0), (0.0, 12.0), (0.0, 30.0), &por, Skin::Ashlar(12.0, 5.0), seed);
            let (px, py) = s.p(0.0, 0.0, 22.0);
            s.cv.rect(px as i32 - 1, py as i32, 3, 3, g[3]);
            stream(&mut s, 0.0, -0.5, 20.0);
            s.block((-22.0, 22.0), (-12.0, 0.0), (0.0, 12.0), &por, Skin::Ashlar(12.0, 4.0), seed + 1);
            top_disc(&mut s, 0.0, -6.0, 12.0, 19.0, 3.2, |_, w, x, y| water[tone(0.55 + w * 0.12, x, y, 0.3)]);
            // an amphora waiting on the rim
            let (ax, ay) = s.p(14.0, -6.0, 12.0);
            lump(&mut s.cv, ax, ay - 6.0, 4.0, 6.0, &ramp6([188, 96, 58]), seed, 0.04, 0.0, 0.0);
            s.cv.rect(ax as i32 - 1, ay as i32 - 13, 3, 3, [150, 74, 46]);
            let _ = rf;
            s.finish()
        }
    }
}

/// An altar of sacrifice before a temple, on which a fire burns (the flame is animated by `ambient.rs`; the picture has
/// only embers and soot). `v % 3`: 0 a long slab altar with horned ends on three steps; 1 a round altar of drums with a
/// frieze of ox skulls and garlands; 2 a plain block with a bronze tripod and bowl standing beside it.
pub fn altar(v: u32) -> Sprite {
    let seed = v * 9 + 1;
    let (lim, g) = (marble(), bronze());
    let mut s = Sc::new(140, 90, 60, 70);
    match v % 3 {
        0 => {
            s.block((-28.0, 28.0), (-2.0, 18.0), (0.0, 3.0), &lim, Skin::Ashlar(14.0, 3.0), seed);
            s.block((-24.0, 24.0), (0.0, 16.0), (3.0, 6.0), &lim, Skin::Ashlar(14.0, 3.0), seed + 1);
            s.block((-20.0, 20.0), (2.0, 14.0), (6.0, 18.0), &lim, Skin::Ashlar(10.0, 4.0), seed + 2);
            for x in [-20.0f32, 17.0] {
                s.block((x, x + 3.0), (2.0, 14.0), (18.0, 22.0), &lim, Skin::Polished, seed + 3);
            }
            top_disc(&mut s, 0.0, 8.0, 22.0, 17.0, 3.0, |_, w, _, _| embers(w));
        }
        1 => {
            s.drum_c(0.0, -8.0, 26.0, 10.4, 0.0, 4.0, &lim, Skin::Slabs(12.0, 3.0), seed, (-1.0, 1.0));
            s.drum_c(0.0, -9.0, 20.0, 8.0, 4.0, 22.0, &lim, Skin::Ashlar(10.0, 6.0), seed + 1, (-1.0, 1.0));
            for k in 0..5 {
                let (px, py) = (s.ox - 14.0 + k as f32 * 7.0, s.oy - 10.0 - ((k as f32 - 2.0).abs() * 0.0));
                s.cv.rect(px as i32, py as i32 - 3, 3, 4, lim[1]);
                s.cv.rect(px as i32, py as i32 - 4, 3, 1, lim[5]);
            }
            s.drum_c(0.0, -9.0, 22.0, 8.8, 22.0, 25.0, &lim, Skin::Polished, seed + 2, (-1.0, 1.0));
            top_disc(&mut s, 0.0, 0.0, 25.0, 18.0, 6.0, |_, w, _, _| embers(w));
        }
        _ => {
            s.block((-20.0, 8.0), (0.0, 14.0), (0.0, 20.0), &lim, Skin::Ashlar(10.0, 5.0), seed);
            s.block((-22.0, 10.0), (-1.0, 15.0), (20.0, 24.0), &lim, Skin::Polished, seed + 1);
            top_disc(&mut s, -6.0, 7.0, 24.0, 14.0, 3.0, |_, w, _, _| embers(w));
            // a bronze tripod with a bowl, three legs and a ring
            let (tx, ty) = s.p(24.0, -4.0, 0.0);
            for dx in [-6.0f32, 0.0, 6.0] {
                s.cv.line(tx as i32 + dx as i32, ty as i32, tx as i32 + dx as i32 / 2, ty as i32 - 28, g[3]);
            }
            s.cv.rect(tx as i32 - 6, ty as i32 - 29, 13, 2, g[4]);
            lump(&mut s.cv, tx, ty - 33.0, 7.0, 3.6, &g, seed, 0.05, 0.05, 0.0);
        }
    }
    s.finish()
}

/// The colour of the fire bed on an altar: ash and soot at the edge, red coals in the middle.
fn embers(w: f32) -> Rgb {
    let k = ((w + 1.0) * 1.4) as usize;
    [[58, 48, 52], [92, 66, 56], [130, 72, 50]][k.min(2)]
}

/// A flat ellipse lying on the top of a block whose top surface is centred at (`xc`, `dc`) at height `z`: its centre
/// appears exactly where the centre of that surface does.
fn top_disc(s: &mut Sc, xc: f32, dc: f32, z: f32, rx: f32, ry: f32, f: impl Fn(f32, f32, i32, i32) -> Rgb) {
    s.disc(xc + 2.0 * ry, dc - 2.0 * ry, z, rx, ry, f);
}
