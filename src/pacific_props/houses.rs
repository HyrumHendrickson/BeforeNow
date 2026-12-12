use super::*;

/// A carved meeting house, enterable. `v % 3`: 0 red-ochre front with a carved head at the apex and a porch of two
/// carved posts; 1 a dark house with white and black woven panels; 2 a broad house with a deep porch and two windows.
/// The door is on the left of the front, the window on the right.
pub fn wharenui(v: u32) -> Sprite {
    let seed = v * 17 + 4;
    let (och, tim, pl, gl, bl) = (ochre(), timber(), pale(), gloom(), black());
    let mut s = Sc::new(300, 190, 140, 176);
    let hw = match v % 3 {
        0 => 56.0f32,
        1 => 60.0,
        _ => 72.0,
    };
    let (wall, rise, dep) = (24.0f32, 26.0f32, 60.0f32);
    let body = if v % 3 == 1 { &bl } else { &pl };
    s.block((-hw - 6.0, hw + 6.0), (-14.0, dep + 6.0), (0.0, 5.0), &basalt(), Skin::Slabs(14.0, 6.0), seed);
    s.block((-hw, hw), (0.0, dep), (5.0, 5.0 + wall), body, Skin::Planks, seed + 1);
    // woven panels on the front wall
    let panel = if v % 3 == 1 { ramp6([226, 218, 196]) } else { ochre() };
    let mut x = -hw + 6.0;
    while x < hw - 8.0 {
        if (x - (-hw * 0.4)).abs() > 14.0 {
            s.front(x, x + 8.0, 9.0, 5.0 + wall - 4.0, 0.0, &panel, Skin::Planks, 0.45, seed + 2);
        }
        x += 14.0;
    }
    s.door(-hw * 0.4, 0.0, 5.0, 16.0, wall - 6.0, &tim, &gl, [196, 90, 70]);
    s.window(hw * 0.4, 0.0, 12.0, 14.0, 10.0, &tim, &bl);
    if v % 3 == 2 {
        s.window(hw * 0.7, 0.0, 12.0, 10.0, 10.0, &tim, &bl);
    }
    // the roof, ridge north-south, with the front gable in ochre
    s.gable_d((-hw - 4.0, hw + 4.0), (0.0, dep), 5.0 + wall, rise, &och, &thatch(), seed + 3);
    // the verandah: a beam on two carved posts
    let pd = -10.0;
    s.block((-hw - 2.0, hw + 2.0), (pd, pd + 8.0), (5.0 + wall - 4.0, 5.0 + wall), &och, Skin::Planks, seed + 4);
    for sg in [-1.0f32, 1.0] {
        s.block(
            (sg * (hw - 4.0) - 2.5, sg * (hw - 4.0) + 2.5),
            (pd, pd + 5.0),
            (5.0, 5.0 + wall - 4.0),
            &och,
            Skin::Planks,
            seed + 5,
        );
    }
    // the carved head at the apex, and the barge boards' koru
    let top = 5.0 + wall + rise;
    let (ax, ay) = s.p(0.0, 0.0, top + 4.0);
    lump(&mut s.cv, ax, ay, 4.0, 4.5, &ramp6([236, 230, 212]), seed + 6, 0.06, 0.0, 0.0);
    s.cv.rect(ax as i32 - 2, ay as i32 - 1, 2, 2, [20, 20, 20]);
    s.cv.rect(ax as i32 + 1, ay as i32 - 1, 2, 2, [20, 20, 20]);
    s.cv.set(ax as i32, ay as i32 + 2, [190, 40, 40]);
    for (i, f) in [0.3f32, 0.55, 0.78].into_iter().enumerate() {
        for sg in [-1.0f32, 1.0] {
            let (kx, ky) = s.p(sg * hw * (1.0 - f) * 0.9, 0.0, 5.0 + wall + rise * f - 4.0);
            koru(&mut s.cv, kx, ky, 3.0 - i as f32 * 0.4, [236, 224, 190]);
        }
    }
    s.steps((-hw * 0.4 - 12.0, -hw * 0.4 + 12.0), 2, 2.0, 4.0, 5.0, &basalt(), seed + 7);
    s.finish()
}

/// A raised storehouse. `v % 3`: 0 a carved front in red ochre with a small hatch; 1 a plain house with a koru frieze;
/// 2 a tall house on long legs with a carved head on its front. It stands on posts and is not entered.
pub fn pataka(v: u32) -> Sprite {
    let seed = v * 13 + 5;
    let (och, tim, pl, gl) = (ochre(), timber(), pale(), gloom());
    let mut s = Sc::new(150, 170, 70, 158);
    let leg = if v % 3 == 2 { 34.0f32 } else { 22.0 };
    for (x, d) in [(-22.0f32, 2.0f32), (22.0, 2.0), (-22.0, 26.0), (22.0, 26.0)] {
        s.block((x - 2.5, x + 2.5), (d, d + 5.0), (0.0, leg), &tim, Skin::Planks, seed);
    }
    // a rat guard on each front post
    for x in [-22.0f32, 22.0] {
        s.block((x - 5.0, x + 5.0), (0.0, 9.0), (leg - 8.0, leg - 6.0), &tim, Skin::Planks, seed + 1);
    }
    s.block((-28.0, 28.0), (-2.0, 32.0), (leg, leg + 4.0), &tim, Skin::Planks, seed + 2);
    let body = if v % 3 == 0 { &och } else { &pl };
    s.block((-26.0, 26.0), (0.0, 30.0), (leg + 4.0, leg + 30.0), body, Skin::Planks, seed + 3);
    s.window(-8.0, 0.0, leg + 8.0, 12.0, 10.0, &tim, &gl);
    s.gable_d((-30.0, 30.0), (0.0, 30.0), leg + 30.0, 22.0, &och, &thatch(), seed + 4);
    let (cx, cy) = s.p(0.0, 0.0, leg + 40.0);
    match v % 3 {
        2 => {
            lump(&mut s.cv, cx, cy, 5.0, 5.0, &ramp6([236, 230, 212]), seed + 5, 0.06, 0.0, 0.0);
            s.cv.rect(cx as i32 - 2, cy as i32 - 1, 2, 2, [20, 20, 20]);
            s.cv.rect(cx as i32 + 1, cy as i32 - 1, 2, 2, [20, 20, 20]);
        }
        _ => {
            for i in 0..4 {
                let (kx, ky) = s.p(-18.0 + i as f32 * 12.0, 0.0, leg + 17.0);
                koru(&mut s.cv, kx, ky, 3.5, if v % 3 == 0 { [236, 224, 190] } else { [158, 54, 42] });
            }
        }
    }
    s.finish()
}

/// A Samoan round house, enterable. `v % 3`: 0 a domed thatch on a ring of posts over a basalt floor; 1 a tall dome with
/// a second tier; 2 a long oval house with a hipped thatch. The door is in the middle of the front.
pub fn fale(v: u32) -> Sprite {
    let seed = v * 11 + 8;
    let (th, tim, pl, gl) = (thatch(), timber(), pale(), gloom());
    let mut s = Sc::new(190, 150, 90, 138);
    match v % 3 {
        2 => {
            s.block((-54.0, 54.0), (-6.0, 36.0), (0.0, 6.0), &basalt(), Skin::Slabs(14.0, 6.0), seed);
            s.block((-44.0, 44.0), (2.0, 28.0), (6.0, 24.0), &pl, Skin::Planks, seed + 1);
            s.door(0.0, 2.0, 6.0, 14.0, 16.0, &tim, &gl, [196, 90, 70]);
            for i in 0..5 {
                let x = -42.0 + i as f32 * 21.0;
                s.block((x - 1.5, x + 1.5), (-4.0, -1.0), (6.0, 25.0), &tim, Skin::Planks, seed + 2);
            }
            s.hip((-48.0, 48.0), (-4.0, 30.0), 24.0, 26.0, 3.0, &th, seed + 3);
        }
        _ => {
            s.block((-40.0, 40.0), (-4.0, 38.0), (0.0, 6.0), &basalt(), Skin::Slabs(14.0, 6.0), seed);
            s.drum(0.0, 18.0, 28.0, 15.0, 6.0, 20.0, &pl, Skin::Planks, seed + 1);
            s.door(0.0, 3.0, 6.0, 14.0, 13.0, &tim, &gl, [196, 90, 70]);
            for k in 0..9 {
                let a = PI * (0.1 + 0.8 * k as f32 / 8.0);
                let (px, pd) = (a.cos() * 30.0, 18.0 - a.sin() * 16.0);
                s.block((px - 1.5, px + 1.5), (pd - 1.5, pd + 1.5), (6.0, 21.0), &tim, Skin::Planks, seed + 2);
            }
            let (r, h) = if v % 3 == 0 { (40.0f32, 36.0f32) } else { (36.0, 26.0) };
            s.dome(0.0, 18.0, 20.0, r, h, r * 0.55, &th, 0, seed + 3);
            if v % 3 == 1 {
                s.dome(0.0, 18.0, 44.0, 20.0, 24.0, 11.0, &th, 0, seed + 4);
            }
        }
    }
    s.finish()
}

/// A palisade of a fortified village (pa): sharpened posts lashed to rails, the tops painted ochre. `v % 3`: 0 plain; 1 with
/// a carved head on every fourth post; 2 tall, with a watch platform at one end.
pub fn palisade(v: u32) -> Sprite {
    let seed = v * 9 + 3;
    let (tim, och) = (timber(), ochre());
    let mut s = Sc::new(190, 120, 90, 108);
    let n = 14;
    for i in 0..n {
        let x = -78.0 + i as f32 * 12.0;
        let h = if v % 3 == 2 { 44.0 } else { 32.0 } + rnd(i, 1, seed) * 6.0;
        s.block((x - 3.0, x + 3.0), (0.0, 6.0), (0.0, h), &tim, Skin::Planks, seed + i as u32);
        s.block((x - 2.0, x + 2.0), (1.0, 5.0), (h, h + 4.0), &tim, Skin::Planks, seed + 1);
        s.block((x - 1.0, x + 1.0), (2.0, 4.0), (h + 4.0, h + 7.0), &och, Skin::Planks, seed + 2);
        if v % 3 == 1 && i % 4 == 2 {
            let (cx, cy) = s.p(x, 0.0, h + 11.0);
            lump(&mut s.cv, cx, cy, 3.5, 4.0, &ramp6([236, 230, 212]), seed + 3, 0.06, 0.0, 0.0);
            s.cv.set(cx as i32 - 1, cy as i32, [20, 20, 20]);
            s.cv.set(cx as i32 + 1, cy as i32, [20, 20, 20]);
        }
    }
    s.block((-82.0, 82.0), (-1.0, 3.0), (12.0, 15.0), &pale(), Skin::Planks, seed + 4);
    s.block((-82.0, 82.0), (-1.0, 3.0), (24.0, 27.0), &pale(), Skin::Planks, seed + 5);
    if v % 3 == 2 {
        s.block((52.0, 84.0), (-2.0, 12.0), (34.0, 38.0), &pale(), Skin::Planks, seed + 6);
    }
    s.finish()
}
