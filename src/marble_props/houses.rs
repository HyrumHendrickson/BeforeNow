use super::*;

/// A town house. `v % 3`: 0 a low atrium house under a hipped roof with a columned porch, 1 a tall two-storey house
/// with a timber balcony under a gable, 2 a country villa with a tower and a loggia. `v / 3 % 3` picks the plaster
/// (ochre, cream or Pompeian red). The door is always in the middle of the south face.
pub fn villa(v: u32) -> Sprite {
    let seed = v * 13 + 5;
    let (shape, tint) = (v % 3, v / 3);
    let wall = plaster(tint + shape);
    let (stone, roof, tuf, wd) = (travertine(), terracotta(), tufa(), wood());
    let mut s = Sc::new(300, 240, 150, 220);
    match shape {
        0 => {
            // a long, low house on a stone footing; a raised atrium roof shows over the ridge behind
            s.block((-76.0, 76.0), (-2.0, 52.0), (0.0, 6.0), &tuf, Skin::Ashlar(16.0, 6.0), seed);
            s.block((-72.0, 72.0), (0.0, 50.0), (6.0, 54.0), &wall, Skin::Plaster, seed);
            let red = plaster(2);
            s.front(-72.0, 72.0, 6.0, 18.0, 0.0, &red, Skin::Plaster, 0.50, seed + 1);
            s.east(72.0, 0.0, 50.0, 6.0, 18.0, &red, Skin::Plaster, seed + 1);
            s.block((-40.0, 40.0), (14.0, 40.0), (54.0, 66.0), &wall, Skin::Plaster, seed + 2);
            s.hip((-40.0, 40.0), (14.0, 40.0), 66.0, 14.0, 4.0, &roof, seed + 2);
            s.hip((-72.0, 72.0), (0.0, 50.0), 54.0, 24.0, 9.0, &roof, seed);
            for x in [-52.0, -34.0, 34.0, 52.0] {
                s.window(x, 0.0, 24.0, 10.0, 16.0, &stone, &wd);
            }
            porch(&mut s, &stone, &roof, &wd, 54.0, seed);
            s.cv.rect(-22 + 150, 160, 0, 0, [0; 3]);
        }
        1 => {
            // a narrow house of two storeys: shop arches below, a balcony above, a gable roof
            s.block((-52.0, 52.0), (-2.0, 48.0), (0.0, 5.0), &tuf, Skin::Ashlar(14.0, 6.0), seed);
            s.block((-50.0, 50.0), (0.0, 46.0), (5.0, 50.0), &wall, Skin::Brick, seed);
            s.block((-52.0, 52.0), (-3.0, 47.0), (49.0, 52.0), &stone, Skin::Polished, seed);
            s.block((-50.0, 50.0), (0.0, 46.0), (52.0, 92.0), &wall, Skin::Plaster, seed + 1);
            s.gable_x((-50.0, 50.0), (0.0, 46.0), 92.0, 24.0, 7.0, 3.0, &roof, &wall, seed);
            s.door(0.0, 0.0, 5.0, 22.0, 42.0, &stone, &wd, CLOTH[0]);
            for x in [-34.0, 34.0] {
                s.arch_hole(x, 0.0, 5.0, 16.0, 30.0, &stone, [30, 24, 40], true);
            }
            // the timber balcony: floor, posts, rail and a door behind it
            s.block((-34.0, 34.0), (-12.0, 0.0), (49.0, 52.0), &wd, Skin::Planks, seed);
            s.window(0.0, 0.0, 58.0, 16.0, 26.0, &stone, &wd);
            for k in 0..9 {
                let x = -34.0 + k as f32 * 8.5;
                s.block((x - 1.0, x + 1.0), (-12.0, -10.0), (52.0, 62.0), &wd, Skin::Planks, seed + k);
            }
            s.block((-35.0, 35.0), (-13.0, -11.0), (62.0, 64.0), &wd, Skin::Planks, seed + 20);
            for x in [-52.0 + 0.0, 52.0 - 0.0] {
                s.window(x * 0.62, 0.0, 62.0, 9.0, 14.0, &stone, &wd);
            }
        }
        _ => {
            // a country villa: a long loggia of arches under a low roof, and a square tower at one end
            s.block((-84.0, 84.0), (-2.0, 54.0), (0.0, 6.0), &tuf, Skin::Ashlar(16.0, 6.0), seed);
            s.block((-84.0, 84.0), (0.0, 52.0), (6.0, 48.0), &wall, Skin::Plaster, seed);
            s.hip((-84.0, 52.0), (0.0, 52.0), 48.0, 20.0, 8.0, &roof, seed);
            // the tower at the west end, taller, with its own pointed roof and a window under the eaves
            s.block((-84.0, -52.0), (-4.0, 40.0), (6.0, 96.0), &wall, Skin::Plaster, seed + 3);
            s.block((-86.0, -50.0), (-6.0, 42.0), (92.0, 98.0), &stone, Skin::Polished, seed + 3);
            s.hip((-86.0, -50.0), (-6.0, 42.0), 98.0, 26.0, 2.0, &roof, seed + 3);
            s.window(-68.0, -4.0, 70.0, 10.0, 18.0, &stone, &wd);
            s.window(-68.0, -4.0, 36.0, 10.0, 16.0, &stone, &wd);
            // east wing: a loggia with arcade
            s.block((52.0, 84.0), (-8.0, 52.0), (6.0, 36.0), &wall, Skin::Plaster, seed + 4);
            for k in 0..2 {
                let x = 60.0 + k as f32 * 16.0;
                s.arch_hole(x, -8.0, 6.0, 12.0, 24.0, &stone, [30, 24, 40], true);
            }
            s.hip((-52.0, 84.0), (-8.0, 52.0), 36.0, 14.0, 6.0, &roof, seed + 5);
            s.door(0.0, 0.0, 6.0, 24.0, 42.0, &stone, &wd, CLOTH[1]);
            for x in [-36.0, 34.0] {
                s.window(x, 0.0, 24.0, 10.0, 16.0, &stone, &wd);
            }
            s.steps((-18.0, 18.0), 2, 3.0, 4.0, 6.0, &stone, seed);
        }
    }
    s.finish()
}

/// A small columned porch on a house: two columns, an entablature and a little gable, in front of the door at the
/// middle of the south face, over steps. `top` is the height of the eaves of the house.
fn porch(s: &mut Sc, stone: &Pal, roof: &Pal, wd: &Pal, top: f32, seed: u32) {
    s.door(0.0, 0.0, 6.0, 24.0, 42.0, stone, wd, CLOTH[0]);
    s.steps((-16.0, 16.0), 2, 3.0, 4.0, 6.0, stone, seed);
    let zt = 52.0;
    let _ = top;
    s.column(-17.0, -10.0, 6.0, zt - 6.0, 7, stone, 0, seed);
    s.column(17.0, -10.0, 6.0, zt - 6.0, 7, stone, 0, seed + 1);
    s.block((-24.0, 24.0), (-14.0, 0.0), (zt - 6.0, zt), stone, Skin::Polished, seed);
    s.gable_d((-24.0, 24.0), (-14.0, 0.0), zt, 12.0, stone, roof, seed);
}

/// A shop or inn. `v % 3`: 0 a one-room shop with a wide counter and an awning, 1 a stone shop with an arcade and a
/// chimney, 2 an inn with a jettied upper floor and a lantern. The door is in the middle of the south face; the
/// counter openings are beside it.
pub fn taberna(v: u32) -> Sprite {
    let seed = v * 11 + 9;
    let (stone, roof, tuf, wd) = (travertine(), terracotta(), tufa(), wood());
    let wall = plaster((v / 3) + 1);
    let mut s = Sc::new(200, 160, 100, 140);
    match v % 3 {
        0 => {
            s.block((-40.0, 40.0), (-1.0, 34.0), (0.0, 4.0), &tuf, Skin::Ashlar(12.0, 5.0), seed);
            s.block((-38.0, 38.0), (0.0, 32.0), (4.0, 38.0), &wall, Skin::Plaster, seed);
            s.gable_x((-38.0, 38.0), (0.0, 32.0), 38.0, 16.0, 6.0, 3.0, &roof, &wall, seed);
            s.door(0.0, 0.0, 4.0, 22.0, 38.0, &stone, &wd, CLOTH[1]);
            // the counter: a stone slab with dolia sunk in it, and a striped awning over it
            s.block((-36.0, -14.0), (-6.0, 0.0), (4.0, 15.0), &stone, Skin::Ashlar(10.0, 5.0), seed + 1);
            s.block((14.0, 36.0), (-6.0, 0.0), (4.0, 15.0), &stone, Skin::Ashlar(10.0, 5.0), seed + 2);
            for (x, c) in [(-31.0, 0usize), (-21.0, 1), (19.0, 1), (29.0, 0)] {
                jar(&mut s, x, -4.0, 15.0, CLOTH[c]);
            }
            for side in [-1.0f32, 1.0] {
                awning(&mut s, side * 25.0, 12.0, 36.0, CLOTH[if side < 0.0 { 0 } else { 2 }]);
            }
        }
        1 => {
            s.block((-44.0, 44.0), (-1.0, 36.0), (0.0, 4.0), &tuf, Skin::Ashlar(12.0, 5.0), seed);
            s.block((-42.0, 42.0), (0.0, 34.0), (4.0, 44.0), &stone, Skin::Ashlar(12.0, 6.0), seed);
            // a chimney through the roof
            s.block((24.0, 32.0), (14.0, 22.0), (40.0, 74.0), &tuf, Skin::Ashlar(8.0, 4.0), seed + 1);
            s.block((22.0, 34.0), (12.0, 24.0), (72.0, 76.0), &stone, Skin::Polished, seed + 1);
            s.gable_x((-42.0, 42.0), (0.0, 34.0), 44.0, 18.0, 6.0, 3.0, &roof, &stone, seed);
            s.door(0.0, 0.0, 4.0, 22.0, 38.0, &stone, &wd, CLOTH[0]);
            for x in [-30.0, 30.0] {
                s.arch_hole(x, 0.0, 4.0, 16.0, 26.0, &stone, [30, 24, 40], true);
                s.block((x - 9.0, x + 9.0), (-3.0, 0.0), (4.0, 12.0), &wd, Skin::Planks, seed);
            }
        }
        _ => {
            s.block((-40.0, 40.0), (-1.0, 36.0), (0.0, 4.0), &tuf, Skin::Ashlar(12.0, 5.0), seed);
            s.block((-38.0, 38.0), (0.0, 34.0), (4.0, 34.0), &stone, Skin::Ashlar(12.0, 6.0), seed);
            // the upper floor juts out over the street on timber brackets
            s.block((-42.0, 42.0), (-8.0, 34.0), (34.0, 62.0), &wall, Skin::Plaster, seed + 1);
            s.gable_x((-42.0, 42.0), (-8.0, 34.0), 62.0, 18.0, 6.0, 3.0, &roof, &wall, seed);
            for x in [-30.0, -10.0, 10.0, 30.0] {
                s.block((x - 2.0, x + 2.0), (-8.0, -4.0), (28.0, 34.0), &wd, Skin::Planks, seed);
            }
            s.door(0.0, 0.0, 4.0, 22.0, 30.0, &stone, &wd, CLOTH[1]);
            for x in [-28.0, 28.0] {
                s.window(x, 0.0, 12.0, 10.0, 14.0, &stone, &wd);
            }
            for x in [-26.0, 0.0, 26.0] {
                s.window(x, -8.0, 40.0, 10.0, 14.0, &stone, &wd);
            }
            // a hanging lantern on an iron bracket
            let (lx, ly) = s.p(34.0, -8.0, 40.0);
            s.cv.line(lx as i32, ly as i32, lx as i32 + 6, ly as i32, [60, 54, 62]);
            s.cv.rect(lx as i32 + 5, ly as i32 + 1, 3, 4, [236, 196, 96]);
            s.cv.rect(lx as i32 + 5, ly as i32 + 1, 3, 1, [60, 54, 62]);
        }
    }
    s.finish()
}

/// A storage jar (dolium) sunk into a counter: a fat belly and a dark mouth.
fn jar(s: &mut Sc, x: f32, d: f32, z: f32, c: Rgb) {
    let (cx, cy) = s.p(x, d, z);
    let pal = ramp6([176, 100, 62]);
    lump(&mut s.cv, cx, cy - 3.0, 4.5, 4.0, &pal, x as u32, 0.03, 0.0, 0.0);
    s.cv.rect(cx as i32 - 3, cy as i32 - 8, 7, 2, [40, 28, 36]);
    s.cv.rect(cx as i32 - 3, cy as i32 - 8, 7, 1, shade(c, 1.1));
}

/// A striped awning on poles over a counter: a sloped strip of two cloth colours with a scalloped edge.
fn awning(s: &mut Sc, x: f32, w: f32, z: f32, c: Rgb) {
    let (x0, x1) = (x - w, x + w);
    let (a, b) = (s.p(x0, -8.0, z - 8.0), s.p(x1, -8.0, z - 8.0));
    let (c0, c1) = (s.p(x0, 0.0, z), s.p(x1, 0.0, z));
    let pts = [c0, c1, b, a];
    let pal = ramp6(c);
    let cream = ramp6([232, 220, 190]);
    let (x0i, wi) = (a.0, b.0 - a.0);
    s.cv.poly_with(&pts, |px, py| {
        let stripe = (((px as f32 - x0i) / 5.0) as i32) % 2 == 0;
        let p = if stripe { &pal } else { &cream };
        p[tone(0.56 + (py as f32 - c0.1) * 0.02, px, py, 0.2)]
    });
    let _ = wi;
    for i in 0..((b.0 - a.0) as i32) {
        let stripe = (i / 5) % 2 == 0;
        let col = if stripe { pal[3] } else { cream[3] };
        s.cv.rect(a.0 as i32 + i, a.1 as i32 + 1, 1, 2 + (i % 5 == 2) as i32, col);
    }
    for x in [x0, x1] {
        let (p, q) = (s.p(x, -8.0, z - 8.0), s.p(x, -8.0, 4.0));
        s.cv.line(p.0 as i32, p.1 as i32 + 2, q.0 as i32, q.1 as i32, wood()[2]);
    }
}

/// A public bath (thermae). `v % 3`: 0 a brick hall with great arched windows and a dome behind, 1 a marble-faced
/// bath with a four-column portico, 2 a round bath: a rotunda under a coffered dome with a small porch.
pub fn bathhouse(v: u32) -> Sprite {
    let seed = v * 7 + 31;
    let (stone, mar, roof, br, tuf, wd) = (travertine(), marble(), terracotta(), brick(), tufa(), wood());
    let mut s = Sc::new(340, 280, 170, 258);
    match v % 3 {
        0 => {
            // the hall: a long brick box under a gable roof, a domed caldarium rising behind its east end, a chimney
            s.block((-80.0, 80.0), (-2.0, 66.0), (0.0, 6.0), &tuf, Skin::Ashlar(18.0, 6.0), seed);
            s.drum_c(52.0 + 6.0, -60.0 - 4.0, 30.0, 12.0, 0.0, 30.0, &br, Skin::Brick, seed, (-1.0, 1.0));
            s.dome(52.0, 0.0, 66.0 + 4.0 + 30.0, 31.0, 28.0, 12.0, &roof, 10, seed);
            s.block((-76.0, 76.0), (0.0, 64.0), (6.0, 52.0), &br, Skin::Brick, seed);
            s.block((-80.0, 80.0), (-3.0, 65.0), (50.0, 54.0), &stone, Skin::Polished, seed + 1);
            s.block((-60.0, -48.0), (40.0, 52.0), (54.0, 108.0), &tuf, Skin::Ashlar(10.0, 5.0), seed + 2);
            s.gable_x((-76.0, 76.0), (0.0, 64.0), 54.0, 26.0, 7.0, 3.0, &roof, &br, seed);
            for x in [-56.0, -26.0, 26.0, 56.0] {
                s.arch_hole(x, 0.0, 14.0, 14.0, 28.0, &stone, [28, 24, 56], true);
            }
            s.door(0.0, 0.0, 6.0, 26.0, 44.0, &stone, &wd, CLOTH[2]);
            s.steps((-18.0, 18.0), 2, 3.0, 4.0, 6.0, &stone, seed);
        }
        1 => {
            s.block((-70.0, 70.0), (-14.0, 70.0), (0.0, 8.0), &stone, Skin::Slabs(16.0, 5.0), seed);
            s.block((-60.0, 60.0), (0.0, 64.0), (8.0, 60.0), &mar, Skin::Ashlar(20.0, 8.0), seed);
            s.block((-30.0, 30.0), (14.0, 56.0), (60.0, 80.0), &mar, Skin::Ashlar(20.0, 8.0), seed + 1);
            s.hip((-30.0, 30.0), (14.0, 56.0), 80.0, 14.0, 3.0, &roof, seed);
            s.block((-62.0, 62.0), (-12.0, 66.0), (58.0, 63.0), &stone, Skin::Polished, seed + 2);
            s.hip((-62.0, 62.0), (-12.0, 66.0), 63.0, 18.0, 4.0, &roof, seed + 2);
            s.door(0.0, 0.0, 8.0, 26.0, 44.0, &stone, &wd, CLOTH[0]);
            // a portico of four columns across the front, with an architrave
            for x in [-38.0, -13.0, 13.0, 38.0] {
                s.column(x, -10.0, 8.0, 56.0, 8, &mar, 1, seed);
            }
            s.block((-46.0, 46.0), (-14.0, 0.0), (56.0, 63.0), &mar, Skin::Polished, seed);
            s.arch_hole(0.0, 8.0, 12.0, 0.0, 0.0, &stone, [0; 3], false);
            s.steps((-46.0, 46.0), 2, 4.0, 4.0, 8.0, &mar, seed);
        }
        _ => {
            // a rotunda: a tall round hall under a coffered dome, a squat porch in front
            s.drum(0.0, 6.0, 58.0, 23.0, 0.0, 6.0, &stone, Skin::Slabs(14.0, 4.0), seed);
            s.drum(0.0, 6.0, 54.0, 21.5, 6.0, 62.0, &br, Skin::Brick, seed);
            s.drum(0.0, 6.0, 56.0, 22.4, 60.0, 66.0, &stone, Skin::Polished, seed);
            s.dome(0.0, 6.0, 66.0, 56.0, 40.0, 22.4, &ramp6([156, 158, 150]), 12, seed);
            s.block((-26.0, 26.0), (-6.0, 8.0), (0.0, 36.0), &stone, Skin::Ashlar(16.0, 6.0), seed + 1);
            s.gable_x((-26.0, 26.0), (-6.0, 8.0), 36.0, 12.0, 3.0, 3.0, &roof, &stone, seed);
            s.door(0.0, -6.0, 0.0, 24.0, 38.0, &stone, &wd, CLOTH[2]);
            for x in [-30.0, 30.0] {
                s.arch_hole(x * 1.2, 0.0, 14.0, 10.0, 22.0, &stone, [28, 24, 56], false);
            }
        }
    }
    s.finish()
}

/// Where the steam rises from a bathhouse of kind `v`, relative to its anchor: the oculus of the dome and a vent.
pub fn bath_steam(v: u32) -> [(f32, f32); 2] {
    match v % 3 {
        0 => [(112.0, -128.0), (-54.0, -114.0)],
        1 => [(0.0, -96.0), (-30.0, -70.0)],
        _ => [(0.0, -118.0), (30.0, -90.0)],
    }
}
