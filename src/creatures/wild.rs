//! The wild life: kangaroos, koi, reef fish, dolphins, galahs, egrets, macaws, gulls, hawks, butterflies and
//! fireflies. They are critters like the rest (same wandering, same room list); what is theirs is where they live, how
//! fast they go, and their small pictures, drawn live each frame on the art pixel grid.

use super::*;
use crate::world::{AH, AW, Theme, Water};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wild {
    /// A red kangaroo, bounding about the plains.
    Kangaroo,
    /// Koi in a garden pond.
    Koi,
    /// Bright reef fish in the shallows round an island.
    Fish,
    /// Dolphins that swim round an island and now and then leap clear.
    Dolphin,
    /// Pink-and-grey galahs flying circuits over a billabong.
    Galah,
    /// A white egret wading at the water's edge.
    Egret,
    /// Scarlet macaws high over the forest.
    Macaw,
    /// Gulls wheeling over the sea.
    Gull,
    /// A hawk soaring over dry country.
    Hawk,
    Butterfly,
    /// Fireflies in the dark forest.
    Firefly,
}

impl Wild {
    pub(super) fn habitat(self) -> Habitat {
        match self {
            Wild::Kangaroo => Habitat::Land,
            Wild::Koi | Wild::Fish | Wild::Dolphin | Wild::Egret => Habitat::Water,
            Wild::Galah => Habitat::Air(36.0),
            Wild::Macaw => Habitat::Air(40.0),
            Wild::Gull => Habitat::Air(14.0),
            Wild::Hawk => Habitat::Air(22.0),
            Wild::Butterfly => Habitat::Air(7.0),
            Wild::Firefly => Habitat::Air(9.0),
        }
    }

    /// Speed (art pixels a second) and how close the hero may come before it moves off.
    pub(super) fn traits(self) -> (f32, f32) {
        match self {
            Wild::Kangaroo => (34.0, 80.0),
            Wild::Koi => (22.0, 0.0),
            Wild::Fish => (40.0, 0.0),
            Wild::Dolphin => (45.0, 0.0),
            Wild::Galah => (50.0, 0.0),
            Wild::Egret => (3.0, 0.0),
            Wild::Macaw => (42.0, 0.0),
            Wild::Gull => (70.0, 0.0),
            Wild::Hawk => (40.0, 0.0),
            Wild::Butterfly => (20.0, 0.0),
            Wild::Firefly => (8.0, 0.0),
        }
    }
}

/// Seconds between a dolphin's leaps, and how long one lasts.
const LEAP_EVERY: f32 = 7.0;
const LEAP_SECS: f32 = 1.3;

/// How far into its current leap a dolphin is (0 to 1; past 1 it is swimming).
fn leap_u(clock: f32, seed: u32) -> f32 {
    (clock + (seed % 7) as f32).rem_euclid(LEAP_EVERY + (seed % 3) as f32) / LEAP_SECS
}

/// A dolphin's height over the water at `clock`.
pub(super) fn leap(clock: f32, seed: u32) -> f32 {
    let u = leap_u(clock, seed);
    if u < 1.0 { (u * std::f32::consts::PI).sin() * 22.0 } else { 0.0 }
}

fn dot(x: f32, y: f32, w: f32, h: f32, c: Color) {
    draw_rectangle(x.round() * 2.0, y.round() * 2.0, w * 2.0, h * 2.0, c);
}

fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color::from_rgba(r, g, b, (a.clamp(0.0, 1.0) * 255.0) as u8)
}

/// Draw a wild animal whose ground point (or water point) is `c.pos`.
pub(super) fn draw(w: Wild, c: &Critter) {
    let (x, y, t, i) = (c.pos.x, c.pos.y, c.clock, c.seed);
    let h = c.lift();
    match w {
        Wild::Kangaroo => kangaroo(x, y, h, c.dir),
        Wild::Koi => koi(c, i),
        Wild::Fish => fish(c, i),
        Wild::Dolphin => dolphin(c),
        Wild::Galah => galah(x, y, h, c.dir, t),
        Wild::Egret => egret(x, y, t),
        Wild::Macaw => macaw(x, y, h, c.dir, t),
        Wild::Gull => gull(x, y, h, t),
        Wild::Hawk => hawk(x, y, h),
        Wild::Butterfly => butterfly(x, y - h, t, i),
        Wild::Firefly => firefly(x, y - h, t, i),
    }
}

/// A kangaroo `lift` art pixels into its bound, facing `dir`; its shadow stays on the ground.
fn kangaroo(x: f32, y: f32, lift: f32, dir: f32) {
    let py = y - lift;
    let fur = rgba(190, 124, 72, 1.0);
    let belly = rgba(228, 196, 150, 1.0);
    let dark = rgba(70, 44, 32, 1.0);
    dot(x - 6.0, y, 12.0, 2.0, rgba(60, 30, 20, 0.28));
    let r = |dx: f32, dy: f32, w: f32, h: f32, c: Color| {
        let x0 = if dir > 0.0 { x + dx } else { x - dx - w };
        dot(x0, py + dy, w, h, c);
    };
    // tail, haunch, body, chest, head with long ears
    r(-12.0, -4.0, 9.0, 2.0, fur);
    r(-5.0, -11.0, 7.0, 10.0, fur);
    r(-2.0, -16.0, 6.0, 10.0, fur);
    r(1.0, -22.0, 4.0, 7.0, fur);
    r(3.0, -22.0, 4.0, 4.0, belly);
    r(5.0, -23.0, 1.0, 3.0, dark);
    r(2.0, -25.0, 1.0, 3.0, fur);
    r(3.0, -4.0, 1.0, 4.0, dark);
    r(-4.0, -1.0, 6.0, 1.0, dark);
    r(1.0, -13.0, 4.0, 2.0, belly);
}

/// A koi seen from above through the water: a long body that is broad at the shoulders and narrows to the tail, bending
/// as it swims, with an eye on each side of the head, pale pectoral fins that row, a flowing tail fin, a soft shadow on
/// the pond floor, and the colours of the old breeds (red on white, a red crown, black with red and white, gold,
/// orange with a pale head). A soft ring spreads where it just passed.
fn koi(c: &Critter, i: u32) {
    // half the body's width at each pixel down the spine, nose to the root of the tail
    const HALF: [f32; 18] = [0.8, 1.4, 1.9, 2.3, 2.5, 2.6, 2.6, 2.5, 2.3, 2.0, 1.7, 1.4, 1.1, 0.9, 0.7, 0.6, 0.5, 0.5];
    let n = HALF.len();
    let t = c.clock;
    let pat = i % 5;
    // the spine: each pixel turns a little more than the last as the swimming wave runs down the body
    let mut ang = c.heading().y.atan2(c.heading().x);
    let mut spine = vec![c.pos];
    for k in 1..n + 5 {
        let u = k as f32 / n as f32;
        ang += (t * 5.0 - k as f32 * 0.45).sin() * 0.07 * u;
        let p = spine[k - 1] - vec2(ang.cos(), ang.sin());
        spine.push(p);
    }
    let side = |k: usize| {
        let d = spine[k.saturating_sub(1)] - spine[k + 1];
        vec2(-d.y, d.x).normalize_or_zero()
    };
    // the colour of the scales at `u` down the body and `j` across it (negative to the left)
    let colour = |u: f32, j: f32| -> [u8; 3] {
        const WHITE: [u8; 3] = [246, 243, 234];
        const RED: [u8; 3] = [220, 58, 36];
        const INK: [u8; 3] = [36, 34, 40];
        match pat {
            0 => {
                if (0.08..0.36).contains(&u) || (0.48..0.72).contains(&u) && j > -1.2 {
                    RED
                } else {
                    WHITE
                }
            }
            1 => {
                if (0.08..0.24).contains(&u) && j.abs() < 1.3 {
                    RED
                } else {
                    WHITE
                }
            }
            2 => {
                if (0.12..0.42).contains(&u) && j < 1.0 {
                    RED
                } else if (0.5..0.74).contains(&u) && j > -0.5 {
                    WHITE
                } else {
                    INK
                }
            }
            3 => [240, 184, 52],
            _ => {
                if u < 0.16 {
                    [236, 226, 206]
                } else {
                    [238, 116, 38]
                }
            }
        }
    };
    let tail = match pat {
        3 => [248, 206, 100],
        4 => [246, 150, 80],
        _ => [246, 240, 232],
    };
    // the shadow on the floor of the pond
    for k in (1..n).step_by(2) {
        let p = spine[k] + vec2(2.0, 3.0);
        dot(p.x - HALF[k], p.y - 1.0, HALF[k] * 2.0, 2.0, rgba(10, 30, 30, 0.10));
    }
    // the pectoral fins, rowing
    let row = (t * 6.0).sin() * 0.6;
    for s in [-1.0, 1.0] {
        for f in 0..3 {
            let p = spine[4 + f] + side(4 + f) * s * (3.0 + f as f32 * 0.5 + row);
            dot(p.x, p.y, 1.0, 1.0, rgba(tail[0], tail[1], tail[2], 0.55 - f as f32 * 0.12));
        }
    }
    // the tail fin: two lobes that open behind the body and sway
    let sway = (t * 5.0 - 6.0).sin() * 0.8;
    for f in 0..4 {
        let k = n + f;
        let w = 0.8 + f as f32 * 0.9;
        for s in [-1.0, 1.0] {
            let p = spine[k] + side(k) * (s * w + sway);
            dot(p.x, p.y, 1.0, 1.0, rgba(tail[0], tail[1], tail[2], 0.75 - f as f32 * 0.12));
        }
    }
    // the body, darker at the flanks and lit along the back
    for (k, &h) in HALF.iter().enumerate() {
        let u = k as f32 / n as f32;
        let sd = side(k);
        let mut j = -h;
        while j <= h {
            let p = spine[k] + sd * j;
            let c = colour(u, j);
            let edge = j.abs() > h - 0.6;
            let k_light = if edge {
                0.8
            } else if j.abs() < 0.5 && (0.15..0.7).contains(&u) {
                1.08
            } else {
                1.0
            };
            let ch = |v: u8| (v as f32 * k_light).min(255.0) as u8;
            dot(p.x, p.y, 1.0, 1.0, rgba(ch(c[0]), ch(c[1]), ch(c[2]), 0.96));
            j += 0.6;
        }
    }
    // the eyes
    for s in [-1.0, 1.0] {
        let p = spine[2] + side(2) * s * 1.4;
        dot(p.x, p.y, 1.0, 1.0, rgba(24, 20, 22, 0.95));
    }
    let r = (t * 0.9 + (i % 11) as f32 * 0.37).fract();
    let head = c.pos;
    dot(head.x - r * 8.0, head.y, r * 16.0, 1.0, rgba(236, 248, 255, (1.0 - r) * 0.25));
}

/// A bright reef fish: yellow, blue, orange or violet, a body of four dots.
fn fish(c: &Critter, i: u32) {
    const PATS: [[[u8; 3]; 3]; 4] = [
        [[252, 214, 40], [252, 214, 40], [60, 60, 70]],
        [[40, 120, 230], [40, 120, 230], [250, 220, 60]],
        [[250, 130, 40], [250, 250, 244], [250, 130, 40]],
        [[200, 90, 220], [250, 160, 230], [200, 90, 220]],
    ];
    let (head, back, t) = (c.pos, c.heading(), c.clock);
    let pat = &PATS[i as usize % 4];
    for j in 0..4 {
        let p = head - back * j as f32 * 2.0;
        let wag = (t * 7.0 - j as f32 * 1.1).sin() * 0.8;
        let col = pat[j.min(2)];
        dot(p.x - 1.0, p.y - 1.0 + wag, 2.0, 2.0, rgba(col[0], col[1], col[2], 0.95));
    }
}

/// A dolphin: a fin cutting the water, or its body arching clear with a ring of splash where it leaves and lands.
fn dolphin(c: &Critter) {
    let (at, back) = (c.pos, c.heading());
    for j in 0..7 {
        let p = at - back * j as f32 * 3.0;
        let h = leap(c.clock - j as f32 * 0.07, c.seed);
        let col = if j == 0 { rgba(70, 96, 128, 1.0) } else { rgba(104, 136, 168, 1.0) };
        if h > 0.5 {
            dot(p.x - 2.0, p.y - h - 2.0, 4.0, 3.0, col);
            dot(p.x - 1.0, p.y - h + 1.0, 2.0, 1.0, rgba(236, 240, 244, 0.9));
        } else if j < 2 {
            dot(p.x - 1.0, p.y - 3.0, 2.0, 3.0, rgba(86, 116, 148, 0.95));
        }
    }
    let u = leap_u(c.clock, c.seed);
    for (off, back_by) in [(0.0_f32, 1.0_f32), (1.0, 0.0)] {
        let age = u - off;
        if (0.0..0.5).contains(&age) {
            let p = at - back * (back_by * 20.0 + age * 10.0);
            let r = 2.0 + age * 18.0;
            for s in 0..12 {
                let a = s as f32 / 12.0 * std::f32::consts::TAU;
                let col = rgba(240, 248, 255, 0.8 * (1.0 - age * 2.0));
                dot(p.x + a.cos() * r, p.y + a.sin() * r * 0.45, 1.0, 1.0, col);
            }
        }
    }
}

/// A galah in flight, wings beating, with its shadow on the ground.
fn galah(x: f32, y: f32, h: f32, face: f32, t: f32) {
    let y0 = y - h;
    let flap = (t * 9.0).sin();
    dot(x - 2.0, y0, 5.0, 2.0, rgba(232, 122, 152, 1.0));
    dot(x - 2.0, y0 - 1.0, 5.0, 1.0, rgba(150, 150, 162, 1.0));
    dot(x + face * 3.0, y0 - 1.0, 2.0, 2.0, rgba(236, 226, 228, 1.0));
    dot(x - face * 4.0, y0, 2.0, 1.0, rgba(150, 150, 162, 1.0));
    dot(x - 1.0, y0 - 3.0 - flap * 2.0, 1.0, 3.0, rgba(168, 168, 180, 1.0));
    dot(x + 1.0, y0 - 3.0 - flap * 2.0, 1.0, 3.0, rgba(168, 168, 180, 1.0));
    dot(x - 2.0, y, 5.0, 1.0, rgba(20, 16, 12, 0.16));
}

/// An egret standing in the shallows, its neck bobbing.
fn egret(x: f32, y: f32, t: f32) {
    let bob = (t * 1.1).sin();
    dot(x, y - 6.0, 4.0, 4.0, rgba(244, 244, 240, 1.0));
    dot(x + 3.0, y - 10.0 + bob, 1.0, 5.0, rgba(244, 244, 240, 1.0));
    dot(x + 3.0, y - 10.0 + bob, 3.0, 1.0, rgba(230, 190, 60, 1.0));
    dot(x + 1.0, y - 2.0, 1.0, 4.0, rgba(60, 50, 40, 1.0));
    dot(x + 3.0, y - 2.0, 1.0, 4.0, rgba(60, 50, 40, 1.0));
}

/// A scarlet macaw with blue and yellow wings, high over the trees.
fn macaw(x: f32, y: f32, h: f32, dir: f32, t: f32) {
    let y0 = y - h;
    let flap = (t * 8.0).sin();
    dot(x - 4.0, y0, 9.0, 4.0, rgba(214, 40, 36, 1.0));
    dot(x + dir * 5.0, y0 - 2.0, 4.0, 4.0, rgba(226, 52, 44, 1.0));
    dot(x + dir * 8.0, y0 - 1.0, 2.0, 2.0, rgba(244, 238, 220, 1.0));
    dot(x - dir * 15.0, y0 + 1.0, 12.0, 2.0, rgba(48, 92, 214, 1.0));
    dot(x - dir * 9.0, y0, 6.0, 1.0, rgba(236, 190, 50, 1.0));
    dot(x - 3.0, y0 - 4.0 - flap * 4.0, 5.0, 4.0, rgba(48, 100, 224, 1.0));
    dot(x - 3.0, y0 - 5.0 - flap * 4.0, 5.0, 1.0, rgba(240, 196, 56, 1.0));
    dot(x - 3.0, y, 6.0, 1.0, rgba(10, 30, 10, 0.18));
}

/// A gull, wings up or down, and its shadow on the water.
fn gull(x: f32, y: f32, h: f32, t: f32) {
    let y0 = y - h;
    let up = ((t * 4.0).sin() > 0.0) as i32 as f32;
    let c = rgba(246, 248, 252, 1.0);
    let d = rgba(120, 130, 150, 1.0);
    dot(x - 1.0, y0, 3.0, 1.0, c);
    dot(x - 4.0, y0 - 1.0 + up * 2.0, 3.0, 1.0, c);
    dot(x + 2.0, y0 - 1.0 + up * 2.0, 3.0, 1.0, c);
    dot(x - 5.0, y0 - 2.0 + up * 4.0, 1.0, 1.0, d);
    dot(x + 5.0, y0 - 2.0 + up * 4.0, 1.0, 1.0, d);
    dot(x - 1.0, y, 3.0, 1.0, rgba(10, 30, 60, 0.25));
}

/// A hawk soaring on still wings.
fn hawk(x: f32, y: f32, h: f32) {
    let y0 = y - h;
    let c = rgba(46, 38, 34, 0.95);
    dot(x - 1.0, y0, 3.0, 2.0, c);
    dot(x - 8.0, y0 - 1.0, 7.0, 1.0, c);
    dot(x + 2.0, y0 - 1.0, 7.0, 1.0, c);
    dot(x - 11.0, y0, 3.0, 1.0, c);
    dot(x + 8.0, y0, 3.0, 1.0, c);
    dot(x - 1.0, y0 + 2.0, 3.0, 2.0, c);
    dot(x - 1.0, y, 5.0, 1.0, rgba(40, 30, 20, 0.18));
}

/// A butterfly: white, yellow, pink or blue, its wings beating quickly.
fn butterfly(x: f32, y: f32, t: f32, i: u32) {
    const COLS: [[u8; 3]; 4] = [[250, 250, 240], [250, 200, 60], [240, 130, 170], [130, 170, 250]];
    let c = COLS[i as usize % 4];
    let y = y + (t * 3.0).sin() * 3.0;
    let flap = ((t * 14.0).sin() * 0.5 + 0.5) * 3.0;
    let col = rgba(c[0], c[1], c[2], 1.0);
    dot(x - 1.0 - flap, y - 1.0, flap + 1.0, 2.0, col);
    dot(x + 1.0, y - 1.0, flap + 1.0, 2.0, col);
    dot(x, y - 1.0, 1.0, 3.0, rgba(40, 30, 30, 1.0));
}

/// A firefly: a glowing dot that fades up and down.
fn firefly(x: f32, y: f32, t: f32, i: u32) {
    let k = rnd(i as i32, 5, 0x91);
    let glow = ((t * (0.5 + k * 0.5)).sin() * 0.5 + 0.5).powi(2);
    dot(x - 2.0, y - 2.0, 5.0, 5.0, rgba(230, 255, 120, 0.12 * glow));
    dot(x - 1.0, y - 1.0, 3.0, 3.0, rgba(240, 255, 150, 0.35 * glow));
    dot(x, y, 1.0, 1.0, rgba(255, 255, 220, 0.95 * glow));
}

/// The life every room of a kind has, added once its builder is done: gulls over open water, hawks over dry country
/// and the high passes, butterflies over meadows and gardens, fireflies in the forest.
pub fn add_theme_life(room: &mut crate::world::Room) {
    let wild = |w: Wild| Species::Wild(w);
    let add = |room: &mut crate::world::Room, w: Wild, x: f32, y: f32, range: f32| {
        room.critters.push(Spawn { species: wild(w), x, y, range });
    };
    let seed = room.seed;
    for i in 0..room.water.len() {
        let (cx, cy, rx) = match room.water[i] {
            Water::Sea { edge } => (edge * 0.45, 250.0, edge * 0.4),
            Water::NorthSea { edge } => (480.0, edge * 0.5, 380.0),
            Water::Island { cx, cy, .. } => (cx, cy, 440.0),
            Water::SouthSea { edge } => (480.0, AH as f32 - edge * 0.45, 380.0),
            Water::EastSea { edge } => (AW as f32 - edge * 0.45, 250.0, edge * 0.4),
            Water::Pond { .. } => continue,
        };
        for k in 0..3 {
            let a = k as f32 * 2.1;
            add(room, Wild::Gull, cx + a.cos() * rx * 0.6, cy + a.sin() * rx * 0.3, rx);
        }
    }
    if matches!(room.theme, Theme::Golden | Theme::TwinRivers | Theme::Heights) {
        for k in 0..2 {
            add(room, Wild::Hawk, 480.0 + (k as f32 * 3.4).cos() * 340.0, 240.0, 340.0);
        }
    }
    let h = |i: i32, k: i32, salt: u32| rnd(i, k, seed ^ salt);
    match room.theme {
        Theme::Forest => {
            for i in 0..16 {
                add(room, Wild::Firefly, 80.0 + h(i, 1, 0x91) * 800.0, 100.0 + h(i, 3, 0x91) * 380.0, 26.0);
            }
        }
        Theme::Downs
        | Theme::Marble
        | Theme::Olive
        | Theme::Lotus
        | Theme::Celestial
        | Theme::Sunrise
        | Theme::Rime => {
            for i in 0..5 {
                add(room, Wild::Butterfly, 120.0 + h(i, 1, 0x31) * 720.0, 130.0 + h(i, 2, 0x31) * 320.0, 70.0);
            }
        }
        _ => {}
    }
}
