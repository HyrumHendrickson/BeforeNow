//! Before Now - a small pixel-art adventure.
//!
//! Everything is drawn in a 960x540 virtual pixel space and scaled to the
//! window (see `gfx.rs`).

// Release builds on Windows are GUI programs: no console window opens behind the game.
#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

mod ambient;
mod anim;
mod app;
mod art;
mod bears;
mod bones;
mod broad_props;
mod butcher;
mod canvas;
mod carcass;
mod characters;
mod china_props;
mod combat;
mod controls;
mod creatures;
mod dance;
mod dragon;
mod druid;
mod fall;
mod flower;
mod folk;
mod gfx;
mod heroes;
mod himalaya;
mod himalaya_props;
mod hollows;
mod hollows_props;
mod interior;
mod japan_props;
mod kit;
mod look;
mod lotus;
mod lotus_props;
mod marble;
mod marble_props;
mod maya_props;
mod mesopotamia_props;
mod music;
mod nile_props;
mod olive;
mod olive_props;
mod options;
mod outback_props;
mod pacific_props;
mod paint;
mod props;
mod regions;
mod rig;
mod rimelands;
mod rimelands_props;
mod rooms;
mod save;
mod shadows;
mod sharks;
mod sticks;
mod voyage;
mod world;
mod worldmap;

use anim::{AnimInput, Animator, Stepper};
use characters::{ARTHUR, CHARS, Heroes, PLAYABLE};
use controls::{ACTIONS, Action, Controls, SLOTS_PER_ACTION};
use gfx::*;
use macroquad::prelude::*;
use options::Options;
use rig::Pose;
use rooms::ROOM_COUNT;
use save::{SLOTS, SaveData};
use std::cell::RefCell;
use voyage::{Stage, Voyage};
use world::{Room, WorldGfx};

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

const WALK_SPEED: f32 = 240.0; // render pixels / second
const CROUCH_SPEED: f32 = 104.0;
const LEAP_SPEED: f32 = 440.0; // forward speed while jumping
const JUMP_VELOCITY: f32 = 600.0;
const GRAVITY: f32 = 2400.0;
const ROLL_SECS: f32 = 0.55; // a sideways roll
const ROLL_SPEED: f32 = 400.0;
const JUMP_WINDUP: f32 = 0.14; // seconds spent squatting before take-off
const LAND_RECOVER: f32 = 0.12; // seconds spent absorbing the landing
const TURN_SPEED: f32 = 3.6;
/// Walking backwards is half speed and sideways three-quarter speed (as a fraction of the forward speed).
const BACK_FACTOR: f32 = 0.5;
const SIDE_FACTOR: f32 = 0.75;
const ACCEL: f32 = 1800.0; // render pixels / second^2 when starting to move
const DECEL: f32 = 2400.0; // and when stopping
const TURN_EASE: f32 = 12.0; // how quickly the turn rate follows the keys // radians per second while a turn key is held

const SHOW_FACING_MARKER: bool = true;
const GOLD: Color = Color::new(0.957, 0.831, 0.282, 1.0);

/// Unit vector for a facing angle (radians; 0 = east, pi/2 = south because screen y grows downward).
fn dir_vec(angle: f32) -> Vec2 {
    vec2(angle.cos(), angle.sin())
}

// ---------------------------------------------------------------------------
// Player
// ---------------------------------------------------------------------------

/// Hearts the hero has, and the seconds one heart takes to come back.
const HERO_HP: i32 = 5;
const REGEN_SECS: f32 = 10.0;

struct Player {
    character: usize,
    /// Arthur has nothing in his hands yet: no swinging, and the weapon is not drawn.
    unarmed: bool,
    /// Riding a horse: faster, sitting high, and no jumping, rolling, swinging or crouching.
    mounted: bool,
    pos: Vec2, // ground position of the feet
    z: f32,    // height above ground while jumping
    vz: f32,
    facing: f32, // radians, see `dir_vec`
    crouching: bool,
    airborne: bool,
    leap: Vec2,                // direction locked in at take-off
    vel: Vec2,                 // current velocity, eased towards the wanted one
    turn_rate: f32,            // current turn speed in radians per second
    move_local: Vec2,          // movement relative to the facing (forwards, left) as a fraction of full speed
    turn: f32,                 // +1 turning left, -1 turning right, 0 not turning
    swing: Option<f32>,        // seconds into a weapon swing
    hit_done: bool,            // this swing has already struck (or missed)
    carrying: bool,            // a dead animal is on the hero's shoulders: no swinging
    fluting: bool,             // playing the flute: standing still
    forced: Option<Pose>,      // a pose the story asks for (sitting, playing) instead of the animator's
    flute_vis: bool,           // the flute is in the hands
    notes: bool,               // music notes drift up
    blink: bool,               // hidden for this frame (the flicker after a hit)
    stick: bool,               // a branch is held in the right hand
    flower: bool,              // the heron flower is held in the right hand
    treasure: bool,            // a tomb treasure is held in both hands
    crowned: bool,             // Merlin has crowned him: drawn with the crown
    wading: bool,              // standing in shallow water: slower, legs in the sea
    windup: Option<f32>,       // seconds left squatting before a jump
    roll: Option<(f32, Vec2)>, // seconds into a sideways roll and its direction
    landing: f32,              // seconds left recovering from a landing
    dust: Vec<Dust>,
    animator: Animator,
    pose: Pose,
    stepper: Stepper,
    shown: Pose,
    trail: RefCell<Vec<TrailPoint>>,
}

/// A sideways roll at progress `k` (0..1): the hero tucks, turns once over and comes up crouched. `side` is +1 for a roll
/// to the left.
fn roll_pose(k: f32, side: f32) -> Pose {
    let e = k * k * (3.0 - 2.0 * k);
    let tuck = (std::f32::consts::PI * k).sin().powf(0.6);
    let mut p = anim::idle(characters::ARTHUR);
    p.bare = false;
    for l in &mut p.leg {
        l.fwd = 1.5 * tuck + 0.9 * (1.0 - k) * (k < 0.15) as i32 as f32;
        l.knee = 2.3 * tuck;
    }
    p.torso.x = 0.8 * tuck;
    p.head.x = 0.5 * tuck;
    p.arm[0].fwd = 1.2 * tuck + 0.1;
    p.arm[0].elbow = 1.4 * tuck;
    p.arm[1].fwd = 1.2 * tuck + 0.1;
    p.arm[1].elbow = 1.4 * tuck;
    p.pelvis.z = side * std::f32::consts::TAU * e;
    let mut p = anim::ground(p);
    p.hip.y += 5.0 * tuck;
    p
}

/// What the movement keys ask for, as (forwards, left) fractions of full speed: backwards is slower than forwards and
/// sideways is in between, and no mix of keys is faster than walking straight ahead.
fn move_vector(forward: i32, left: i32) -> Vec2 {
    let f = if forward > 0 { 1.0 } else { forward as f32 * BACK_FACTOR };
    let v = vec2(f, left as f32 * SIDE_FACTOR);
    v.clamp_length_max(1.0)
}

/// A puff of dust kicked up by jumping and landing.
struct Dust {
    pos: Vec2,
    vel: Vec2,
    age: f32,
}

/// One sample of the weapon's path, for the swoosh behind a fast swing.
struct TrailPoint {
    tip: Vec2,
    mid: Vec2,
    born: f64,
}

impl Player {
    /// A fresh hero at `pos` facing `facing` for a new room or scene, who keeps whatever is in their hands.
    fn moved_to(&self, pos: Vec2, facing: f32) -> Self {
        let mut p = Player::new(self.character);
        (p.pos, p.facing) = (pos, facing);
        (p.stick, p.flower, p.treasure, p.carrying) = (self.stick, self.flower, self.treasure, self.carrying);
        p
    }

    fn new(character: usize) -> Self {
        Player {
            character,
            unarmed: false,
            mounted: false,
            pos: vec2(RW / 2.0, RH / 2.0 + 80.0),
            z: 0.0,
            vz: 0.0,
            facing: std::f32::consts::FRAC_PI_2,
            crouching: false,
            airborne: false,
            leap: Vec2::ZERO,
            vel: Vec2::ZERO,
            turn_rate: 0.0,
            move_local: Vec2::ZERO,
            turn: 0.0,
            swing: None,
            hit_done: false,
            carrying: false,
            fluting: false,
            forced: None,
            flute_vis: false,
            notes: false,
            blink: false,
            stick: false,
            flower: false,
            treasure: false,
            crowned: false,
            wading: false,
            windup: None,
            roll: None,
            landing: 0.0,
            dust: Vec::new(),
            animator: Animator::new(character),
            pose: anim::idle(character),
            stepper: Stepper::new(anim::idle(character)),
            shown: anim::idle(character),
            trail: RefCell::new(Vec::new()),
        }
    }

    fn from_save(s: &SaveData) -> Self {
        // older saves may name one of the other figures: the only hero now is Arthur
        let mut p = Player::new(characters::ARTHUR);
        p.pos = vec2(s.x, s.y);
        p.facing = s.facing;
        p
    }

    fn to_save(&self, play_secs: f32, room: usize) -> SaveData {
        SaveData {
            character: if self.character == characters::ARTHUR_CLUB { ARTHUR } else { self.character },
            x: self.pos.x,
            y: self.pos.y,
            facing: self.facing,
            play_secs,
            room,
            flute: false,
            deer: 0,
            met: 0,
            knife: false,
            meat: 0,
            pelts: 0,
            map: false,
            fire: false,
            sail: false,
            arms: 0,
            extra: Default::default(),
            seen: 0,
            paths: Vec::new(),
        }
    }

    /// Kick up `n` puffs of dust around the feet.
    fn puff(&mut self, n: usize, speed: f32) {
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let jitter = 0.6 + 0.4 * ((i * 7 % 5) as f32 / 4.0);
            self.dust.push(Dust {
                pos: self.pos + vec2(a.cos() * 8.0, a.sin() * 3.0),
                vel: vec2(a.cos(), a.sin() * 0.35) * speed * jitter,
                age: 0.0,
            });
        }
    }

    /// Move into the room's rules: slide along whatever blocks the way and stop pushing into it.
    fn collide(&mut self, old: Vec2, room: &Room) {
        let wanted = self.pos;
        self.pos = room.resolve(old, wanted, self.z);
        if (self.pos.x - wanted.x).abs() > 0.01 {
            self.vel.x = 0.0;
        }
        if (self.pos.y - wanted.y).abs() > 0.01 {
            self.vel.y = 0.0;
        }
    }

    fn update(&mut self, dt: f32, ctl: &Controls, room: &Room) {
        self.step(dt, ctl, room);
        self.animate(dt);
    }

    /// Walk (ignoring obstacles) towards `to` for one frame, and report whether the hero has arrived.
    /// Used aboard ship and on the pier, where the way is already known to be clear.
    fn autowalk(&mut self, dt: f32, to: Vec2) -> bool {
        self.stand_still();
        let d = to - self.pos;
        let step = voyage::BOARD_SPEED * dt;
        let walking = d.length() > step;
        if walking {
            self.pos += d / d.length() * step;
            self.facing = d.y.atan2(d.x);
        } else {
            self.pos = to;
        }
        self.move_local = if walking { vec2(0.7, 0.0) } else { Vec2::ZERO };
        self.animate(dt);
        !walking
    }

    /// Drop whatever the hero was doing so a scripted movement starts from rest.
    fn stand_still(&mut self) {
        self.z = 0.0;
        self.vz = 0.0;
        self.vel = Vec2::ZERO;
        self.airborne = false;
        self.crouching = false;
        self.swing = None;
        self.windup = None;
        self.roll = None;
        self.landing = 0.0;
        self.turn = 0.0;
        self.turn_rate = 0.0;
        self.move_local = Vec2::ZERO;
    }

    fn animate(&mut self, dt: f32) {
        let w = CHARS[self.character].weapon;
        let input = AnimInput {
            moving: self.move_local,
            crouch: self.crouching,
            airborne: self.airborne,
            vz: (self.vz / JUMP_VELOCITY).clamp(-1.0, 1.0),
            windup: self.windup.map(|t| 1.0 - t / JUMP_WINDUP),
            landing: self.landing / LAND_RECOVER,
            swing: self.swing.map(|t| t / w.duration()),
            turn: self.turn,
        };
        self.pose = self.animator.update(self.character, dt, &input);
        // a new action starts on the very next drawn frame
        let start = self.swing.is_some_and(|t| t < dt * 1.5) || self.windup.is_some_and(|t| t > JUMP_WINDUP - dt * 1.5);
        self.shown = self.stepper.hold(dt, &self.pose, start);
    }

    /// Movement, turning, jumping and attacking.
    fn step(&mut self, dt: f32, ctl: &Controls, room: &Room) {
        let old = self.pos;
        // Turn smoothly while a turn key is held (left is counter-clockwise on screen). The hero stands
        // their ground while swinging.
        let swinging = self.swing.is_some() && !self.airborne;
        if !swinging {
            let turn = ctl.down(Action::TurnRight) as i32 - ctl.down(Action::TurnLeft) as i32;
            let want = turn as f32 * TURN_SPEED;
            self.turn_rate += (want - self.turn_rate) * (1.0 - (-TURN_EASE * dt).exp());
        } else {
            self.turn_rate *= (-TURN_EASE * 2.0 * dt).exp();
        }
        if self.turn_rate.abs() > 0.001 {
            let a = self.facing + self.turn_rate * dt;
            self.facing = a.sin().atan2(a.cos());
        }
        self.turn = -self.turn_rate / TURN_SPEED;

        // Dust puffs drift outwards and fade.
        for d in &mut self.dust {
            d.age += dt;
            d.pos += d.vel * dt;
            d.vel *= 1.0 - 4.0 * dt;
        }
        self.dust.retain(|d| d.age < 0.4);
        self.landing = (self.landing - dt).max(0.0);

        // Weapon swing in progress.
        let weapon = CHARS[self.character].weapon;
        if let Some(t) = self.swing {
            let t = t + dt;
            self.swing = if t >= weapon.duration() { None } else { Some(t) };
            if self.airborne {
                self.swing = None;
            }
        }

        // A roll: a tucked somersault sideways along the ground, quick at the start and slowing to a crouch.
        if let Some((t, dir)) = self.roll {
            let t = t + dt;
            let k = (t / ROLL_SECS).min(1.0);
            self.vel = dir * ROLL_SPEED * (1.0 - k * 0.7);
            self.pos += self.vel * dt;
            self.move_local = Vec2::ZERO;
            self.swing = None;
            self.forced = Some(roll_pose(k, dir.dot(vec2(dir_vec(self.facing).y, -dir_vec(self.facing).x)).signum()));
            if t > dt * 1.5 && t - dt < dt * 1.5 {
                self.puff(6, 90.0);
            }
            if t >= ROLL_SECS {
                self.roll = None;
                self.vel *= 0.3;
                self.puff(5, 80.0);
            } else {
                self.roll = Some((t, dir));
            }
            self.collide(old, room);
            return;
        }

        if self.airborne {
            // Committed to the leap: move along the take-off direction.
            self.pos += self.leap * LEAP_SPEED * dt;
            self.z += self.vz * dt;
            self.vz -= GRAVITY * dt;
            if self.z <= 0.0 {
                self.z = 0.0;
                self.vz = 0.0;
                self.airborne = false;
                self.landing = LAND_RECOVER;
                self.puff(10, 150.0);
            }
            self.move_local = Vec2::ZERO;
            if !self.airborne {
                // keep some of the leap's momentum and slide to a stop
                self.vel = self.leap * LEAP_SPEED * 0.35;
            }
        } else {
            self.crouching = ctl.down(Action::Crouch);

            // Squat, then spring: the jump leaves the ground after a short wind-up.
            if let Some(t) = self.windup {
                let t = t - dt;
                if t <= 0.0 {
                    self.windup = None;
                    self.airborne = true;
                    self.vz = JUMP_VELOCITY;
                    self.puff(8, 110.0);
                } else {
                    self.windup = Some(t);
                }
                self.vel *= (-12.0 * dt).exp();
                self.pos += self.vel * dt;
                self.move_local = Vec2::ZERO;
                self.collide(old, room);
                return;
            }

            if ctl.pressed(Action::Attack)
                && !self.unarmed
                && !self.mounted
                && !self.crouching
                && !self.carrying
                && !self.fluting
                && self.swing.is_none()
            {
                self.swing = Some(0.0);
                self.hit_done = false;
            }

            if ctl.pressed(Action::Jump)
                && !self.mounted
                && !self.crouching
                && !self.fluting
                && self.swing.is_none()
                && self.landing <= 0.0
            {
                // W: leap forwards. A or D: roll to that side. Neither: jump straight up.
                let fwd = dir_vec(self.facing);
                let left = vec2(fwd.y, -fwd.x);
                let side = ctl.down(Action::StrafeLeft) as i32 - ctl.down(Action::StrafeRight) as i32;
                if side != 0 {
                    self.roll = Some((0.0, left * side as f32));
                    self.vel = Vec2::ZERO;
                } else {
                    self.windup = Some(JUMP_WINDUP);
                    self.leap = if ctl.down(Action::Forward) { fwd } else { Vec2::ZERO };
                }
            }

            // WASD is relative to the way the hero is facing.
            let fwd = dir_vec(self.facing);
            let left = vec2(fwd.y, -fwd.x);
            let f = ctl.down(Action::Forward) as i32 - ctl.down(Action::Backward) as i32;
            let l = ctl.down(Action::StrafeLeft) as i32 - ctl.down(Action::StrafeRight) as i32;
            let mut mv = move_vector(f, l);
            if self.swing.is_some() || self.fluting || self.landing > LAND_RECOVER * 0.5 {
                mv = Vec2::ZERO; // no walking mid-swing or while absorbing a hard landing
            }
            let wade = if self.wading { app::sea::WADE_SLOW } else { 1.0 };
            let top = wade
                * if self.mounted {
                    WALK_SPEED * app::trials::RIDE_SPEED
                } else if self.crouching {
                    CROUCH_SPEED
                } else {
                    WALK_SPEED
                };
            let want = (fwd * mv.x + left * mv.y) * top;
            // ease the velocity towards what the keys ask for instead of jumping to it
            let rate = if want == Vec2::ZERO { DECEL } else { ACCEL };
            let delta = want - self.vel;
            self.vel += delta.clamp_length_max(rate * dt);
            if self.vel.length() < 4.0 && want == Vec2::ZERO {
                self.vel = Vec2::ZERO;
            }
            self.pos += self.vel * dt;
            let k = self.vel / top;
            self.move_local = vec2(k.dot(fwd), k.dot(left));
        }
        self.collide(old, room);
    }

    /// The figure to draw: Arthur wears the crown only once crowned.
    fn look(&self) -> usize {
        match (self.crowned, self.character) {
            (true, characters::ARTHUR) => characters::ARTHUR_CROWNED,
            (true, characters::ARTHUR_CLUB) => characters::ARTHUR_CLUB_CROWNED,
            (_, c) => c,
        }
    }

    fn draw(&self, heroes: &Heroes) {
        if SHOW_FACING_MARKER {
            let m = (self.pos + dir_vec(self.facing) * 88.0).round();
            rect(m.x - 4.0, m.y - 1.0, 9.0, 2.0, GOLD);
            rect(m.x - 1.0, m.y - 4.0, 2.0, 9.0, GOLD);
        }
        if !self.mounted {
            draw_shadow(self.pos.x, self.pos.y, self.z);
        }
        for d in &self.dust {
            let k = 1.0 - d.age / 0.4;
            let size = (4.0 + 8.0 * (1.0 - k)).round();
            let p = d.pos.round();
            rect(p.x - size / 2.0, p.y - size / 2.0, size, size, Color::from_rgba(224, 214, 186, (150.0 * k) as u8));
        }
        let mut held = self.shown;
        let holding = (self.stick || self.flower || self.treasure) && self.forced.is_none();
        if holding {
            held.bare = true;
            held.arm[1].fwd = 0.95;
            held.arm[1].out = 0.25;
            held.arm[1].elbow = 1.2;
        }
        let mut shown = *self.forced.as_ref().unwrap_or(&self.shown);
        shown.bare |= self.unarmed;
        let pose = if holding { &held } else { &shown };
        if self.blink {
            return;
        }
        let a = heroes.draw_world(
            self.look(),
            pose,
            self.facing,
            self.pos,
            self.z + if self.mounted { app::trials::RIDE_LIFT } else { 0.0 },
        );
        if holding {
            let (_, r) = heroes.hands(pose, self.facing);
            let hand = self.pos + r + vec2(0.0, -self.z);
            if self.treasure {
                flower::draw_treasure(hand + vec2(0.0, -6.0));
            } else if self.flower {
                flower::draw_held(hand, dir_vec(self.facing).x, get_time() as f32);
            } else {
                sticks::draw_held(hand, dir_vec(self.facing).x);
            }
        }
        if self.flute_vis {
            let (l, r) = heroes.hands(pose, self.facing);
            druid::draw_flute(self.pos + l, self.pos + r);
        }
        if self.notes {
            druid::draw_notes(self.pos + vec2(0.0, -78.0), get_time() as f32);
        }
        self.draw_trail(self.pos + vec2(0.0, -self.z) + a.tip, self.pos + vec2(0.0, -self.z) + a.mid);
    }

    /// A fading swoosh along the weapon's path; only fast movement shows it.
    fn draw_trail(&self, tip: Vec2, mid: Vec2) {
        let now = get_time();
        let mut trail = self.trail.borrow_mut();
        if self.swing.is_some() {
            trail.push(TrailPoint { tip, mid, born: now });
        }
        trail.retain(|p| now - p.born < 0.16);
        for pair in trail.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            let speed = (b.tip - a.tip).length();
            let fade = (1.0 - (now - b.born) as f32 / 0.16).clamp(0.0, 1.0);
            let alpha = (speed / 18.0).clamp(0.0, 1.0) * fade * 105.0;
            if alpha < 4.0 || speed > 110.0 {
                continue;
            }
            let c = Color::from_rgba(226, 236, 255, alpha as u8);
            draw_triangle(a.mid.round(), a.tip.round(), b.tip.round(), c);
            draw_triangle(a.mid.round(), b.tip.round(), b.mid.round(), c);
        }
    }
}

fn draw_shadow(fx: f32, fy: f32, z: f32) {
    let k = (1.0 - z / 160.0).clamp(0.4, 1.0);
    let half = 30.0 * k;
    let c = Color::from_rgba(0, 0, 0, 85);
    let (fx, fy) = (fx.round(), fy.round());
    for dy in -6..=6 {
        let t = dy as f32 / 7.2;
        let hw = (half * (1.0 - t * t).sqrt()).round();
        rect(fx - hw, fy + dy as f32, hw * 2.0, 1.0, c);
    }
}

// ---------------------------------------------------------------------------
// App state
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Scene {
    Title,
    Slots,
    CharSelect,
    ConfirmDelete,
    Settings,
    Playing,
    Paused,
    /// The hero has fallen: the respawn screen.
    Fallen,
    Map,
}

struct Assets {
    heroes: Heroes,
    world: WorldGfx,
    rooms: std::sync::Arc<Vec<Room>>,
}

struct App {
    scene: Scene,
    sel: usize,
    slot: usize,
    slots: [Option<SaveData>; SLOTS],
    char_sel: usize,
    /// The world map is on in the world being played, and the choice for a world being created.
    /// The world has the full map: every room shown and travel by the map (otherwise the map fills as the hero explores).
    map_on: bool,
    seen: u128,
    paths: Vec<(u8, u8)>,
    new_map: bool,
    preview: (usize, Animator, Stepper),
    player: Player,
    play_secs: f32,
    toast: Option<(String, f32)>,
    t: f32,
    /// The level of the world map that is showing.
    map_view: worldmap::View,
    controls: Controls,
    options: Options,
    /// Puffs of dust kicked up by the hero's feet: (position in render pixels, age in seconds).
    dust: Vec<(Vec2, f32)>,
    last_pos: Vec2,
    dust_clock: f32,
    settings: SettingsUi,
    settings_from: Scene,
    critters: Vec<creatures::Critter>,
    critters_room: Option<usize>,
    /// The folk of the room the hero is in.
    folk: Vec<folk::Folk>,
    /// The dead animal the hero is carrying; it goes with them from room to room.
    carried: Option<creatures::Critter>,
    /// A carcass being lifted onto the shoulders or set down.
    lift_anim: Option<LiftAnim>,
    /// Seconds the hero has lain fallen, and seconds left of getting up after a respawn.
    fall_t: f32,
    rise: f32,
    /// Where the hero sits down for the flute lesson (render pixels).
    sit_spot: Option<Vec2>,
    /// The old druid (made when the hero first comes into his room), the room he is in and the hero's dealings with him.
    druid: Option<druid::Druid>,
    druid_room: usize,
    flute: bool,
    deer: u8,
    /// Names the hero has heard (a bit for each figure), Leif's knife, and what the hero carries.
    met: u32,
    knife: bool,
    meat: u16,
    pelts: u16,
    /// Who is speaking (None: a stranger whose name is not known yet) and the lines still to come.
    talk_who: Option<usize>,
    talk_q: Vec<(usize, String)>,
    /// Seconds the grab key has been held, and the carcass being butchered (index, seconds of work).
    grab_hold: f32,
    /// A question the hero must answer (folk index, 0 yes / 1 no), seconds into the handing over of the knife, and whether
    /// the use key was spent this frame ending a talk.
    /// The hero holds a branch, is pulling one off a tree, and the branches and fires on the ground of this room.
    /// Arrows in flight in this room: (place, way it flies, seconds in the air).
    arrows: Vec<(Vec2, Vec2, f32)>,
    stick: bool,
    /// Kneeling to plant the heron flower (seconds) and the hero's hp last frame (a blow kills the flower).
    planting: Option<f32>,
    last_hp: i32,
    /// The priest's tomb task: the room the robbers were last set in, whether they are still to be beaten, where each of
    /// the three treasures lies, and which one is carried.
    tomb_in: Option<usize>,
    tomb_hostile: bool,
    loot: [Option<(usize, Vec2)>; 3],
    held_loot: Option<usize>,
    pull: Option<f32>,
    ground_sticks: Vec<Vec2>,
    fires: Vec<Vec2>,
    /// Working a fire drill over a stick on the ground (index, seconds).
    lighting: Option<(usize, f32)>,
    /// The medicine man has taught the hero fire; the raid on the graveyard that earns it; and whether it was survived.
    fire_known: bool,
    /// The elder has taught the hero to sail: boats are no use before that.
    sail_known: bool,
    /// 0 bare hands, 1 the oak club, 2 the sword (see `SaveData::arms`).
    arms: u8,
    /// The later quests: riding, the horse, philosophy, the footrace and the Maya revolt.
    ex: save::Extra,
    /// The hero's horse, drawn as an animal; the race (seconds since the start, negative while counting down); the
    /// revolt in the Plaza of Steps; the thanks due once it is won; and the progress last written to the slot.
    horse_crit: Option<creatures::Critter>,
    /// Seconds exercised, seconds sat still, and seconds into the current stillness (f32 copies of the saved whole seconds).
    train_f: f32,
    /// Wolves are to be put in the room (Leif's hunt has just begun).
    wolves_due: bool,
    still_f: f32,
    med_t: f32,
    crowning: Option<app::trials::Crowning>,
    revolt: Option<app::trials::Revolt>,
    thanks_due: bool,
    saved_mark: Option<u64>,
    raid: Option<app::camp::Raid>,
    raid_won: bool,
    /// Seconds into the opening of a new world (black screen, two lines, then the fade to Arthur lying on the ground).
    intro: Option<f32>,
    ask: Option<(usize, usize)>,
    give: Option<f32>,
    talk_cancel: bool,
    butcher: Option<(usize, f32)>,
    talk: Option<(String, f32)>,
    talk_hint: Option<String>,
    want_flute: bool,
    hp: i32,
    regen: f32,
    invuln: f32,
    critter_gfx: creatures::Gfx,
    dragon_gfx: app::dragon::Gfx,
    shark_gfx: sharks::Gfx,
    sharks: Vec<sharks::Shark>,
    sharks_due: bool,
    /// The dragon trial: seconds the fire clock has run in the lair, and whether the dragon has been touched.
    dragon_clock: f32,
    dragon_touched: bool,
    /// The keep: the room the guards were last set in, and whether they are still to be beaten.
    keep_in: Option<usize>,
    keep_hostile: bool,
    music: music::Player,
    room: usize,
    fade: Option<Fade>,
    banner: f32,
    /// A boat journey in progress.
    voyage: Option<Voyage>,
    /// The destination menu of a dock with several routes: (dock, selected row).
    choice: Option<(usize, usize)>,
    /// The building the hero is inside, if any.
    inside: Option<Indoors>,
    /// A walk through a door in progress.
    door: Option<DoorWalk>,
}

/// A building the hero has gone into: its room, its picture, and where to stand again outside.
struct Indoors {
    ins: interior::Inside,
    tex: Texture2D,
    back: Vec2,
    name: &'static str,
    /// Which prop of the room it is, to walk out of the same door.
    pi: usize,
}

/// A walk through a door, in or out: the hero walks to it, the screen fades, and he walks on from the other side.
struct DoorWalk {
    enter: bool,
    pi: usize,
    /// Where he stood outside before going in.
    back: Vec2,
    t: f32,
    swapped: bool,
}

/// Seconds of walking to the door before the fade starts, and the length of each fade.
const DOOR_WALK: f32 = 0.3;
const DOOR_FADE: f32 = 0.25;

/// A dead animal on its way between the ground (at `from`, art pixels) and the hero's shoulders.
struct LiftAnim {
    c: creatures::Critter,
    from: Vec2,
    t: f32,
    up: bool,
}

/// Seconds the hero takes to fall and to get up again.
const FALL_SECS: f32 = 1.5;
const RISE_SECS: f32 = 2.2;

/// Seconds the hero takes to lift a carcass or put it down.
const LIFT_SECS: f32 = 0.6;

/// A walk through an exit: fade out, swap rooms, fade in.
struct Fade {
    t: f32,
    to: usize,
    pos: Vec2,
    angle: f32,
    swapped: bool,
    /// The hero fell: they wake in the first room, whole, and the druid forgives.
    died: bool,
}

const FADE: f32 = 0.22;
const BANNER_SECS: f32 = 2.6;
/// How close (render pixels) to a dock's standing place the boat is offered.
const AW_PX: f32 = world::AW as f32 * 2.0;
const AH_PX: f32 = world::AH as f32 * 2.0;
const DOCK_REACH: f32 = 70.0;

/// Cursor and key-capture state of the settings screen.
struct SettingsUi {
    row: usize, // 0..ACTIONS.len() are actions, then the MAP switch, then RESET, then BACK
    col: usize,
    capture: Option<(usize, usize, f32)>, // (action row, slot, seconds waiting)
}

const ROW_HELP: usize = ACTIONS.len();
const ROW_MUSIC: usize = ACTIONS.len() + 1;
const ROW_RESET: usize = ACTIONS.len() + 2;
const ROW_BACK: usize = ACTIONS.len() + 3;

impl App {
    fn new() -> Self {
        App {
            scene: Scene::Title,
            sel: 0,
            slot: 0,
            slots: [None, None, None],
            char_sel: 0,
            map_on: false,
            seen: 0,
            paths: Vec::new(),
            new_map: false,
            preview: (0, Animator::new(0), Stepper::new(anim::idle(0))),
            player: Player::new(0),
            play_secs: 0.0,
            toast: None,
            t: 0.0,
            map_view: worldmap::View::Overview,
            controls: Controls::load(),
            options: Options::load(),
            dust: Vec::new(),
            last_pos: Vec2::ZERO,
            dust_clock: 0.0,
            settings: SettingsUi { row: 0, col: 0, capture: None },
            settings_from: Scene::Title,
            critters: Vec::new(),
            critters_room: None,
            folk: Vec::new(),
            carried: None,
            lift_anim: None,
            fall_t: 0.0,
            rise: 0.0,
            sit_spot: None,
            druid: None,
            druid_room: 0,
            flute: false,
            deer: 0,
            met: 0,
            knife: false,
            meat: 0,
            pelts: 0,
            talk_who: None,
            talk_q: Vec::new(),
            grab_hold: 0.0,
            ask: None,
            intro: None,
            arrows: Vec::new(),
            stick: false,
            planting: None,
            last_hp: HERO_HP,
            tomb_in: None,
            tomb_hostile: false,
            loot: [None; 3],
            held_loot: None,
            pull: None,
            ground_sticks: Vec::new(),
            fires: Vec::new(),
            lighting: None,
            fire_known: false,
            sail_known: false,
            arms: 0,
            ex: Default::default(),
            horse_crit: None,
            train_f: 0.0,
            wolves_due: false,
            still_f: 0.0,
            med_t: 0.0,
            crowning: None,
            revolt: None,
            thanks_due: false,
            saved_mark: None,
            raid: None,
            raid_won: false,
            give: None,
            talk_cancel: false,
            butcher: None,
            talk: None,
            talk_hint: None,
            want_flute: false,
            hp: HERO_HP,
            regen: 0.0,
            invuln: 0.0,
            critter_gfx: creatures::Gfx::bake(),
            dragon_gfx: app::dragon::Gfx::bake(),
            shark_gfx: sharks::Gfx::bake(),
            sharks: Vec::new(),
            sharks_due: false,
            dragon_clock: 0.0,
            dragon_touched: false,
            keep_in: None,
            keep_hostile: false,
            music: music::Player::silent(),
            room: 0,
            fade: None,
            banner: 0.0,
            voyage: None,
            choice: None,
            inside: None,
            door: None,
        }
    }

    fn refresh_slots(&mut self) {
        for i in 0..SLOTS {
            self.slots[i] = save::load(i);
        }
    }

    /// Note that the way from room `a` to room `b` has been walked or sailed.
    fn found_path(&mut self, a: usize, b: usize) {
        let p = (a.min(b) as u8, a.max(b) as u8);
        if !self.paths.contains(&p) {
            self.paths.push(p);
        }
    }

    fn say(&mut self, msg: &str) {
        self.toast = Some((msg.to_owned(), 2.0));
    }

    /// Write the current game to its slot. Returns false on failure.
    fn save_now(&mut self) -> bool {
        // a save made mid-voyage puts the hero ashore at the dock they are heading for
        let mut data = self.player.to_save(self.play_secs, self.room);
        data.flute = self.flute;
        data.deer = self.deer;
        (data.met, data.knife, data.meat, data.pelts) = (self.met, self.knife, self.meat, self.pelts);
        data.fire = self.fire_known;
        data.sail = self.sail_known;
        data.arms = self.arms;
        data.extra = self.ex.clone();
        data.extra.held = self.player.flower as u8
            | (self.stick as u8) << 1
            | (self.held_loot.is_some() as u8) << 2
            | (self.held_loot.unwrap_or(0) as u8 & 3) << 3;
        data.map = self.map_on;
        data.seen = self.seen;
        data.paths = self.paths.clone();
        if let Some(v) = &self.voyage {
            data.room = v.save_at.0;
            data.x = v.save_at.1.x;
            data.y = v.save_at.1.y;
        }
        if let Some(h) = &self.inside {
            data.x = h.back.x;
            data.y = h.back.y;
        }
        match save::store(self.slot, &data) {
            Ok(()) => {
                self.slots[self.slot] = Some(data);
                true
            }
            Err(e) => {
                eprintln!("could not save slot {}: {e}", self.slot + 1);
                false
            }
        }
    }

    fn start_slot(&mut self, a: &Assets, data: &SaveData, slot: usize) {
        self.slot = slot;
        self.player = Player::from_save(data);
        self.flute = data.flute;
        self.map_on = data.map;
        self.seen = data.seen;
        self.paths = data.paths.clone();
        self.deer = data.deer;
        (self.met, self.knife, self.meat, self.pelts) = (data.met, data.knife, data.meat, data.pelts);
        self.fire_known = data.fire;
        self.sail_known = data.sail;
        self.arms = data.arms;
        self.ex = data.extra.clone();
        (self.horse_crit, self.revolt, self.thanks_due, self.saved_mark) = (None, None, false, None);
        (self.train_f, self.still_f, self.med_t) = (self.ex.train as f32, self.ex.still as f32, 0.0);
        self.crowning = None;
        let held = self.ex.held;
        (self.stick, self.pull, self.lighting, self.raid, self.raid_won) = (held & 2 != 0, None, None, None, false);
        self.player.stick = self.stick;
        (self.ground_sticks, self.fires) = (Vec::new(), Vec::new());
        (self.player.flower, self.planting, self.last_hp) = (held & 1 != 0, None, self.hp);
        let loot = (held & 4 != 0).then_some(((held >> 3) & 3) as usize);
        (self.player.treasure, self.held_loot, self.loot, self.tomb_in) = (loot.is_some(), loot, [None; 3], None);
        (self.dragon_clock, self.dragon_touched, self.keep_in) = (0.0, false, None);
        (self.talk_q, self.butcher, self.grab_hold) = (Vec::new(), None, 0.0);
        (self.ask, self.give) = (None, None);
        self.druid = None;
        self.carried = None;
        self.lift_anim = None;
        self.rise = 0.0;
        self.sit_spot = None;
        self.talk = None;
        self.hp = HERO_HP;
        self.regen = 0.0;
        self.invuln = 0.0;
        self.room = data.room.min(ROOM_COUNT - 1);
        // developer aid: BN_ROOM=3 starts any slot in that room
        if let Some(r) = std::env::var("BN_ROOM").ok().and_then(|v| v.parse::<usize>().ok()) {
            self.room = r.min(ROOM_COUNT - 1);
        }
        // saves from before the rooms existed may stand inside a tree: step out of it
        self.player.pos = a.rooms[self.room].free_spot(self.player.pos);
        // BN_AT=x,y puts the hero there (art pixels), for looking at one spot in the real game
        if let Some((x, y)) =
            std::env::var("BN_AT").ok().and_then(|v| v.split_once(',').map(|(x, y)| (x.to_owned(), y.to_owned())))
        {
            if let (Ok(x), Ok(y)) = (x.parse::<f32>(), y.parse::<f32>()) {
                self.player.pos = vec2(x, y) * 2.0;
            }
        }
        self.fade = None;
        self.voyage = None;
        self.choice = None;
        self.banner = BANNER_SECS;
        self.play_secs = data.play_secs;
        self.scene = Scene::Playing;
    }

    /// One frame of logic and drawing. Returns true when the game should exit.
    fn frame(&mut self, a: &Assets, mouse: Vec2, click: bool, dt: f32) -> bool {
        self.t += dt;
        // menus play the first tune; in the world each cluster plays its own (or nothing yet)
        let in_world = matches!(self.scene, Scene::Playing | Scene::Paused | Scene::Fallen | Scene::Map);
        let want = if in_world { music::track_for(self.room) } else { music::track_for(0) };
        let fluting = self.want_flute && self.scene == Scene::Playing;
        self.music.update(want, self.options.music_volume() * if fluting { 0.3 } else { 1.0 }, dt);
        self.music.flute(fluting);
        let quit = match self.scene {
            Scene::Title => self.title(a, mouse, click),
            Scene::Slots => {
                self.slots_screen(a, mouse, click);
                false
            }
            Scene::CharSelect => {
                self.char_select(a, mouse, click);
                false
            }
            Scene::ConfirmDelete => {
                self.confirm_delete(a, mouse, click);
                false
            }
            Scene::Settings => {
                self.settings_screen(a, mouse, click, dt);
                false
            }
            Scene::Playing => {
                self.playing(a, mouse, click, dt);
                self.intro_overlay(dt);
                false
            }
            Scene::Paused => self.paused(a, mouse, click),
            Scene::Fallen => self.fallen(a, mouse, click),
            Scene::Map => {
                self.map_screen(a, mouse, click);
                false
            }
        };

        if let Some((msg, left)) = &mut self.toast {
            *left -= dt;
            let w = text_w(msg, 3.0) + 32.0;
            let x = ((VW - w) / 2.0).floor();
            rect(x - 2.0, 4.0, w + 4.0, 40.0, rgb(18, 18, 30));
            rect(x, 6.0, w, 36.0, rgb(48, 52, 100));
            text_center(msg, 13.0, 3.0, GOLD);
            if *left <= 0.0 {
                self.toast = None;
            }
        }
        quit
    }

    // ----- backdrop -----------------------------------------------------

    /// The world and the hero in render pixels, then back to menu units.
    fn scene(&self, a: &Assets) {
        use_native();
        if let Some(h) = &self.inside {
            clear_background(BLACK);
            draw_texture_ex(
                &h.tex,
                0.0,
                0.0,
                WHITE,
                DrawTextureParams { dest_size: Some(vec2(AW_PX, AH_PX)), ..Default::default() },
            );
            interior::draw_flames(&h.ins.flames, self.t);
            self.player.draw(&a.heroes);
            use_ui();
            return;
        }
        let room = &a.rooms[self.room];
        a.world.draw_ground(self.room, self.t);
        if matches!(self.room, rooms::BARRACKS_HALL | rooms::THRONE_HALL) {
            // the keep's inner halls are dim
            rect(0.0, 0.0, VW, VH, Color::new(0.04, 0.03, 0.08, 0.42));
        }
        if self.room == rooms::DRAGON_LAIR {
            // the lair is scorched: a warm ash-dark wash over the ground
            rect(0.0, 0.0, VW, VH, Color::new(0.16, 0.07, 0.04, 0.5));
        }
        ambient::draw_sky(room, self.t);
        for (i, d) in room.docks.iter().enumerate() {
            let (mut x, mut y) = d.berth;
            if let Some(v) = self.voyage.as_ref().filter(|v| v.dock == i) {
                x += d.out.0 * v.offset();
                y += d.out.1 * v.offset();
            }
            a.world.draw_sprite(d.boat, 0, x, y + voyage::bob(self.t + i as f32 * 1.7));
        }
        for (p, age) in &self.dust {
            let k = age / 0.5;
            draw_circle(p.x, p.y - k * 6.0, 3.0 + k * 6.0, Color::new(0.86, 0.82, 0.72, 0.38 * (1.0 - k)));
        }
        // everything that stands on the ground is drawn in order of its feet: props, animals and the hero together, so
        // an animal behind a tree is hidden by the crown and one in front of it is not
        let hero_y = self.player.pos.y / 2.0;
        let hero = vec2(self.player.pos.x / 2.0, hero_y);
        let here = self.critters_room == Some(self.room);
        enum Who<'a> {
            Hero,
            Critter(&'a creatures::Critter),
            Druid,
            Folk(&'a folk::Folk),
            Ball(&'a druid::Ball),
            Stick(Vec2),
            Flower(Vec2, bool),
            Treasure(Vec2, bool),
            Dragon,
            Shark(&'a sharks::Shark),
            Fire(Vec2),
        }
        let druid = self.druid.as_ref().filter(|_| self.druid_room == self.room);
        let mut order: Vec<(f32, Who)> = vec![(hero_y, Who::Hero)];
        if here {
            order.extend(self.critters.iter().map(|c| (c.pos.y, Who::Critter(c))));
            if let (Some(h), Some((r, _, _, false))) = (&self.horse_crit, self.ex.horse) {
                if r == self.room {
                    order.push((h.pos.y, Who::Critter(h)));
                }
            }
        }
        if here {
            order.extend(self.folk.iter().map(|f| (f.pos.y, Who::Folk(f))));
        }
        if here {
            order.extend(self.ground_sticks.iter().map(|&p| (p.y, Who::Stick(p))));
            order.extend(self.fires.iter().map(|&p| (p.y, Who::Fire(p))));
            order.extend(self.sharks.iter().map(|s| (s.pos.y, Who::Shark(s))));
            if self.room == rooms::DRAGON_LAIR {
                order.push((app::dragon::AT.y, Who::Dragon));
            }
            for (l, spot) in self.loot.iter().enumerate() {
                if let Some((r, p)) = spot {
                    if *r == self.room {
                        order.push((p.y, Who::Treasure(*p, self.ex.delivered & (1 << l) != 0)));
                    }
                }
            }
            if self.room == rooms::WHITE_HERON && !self.player.flower {
                order.push((flower::PATCH.y, Who::Flower(flower::PATCH, false)));
            }
            if self.room == rooms::GIANTS_RING && self.ex.planted {
                order.push((flower::PLANT.y, Who::Flower(flower::PLANT, true)));
            }
        }
        if let Some(d) = druid {
            order.push((d.pos.y, Who::Druid));
            order.extend(d.balls.iter().map(|b| (b.pos.y + 9.0, Who::Ball(b))));
        }
        order.sort_by(|p, q| p.0.total_cmp(&q.0));
        let split = room.split_at(hero_y);
        let mut drawn = 0;
        for (y, who) in order {
            let upto = room.split_at(y);
            if upto > drawn {
                // props the hero stands in front of are never faded; the rest are drawn after him
                let see = if drawn >= split { Some(hero) } else { None };
                a.world.draw_props(room, drawn..upto, self.t, see);
                drawn = upto;
            }
            match who {
                Who::Critter(c) => self.critter_gfx.draw(c),
                Who::Folk(f) => {
                    draw_shadow(f.pos.x * 2.0, f.pos.y * 2.0, 0.0);
                    a.heroes.draw_npc(f.ch, &f.pose(), f.face, f.pos * 2.0, f.tilt(), f.tint());
                    if let Some(lt) = f.lesson {
                        // the flute travels from his hand to the hero's, then he plays it
                        let at = f.pos * 2.0;
                        let (l, r) = a.heroes.hands(&f.pose(), f.face);
                        match druid::part_at(lt) {
                            druid::Part::Giving => {
                                let k = druid::ease((lt - druid::SIT) / (druid::GIVE - druid::SIT));
                                let (p, q) = (at + r, self.player.pos + vec2(0.0, -34.0));
                                let p = p + (q - p) * k + vec2(0.0, -16.0 * (std::f32::consts::PI * k).sin());
                                druid::draw_flute(p - vec2(12.0, 0.0), p + vec2(12.0, 0.0));
                            }
                            druid::Part::Demo => {
                                druid::draw_flute(at + l, at + r);
                                if druid::teacher_plays(lt) {
                                    druid::draw_notes(at + vec2(0.0, -70.0), self.t);
                                }
                            }
                            _ => {}
                        }
                    }
                    if let (Some(t), Some(hp)) = (f.gift, &self.player.forced) {
                        // the knife travels from his hand to the hero's
                        let (_, from) = a.heroes.hands(&f.pose(), f.face);
                        let (_, to) = a.heroes.hands(hp, self.player.facing);
                        let (from, to) = (f.pos * 2.0 + from, self.player.pos + to);
                        let k = ((t - 1.1) / 0.9).clamp(0.0, 1.0);
                        let k = k * k * (3.0 - 2.0 * k);
                        butcher::draw_knife(from.lerp(to, k) + vec2(0.0, 2.0), to.x - from.x);
                    }
                }
                Who::Druid => {
                    if let Some(d) = druid {
                        if !d.dead() {
                            draw_shadow(d.pos.x * 2.0, d.pos.y * 2.0, 0.0);
                        }
                        d.draw(&a.heroes);
                    }
                }
                Who::Ball(b) => druid::draw_ball(b, self.t),
                Who::Stick(p) => sticks::draw_ground(p),
                Who::Shark(s) => self.shark_gfx.draw(s, self.t),
                Who::Dragon => self.dragon_gfx.draw(self.dragon_mood()),
                Who::Treasure(p, home) => flower::draw_treasure_ground(p, self.t, home),
                Who::Flower(p, planted) => {
                    if planted {
                        flower::draw_planted(p, self.t);
                    } else {
                        flower::draw_patch(p, self.t);
                    }
                }
                Who::Fire(p) => ambient::campfire(p.x, p.y, self.t, p.x as i32),
                Who::Hero => {
                    if let (Some(h), true) = (&self.horse_crit, self.player.mounted) {
                        self.critter_gfx.draw(h);
                    }
                    self.player.draw(&a.heroes);
                    if self.player.wading {
                        // the sea up to the shins: a translucent band over the legs, with a line of foam and rings
                        let (x, y) = (self.player.pos.x, self.player.pos.y);
                        rect(x - 22.0, y - 16.0, 44.0, 18.0, Color::new(0.2, 0.66, 0.72, 0.55));
                        rect(x - 24.0, y - 18.0, 48.0, 3.0, Color::new(0.92, 0.99, 0.99, 0.75));
                        let k = (self.t * 2.0).fract();
                        rect(
                            x - 14.0 - 18.0 * k,
                            y + 2.0,
                            28.0 + 36.0 * k,
                            2.0,
                            Color::new(0.9, 1.0, 1.0, 0.5 * (1.0 - k)),
                        );
                    }
                    if let Some(f) = self.folk.iter().find(|f| f.ch == characters::MERLIN) {
                        let (l, r) = a.heroes.hands(&f.pose(), f.face);
                        if let Some(at) = self.crown_at(f.pos * 2.0 + (l + r) / 2.0) {
                            app::trials::draw_crown(at);
                        }
                    }
                    if let Some((j, t)) = self.lighting {
                        if let Some(p) = self.ground_sticks.get(j) {
                            ambient::wisp(p.x, p.y, self.t, (t / sticks::LIGHT_SECS).min(1.0));
                        }
                    }
                    if let Some((_, t)) = self.butcher {
                        if let Some(pose) = &self.player.forced {
                            let (_, r) = a.heroes.hands(pose, self.player.facing);
                            let side = dir_vec(self.player.facing).x;
                            butcher::draw_knife(self.player.pos + r + vec2(0.0, 2.0), side);
                        }
                        let (w, x, y) = (44.0, self.player.pos.x - 22.0, self.player.pos.y - 118.0);
                        rect(x - 2.0, y - 2.0, w + 4.0, 8.0, Color::new(0.0, 0.0, 0.0, 0.6));
                        rect(x, y, w * (t / butcher::WORK_SECS).min(1.0), 4.0, GOLD);
                    }
                    if let Some(l) = &self.lift_anim {
                        let toward = if dir_vec(self.player.facing).x < 0.0 { -1.0 } else { 1.0 };
                        let k = (l.t / LIFT_SECS).clamp(0.0, 1.0);
                        let k = if l.up { k } else { 1.0 - k };
                        self.critter_gfx.draw_lifting(&l.c, l.from, hero, toward, k, 19.0 + self.player.z / 2.0);
                    }
                    if let Some(c) = &self.carried {
                        // slung over the shoulders, head towards the way the hero faces
                        let toward = if dir_vec(self.player.facing).x < 0.0 { -1.0 } else { 1.0 };
                        let lift = 19.0 + self.player.z / 2.0;
                        self.critter_gfx.draw_carried(
                            c,
                            hero,
                            toward,
                            lift,
                            if self.player.vel.length() > 20.0 { self.t * 9.0 } else { 0.0 },
                        );
                    }
                }
            }
        }
        if self.room == rooms::GIANTS_RING && self.arms < 2 {
            sticks::draw_stone_sword(self.t);
        }
        for (p, d, _) in &self.arrows {
            sticks::draw_arrow(*p, *d);
        }
        self.draw_fire();
        a.world.draw_props(room, drawn..room.props.len(), self.t, Some(hero));
        ambient::draw(room, self.t);
        use_ui();
    }

    fn backdrop(&self, a: &Assets, dim: u8) {
        use_native();
        a.world.draw_ground(rooms::FOREST, self.t);
        let forest = &a.rooms[rooms::FOREST];
        a.world.draw_props(forest, 0..forest.props.len(), self.t, None);
        use_ui();
        if dim > 0 {
            rect(0.0, 0.0, VW, VH, Color::from_rgba(0, 0, 20, dim));
        }
    }

    // ----- title ----------------------------------------------------------
}

// ---------------------------------------------------------------------------
// Main loop
// ---------------------------------------------------------------------------

/// The building whose front door the hero (render pixels) is standing at, if there is one.
fn house_at(room: &Room, pos: Vec2) -> Option<usize> {
    let h = pos / 2.0;
    room.props.iter().position(|p| {
        if !interior::enterable(p.kind) {
            return false;
        }
        let fp = props::footprint(p.kind);
        let (x0, x1) = fp.iter().fold((f32::MAX, f32::MIN), |(a, b), f| (a.min(f.0), b.max(f.2)));
        h.x >= p.x + x0 && h.x <= p.x + x1 && h.y >= p.y - 2.0 && h.y <= p.y + 26.0
    })
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Before Now".to_owned(),
        window_width: 1920, // 2x the virtual resolution
        window_height: 1080,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut screen = Screen::new();
    let t0 = std::time::Instant::now();
    let rooms = std::sync::Arc::new(rooms::build());
    let heroes = Heroes::bake();
    // the world is painted on background threads, room 0 first so the title screen can open at once
    let (world, mut baker) = WorldGfx::start_bake(rooms.clone());
    let mut assets = Assets { heroes, world, rooms };
    while !baker.title_ready(&assets.world) {
        baker.pump(&mut assets.world, std::time::Duration::from_millis(8));
        next_frame().await;
    }
    if std::env::var_os("BN_TIMING").is_some() {
        eprintln!("title ready after {:?}", t0.elapsed());
    }
    let mut app = App::new();
    app.refresh_slots();
    app.music = music::Player::load().await;
    let mut fullscreen = false;

    loop {
        if is_key_pressed(KeyCode::F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }
        let dt = get_frame_time().min(0.05);
        // the rest of the world keeps arriving while the menus are open; the game itself waits for all of it
        let playing = matches!(app.scene, Scene::Playing | Scene::Paused | Scene::Fallen);
        // paint ahead: the rooms the saved games stand in (so Continue does not wait), and the rooms behind this one's
        // exits and docks (so a walk or a voyage does not wait). The room the hero is in goes first of all.
        let mut ahead: Vec<usize> = app.slots.iter().flatten().map(|d| d.room.min(ROOM_COUNT - 1)).collect();
        if playing {
            let r = &assets.rooms[app.room];
            ahead.extend(r.exits.iter().map(|e| e.to));
            ahead.extend(r.docks.iter().flat_map(|d| d.to.iter().map(|t| t.0)));
        }
        for i in ahead {
            baker.want(i, &assets.rooms[i]);
        }
        if playing {
            baker.want(app.room, &assets.rooms[app.room]);
        }
        let waiting = !baker.done()
            && match app.scene {
                Scene::Playing | Scene::Paused | Scene::Fallen => {
                    !assets.world.room_ready(app.room, &assets.rooms[app.room])
                }
                Scene::Map => true,
                _ => false,
            };
        baker.pump(&mut assets.world, std::time::Duration::from_millis(if waiting { 30 } else { 4 }));
        screen.begin();
        if waiting {
            rect(0.0, 0.0, VW, VH, rgb(10, 12, 26));
            text_center("BEFORE NOW", 150.0, 10.0, GOLD);
            text_center("PAINTING THE WORLD", 260.0, 3.0, rgb(200, 204, 236));
            let (bx, by, bw, bh) = (VW / 2.0 - 200.0, 310.0, 400.0, 18.0);
            rect(bx - 2.0, by - 2.0, bw + 4.0, bh + 4.0, rgb(18, 18, 30));
            rect(bx, by, bw, bh, rgb(48, 52, 100));
            rect(bx, by, bw * baker.progress(), bh, GOLD);
            screen.end();
            next_frame().await;
            continue;
        }
        let mouse = screen.mouse();
        let click = is_mouse_button_pressed(MouseButton::Left);
        let quit = app.frame(&assets, mouse, click, dt);
        screen.end();
        if quit {
            break;
        }
        next_frame().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backwards_is_half_speed_and_sideways_three_quarters() {
        assert_eq!(move_vector(1, 0), vec2(1.0, 0.0));
        assert_eq!(move_vector(-1, 0), vec2(-0.5, 0.0));
        assert_eq!(move_vector(0, 1), vec2(0.0, 0.75));
        assert_eq!(move_vector(0, -1), vec2(0.0, -0.75));
        assert_eq!(move_vector(0, 0), Vec2::ZERO);
        // no mix of keys beats walking straight ahead
        for f in -1..=1 {
            for l in -1..=1 {
                assert!(move_vector(f, l).length() <= 1.0 + 1e-6);
            }
        }
        assert!(move_vector(-1, 1).length() < move_vector(1, 1).length());
    }
}
