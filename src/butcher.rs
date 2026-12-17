//! Butchering with the hunting knife: how long it takes, what it yields, the kneeling pose and the knife itself.

use crate::creatures::Species;
use crate::gfx::rect;
use crate::rig::Pose;
use macroquad::prelude::*;

/// Seconds the hero must hold the key beside a carcass before the knife comes out, and seconds the work takes.
pub const HOLD_SECS: f32 = 0.4;
pub const WORK_SECS: f32 = 2.6;
/// How close (art pixels) the hero must be to the carcass.
pub const REACH: f32 = 28.0;

/// Pieces of meat a carcass gives (there are no pelts: the hungry want food).
pub fn yield_of(s: Species) -> u16 {
    match s {
        Species::Hare => 1,
        Species::Sheep | Species::Goat => 3,
        Species::Deer => 4,
        Species::Horse => 6,
        Species::Bison => 8,
        Species::Bear => 6,
        Species::Wolf => 2,
        Species::Shark | Species::Wild(_) => 0,
    }
}

/// Kneeling over the carcass, the left hand holding it down and the right sawing with the knife.
pub fn pose(t: f32) -> Pose {
    let mut p = crate::druid::base();
    for l in &mut p.leg {
        l.fwd = 1.2;
        l.knee = 2.1;
    }
    p.leg[1].fwd = 0.8;
    p.torso.x = 0.75;
    p.head.x = 0.3;
    let saw = (t * 13.0).sin();
    p.arm[0].fwd = 1.15;
    p.arm[0].elbow = 0.5;
    p.arm[0].out = 0.15;
    p.arm[1].fwd = 1.2 + 0.18 * saw;
    p.arm[1].out = 0.1;
    p.arm[1].elbow = 0.9 + 0.35 * saw;
    p.torso.y = 0.05 * saw;
    p.bare = true;
    crate::anim::ground(p)
}

/// A small knife in a hand (render pixels): a wooden grip and a short steel blade pointing down and ahead.
pub fn draw_knife(hand: Vec2, toward: f32) {
    let d = if toward < 0.0 { -1.0 } else { 1.0 };
    let (x, y) = (hand.x.round(), hand.y.round());
    rect(x - 2.0 * d - 2.0, y - 3.0, 4.0, 6.0, Color::from_rgba(96, 62, 38, 255));
    rect(x - 2.0 * d - 2.0, y - 3.0, 2.0, 6.0, Color::from_rgba(126, 86, 52, 255));
    for i in 0..6 {
        let bx = x + d * (2.0 + i as f32 * 3.0);
        let by = y + 1.0 + i as f32 * 1.0;
        rect(bx - 2.0, by - 2.0, 4.0, 4.0, Color::from_rgba(150, 162, 176, 255));
        rect(bx - 2.0, by - 2.0, 4.0, 2.0, Color::from_rgba(224, 232, 240, 255));
    }
}
