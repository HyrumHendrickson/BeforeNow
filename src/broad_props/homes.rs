use super::*;

/// A tipi, enterable: a cone of painted hides on crossed poles, the smoke flaps at the top, a door flap of darker hide.
/// `v % 3`: 0 plain hide with a red band round the foot and a sun disc; 1 striped, with a black top from the smoke of the
/// fire; 2 painted with a row of zigzags and four small figures.
pub fn tipi(v: u32) -> Sprite {
    let seed = v * 11 + 3;
    let hide = ramp6([226, 208, 170]);
    let mut cv = Cv::new(90, 110);
    let (cx, base, h, rx) = (45.0f32, 98.0f32, 82.0f32, 22.0f32);
    for y in (base - h) as i32..=(base + 6.0) as i32 {
        let t = ((base - y as f32) / h).clamp(0.0, 1.0);
        let w = rx * (1.0 - t);
        let yy = y as f32 - base;
        // the base is an ellipse: below the base line the cone's rim curves
        let w = if yy > 0.0 { rx * (1.0 - (yy / 6.0).powi(2)).max(0.0).sqrt() } else { w };
        for px in (cx - w).floor() as i32..=(cx + w).ceil() as i32 {
            let u = ((px as f32 + 0.5 - cx) / w.max(0.5)).clamp(-1.0, 1.0);
            let l = 0.58 + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.36 - 0.2
                + (rnd(px / 2, y / 2, seed) - 0.5) * 0.05;
            let col = match v % 3 {
                0 if t < 0.12 => [190, 60, 44],
                1 if t > 0.82 => [50, 44, 42],
                1 if ((t * 14.0) as i32) % 3 == 0 && t < 0.7 => [176, 96, 60],
                2 if t < 0.2 && ((px + y) / 4) % 2 == 0 => [60, 100, 150],
                _ => hide[tone(l, px, y, 0.3)],
            };
            cv.set(
                px,
                y,
                if col == hide[tone(l, px, y, 0.3)] { col } else { crate::canvas::shade(col, 0.7 + l * 0.5) },
            );
        }
    }
    // the sun disc (v0) and little figures (v2)
    if v % 3 == 0 {
        lump(&mut cv, cx - 3.0, base - 44.0, 5.0, 5.0, &ramp6([226, 170, 60]), seed, 0.04, 0.0, 0.0);
    } else if v % 3 == 2 {
        for i in 0..4 {
            let (px, py) = (cx - 10.0 + i as f32 * 6.0, base - 34.0);
            cv.rect(px as i32, py as i32, 2, 5, [50, 44, 42]);
            cv.rect(px as i32 - 1, py as i32 + 1, 4, 1, [50, 44, 42]);
        }
    }
    // the door flap, the poles crossing above the smoke flaps
    cv.poly(
        &[(cx - 6.0, base + 2.0), (cx + 6.0, base + 2.0), (cx + 4.0, base - 18.0), (cx - 4.0, base - 18.0)],
        [60, 46, 38],
    );
    cv.rect(cx as i32 - 3, base as i32 - 16, 6, 14, [30, 24, 24]);
    for sg in [-1.0f32, 1.0] {
        cv.line(
            (cx + sg * 2.0) as i32,
            (base - h) as i32,
            (cx + sg * 9.0) as i32,
            (base - h - 14.0) as i32,
            [120, 90, 60],
        );
    }
    cv.rect(cx as i32 - 18, base as i32 + 6, 36, 1, [70, 80, 50]);
    finish(cv, cx as i32, base as i32 + 7)
}

/// A wigwam, enterable: a domed frame of bent saplings under sheets of birch bark. `v % 3`: 0 round with a smoke hole; 1
/// longer, with a bark door flap; 2 with a fish rack beside it.
pub fn wigwam(v: u32) -> Sprite {
    let seed = v * 13 + 5;
    let (bark, tm, gl) = (ramp6([204, 176, 134]), timber(), gloom());
    let mut s = Sc::new(150, 120, 70, 108);
    s.block((-34.0, 34.0), (-4.0, 36.0), (0.0, 2.0), &ramp6([150, 130, 100]), Skin::Slabs(12.0, 6.0), seed);
    let rx = if v % 3 == 1 { 32.0f32 } else { 26.0 };
    s.drum(0.0, 16.0, rx, 14.0, 2.0, 14.0, &bark, Skin::Planks, seed + 1);
    s.door(0.0, 2.0, 2.0, 11.0, 12.0, &tm, &gl, [196, 90, 70]);
    s.dome(0.0, 16.0, 14.0, rx + 4.0, 26.0, 16.0, &bark, 6, seed + 2);
    if v % 3 == 2 {
        for x in [-52.0f32, -40.0] {
            let (px, py) = s.p(x, 8.0, 0.0);
            s.cv.rect(px as i32, py as i32 - 18, 2, 18, tm[3]);
        }
        let (a, b) = (s.p(-52.0, 8.0, 14.0), s.p(-40.0, 8.0, 14.0));
        s.cv.line(a.0 as i32, a.1 as i32, b.0 as i32, b.1 as i32, tm[4]);
        for i in 0..4 {
            s.cv.line(a.0 as i32 + 2 + i * 3, a.1 as i32, a.0 as i32 + 2 + i * 3, a.1 as i32 + 7, [200, 120, 90]);
        }
    }
    s.finish()
}

/// A bark longhouse, enterable: a long house under a vaulted roof of elm bark, the smoke holes along the ridge. `v % 3`:
/// 0 plain; 1 with a painted frieze of animals at the eave; 2 a house with a porch at the end. The door is in the middle of
/// the long south wall.
pub fn bark_longhouse(v: u32) -> Sprite {
    let seed = v * 17 + 4;
    let (bk, tm, gl, rf) = (ramp6([164, 124, 88]), timber(), gloom(), ramp6([150, 116, 80]));
    let mut s = Sc::new(260, 150, 130, 138);
    s.block((-84.0, 84.0), (-4.0, 44.0), (0.0, 2.0), &ramp6([140, 126, 100]), Skin::Slabs(14.0, 6.0), seed);
    s.block((-78.0, 78.0), (0.0, 36.0), (2.0, 20.0), &bk, Skin::Planks, seed + 1);
    s.door(0.0, 0.0, 2.0, 12.0, 16.0, &tm, &gl, [196, 90, 70]);
    if v % 3 == 1 {
        for i in 0..8 {
            let x = -66.0 + i as f32 * 18.0;
            if x.abs() > 16.0 {
                s.front(x, x + 8.0, 8.0, 15.0, -0.5, &ramp6([186, 60, 44]), Skin::Plaster, 0.5, seed + 2);
            }
        }
    }
    s.gable_x((-78.0, 78.0), (-2.0, 38.0), 20.0, 18.0, 4.0, 3.0, &rf, &bk, seed + 3);
    for i in 0..5 {
        let (px, py) = s.p(-56.0 + i as f32 * 28.0, 18.0, 38.0);
        s.cv.rect(px as i32 - 2, py as i32 - 1, 4, 2, [40, 34, 32]);
    }
    if v % 3 == 2 {
        s.block((-30.0, 30.0), (-14.0, 0.0), (2.0, 4.0), &tm, Skin::Planks, seed + 4);
        for x in [-28.0f32, 28.0] {
            s.block((x - 2.0, x + 2.0), (-12.0, -8.0), (4.0, 22.0), &tm, Skin::Planks, seed + 5);
        }
        s.block((-32.0, 32.0), (-14.0, 0.0), (22.0, 25.0), &rf, Skin::Planks, seed + 6);
    }
    s.finish()
}

/// A pueblo of adobe, enterable: houses stacked in steps, each roof the floor of the next, ladders poking up, the ends of
/// roof beams showing in the walls. `v % 3`: 0 three tiers; 1 two tiers, wide; 2 with a round kiva in front. The door is
/// on the ground floor, in the middle.
pub fn pueblo(v: u32) -> Sprite {
    let seed = v * 19 + 6;
    let (ad, tm, gl) = (adobe(), timber(), gloom());
    let mut s = Sc::new(180, 160, 90, 148);
    let hw = if v % 3 == 1 { 44.0f32 } else { 36.0 };
    s.block((-hw, hw), (0.0, 30.0), (0.0, 24.0), &ad, Skin::Plaster, seed);
    s.door(0.0, 0.0, 0.0, 12.0, 17.0, &tm, &gl, [196, 90, 70]);
    s.window(-hw * 0.6, 0.0, 12.0, 7.0, 8.0, &tm, &gl);
    s.window(hw * 0.6, 0.0, 12.0, 7.0, 8.0, &tm, &gl);
    s.block((-hw - 2.0, hw + 2.0), (-2.0, 32.0), (24.0, 27.0), &ad, Skin::Polished, seed + 1);
    // the viga ends
    for i in 0..6 {
        let x = -hw + 6.0 + i as f32 * (hw * 2.0 - 12.0) / 5.0;
        s.front(x - 1.0, x + 1.0, 20.0, 22.0, -1.0, &tm, Skin::Plaster, 0.5, seed + 2);
    }
    let tiers = if v % 3 == 1 { 2 } else { 3 };
    let mut z = 27.0;
    let mut w = hw - 10.0;
    for k in 1..tiers {
        s.block((-w, w * 0.6), (6.0, 30.0), (z, z + 22.0), &ad, Skin::Plaster, seed + 3 + k);
        s.window(-w * 0.4, 6.0, z + 8.0, 7.0, 8.0, &tm, &gl);
        s.block((-w - 2.0, w * 0.6 + 2.0), (4.0, 32.0), (z + 22.0, z + 25.0), &ad, Skin::Polished, seed + 6);
        z += 25.0;
        w -= 12.0;
    }
    // a ladder against the first roof
    let (a, b) = (s.p(hw - 6.0, -2.0, 0.0), s.p(hw - 6.0, -2.0, 27.0));
    s.cv.line(a.0 as i32, a.1 as i32, b.0 as i32 + 2, b.1 as i32, tm[3]);
    s.cv.line(a.0 as i32 + 3, a.1 as i32, b.0 as i32 + 5, b.1 as i32, tm[3]);
    for k in 1..6 {
        let (x0, y0) = (a.0 + (b.0 - a.0) * k as f32 / 6.0, a.1 + (b.1 - a.1) * k as f32 / 6.0);
        s.cv.line(x0 as i32, y0 as i32, x0 as i32 + 3, y0 as i32, tm[4]);
    }
    if v % 3 == 2 {
        // a second ladder on the upper roof
        let (a, b) = (s.p(-hw + 14.0, 6.0, 27.0), s.p(-hw + 14.0, 6.0, 50.0));
        s.cv.line(a.0 as i32, a.1 as i32, b.0 as i32, b.1 as i32, tm[3]);
    }
    s.finish()
}

/// A cliff dwelling, enterable: a sheer wall of red rock hollowed into a great arched alcove, and a small adobe house in the
/// shadow of the overhang, its roof under the rock. `v % 3`: 0 one house and a tower; 1 two houses; 2 a round tower. The
/// door is on the ground, in the middle.
pub fn cliff_dwelling(v: u32) -> Sprite {
    let seed = v * 23 + 3;
    let (rk, ad, tm, gl) = (ramp6([188, 100, 66]), adobe(), timber(), gloom());
    let mut s = Sc::new(220, 190, 110, 176);
    s.block((-76.0, 76.0), (0.0, 26.0), (0.0, 90.0), &rk, Skin::Ashlar(30.0, 10.0), seed);
    // the alcove: a deep shadow in the face with a lit lip over it
    s.front(-52.0, 52.0, 0.0, 54.0, -0.5, &gl, Skin::Plaster, 0.22, seed + 1);
    s.block((-56.0, 56.0), (-6.0, 6.0), (54.0, 62.0), &rk, Skin::Polished, seed + 2);
    // the houses in the alcove
    s.block((-22.0, 22.0), (2.0, 20.0), (0.0, 22.0), &ad, Skin::Plaster, seed + 3);
    s.door(0.0, 2.0, 0.0, 11.0, 15.0, &tm, &gl, [196, 90, 70]);
    s.block((-24.0, 24.0), (0.0, 22.0), (22.0, 25.0), &ad, Skin::Polished, seed + 4);
    match v % 3 {
        0 => {
            s.block((-44.0, -26.0), (4.0, 20.0), (0.0, 32.0), &ad, Skin::Plaster, seed + 5);
            s.window(-35.0, 4.0, 20.0, 6.0, 7.0, &tm, &gl);
        }
        1 => {
            s.block((26.0, 46.0), (4.0, 20.0), (0.0, 26.0), &ad, Skin::Plaster, seed + 5);
            s.block((-46.0, -26.0), (4.0, 20.0), (0.0, 26.0), &ad, Skin::Plaster, seed + 6);
        }
        _ => {
            s.drum(34.0, 12.0, 11.0, 7.0, 0.0, 38.0, &ad, Skin::Plaster, seed + 5);
        }
    }
    s.finish()
}

/// An igloo, enterable: a dome of cut snow blocks with a low tunnel to the door. `v % 3`: 0 one dome; 1 a dome with a
/// smaller one against it; 2 a dome with an ice window and a tall snow block beside the door.
pub fn igloo(v: u32) -> Sprite {
    let seed = v * 7 + 4;
    let (sn, gl) = (snow(), gloom());
    let mut s = Sc::new(150, 110, 75, 98);
    s.drum(0.0, 20.0, 34.0, 18.0, 0.0, 4.0, &sn, Skin::Ashlar(12.0, 6.0), seed);
    s.dome(0.0, 20.0, 4.0, 34.0, 32.0, 18.0, &sn, 0, seed + 1);
    if v % 3 == 1 {
        s.drum(40.0, 24.0, 18.0, 10.0, 0.0, 3.0, &sn, Skin::Ashlar(10.0, 5.0), seed + 2);
        s.dome(40.0, 24.0, 3.0, 18.0, 17.0, 10.0, &sn, 0, seed + 3);
    }
    // the tunnel
    s.block((-9.0, 9.0), (-6.0, 8.0), (0.0, 14.0), &sn, Skin::Ashlar(9.0, 5.0), seed + 4);
    s.door(0.0, -6.0, 0.0, 10.0, 11.0, &sn, &gl, [200, 210, 224]);
    if v % 3 == 2 {
        let (wx, wy) = s.p(-18.0, 4.0, 18.0);
        s.cv.rect(wx as i32 - 3, wy as i32 - 2, 6, 5, [150, 196, 226]);
        s.block((18.0, 26.0), (-4.0, 4.0), (0.0, 20.0), &sn, Skin::Ashlar(8.0, 5.0), seed + 5);
    }
    s.finish()
}
