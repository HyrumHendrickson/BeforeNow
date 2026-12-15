//! Branches and fire-making: the stick the hero holds, the one lying on the ground, and the poses of pulling a branch off
//! a tree and of working a fire drill.

use crate::gfx::rect;
use crate::rig::Pose;
use macroquad::prelude::*;

/// Seconds the hero reaches up and wrenches a branch loose, and seconds the drill takes to raise a flame.
pub const PULL_SECS: f32 = 0.8;
pub const LIGHT_SECS: f32 = 3.6;
/// How near (art pixels) a tree's foot or a stick on the ground must be.
pub const REACH: f32 = 26.0;

const BARK: [Color; 3] =
    [Color::new(0.30, 0.20, 0.12, 1.0), Color::new(0.46, 0.32, 0.20, 1.0), Color::new(0.64, 0.48, 0.30, 1.0)];

/// A line of 3x3 blocks (render pixels) from `a` to `b`.
fn bar(a: Vec2, b: Vec2, tones: [Color; 3]) {
    let n = ((b - a).length() / 2.0).ceil().max(1.0) as i32;
    for i in 0..=n {
        let p = a + (b - a) * (i as f32 / n as f32);
        let (x, y) = ((p.x / 2.0).round() * 2.0, (p.y / 2.0).round() * 2.0);
        rect(x - 1.0, y, 4.0, 4.0, tones[0]);
        rect(x - 2.0, y - 1.0, 4.0, 3.0, tones[1]);
        rect(x - 2.0, y - 1.0, 2.0, 1.0, tones[2]);
    }
}

/// A branch held upright in a hand at `hand` (render pixels): a knotted limb with side twigs and a few leaves at the top.
pub fn draw_held(hand: Vec2, side: f32) {
    let d = if side < 0.0 { -1.0 } else { 1.0 };
    let top = hand + vec2(d * 8.0, -44.0);
    let foot = hand + vec2(-d * 2.0, 10.0);
    bar(foot, top, BARK);
    bar(hand + vec2(d * 3.0, -18.0), hand + vec2(d * 17.0, -30.0), BARK);
    bar(hand + vec2(d * 5.0, -30.0), hand + vec2(-d * 6.0, -40.0), BARK);
    for (dx, dy, c) in [(8.0f32, -48.0f32, 0), (-2.0, -46.0, 1), (18.0, -33.0, 1), (-8.0, -43.0, 0)] {
        let (x, y) = (hand.x + d * dx, hand.y + dy);
        let g = if c == 0 { Color::from_rgba(70, 140, 60, 255) } else { Color::from_rgba(104, 170, 70, 255) };
        rect(x - 4.0, y - 2.0, 8.0, 6.0, Color::from_rgba(40, 90, 44, 255));
        rect(x - 4.0, y - 4.0, 8.0, 6.0, g);
        rect(x - 2.0, y - 4.0, 3.0, 2.0, Color::from_rgba(150, 204, 100, 255));
    }
}

/// A dry stick on the ground at `p` (art pixels): a short limb with two snapped twigs.
pub fn draw_ground(p: Vec2) {
    let c = p * 2.0;
    rect(c.x - 12.0, c.y + 2.0, 24.0, 3.0, Color::new(0.0, 0.0, 0.0, 0.22));
    bar(c + vec2(-12.0, 0.0), c + vec2(12.0, -3.0), BARK);
    bar(c + vec2(-2.0, -1.0), c + vec2(3.0, -9.0), BARK);
    bar(c + vec2(5.0, -2.0), c + vec2(10.0, 3.0), BARK);
}

/// Where the sword stands in the stone of the Ring of Giants (the stone's foot, art pixels).
pub const STONE: Vec2 = vec2(470.0, 304.0);

/// The sword in the stone: pommel, grip, guard and a hand of blade standing out of the squat centre stone, with a
/// glint that comes and goes. Drawn on top of the baked stone.
pub fn draw_stone_sword(t: f32) {
    let (x, y) = (STONE.x * 2.0, (STONE.y - 21.0) * 2.0);
    let steel = [
        Color::from_rgba(120, 130, 150, 255),
        Color::from_rgba(188, 198, 214, 255),
        Color::from_rgba(244, 248, 255, 255),
    ];
    let gold =
        [Color::from_rgba(130, 92, 30, 255), Color::from_rgba(214, 170, 66, 255), Color::from_rgba(250, 220, 120, 255)];
    let leather = Color::from_rgba(92, 56, 40, 255);
    // blade, then the guard, the grip and the pommel
    rect(x - 3.0, y - 8.0, 6.0, 12.0, steel[0]);
    rect(x - 3.0, y - 8.0, 3.0, 12.0, steel[1]);
    rect(x - 3.0, y - 8.0, 2.0, 12.0, steel[2]);
    rect(x - 14.0, y - 12.0, 28.0, 6.0, gold[0]);
    rect(x - 14.0, y - 12.0, 28.0, 3.0, gold[1]);
    rect(x - 14.0, y - 12.0, 8.0, 2.0, gold[2]);
    rect(x - 3.0, y - 32.0, 6.0, 20.0, leather);
    rect(x - 3.0, y - 32.0, 2.0, 20.0, Color::from_rgba(140, 96, 64, 255));
    for k in 0..4 {
        rect(x - 3.0, y - 28.0 + k as f32 * 5.0, 6.0, 1.0, Color::from_rgba(60, 36, 28, 255));
    }
    rect(x - 6.0, y - 40.0, 12.0, 9.0, gold[0]);
    rect(x - 6.0, y - 40.0, 12.0, 5.0, gold[1]);
    rect(x - 5.0, y - 40.0, 4.0, 2.0, gold[2]);
    // a glint on the guard
    let g = ((t * 1.3).sin() * 0.5 + 0.5).powi(6);
    if g > 0.05 {
        let c = Color::new(1.0, 1.0, 0.9, g);
        rect(x - 9.0, y - 10.0, 2.0, 2.0, c);
        rect(x - 12.0, y - 9.0, 8.0, 0.0f32.max(1.0), c);
        rect(x - 8.0, y - 14.0, 1.0, 9.0, c);
    }
}

/// An arrow in flight at `p` (art pixels, on the ground), a little above the ground, flying along `d`.
pub fn draw_arrow(p: Vec2, d: Vec2) {
    let c = vec2(p.x * 2.0, (p.y - 14.0) * 2.0);
    let t = d.normalize_or_zero() * 22.0;
    rect(c.x - 6.0, p.y * 2.0 + 2.0, 12.0, 3.0, Color::new(0.0, 0.0, 0.0, 0.2));
    bar(
        c - t,
        c,
        [Color::from_rgba(70, 50, 30, 255), Color::from_rgba(130, 96, 60, 255), Color::from_rgba(196, 156, 104, 255)],
    );
    bar(
        c - t,
        c - t * 0.8,
        [
            Color::from_rgba(150, 40, 36, 255),
            Color::from_rgba(236, 232, 220, 255),
            Color::from_rgba(255, 255, 250, 255),
        ],
    );
    rect(c.x - 2.0, c.y - 2.0, 6.0, 4.0, Color::from_rgba(176, 182, 192, 255));
}

/// Reaching up with the right hand, then wrenching the branch down: `k` runs 0..1.
pub fn pull_pose(k: f32) -> Pose {
    let mut p = crate::druid::base();
    let up = (k / 0.45).min(1.0);
    let yank = ((k - 0.5) / 0.4).clamp(0.0, 1.0);
    p.arm[1].fwd = 2.7 * up - 1.3 * yank;
    p.arm[1].out = 0.35;
    p.arm[1].elbow = 0.3 + 0.9 * yank;
    p.arm[0].fwd = 0.5 * up;
    p.torso.x = -0.18 * yank + 0.05 * up;
    p.head.x = -0.25 * up;
    for l in &mut p.leg {
        l.knee = 0.5 * yank;
        l.fwd = 0.25 * yank;
    }
    p.bare = true;
    crate::anim::ground(p)
}

/// Kneeling over the stick and rolling the drill between both hands.
pub fn drill_pose(t: f32) -> Pose {
    let mut p = crate::druid::base();
    for l in &mut p.leg {
        l.fwd = 1.2;
        l.knee = 2.1;
    }
    p.leg[1].fwd = 0.8;
    p.torso.x = 0.8;
    p.head.x = 0.35;
    let rub = (t * 17.0).sin();
    p.arm[0].fwd = 1.2;
    p.arm[0].elbow = 0.8 + 0.3 * rub;
    p.arm[0].out = 0.1;
    p.arm[1].fwd = 1.2;
    p.arm[1].elbow = 0.8 - 0.3 * rub;
    p.arm[1].out = 0.1;
    p.bare = true;
    crate::anim::ground(p)
}
