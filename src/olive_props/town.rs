use super::*;
use crate::marble_props::solid::FLAT;
use crate::marble_props::statuary::{Dress, marble_figure, she_wolf};

/// A bright roof of thatch or stone in a cone: lit on the left, shaded on the right, with the courses showing.
fn cone_roof(cv: &mut Cv, cx: i32, base_y: i32, hw: i32, h: i32, pal: &Pal, seed: u32) {
    for y in 0..h {
        let t = y as f32 / h as f32;
        let w = hw as f32 * (1.0 - t) + 0.6;
        let yy = base_y - h + y;
        for x in (cx as f32 - w).floor() as i32..=(cx as f32 + w).ceil() as i32 {
            let u = ((x as f32 + 0.5 - cx as f32) / w).clamp(-1.0, 1.0);
            let nz = (1.0 - u * u).max(0.0).sqrt();
            let mut l =
                0.44 + facing(u * 0.95, -0.2, nz) * 0.42 + (vnoise(x as f32 * 0.5, yy as f32 * 0.9, seed) - 0.5) * 0.12;
            if y % 3 == 0 {
                l -= 0.08;
            }
            cv.set(x, yy, pal[tone(l, x, yy, 0.3)]);
        }
    }
    cv.rect(cx - hw - 1, base_y - 1, 2 * hw + 3, 1, pal[1]);
}

/// A house of an island town. `v % 3`: 0 a two-storey whitewashed cube with a stair up its east side to a roof terrace,
/// blue shutters and a door, and a bougainvillea over the wall; 1 a low cottage under a hipped roof of terracotta tiles,
/// with a vine pergola before its door; 2 a chapel: a white cube under a blue dome, with a cross, a bell gable and a
/// door. The door is in the middle of the south face and is clear of the vine.
pub fn cube_house(v: u32) -> Sprite {
    let seed = v * 37 + 1;
    let (w, bl, rf, wd) = (lime(), ramp6([52, 104, 176]), tiles(), wood());
    let bg = ramp6([204, 58, 134]);
    let leaf = ramp6([74, 124, 66]);
    let mut s = Sc::new(190, 160, 76, 142);
    match v % 3 {
        0 => {
            s.block((-28.0, 28.0), (-1.0, 36.0), (0.0, 3.0), &ramp6([196, 188, 176]), Skin::Slabs(14.0, 3.0), seed);
            s.block((-26.0, 26.0), (0.0, 34.0), (3.0, 40.0), &w, Skin::Plaster, seed + 1);
            // the upper storey, set back and to the right, with the stair rising to its terrace
            s.block((-4.0, 26.0), (6.0, 34.0), (40.0, 68.0), &w, Skin::Plaster, seed + 2);
            for k in (0..7).rev() {
                let d = 4.0 + k as f32 * 4.0;
                s.block((26.0, 31.0), (d, d + 4.0), (0.0, 5.0 + k as f32 * 5.0), &w, Skin::Plaster, seed + 10 + k);
            }
            s.door(-9.0, 0.0, 3.0, 14.0, 38.0, &w, &bl, CLOTH[2]);
            s.window(14.0, 0.0, 18.0, 9.0, 13.0, &w, &bl);
            s.window(-20.0, 0.0, 18.0, 6.0, 12.0, &w, &bl);
            s.window(6.0, 6.0, 46.0, 9.0, 12.0, &w, &bl);
            let (px, py) = s.p(-14.0, 0.0, 40.0);
            lump(&mut s.cv, px, py - 2.0, 11.0, 6.0, &bg, seed, 0.2, 0.0, 0.3);
            lump(&mut s.cv, px + 9.0, py + 6.0, 7.0, 5.0, &bg, seed + 1, 0.2, -0.05, 0.3);
            // a blue pot of basil by the step
            let (ax, ay) = s.p(-22.0, -3.0, 0.0);
            lump(&mut s.cv, ax, ay - 3.0, 3.2, 3.0, &bl, seed, 0.05, 0.0, 0.0);
            lump(&mut s.cv, ax, ay - 8.0, 3.6, 3.0, &leaf, seed, 0.2, 0.0, 0.2);
        }
        1 => {
            s.block((-34.0, 34.0), (-1.0, 36.0), (0.0, 3.0), &ramp6([196, 188, 176]), Skin::Slabs(14.0, 3.0), seed);
            s.block((-32.0, 32.0), (0.0, 34.0), (3.0, 36.0), &w, Skin::Plaster, seed + 1);
            s.hip((-32.0, 32.0), (0.0, 34.0), 36.0, 16.0, 4.0, &rf, seed);
            s.door(-4.0, 0.0, 3.0, 14.0, 38.0, &w, &bl, CLOTH[0]);
            s.window(-24.0, 0.0, 14.0, 8.0, 12.0, &w, &bl);
            s.window(18.0, 0.0, 14.0, 8.0, 12.0, &w, &bl);
            // a chimney with a pot
            s.block((18.0, 24.0), (14.0, 20.0), (46.0, 60.0), &w, Skin::Plaster, seed + 4);
            // a vine pergola of four posts and a lattice of cane, thinly leafed so the door shows through
            for (x, d) in [(-26.0f32, -14.0f32), (26.0, -14.0), (-26.0, -3.0), (26.0, -3.0)] {
                let (px, py) = s.p(x, d, 0.0);
                s.cv.rect(px as i32, py as i32 - 34, 2, 34, wd[3]);
                s.cv.rect(px as i32, py as i32 - 34, 1, 34, wd[4]);
            }
            for k in 0..9 {
                let (a, b) = (s.p(-27.0 + k as f32 * 6.8, -14.0, 34.0), s.p(-27.0 + k as f32 * 6.8, -3.0, 34.0));
                s.cv.line(a.0 as i32, a.1 as i32, b.0 as i32, b.1 as i32, wd[3]);
                lump(&mut s.cv, a.0, a.1 + 1.0, 4.0, 2.4, &leaf, seed + k as u32, 0.3, 0.0, 0.3);
            }
        }
        _ => {
            s.block((-26.0, 26.0), (-1.0, 36.0), (0.0, 3.0), &ramp6([196, 188, 176]), Skin::Slabs(14.0, 3.0), seed);
            s.block((-24.0, 24.0), (0.0, 34.0), (3.0, 40.0), &w, Skin::Plaster, seed + 1);
            // a belfry gable on the east end, with a small bell
            s.block((16.0, 24.0), (0.0, 6.0), (40.0, 54.0), &w, Skin::Plaster, seed + 2);
            let (bx, by) = s.p(20.0, 0.0, 47.0);
            s.cv.rect(bx as i32 - 1, by as i32 - 3, 3, 4, [30, 28, 48]);
            s.cv.rect(bx as i32 - 1, by as i32 - 6, 3, 2, bronze()[4]);
            s.door(0.0, 0.0, 3.0, 14.0, 38.0, &w, &bl, CLOTH[2]);
            s.window(-16.0, 0.0, 20.0, 6.0, 12.0, &w, &bl);
            s.window(16.0, 0.0, 14.0, 5.0, 10.0, &w, &bl);
            // the dome: a drum a little narrower than the nave, a blue half-sphere, a lantern and a cross
            s.dome(0.0, 15.0, 40.0, 17.0, 17.0, 6.8, &bl, 10, seed);
            let (cx, cy) = s.p(0.0, 15.0, 57.0);
            s.cv.rect(cx as i32, cy as i32 - 9, 1, 9, w[5]);
            s.cv.rect(cx as i32 - 2, cy as i32 - 6, 5, 1, w[5]);
        }
    }
    s.finish()
}

/// A windmill on a headland. `v % 3`: 0 a whitewashed tower under a thatched cone with four sails of white cloth; 1 a
/// tower of grey fieldstone under a flat cap of boards, its sails bare frames of wood; 2 a stout tower with a lean-to
/// and a blue door, thatch roof and sails hung with blue cloth. Every one has a door in its south side.
pub fn windmill(v: u32) -> Sprite {
    let seed = v * 41 + 3;
    let (w, st, th, wd, bl) = (lime(), slate(), ramp6([186, 156, 96]), wood(), ramp6([52, 104, 176]));
    let mut s = Sc::new(150, 180, 70, 150);
    let (rx, ht): (f32, f32) = match v % 3 {
        0 => (16.0, 50.0),
        1 => (15.0, 58.0),
        _ => (20.0, 44.0),
    };
    let ry = rx * FLAT;
    let pal = if v % 3 == 1 { &st } else { &w };
    let skin = if v % 3 == 1 { Skin::Ashlar(9.0, 5.0) } else { Skin::Plaster };
    s.drum_c(0.0, -ry, rx, ry, 0.0, ht, pal, skin, seed, (-1.0, 1.0));
    s.door(0.0, 0.0, 0.0, 12.0, 38.0, pal, &wd, CLOTH[2]);
    if v % 3 == 2 {
        s.block((14.0, 30.0), (4.0, 22.0), (0.0, 18.0), &w, Skin::Plaster, seed + 1);
        s.slope((12.0, 32.0), (12.0, 32.0), (2.0, 18.0), (22.0, 28.0), &tiles(), Skin::Tile, 0.60, seed);
    }
    // the cap
    let (cx, cy) = (s.ox as i32, (s.oy - ht) as i32);
    if v % 3 == 1 {
        s.drum_c(0.0, -ry - ht, rx + 2.0, ry + 0.8, 0.0, 5.0, &wd, Skin::Planks, seed + 2, (-1.0, 1.0));
    } else {
        cone_roof(&mut s.cv, cx, cy - 2, rx as i32 + 3, 22, &th, seed);
    }
    // the sails: four arms from a hub on the front of the cap, set at a slant
    let hub = (cx as f32 + 1.0, cy as f32 - if v % 3 == 1 { 8.0 } else { 12.0 });
    let len = 40.0;
    for k in 0..4 {
        let a = 0.7 + k as f32 * PI / 2.0;
        let (ex, ey) = (hub.0 + a.cos() * len, hub.1 + a.sin() * len);
        s.cv.thick(hub.0, hub.1, ex, ey, 1.8, 1.4, wd[2]);
        s.cv.line(hub.0 as i32, hub.1 as i32 - 1, ex as i32, ey as i32 - 1, wd[4]);
        // cloth stretched along the leading side of the arm
        if v % 3 != 1 {
            let (nx, ny) = (-a.sin(), a.cos());
            let cloth = if v % 3 == 0 { w } else { bl };
            for j in 4..38 {
                let (px, py) = (hub.0 + a.cos() * j as f32, hub.1 + a.sin() * j as f32);
                let width = 3.0 + 5.0 * (j as f32 / 38.0);
                for q in 0..width as i32 {
                    let (xx, yy) = (px + nx * (q as f32 + 1.0), py + ny * (q as f32 + 1.0));
                    let l = 0.58 - q as f32 * 0.03 - j as f32 * 0.003 + if j % 6 == 0 { -0.1 } else { 0.0 };
                    s.cv.set(xx as i32, yy as i32, cloth[tone(l, xx as i32, yy as i32, 0.25)]);
                }
            }
        } else {
            // cross bars of the bare frame
            for j in (8..38).step_by(7) {
                let (px, py) = (hub.0 + a.cos() * j as f32, hub.1 + a.sin() * j as f32);
                s.cv.line(px as i32, py as i32, (px - a.sin() * 6.0) as i32, (py + a.cos() * 6.0) as i32, wd[3]);
            }
        }
    }
    lump(&mut s.cv, hub.0, hub.1, 2.4, 2.4, &bronze(), seed, 0.05, 0.05, 0.0);
    s.finish()
}

/// A statue on a plinth, about 100 pixels tall with its base. `v % 5`: 0 a kouros, the archaic nude youth, left foot
/// forward, in white marble; 1 Athena in a peplos with a crested helmet, an aegis on her breast and a spear, in marble;
/// 2 a bronze charioteer in a long belted chiton, holding the reins; 3 a bearded philosopher in a himation, in marble; 4
/// a bronze she-wolf's cousin... a bronze victor's tripod is not a figure, so the fifth is a winged Nike in marble.
pub fn greek_statue(v: u32) -> Sprite {
    let m = v % 5;
    let seed = v * 5 + 3;
    let pal = if m == 2 { bronze() } else { marble() };
    let base = if m == 2 { marble() } else { poros() };
    let mut s = Sc::new(140, 150, 70, 138);
    let w = 12.0;
    // a stepped plinth: footing, die with a moulded foot and cap
    s.block((-w - 5.0, w + 5.0), (0.0, 18.0), (0.0, 4.0), &base, Skin::Slabs(14.0, 4.0), seed);
    s.block((-w, w), (3.0, 15.0), (4.0, 22.0), &base, Skin::Polished, seed);
    s.block((-w - 2.0, w + 2.0), (2.0, 16.0), (22.0, 26.0), &base, Skin::Polished, seed + 1);
    let (cx, fy) = s.p(0.0, 9.0, 26.0);
    let (cx, fy) = (cx as i32, fy as i32);
    match m {
        0 => marble_figure(&mut s.cv, cx, fy, Dress::Kouros, 0.0, &pal),
        1 => marble_figure(&mut s.cv, cx, fy, Dress::Peplos, 0.1, &pal),
        2 => marble_figure(&mut s.cv, cx, fy, Dress::Charioteer, -0.1, &pal),
        3 => marble_figure(&mut s.cv, cx, fy, Dress::Himation, 0.25, &pal),
        _ => marble_figure(&mut s.cv, cx, fy, Dress::Victory, 0.0, &pal),
    }
    let _ = she_wolf;
    s.finish()
}
