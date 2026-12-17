use super::*;

/// A great hall. `v % 3`: 0 an imperial hall of nine bays on a three-tier marble terrace under a double eave of
/// yellow glaze; 1 a middling hall of five bays on a two-tier terrace with a single blue-glazed eave; 2 a small hall of
/// three bays with a grey tile roof and a jade ridge. The door is in the middle of the south wall.
pub fn imperial_hall(v: u32) -> Sprite {
    let seed = v * 17 + 4;
    let (red, tim, mar) = (vermilion(), timber(), marble());
    let mut s = Sc::new(340, 230, 160, 216);
    let (hw, tiers, roofp, double) = match v % 3 {
        0 => (120.0f32, 3u32, glaze(), true),
        1 => (88.0, 2, azure(), false),
        _ => (60.0, 1, tile(), false),
    };
    let z0 = terrace(&mut s, hw + 16.0, -12.0, 60.0, tiers, seed);
    let wh = 34.0;
    s.block((-hw, hw), (0.0, 44.0), (z0, z0 + wh), &red, Skin::Plaster, seed + 1);
    // lattice windows between the posts
    let bays = (hw / 15.0) as i32;
    let xs: Vec<f32> = (-bays..=bays).map(|i| i as f32 * hw / bays as f32).collect();
    posts(&mut s, &xs, -2.0, z0, z0 + wh, &red, seed + 2);
    for pair in xs.windows(2) {
        let x = (pair[0] + pair[1]) * 0.5;
        if x.abs() < 14.0 {
            continue;
        }
        s.front(x - 5.0, x + 5.0, z0 + 8.0, z0 + 26.0, 0.0, &tim, Skin::Planks, 0.34, seed + 3);
        s.front(x - 3.0, x + 3.0, z0 + 11.0, z0 + 23.0, 0.0, &ramp6([250, 224, 150]), Skin::Plaster, 0.55, seed + 4);
    }
    s.door(0.0, 0.0, z0, 22.0, 26.0, &red, &tim, [236, 190, 70]);
    // a gilt tablet over the door
    s.front(-8.0, 8.0, z0 + 28.0, z0 + wh - 3.0, 0.0, &gilt(), Skin::Polished, 0.6, seed + 5);
    roof(&mut s, (-hw, hw), (0.0, 44.0), z0 + wh, 18.0, 12.0, &roofp, seed + 6);
    if double {
        // a second wall and a second, smaller eave on top
        s.block((-hw + 28.0, hw - 28.0), (10.0, 34.0), (z0 + wh + 16.0, z0 + wh + 40.0), &red, Skin::Plaster, seed + 7);
        for x in [-30.0f32, -10.0, 10.0, 30.0] {
            s.front(x - 3.0, x + 3.0, z0 + wh + 22.0, z0 + wh + 34.0, 10.0, &tim, Skin::Planks, 0.34, seed + 8);
        }
        roof(&mut s, (-hw + 28.0, hw - 28.0), (10.0, 34.0), z0 + wh + 40.0, 16.0, 11.0, &roofp, seed + 9);
    }
    // marble steps up the middle
    s.steps((-22.0, 22.0), tiers as i32 + 1, 4.0, 4.0, z0, &mar, seed + 10);
    s.finish()
}

/// A pagoda. `v % 3`: 0 five tiers of vermilion walls under yellow eaves on a marble base; 1 seven tiers of grey brick
/// under tile eaves, narrowing in a smooth line; 2 three tiers of jade glaze with gilt corners. A door in the lowest
/// tier, a finial of stacked gilt rings on top.
pub fn tier_pagoda(v: u32) -> Sprite {
    let seed = v * 23 + 9;
    let (red, tim, mar, gl) = (vermilion(), timber(), marble(), gilt());
    let mut s = Sc::new(220, 300, 100, 288);
    let (n, hw0, wall_pal, roof_pal, th) = match v % 3 {
        0 => (5usize, 30.0f32, vermilion(), glaze(), 24.0f32),
        1 => (7, 28.0, brick(), tile(), 20.0),
        _ => (3, 32.0, jade(), jade(), 30.0),
    };
    // the marble base
    s.block((-hw0 - 12.0, hw0 + 12.0), (-6.0, 2.0 * hw0 * 0.9 + 8.0), (0.0, 5.0), &mar, Skin::Slabs(14.0, 6.0), seed);
    s.block(
        (-hw0 - 7.0, hw0 + 7.0),
        (-2.0, 2.0 * hw0 * 0.9 + 4.0),
        (5.0, 10.0),
        &mar,
        Skin::Slabs(14.0, 6.0),
        seed + 1,
    );
    let mut z = 10.0;
    for k in 0..n {
        let hw = hw0 - k as f32 * (hw0 * 0.55 / n as f32);
        let d1 = 2.0 * hw * 0.9;
        s.block(
            (-hw, hw),
            (0.0, d1),
            (z, z + th),
            &wall_pal,
            if v % 3 == 1 { Skin::Brick } else { Skin::Plaster },
            seed + 2 + k as u32,
        );
        if k == 0 {
            s.door(0.0, 0.0, z, 14.0, 20.0, &wall_pal, &tim, [236, 190, 70]);
        } else {
            s.front(-4.0, 4.0, z + 7.0, z + th - 6.0, 0.0, &tim, Skin::Planks, 0.3, seed + 3);
        }
        if v % 3 == 0 {
            let xs = [-hw + 3.0, hw - 3.0];
            posts(&mut s, &xs, -1.0, z, z + th, &red, seed + 4);
        }
        roof(&mut s, (-hw, hw), (0.0, d1), z + th, 9.0, 9.0, &roof_pal, seed + 5 + k as u32);
        z += th + 9.0 - 2.0;
    }
    // the finial: a stack of gilt rings and a tip
    let hwt = hw0 - hw0 * 0.55;
    let (cx, cy) = s.p(0.0, hwt * 0.9, z + 6.0);
    for k in 0..5 {
        let w = 4 - k / 2;
        s.cv.rect(cx as i32 - w, cy as i32 - k * 4, w * 2 + 1, 3, gl[if k % 2 == 0 { 4 } else { 3 }]);
    }
    s.cv.rect(cx as i32, cy as i32 - 26, 1, 8, gl[5]);
    s.finish()
}

/// A tea house. `v % 3`: 0 a one-storey house with an upturned grey roof, a lattice front and hanging red lanterns; 1 a
/// two-storey house with a balcony and a hip roof over each floor; 2 a house of white walls and a round moon door beside
/// the real door, a roof of jade tile. The door is in the middle of the south wall.
pub fn tea_pavilion(v: u32) -> Sprite {
    let seed = v * 29 + 7;
    let (red, tim, wh) = (vermilion(), timber(), ramp6([240, 234, 218]));
    let mut s = Sc::new(220, 190, 100, 176);
    match v % 3 {
        0 => {
            s.block((-44.0, 44.0), (-4.0, 4.0), (0.0, 4.0), &marble(), Skin::Slabs(14.0, 6.0), seed);
            s.block((-40.0, 40.0), (0.0, 30.0), (4.0, 34.0), &red, Skin::Plaster, seed + 1);
            posts(&mut s, &[-38.0, -19.0, 19.0, 38.0], -1.0, 4.0, 34.0, &red, seed + 2);
            for x in [-29.0f32, 29.0] {
                s.front(x - 6.0, x + 6.0, 11.0, 28.0, 0.0, &tim, Skin::Planks, 0.34, seed + 3);
                s.front(x - 4.0, x + 4.0, 14.0, 25.0, 0.0, &ramp6([250, 224, 150]), Skin::Plaster, 0.55, seed + 4);
            }
            s.door(0.0, 0.0, 4.0, 20.0, 24.0, &red, &tim, [236, 190, 70]);
            roof(&mut s, (-40.0, 40.0), (0.0, 30.0), 34.0, 16.0, 10.0, &tile(), seed + 5);
            for x in [-30.0f32, 0.0, 30.0] {
                let (lx, ly) = s.p(x, -8.0, 30.0);
                s.cv.line(lx as i32, ly as i32 - 4, lx as i32, ly as i32, [60, 40, 30]);
                lump(&mut s.cv, lx, ly + 3.0, 3.0, 4.0, &red, seed + 6, 0.05, 0.0, 0.0);
            }
        }
        1 => {
            s.block((-36.0, 36.0), (0.0, 28.0), (0.0, 30.0), &red, Skin::Plaster, seed);
            posts(&mut s, &[-34.0, 34.0], -1.0, 0.0, 30.0, &red, seed + 1);
            s.door(0.0, 0.0, 0.0, 18.0, 22.0, &red, &tim, [236, 190, 70]);
            for x in [-22.0f32, 22.0] {
                s.window(x, 0.0, 10.0, 8.0, 12.0, &red, &tim);
            }
            roof(&mut s, (-40.0, 40.0), (-2.0, 30.0), 30.0, 8.0, 8.0, &tile(), seed + 2);
            s.block((-30.0, 30.0), (2.0, 24.0), (36.0, 62.0), &wh, Skin::Plaster, seed + 3);
            s.block((-34.0, 34.0), (-8.0, 2.0), (36.0, 38.0), &tim, Skin::Planks, seed + 4);
            for x in [-30.0f32, -15.0, 0.0, 15.0, 30.0] {
                s.block((x - 1.0, x + 1.0), (-8.0, -6.0), (38.0, 46.0), &red, Skin::Polished, seed + 5);
            }
            for x in [-16.0f32, 16.0] {
                s.front(x - 5.0, x + 5.0, 44.0, 58.0, 2.0, &tim, Skin::Planks, 0.34, seed + 6);
            }
            roof(&mut s, (-34.0, 34.0), (0.0, 26.0), 62.0, 14.0, 10.0, &tile(), seed + 7);
        }
        _ => {
            s.block((-36.0, 36.0), (0.0, 28.0), (0.0, 32.0), &wh, Skin::Plaster, seed);
            s.door(-14.0, 0.0, 0.0, 16.0, 24.0, &red, &tim, [236, 190, 70]);
            // the moon door: a round opening framed in timber
            let (mx, my) = s.p(18.0, 0.0, 17.0);
            for dy in -9..=9 {
                for dx in -9..=9 {
                    let r = ((dx * dx + dy * dy) as f32).sqrt();
                    if r < 9.5 {
                        s.cv.set(mx as i32 + dx, my as i32 + dy, if r > 7.8 { tim[3] } else { [34, 34, 40] });
                    }
                }
            }
            roof(&mut s, (-40.0, 40.0), (-2.0, 30.0), 32.0, 18.0, 10.0, &jade(), seed + 1);
            s.block((-36.0, 36.0), (-8.0, -2.0), (0.0, 3.0), &marble(), Skin::Slabs(14.0, 6.0), seed + 2);
        }
    }
    s.finish()
}

/// An open pavilion in a garden, no door, you walk past it. `v % 3`: 0 a square kiosk with four posts and a hip
/// roof; 1 a taller kiosk with a double roof; 2 a pavilion on a marble terrace with a balustrade.
pub fn gazebo(v: u32) -> Sprite {
    let seed = v * 11 + 5;
    let (red, mar) = (vermilion(), marble());
    let mut s = Sc::new(160, 140, 70, 128);
    let base = if v % 3 == 2 { 12.0 } else { 3.0 };
    s.block((-34.0, 34.0), (-4.0, 30.0), (0.0, base), &mar, Skin::Slabs(14.0, 6.0), seed);
    let (h, ov, rp) = match v % 3 {
        0 => (32.0f32, 10.0f32, tile()),
        1 => (38.0, 9.0, jade()),
        _ => (30.0, 10.0, glaze()),
    };
    for (x, d) in [(-26.0f32, 2.0f32), (26.0, 2.0), (-26.0, 22.0), (26.0, 22.0)] {
        s.block((x - 2.0, x + 2.0), (d - 2.0, d + 2.0), (base, base + h), &red, Skin::Polished, seed + 1);
    }
    // the roof and its beams
    s.block((-30.0, 30.0), (-2.0, 2.0), (base + h - 6.0, base + h - 2.0), &red, Skin::Polished, seed + 2);
    roof(&mut s, (-30.0, 30.0), (-2.0, 26.0), base + h, 14.0, ov, &rp, seed + 3);
    if v % 3 == 1 {
        roof(&mut s, (-14.0, 14.0), (6.0, 18.0), base + h + 14.0, 10.0, 6.0, &rp, seed + 4);
    }
    if v % 3 == 2 {
        for x in [-24.0f32, -12.0, 0.0, 12.0, 24.0] {
            s.block((x - 1.0, x + 1.0), (-3.0, -1.0), (base, base + 6.0), &mar, Skin::Polished, seed + 5);
        }
    }
    s.finish()
}
