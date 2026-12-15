use super::*;

/// One tower of a pylon: a leaning limestone mass with a painted band, four flagpole slots, a cavetto cornice and the
/// flagpoles with their pennants standing above it. `cx` is its centre.
fn tower(s: &mut Sc, cx: f32, hw: f32, h: f32, pal: &Pal, band: &Pal, seed: u32) {
    s.ox += cx;
    s.frustum((hw, hw - 3.0), (0.0, 20.0), (0.0, h), pal, Skin::Ashlar(12.0, 6.0), seed);
    // painted relief: a band of colour with pale figures in it
    s.front(-hw + 4.0, hw - 4.0, h * 0.5, h * 0.72, 0.0, band, Skin::Plaster, 0.5, seed + 1);
    for i in 0..((hw - 6.0) / 6.0) as i32 * 2 {
        let (px, py) = s.p(-hw + 8.0 + i as f32 * 3.0, 0.0, h * 0.5 + 3.0 + (i % 3) as f32 * 3.0);
        s.cv.rect(px as i32, py as i32, 2, 3, [240, 226, 188]);
    }
    for k in 0..4 {
        let x = -hw + 8.0 + k as f32 * (2.0 * hw - 16.0) / 3.0;
        let (px, py) = s.p(x, 0.0, h * 0.2);
        s.cv.rect(px as i32, py as i32 - (h * 0.7) as i32, 2, (h * 0.7) as i32, pal[0]);
    }
    cornice(s, (-hw + 1.0, hw - 2.0), (0.0, 20.0), h, pal, seed + 2);
    for k in [0usize, 3] {
        let x = -hw + 8.0 + k as f32 * (2.0 * hw - 16.0) / 3.0;
        let (px, py) = s.p(x, 0.0, h + 5.0);
        let c = cedar();
        s.cv.rect(px as i32, py as i32 - 34, 2, 36, c[3]);
        s.cv.rect(px as i32 + 2, py as i32 - 34, 8, 5, vermilion()[4]);
        s.cv.rect(px as i32 + 2, py as i32 - 29, 6, 2, vermilion()[2]);
    }
    s.ox -= cx;
}

/// A temple gateway. `v % 3`: 0 a great pylon of limestone, two towers with painted bands round a gate with a gilded
/// winged sun over it; 1 a lower gateway of sandstone with turquoise bands; 2 a rose granite pylon with two small
/// obelisks before it. The door is in the middle, between the towers.
pub fn pylon_gate(v: u32) -> Sprite {
    let seed = v * 27 + 5;
    let (door, wing) = (cedar(), gold());
    let mut s = Sc::new(300, 240, 140, 226);
    let (pal, band, h, hw) = match v % 3 {
        0 => (limestone(), lapis(), 104.0f32, 34.0f32),
        1 => (sandstone(), turquoise(), 84.0, 30.0),
        _ => (granite(), vermilion(), 96.0, 32.0),
    };
    let off = hw + 20.0;
    // the gate block between the towers
    s.block((-off + hw - 2.0, off - hw + 2.0), (2.0, 18.0), (0.0, h * 0.62), &pal, Skin::Ashlar(12.0, 6.0), seed);
    s.front(-18.0, 18.0, h * 0.50, h * 0.56, 2.0, &band, Skin::Plaster, 0.5, seed + 1);
    s.door(0.0, 2.0, 0.0, 24.0, 38.0, &pal, &door, [176, 60, 56]);
    // the winged sun over the door
    let (wx, wy) = s.p(0.0, 2.0, h * 0.56 + 6.0);
    lump(&mut s.cv, wx, wy, 3.0, 3.0, &wing, seed + 2, 0.04, 0.1, 0.0);
    for sx in [-1.0f32, 1.0] {
        for i in 0..3 {
            s.cv.thick(
                wx + sx * 3.0,
                wy,
                wx + sx * (16.0 - i as f32 * 2.0),
                wy - 2.0 + i as f32 * 2.5,
                1.6,
                1.0,
                wing[4 - i],
            );
        }
    }
    cornice(&mut s, (-off + hw - 2.0, off - hw + 2.0), (2.0, 18.0), h * 0.62, &pal, seed + 3);
    tower(&mut s, -off, hw, h, &pal, &band, seed + 4);
    tower(&mut s, off, hw, h, &pal, &band, seed + 5);
    if v % 3 == 2 {
        for x in [-off - 6.0, off + 6.0] {
            s.ox += x;
            s.frustum((5.0, 3.6), (-14.0, -8.0), (0.0, 56.0), &granite(), Skin::Polished, seed + 7);
            s.frustum((3.6, 0.6), (-13.0, -9.0), (56.0, 64.0), &gold(), Skin::Polished, seed + 8);
            s.ox -= x;
        }
    }
    s.finish()
}

/// A columned hall: a limestone wall with a raised clerestory, a portico of columns across the front under an architrave,
/// the door in the middle. `v % 3`: 0 a great hall of eight papyrus columns; 1 a small temple of four lotus columns in
/// sandstone; 2 a painted hall of six palm columns in whitewashed stone.
pub fn hypostyle(v: u32) -> Sprite {
    let seed = v * 19 + 8;
    let door = cedar();
    let mut s = Sc::new(300, 200, 140, 186);
    let (hw, n, kind, pal, band) = match v % 3 {
        0 => (92.0f32, 8, 0, limestone(), lapis()),
        1 => (52.0, 4, 1, sandstone(), turquoise()),
        _ => (72.0, 6, 2, plaster(), vermilion()),
    };
    let (wall_h, col_h) = if v % 3 == 1 { (40.0, 36.0) } else { (48.0, 42.0) };
    s.block((-hw, hw), (8.0, 52.0), (0.0, wall_h), &pal, Skin::Ashlar(12.0, 6.0), seed);
    s.block((-hw * 0.66, hw * 0.66), (14.0, 46.0), (wall_h, wall_h + 20.0), &pal, Skin::Ashlar(12.0, 6.0), seed + 1);
    for i in 0..5 {
        let x = -hw * 0.5 + i as f32 * hw * 0.25;
        s.front(
            x - 3.0,
            x + 3.0,
            wall_h + 6.0,
            wall_h + 15.0,
            14.0,
            &ramp6([48, 40, 56]),
            Skin::Plaster,
            0.4,
            seed + 2,
        );
    }
    cornice(&mut s, (-hw * 0.66, hw * 0.66), (14.0, 46.0), wall_h + 20.0, &pal, seed + 3);
    s.front(-hw + 3.0, hw - 3.0, wall_h - 12.0, wall_h - 4.0, 8.0, &band, Skin::Plaster, 0.5, seed + 4);
    s.door(0.0, 8.0, 0.0, 22.0, 34.0, &pal, &door, [176, 60, 56]);
    // the portico: columns evenly across the front, clear of the door, and the architrave over them
    for i in 0..n {
        let k = i as f32 - (n as f32 - 1.0) * 0.5;
        let x = k * (2.0 * hw - 16.0) / (n as f32 - 1.0).max(1.0) + if k.abs() < 0.6 { k.signum() * 4.0 } else { 0.0 };
        let (cx, foot) = s.p(x, 0.0, 0.0);
        column(&mut s.cv, cx, foot, col_h, 12.0, kind, &pal, seed + 10 + i as u32);
    }
    s.block((-hw - 2.0, hw + 2.0), (-3.0, 7.0), (col_h, col_h + 4.0), &pal, Skin::Polished, seed + 5);
    cornice(&mut s, (-hw - 2.0, hw + 2.0), (-3.0, 7.0), col_h + 4.0, &pal, seed + 6);
    s.steps((-16.0, 16.0), 2, 3.0, 4.0, 6.0, &pal, seed + 7);
    s.finish()
}

/// A rock-cut tomb. `v % 3`: 0 a portico of two columns cut into a cliff face under a painted lintel; 1 a plain tall door
/// between sloping walls, a jackal on a block before it; 2 a whitewashed brick chapel with a small pyramid. The door
/// is in the middle of the face.
pub fn rock_tomb(v: u32) -> Sprite {
    let seed = v * 21 + 7;
    let (gd, ls, door, pl) = (sandstone(), limestone(), cedar(), plaster());
    let mut s = Sc::new(220, 170, 100, 156);
    match v % 3 {
        0 => {
            s.block((-72.0, 72.0), (0.0, 40.0), (0.0, 78.0), &gd, Skin::Ashlar(24.0, 13.0), seed);
            s.front(-44.0, 44.0, 0.0, 52.0, -2.0, &ramp6([84, 60, 52]), Skin::Plaster, 0.3, seed);
            s.door(0.0, -1.0, 0.0, 22.0, 34.0, &ls, &door, [176, 60, 56]);
            for x in [-30.0f32, 30.0] {
                let (cx, foot) = s.p(x, -4.0, 0.0);
                column(&mut s.cv, cx, foot, 46.0, 12.0, 0, &ls, seed + 3);
            }
            s.front(-48.0, 48.0, 52.0, 58.0, -2.0, &lapis(), Skin::Plaster, 0.5, seed + 4);
            s.block((-50.0, 50.0), (-6.0, 0.0), (58.0, 62.0), &ls, Skin::Polished, seed + 5);
            s.steps((-18.0, 18.0), 3, 3.0, 4.0, 9.0, &ls, seed + 6);
        }
        1 => {
            s.block((-72.0, 72.0), (0.0, 40.0), (0.0, 70.0), &gd, Skin::Ashlar(24.0, 13.0), seed);
            s.frustum((22.0, 18.0), (-14.0, 2.0), (0.0, 54.0), &ls, Skin::Ashlar(10.0, 5.0), seed + 1);
            s.door(0.0, -14.0, 0.0, 22.0, 36.0, &ls, &door, [176, 60, 56]);
            s.block((-22.0, 22.0), (-14.0, -8.0), (54.0, 58.0), &ls, Skin::Polished, seed + 2);
            for x in [-44.0f32, 44.0] {
                s.block((x - 7.0, x + 7.0), (-20.0, -6.0), (0.0, 12.0), &ls, Skin::Polished, seed + 3);
                s.block(
                    (x - 3.0, x + 3.0),
                    (-18.0, -8.0),
                    (12.0, 22.0),
                    &ramp6([52, 48, 60]),
                    Skin::Polished,
                    seed + 4,
                );
                let (jx, jy) = s.p(x, -10.0, 24.0);
                s.cv.rect(jx as i32 - 1, jy as i32 - 6, 3, 6, [52, 48, 60]);
                s.cv.set(jx as i32 - 1, jy as i32 - 8, [52, 48, 60]);
                s.cv.set(jx as i32 + 1, jy as i32 - 8, [52, 48, 60]);
            }
        }
        _ => {
            s.block((-40.0, 40.0), (0.0, 34.0), (0.0, 40.0), &pl, Skin::Plaster, seed);
            s.door(0.0, 0.0, 0.0, 20.0, 30.0, &pl, &door, [176, 60, 56]);
            s.front(-40.0, 40.0, 34.0, 40.0, 0.0, &vermilion(), Skin::Plaster, 0.5, seed + 1);
            s.hip((-38.0, 38.0), (0.0, 34.0), 40.0, 26.0, 2.0, &pl, seed + 2);
            s.steps((-14.0, 14.0), 2, 3.0, 4.0, 6.0, &ls, seed + 3);
            s.block((-90.0, -44.0), (6.0, 30.0), (0.0, 50.0), &gd, Skin::Ashlar(24.0, 13.0), seed + 4);
        }
    }
    s.finish()
}

/// A single column of a temple, for avenues and ruins. `v % 3`: papyrus bud, open lotus, palm. A square base block under
/// a round shaft, a flat abacus above.
pub fn lotus_column(v: u32) -> Sprite {
    let seed = v * 7 + 1;
    let mut cv = Cv::new(50, 120);
    let pal = limestone();
    column(&mut cv, 25.0, 108.0, 92.0, 17.0, v, &pal, seed);
    cv.rect(14, 105, 22, 4, pal[3]);
    cv.rect(14, 105, 22, 1, pal[5]);
    cv.rect(14, 108, 22, 1, pal[1]);
    finish(cv, 25, 109)
}
