use super::*;

/// A stair up a face: a strip of paler steps from `z0` to `z1` at depth `d`, `hw` half wide, with a dark centre line.
fn stair(s: &mut Sc, hw: f32, d: f32, z0: f32, z1: f32, pal: &Pal, seed: u32) {
    s.block((-hw, hw), (d - 4.0, d + 1.0), (z0, z1), pal, Skin::Slabs(8.0, 3.0), seed);
}

/// A stepped pyramid. `v % 3`: 0 nine terraces with a stair up each face, a small temple on top with a vaulted doorway
/// niche; 1 a steep, narrow pyramid with a tall temple crowned by a roof comb; 2 a broad low platform of three terraces
/// with a long stair and a temple of three doorway niches. A solid building: its shrine door is only an opening.
pub fn step_pyramid(v: u32) -> Sprite {
    let seed = v * 17 + 4;
    let (ls, red, gl) = (limestone(), stucco_red(), gloom());
    let mut s = Sc::new(300, 300, 150, 288);
    let (tiers, hw0, th, shrink, dep) = match v % 3 {
        0 => (9usize, 100.0f32, 13.0f32, 9.0f32, 0.6f32),
        1 => (7, 62.0, 18.0, 6.5, 0.7),
        _ => (3, 108.0, 14.0, 14.0, 0.6),
    };
    let mut z = 0.0;
    for k in 0..tiers {
        let hw = hw0 - k as f32 * shrink;
        let d0 = k as f32 * shrink * dep;
        let d1 = 2.0 * hw0 * dep - k as f32 * shrink * dep;
        s.frustum((hw + 2.0, hw), (d0, d1), (z, z + th), &ls, Skin::Ashlar(14.0, 6.0), seed + k as u32);
        stair(
            &mut s,
            if v % 3 == 2 { 20.0 } else { 12.0 },
            d0,
            z,
            z + th,
            &ramp6([236, 228, 200]),
            seed + 20 + k as u32,
        );
        z += th;
    }
    let hw = hw0 - tiers as f32 * shrink;
    let d0 = tiers as f32 * shrink * dep;
    // the temple
    let (tw, tz) = match v % 3 {
        0 => (hw.min(30.0), 28.0f32),
        1 => (hw.min(22.0), 36.0),
        _ => (hw.min(52.0), 24.0),
    };
    s.block((-tw, tw), (d0 + 2.0, d0 + 2.0 * tw * 0.7), (z, z + tz), &ls, Skin::Ashlar(12.0, 6.0), seed + 30);
    s.front(-tw, tw, z + tz - 7.0, z + tz - 2.0, d0 + 2.0, &red, Skin::Plaster, 0.5, seed + 31);
    let doors = if v % 3 == 2 { vec![-30.0f32, 0.0, 30.0] } else { vec![0.0] };
    for x in doors {
        s.front(x - 5.0, x + 5.0, z, z + tz - 9.0, d0 + 1.0, &gl, Skin::Plaster, 0.3, seed + 32);
    }
    s.block(
        (-tw - 2.0, tw + 2.0),
        (d0, d0 + 2.0 * tw * 0.7 + 2.0),
        (z + tz, z + tz + 4.0),
        &ls,
        Skin::Polished,
        seed + 33,
    );
    // the roof comb: a tall perforated wall above the roof
    let ch = match v % 3 {
        0 => 14.0,
        1 => 46.0,
        _ => 18.0,
    };
    s.block(
        (-tw * 0.7, tw * 0.7),
        (d0 + tw * 0.5, d0 + tw * 0.5 + 6.0),
        (z + tz + 4.0, z + tz + 4.0 + ch),
        &ls,
        Skin::Ashlar(10.0, 5.0),
        seed + 34,
    );
    for i in 0..3 {
        let x = -tw * 0.4 + i as f32 * tw * 0.4;
        s.front(
            x - 2.0,
            x + 2.0,
            z + tz + 8.0,
            z + tz + 4.0 + ch - 4.0,
            d0 + tw * 0.5,
            &red,
            Skin::Plaster,
            0.45,
            seed + 35,
        );
    }
    s.finish()
}

/// A palace range, enterable. `v % 3`: 0 a long, low building of five rooms on a platform with a mosaic frieze of stone
/// masks along the top; 1 a two-storey palace with a stair up to its upper rooms; 2 a small temple with a roof comb.
/// The door is in the middle of the south face.
pub fn temple_hall(v: u32) -> Sprite {
    let seed = v * 23 + 3;
    let (ls, red, gl, ms) = (limestone(), stucco_red(), gloom(), mossy());
    let mut s = Sc::new(300, 190, 140, 176);
    let (hw, wall) = match v % 3 {
        0 => (110.0f32, 28.0f32),
        1 => (80.0, 26.0),
        _ => (46.0, 30.0),
    };
    s.block((-hw - 8.0, hw + 8.0), (-8.0, 44.0), (0.0, 8.0), &ms, Skin::Slabs(16.0, 6.0), seed);
    s.block((-hw, hw), (0.0, 36.0), (8.0, 8.0 + wall), &ls, Skin::Ashlar(14.0, 7.0), seed + 1);
    // doorways: a real door in the middle and dark openings beside it
    s.door(0.0, 0.0, 8.0, 18.0, wall - 6.0, &ls, &gl, [200, 90, 70]);
    let n = (hw / 22.0) as i32;
    for i in 1..=n {
        for sg in [-1.0f32, 1.0] {
            let x = sg * i as f32 * 22.0;
            if x.abs() < hw - 8.0 {
                s.front(x - 5.0, x + 5.0, 8.0, 8.0 + wall - 8.0, 0.0, &gl, Skin::Plaster, 0.3, seed + 2);
            }
        }
    }
    // the frieze: a band of stone masks in red and cream over the doors
    let top = 8.0 + wall;
    s.block((-hw - 2.0, hw + 2.0), (-2.0, 38.0), (top - 4.0, top), &ls, Skin::Polished, seed + 3);
    s.block((-hw, hw), (0.0, 36.0), (top, top + 14.0), &ls, Skin::Ashlar(10.0, 5.0), seed + 4);
    let mut x = -hw + 6.0;
    while x < hw - 4.0 {
        s.front(x - 4.0, x + 4.0, top + 3.0, top + 11.0, 0.0, &red, Skin::Plaster, 0.5, seed + 5);
        let (px, py) = s.p(x, 0.0, top + 7.0);
        s.cv.rect(px as i32 - 1, py as i32 - 1, 2, 2, [236, 226, 196]);
        x += 14.0;
    }
    s.block((-hw - 2.0, hw + 2.0), (-2.0, 38.0), (top + 14.0, top + 18.0), &ls, Skin::Polished, seed + 6);
    match v % 3 {
        1 => {
            s.block(
                (-hw * 0.6, hw * 0.6),
                (6.0, 32.0),
                (top + 18.0, top + 40.0),
                &ls,
                Skin::Ashlar(14.0, 7.0),
                seed + 7,
            );
            s.front(-10.0, 10.0, top + 22.0, top + 36.0, 6.0, &gl, Skin::Plaster, 0.3, seed + 8);
            s.block(
                (-hw * 0.6 - 2.0, hw * 0.6 + 2.0),
                (4.0, 34.0),
                (top + 40.0, top + 44.0),
                &ls,
                Skin::Polished,
                seed + 9,
            );
        }
        2 => {
            s.block((-30.0, 30.0), (12.0, 18.0), (top + 18.0, top + 52.0), &ls, Skin::Ashlar(10.0, 5.0), seed + 7);
            for i in 0..3 {
                s.front(
                    -18.0 + i as f32 * 14.0,
                    -12.0 + i as f32 * 14.0,
                    top + 26.0,
                    top + 46.0,
                    12.0,
                    &red,
                    Skin::Plaster,
                    0.45,
                    seed + 8,
                );
            }
        }
        _ => {}
    }
    s.steps((-16.0, 16.0), 2, 3.0, 4.0, 8.0, &ls, seed + 10);
    s.finish()
}

/// A round observatory tower, enterable. `v % 3`: 0 a domed tower on two square platforms; 1 a taller tower with a slit
/// window and a flat roof; 2 a squat tower with a wide upper ring. The door is in the middle of the lowest platform.
pub fn caracol(v: u32) -> Sprite {
    let seed = v * 31 + 5;
    let (ls, gl, ms) = (limestone(), gloom(), mossy());
    let mut s = Sc::new(220, 230, 110, 216);
    s.block((-60.0, 60.0), (-6.0, 60.0), (0.0, 10.0), &ms, Skin::Slabs(16.0, 6.0), seed);
    s.block((-44.0, 44.0), (2.0, 52.0), (10.0, 36.0), &ls, Skin::Ashlar(14.0, 7.0), seed + 1);
    s.door(0.0, 2.0, 10.0, 16.0, 22.0, &ls, &gl, [200, 90, 70]);
    s.block((-48.0, 48.0), (0.0, 54.0), (36.0, 40.0), &ls, Skin::Polished, seed + 2);
    let (r, h) = match v % 3 {
        0 => (26.0f32, 36.0f32),
        1 => (20.0, 62.0),
        _ => (30.0, 24.0),
    };
    s.drum(0.0, 28.0, r, r * 0.6, 40.0, 40.0 + h, &ls, Skin::Ashlar(12.0, 6.0), seed + 3);
    let (wx, wy) = s.p(0.0, 28.0 - r * 0.6, 40.0 + h * 0.6);
    s.cv.rect(wx as i32 - 1, wy as i32 - 4, 3, 7, [30, 26, 30]);
    if v % 3 == 1 {
        s.drum(0.0, 28.0, r + 3.0, (r + 3.0) * 0.6, 40.0 + h, 44.0 + h, &ls, Skin::Polished, seed + 4);
    } else {
        s.drum(0.0, 28.0, r + 4.0, (r + 4.0) * 0.6, 40.0 + h - 4.0, 40.0 + h, &ls, Skin::Polished, seed + 4);
        s.dome(0.0, 28.0, 40.0 + h, r, 22.0, r * 0.6, &ls, 0, seed + 5);
    }
    s.finish()
}

/// A ball court. `v % 3`: 0 two long sloping walls with a stone ring set high in each and a temple on each at the north
/// end; 1 a court with a back wall carved with a skull rack; 2 a court of plainer walls, mossy and fallen at one end. Open
/// in the middle: you walk in.
pub fn ball_court(v: u32) -> Sprite {
    let seed = v * 13 + 6;
    let (ls, red, gl, ms) = (limestone(), stucco_red(), gloom(), mossy());
    let pal = if v % 3 == 2 { ms } else { ls };
    let mut s = Sc::new(340, 170, 160, 156);
    // the two long walls, sloping toward the playing alley
    for (x0, x1) in [(-140.0f32, -124.0f32), (124.0, 140.0)] {
        s.block((x0, x1), (0.0, 82.0), (0.0, 34.0), &pal, Skin::Ashlar(14.0, 7.0), seed);
        s.block((x0 - 1.0, x1 + 1.0), (0.0, 82.0), (34.0, 37.0), &pal, Skin::Polished, seed + 1);
    }
    // the back wall
    s.block((-140.0, 140.0), (66.0, 82.0), (0.0, 44.0), &pal, Skin::Ashlar(14.0, 7.0), seed + 2);
    if v % 3 == 1 {
        for i in 0..9 {
            let x = -112.0 + i as f32 * 28.0;
            s.front(x - 5.0, x + 5.0, 12.0, 28.0, 66.0, &red, Skin::Plaster, 0.45, seed + 3);
            let (px, py) = s.p(x, 66.0, 22.0);
            s.cv.rect(px as i32 - 1, py as i32 - 1, 3, 3, [236, 226, 196]);
        }
    }
    // the rings, set high in the inside faces of the walls: a stone hoop on each
    for x in [-124.0f32, 124.0] {
        let (px, py) = s.p(x, 40.0, 26.0);
        for a in 0..24 {
            let t = a as f32 / 24.0 * TAU;
            s.cv.set(px as i32 + (t.cos() * 2.0) as i32, py as i32 + (t.sin() * 5.0) as i32, [150, 150, 140]);
        }
    }
    // the temples on the walls
    if v % 3 != 2 {
        for x in [-132.0f32, 132.0] {
            s.block((x - 9.0, x + 9.0), (50.0, 78.0), (37.0, 58.0), &pal, Skin::Ashlar(10.0, 5.0), seed + 4);
            s.front(x - 4.0, x + 4.0, 37.0, 52.0, 50.0, &gl, Skin::Plaster, 0.3, seed + 5);
            s.block((x - 11.0, x + 11.0), (48.0, 80.0), (58.0, 62.0), &pal, Skin::Polished, seed + 6);
        }
    }
    s.finish()
}

/// A Maya house, enterable. `v % 3`: 0 an oval house of wattle under a high, round thatch; 1 a long house with
/// rounded ends under a hipped thatch; 2 a house on a low stone platform with a deep thatch that sweeps out over its
/// door. The door is in the middle of the south face.
pub fn maya_house(v: u32) -> Sprite {
    let seed = v * 11 + 8;
    let (wa, th, tm, ls) = (wattle(), thatch(), timber(), limestone());
    let mut s = Sc::new(170, 130, 80, 118);
    match v % 3 {
        0 => {
            s.drum(0.0, 16.0, 30.0, 14.0, 0.0, 18.0, &wa, Skin::Plaster, seed);
            s.door(0.0, 2.0, 0.0, 14.0, 17.0, &tm, &gloom(), [200, 90, 70]);
            s.dome(0.0, 16.0, 18.0, 36.0, 34.0, 18.0, &th, 0, seed + 1);
        }
        1 => {
            s.block((-40.0, 40.0), (0.0, 26.0), (0.0, 16.0), &wa, Skin::Plaster, seed);
            s.door(0.0, 0.0, 0.0, 14.0, 15.0, &tm, &gloom(), [200, 90, 70]);
            s.hip((-40.0, 40.0), (0.0, 26.0), 16.0, 24.0, 7.0, &th, seed + 1);
        }
        _ => {
            s.block((-48.0, 48.0), (-6.0, 34.0), (0.0, 8.0), &ls, Skin::Slabs(14.0, 6.0), seed);
            s.block((-34.0, 34.0), (0.0, 24.0), (8.0, 24.0), &wa, Skin::Plaster, seed + 1);
            s.door(0.0, 0.0, 8.0, 14.0, 15.0, &tm, &gloom(), [200, 90, 70]);
            s.hip((-36.0, 36.0), (-2.0, 26.0), 24.0, 26.0, 9.0, &th, seed + 2);
        }
    }
    s.finish()
}
