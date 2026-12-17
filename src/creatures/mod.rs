//! Every animal: the beasts that graze, walk, rest and shy away from the hero (and the bears and wolves that hunt him),
//! and the wild life that only lives around him: birds, fish, dolphins, kangaroos, butterflies and fireflies.
//!
//! A room lists where its animals start (`Room::critters`). While the room is on screen each animal runs the same small
//! state machine (graze, walk, rest, flee) within a range of its home: on free ground, in the water, or in the air,
//! as its habitat says. Beasts are baked pictures (`animal` draws one pose facing right and the game flips it); the
//! wild life is small and drawn live (`wild.rs`). The wild life has no hitbox: blows pass through it.

use crate::canvas::{Cv, rnd};
use crate::combat::foe::hit_sparks;
use crate::combat::{Foe, Vitals};
use crate::world::Room;
use macroquad::prelude::*;
use std::collections::HashMap;

mod paint;
pub(crate) use paint::{FEET, H, W, swing};
pub use paint::{Gfx, animal};
mod shark;
mod wild;
pub use wild::{Wild, add_theme_life};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Species {
    Sheep,
    Deer,
    Hare,
    /// A bison: a huge dark head and a humped shoulder.
    Bison,
    /// A fjord pony: dun, with a dark stripe down the back and an upright mane.
    Horse,
    /// A mountain goat with a beard and swept-back horns.
    Goat,
    /// A brown bear: it hunts the hero, and its body is too heavy to carry.
    Bear,
    /// A grey wolf: lean and quick, it hunts the hero (and the sheep) in the lands of the north.
    Wolf,
    /// A grey reef shark in the shallows: it hunts the hero when he wades near and bites; dead, it floats away.
    Shark,
    /// The wild life: small, harmless, and never dead, so it has no carcass.
    Wild(Wild),
}

/// Where an animal moves: on free ground, in the water, or in the air at a height over its shadow.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Habitat {
    Land,
    Water,
    Air(f32),
}

fn habitat(s: Species) -> Habitat {
    match s {
        Species::Wild(w) => w.habitat(),
        Species::Shark => Habitat::Water,
        _ => Habitat::Land,
    }
}

/// Whether it lives in the water (and so starts there, not on free ground).
pub fn swims(s: Species) -> bool {
    habitat(s) == Habitat::Water
}

/// Bears, wolves and sharks hunt the hero.
fn hunts(s: Species) -> bool {
    matches!(s, Species::Bear | Species::Wolf | Species::Shark)
}

/// Hares and kangaroos move in bounds instead of walking.
fn hops(s: Species) -> bool {
    matches!(s, Species::Hare | Species::Wild(Wild::Kangaroo))
}

/// Where an animal starts and how far from there it likes to roam (art pixels).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spawn {
    pub species: Species,
    pub x: f32,
    pub y: f32,
    pub range: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pose {
    /// One of four steps of a walk (for hares, the four parts of a hop).
    Walk(u8),
    Graze,
    Rest,
    /// A bear up on its hind legs, about to strike.
    Rear,
    /// Lying dead on its back, and slung limp over a shoulder.
    Dead,
    Held,
    /// What is left of a butchered animal.
    Bones,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Graze,
    Walk,
    Rest,
    Flee,
}

#[derive(Clone, Debug)]
pub struct Critter {
    pub species: Species,
    home: Vec2,
    range: f32,
    pub pos: Vec2,
    pub dir: f32,
    act: Act,
    timer: f32,
    target: Vec2,
    /// The animation clock: steps of the walk (or the parts of a hop).
    anim: f32,
    /// Seconds it has lived: the beat of wings, a bob, a glow.
    pub clock: f32,
    /// Counts decisions, so each one draws fresh random numbers.
    epoch: u32,
    seed: u32,
    /// Its health: at zero it lies dead.
    pub life: Vitals,
    /// Seconds it keeps running after a blow, whatever the hero does.
    panic: f32,
    /// Seconds since it fell.
    pub down_for: f32,
    /// Seconds it stands dazed after a blow.
    stun: f32,
    /// A bear that has been hit, or has hit the hero, chases them until they leave the room.
    pub enraged: bool,
    /// Seconds until a bear may strike again, and until the swipe it is winding up lands.
    cool: f32,
    wind: f32,
    /// Set for one frame when a bear's swipe reaches the hero; the game takes the heart.
    pub swipe: bool,
    /// The hero has butchered it: only bones are left.
    pub bones: bool,
    /// Sent by a fight (`app::encounter`), and counted by it.
    pub band: bool,
}

impl Foe for Critter {
    fn at(&self) -> Vec2 {
        self.pos
    }

    fn open(&self) -> bool {
        !self.dead() && !matches!(self.species, Species::Wild(_))
    }

    /// A blow from the hero at `from` (art pixels): the animal bolts away from them, or dies.
    fn strike(&mut self, room: &Room, from: Vec2, dmg: i32) {
        let d = (self.pos - from).normalize_or_zero();
        let d = if d == Vec2::ZERO { vec2(self.dir, 0.0) } else { d };
        let hunter = hunts(self.species);
        // the water holds a shark: it is not thrown back
        let push = if self.species == Species::Shark {
            0.0
        } else if self.life.hp <= dmg {
            150.0
        } else if hunter {
            60.0
        } else {
            190.0
        };
        self.life.take(dmg, d * push);
        if self.dead() {
            self.act = Act::Rest;
            self.down_for = 0.0;
            if d.x.abs() > 0.1 {
                self.dir = -d.x.signum();
            }
            return;
        }
        if hunter {
            // a bear, a wolf or a shark shrugs the blow off and turns on whoever struck it
            self.enraged = true;
            self.stun = 0.1;
            self.wind = 0.0;
            return;
        }
        // thrown back and dazed for a moment, then it bolts
        self.stun = 0.28;
        self.act = Act::Flee;
        self.panic = 2.2;
        self.timer = 2.2;
        let mut t = self.pos + d * 260.0;
        t = vec2(t.x.clamp(50.0, 910.0), t.y.clamp(64.0, 490.0));
        // a way that runs into something solid would stall at once: aim at the free ground that is farthest instead
        if room.blocked(t) {
            t = self.pos + d * 120.0;
        }
        self.target = t;
    }
}

/// How many blows an animal takes before it dies (the hero's blow is always worth one).
fn toughness(s: Species) -> i32 {
    match s {
        Species::Hare => 2,
        Species::Sheep | Species::Goat => 4,
        Species::Deer => 5,
        Species::Horse => 8,
        Species::Bison => 12,
        Species::Bear => 12,
        Species::Wolf => 5,
        Species::Shark => 4,
        Species::Wild(_) => 1,
    }
}

/// Walking speed (art pixels a second) and how close the hero may come before the animal moves off.
fn traits(s: Species) -> (f32, f32) {
    match s {
        Species::Sheep => (11.0, 52.0),
        Species::Deer => (17.0, 84.0),
        Species::Hare => (30.0, 66.0),
        Species::Bison => (9.0, 40.0),
        Species::Horse => (15.0, 70.0),
        Species::Goat => (14.0, 60.0),
        Species::Bear => (12.0, 0.0),
        Species::Wolf => (44.0, 0.0),
        Species::Shark => (30.0, 0.0),
        Species::Wild(w) => w.traits(),
    }
}

impl Critter {
    pub fn new(sp: &Spawn, seed: u32) -> Critter {
        let pos = vec2(sp.x, sp.y);
        Critter {
            species: sp.species,
            home: pos,
            range: sp.range,
            pos,
            dir: if rnd(1, 1, seed) < 0.5 { -1.0 } else { 1.0 },
            act: Act::Graze,
            timer: 1.0 + rnd(2, 2, seed) * 5.0,
            target: pos,
            anim: 0.0,
            clock: rnd(3, 3, seed) * 10.0,
            epoch: seed % 97,
            seed,
            life: Vitals::new(toughness(sp.species)),
            panic: 0.0,
            down_for: 0.0,
            stun: 0.0,
            enraged: false,
            cool: 0.0,
            wind: 0.0,
            swipe: false,
            bones: false,
            band: false,
        }
    }

    pub fn dead(&self) -> bool {
        self.life.dead()
    }

    /// A dead animal the hero can lift; a bear's body is too heavy, and a shark's floats out of reach.
    pub fn carryable(&self) -> bool {
        self.butcherable() && self.species != Species::Bear
    }

    /// A fresh carcass the knife can work on (a bear too, but not a shark).
    pub fn butcherable(&self) -> bool {
        self.dead() && !self.bones && self.species != Species::Shark
    }

    /// Fish that swim under the surface, drawn with the ground beneath everything that stands on it or over it.
    pub fn under_water(&self) -> bool {
        matches!(self.species, Species::Wild(Wild::Koi | Wild::Fish))
    }

    /// Gone from the world: a dead shark that has floated a while.
    pub fn gone(&self) -> bool {
        self.species == Species::Shark && self.down_for > 2.6
    }

    fn pick_target(&mut self, room: &Room) {
        for i in 0..8 {
            let a = rnd(i, self.seed as i32, self.epoch * 7 + 5) * std::f32::consts::TAU;
            let r = 10.0 + rnd(i, 9, self.epoch * 3 + self.seed) * self.range;
            let t = self.home + vec2(a.cos() * r, a.sin() * r * 0.6);
            if self.fits(room, t) && (44.0..916.0).contains(&t.x) && (60.0..496.0).contains(&t.y) {
                self.target = t;
                return;
            }
        }
        self.target = self.pos;
    }

    /// Whether the animal may stand at `p`: free ground, water (a wader at the shore keeps to its own patch, a shark to
    /// the deep), or anywhere under the sky.
    fn fits(&self, room: &Room, p: Vec2) -> bool {
        match habitat(self.species) {
            Habitat::Land => !room.blocked(p),
            Habitat::Water if self.species == Species::Shark => room.depth(p.x, p.y) > 3.0,
            Habitat::Water => room.in_water(p.x, p.y) || (!room.in_water(self.home.x, self.home.y) && !room.blocked(p)),
            Habitat::Air(_) => true,
        }
    }

    /// Advance by `dt` seconds; `hero` is the hero's feet in art pixels.
    pub fn update(&mut self, room: &Room, hero: Vec2, dt: f32) {
        self.clock += dt;
        if habitat(self.species) != Habitat::Land && !hunts(self.species) {
            self.roam(room, dt);
            return;
        }
        self.life.tick(room, &mut self.pos, dt);
        if self.dead() {
            self.down_for += dt;
            return;
        }
        if self.stun > 0.0 {
            self.stun -= dt;
            return;
        }
        if hunts(self.species) && self.hunt(room, hero, dt) {
            return;
        }
        if habitat(self.species) != Habitat::Land {
            self.roam(room, dt);
            return;
        }
        self.panic = (self.panic - dt).max(0.0);
        let (speed, shy) = traits(self.species);
        let away = self.pos - hero;
        let near = away.length() < shy && away.y.abs() < shy * 0.8;
        if near && self.act != Act::Flee && self.panic <= 0.0 {
            self.act = Act::Flee;
            self.timer = 1.4;
            let d = away.normalize_or_zero();
            let t = self.pos + d * 70.0;
            self.target = vec2(t.x.clamp(50.0, 910.0), t.y.clamp(64.0, 490.0));
        }
        self.timer -= dt;
        match self.act {
            Act::Graze | Act::Rest => {
                if self.timer <= 0.0 {
                    self.epoch += 1;
                    let r = rnd(self.epoch as i32, self.seed as i32, 77);
                    if r < 0.55 || hops(self.species) && r < 0.8 {
                        self.pick_target(room);
                        self.act = Act::Walk;
                        self.timer = 12.0;
                    } else if r < 0.8 && !hops(self.species) {
                        self.act = Act::Rest;
                        self.timer = 4.0 + r * 8.0;
                    } else {
                        self.act = Act::Graze;
                        self.timer = 3.0 + r * 6.0;
                    }
                }
            }
            Act::Walk | Act::Flee => {
                let fleeing = self.act == Act::Flee;
                let v = speed
                    * if self.panic > 0.0 {
                        3.4
                    } else if fleeing {
                        2.4
                    } else {
                        1.0
                    };
                let to = self.target - self.pos;
                let step = v * dt;
                // a hare moves in bounds: fast in the air, hardly at all as it crouches or lands
                let hop = if hops(self.species) { [0.1, 1.6, 1.6, 0.3][(self.anim as usize) % 4] } else { 1.0 };
                self.anim += dt * if hops(self.species) { 7.0 } else { 0.0 };
                if to.length() < 2.0 || (fleeing && self.panic <= 0.0 && self.timer <= 0.0 && away.length() > shy * 1.3)
                {
                    self.act = Act::Graze;
                    self.timer = 2.0 + rnd(self.epoch as i32, 4, self.seed) * 5.0;
                } else {
                    let d = to.normalize_or_zero() * step * hop;
                    let mut moved = Vec2::ZERO;
                    for cand in [d, vec2(d.x, 0.0), vec2(0.0, d.y)] {
                        // a slide along a wall that is almost no movement does not count as a way out
                        if cand.length() > step * hop * 0.3 && !room.blocked(self.pos + cand) {
                            moved = cand;
                            break;
                        }
                    }
                    if moved == Vec2::ZERO {
                        self.act = Act::Graze;
                        self.timer = 1.0 + rnd(5, 5, self.seed) * 2.0;
                    } else {
                        self.pos += moved;
                        if !hops(self.species) {
                            self.anim += moved.length() * 0.11;
                        }
                        if moved.x.abs() > 0.02 {
                            self.dir = moved.x.signum();
                        }
                    }
                }
            }
        }
    }

    /// A bear's behaviour. Far from the hero it wanders like any animal (false: carry on as usual); within earshot it
    /// ambles towards them, and too close it charges and rears up to strike. A bear that has struck or been struck
    /// chases at a run until the hero leaves the room. True when the bear took this frame for itself.
    fn hunt(&mut self, room: &Room, hero: Vec2, dt: f32) -> bool {
        const REACH: f32 = 26.0;
        self.cool -= dt;
        let to = hero - self.pos;
        let dist = to.length();
        // a shark only reaches a hero who stands in the water or at its edge
        let wet = room.depth(hero.x, hero.y) > -10.0;
        if self.species == Species::Shark && !wet && self.wind <= 0.0 {
            return false;
        }
        if self.wind > 0.0 {
            // rearing: the swipe lands at the end if the hero is still in reach
            self.wind -= dt;
            if self.wind <= 0.0 {
                self.cool = 1.1;
                if dist < REACH + 6.0 {
                    self.swipe = true;
                    self.enraged = true;
                }
            }
            return true;
        }
        let speed = if self.enraged {
            62.0
        } else if dist < 58.0 {
            50.0
        } else if dist < 190.0 {
            traits(self.species).0
        } else {
            return false;
        };
        if to.x.abs() > 0.5 {
            self.dir = to.x.signum();
        }
        if dist < REACH {
            if self.cool <= 0.0 {
                self.wind = 0.4;
            }
            return true;
        }
        let d = to.normalize_or_zero() * speed * dt;
        for cand in [d, vec2(d.x, 0.0), vec2(0.0, d.y)] {
            if cand != Vec2::ZERO && self.fits(room, self.pos + cand) {
                self.pos += cand;
                self.anim += cand.length() * 0.11;
                break;
            }
        }
        self.act = Act::Walk;
        self.target = self.pos;
        true
    }

    pub fn pose(&self) -> Pose {
        if self.dead() {
            return Pose::Dead;
        }
        if self.wind > 0.0 {
            // a wolf lunges instead of rearing
            return if self.species == Species::Wolf { Pose::Walk(1) } else { Pose::Rear };
        }
        if self.stun > 0.0 {
            return Pose::Walk(0);
        }
        match self.act {
            // deer stand with their heads up instead of bending to the grass
            Act::Graze if self.species == Species::Deer => Pose::Walk(0),
            Act::Graze => Pose::Graze,
            Act::Rest => Pose::Rest,
            Act::Walk | Act::Flee => Pose::Walk((self.anim as i32).rem_euclid(4) as u8),
        }
    }

    /// Make this animal the hero's mount: it stands where the hero stands, facing `dir` (-1 or 1), walking or standing.
    pub fn mount_pose(&mut self, pos: Vec2, dir: f32, walking: bool, dt: f32) {
        self.pos = pos;
        if dir != 0.0 {
            self.dir = dir.signum();
        }
        self.act = if walking { Act::Walk } else { Act::Graze };
        if walking {
            self.anim += dt * 9.0;
        }
        self.life.heal();
    }

    /// How far a hopping animal, a bird or a leaping dolphin is off the ground or the water right now, in art pixels.
    pub fn lift(&self) -> f32 {
        let bounding = matches!(self.act, Act::Walk | Act::Flee);
        match (self.species, habitat(self.species)) {
            (_, Habitat::Air(h)) => h,
            (Species::Wild(Wild::Dolphin), _) => wild::leap(self.clock, self.seed),
            (Species::Hare, _) if bounding => [0.0, 1.5, 3.0, 1.5][(self.anim as usize) % 4],
            (Species::Wild(Wild::Kangaroo), _) if bounding => [0.0, 5.0, 9.0, 5.0][(self.anim as usize) % 4],
            _ => 0.0,
        }
    }

    /// Water and air life: swim or fly from one point of its range to the next, now and then hanging still.
    fn roam(&mut self, room: &Room, dt: f32) {
        let (speed, _) = traits(self.species);
        self.timer -= dt;
        self.anim += dt;
        let to = self.target - self.pos;
        if to.length() < 3.0 || self.timer <= 0.0 {
            self.epoch += 1;
            self.pick_target(room);
            self.timer = 4.0 + rnd(self.epoch as i32, 6, self.seed) * 8.0;
            return;
        }
        let step = to.normalize_or_zero() * speed * dt;
        if self.fits(room, self.pos + step) {
            self.pos += step;
            if step.x.abs() > 0.01 {
                self.dir = step.x.signum();
            }
        } else {
            self.target = self.pos;
        }
    }

    /// The way it is heading (a unit vector), for the bodies that bend along their course.
    pub fn heading(&self) -> Vec2 {
        (self.target - self.pos).try_normalize().unwrap_or(vec2(self.dir, 0.0))
    }
}

/// The animals of a room, ready to wander.
pub fn spawn_room(room: &Room) -> Vec<Critter> {
    room.critters.iter().enumerate().map(|(i, s)| Critter::new(s, room.seed.wrapping_add(i as u32 * 31))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_animal_starts_on_free_ground_and_wanders_without_getting_stuck() {
        let rooms = crate::rooms::build();
        let mut total = 0;
        for (id, room) in rooms.iter().enumerate() {
            for (i, sp) in room.critters.iter().enumerate().filter(|(_, s)| habitat(s.species) == Habitat::Land) {
                total += 1;
                assert!(!room.blocked(vec2(sp.x, sp.y)), "room {id} animal {i} starts on a solid spot");
            }
            let mut crowd = spawn_room(room);
            let far = vec2(-500.0, -500.0);
            for _ in 0..3000 {
                for c in &mut crowd {
                    c.update(room, far, 0.05);
                }
            }
            for c in crowd.iter().filter(|c| habitat(c.species) == Habitat::Land) {
                assert!(!room.blocked(c.pos), "room {id}: an animal ended up inside something solid");
            }
            for c in &crowd {
                assert!((0.0..960.0).contains(&c.pos.x) && (0.0..540.0).contains(&c.pos.y));
            }
        }
        assert!(total >= 14);
    }
}
