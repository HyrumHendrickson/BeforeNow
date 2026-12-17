use super::*;

/// A pomegranate tree: a short, gnarled trunk and a dense, small-leaved crown spotted with red fruit. `v % 3`: 0 round;
/// 1 two stems; 2 taller and narrower.
pub fn pomegranate(v: u32) -> Sprite {
    let seed = v * 13 + 5;
    let (bark, leaf) = (ramp6([120, 92, 70]), ramp6([76, 130, 62]));
    let mut cv = Cv::new(110, 110);
    let (cx, ground) = (55.0f32, 100.0f32);
    let (h, rx) = match v % 3 {
        2 => (38.0, 24.0),
        _ => (28.0, 32.0),
    };
    for (dx, lean) in if v % 3 == 1 { vec![(-4.0f32, -6.0f32), (4.0, 6.0)] } else { vec![(0.0, 2.0)] } {
        for y in (ground - h) as i32..ground as i32 {
            let t = (ground - y as f32) / h;
            let c = cx + dx + lean * t;
            for px in (c - 3.0) as i32..=(c + 3.0) as i32 {
                let u = (px as f32 + 0.5 - c) / 3.5;
                let l = 0.42
                    + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.4
                    + (rnd(px, y / 2, seed) - 0.5) * 0.08;
                cv.set(px, y, bark[tone(l, px, y, 0.4)]);
            }
        }
    }
    let top = ground - h;
    for (i, &(dx, dy, sx, sy)) in
        [(-0.5f32, 4.0f32, 0.7f32, 0.6f32), (0.5, 4.0, 0.7, 0.6), (0.0, -6.0, 0.85, 0.8)].iter().enumerate()
    {
        lump(&mut cv, cx + dx * rx, top + dy, sx * rx, sy * rx * 0.75, &leaf, seed + i as u32, 0.16, 0.06, 0.3);
    }
    for i in 0..9 {
        let (px, py) = (cx - rx * 0.8 + rnd(i, 1, seed) * rx * 1.6, top - 10.0 + rnd(i, 2, seed) * 24.0);
        if cv.opaque(px as i32, py as i32) {
            cv.rect(px as i32, py as i32, 3, 3, [196, 44, 44]);
            cv.set(px as i32 + 1, py as i32, [236, 110, 90]);
        }
    }
    cv.rect(cx as i32 - 16, ground as i32, 32, 1, [70, 90, 50]);
    finish(cv, cx as i32, ground as i32 + 1)
}

/// A shaduf, the well sweep that lifts water to the fields: two brick posts, a long pole on a pivot with a stone counterweight
/// at one end and a bucket on a rope at the other, over a clay trough. `v % 3`: 0 bucket up; 1 bucket down; 2 a pair side by
/// side. The sweep creaks up and down only in the player's imagination.
pub fn shaduf(v: u32) -> Sprite {
    let seed = v * 9 + 4;
    let (br, tm) = (brick(), timber());
    let mut s = Sc::new(130, 120, 65, 108);
    let one = |s: &mut Sc, x: f32, up: bool, seed: u32| {
        s.block((x - 10.0, x + 10.0), (0.0, 8.0), (0.0, 4.0), &mud(), Skin::Slabs(10.0, 4.0), seed);
        for dx in [-6.0f32, 6.0] {
            s.block((x + dx - 2.5, x + dx + 2.5), (1.0, 6.0), (0.0, 38.0), &br, Skin::Brick, seed + 1);
        }
        // the sweep: a pole from the counterweight end to the bucket end, tilted
        let (a, b) = if up {
            (s.p(x - 18.0, 3.0, 28.0), s.p(x + 20.0, 3.0, 50.0))
        } else {
            (s.p(x - 18.0, 3.0, 50.0), s.p(x + 20.0, 3.0, 28.0))
        };
        s.cv.thick(a.0, a.1, b.0, b.1, 1.6, 1.0, tm[3]);
        // the counterweight
        let w = if up { s.p(x - 18.0, 3.0, 28.0) } else { s.p(x - 18.0, 3.0, 50.0) };
        lump(&mut s.cv, w.0, w.1 + 3.0, 4.0, 4.0, &mud(), seed + 2, 0.06, 0.0, 0.0);
        // the rope and bucket
        let bk = if up { s.p(x + 20.0, 3.0, 50.0) } else { s.p(x + 20.0, 3.0, 28.0) };
        s.cv.line(bk.0 as i32, bk.1 as i32, bk.0 as i32, bk.1 as i32 + 12, [120, 100, 70]);
        s.cv.rect(bk.0 as i32 - 3, bk.1 as i32 + 12, 6, 5, tm[2]);
        s.block((x + 6.0, x + 24.0), (6.0, 16.0), (0.0, 6.0), &mud(), Skin::Plaster, seed + 3);
    };
    match v % 3 {
        0 => one(&mut s, 0.0, true, seed),
        1 => one(&mut s, 0.0, false, seed),
        _ => {
            one(&mut s, -26.0, true, seed);
            one(&mut s, 22.0, false, seed + 20);
        }
    }
    s.finish()
}

/// A reed boat: a sickle-shaped hull of bundled reeds, bound with cord, its ends curving up. `v % 3`: 0 empty; 1 with a
/// pile of clay jars; 2 with a net heaped in the middle. The bow is on the left.
pub fn reed_boat(v: u32) -> Sprite {
    let seed = v * 7 + 2;
    let rd = ramp6([200, 172, 96]);
    let mut cv = Cv::new(200, 100);
    let y = 70.0f32;
    for xi in 30..170 {
        let t = (xi as f32 - 30.0) / 140.0;
        let k = (2.0 * t - 1.0).powi(2);
        let top = y - 5.0 - 18.0 * k.powf(1.8);
        let bot = y + 6.0 - k * 4.0;
        for yi in top as i32..=bot as i32 {
            let f = (yi as f32 - top) / (bot - top).max(1.0);
            let mut l = 0.6 - f * 0.28 + (rnd(xi / 2, yi, seed) - 0.5) * 0.1;
            if (xi / 3) % 2 == 0 {
                l -= 0.05;
            }
            if yi == top as i32 {
                l += 0.14;
            }
            cv.set(xi, yi, rd[tone(l, xi, yi, 0.3)]);
        }
    }
    // the cords binding the hull
    for x in (44..160).step_by(22) {
        cv.rect(x, y as i32 - 4, 1, 9, [120, 86, 56]);
    }
    match v % 3 {
        1 => {
            for (i, x) in [78.0f32, 92.0, 106.0].into_iter().enumerate() {
                lump(&mut cv, x, y - 10.0, 5.0, 6.0, &ramp6([176, 100, 64]), seed + i as u32, 0.08, 0.0, 0.0);
            }
            lump(&mut cv, 92.0, y - 19.0, 4.0, 5.0, &ramp6([176, 100, 64]), seed + 4, 0.08, 0.0, 0.0);
        }
        2 => {
            lump(&mut cv, 96.0, y - 9.0, 20.0, 6.0, &ramp6([170, 160, 130]), seed + 5, 0.2, 0.0, 0.0);
            for i in 0..7 {
                cv.line(80 + i * 5, y as i32 - 13, 84 + i * 5, y as i32 - 5, [120, 112, 90]);
            }
        }
        _ => {}
    }
    cv.rect(28, y as i32 + 10, 144, 1, [44, 96, 100]);
    finish(cv, 100, y as i32 + 8)
}
