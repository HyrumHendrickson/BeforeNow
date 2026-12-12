use super::*;

/// A memorial arch (paifang) of three bays that you walk through. `v % 3`: 0 four vermilion posts under yellow glazed
/// roofs with a gilt tablet; 1 white marble posts under blue roofs; 2 dark timber under grey roofs. The posts stand at
/// x = ±28 and ±84, the centre bay is the tall one.
pub fn paifang(v: u32) -> Sprite {
    let seed = v * 13 + 3;
    let (post, rf, bar) = match v % 3 {
        0 => (vermilion(), glaze(), timber()),
        1 => (marble(), azure(), ramp6([190, 190, 184])),
        _ => (timber(), tile(), ramp6([70, 44, 34])),
    };
    let mut s = Sc::new(260, 190, 130, 176);
    let gl = gilt();
    // the footings, then the posts
    for x in [-84.0f32, -28.0, 28.0, 84.0] {
        s.block((x - 6.0, x + 6.0), (-5.0, 5.0), (0.0, 4.0), &marble(), Skin::Slabs(8.0, 4.0), seed);
        let h = if x.abs() < 40.0 { 62.0 } else { 46.0 };
        s.block((x - 4.0, x + 4.0), (-3.0, 3.0), (4.0, 4.0 + h), &post, Skin::Polished, seed + 1);
    }
    // the centre bay: lintels, the tablet, a roof
    s.block((-34.0, 34.0), (-4.0, 4.0), (50.0, 58.0), &bar, Skin::Planks, seed + 2);
    s.front(-14.0, 14.0, 52.0, 66.0, -4.0, &gl, Skin::Polished, 0.6, seed + 3);
    roof(&mut s, (-36.0, 36.0), (-5.0, 5.0), 66.0, 12.0, 9.0, &rf, seed + 4);
    // the side bays, lower
    for x in [-56.0f32, 56.0] {
        s.block((x - 28.0, x + 28.0), (-4.0, 4.0), (36.0, 43.0), &bar, Skin::Planks, seed + 5);
        let _ = x;
    }
    for x in [-84.0f32, 84.0] {
        roof(&mut s, (x - 12.0, x + 12.0), (-5.0, 5.0), 54.0, 8.0, 8.0, &rf, seed + 6);
    }
    s.finish()
}

/// A length of the great wall. `v % 3`: 0 a plain crenellated curtain wall of grey brick; 1 the wall with a two-storey
/// watchtower in the middle, arrow-slit windows and a hip roof of grey tile; 2 the wall with a beacon tower: a square
/// brick tower with a platform on top and a brazier burning. It is a wall, with no door.
pub fn rampart(v: u32) -> Sprite {
    let seed = v * 19 + 6;
    let (br, tl, tim) = (brick(), tile(), timber());
    let mut s = Sc::new(300, 190, 150, 176);
    // the curtain wall: a leaning brick mass with a walkway parapet and merlons along the top
    s.frustum((110.0, 104.0), (0.0, 16.0), (0.0, 42.0), &br, Skin::Brick, seed);
    s.block((-110.0, 110.0), (0.0, 16.0), (42.0, 45.0), &br, Skin::Polished, seed + 1);
    let mut x = -106.0;
    while x < 106.0 {
        s.block((x, x + 6.0), (0.0, 4.0), (45.0, 52.0), &br, Skin::Brick, seed + 2);
        x += 12.0;
    }
    // the base course
    s.block((-112.0, 112.0), (-2.0, 3.0), (0.0, 5.0), &ramp6([120, 122, 120]), Skin::Slabs(14.0, 5.0), seed + 3);
    match v % 3 {
        0 => {}
        1 => {
            s.block((-30.0, 30.0), (-2.0, 20.0), (45.0, 76.0), &br, Skin::Brick, seed + 4);
            for x in [-16.0f32, 0.0, 16.0] {
                s.front(x - 2.0, x + 2.0, 54.0, 68.0, -2.0, &ramp6([32, 30, 36]), Skin::Plaster, 0.2, seed + 5);
            }
            roof(&mut s, (-30.0, 30.0), (-2.0, 20.0), 76.0, 16.0, 10.0, &tl, seed + 6);
        }
        _ => {
            s.block((-24.0, 24.0), (-2.0, 22.0), (45.0, 80.0), &br, Skin::Brick, seed + 4);
            s.block((-28.0, 28.0), (-4.0, 24.0), (80.0, 84.0), &br, Skin::Polished, seed + 5);
            for x in [-26.0f32, -14.0, -2.0, 10.0, 22.0] {
                s.block((x, x + 6.0), (-4.0, 0.0), (84.0, 90.0), &br, Skin::Brick, seed + 6);
            }
            // the brazier on the platform: an iron bowl; the flame is animated by `ambient.rs`
            let (bx, by) = s.p(0.0, 10.0, 84.0);
            lump(&mut s.cv, bx, by - 3.0, 6.0, 3.0, &ramp6([60, 56, 60]), seed + 7, 0.04, 0.0, 0.0);
            let _ = tim;
        }
    }
    s.finish()
}
