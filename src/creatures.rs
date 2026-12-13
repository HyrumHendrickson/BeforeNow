//! Wandering animals: sheep, deer, hares and bison that graze, walk, rest and shy away from the hero.
//!
//! A room lists where its animals start (`Room::critters`). While the room is on screen each animal runs a small state
//! machine (graze, walk, rest, flee), stays on free ground and keeps within a range of its home. They are painted in
//! code like everything else: `animal` draws one pose facing right and the game flips it for the other way.

#![allow(clippy::too_many_arguments)]

use crate::canvas::{Cv, Rgb, rnd};
use crate::paint::{lump, ramp6};
use crate::world::Room;
use macroquad::prelude::*;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Species {
    Sheep,
    Deer,
    Hare,
    Bison,
    /// A fjord pony: dun, with a dark stripe down the back and an upright mane.
    Horse,
    /// A mountain goat with a beard and swept-back horns.
    Goat,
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
}

/// How many blows an animal takes before it dies.
fn toughness(s: Species) -> i32 {
    match s {
        Species::Hare => 1,
        Species::Sheep | Species::Goat | Species::Deer => 2,
        Species::Horse => 3,
        Species::Bison => 4,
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
        }
    }

    pub fn dead(&self) -> bool {
        self.hp <= 0
    }

    /// A blow from the hero at `from` (art pixels): the animal bolts away from them, or dies.
    pub fn strike(&mut self, room: &Room, from: Vec2) {
        self.hp -= 1;
        if self.dead() {
            self.act = Act::Rest;
            return;
        }
        let d = (self.pos - from).normalize_or_zero();
        let d = if d == Vec2::ZERO { vec2(self.dir, 0.0) } else { d };
        self.act = Act::Flee;
        self.panic = 3.5;
        self.timer = 3.5;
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
        if self.dead() {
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
                        if cand != Vec2::ZERO && !room.blocked(self.pos + cand) {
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

    pub fn pose(&self) -> Pose {
        match self.act {
            // deer stand with their heads up instead of bending to the grass
            Act::Graze if self.species == Species::Deer => Pose::Walk(0),
            Act::Graze => Pose::Graze,
            Act::Rest => Pose::Rest,
            Act::Walk | Act::Flee => Pose::Walk((self.anim as i32).rem_euclid(4) as u8),
        }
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

const W: i32 = 60;
const H: i32 = 48;
const FEET: i32 = 40;

fn leg(cv: &mut Cv, x: f32, hip: f32, step: i32, lift: bool, col: Rgb, hoof: Rgb) {
    let foot_y = FEET as f32 - if lift { 2.0 } else { 0.0 };
    cv.thick(x, hip, x + step as f32, foot_y, 1.8, 1.4, col);
    cv.set((x + step as f32) as i32, foot_y as i32, hoof);
}

/// The leg offsets of the four legs at one step of a walk.
fn swing(k: u8, i: usize) -> (i32, bool) {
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
        Pose::Rest => (-0.4, 0.0),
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

/// One pose of an animal facing right, on a canvas whose horizontal centre is the animal's middle.
pub fn animal(s: Species, pose: Pose) -> Cv {
    match s {
        Species::Sheep => sheep(pose),
        Species::Deer => deer(pose),
        Species::Hare => hare(pose),
        Species::Bison => bison(pose),
        Species::Horse => horse(pose),
        Species::Goat => goat(pose),
    }
}

/// The animals' textures.
pub struct Gfx {
    tex: HashMap<(Species, Pose), Texture2D>,
}

impl Gfx {
    pub fn bake() -> Gfx {
        let mut tex = HashMap::new();
        for s in [Species::Sheep, Species::Deer, Species::Hare, Species::Bison, Species::Horse, Species::Goat] {
            for pose in [Pose::Walk(0), Pose::Walk(1), Pose::Walk(2), Pose::Walk(3), Pose::Graze, Pose::Rest] {
                let cv = animal(s, pose).padded(1).graded();
                let t = Texture2D::from_rgba8(cv.w as u16, cv.h as u16, &cv.rgba_bytes());
                t.set_filter(FilterMode::Nearest);
                tex.insert((s, pose), t);
            }
        }
        Gfx { tex }
    }

    /// Draw one animal; its feet are at `c.pos` (art pixels).
    pub fn draw(&self, c: &Critter) {
        self.draw_at(c, c.pos, 0.0);
    }

    /// Draw one animal with its feet at `pos` and `lift` art pixels in the air (a carried body is lifted).
    pub fn draw_at(&self, c: &Critter, pos: Vec2, lift: f32) {
        let Some(t) = self.tex.get(&(c.species, c.pose())) else { return };
        let (w, h) = (t.width(), t.height());
        let sink = if c.dead() && lift == 0.0 { 12.0 } else { 0.0 };
        let (x, y) =
            ((pos.x.round() - w / 2.0) * 2.0, (pos.y.round() - (FEET + 1) as f32 - c.lift() - lift) * 2.0 + sink);
        let rx = match c.species {
            Species::Bison => 28.0,
            Species::Deer => 20.0,
            Species::Sheep => 17.0,
            Species::Hare => 10.0,
            Species::Horse => 24.0,
            Species::Goat => 15.0,
        };
        for (k, a) in [(1.0, 0.07), (0.8, 0.07), (0.6, 0.08)] {
            draw_ellipse(
                pos.x * 2.0 + rx * 0.2,
                pos.y * 2.0 - 2.0,
                rx * k,
                rx * 0.26 * k,
                0.0,
                Color::new(0.02, 0.05, 0.1, a),
            );
        }
        draw_texture_ex(
            t,
            x,
            y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(w * 2.0, h * 2.0)),
                flip_x: c.dir < 0.0,
                // a dead animal lies on its side, pivoting about the middle of its body
                rotation: if c.dead() { -c.dir * 1.45 } else { 0.0 },
                pivot: if c.dead() { Some(vec2(x + w, y + (FEET - 8) as f32 * 2.0)) } else { None },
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
        for s in [Species::Sheep, Species::Deer, Species::Hare, Species::Bison, Species::Horse, Species::Goat] {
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
        deer.strike(room, hero);
        assert!(!deer.dead());
        let start = deer.pos;
        for _ in 0..40 {
            deer.update(room, vec2(-900.0, -900.0), 0.05);
        }
        assert!((deer.pos - start).length() > 40.0, "the struck deer did not run");
        deer.strike(room, hero);
        assert!(deer.dead());
        let at = deer.pos;
        deer.update(room, hero, 1.0);
        assert_eq!(deer.pos, at);
    }

    /// `BN_CRITTERS=/tmp/c.ppm cargo test dump_critters` writes every pose of every animal on a green sheet.
    #[test]
    fn dump_critters() {
        let Ok(path) = std::env::var("BN_CRITTERS") else { return };
        let mut sheet = Cv::filled(W * 6, H * 6, [88, 140, 86]);
        for (r, s) in [Species::Sheep, Species::Deer, Species::Hare, Species::Bison, Species::Horse, Species::Goat]
            .iter()
            .enumerate()
        {
            for (c, pose) in
                [Pose::Walk(0), Pose::Walk(1), Pose::Walk(2), Pose::Walk(3), Pose::Graze, Pose::Rest].iter().enumerate()
            {
                sheet.blit(&animal(*s, *pose), c as i32 * W, r as i32 * H);
            }
        }
        let mut out = format!("P6\n{} {}\n255\n", sheet.w, sheet.h).into_bytes();
        for p in &sheet.px {
            out.extend_from_slice(&p[..3]);
        }
        std::fs::write(path, out).unwrap();
    }
}
