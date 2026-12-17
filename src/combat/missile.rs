//! Things foes throw or shoot at the hero: arrows and fireballs. They fly in a straight line until they hit the hero, a
//! wall or the edge of the field, or burn out. A roll or a jump lets them pass (see `App::hero_open`).

use crate::sticks::bar;
use crate::world::Room;
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Arrow,
    Fireball,
}

/// One missile; `pos` is art pixels.
#[derive(Clone, Debug)]
pub struct Missile {
    pub pos: Vec2,
    pub vel: Vec2,
    pub kind: Kind,
    age: f32,
}

impl Missile {
    pub fn new(kind: Kind, pos: Vec2, vel: Vec2) -> Missile {
        Missile { pos, vel, kind, age: 0.0 }
    }

    /// How far below `pos` the ground under it lies, the seconds it lasts, and how near it must pass the hero's feet.
    fn spec(&self) -> (f32, f32, f32) {
        match self.kind {
            Kind::Arrow => (0.0, 1.6, 8.0),
            Kind::Fireball => (9.0, 4.0, 9.0),
        }
    }

    /// Fly for a frame; false once it is spent (burnt out, off the field or into something solid).
    pub fn fly(&mut self, room: &Room, dt: f32) -> bool {
        let (low, life, _) = self.spec();
        self.age += dt;
        self.pos += self.vel * dt;
        let p = self.pos;
        self.age < life
            && (20.0..940.0).contains(&p.x)
            && (40.0..510.0).contains(&p.y)
            && !room.blocked(p + vec2(0.0, low))
    }

    /// Does it reach the hero standing at `hero`?
    pub fn hits(&self, hero: Vec2) -> bool {
        (self.pos - hero).length() < self.spec().2
    }

    /// Where it sorts among the figures.
    pub fn depth(&self) -> f32 {
        self.pos.y + self.spec().0
    }

    pub fn draw(&self, t: f32) {
        match self.kind {
            Kind::Arrow => draw_arrow(self.pos, self.vel),
            Kind::Fireball => draw_ball(self.pos, self.vel, t + self.age * 0.57),
        }
    }
}

/// An arrow a little above the ground at `p`, flying along `d`.
fn draw_arrow(p: Vec2, d: Vec2) {
    let c = vec2(p.x * 2.0, (p.y - 14.0) * 2.0);
    let t = d.normalize_or_zero() * 22.0;
    crate::gfx::rect(c.x - 6.0, p.y * 2.0 + 2.0, 12.0, 3.0, Color::new(0.0, 0.0, 0.0, 0.2));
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
    crate::gfx::rect(c.x - 2.0, c.y - 2.0, 6.0, 4.0, Color::from_rgba(176, 182, 192, 255));
}

/// A fireball: a glowing core in a flicker of flame, with a short tail.
fn draw_ball(p: Vec2, vel: Vec2, t: f32) {
    let p = p * 2.0;
    let dir = vel.normalize_or_zero();
    for i in (1..6).rev() {
        let q = p - dir * (i as f32 * 7.0);
        let k = 1.0 - i as f32 / 6.0;
        draw_circle(q.x, q.y, 3.0 + 8.0 * k, Color::new(1.0, 0.35 + 0.2 * k, 0.1, 0.28 * k + 0.05));
    }
    let f = (t * 30.0).sin() * 1.5;
    draw_circle(p.x, p.y, 15.0 + f, Color::new(1.0, 0.3, 0.05, 0.35));
    draw_circle(p.x, p.y, 10.0 + f * 0.5, Color::new(1.0, 0.55, 0.1, 0.95));
    draw_circle(p.x, p.y, 6.0, Color::new(1.0, 0.85, 0.35, 1.0));
    draw_circle(p.x - 1.0, p.y - 1.0, 3.0, Color::new(1.0, 1.0, 0.85, 1.0));
}
