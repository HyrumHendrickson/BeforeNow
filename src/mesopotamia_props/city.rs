use super::*;

/// A row of crenels along the top of a wall: merlons `w` wide every `2 w`, from `x0` to `x1`.
fn crenels(s: &mut Sc, x0: f32, x1: f32, d0: f32, d1: f32, z: f32, h: f32, w: f32, pal: &Pal, seed: u32) {
    let mut x = x0;
    let mut i = 0;
    while x + w <= x1 {
        s.block((x, x + w), (d0, d1), (z, z + h), pal, Skin::Brick, seed + i);
        x += w * 2.0;
        i += 1;
    }
}

/// A row of relief animals on the front of a glazed wall at depth `d`: yellow bulls and white dragons in turn.
fn animals(s: &mut Sc, x0: f32, x1: f32, d: f32, z: f32, rows: i32, seed: u32) {
    for r in 0..rows {
        let mut x = x0;
        let mut i = 0;
        while x + 12.0 <= x1 {
            let zz = z + r as f32 * 16.0;
            let (a, b) = s.p(x + 6.0, d, zz + 5.0);
            let c = if (i + r) % 2 == 0 { [232, 196, 84] } else { [236, 232, 212] };
            s.cv.rect(a as i32 - 5, b as i32 - 2, 10, 4, c);
            s.cv.rect(a as i32 + 3, b as i32 - 5, 3, 4, c);
            s.cv.rect(a as i32 - 5, b as i32 + 2, 2, 3, c);
            s.cv.rect(a as i32 + 2, b as i32 + 2, 2, 3, c);
            if (i + r) % 2 != 0 {
                s.cv.rect(a as i32 - 7, b as i32 - 5, 2, 4, c);
            }
            x += 16.0;
            i += 1;
        }
        let _ = seed;
    }
}

/// The glazed gate of the city: two towers of blue glazed brick carrying rows of bulls and dragons in relief, crenellated,
/// and a lintel between them. You walk between the towers. `v % 3`: 0 blue and gold, with three rows; 1 plain fired brick
/// and crenels, a working gate; 2 blue, taller, with a double crenel.
pub fn glazed_gate(v: u32) -> Sprite {
    let seed = v * 17 + 4;
    let (bl, br, gl) = (glaze(), brick(), gloom());
    let mut s = Sc::new(300, 190, 150, 176);
    let pal = if v % 3 == 1 { &br } else { &bl };
    let h = if v % 3 == 2 { 112.0f32 } else { 92.0 };
    s.block((-112.0, 112.0), (-4.0, 34.0), (0.0, 4.0), &stone(), Skin::Slabs(16.0, 7.0), seed);
    for (x0, x1) in [(-100.0f32, -28.0f32), (28.0, 100.0)] {
        s.block((x0, x1), (0.0, 30.0), (4.0, h), pal, Skin::Brick, seed + 1);
        // a stepped base and a cornice
        s.block((x0 - 3.0, x1 + 3.0), (-2.0, 32.0), (4.0, 12.0), &br, Skin::Brick, seed + 2);
        s.block((x0 - 3.0, x1 + 3.0), (-2.0, 32.0), (h - 6.0, h), &br, Skin::Polished, seed + 3);
        if v % 3 != 1 {
            animals(&mut s, x0 + 4.0, x1 - 4.0, 0.0, 18.0, if v % 3 == 2 { 4 } else { 3 }, seed);
        }
        crenels(&mut s, x0, x1, 4.0, 26.0, h, 8.0, 6.0, pal, seed + 4);
    }
    // the lintel above the way, and the way's shadow
    s.block((-30.0, 30.0), (0.0, 30.0), (h - 24.0, h), pal, Skin::Brick, seed + 5);
    s.block((-32.0, 32.0), (-2.0, 32.0), (h - 8.0, h - 4.0), &br, Skin::Polished, seed + 6);
    if v % 3 != 1 {
        animals(&mut s, -26.0, 26.0, 0.0, h - 20.0, 1, seed);
    }
    crenels(&mut s, -30.0, 30.0, 4.0, 26.0, h, 8.0, 6.0, pal, seed + 7);
    s.front(-28.0, 28.0, 4.0, 14.0, 22.0, &gl, Skin::Plaster, 0.2, seed + 8);
    s.finish()
}

/// A length of the city wall: a tall brick wall with buttress towers and crenels. `v % 3`: 0 plain; 1 with a band of
/// glazed blue; 2 broken down at one end.
pub fn brick_wall(v: u32) -> Sprite {
    let seed = v * 11 + 5;
    let (br, bl) = (brick(), glaze());
    let mut s = Sc::new(200, 100, 100, 88);
    s.block((-80.0, 80.0), (0.0, 14.0), (0.0, 36.0), &br, Skin::Brick, seed);
    for x in [-70.0f32, -20.0, 30.0, 70.0] {
        s.block((x - 8.0, x + 8.0), (-3.0, 14.0), (0.0, 44.0), &br, Skin::Brick, seed + 1);
        s.block((x - 9.0, x + 9.0), (-4.0, 15.0), (44.0, 47.0), &br, Skin::Polished, seed + 2);
    }
    if v % 3 == 1 {
        s.front(-80.0, 80.0, 22.0, 28.0, -1.0, &bl, Skin::Brick, 0.5, seed + 3);
    }
    let end = if v % 3 == 2 { 20.0 } else { 80.0 };
    crenels(&mut s, -80.0, end, 3.0, 11.0, 36.0, 7.0, 6.0, &br, seed + 4);
    if v % 3 == 2 {
        s.block((20.0, 80.0), (0.0, 14.0), (20.0, 36.0), &mud(), Skin::Brick, seed + 5);
    }
    s.finish()
}

/// A brick house, enterable. `v % 3`: 0 a flat-roofed house with a parapet and a stair up to the roof; 1 a house of two
/// storeys, the upper smaller, with a window; 2 a domed beehive house with a small porch. The door is in the middle of
/// the front.
pub fn mud_hut(v: u32) -> Sprite {
    let seed = v * 13 + 6;
    let (md, tm, gl) = (mud(), timber(), gloom());
    let mut s = Sc::new(170, 140, 80, 126);
    match v % 3 {
        0 => {
            s.block((-28.0, 28.0), (0.0, 34.0), (0.0, 30.0), &md, Skin::Plaster, seed);
            s.door(0.0, 0.0, 0.0, 12.0, 20.0, &tm, &gl, [196, 90, 70]);
            s.window(-17.0, 0.0, 16.0, 6.0, 8.0, &tm, &gl);
            s.block((-30.0, 30.0), (-2.0, 36.0), (30.0, 34.0), &md, Skin::Polished, seed + 1);
            s.block((-30.0, -26.0), (-2.0, 36.0), (34.0, 38.0), &md, Skin::Plaster, seed + 2);
            s.block((26.0, 30.0), (-2.0, 36.0), (34.0, 38.0), &md, Skin::Plaster, seed + 3);
            for k in 0..4 {
                s.block(
                    (30.0 + k as f32 * 0.0, 36.0),
                    (6.0 + k as f32 * 6.0, 12.0 + k as f32 * 6.0),
                    (0.0, 8.0 + k as f32 * 7.0),
                    &md,
                    Skin::Plaster,
                    seed + 4 + k,
                );
            }
        }
        1 => {
            s.block((-28.0, 28.0), (0.0, 34.0), (0.0, 26.0), &md, Skin::Plaster, seed);
            s.door(0.0, 0.0, 0.0, 12.0, 20.0, &tm, &gl, [196, 90, 70]);
            s.block((-30.0, 30.0), (-2.0, 36.0), (26.0, 30.0), &md, Skin::Polished, seed + 1);
            s.block((-18.0, 18.0), (4.0, 30.0), (30.0, 54.0), &md, Skin::Plaster, seed + 2);
            s.window(-6.0, 4.0, 36.0, 10.0, 12.0, &tm, &gl);
            s.block((-20.0, 20.0), (2.0, 32.0), (54.0, 58.0), &md, Skin::Polished, seed + 3);
        }
        _ => {
            s.block((-34.0, 34.0), (-4.0, 36.0), (0.0, 3.0), &md, Skin::Slabs(12.0, 6.0), seed);
            s.drum(0.0, 16.0, 24.0, 14.0, 3.0, 18.0, &md, Skin::Plaster, seed + 1);
            s.door(0.0, 3.0, 3.0, 11.0, 15.0, &tm, &gl, [196, 90, 70]);
            s.dome(0.0, 16.0, 18.0, 25.0, 30.0, 14.0, &md, 0, seed + 2);
        }
    }
    s.finish()
}

/// A Persian house with a wind catcher, enterable. `v % 3`: 0 a tower of four slit openings on the corner; 1 a taller,
/// narrower tower with a pointed top; 2 a house with two small towers. The door is in the middle of the front.
pub fn badgir(v: u32) -> Sprite {
    let seed = v * 19 + 3;
    let (md, tm, gl, bl) = (mud(), timber(), gloom(), glaze());
    let mut s = Sc::new(180, 190, 90, 176);
    s.block((-38.0, 38.0), (-3.0, 40.0), (0.0, 3.0), &stone(), Skin::Slabs(14.0, 6.0), seed);
    s.block((-34.0, 34.0), (0.0, 34.0), (3.0, 34.0), &md, Skin::Plaster, seed + 1);
    s.door(0.0, 0.0, 3.0, 13.0, 21.0, &tm, &gl, [196, 90, 70]);
    s.window(-22.0, 0.0, 14.0, 7.0, 10.0, &tm, &gl);
    s.window(22.0, 0.0, 14.0, 7.0, 10.0, &tm, &gl);
    s.block((-36.0, 36.0), (-2.0, 36.0), (34.0, 38.0), &md, Skin::Polished, seed + 2);
    let towers: &[(f32, f32)] = match v % 3 {
        2 => &[(-20.0, 20.0), (20.0, 20.0)],
        _ => &[(-12.0, 14.0)],
    };
    for &(x, d) in towers {
        let (w, top) = match v % 3 {
            0 => (11.0f32, 82.0f32),
            1 => (8.0, 100.0),
            _ => (7.0, 70.0),
        };
        s.block((x - w, x + w), (d - w, d + w), (38.0, top), &md, Skin::Plaster, seed + 3);
        for k in 0..3 {
            let z = 44.0 + k as f32 * ((top - 52.0) / 3.0);
            s.front(x - w + 3.0, x + w - 3.0, z, z + 9.0, d - w, &gl, Skin::Plaster, 0.3, seed + 4);
        }
        s.block(
            (x - w - 2.0, x + w + 2.0),
            (d - w - 2.0, d + w + 2.0),
            (top, top + 4.0),
            &md,
            Skin::Polished,
            seed + 5,
        );
        if v % 3 == 1 {
            s.dome(x, d, top + 4.0, w + 2.0, 12.0, w * 0.6, &bl, 0, seed + 6);
        }
    }
    s.finish()
}
