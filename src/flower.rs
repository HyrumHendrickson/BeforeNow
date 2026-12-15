//! The heron flower: the delicate blossom the sensei asks the hero to plant on the island of his forefathers. A patch of
//! them grows by the White Heron castle; one is carried (it dies at the first blow) and planted in the Ring of Giants.

use crate::gfx::rect;
use macroquad::prelude::*;

/// Where the patch grows in the Castle of the White Heron and where the flower is planted in the Ring of Giants
/// (art pixels).
pub const PATCH: Vec2 = vec2(566.0, 332.0);
pub const PLANT: Vec2 = vec2(528.0, 338.0);
/// How near (art pixels) the hero must be to pick or plant.
pub const REACH: f32 = 26.0;
/// Seconds the hero kneels to plant it.
pub const PLANT_SECS: f32 = 1.6;

const STEM: Color = Color::new(0.30, 0.56, 0.28, 1.0);
const STEM_LIT: Color = Color::new(0.50, 0.76, 0.38, 1.0);
const PETAL: [Color; 3] =
    [Color::new(0.80, 0.56, 0.72, 1.0), Color::new(0.97, 0.82, 0.90, 1.0), Color::new(1.0, 0.96, 0.98, 1.0)];
const HEART: Color = Color::new(0.98, 0.78, 0.26, 1.0);

/// One blossom whose stem foot is at `foot` (render pixels), `h` tall, leaning by `sway`.
fn bloom(foot: Vec2, h: f32, sway: f32) {
    let top = foot + vec2(sway, -h);
    let n = (h / 2.0) as i32;
    for i in 0..=n {
        let k = i as f32 / n as f32;
        let p = foot + (top - foot) * k + vec2(sway * 0.3 * (k * 3.1).sin(), 0.0);
        let (x, y) = ((p.x / 2.0).round() * 2.0, (p.y / 2.0).round() * 2.0);
        rect(x, y, 2.0, 2.0, if i % 2 == 0 { STEM } else { STEM_LIT });
    }
    // two leaves
    let mid = foot + (top - foot) * 0.45;
    rect(mid.x - 6.0, mid.y - 2.0, 6.0, 2.0, STEM_LIT);
    rect(mid.x - 8.0, mid.y, 4.0, 2.0, STEM);
    rect(mid.x + 2.0, mid.y - 6.0, 6.0, 2.0, STEM_LIT);
    rect(mid.x + 6.0, mid.y - 4.0, 4.0, 2.0, STEM);
    // five soft petals round a gold heart
    let (cx, cy) = ((top.x / 2.0).round() * 2.0, (top.y / 2.0).round() * 2.0);
    for (dx, dy, c) in [(-4.0, -2.0, 1), (4.0, -2.0, 1), (0.0, -6.0, 2), (-2.0, 3.0, 0), (2.0, 3.0, 0)] {
        rect(cx + dx - 2.0, cy + dy - 2.0, 5.0, 5.0, PETAL[c]);
    }
    rect(cx - 2.0, cy - 2.0, 4.0, 4.0, HEART);
}

/// The patch by the castle: a handful of blooms (art pixels).
pub fn draw_patch(p: Vec2, t: f32) {
    let c = p * 2.0;
    rect(c.x - 22.0, c.y + 2.0, 44.0, 4.0, Color::new(0.0, 0.0, 0.0, 0.18));
    for (i, (dx, h)) in [(-16.0f32, 20.0f32), (-6.0, 28.0), (6.0, 24.0), (15.0, 18.0), (0.0, 16.0)].iter().enumerate() {
        bloom(c + vec2(*dx, 2.0 - (i % 2) as f32 * 2.0), *h, (t * 1.6 + i as f32 * 1.3).sin() * 2.0);
    }
}

/// The planted flower, grown tall and alone (art pixels).
pub fn draw_planted(p: Vec2, t: f32) {
    let c = p * 2.0;
    rect(c.x - 12.0, c.y + 2.0, 24.0, 4.0, Color::new(0.30, 0.20, 0.12, 0.5));
    bloom(c + vec2(0.0, 2.0), 34.0, (t * 1.2).sin() * 2.0);
    bloom(c + vec2(-8.0, 3.0), 20.0, (t * 1.4 + 1.0).sin() * 2.0);
    bloom(c + vec2(8.0, 3.0), 22.0, (t * 1.3 + 2.0).sin() * 2.0);
}

/// The flower held up in the hand at `hand` (render pixels).
pub fn draw_held(hand: Vec2, side: f32, t: f32) {
    let d = if side < 0.0 { -1.0 } else { 1.0 };
    bloom(hand + vec2(-d * 2.0, 8.0), 34.0, d * 4.0 + (t * 3.0).sin());
}

const GOLD: [Color; 3] =
    [Color::new(0.62, 0.42, 0.12, 1.0), Color::new(0.92, 0.72, 0.24, 1.0), Color::new(1.0, 0.92, 0.58, 1.0)];
const LAPIS: Color = Color::new(0.16, 0.30, 0.62, 1.0);

/// A golden funerary jar with a lapis band and a jackal-headed lid, its foot at `foot` (render pixels).
fn jar(foot: Vec2, scale: f32) {
    let (x, y) = ((foot.x / 2.0).round() * 2.0, (foot.y / 2.0).round() * 2.0);
    let s = scale;
    rect(x - 9.0 * s, y - 6.0 * s, 18.0 * s, 6.0 * s, GOLD[0]);
    rect(x - 11.0 * s, y - 18.0 * s, 22.0 * s, 12.0 * s, GOLD[1]);
    rect(x - 11.0 * s, y - 18.0 * s, 6.0 * s, 12.0 * s, GOLD[2]);
    rect(x - 11.0 * s, y - 14.0 * s, 22.0 * s, 3.0 * s, LAPIS);
    rect(x - 7.0 * s, y - 24.0 * s, 14.0 * s, 6.0 * s, GOLD[1]);
    rect(x - 7.0 * s, y - 24.0 * s, 4.0 * s, 6.0 * s, GOLD[2]);
    rect(x - 2.0 * s, y - 32.0 * s, 4.0 * s, 8.0 * s, GOLD[0]);
    rect(x - 5.0 * s, y - 32.0 * s, 4.0 * s, 4.0 * s, GOLD[1]);
}

/// A treasure carried before the hero's chest.
pub fn draw_treasure(hand: Vec2) {
    jar(hand + vec2(0.0, 4.0), 1.0);
}

/// A treasure on the ground (art pixels): a glint while it waits to be taken, steady once it is home on its plinth.
pub fn draw_treasure_ground(p: Vec2, t: f32, home: bool) {
    let c = p * 2.0;
    rect(c.x - 16.0, c.y + 2.0, 32.0, 4.0, Color::new(0.0, 0.0, 0.0, 0.25));
    if home {
        rect(c.x - 18.0, c.y - 4.0, 36.0, 8.0, Color::new(0.78, 0.68, 0.52, 1.0));
        rect(c.x - 18.0, c.y - 4.0, 36.0, 2.0, Color::new(0.94, 0.88, 0.74, 1.0));
        jar(c + vec2(0.0, -4.0), 1.0);
    } else {
        jar(c, 1.0);
        let k = (t * 3.0 + p.x).sin();
        if k > 0.4 {
            rect(c.x + 8.0, c.y - 34.0, 2.0, 8.0, Color::new(1.0, 1.0, 0.9, 1.0));
            rect(c.x + 5.0, c.y - 31.0, 8.0, 2.0, Color::new(1.0, 1.0, 0.9, 1.0));
        }
    }
}
