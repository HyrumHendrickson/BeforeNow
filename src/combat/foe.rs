//! What every foe shares: health, the flash and shove of a blow, sparks and a health bar, and the hero's swing that
//! reaches them. Animals, the druid and the folk all fight through this; only their behaviour is their own.

use crate::gfx::rect;
use crate::world::Room;
use macroquad::prelude::*;

/// Seconds a struck foe's health bar stays up.
const BAR_SECS: f32 = 2.5;

/// A foe's health and the blow it last took. Positions and pushes are art pixels.
#[derive(Clone, Debug)]
pub struct Vitals {
    pub hp: i32,
    pub max: i32,
    /// Seconds since the last blow.
    pub hurt: f32,
    kb: Vec2,
}

impl Vitals {
    pub fn new(max: i32) -> Vitals {
        Vitals { hp: max, max, hurt: 9.0, kb: Vec2::ZERO }
    }

    pub fn dead(&self) -> bool {
        self.hp <= 0
    }

    /// Whole again, as if never struck.
    pub fn heal(&mut self) {
        *self = Vitals::new(self.max);
    }

    /// A blow of `dmg` that shoves the foe along `push` (art pixels a second).
    pub fn take(&mut self, dmg: i32, push: Vec2) {
        self.hp -= dmg;
        self.hurt = 0.0;
        self.kb = push;
    }

    /// Time passes: the shove slides `pos` along and dies away, never into something solid.
    pub fn tick(&mut self, room: &Room, pos: &mut Vec2, dt: f32) {
        self.hurt += dt;
        let step = self.kb * dt;
        if step != Vec2::ZERO {
            if room.blocked(*pos + step) {
                self.kb = Vec2::ZERO;
            } else {
                *pos += step;
            }
        }
        self.kb *= (-8.0 * dt).exp();
    }

    /// Red for a moment after a blow, then fading back.
    pub fn tint(&self) -> Color {
        if self.hurt < 0.12 {
            Color::new(1.0, 0.3, 0.3, 1.0)
        } else if self.hurt < 0.35 {
            Color::new(1.0, 0.68, 0.64, 1.0)
        } else {
            WHITE
        }
    }

    /// Sparks at `body` where the blow landed, and a health bar of width `w` centred over `top` (render pixels), shown
    /// for a while after a blow, or `always` while the fight lasts.
    pub fn draw(&self, body: Vec2, top: Vec2, w: f32, always: bool) {
        hit_sparks(body, self.hurt);
        if self.dead() || (!always && self.hurt >= BAR_SECS) {
            return;
        }
        let a = if always { 1.0 } else { ((BAR_SECS - self.hurt) * 2.0).min(1.0) };
        let f = (self.hp as f32 / self.max as f32).clamp(0.0, 1.0);
        let x = top.x - w / 2.0;
        rect(x - 1.0, top.y - 1.0, w + 2.0, 6.0, Color::new(0.0, 0.0, 0.0, 0.7 * a));
        rect(x, top.y, w * f, 4.0, Color::new(0.9 - 0.5 * f, 0.3 + 0.55 * f, 0.2, a));
    }
}

/// Anything the hero's swing can strike.
pub trait Foe {
    /// Where it stands (art pixels).
    fn at(&self) -> Vec2;
    /// Can a blow land on it now?
    fn open(&self) -> bool;
    /// The hero at `from` lands a blow of `dmg`.
    fn strike(&mut self, room: &Room, from: Vec2, dmg: i32);
    /// Extra reach for a big body.
    fn girth(&self) -> f32 {
        0.0
    }
}

/// Is something at `to` (from the hero's feet) in the swing's reach? The swing is wide: a fan ahead of the hero that
/// reaches a little behind the shoulders, and anything right next to them is struck whatever the way they face.
pub fn hits_cone(to: Vec2, reach: f32, fwd: Vec2) -> bool {
    let d = to.length();
    d < reach && (d < 15.0 || to.normalize_or_zero().dot(fwd) > -0.2)
}

/// The hero at `hero`, facing `fwd`, swings with `reach`: every open foe in the fan takes `dmg`.
pub fn swing<'a, F: Foe + 'a>(
    foes: impl IntoIterator<Item = &'a mut F>,
    room: &Room,
    hero: Vec2,
    fwd: Vec2,
    reach: f32,
    dmg: i32,
) {
    for f in foes {
        if f.open() && hits_cone(f.at() - hero, reach + f.girth(), fwd) {
            f.strike(room, hero, dmg);
        }
    }
}

/// A burst of sparks and a ring where a blow landed, `age` seconds ago (render pixels); gone after a third of a second.
pub fn hit_sparks(at: Vec2, age: f32) {
    if age > 0.33 {
        return;
    }
    let k = age / 0.33;
    for i in 0..8 {
        let a = i as f32 * 0.785 + 0.3;
        let d = vec2(a.cos(), a.sin());
        let (r0, r1) = (6.0 + 26.0 * k, 14.0 + 40.0 * k);
        let c = Color::new(1.0, 0.95 - 0.4 * k, 0.5 - 0.3 * k, 1.0 - k);
        draw_line(at.x + d.x * r0, at.y + d.y * r0, at.x + d.x * r1, at.y + d.y * r1, 3.0 * (1.0 - k) + 1.0, c);
    }
    draw_circle_lines(at.x, at.y, 8.0 + 30.0 * k, 3.0, Color::new(1.0, 1.0, 1.0, 0.8 * (1.0 - k)));
}
