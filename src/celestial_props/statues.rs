use super::*;

/// A stone guardian lion on a plinth. `v % 3`: 0 the male, one forepaw on an embroidered ball; 1 the female, a cub
/// under her paw; 2 a lion of white marble with a gilt collar. Sat upright facing south, mane in curls, lit on the left.
pub fn stone_lion(v: u32) -> Sprite {
    let seed = v * 7 + 2;
    let st = if v % 3 == 2 { marble() } else { ramp6([164, 164, 156]) };
    let mut s = Sc::new(80, 96, 40, 90);
    s.block((-16.0, 16.0), (-4.0, 16.0), (0.0, 6.0), &ramp6([140, 140, 134]), Skin::Slabs(8.0, 4.0), seed);
    s.block((-12.0, 12.0), (0.0, 12.0), (6.0, 11.0), &st, Skin::Slabs(8.0, 4.0), seed + 1);
    // haunch and chest
    s.block((-9.0, 9.0), (4.0, 12.0), (11.0, 28.0), &st, Skin::Polished, seed + 2);
    s.block((-8.0, 8.0), (0.0, 7.0), (11.0, 34.0), &st, Skin::Polished, seed + 3);
    // the head with the mane curls
    let (hx, hy) = s.p(0.0, 4.0, 38.0);
    lump(&mut s.cv, hx, hy, 9.0, 8.0, &st, seed + 4, 0.1, 0.04, 0.2);
    for k in 0..7 {
        let a = k as f32 / 7.0 * TAU;
        s.cv.set((hx + a.cos() * 10.0) as i32, (hy + a.sin() * 9.0) as i32, st[if a.cos() < 0.0 { 5 } else { 2 }]);
    }
    s.cv.rect(hx as i32 - 4, hy as i32 - 1, 2, 2, [40, 36, 36]);
    s.cv.rect(hx as i32 + 2, hy as i32 - 1, 2, 2, [40, 36, 36]);
    s.cv.rect(hx as i32 - 3, hy as i32 + 3, 7, 2, st[1]);
    match v % 3 {
        0 => {
            let (bx, by) = s.p(7.0, 0.0, 14.0);
            lump(&mut s.cv, bx, by, 4.5, 4.5, &st, seed + 5, 0.04, 0.0, 0.0);
            s.cv.line(bx as i32 - 3, by as i32, bx as i32 + 3, by as i32, st[1]);
        }
        1 => {
            let (bx, by) = s.p(-7.0, 0.0, 12.0);
            lump(&mut s.cv, bx, by, 3.5, 3.0, &st, seed + 5, 0.04, 0.0, 0.0);
            s.cv.set(bx as i32, by as i32 - 1, [40, 36, 36]);
        }
        _ => {
            let (cx, cy) = s.p(0.0, 2.0, 31.0);
            s.cv.rect(cx as i32 - 7, cy as i32, 14, 2, gilt()[4]);
            s.cv.set(cx as i32, cy as i32 + 3, gilt()[5]);
        }
    }
    s.finish()
}

/// A terracotta soldier, life size, in a pit. `v % 3`: 0 a spearman standing at attention with a long coat and armour of
/// small plates; 1 a kneeling archer, bow-hand out; 2 a horse standing with its head up. Painted clay, a few
/// flecks of colour still left on the coat.
pub fn clay_warrior(v: u32) -> Sprite {
    let seed = v * 9 + 4;
    let (cl, dark) = (clay(), ramp6([112, 80, 62]));
    let mut s = Sc::new(70, 100, 35, 94);
    s.block((-12.0, 12.0), (-3.0, 13.0), (0.0, 3.0), &ramp6([150, 108, 84]), Skin::Slabs(8.0, 4.0), seed);
    match v % 3 {
        0 => {
            s.block((-6.0, -1.0), (2.0, 8.0), (3.0, 22.0), &cl, Skin::Polished, seed + 1);
            s.block((1.0, 6.0), (2.0, 8.0), (3.0, 22.0), &cl, Skin::Polished, seed + 2);
            s.block((-7.0, 7.0), (1.0, 9.0), (22.0, 52.0), &cl, Skin::Polished, seed + 3);
            // armour plates
            for r in 0..5 {
                for c in 0..4 {
                    let (px, py) = s.p(-5.0 + c as f32 * 3.0 + (r % 2) as f32 * 1.5, 0.0, 28.0 + r as f32 * 4.5);
                    s.cv.rect(px as i32, py as i32, 2, 2, dark[2]);
                }
            }
            s.block((-3.0, 3.0), (3.0, 8.0), (52.0, 58.0), &cl, Skin::Polished, seed + 4);
            let (hx, hy) = s.p(0.0, 5.0, 64.0);
            lump(&mut s.cv, hx, hy, 4.5, 5.5, &cl, seed + 5, 0.05, 0.0, 0.0);
            s.cv.rect(hx as i32 - 3, hy as i32 - 5, 6, 2, dark[3]);
            s.cv.rect(hx as i32 - 2, hy as i32 - 1, 1, 1, [40, 30, 28]);
            s.cv.rect(hx as i32 + 1, hy as i32 - 1, 1, 1, [40, 30, 28]);
            s.cv.line(hx as i32 + 8, hy as i32 + 14, hx as i32 + 8, hy as i32 - 24, ramp6([96, 64, 44])[3]);
            s.cv.rect(hx as i32 + 7, hy as i32 - 28, 3, 5, [160, 164, 168]);
        }
        1 => {
            s.block((-7.0, 7.0), (0.0, 12.0), (3.0, 14.0), &cl, Skin::Polished, seed + 1);
            s.block((-7.0, 7.0), (1.0, 9.0), (14.0, 40.0), &cl, Skin::Polished, seed + 3);
            for r in 0..4 {
                for c in 0..4 {
                    let (px, py) = s.p(-5.0 + c as f32 * 3.0 + (r % 2) as f32 * 1.5, 0.0, 18.0 + r as f32 * 4.5);
                    s.cv.rect(px as i32, py as i32, 2, 2, dark[2]);
                }
            }
            let (hx, hy) = s.p(0.0, 5.0, 51.0);
            lump(&mut s.cv, hx, hy, 4.5, 5.5, &cl, seed + 5, 0.05, 0.0, 0.0);
            s.cv.rect(hx as i32 - 3, hy as i32 - 5, 6, 2, dark[3]);
            s.cv.thick(hx - 14.0, hy + 18.0, hx - 12.0, hy - 4.0, 1.4, 1.2, dark[4]);
        }
        _ => {
            s.block((-14.0, 14.0), (2.0, 8.0), (3.0, 30.0), &cl, Skin::Polished, seed + 1);
            for x in [-12.0f32, -7.0, 5.0, 10.0] {
                s.block((x, x + 3.0), (2.0, 6.0), (3.0, 4.0), &dark, Skin::Polished, seed + 2);
            }
            s.block((8.0, 16.0), (2.0, 8.0), (28.0, 46.0), &cl, Skin::Polished, seed + 3);
            let (hx, hy) = s.p(18.0, 5.0, 48.0);
            lump(&mut s.cv, hx, hy, 5.0, 6.0, &cl, seed + 4, 0.05, 0.0, 0.0);
            s.cv.rect(hx as i32 + 2, hy as i32 - 1, 1, 1, [40, 30, 28]);
            s.cv.rect(hx as i32 - 4, hy as i32 - 8, 2, 4, dark[3]);
        }
    }
    s.finish()
}
