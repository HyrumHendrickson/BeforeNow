use super::*;

/// A ziggurat, the stepped temple tower. `v % 3`: 0 three broad tiers with a triple stair and a blue-glazed shrine; 1 five
/// narrowing tiers of Babylon with a tall glazed temple on top; 2 two tiers of weathered mud brick, the top broken. The
/// shrine on top is not entered.
pub fn ziggurat(v: u32) -> Sprite {
    let seed = v * 23 + 4;
    let (br, md, bl, rl) = (brick(), mud(), glaze(), relief());
    let pal = if v % 3 == 2 { &md } else { &br };
    let mut s = Sc::new(320, 260, 160, 246);
    let (tiers, th) = match v % 3 {
        0 => (3usize, 30.0f32),
        1 => (5, 22.0),
        _ => (2, 34.0),
    };
    let mut z = 0.0;
    for k in 0..tiers {
        let inset = k as f32 * if v % 3 == 1 { 14.0 } else { 22.0 };
        let (hw, d0, d1) = (100.0 - inset, inset * 0.5, 120.0 - inset * 1.4);
        s.block((-hw, hw), (d0, d1), (z, z + th), pal, Skin::Brick, seed + k as u32);
        // recessed panels down the front, as the real tiers have
        let mut x = -hw + 8.0;
        while x < hw - 6.0 {
            s.front(x, x + 3.0, z + 3.0, z + th - 3.0, d0, &gloom(), Skin::Plaster, 0.55, seed + 9);
            x += 14.0;
        }
        s.block((-hw - 2.0, hw + 2.0), (d0 - 2.0, d1 + 2.0), (z + th - 3.0, z + th), pal, Skin::Polished, seed + 10);
        z += th;
        let _ = d1;
    }
    // the great stair up the front of every tier
    let mut zz = 0.0;
    for k in 0..tiers {
        let inset = k as f32 * if v % 3 == 1 { 14.0 } else { 22.0 };
        let d0 = inset * 0.5;
        s.block((-9.0, 9.0), (d0 - 5.0, d0), (zz, zz + th), &stone(), Skin::Slabs(9.0, 3.0), seed + 11);
        if v % 3 == 0 && k == 0 {
            for sg in [-1.0f32, 1.0] {
                s.block(
                    (sg * 70.0 - 9.0, sg * 70.0 + 9.0),
                    (d0 - 5.0, d0),
                    (zz, zz + th),
                    &stone(),
                    Skin::Slabs(9.0, 3.0),
                    seed + 12,
                );
            }
        }
        zz += th;
    }
    // the shrine on top
    let inset = tiers as f32 * if v % 3 == 1 { 14.0 } else { 22.0 };
    let (hw, d0) = ((100.0 - inset).max(20.0) * 0.6, inset * 0.5 + 6.0);
    match v % 3 {
        2 => {
            s.block((-hw, hw * 0.3), (d0, d0 + 24.0), (z, z + 14.0), &md, Skin::Brick, seed + 13);
        }
        _ => {
            let sh = if v % 3 == 1 { 40.0 } else { 26.0 };
            s.block((-hw, hw), (d0, d0 + hw * 1.2), (z, z + sh), &bl, Skin::Brick, seed + 13);
            s.front(-5.0, 5.0, z, z + sh - 8.0, d0, &gloom(), Skin::Plaster, 0.3, seed + 14);
            s.block(
                (-hw - 2.0, hw + 2.0),
                (d0 - 2.0, d0 + hw * 1.2 + 2.0),
                (z + sh, z + sh + 4.0),
                &rl,
                Skin::Polished,
                seed + 15,
            );
        }
    }
    s.finish()
}

/// A winged, human-headed bull that guards a gate. `v % 3`: 0 grey stone; 1 pale alabaster with a gold crown; 2 dark
/// basalt. Seen from the side, its head turned to the front.
pub fn winged_bull(v: u32) -> Sprite {
    let seed = v * 7 + 3;
    let pal = match v % 3 {
        1 => ramp6([226, 218, 196]),
        2 => ramp6([100, 96, 96]),
        _ => ramp6([170, 164, 148]),
    };
    let gold = relief();
    let mut s = Sc::new(110, 120, 55, 108);
    s.block((-24.0, 24.0), (-2.0, 14.0), (0.0, 3.0), &stone(), Skin::Slabs(10.0, 5.0), seed);
    // four legs, and the body over them
    for (x, d) in [(-16.0f32, 2.0f32), (-6.0, 2.0), (6.0, 2.0), (16.0, 2.0)] {
        s.block((x - 2.5, x + 2.5), (d, d + 5.0), (3.0, 16.0), &pal, Skin::Polished, seed + 1);
    }
    s.block((-18.0, 20.0), (0.0, 9.0), (14.0, 32.0), &pal, Skin::Polished, seed + 2);
    // the wing, flat against the east flank, and its curled tip
    s.east_poly(
        20.0,
        &[(0.0, 26.0), (9.0, 26.0), (9.0, 56.0), (4.0, 62.0), (0.0, 50.0)],
        &pal,
        Skin::Polished,
        seed + 3,
    );
    for k in 0..4 {
        let (a, b) = (s.p(20.0, 1.0, 30.0 + k as f32 * 6.0), s.p(20.0, 8.0, 34.0 + k as f32 * 6.0));
        s.cv.line(a.0 as i32, a.1 as i32, b.0 as i32, b.1 as i32, pal[1]);
    }
    // the human head with its beard and tall crown
    s.block((-24.0, -14.0), (0.0, 8.0), (28.0, 44.0), &pal, Skin::Polished, seed + 4);
    s.block((-22.0, -16.0), (-2.0, 0.0), (22.0, 30.0), &pal, Skin::Polished, seed + 5);
    s.front(-22.0, -16.0, 36.0, 38.0, -1.0, &gloom(), Skin::Plaster, 0.3, seed + 6);
    s.block((-25.0, -13.0), (0.0, 8.0), (44.0, 56.0), &gold, Skin::Polished, seed + 7);
    s.block((-23.0, -15.0), (1.0, 7.0), (56.0, 60.0), &gold, Skin::Polished, seed + 8);
    s.finish()
}

/// The audience hall of a palace on its terrace, enterable. `v % 3`: 0 a porch of six slender columns before a hall; 1 the
/// same with a frieze of glazed blue tiles; 2 a smaller hall with two towers. The door is in the middle of the hall's
/// front.
pub fn apadana(v: u32) -> Sprite {
    let seed = v * 31 + 5;
    let (st, gl, bl) = (stone(), gloom(), glaze());
    let mut s = Sc::new(330, 220, 165, 206);
    let hw = if v % 3 == 2 { 70.0f32 } else { 100.0 };
    // the terrace and its great stair
    s.block((-hw - 10.0, hw + 10.0), (-6.0, 74.0), (0.0, 14.0), &ramp6([176, 166, 144]), Skin::Ashlar(22.0, 7.0), seed);
    s.steps((-24.0, 24.0), 4, 3.5, 4.0, 14.0, &st, seed + 1);
    // the hall behind
    s.block((-hw + 8.0, hw - 8.0), (34.0, 70.0), (14.0, 62.0), &st, Skin::Ashlar(18.0, 8.0), seed + 2);
    s.door(0.0, 34.0, 14.0, 18.0, 30.0, &ramp6([150, 140, 120]), &gl, [196, 90, 70]);
    s.window(-hw * 0.5, 34.0, 34.0, 10.0, 14.0, &ramp6([150, 140, 120]), &gl);
    s.window(hw * 0.5, 34.0, 34.0, 10.0, 14.0, &ramp6([150, 140, 120]), &gl);
    if v % 3 == 1 {
        s.front(-hw + 8.0, hw - 8.0, 50.0, 58.0, 33.0, &bl, Skin::Brick, 0.5, seed + 3);
    }
    s.block((-hw + 4.0, hw - 4.0), (30.0, 74.0), (62.0, 68.0), &st, Skin::Polished, seed + 4);
    // the porch: a row of slender fluted columns carrying a roof
    let n = if v % 3 == 2 { 4 } else { 6 };
    for i in 0..n {
        let x = -hw * 0.8 + i as f32 * (hw * 1.6 / (n - 1) as f32);
        s.drum(x, 14.0, 3.5, 2.5, 14.0, 62.0, &st, Skin::Polished, seed + 5);
        s.drum(x, 14.0, 5.0, 3.5, 14.0, 18.0, &st, Skin::Polished, seed + 6);
        s.block((x - 4.0, x + 4.0), (10.0, 18.0), (56.0, 62.0), &st, Skin::Polished, seed + 7);
    }
    s.block((-hw * 0.9, hw * 0.9), (8.0, 22.0), (62.0, 70.0), &st, Skin::Polished, seed + 8);
    if v % 3 == 2 {
        for sg in [-1.0f32, 1.0] {
            let x = sg * (hw - 4.0);
            s.block((x - 9.0, x + 9.0), (38.0, 56.0), (68.0, 100.0), &st, Skin::Ashlar(12.0, 6.0), seed + 9);
            s.front(x - 3.0, x + 3.0, 78.0, 90.0, 38.0, &gl, Skin::Plaster, 0.3, seed + 10);
            s.block((x - 11.0, x + 11.0), (36.0, 58.0), (100.0, 104.0), &st, Skin::Polished, seed + 11);
        }
    }
    s.finish()
}

/// A garden pavilion, enterable. `v % 3`: 0 a square pavilion with a great arched door and a turquoise dome; 1 an octagonal
/// feel with a tall dome and a stepped base; 2 a low pavilion of brick with a flat blue roof. The door is in the middle of
/// the front.
pub fn pavilion(v: u32) -> Sprite {
    let seed = v * 11 + 9;
    let (st, gl, bl) = (stone(), gloom(), glaze());
    let mut s = Sc::new(150, 150, 75, 138);
    s.block((-34.0, 34.0), (-4.0, 36.0), (0.0, 4.0), &ramp6([176, 166, 144]), Skin::Slabs(14.0, 6.0), seed);
    let body = if v % 3 == 2 { brick() } else { st };
    s.block((-26.0, 26.0), (0.0, 30.0), (4.0, 38.0), &body, Skin::Ashlar(12.0, 6.0), seed + 1);
    s.door(0.0, 0.0, 4.0, 15.0, 26.0, &ramp6([150, 140, 120]), &gl, [196, 90, 70]);
    s.block((-28.0, 28.0), (-2.0, 32.0), (38.0, 42.0), &st, Skin::Polished, seed + 2);
    match v % 3 {
        0 => {
            s.drum(0.0, 15.0, 17.0, 11.0, 42.0, 52.0, &st, Skin::Polished, seed + 3);
            s.dome(0.0, 15.0, 52.0, 18.0, 22.0, 11.0, &bl, 0, seed + 4);
        }
        1 => {
            s.drum(0.0, 15.0, 15.0, 10.0, 42.0, 62.0, &st, Skin::Ashlar(10.0, 5.0), seed + 3);
            s.dome(0.0, 15.0, 62.0, 17.0, 28.0, 11.0, &bl, 0, seed + 4);
        }
        _ => {
            s.block((-24.0, 24.0), (2.0, 28.0), (42.0, 46.0), &bl, Skin::Tile, seed + 3);
        }
    }
    s.finish()
}
