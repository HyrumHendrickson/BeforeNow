//! Wandering animals: sheep, deer, hares and bison that graze, walk, rest and shy away from the hero.
//!
//! A room lists where its animals start (`Room::critters`). While the room is on screen each animal runs a small state
//! machine (graze, walk, rest, flee), stays on free ground and keeps within a range of its home. They are painted in
//! code like everything else: `animal` draws one pose facing right and the game flips it for the other way.

#![allow(clippy::too_many_arguments)]

use crate::canvas::{Cv, Rgb, rnd};
use crate::druid;
use crate::gfx::rect;
use crate::paint::{lump, ramp6};
use crate::world::Room;
use macroquad::prelude::*;
use std::collections::HashMap;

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
    /// Counts decisions, so each one draws fresh random numbers.
    epoch: u32,
    seed: u32,
    /// Hits it can still take; at zero it lies dead.
    pub hp: i32,
    /// Seconds it keeps running after a blow, whatever the hero does.
    panic: f32,
    /// Most hits it ever had, and seconds since the last blow and since it fell.
    pub max_hp: i32,
    pub hurt: f32,
    pub down_for: f32,
    /// Seconds it stands dazed after a blow, and the push the blow gave it (art pixels a second).
    stun: f32,
    kb: Vec2,
    /// A bear that has been hit, or has hit the hero, chases them until they leave the room.
    pub enraged: bool,
    /// Seconds until a bear may strike again, and until the swipe it is winding up lands.
    cool: f32,
    wind: f32,
    /// Set for one frame when a bear's swipe reaches the hero; the game takes the heart.
    pub swipe: bool,
    /// The hero has butchered it: only bones are left.
    pub bones: bool,
    /// A wolf the hero has killed has been counted towards the hunt.
    pub counted: bool,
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
            epoch: seed % 97,
            seed,
            hp: toughness(sp.species),
            panic: 0.0,
            max_hp: toughness(sp.species),
            hurt: 9.0,
            down_for: 0.0,
            stun: 0.0,
            kb: Vec2::ZERO,
            enraged: false,
            cool: 0.0,
            wind: 0.0,
            swipe: false,
            bones: false,
            counted: false,
        }
    }

    pub fn dead(&self) -> bool {
        self.hp <= 0
    }

    /// A dead animal the hero can lift; a bear's body is too heavy.
    pub fn carryable(&self) -> bool {
        self.dead() && !self.bones && self.species != Species::Bear
    }

    /// A fresh carcass the knife can work on (a bear too).
    pub fn butcherable(&self) -> bool {
        self.dead() && !self.bones
    }

    /// A blow from the hero at `from` (art pixels): the animal bolts away from them, or dies.
    pub fn strike(&mut self, room: &Room, from: Vec2, dmg: i32) {
        self.hp -= dmg;
        self.hurt = 0.0;
        let d = (self.pos - from).normalize_or_zero();
        let d = if d == Vec2::ZERO { vec2(self.dir, 0.0) } else { d };
        if self.dead() {
            self.act = Act::Rest;
            self.down_for = 0.0;
            self.kb = d * 150.0;
            if d.x.abs() > 0.1 {
                self.dir = -d.x.signum();
            }
            return;
        }
        if matches!(self.species, Species::Bear | Species::Wolf) {
            // a bear shrugs the blow off and turns on whoever struck it
            self.enraged = true;
            self.kb = d * 60.0;
            self.stun = 0.1;
            self.wind = 0.0;
            return;
        }
        // thrown back and dazed for a moment, then it bolts
        self.kb = d * 190.0;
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

    fn pick_target(&mut self, room: &Room) {
        for i in 0..8 {
            let a = rnd(i, self.seed as i32, self.epoch * 7 + 5) * std::f32::consts::TAU;
            let r = 10.0 + rnd(i, 9, self.epoch * 3 + self.seed) * self.range;
            let t = self.home + vec2(a.cos() * r, a.sin() * r * 0.6);
            if !room.blocked(t) && (44.0..916.0).contains(&t.x) && (60.0..496.0).contains(&t.y) {
                self.target = t;
                return;
            }
        }
        self.target = self.pos;
    }

    /// Advance by `dt` seconds; `hero` is the hero's feet in art pixels.
    pub fn update(&mut self, room: &Room, hero: Vec2, dt: f32) {
        self.hurt += dt;
        // a blow shoves it along, never into something solid
        let step = self.kb * dt;
        if step != Vec2::ZERO && !room.blocked(self.pos + step) {
            self.pos += step;
        }
        self.kb *= (-9.0 * dt).exp();
        if self.dead() {
            self.down_for += dt;
            return;
        }
        if self.stun > 0.0 {
            self.stun -= dt;
            return;
        }
        if matches!(self.species, Species::Bear | Species::Wolf) && self.hunt(room, hero, dt) {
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
                    if r < 0.55 || self.species == Species::Hare && r < 0.8 {
                        self.pick_target(room);
                        self.act = Act::Walk;
                        self.timer = 12.0;
                    } else if r < 0.8 && self.species != Species::Hare {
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
                let hop =
                    if self.species == Species::Hare { [0.1, 1.6, 1.6, 0.3][(self.anim as usize) % 4] } else { 1.0 };
                self.anim += dt * if self.species == Species::Hare { 7.0 } else { 0.0 };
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
                        if self.species != Species::Hare {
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
            if cand != Vec2::ZERO && !room.blocked(self.pos + cand) {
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
        self.hp = self.max_hp;
        self.hurt = 9.0;
    }

    /// How far a hopping hare is off the ground right now, in art pixels.
    pub fn lift(&self) -> f32 {
        if self.species == Species::Hare && matches!(self.act, Act::Walk | Act::Flee) {
            [0.0, 1.5, 3.0, 1.5][(self.anim as usize) % 4]
        } else {
            0.0
        }
    }
}

/// The animals of a room, ready to wander.
pub fn spawn_room(room: &Room) -> Vec<Critter> {
    room.critters.iter().enumerate().map(|(i, s)| Critter::new(s, room.seed.wrapping_add(i as u32 * 31))).collect()
}

// ---------------------------------------------------------------------------------------------------------------
// painting
// ---------------------------------------------------------------------------------------------------------------

pub(crate) const W: i32 = 60;
pub(crate) const H: i32 = 48;
pub(crate) const FEET: i32 = 40;

fn leg(cv: &mut Cv, x: f32, hip: f32, step: i32, lift: bool, col: Rgb, hoof: Rgb) {
    let foot_y = FEET as f32 - if lift { 2.0 } else { 0.0 };
    cv.thick(x, hip, x + step as f32, foot_y, 1.8, 1.4, col);
    cv.set((x + step as f32) as i32, foot_y as i32, hoof);
}

/// The leg offsets of the four legs at one step of a walk.
pub(crate) fn swing(k: u8, i: usize) -> (i32, bool) {
    let ph = (k as usize + [0usize, 2, 2, 0][i]) % 4;
    ([-2, 0, 2, 0][ph], ph == 1)
}

fn sheep(pose: Pose) -> Cv {
    let mut cv = Cv::new(W, H);
    let wool = ramp6([238, 232, 214]);
    let dark = ramp6([62, 52, 48]);
    let (cx, resting) = (28.0f32, pose == Pose::Rest);
    let by = if resting { 33.0 } else { 29.0 };
    if !resting {
        for (i, lx) in [cx + 6.0, cx + 3.5, cx - 3.5, cx - 6.0].iter().enumerate() {
            let (st, up) = if let Pose::Walk(k) = pose { swing(k, i) } else { (0, false) };
            leg(&mut cv, *lx, by + 3.0, st, up, dark[2], dark[0]);
        }
    }
    lump(&mut cv, cx, by, 10.0, 7.4, &wool, 4, 0.16, 0.0, 0.22);
    lump(&mut cv, cx - 4.0, by - 3.0, 6.0, 4.6, &wool, 9, 0.18, 0.08, 0.2);
    let (hx, hy) = if pose == Pose::Graze { (cx + 11.0, by + 6.0) } else { (cx + 11.0, by - 3.0) };
    cv.thick(cx + 7.0, by - 1.0, hx - 1.0, hy, 2.6, 2.4, wool[3]);
    lump(&mut cv, hx, hy, 3.6, 3.2, &dark, 3, 0.04, 0.0, 0.0);
    cv.set(hx as i32 + 1, hy as i32 - 1, [236, 226, 200]);
    cv.rect(hx as i32 - 3, hy as i32 - 4, 3, 2, dark[1]);
    cv
}

fn deer(pose: Pose) -> Cv {
    let mut cv = Cv::new(W, H);
    let fur = ramp6([178, 122, 72]);
    let belly = ramp6([222, 192, 150]);
    let dark = ramp6([70, 48, 36]);
    let (cx, resting) = (26.0f32, pose == Pose::Rest);
    let by = if resting { 34.0 } else { 24.0 };
    if !resting {
        for (i, lx) in [cx + 7.0, cx + 5.0, cx - 6.0, cx - 8.0].iter().enumerate() {
            let (st, up) = if let Pose::Walk(k) = pose { swing(k, i) } else { (0, false) };
            leg(&mut cv, *lx, by + 3.0, st, up, fur[if i % 2 == 0 { 2 } else { 1 }], dark[0]);
        }
    }
    lump(&mut cv, cx, by, 11.0, 5.8, &fur, 5, 0.04, 0.0, 0.1);
    cv.ell(cx + 1.0, by + 3.4, 8.0, 1.8, belly[3]);
    // white rump patch and a stub of a tail
    lump(&mut cv, cx - 11.0, by - 1.0, 2.6, 3.2, &belly, 2, 0.05, 0.05, 0.0);
    let (hx, hy) = if pose == Pose::Graze { (cx + 15.0, by + 9.0) } else { (cx + 14.0, by - 7.0) };
    cv.thick(cx + 8.0, by - 1.0, hx - 1.0, hy + 1.0, 3.6, 2.6, fur[3]);
    lump(&mut cv, hx, hy, 3.4, 2.6, &fur, 6, 0.04, 0.0, 0.0);
    cv.rect(hx as i32 + 2, hy as i32, 2, 1, dark[1]);
    cv.set(hx as i32 + 1, hy as i32 - 1, [20, 16, 18]);
    cv.rect(hx as i32 - 2, hy as i32 - 4, 1, 2, fur[2]);
    if pose != Pose::Graze {
        // antlers
        for (dx, tip) in [(0.0f32, (-1.0f32, -9.0f32)), (2.0, (3.0, -8.0))] {
            cv.thick(hx + dx, hy - 2.0, hx + dx + tip.0, hy + tip.1, 1.0, 0.8, [226, 214, 176]);
            cv.thick(
                hx + dx + tip.0 * 0.5,
                hy + tip.1 * 0.5,
                hx + dx + tip.0 * 0.5 + 3.0,
                hy + tip.1 * 0.7,
                0.8,
                0.6,
                [226, 214, 176],
            );
        }
    }
    // pale spots along the back
    for i in 0..9 {
        let (x, y) = (cx - 8.0 + rnd(i, 1, 4) * 16.0, by - 4.0 + rnd(i, 2, 4) * 4.0);
        cv.set(x as i32, y as i32, belly[4]);
    }
    cv
}

fn hare(pose: Pose) -> Cv {
    let mut cv = Cv::new(W, H);
    let fur = ramp6([156, 120, 84]);
    let pale = ramp6([232, 220, 200]);
    let (cx, base) = (30.0f32, FEET as f32);
    // the four parts of a hop: crouch, rise, stretched in the air, land
    let (stretch, height) = match pose {
        Pose::Walk(0) => (0.0f32, 0.0f32),
        Pose::Walk(1) => (0.5, 1.0),
        Pose::Walk(2) => (1.0, 2.0),
        Pose::Walk(_) => (0.3, 0.0),
        Pose::Graze => (-0.2, 0.0),
        Pose::Rest | Pose::Rear | Pose::Dead | Pose::Held | Pose::Bones => (-0.4, 0.0),
    };
    let by = base - 5.0 - height;
    // hind leg and haunch
    lump(&mut cv, cx - 3.0 - stretch * 2.0, by + 1.0, 4.6, 4.2, &fur, 3, 0.05, -0.04, 0.1);
    cv.thick(cx - 3.0 - stretch * 2.0, by + 2.0, cx - 6.0 - stretch * 5.0, base - height * 0.5, 1.6, 1.2, fur[1]);
    lump(&mut cv, cx + 1.0 + stretch, by, 6.0 + stretch, 3.8, &fur, 5, 0.04, 0.0, 0.1);
    lump(&mut cv, cx - 8.0 - stretch * 2.0, by - 1.0, 2.2, 2.0, &pale, 3, 0.1, 0.1, 0.0);
    let (hx, hy) =
        if pose == Pose::Graze { (cx + 8.0, by + 3.0) } else { (cx + 7.0 + stretch * 2.0, by - 3.0 - stretch) };
    cv.thick(cx + 4.0, by, hx, hy, 3.0, 2.6, fur[3]);
    lump(&mut cv, hx + 1.0, hy, 3.0, 2.6, &fur, 6, 0.04, 0.0, 0.0);
    cv.set(hx as i32 + 2, hy as i32 - 1, [20, 16, 18]);
    cv.set(hx as i32 + 4, hy as i32, [220, 150, 150]);
    // long ears, laid back in the air
    let (ex, ey) = if stretch > 0.4 { (-6.0, -4.0) } else { (-2.0, -7.0) };
    cv.thick(hx - 1.0, hy - 1.0, hx - 1.0 + ex, hy - 1.0 + ey, 1.6, 1.0, fur[2]);
    cv.thick(hx + 0.5, hy - 1.0, hx + 0.5 + ex, hy - 1.0 + ey, 1.4, 0.8, fur[4]);
    // forepaws
    cv.thick(cx + 5.0, by + 2.0, cx + 5.0 + stretch * 3.0, base - height * 0.4, 1.2, 1.0, fur[1]);
    cv
}

fn bison(pose: Pose) -> Cv {
    let mut cv = Cv::new(W, H);
    let fur = ramp6([84, 58, 42]);
    let mane = ramp6([118, 84, 54]);
    let horn = ramp6([226, 214, 178]);
    let (cx, resting) = (28.0f32, pose == Pose::Rest);
    let by = if resting { 33.0 } else { 27.0 };
    if !resting {
        for (i, lx) in [cx + 11.0, cx + 8.0, cx - 10.0, cx - 13.0].iter().enumerate() {
            let (st, up) = if let Pose::Walk(k) = pose { swing(k, i) } else { (0, false) };
            let shag = if i < 2 { mane[2] } else { fur[1] };
            cv.thick(*lx, by + 4.0, *lx + st as f32, FEET as f32 - if up { 2.0 } else { 0.0 }, 3.4, 2.8, shag);
            cv.rect(*lx as i32 + st - 1, FEET - 1, 3, 1, [36, 28, 24]);
        }
    }
    // the haunch, the barrel of the body and the great hump over the shoulders
    lump(&mut cv, cx - 7.0, by + 1.0, 11.0, 8.0, &fur, 4, 0.04, -0.04, 0.12);
    lump(&mut cv, cx + 4.0, by - 1.0, 13.0, 10.0, &mane, 8, 0.1, 0.0, 0.2);
    lump(&mut cv, cx + 7.0, by - 8.0, 9.0, 7.0, &mane, 12, 0.12, 0.04, 0.2);
    let (hx, hy) = if pose == Pose::Graze { (cx + 17.0, by + 9.0) } else { (cx + 18.0, by + 2.0) };
    lump(&mut cv, hx, hy, 5.6, 5.4, &fur, 6, 0.06, -0.02, 0.1);
    lump(&mut cv, hx - 1.0, hy - 3.0, 5.0, 4.0, &mane, 9, 0.12, 0.0, 0.2);
    cv.set(hx as i32 + 2, hy as i32 - 1, [236, 226, 200]);
    cv.thick(hx - 2.0, hy - 5.0, hx - 4.0, hy - 9.0, 1.6, 1.0, horn[3]);
    cv.thick(hx + 2.0, hy - 5.0, hx + 3.0, hy - 9.0, 1.6, 1.0, horn[2]);
    cv.thick(cx - 17.0, by - 2.0, cx - 18.0, by + 7.0, 1.4, 1.0, fur[1]);
    cv.rect(cx as i32 - 19, by as i32 + 6, 3, 3, mane[1]);
    cv
}

fn horse(pose: Pose) -> Cv {
    let mut cv = Cv::new(W, H);
    let fur = ramp6([204, 170, 118]);
    let mane = ramp6([52, 44, 46]);
    let (cx, resting) = (28.0f32, pose == Pose::Rest);
    let by = if resting { 34.0 } else { 26.0 };
    if !resting {
        for (i, lx) in [cx + 9.0, cx + 6.5, cx - 8.0, cx - 10.5].iter().enumerate() {
            let (st, up) = if let Pose::Walk(k) = pose { swing(k, i) } else { (0, false) };
            leg(&mut cv, *lx, by + 3.0, st, up, if i % 2 == 0 { fur[2] } else { fur[1] }, mane[0]);
        }
    }
    // the tail, falling from the croup
    cv.thick(cx - 12.0, by - 2.0, cx - 15.0, by + 9.0, 3.0, 1.6, mane[2]);
    lump(&mut cv, cx - 1.0, by, 12.0, 6.6, &fur, 7, 0.05, 0.0, 0.1);
    cv.ell(cx, by + 3.6, 9.0, 1.8, fur[4]);
    // the dark dorsal stripe
    cv.thick(cx - 11.0, by - 5.0, cx + 8.0, by - 5.5, 1.2, 1.2, mane[2]);
    let (hx, hy) = if pose == Pose::Graze { (cx + 17.0, by + 9.0) } else { (cx + 16.0, by - 10.0) };
    cv.thick(cx + 8.0, by - 3.0, hx - 2.0, hy + 2.0, 5.0, 3.6, fur[3]);
    // the mane stands up along the crest
    cv.thick(cx + 8.0, by - 6.0, hx - 4.0, hy - 1.0, 2.4, 1.6, mane[2]);
    lump(&mut cv, hx + 1.0, hy, 4.4, 3.0, &fur, 8, 0.04, 0.0, 0.0);
    cv.rect(hx as i32 + 4, hy as i32, 2, 2, mane[1]);
    cv.set(hx as i32 + 1, hy as i32 - 1, [20, 16, 18]);
    cv.rect(hx as i32 - 2, hy as i32 - 4, 2, 2, mane[2]);
    cv
}

fn goat(pose: Pose) -> Cv {
    let mut cv = Cv::new(W, H);
    let fur = ramp6([226, 220, 204]);
    let dark = ramp6([70, 60, 56]);
    let horn = ramp6([196, 176, 130]);
    let (cx, resting) = (28.0f32, pose == Pose::Rest);
    let by = if resting { 34.0 } else { 30.0 };
    if !resting {
        for (i, lx) in [cx + 6.0, cx + 4.0, cx - 5.0, cx - 7.0].iter().enumerate() {
            let (st, up) = if let Pose::Walk(k) = pose { swing(k, i) } else { (0, false) };
            leg(&mut cv, *lx, by + 3.0, st, up, dark[3], dark[0]);
        }
    }
    lump(&mut cv, cx, by, 9.0, 5.4, &fur, 5, 0.1, 0.0, 0.2);
    cv.thick(cx - 9.0, by - 3.0, cx - 11.0, by - 6.0, 1.6, 1.0, fur[3]);
    let (hx, hy) = if pose == Pose::Graze { (cx + 11.0, by + 6.0) } else { (cx + 11.0, by - 5.0) };
    cv.thick(cx + 6.0, by - 1.0, hx - 1.0, hy + 1.0, 3.0, 2.4, fur[3]);
    lump(&mut cv, hx, hy, 3.4, 2.8, &fur, 6, 0.05, 0.0, 0.0);
    cv.rect(hx as i32 + 2, hy as i32 + 1, 2, 1, dark[1]);
    cv.set(hx as i32 + 1, hy as i32 - 1, [20, 16, 18]);
    // beard and horns swept back
    cv.thick(hx + 1.0, hy + 3.0, hx, hy + 6.0, 1.6, 0.8, fur[4]);
    cv.thick(hx - 1.0, hy - 3.0, hx - 6.0, hy - 6.0, 1.6, 0.8, horn[3]);
    cv.set(hx as i32 - 6, hy as i32 - 7, horn[5]);
    cv.rect(hx as i32 - 1, hy as i32 - 4, 2, 2, dark[2]);
    cv
}

/// A grey wolf: lean, with a ruff at the shoulders, a bushy dark-tipped tail, pricked ears and a yellow eye.
fn wolf(pose: Pose) -> Cv {
    let mut cv = Cv::new(W, H);
    let fur = ramp6([132, 130, 136]);
    let dark = ramp6([58, 56, 64]);
    let pale = ramp6([208, 202, 192]);
    let (cx, resting) = (28.0f32, pose == Pose::Rest);
    let by = if resting { 34.0 } else { 28.0 };
    if !resting {
        for (i, lx) in [cx + 7.0, cx + 4.5, cx - 5.5, cx - 8.0].iter().enumerate() {
            let (st, up) = if let Pose::Walk(k) = pose { swing(k, i) } else { (0, false) };
            leg(&mut cv, *lx, by + 3.0, st, up, fur[if i % 2 == 0 { 2 } else { 1 }], dark[0]);
        }
    }
    // the tail hangs back from the rump, dark at the tip
    lump(&mut cv, cx - 14.0, by + 3.0, 3.4, 5.4, &fur, 4, 0.1, 0.0, 0.1);
    lump(&mut cv, cx - 15.0, by + 7.0, 2.2, 3.0, &dark, 3, 0.05, 0.0, 0.0);
    lump(&mut cv, cx - 1.0, by, 11.0, 6.2, &fur, 5, 0.1, 0.0, 0.15);
    lump(&mut cv, cx + 5.0, by - 2.0, 6.0, 5.4, &fur, 8, 0.12, 0.0, 0.15);
    cv.ell(cx + 1.0, by + 3.0, 7.0, 1.5, pale[3]);
    // a dark saddle along the back
    cv.thick(cx - 8.0, by - 4.0, cx + 6.0, by - 5.0, 1.4, 1.2, dark[3]);
    let (hx, hy) = if pose == Pose::Graze { (cx + 14.0, by + 6.0) } else { (cx + 13.0, by - 4.0) };
    cv.thick(cx + 7.0, by - 1.0, hx - 1.0, hy + 1.0, 3.6, 2.8, fur[3]);
    lump(&mut cv, hx, hy, 3.6, 2.8, &fur, 6, 0.05, 0.0, 0.0);
    // the long pale muzzle with a black nose, the yellow eye, the pricked ears
    cv.thick(hx + 2.0, hy + 1.0, hx + 6.0, hy + 2.0, 2.2, 1.4, pale[3]);
    cv.set(hx as i32 + 7, hy as i32 + 2, [20, 16, 18]);
    cv.set(hx as i32 + 1, hy as i32 - 1, [240, 204, 70]);
    cv.thick(hx - 1.0, hy - 2.0, hx - 2.0, hy - 6.0, 1.8, 0.6, fur[2]);
    cv.thick(hx + 1.0, hy - 2.0, hx + 1.0, hy - 5.0, 1.6, 0.6, fur[4]);
    cv
}

/// One pose of an animal facing right, on a canvas whose horizontal centre is the animal's middle.
pub fn animal(s: Species, pose: Pose) -> Cv {
    match s {
        Species::Sheep => sheep(pose),
        Species::Deer => deer(pose),
        Species::Hare => hare(pose),
        Species::Bison => bison(pose),
        Species::Horse => horse(pose),
        Species::Goat => goat(pose),
        Species::Bear => crate::bears::bear(pose),
        Species::Wolf => wolf(pose),
    }
}

const ALL: [Species; 8] = [
    Species::Sheep,
    Species::Deer,
    Species::Hare,
    Species::Bison,
    Species::Horse,
    Species::Goat,
    Species::Bear,
    Species::Wolf,
];

/// The picture of an animal in a pose: the dead and held ones have pictures of their own.
fn picture(s: Species, pose: Pose) -> Cv {
    match pose {
        Pose::Dead => crate::bears::dead(s),
        Pose::Held => crate::bears::held(s),
        Pose::Bones => crate::bones::bones(s),
        _ => animal(s, pose),
    }
}

/// The animals' textures.
pub struct Gfx {
    tex: HashMap<(Species, Pose), Texture2D>,
}

impl Gfx {
    pub fn bake() -> Gfx {
        let mut tex = HashMap::new();
        for s in ALL {
            for pose in [
                Pose::Walk(0),
                Pose::Walk(1),
                Pose::Walk(2),
                Pose::Walk(3),
                Pose::Graze,
                Pose::Rest,
                Pose::Rear,
                Pose::Dead,
                Pose::Held,
                Pose::Bones,
            ] {
                if pose == Pose::Rear && s != Species::Bear {
                    continue;
                }
                let cv = picture(s, pose).padded(1).graded();
                let t = Texture2D::from_rgba8(cv.w as u16, cv.h as u16, &cv.rgba_bytes());
                t.set_filter(FilterMode::Nearest);
                tex.insert((s, pose), t);
            }
        }
        Gfx { tex }
    }

    /// Draw one animal; its feet are at `c.pos` (art pixels). A struck one flinches, flashes and shows sparks; a fallen one
    /// tumbles onto its side with a hop and a bounce.
    pub fn draw(&self, c: &Critter) {
        if !c.dead() {
            let k = (1.0 - c.hurt / 0.28).clamp(0.0, 1.0);
            let shake = if k > 0.0 { (c.hurt * 90.0).sin() * 3.0 * k } else { 0.0 };
            let tint = if c.hurt < 0.12 {
                Color::new(1.0, 0.3, 0.3, 1.0)
            } else if c.hurt < 0.35 {
                Color::new(1.0, 0.7, 0.68, 1.0)
            } else {
                WHITE
            };
            self.blit(c, c.pose(), c.pos, 0.0, 0.0, vec2(1.0 + 0.2 * k, 1.0 - 0.15 * k), tint, shake, true);
            let at = vec2(c.pos.x * 2.0, (c.pos.y - 10.0) * 2.0);
            druid::hit_sparks(at, c.hurt);
            if c.hurt < 2.5 {
                let (w, y) = (30.0, (c.pos.y - FEET as f32 - 3.0) * 2.0 + 12.0);
                let x = c.pos.x * 2.0 - w / 2.0;
                let f = c.hp as f32 / c.max_hp as f32;
                let a = (2.5 - c.hurt).min(0.5) * 2.0;
                rect(x - 1.0, y - 1.0, w + 2.0, 6.0, Color::new(0.0, 0.0, 0.0, 0.7 * a));
                rect(x, y, w * f, 4.0, Color::new(0.9 - 0.5 * f, 0.3 + 0.55 * f, 0.2, a));
            }
            return;
        }
        if c.bones {
            self.blit(c, Pose::Bones, c.pos, 0.0, 0.0, Vec2::ONE, Color::new(0.94, 0.92, 0.95, 1.0), 0.0, true);
            return;
        }
        // the fall: the animal flinches over for a moment, then hops onto its back with a small bounce
        let t = c.down_for;
        let tint = Color::new(0.94, 0.92, 0.95, 1.0);
        if t < 0.16 {
            self.blit(c, Pose::Walk(1), c.pos, 0.0, -c.dir * 2.6 * t, Vec2::ONE, tint, 0.0, true);
        } else {
            let k = ((t - 0.16) / 0.34).min(1.0);
            let hop = 9.0 * (std::f32::consts::PI * k).sin()
                + if t > 0.5 && t < 0.75 { 2.5 * ((t - 0.5) / 0.25 * std::f32::consts::PI).sin() } else { 0.0 };
            self.blit(c, Pose::Dead, c.pos, hop, 0.0, Vec2::ONE, tint, 0.0, true);
        }
        druid::hit_sparks(vec2(c.pos.x * 2.0, (c.pos.y - 10.0) * 2.0), c.hurt);
    }

    /// How far below the shoulders the middle of the body hangs in the held picture (art pixels).
    fn sling(_: Species) -> f32 {
        14.0
    }

    /// The hero lifting a carcass or setting it down: `k` runs from 0 (on the ground at `from`) to 1 (on the shoulders).
    pub fn draw_lifting(&self, c: &Critter, from: Vec2, hero: Vec2, toward: f32, k: f32, lift: f32) {
        let e = k * k * (3.0 - 2.0 * k);
        let mut c = c.clone();
        c.dir = if k > 0.5 { toward } else { c.dir };
        let at = from + (hero - from) * e;
        let height = (lift - Self::sling(c.species)) * e + 7.0 * (std::f32::consts::PI * k).sin();
        let pose = if k > 0.5 { Pose::Held } else { Pose::Dead };
        self.blit(&c, pose, at, height, 0.0, Vec2::ONE, Color::new(0.94, 0.92, 0.95, 1.0), 0.0, k < 0.5);
    }

    /// Draw a carcass slung across the shoulders of a hero whose feet are at `hero`; `lift` is the height of their
    /// shoulders (art pixels) and `step` swings it as they walk.
    pub fn draw_carried(&self, c: &Critter, hero: Vec2, toward: f32, lift: f32, step: f32) {
        let mut c = c.clone();
        c.dir = toward;
        let tint = Color::new(0.94, 0.92, 0.95, 1.0);
        let bob = step.cos().abs() * 0.8;
        self.blit(
            &c,
            Pose::Held,
            hero,
            lift - Self::sling(c.species) + bob,
            toward * 0.18 + step.sin() * 0.05,
            Vec2::ONE,
            tint,
            0.0,
            false,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn blit(
        &self,
        c: &Critter,
        pose: Pose,
        pos: Vec2,
        lift: f32,
        rot: f32,
        squash: Vec2,
        tint: Color,
        shake: f32,
        shadow: bool,
    ) {
        let Some(t) = self.tex.get(&(c.species, pose)) else { return };
        let (w, h) = (t.width(), t.height());
        let sink = if rot != 0.0 && shadow { 12.0 * (rot.abs() / 1.45).min(1.0) } else { 0.0 };
        let (x, y) = (
            (pos.x.round() - w / 2.0) * 2.0 + shake,
            (pos.y.round() - (FEET + 1) as f32 - c.lift() - lift) * 2.0 + sink,
        );
        let rx = match c.species {
            Species::Bison => 28.0,
            Species::Deer => 20.0,
            Species::Sheep => 17.0,
            Species::Hare => 10.0,
            Species::Horse => 24.0,
            Species::Goat => 15.0,
            Species::Bear => 26.0,
            Species::Wolf => 19.0,
        };
        if shadow {
            let lifted = (lift / 14.0).clamp(0.0, 1.0);
            for (k, a) in [(1.0, 0.07), (0.8, 0.07), (0.6, 0.08)] {
                draw_ellipse(
                    pos.x * 2.0 + rx * 0.2,
                    pos.y * 2.0 - 2.0,
                    rx * k * (1.0 - 0.3 * lifted),
                    rx * 0.26 * k,
                    0.0,
                    Color::new(0.02, 0.05, 0.1, a * (1.0 - 0.5 * lifted)),
                );
            }
        }
        // a squashed body stays planted on its feet
        let (dw, dh) = (w * 2.0 * squash.x, h * 2.0 * squash.y);
        let (dx, dy) = (x - (dw - w * 2.0) / 2.0, y - (dh - h * 2.0));
        draw_texture_ex(
            t,
            dx,
            dy,
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(dw, dh)),
                flip_x: c.dir < 0.0,
                // a fallen animal pivots about the middle of its body
                rotation: rot,
                pivot: if rot != 0.0 { Some(vec2(x + w, y + (FEET - 8) as f32 * 2.0)) } else { None },
                ..Default::default()
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pose_paints_something_and_walks_differ() {
        for s in ALL {
            let frames: Vec<Cv> = (0..4)
                .map(|k| animal(s, Pose::Walk(k)))
                .chain([animal(s, Pose::Graze), animal(s, Pose::Rest)])
                .collect();
            for f in &frames {
                let n = (0..W * H).filter(|i| f.opaque(i % W, i / W)).count();
                assert!(n > 60, "{s:?} is nearly empty");
            }
            assert_ne!(frames[0].px, frames[2].px, "{s:?} does not move its legs");
            assert_ne!(frames[0].px, frames[4].px, "{s:?} does not lower its head");
        }
    }

    #[test]
    fn every_animal_starts_on_free_ground_and_wanders_without_getting_stuck() {
        let rooms = crate::rooms::build();
        let mut total = 0;
        for (id, room) in rooms.iter().enumerate() {
            for (i, sp) in room.critters.iter().enumerate() {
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
            for c in &crowd {
                assert!(!room.blocked(c.pos), "room {id}: an animal ended up inside something solid");
                assert!((0.0..960.0).contains(&c.pos.x) && (0.0..540.0).contains(&c.pos.y));
            }
        }
        assert!(total >= 14);
    }

    #[test]
    fn no_animal_freezes_in_a_walking_pose() {
        let rooms = crate::rooms::build();
        let room = &rooms[0];
        let far = vec2(-500.0, -500.0);
        for sp in room.critters.iter() {
            let mut c = Critter::new(sp, 11);
            let mut stuck = 0.0f32;
            let (mut last, mut last_pose) = (c.pos, c.pose());
            let mut walked = 0.0;
            for _ in 0..4000 {
                c.update(room, far, 0.05);
                let walking = matches!(c.act, Act::Walk | Act::Flee);
                if walking && c.pos == last && c.pose() == last_pose {
                    stuck += 0.05;
                } else {
                    stuck = 0.0;
                }
                assert!(stuck < 1.0, "{:?} froze while walking", sp.species);
                walked += (c.pos - last).length();
                (last, last_pose) = (c.pos, c.pose());
            }
            assert!(walked > 60.0, "{:?} hardly moved ({walked})", sp.species);
        }
    }

    #[test]
    fn animals_run_from_the_hero() {
        let rooms = crate::rooms::build();
        let room = &rooms[3];
        let mut sheep = Critter::new(&room.critters[0], 5);
        let start = sheep.pos;
        let hero = start + vec2(-20.0, 0.0);
        for _ in 0..60 {
            sheep.update(room, hero, 0.05);
        }
        assert!((sheep.pos - hero).length() > 30.0, "the sheep stayed beside the hero");
    }

    #[test]
    fn a_struck_animal_bolts_and_a_dead_one_stays_put() {
        let rooms = crate::rooms::build();
        let room = &rooms[0];
        let mut deer = Critter::new(&room.critters[0], 5);
        let hero = deer.pos + vec2(-10.0, 0.0);
        deer.strike(room, hero, 1);
        assert!(!deer.dead());
        let start = deer.pos;
        for _ in 0..40 {
            deer.update(room, vec2(-900.0, -900.0), 0.05);
        }
        assert!((deer.pos - start).length() > 40.0, "the struck deer did not run");
        while !deer.dead() {
            deer.strike(room, hero, 1);
        }
        let at = deer.pos;
        deer.update(room, hero, 1.0);
        assert!((deer.pos - at).length() < 30.0, "a fallen deer slid far");
    }

    #[test]
    fn a_bear_comes_for_a_near_hero_and_chases_once_hit() {
        let rooms = crate::rooms::build();
        let room = &rooms[0];
        let sp = *room.critters.iter().find(|c| c.species == Species::Bear).expect("a bear in the first room");
        let mut bear = Critter::new(&sp, 3);
        let hero = bear.pos + vec2(-120.0, 0.0);
        let mut hit = false;
        for _ in 0..400 {
            bear.update(room, hero, 0.05);
            hit |= std::mem::take(&mut bear.swipe);
        }
        assert!(hit, "the bear never reached a hero standing near it");
        assert!(bear.enraged && !bear.carryable());
        // far away it ignores a hero, but a struck bear chases at once
        let mut calm = Critter::new(&sp, 3);
        let far = calm.pos + vec2(-400.0, 0.0);
        let start = calm.pos;
        calm.update(room, far, 0.05);
        assert!((calm.pos - start).length() < 2.0 && !calm.enraged);
        calm.strike(room, far, 1);
        for _ in 0..40 {
            calm.update(room, far, 0.05);
        }
        assert!((calm.pos - far).length() < (start - far).length() - 40.0, "the struck bear did not chase");
    }

    /// `BN_CRITTERS=/tmp/c.ppm cargo test dump_critters` writes every pose of every animal on a green sheet.
    #[test]
    fn dump_critters() {
        let Ok(path) = std::env::var("BN_CRITTERS") else { return };
        let mut sheet = Cv::filled(W * 9, H * ALL.len() as i32, [88, 140, 86]);
        for (r, s) in ALL.iter().enumerate() {
            for (c, pose) in [
                Pose::Walk(0),
                Pose::Walk(1),
                Pose::Walk(2),
                Pose::Walk(3),
                Pose::Graze,
                Pose::Rest,
                Pose::Rear,
                Pose::Dead,
                Pose::Held,
            ]
            .iter()
            .enumerate()
            {
                if *pose == Pose::Rear && *s != Species::Bear {
                    continue;
                }
                sheet.blit(&picture(*s, *pose), c as i32 * W, r as i32 * H);
            }
        }
        let mut out = format!("P6\n{} {}\n255\n", sheet.w, sheet.h).into_bytes();
        for p in &sheet.px {
            out.extend_from_slice(&p[..3]);
        }
        std::fs::write(path, out).unwrap();
    }
}
