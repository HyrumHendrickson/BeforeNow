//! The old druid of the Mistletoe Grove: his poses and his fireball fight, and the timeline of the flute lesson.
//!
//! He is calm until the hero strikes him. From then on he no longer talks: whenever the hero is in the room he keeps his
//! distance, backs away from anyone who comes close and throws fireballs, aimed ahead of the
//! hero's walk. A fallen hero is forgiven (`calm`). The flute lesson (now given by the sage of the Mist River) keeps its
//! timeline here: see `part_at` and the functions after it.
//! Positions are art pixels (960x540); the pictures are painted in render pixels (twice that).

use crate::canvas::rnd;
use crate::gfx::rect;
use crate::rig::{Arm, Leg, Pose};
use crate::world::Room;
use macroquad::prelude::*;

/// The roster place of the druid hero, whose robes the old druid wears.
pub const DRUID: usize = 3;
pub const MAX_HP: i32 = 15;
/// Seconds one play of the flute tune lasts (see `music::render_flute`).
pub const TUNE_SECS: f32 = 8.0;
/// Deer carcasses he asks for.
pub const DEER_WANTED: u8 = 3;

const SPEED: f32 = 58.0;
const BALL_SPEED: f32 = 150.0;
/// A fireball hits a hero whose body is this close (art pixels) and who is not high in a jump.
const BALL_REACH: f32 = 9.0;

pub struct Ball {
    pub pos: Vec2,
    vel: Vec2,
    age: f32,
}

/// The steps of the flute lesson, as seconds into it.
pub const SIT: f32 = 1.4;
pub const GIVE: f32 = 3.4;
const DEMO: f32 = 4.6;
const WAIT: f32 = DEMO + TUNE_SECS;
const TURN: f32 = WAIT + 0.8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    /// The hero sits down.
    Sitting,
    /// The druid holds the flute out.
    Giving,
    /// The druid plays.
    Demo,
    /// He lowers the flute and waits.
    Wait,
    /// The hero plays.
    Turn,
    /// Both stand and the hero may play whenever they like.
    Done,
}

pub struct Druid {
    pub home: Vec2,
    pub pos: Vec2,
    pub hp: i32,
    pub mad: bool,
    face: Vec2,
    /// Counts the walk cycle and the seconds he has stood about.
    walk: f32,
    moving: bool,
    clock: f32,
    /// Seconds left of the cast he is winding up (0 when he is not casting) and since the last throw.
    wind: f32,
    since_throw: f32,
    cooldown: f32,
    volley: u32,
    strafe: f32,
    strafe_for: f32,
    cornered: f32,
    hurt: f32,
    kb: Vec2,
    fall: f32,
    pub balls: Vec<Ball>,
    seed: u32,
}

impl Druid {
    pub fn new(home: Vec2) -> Druid {
        Druid {
            home,
            pos: home,
            hp: MAX_HP,
            mad: false,
            face: vec2(0.0, 1.0),
            walk: 0.0,
            moving: false,
            clock: 0.0,
            wind: 0.0,
            since_throw: 9.0,
            cooldown: 1.0,
            volley: 0,
            strafe: 1.0,
            strafe_for: 1.5,
            cornered: 0.0,
            hurt: 9.0,
            kb: Vec2::ZERO,
            fall: 0.0,
            balls: Vec::new(),
            seed: 7,
        }
    }

    pub fn dead(&self) -> bool {
        self.hp <= 0
    }

    /// Forgiven (or risen again): at his post, calm and whole.
    pub fn calm(&mut self) {
        *self = Druid::new(self.home);
        self.hp = MAX_HP;
    }

    /// Can the hero talk to him?
    pub fn can_talk(&self) -> bool {
        !self.mad && !self.dead()
    }

    /// A blow from the hero at `from`.
    pub fn strike(&mut self, from: Vec2, dmg: i32) {
        if self.dead() {
            return;
        }
        self.mad = true;
        self.hp -= dmg;
        self.hurt = 0.0;
        self.wind = 0.0;
        self.cooldown = self.cooldown.max(0.6);
        let d = (self.pos - from).normalize_or_zero();
        self.kb = if d == Vec2::ZERO { vec2(0.0, 1.0) } else { d } * 170.0;
        if self.dead() {
            self.balls.clear();
            self.fall = 0.0;
            self.kb *= 1.5;
        }
    }

    /// Advance by `dt`. `hero` is the hero's feet, `vel` their velocity (art pixels, per second) and `z` their height
    /// off the ground (render pixels). Returns the hits taken by the hero.
    pub fn update(&mut self, room: &Room, hero: Vec2, vel: Vec2, z: f32, dt: f32) -> i32 {
        self.clock += dt;
        self.hurt += dt;
        self.since_throw += dt;
        // knockback slides him along, never into something solid
        let step = self.kb * dt;
        if !room.blocked(self.pos + step) {
            self.pos += step;
        } else {
            self.kb = Vec2::ZERO;
        }
        self.kb *= (-8.0 * dt).exp();
        if self.dead() {
            self.fall += dt;
            self.moving = false;
            return 0;
        }
        let to = hero - self.pos;
        let dist = to.length();
        let toward = to.normalize_or_zero();
        self.moving = false;
        let hits = self.fly(room, hero, z, dt);
        if !self.mad {
            // he turns to look at a hero who comes near, and otherwise at the way he was facing
            if dist < 150.0 && toward != Vec2::ZERO {
                self.face = toward;
            }
            return hits;
        }
        if self.hurt < 0.25 {
            return hits; // staggered
        }
        if toward != Vec2::ZERO {
            self.face = toward;
        }
        self.cooldown -= dt;
        self.strafe_for -= dt;
        if self.strafe_for <= 0.0 {
            self.seed = self.seed.wrapping_add(1);
            self.strafe = if rnd(self.seed as i32, 3, 11) < 0.5 { -1.0 } else { 1.0 };
            self.strafe_for = 1.2 + rnd(self.seed as i32, 5, 17) * 1.8;
        }
        // a hero who gets close is dodged by backing away (he never teleports)
        let hurry = 1.0 + (1.0 - self.hp as f32 / MAX_HP as f32) * 0.5;
        let want = if dist < 88.0 {
            -toward
        } else if dist > 190.0 {
            toward * 0.8
        } else {
            vec2(-toward.y, toward.x) * self.strafe * 0.8
        };
        let speed = SPEED * hurry * if self.wind > 0.0 { 0.15 } else { 1.0 } * if dist < 88.0 { 1.3 } else { 1.0 };
        if want != Vec2::ZERO && self.try_walk(room, want, speed * dt) {
            self.cornered = (self.cornered - dt).max(0.0);
        } else if dist < 88.0 {
            self.cornered += dt;
        }
        // cast: raise the hand, then throw ahead of where the hero is going
        if self.wind > 0.0 {
            self.wind -= dt;
            if self.wind <= 0.0 {
                self.throw(hero, vel);
            }
        } else if self.cooldown <= 0.0 && dist < 280.0 && dist > 22.0 {
            self.wind = if self.hp * 2 < MAX_HP { 0.32 } else { 0.42 };
        }
        hits
    }

    /// Fireballs fly on; returns how many hit the hero.
    fn fly(&mut self, room: &Room, hero: Vec2, z: f32, dt: f32) -> i32 {
        let body = hero + vec2(0.0, -9.0);
        let mut hits = 0;
        self.balls.retain_mut(|b| {
            b.age += dt;
            b.pos += b.vel * dt;
            let gone = b.age > 4.0 || b.pos.x < 20.0 || b.pos.x > 940.0 || b.pos.y < 40.0 || b.pos.y > 510.0;
            if gone {
                return false;
            }
            if z < 26.0 && (b.pos - vec2(0.0, 9.0) - body).length() < BALL_REACH {
                hits += 1;
                return false;
            }
            !room.blocked(b.pos + vec2(0.0, 9.0))
        });
        hits
    }

    fn throw(&mut self, hero: Vec2, vel: Vec2) {
        let from = self.pos + vec2(self.face.x * 7.0, -14.0);
        let flight = ((hero - self.pos).length() / BALL_SPEED).min(1.4);
        // aim where the hero will be, but only partly: a hero who changes course is missed
        let at = hero + vec2(0.0, -9.0) + vel * flight * 0.75;
        let dir = (at - from).normalize_or_zero();
        let dir = if dir == Vec2::ZERO { self.face } else { dir };
        self.volley += 1;
        let fan: &[f32] = if self.volley % 3 == 0 { &[-0.24, 0.0, 0.24] } else { &[0.0] };
        for a in fan {
            let (s, c) = a.sin_cos();
            let d = vec2(dir.x * c - dir.y * s, dir.x * s + dir.y * c);
            self.balls.push(Ball { pos: from + d * 6.0, vel: d * BALL_SPEED, age: 0.0 });
        }
        self.since_throw = 0.0;
        let hurry = 1.0 - (1.0 - self.hp as f32 / MAX_HP as f32) * 0.4;
        self.seed = self.seed.wrapping_add(1);
        self.cooldown = (if fan.len() == 3 { 1.9 } else { 1.05 } + rnd(self.seed as i32, 2, 5) * 0.5) * hurry;
    }

    /// Step along `want`, or round it when something is in the way. False if no way was free.
    fn try_walk(&mut self, room: &Room, want: Vec2, len: f32) -> bool {
        for a in [0.0f32, 0.5, -0.5, 1.0, -1.0, 1.5, -1.5] {
            let (s, c) = a.sin_cos();
            let d = vec2(want.x * c - want.y * s, want.x * s + want.y * c).normalize_or_zero() * len;
            let p = self.pos + d;
            if !room.blocked(p) && (40.0..920.0).contains(&p.x) && (70.0..490.0).contains(&p.y) {
                self.pos = p;
                self.moving = true;
                self.walk += len * 0.2;
                return true;
            }
        }
        false
    }

    // ----- pictures ---------------------------------------------------------------------------------------------

    /// The pose to draw, given the clock `t` of the game.
    pub fn pose(&self) -> Pose {
        let mut p = base();
        // a slow breath while standing about
        let b = (self.clock * 1.7).sin();
        p.arm[0].out += 0.03 * b;
        p.torso.x += 0.02 * b;
        if self.moving {
            let s = self.walk.sin();
            for (i, l) in p.leg.iter_mut().enumerate() {
                let k = if i == 0 { s } else { -s };
                l.fwd = 0.6 * k;
                l.knee = 0.1 + 0.9 * (if i == 0 { -s } else { s }).max(0.0);
            }
            p.arm[0].fwd += 0.5 * s;
            p.hip.y += 0.8 * (self.walk * 2.0).sin().abs();
        }
        if self.hurt < 0.3 {
            // thrown back by the blow
            let k = 1.0 - self.hurt / 0.3;
            p.torso.x -= 0.35 * k;
            p.head.x -= 0.25 * k;
            p.arm[0] = Arm { fwd: 0.9 * k + 0.12, out: 0.8 * k + 0.16, ..p.arm[0] };
            p.arm[1] = Arm { fwd: 0.9 * k + 0.12, out: 0.8 * k + 0.16, ..p.arm[1] };
        } else if self.wind > 0.0 {
            // the right hand goes up and back, the left points the way
            let total = if self.hp * 2 < MAX_HP { 0.32 } else { 0.42 };
            let k = smooth(1.0 - self.wind / total);
            p.arm[1] = Arm { fwd: 2.7 * k + 0.12, out: 0.35, twist: 0.0, elbow: 0.7 * k + 0.35, grip: 0.0 };
            p.arm[0] = Arm { fwd: 1.2 * k + 0.12, out: 0.25, twist: 0.0, elbow: 0.2, grip: 0.0 };
            p.torso.x -= 0.18 * k;
            p.head.x -= 0.1 * k;
        } else if self.since_throw < 0.3 {
            // follow through
            let k = 1.0 - self.since_throw / 0.3;
            p.arm[1] = Arm { fwd: 1.5 * k + 0.12, out: 0.2, twist: 0.0, elbow: 0.3, grip: 0.0 };
            p.torso.x += 0.2 * k;
        }
        crate::anim::ground(p)
    }

    /// The figure; `hero` is where the hero stands (render pixels), for the flute handed over to them.
    pub fn draw(&self, heroes: &crate::characters::Heroes) {
        let at = self.pos * 2.0;
        let facing = self.face.y.atan2(self.face.x);
        let tilt = if self.dead() {
            (self.fall / 0.5).min(1.0) * 1.5 * if self.face.x < 0.0 { 1.0 } else { -1.0 }
        } else {
            0.0
        };
        let tint = if self.hurt < 0.12 {
            Color::new(1.0, 0.3, 0.3, 1.0)
        } else if self.hurt < 0.35 {
            Color::new(1.0, 0.65, 0.6, 1.0)
        } else {
            WHITE
        };
        let pose = self.pose();
        heroes.draw_npc(DRUID, &pose, facing, at, tilt, tint);
        hit_sparks(at + vec2(0.0, -40.0), self.hurt);
        if self.mad && !self.dead() {
            // his hurt shows in a small bar above him
            let k = self.hp as f32 / MAX_HP as f32;
            let (x, y) = (at.x - 22.0, at.y - 92.0);
            rect(x - 1.0, y - 1.0, 46.0, 7.0, Color::new(0.0, 0.0, 0.0, 0.7));
            rect(x, y, 44.0 * k, 5.0, Color::new(0.9, 0.25 + 0.5 * k, 0.2, 1.0));
        }
    }
}

/// One fireball: a glowing core in a flicker of flame, with a short tail.
pub fn draw_ball(b: &Ball, t: f32) {
    let p = b.pos * 2.0;
    let dir = b.vel.normalize_or_zero();
    for i in (1..6).rev() {
        let q = p - dir * (i as f32 * 7.0);
        let k = 1.0 - i as f32 / 6.0;
        draw_circle(q.x, q.y, 3.0 + 8.0 * k, Color::new(1.0, 0.35 + 0.2 * k, 0.1, 0.28 * k + 0.05));
    }
    let f = (t * 30.0 + b.age * 17.0).sin() * 1.5;
    draw_circle(p.x, p.y, 15.0 + f, Color::new(1.0, 0.3, 0.05, 0.35));
    draw_circle(p.x, p.y, 10.0 + f * 0.5, Color::new(1.0, 0.55, 0.1, 0.95));
    draw_circle(p.x, p.y, 6.0, Color::new(1.0, 0.85, 0.35, 1.0));
    draw_circle(p.x - 1.0, p.y - 1.0, 3.0, Color::new(1.0, 1.0, 0.85, 1.0));
}

/// A flute held between two hands (render pixels): a slim wooden tube with finger holes.
pub fn draw_flute(a: Vec2, b: Vec2) {
    let d = (b - a).normalize_or_zero();
    let (a, b) = (a - d * 9.0, b + d * 11.0);
    draw_line(a.x, a.y + 1.0, b.x, b.y + 1.0, 5.0, Color::new(0.35, 0.2, 0.1, 1.0));
    draw_line(a.x, a.y, b.x, b.y, 4.0, Color::new(0.72, 0.5, 0.26, 1.0));
    draw_line(a.x, a.y - 1.0, b.x, b.y - 1.0, 1.5, Color::new(0.93, 0.76, 0.5, 1.0));
    for i in 0..4 {
        let p = a + (b - a) * (0.4 + i as f32 * 0.15);
        draw_circle(p.x, p.y, 1.4, Color::new(0.15, 0.08, 0.04, 1.0));
    }
    draw_circle(a.x, a.y, 2.2, Color::new(0.8, 0.65, 0.2, 1.0));
}

/// Music notes drifting up from `from` (render pixels); they depend only on the clock.
pub fn draw_notes(from: Vec2, t: f32) {
    for k in 0..5 {
        let ph = (t * 0.7 + k as f32 * 0.2).fract();
        let x = from.x + (ph * 7.0 + k as f32 * 2.0).sin() * 16.0 + (k as f32 - 2.0) * 9.0;
        let y = from.y - ph * 64.0;
        let a = (1.0 - ph).min(ph * 6.0).clamp(0.0, 1.0);
        let c = Color::new(1.0, 0.9 - 0.12 * k as f32, 0.45 + 0.1 * k as f32, a);
        draw_circle(x, y, 4.0, c);
        draw_line(x + 3.5, y, x + 3.5, y - 12.0, 2.0, c);
        draw_line(x + 3.5, y - 12.0, x + 9.0, y - 8.0, 2.0, c);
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

pub fn ease(t: f32) -> f32 {
    smooth(t)
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn arm(fwd: f32, out: f32, twist: f32, elbow: f32) -> Arm {
    Arm { fwd, out, twist, elbow, grip: 0.0 }
}

/// Standing with the hands empty and the arms at the sides.
pub fn base() -> Pose {
    Pose {
        arm: [arm(0.12, 0.16, 0.0, 0.35), arm(0.12, 0.16, 0.0, 0.35)],
        leg: [Leg { fwd: 0.0, out: 0.04, knee: 0.0, ankle: 0.0 }, Leg { fwd: 0.0, out: 0.04, knee: 0.0, ankle: 0.0 }],
        bare: true,
        ..Default::default()
    }
}

/// Both hands up at the mouth with the flute across them; `blow` leans the head into it.
pub fn flute_pose(mut p: Pose, blow: bool, t: f32) -> Pose {
    let sway = if blow { (t * 3.2).sin() * 0.05 } else { 0.0 };
    p.arm[0] = arm(1.3, 0.2, 0.3, 2.3);
    p.arm[1] = arm(1.2, 0.1, -0.3, 2.4);
    p.head.x += 0.1 + sway;
    p.head.z += sway;
    p.torso.x += 0.05;
    p.bare = true;
    p
}

/// Sitting cross-legged on the ground; `k` is how far down (0 standing, 1 seated).
pub fn sit_pose(mut p: Pose, k: f32) -> Pose {
    for l in &mut p.leg {
        l.fwd += (1.25 - l.fwd) * k;
        l.knee += (2.5 - l.knee) * k;
        l.out += (0.55 - l.out) * k;
    }
    p.torso.x -= 0.06 * k;
    p.bare = true;
    crate::anim::ground(p)
}

const END: f32 = TURN + TUNE_SECS + 1.6;

/// Where the flute lesson is, `t` seconds into it.
pub fn part_at(t: f32) -> Part {
    if t < SIT {
        Part::Sitting
    } else if t < GIVE {
        Part::Giving
    } else if t < WAIT {
        Part::Demo
    } else if t < TURN {
        Part::Wait
    } else if t < TURN + TUNE_SECS {
        Part::Turn
    } else {
        Part::Done
    }
}

/// How far down the hero is in the lesson, 0 to 1 (easing down at the start and up at the end).
pub fn sit_k(t: f32) -> f32 {
    smooth((t / 0.9).clamp(0.0, 1.0).min(((END - t) / 0.8).clamp(0.0, 1.0)))
}

/// Is the teacher's flute sounding, or the hero's?
pub fn teacher_plays(t: f32) -> bool {
    part_at(t) == Part::Demo && t > DEMO
}
pub fn hero_plays(t: f32) -> bool {
    part_at(t) == Part::Turn && t > TURN + 0.3
}
/// True once the lesson has run its course.
pub fn lesson_over(t: f32) -> bool {
    t >= END
}

/// The teacher's pose in the lesson at `t`, from the pose `p` they stand in.
pub fn teacher_pose(mut p: Pose, t: f32, clock: f32) -> Pose {
    match part_at(t) {
        Part::Giving | Part::Wait => {
            p.arm[1] = Arm { fwd: 1.35, out: 0.2, twist: 0.0, elbow: 0.35, grip: 0.0 };
            p.torso.x += 0.08;
        }
        Part::Demo => p = flute_pose(p, teacher_plays(t), clock),
        _ => {}
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grove() -> (Vec<Room>, Vec2) {
        let rooms = crate::rooms::build();
        let n = rooms[crate::rooms::MISTLETOE_GROVE].npcs[0];
        (rooms, vec2(n.0, n.1))
    }

    #[test]
    fn a_calm_druid_stays_and_a_struck_one_fights() {
        let (rooms, home) = grove();
        let room = &rooms[crate::rooms::MISTLETOE_GROVE];
        let mut d = Druid::new(home);
        let hero = home + vec2(0.0, 60.0);
        for _ in 0..100 {
            d.update(room, hero, Vec2::ZERO, 0.0, 0.05);
        }
        assert!(d.balls.is_empty() && d.pos == home && d.can_talk());
        d.strike(hero, 1);
        assert!(d.mad && !d.can_talk() && d.hp == MAX_HP - 1);
        let mut thrown = false;
        for _ in 0..200 {
            d.update(room, hero, Vec2::ZERO, 0.0, 0.05);
            thrown |= !d.balls.is_empty();
        }
        assert!(thrown, "he never threw a fireball");
        d.calm();
        assert!(!d.mad && d.hp == MAX_HP && d.pos == home);
    }

    #[test]
    fn he_backs_away_from_a_close_hero_and_takes_fifteen_blows() {
        let (rooms, home) = grove();
        let room = &rooms[crate::rooms::MISTLETOE_GROVE];
        let mut d = Druid::new(home);
        d.strike(home + vec2(0.0, 20.0), 1);
        let hero = home + vec2(0.0, 30.0);
        let before = (d.pos - hero).length();
        for _ in 0..30 {
            d.update(room, hero, Vec2::ZERO, 0.0, 0.05);
        }
        assert!((d.pos - hero).length() > before + 10.0, "he held his ground");
        let mut blows = 1;
        while !d.dead() {
            d.strike(hero, 1);
            blows += 1;
        }
        assert_eq!(blows, 15);
    }
}
