//! Before Now - a small pixel-art adventure.
//!
//! Everything is drawn in a 960x540 virtual pixel space and scaled to the
//! window (see `gfx.rs`).

// Release builds on Windows are GUI programs: no console window opens behind the game.
#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

mod ambient;
mod anim;
mod art;
mod canvas;
mod characters;
mod combat;
mod controls;
mod creatures;
mod gfx;
mod heroes;
mod hollows;
mod hollows_props;
mod interior;
mod music;
mod options;
mod paint;
mod props;
mod rig;
mod rimelands;
mod rimelands_props;
mod rooms;
mod save;
mod voyage;
mod world;
mod worldmap;

use anim::{AnimInput, Animator, Stepper};
use characters::{CHAR_COUNT, CHARS, Heroes};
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

struct Player {
    character: usize,
    pos: Vec2, // ground position of the feet
    z: f32,    // height above ground while jumping
    vz: f32,
    facing: f32, // radians, see `dir_vec`
    crouching: bool,
    airborne: bool,
    leap: Vec2,          // direction locked in at take-off
    vel: Vec2,           // current velocity, eased towards the wanted one
    turn_rate: f32,      // current turn speed in radians per second
    move_local: Vec2,    // movement relative to the facing (forwards, left) as a fraction of full speed
    turn: f32,           // +1 turning left, -1 turning right, 0 not turning
    swing: Option<f32>,  // seconds into a weapon swing
    windup: Option<f32>, // seconds left squatting before a jump
    landing: f32,        // seconds left recovering from a landing
    dust: Vec<Dust>,
    animator: Animator,
    pose: Pose,
    stepper: Stepper,
    shown: Pose,
    trail: RefCell<Vec<TrailPoint>>,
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
    fn new(character: usize) -> Self {
        Player {
            character,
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
            windup: None,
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
        let mut p = Player::new(s.character);
        p.pos = vec2(s.x, s.y);
        p.facing = s.facing;
        p
    }

    fn to_save(&self, play_secs: f32, room: usize) -> SaveData {
        SaveData { character: self.character, x: self.pos.x, y: self.pos.y, facing: self.facing, play_secs, room }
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

            if ctl.pressed(Action::Attack) && !self.crouching && self.swing.is_none() {
                self.swing = Some(0.0);
            }

            if ctl.pressed(Action::Jump) && !self.crouching && self.swing.is_none() && self.landing <= 0.0 {
                self.windup = Some(JUMP_WINDUP);
                self.leap = dir_vec(self.facing);
            }

            // WASD is relative to the way the hero is facing.
            let fwd = dir_vec(self.facing);
            let left = vec2(fwd.y, -fwd.x);
            let f = ctl.down(Action::Forward) as i32 - ctl.down(Action::Backward) as i32;
            let l = ctl.down(Action::StrafeLeft) as i32 - ctl.down(Action::StrafeRight) as i32;
            let mut mv = move_vector(f, l);
            if self.swing.is_some() || self.landing > LAND_RECOVER * 0.5 {
                mv = Vec2::ZERO; // no walking mid-swing or while absorbing a hard landing
            }
            let top = if self.crouching { CROUCH_SPEED } else { WALK_SPEED };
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

    fn draw(&self, heroes: &Heroes) {
        if SHOW_FACING_MARKER {
            let m = (self.pos + dir_vec(self.facing) * 88.0).round();
            rect(m.x - 4.0, m.y - 1.0, 9.0, 2.0, GOLD);
            rect(m.x - 1.0, m.y - 4.0, 2.0, 9.0, GOLD);
        }
        draw_shadow(self.pos.x, self.pos.y, self.z);
        for d in &self.dust {
            let k = 1.0 - d.age / 0.4;
            let size = (4.0 + 8.0 * (1.0 - k)).round();
            let p = d.pos.round();
            rect(p.x - size / 2.0, p.y - size / 2.0, size, size, Color::from_rgba(224, 214, 186, (150.0 * k) as u8));
        }
        let a = heroes.draw_world(self.character, &self.shown, self.facing, self.pos, self.z);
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
    critter_gfx: creatures::Gfx,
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

/// A walk through an exit: fade out, swap rooms, fade in.
struct Fade {
    t: f32,
    to: usize,
    pos: Vec2,
    angle: f32,
    swapped: bool,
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

const ROW_MAP: usize = ACTIONS.len();
const ROW_HELP: usize = ACTIONS.len() + 1;
const ROW_MUSIC: usize = ACTIONS.len() + 2;
const ROW_RESET: usize = ACTIONS.len() + 3;
const ROW_BACK: usize = ACTIONS.len() + 4;

impl App {
    fn new() -> Self {
        App {
            scene: Scene::Title,
            sel: 0,
            slot: 0,
            slots: [None, None, None],
            char_sel: 0,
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
            critter_gfx: creatures::Gfx::bake(),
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

    fn say(&mut self, msg: &str) {
        self.toast = Some((msg.to_owned(), 2.0));
    }

    /// Write the current game to its slot. Returns false on failure.
    fn save_now(&mut self) -> bool {
        // a save made mid-voyage puts the hero ashore at the dock they are heading for
        let mut data = self.player.to_save(self.play_secs, self.room);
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
        let in_world = matches!(self.scene, Scene::Playing | Scene::Paused | Scene::Map);
        let want = if in_world { music::track_for(self.room) } else { music::track_for(0) };
        self.music.update(want, self.options.music_volume(), dt);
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
                false
            }
            Scene::Paused => self.paused(a, mouse, click),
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
        let mut order: Vec<(f32, Option<&creatures::Critter>)> = vec![(hero_y, None)];
        if here {
            order.extend(self.critters.iter().map(|c| (c.pos.y, Some(c))));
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
                Some(c) => self.critter_gfx.draw(c),
                None => self.player.draw(&a.heroes),
            }
        }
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

    fn title(&mut self, a: &Assets, mouse: Vec2, click: bool) -> bool {
        self.backdrop(a, 110);
        text_center("BEFORE NOW", 64.0, 10.0, GOLD);
        text_center("A JOURNEY THROUGH OLD WORLDS", 156.0, 4.0, rgb(220, 230, 255));

        // The five heroes line up along the bottom.
        for i in 0..CHAR_COUNT {
            let x = VW / 2.0 + (i as f32 - 2.0) * 120.0;
            a.heroes.draw_still(i, vec2(x, 498.0), 1.0);
        }

        match menu(&["PLAY", "SETTINGS", "CLOSE GAME"], 200.0, &mut self.sel, mouse, click) {
            Some(0) => {
                self.refresh_slots();
                self.scene = Scene::Slots;
                self.sel = self.slots.iter().position(|s| s.is_some()).unwrap_or(0);
            }
            Some(1) => self.open_settings(Scene::Title),
            Some(2) => return true,
            _ => {}
        }
        false
    }

    // ----- save slots -----------------------------------------------------

    fn slots_screen(&mut self, a: &Assets, mouse: Vec2, click: bool) {
        self.backdrop(a, 150);
        text_center("SELECT SAVE", 52.0, 6.0, GOLD);

        let (cx, cw, ch, y0, gap) = (170.0, 620.0, 100.0, 110.0, 8.0);
        let moved = mouse_delta_position() != Vec2::ZERO;

        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            self.sel = (self.sel + 1) % (SLOTS + 1);
        }
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            self.sel = (self.sel + SLOTS) % (SLOTS + 1);
        }

        let mut activate: Option<usize> = None;
        let mut delete: Option<usize> = None;

        for i in 0..SLOTS {
            let y = y0 + i as f32 * (ch + gap);
            let hover = in_rect(mouse, cx, y, cw, ch);
            if hover && moved {
                self.sel = i;
            }
            let selected = self.sel == i;
            rect(cx - 3.0, y - 3.0, cw + 6.0, ch + 6.0, if selected { GOLD } else { rgb(18, 18, 30) });
            rect(cx, y, cw, ch, if selected { rgb(70, 76, 150) } else { rgb(40, 44, 88) });
            rect(cx, y, cw, 2.0, Color::from_rgba(255, 255, 255, 40));

            text_shadow(&format!("SLOT {}", i + 1), cx + 112.0, y + 12.0, 3.0, rgb(200, 204, 236));
            match &self.slots[i] {
                Some(s) => {
                    a.heroes.draw_still(s.character, vec2(cx + 56.0, y + ch - 2.0), 1.0);
                    text_shadow(CHARS[s.character].name, cx + 112.0, y + 40.0, 4.0, GOLD);
                    text_shadow(
                        &format!("PLAYTIME {}", save::fmt_time(s.play_secs)),
                        cx + 112.0,
                        y + 76.0,
                        2.0,
                        rgb(200, 204, 236),
                    );

                    let (dx, dy, dw, dh) = (cx + cw - 140.0, y + 30.0, 120.0, 40.0);
                    let dh_hover = in_rect(mouse, dx, dy, dw, dh);
                    draw_button("DELETE", dx, dy, dw, dh, 2.0, dh_hover);
                    if dh_hover && click {
                        delete = Some(i);
                    }
                }
                None => {
                    text_shadow("EMPTY", cx + 112.0, y + 40.0, 4.0, rgb(150, 156, 196));
                    text_shadow("START A NEW GAME", cx + 112.0, y + 76.0, 2.0, rgb(150, 156, 196));
                }
            }
            if hover && click && delete.is_none() {
                activate = Some(i);
            }
        }

        // Back button
        let (bx, by, bw, bh) = ((VW - 240.0) / 2.0, y0 + SLOTS as f32 * (ch + gap) + 4.0, 240.0, 52.0);
        let back_hover = in_rect(mouse, bx, by, bw, bh);
        if back_hover && moved {
            self.sel = SLOTS;
        }
        draw_button("BACK", bx, by, bw, bh, 3.0, self.sel == SLOTS);
        let mut go_back = back_hover && click;

        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
            if self.sel == SLOTS {
                go_back = true;
            } else {
                activate = Some(self.sel);
            }
        }
        if (is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::Backspace))
            && self.sel < SLOTS
            && self.slots[self.sel].is_some()
        {
            delete = Some(self.sel);
        }
        if is_key_pressed(KeyCode::Escape) {
            go_back = true;
        }

        if let Some(i) = delete {
            self.slot = i;
            self.sel = 1; // default to CANCEL
            self.scene = Scene::ConfirmDelete;
        } else if let Some(i) = activate {
            self.slot = i;
            match self.slots[i].clone() {
                Some(data) => self.start_slot(a, &data, i),
                None => {
                    self.char_sel = 0;
                    self.scene = Scene::CharSelect;
                }
            }
        } else if go_back {
            self.sel = 0;
            self.scene = Scene::Title;
        }
    }

    fn confirm_delete(&mut self, a: &Assets, mouse: Vec2, click: bool) {
        self.backdrop(a, 190);
        text_center(&format!("DELETE SLOT {}?", self.slot + 1), 100.0, 6.0, GOLD);
        text_center("THIS CANNOT BE UNDONE", 168.0, 3.0, rgb(230, 200, 200));
        let result = menu(&["DELETE", "CANCEL"], 228.0, &mut self.sel, mouse, click);
        let esc = is_key_pressed(KeyCode::Escape);
        if result == Some(0) {
            if let Err(e) = save::delete(self.slot) {
                eprintln!("could not delete slot {}: {e}", self.slot + 1);
                self.say("DELETE FAILED");
            } else {
                self.say("SLOT DELETED");
            }
            self.refresh_slots();
            self.sel = self.slot;
            self.scene = Scene::Slots;
        } else if result == Some(1) || esc {
            self.sel = self.slot;
            self.scene = Scene::Slots;
        }
    }

    // ----- character select -----------------------------------------------

    fn char_select(&mut self, a: &Assets, mouse: Vec2, click: bool) {
        self.backdrop(a, 150);
        text_center("CHOOSE YOUR HERO", 50.0, 6.0, GOLD);
        text_center(&format!("SLOT {}", self.slot + 1), 100.0, 3.0, rgb(200, 204, 236));

        let (cw, ch, gap, y) = (168.0, 290.0, 12.0, 130.0);
        let x0 = ((VW - (CHAR_COUNT as f32 * cw + (CHAR_COUNT as f32 - 1.0) * gap)) / 2.0).floor();

        if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
            self.char_sel = (self.char_sel + 1) % CHAR_COUNT;
        }
        if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
            self.char_sel = (self.char_sel + CHAR_COUNT - 1) % CHAR_COUNT;
        }

        // The selected hero turns slowly on the spot, walking in place.
        if self.preview.0 != self.char_sel {
            self.preview = (self.char_sel, Animator::new(self.char_sel), Stepper::new(anim::idle(self.char_sel)));
        }
        let walking = AnimInput { moving: vec2(1.0, 0.0), ..Default::default() };
        let dt = get_frame_time().min(0.05);
        let live = self.preview.1.update(self.char_sel, dt, &walking);
        let pose = self.preview.2.hold(dt, &live, false);

        for (i, hero) in CHARS.iter().enumerate() {
            let x = x0 + i as f32 * (cw + gap);
            let hover = in_rect(mouse, x, y, cw, ch);
            if hover && click {
                self.char_sel = i;
            }
            let selected = self.char_sel == i;
            let border = if selected {
                GOLD
            } else if hover {
                rgb(120, 126, 190)
            } else {
                rgb(18, 18, 30)
            };
            let fill = if selected {
                rgb(70, 76, 150)
            } else if hover {
                rgb(52, 56, 108)
            } else {
                rgb(40, 44, 88)
            };
            rect(x - 4.0, y - 4.0, cw + 8.0, ch + 8.0, border);
            rect(x, y, cw, ch, fill);
            rect(x, y, cw, 2.0, Color::from_rgba(255, 255, 255, 40));
            // ground patch under the hero
            rect(x + 12.0, y + 214.0, cw - 24.0, 6.0, Color::from_rgba(0, 0, 0, 60));

            let feet = vec2(x + cw / 2.0, y + 218.0);
            if selected {
                let yaw = (self.t * 0.8).sin() * 1.1 + 0.2;
                a.heroes.draw_live(i, &pose, yaw, feet, 2.0);
            } else {
                a.heroes.draw_still(i, feet, 2.0);
            }
            let name = hero.name;
            let (nsc, ny) = if name.len() <= 9 { (3.0, y + 232.0) } else { (2.0, y + 236.0) };
            text_center_at(name, x + cw / 2.0, ny, nsc, if selected { WHITE } else { rgb(200, 204, 236) });
        }

        let (bw, bh, by) = (250.0, 56.0, 442.0);
        let back = (VW / 2.0 - bw - 20.0, by);
        let start = (VW / 2.0 + 20.0, by);
        let back_hover = in_rect(mouse, back.0, back.1, bw, bh);
        let start_hover = in_rect(mouse, start.0, start.1, bw, bh);
        draw_button("BACK", back.0, back.1, bw, bh, 3.0, back_hover);
        draw_button("START GAME", start.0, start.1, bw, bh, 3.0, start_hover || true);

        let confirm = (start_hover && click) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space);
        let go_back = (back_hover && click) || is_key_pressed(KeyCode::Escape);

        if confirm {
            let data = SaveData {
                character: self.char_sel,
                x: RW / 2.0,
                y: RH / 2.0 + 80.0,
                facing: std::f32::consts::FRAC_PI_2,
                play_secs: 0.0,
                room: rooms::FOREST,
            };
            match save::store(self.slot, &data) {
                Ok(()) => {
                    self.slots[self.slot] = Some(data.clone());
                    self.start_slot(a, &data, self.slot);
                }
                Err(e) => {
                    eprintln!("could not create save: {e}");
                    self.say("SAVE FAILED");
                }
            }
        } else if go_back {
            self.sel = self.slot;
            self.scene = Scene::Slots;
        }
    }

    // ----- settings -----------------------------------------------------------

    fn open_settings(&mut self, from: Scene) {
        self.settings_from = from;
        self.settings = SettingsUi { row: 0, col: 0, capture: None };
        self.scene = Scene::Settings;
    }

    fn persist_options(&mut self) {
        if let Err(e) = self.options.store() {
            eprintln!("could not save options: {e}");
            self.say("COULD NOT SAVE OPTIONS");
        }
    }

    fn persist_controls(&mut self) {
        if let Err(e) = self.controls.store() {
            eprintln!("could not save controls: {e}");
            self.say("COULD NOT SAVE CONTROLS");
        }
    }

    fn settings_screen(&mut self, a: &Assets, mouse: Vec2, click: bool, dt: f32) {
        self.backdrop(a, 190);
        text_center("SETTINGS", 30.0, 5.0, GOLD);

        let (row_y0, row_h, box_w, box_h) = (74.0, 23.0, 150.0, 21.0);
        let map_y = row_y0 + ACTIONS.len() as f32 * row_h + 4.0;
        let box_x = [540.0, 700.0];
        let reset_rect = (VW / 2.0 - 320.0, 474.0, 300.0, 46.0);
        let back_rect = (VW / 2.0 + 20.0, 474.0, 300.0, 46.0);
        let moved = mouse_delta_position() != Vec2::ZERO;

        let mut start_capture: Option<(usize, usize)> = None;
        let mut reset = false;
        let mut go_back = false;
        let mut toggle_map = false;
        let mut toggle_help = false;
        let mut cycle_music = false;
        let help_y = map_y + row_h;
        let music_y = map_y + 2.0 * row_h;
        let mut clicked_something = false;

        // mouse
        for i in 0..ACTIONS.len() {
            let y = row_y0 + i as f32 * row_h;
            for (slot, &bx) in box_x.iter().enumerate() {
                if in_rect(mouse, bx, y, box_w, box_h) {
                    if moved && self.settings.capture.is_none() {
                        self.settings.row = i;
                        self.settings.col = slot;
                    }
                    if click {
                        start_capture = Some((i, slot));
                        clicked_something = true;
                    }
                }
            }
        }
        if in_rect(mouse, box_x[0], map_y, box_w, box_h) {
            if moved && self.settings.capture.is_none() {
                self.settings.row = ROW_MAP;
            }
            if click {
                toggle_map = true;
                clicked_something = true;
            }
        }
        if in_rect(mouse, box_x[0], help_y, box_w, box_h) {
            if moved && self.settings.capture.is_none() {
                self.settings.row = ROW_HELP;
            }
            if click {
                toggle_help = true;
                clicked_something = true;
            }
        }
        if in_rect(mouse, box_x[0], music_y, box_w, box_h) {
            if moved && self.settings.capture.is_none() {
                self.settings.row = ROW_MUSIC;
            }
            if click {
                cycle_music = true;
                clicked_something = true;
            }
        }
        for (row, r) in [(ROW_RESET, reset_rect), (ROW_BACK, back_rect)] {
            if in_rect(mouse, r.0, r.1, r.2, r.3) {
                if moved && self.settings.capture.is_none() {
                    self.settings.row = row;
                }
                if click {
                    clicked_something = true;
                    if row == ROW_RESET {
                        reset = true;
                    } else {
                        go_back = true;
                    }
                }
            }
        }

        // keyboard
        if let Some((row, slot, waited)) = self.settings.capture {
            let waited = waited + dt;
            self.settings.capture = Some((row, slot, waited));
            if click && !clicked_something {
                self.settings.capture = None; // click elsewhere cancels
            } else if waited > 0.12 {
                if is_key_pressed(KeyCode::Escape) {
                    self.settings.capture = None;
                } else if is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::Backspace) {
                    self.controls.rebind(ACTIONS[row], slot, None);
                    self.persist_controls();
                    self.settings.capture = None;
                } else if let Some(k) = get_last_key_pressed() {
                    if controls::is_bindable(k) {
                        let taken = self.controls.rebind(ACTIONS[row], slot, Some(k));
                        self.persist_controls();
                        if let Some(other) = taken {
                            self.say(&format!("TAKEN FROM {}", other.label()));
                        }
                        self.settings.capture = None;
                    } else {
                        self.say("THAT KEY CANNOT BE USED");
                    }
                }
            }
        } else {
            let last = ROW_BACK;
            if is_key_pressed(KeyCode::Down) {
                self.settings.row = (self.settings.row + 1) % (last + 1);
            }
            if is_key_pressed(KeyCode::Up) {
                self.settings.row = (self.settings.row + last) % (last + 1);
            }
            if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::Right) {
                if self.settings.row < ACTIONS.len() {
                    self.settings.col = (self.settings.col + 1) % SLOTS_PER_ACTION;
                } else if self.settings.row == ROW_MAP {
                    toggle_map = true;
                } else if self.settings.row == ROW_HELP {
                    toggle_help = true;
                } else if self.settings.row == ROW_MUSIC {
                    cycle_music = true;
                } else {
                    self.settings.row = if self.settings.row == ROW_RESET { ROW_BACK } else { ROW_RESET };
                }
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                match self.settings.row {
                    ROW_MAP => toggle_map = true,
                    ROW_HELP => toggle_help = true,
                    ROW_MUSIC => cycle_music = true,
                    ROW_RESET => reset = true,
                    ROW_BACK => go_back = true,
                    r => start_capture = Some((r, self.settings.col)),
                }
            }
            if (is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::Backspace))
                && self.settings.row < ACTIONS.len()
            {
                self.controls.rebind(ACTIONS[self.settings.row], self.settings.col, None);
                self.persist_controls();
            }
            if is_key_pressed(KeyCode::Escape) {
                go_back = true;
            }
        }

        if let Some((r, c)) = start_capture {
            self.settings.row = r;
            self.settings.col = c;
            self.settings.capture = Some((r, c, 0.0));
        }
        if toggle_map {
            self.options.world_map = !self.options.world_map;
            self.persist_options();
        }
        if toggle_help {
            self.options.help_text = !self.options.help_text;
            self.persist_options();
        }
        if cycle_music {
            self.options.music = self.options.next_music();
            self.persist_options();
        }
        if reset {
            self.controls = Controls::default();
            self.options = Options::default();
            self.persist_options();
            self.settings.capture = None;
            self.persist_controls();
            self.say("DEFAULTS RESTORED");
        }

        // drawing
        for (i, act) in ACTIONS.iter().enumerate() {
            let y = row_y0 + i as f32 * row_h;
            if i % 2 == 0 {
                rect(120.0, y - 2.0, 720.0, row_h - 1.0, Color::from_rgba(0, 0, 0, 80));
            }
            let row_sel = self.settings.row == i;
            text_shadow(act.label(), 150.0, y + 4.0, 2.0, if row_sel { WHITE } else { rgb(200, 204, 236) });
            for (slot, &bx) in box_x.iter().enumerate() {
                let selected = row_sel && self.settings.col == slot;
                let capturing = matches!(self.settings.capture, Some((r, s, _)) if r == i && s == slot);
                let border = if selected { GOLD } else { rgb(18, 18, 30) };
                let fill = if capturing {
                    rgb(150, 70, 70)
                } else if selected {
                    rgb(84, 90, 168)
                } else {
                    rgb(48, 52, 100)
                };
                rect(bx - 2.0, y - 2.0, box_w + 4.0, box_h + 4.0, border);
                rect(bx, y, box_w, box_h, fill);
                let (label, ink) = if capturing {
                    ("PRESS A KEY", WHITE)
                } else {
                    let l = self.controls.slot_label(*act, slot);
                    (l, if l == "---" { rgb(130, 136, 176) } else { rgb(232, 236, 255) })
                };
                let tx = (bx + (box_w - text_w(label, 2.0)) / 2.0).floor();
                text_shadow(label, tx, y + 4.0, 2.0, ink);
            }
        }

        // the switches
        for (row, y, label, on, note) in [
            (ROW_MAP, map_y, "SHOW WORLD MAP", self.options.world_map, "OPENS WITH THE MAP KEY ABOVE"),
            (ROW_HELP, help_y, "SHOW HELP TEXT", self.options.help_text, "THE KEY HINTS AT THE BOTTOM"),
        ] {
            let row_sel = self.settings.row == row;
            rect(120.0, y - 2.0, 720.0, row_h - 1.0, Color::from_rgba(0, 0, 0, 80));
            text_shadow(label, 150.0, y + 4.0, 2.0, if row_sel { WHITE } else { rgb(200, 204, 236) });
            let border = if row_sel { GOLD } else { rgb(18, 18, 30) };
            rect(box_x[0] - 2.0, y - 2.0, box_w + 4.0, box_h + 4.0, border);
            let fill = if on {
                rgb(54, 128, 84)
            } else if row_sel {
                rgb(84, 90, 168)
            } else {
                rgb(48, 52, 100)
            };
            rect(box_x[0], y, box_w, box_h, fill);
            let word = if on { "ON" } else { "OFF" };
            text_shadow(word, (box_x[0] + (box_w - text_w(word, 2.0)) / 2.0).floor(), y + 4.0, 2.0, rgb(232, 236, 255));
            text_shadow(note, box_x[1], y + 4.0, 1.0, rgb(150, 156, 196));
        }

        {
            let row_sel = self.settings.row == ROW_MUSIC;
            let y = music_y;
            rect(120.0, y - 2.0, 720.0, row_h - 1.0, Color::from_rgba(0, 0, 0, 80));
            text_shadow("MUSIC", 150.0, y + 4.0, 2.0, if row_sel { WHITE } else { rgb(200, 204, 236) });
            rect(box_x[0] - 2.0, y - 2.0, box_w + 4.0, box_h + 4.0, if row_sel { GOLD } else { rgb(18, 18, 30) });
            let fill = if self.options.music > 0 {
                rgb(54, 128, 84)
            } else if row_sel {
                rgb(84, 90, 168)
            } else {
                rgb(48, 52, 100)
            };
            rect(box_x[0], y, box_w, box_h, fill);
            let word = ["OFF", "LOW", "MEDIUM", "HIGH"][self.options.music.min(3) as usize];
            text_shadow(word, (box_x[0] + (box_w - text_w(word, 2.0)) / 2.0).floor(), y + 4.0, 2.0, rgb(232, 236, 255));
            text_shadow("CLICK TO CHANGE THE VOLUME", box_x[1], y + 4.0, 1.0, rgb(150, 156, 196));
        }

        let hint = if self.settings.capture.is_some() {
            "PRESS A KEY   DEL CLEARS   ESC CANCELS"
        } else {
            "CLICK A KEY BOX TO CHANGE IT   ESC GOES BACK"
        };
        text_center(hint, 432.0, 2.0, rgb(200, 204, 236));
        text_center("ESC ALWAYS PAUSES THE GAME", 452.0, 2.0, rgb(150, 156, 196));

        draw_button(
            "RESET DEFAULTS",
            reset_rect.0,
            reset_rect.1,
            reset_rect.2,
            reset_rect.3,
            3.0,
            self.settings.row == ROW_RESET,
        );
        draw_button("BACK", back_rect.0, back_rect.1, back_rect.2, back_rect.3, 3.0, self.settings.row == ROW_BACK);

        if go_back {
            self.scene = self.settings_from;
            self.sel = 1;
        }
    }

    // ----- gameplay ---------------------------------------------------------

    fn playing(&mut self, a: &Assets, mouse: Vec2, click: bool, dt: f32) {
        self.play_secs += dt;
        self.banner = (self.banner - dt).max(0.0);
        if self.door.is_some() {
            self.door_step(a, dt);
            return;
        }
        if self.inside.is_some() {
            self.indoors(a, mouse, click, dt);
            return;
        }
        let room = &a.rooms[self.room];
        // the room's animals wander while it is on screen
        if self.critters_room != Some(self.room) {
            self.critters = creatures::spawn_room(room);
            self.critters_room = Some(self.room);
        }
        let hero = self.player.pos / 2.0;
        for c in &mut self.critters {
            c.update(room, hero, dt);
        }
        let mut near_dock = None;
        let mut near_house = None;
        if self.voyage.is_some() {
            self.voyage_step(a, dt);
        } else if self.choice.is_none() {
            match &mut self.fade {
                None => {
                    self.player.update(dt, &self.controls, room);
                    // dust puffs while walking on ground (not on planks, and not in the air)
                    self.dust_clock += dt;
                    let moved = (self.player.pos - self.last_pos).length();
                    if moved > 0.5 && moved < 40.0 && !self.player.airborne && self.dust_clock > 0.13 {
                        let p = self.player.pos / 2.0;
                        if !room.decks.iter().any(|d| p.x >= d.x0 && p.x <= d.x1 && p.y >= d.y0 && p.y <= d.y1) {
                            self.dust.push((self.player.pos + vec2(0.0, -2.0), 0.0));
                        }
                        self.dust_clock = 0.0;
                    }
                    self.last_pos = self.player.pos;
                    // walking out through a gap in the border leads to the next room
                    if !self.player.airborne {
                        if let Some(i) = room.exit_at(self.player.pos) {
                            let e = &room.exits[i];
                            let (p, angle) = a.rooms[e.to].arrival(e.to_exit);
                            self.fade = Some(Fade { t: 0.0, to: e.to, pos: p * 2.0, angle, swapped: false });
                        }
                        near_dock = room
                            .docks
                            .iter()
                            .position(|d| (self.player.pos - vec2(d.stand.0, d.stand.1) * 2.0).length() < DOCK_REACH);
                        near_house = house_at(room, self.player.pos);
                    }
                }
                Some(f) => {
                    f.t += dt;
                    if f.t >= FADE && !f.swapped {
                        f.swapped = true;
                        self.room = f.to;
                        self.banner = BANNER_SECS;
                        let mut p = Player::new(self.player.character);
                        p.pos = f.pos;
                        p.facing = f.angle;
                        self.player = p;
                    }
                    if f.t >= 2.0 * FADE {
                        self.fade = None;
                    }
                }
            }
        }
        for d in &mut self.dust {
            d.1 += dt;
        }
        self.dust.retain(|d| d.1 < 0.5);
        self.scene(a);

        // the hero's status sits on translucent bars over the trees at the top and bottom
        rect(0.0, 0.0, VW, 28.0, Color::from_rgba(0, 0, 0, 120));
        rect(0.0, VH - 26.0, VW, 26.0, Color::from_rgba(0, 0, 0, 120));
        if self.banner > 0.0 {
            let k = (self.banner / 0.5).min(1.0).min((BANNER_SECS - self.banner) / 0.3 + 0.0).clamp(0.0, 1.0);
            let name = a.rooms[self.room].name;
            let w = text_w(name, 3.0) + 28.0;
            let x = ((VW - w) / 2.0).floor();
            rect(x, 40.0, w, 48.0, Color::from_rgba(10, 10, 24, (170.0 * k) as u8));
            let c = Color::new(GOLD.r, GOLD.g, GOLD.b, k);
            text_center(name, 48.0, 3.0, c);
            text_center(rooms::cluster(self.room), 72.0, 2.0, Color::new(0.8, 0.84, 0.95, k));
        }
        if let Some(v) = &self.voyage {
            let k = v.darkness();
            if k > 0.0 {
                rect(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, k));
            }
        }
        if let Some(f) = &self.fade {
            let k = if f.t < FADE { f.t / FADE } else { 1.0 - (f.t - FADE) / FADE };
            rect(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, k.clamp(0.0, 1.0)));
        }

        let who = format!(
            "SLOT {}  {}  {}",
            self.slot + 1,
            CHARS[self.player.character].name,
            save::fmt_time(self.play_secs)
        );
        text_shadow(&who, 16.0, 9.0, 2.0, rgb(240, 240, 240));
        if self.options.help_text {
            let k = &self.controls;
            let hint = format!(
                "{}/{}/{}/{} MOVE  {}/{} TURN  {} CROUCH  {} JUMP  {} ATTACK  {} PAUSE",
                k.hint(Action::Forward),
                k.hint(Action::StrafeLeft),
                k.hint(Action::Backward),
                k.hint(Action::StrafeRight),
                k.hint(Action::TurnLeft),
                k.hint(Action::TurnRight),
                k.hint(Action::Crouch),
                k.hint(Action::Jump),
                k.hint(Action::Attack),
                k.hint(Action::Pause),
            );
            let hsc = if text_w(&hint, 2.0) > VW - 40.0 { 1.0 } else { 2.0 };
            text_shadow(
                &hint,
                ((VW - text_w(&hint, hsc)) / 2.0).floor(),
                VH - 12.0 - 7.0 * hsc / 2.0 - 4.0,
                hsc,
                rgb(240, 240, 240),
            );
        }

        let (bx, by, bw, bh) = (VW - 136.0, 4.0, 124.0, 24.0);
        let hover = in_rect(mouse, bx, by, bw, bh);
        draw_button("PAUSE", bx, by, bw, bh, 2.0, hover);
        // the map is only offered when it has been switched on in the settings
        let map_rect = (VW - 272.0, 4.0, 124.0, 24.0);
        let map_hover = self.options.world_map && in_rect(mouse, map_rect.0, map_rect.1, map_rect.2, map_rect.3);
        if self.options.world_map {
            draw_button("MAP", map_rect.0, map_rect.1, map_rect.2, map_rect.3, 2.0, map_hover);
        }

        // the offer to board, and the menu of destinations
        let mut taken = false;
        if let Some(i) = near_dock {
            let label = format!("{} BOARD BOAT", self.controls.hint(Action::Use));
            let (px, py, pw, ph) = (VW / 2.0 - 130.0, VH - 92.0, 260.0, 32.0);
            let over = in_rect(mouse, px, py, pw, ph);
            draw_button(&label, px, py, pw, ph, 2.0, over);
            if (over && click) || self.controls.pressed(Action::Use) {
                taken = true;
                let d = &a.rooms[self.room].docks[i];
                if d.to.len() == 1 {
                    self.start_voyage(a, i, d.to[0]);
                } else {
                    self.choice = Some((i, 0));
                }
            }
        }
        if let (None, Some(pi)) = (near_dock, near_house) {
            let kind = a.rooms[self.room].props[pi].kind;
            let label = format!("{} ENTER {}", self.controls.hint(Action::Use), interior::label(kind));
            let (px, py, pw, ph) = (VW / 2.0 - 130.0, VH - 92.0, 260.0, 32.0);
            let over = in_rect(mouse, px, py, pw, ph);
            draw_button(&label, px, py, pw, ph, 2.0, over);
            if (over && click) || self.controls.pressed(Action::Use) {
                self.door = Some(DoorWalk { enter: true, pi, back: self.player.pos, t: 0.0, swapped: false });
                return;
            }
        }
        if let Some((i, mut sel)) = self.choice {
            let d = &a.rooms[self.room].docks[i];
            rect(0.0, 0.0, VW, VH, Color::from_rgba(0, 0, 20, 150));
            text_center("SAIL TO", 70.0, 6.0, GOLD);
            let mut names: Vec<&str> = d.to.iter().map(|t| a.rooms[t.0].name).collect();
            names.push("STAY HERE");
            let picked = menu(&names, 150.0, &mut sel, mouse, click);
            self.choice = Some((i, sel));
            if let Some(p) = picked {
                self.choice = None;
                if p < d.to.len() {
                    self.start_voyage(a, i, d.to[p]);
                }
            } else if is_key_pressed(KeyCode::Escape) {
                self.choice = None;
            }
            return;
        }
        if taken {
            return;
        }

        if self.options.world_map
            && self.voyage.is_none()
            && self.fade.is_none()
            && ((map_hover && click) || self.controls.pressed(Action::Map))
        {
            self.scene = Scene::Map;
            self.map_view = worldmap::View::Overview;
            return;
        }
        if (hover && click) || is_key_pressed(KeyCode::Escape) || self.controls.pressed(Action::Pause) {
            self.scene = Scene::Paused;
            self.sel = 0;
        }
    }

    /// Put the hero inside the building `pi` of the room, in its doorway.
    fn go_in(&mut self, a: &Assets, pi: usize, back: Vec2) {
        let room = &a.rooms[self.room];
        let p = &room.props[pi];
        let ins = interior::build(p.kind, p.v, room.theme, room.seed);
        let c = &ins.art;
        let tex = Texture2D::from_rgba8(c.w as u16, c.h as u16, &c.rgba_bytes());
        tex.set_filter(FilterMode::Nearest);
        let mut pl = Player::new(self.player.character);
        pl.pos = interior::doorway();
        pl.facing = world::Side::S.inward_angle();
        self.player = pl;
        self.inside = Some(Indoors { ins, tex, back, name: interior::label(p.kind), pi });
    }

    /// Where the hero is while he is stepping through the door of building `pi` (behind its front wall).
    fn door_spot(a: &Assets, room: usize, pi: usize, x: f32) -> Vec2 {
        vec2(x, (a.rooms[room].props[pi].y - 14.0) * 2.0)
    }

    /// One frame of a walk through a door: walk to it, fade out, swap the scene, fade in and walk on.
    fn door_step(&mut self, a: &Assets, dt: f32) {
        let Some(mut w) = self.door.take() else { return };
        w.t += dt;
        let mut done = false;
        match (w.enter, w.swapped) {
            (true, false) => {
                self.player.autowalk(dt, Self::door_spot(a, self.room, w.pi, w.back.x));
                if w.t >= DOOR_WALK + DOOR_FADE {
                    self.go_in(a, w.pi, w.back);
                    w.swapped = true;
                    w.t = 0.0;
                }
            }
            (true, true) => {
                let arrived = self.player.autowalk(dt, interior::start());
                done = arrived && w.t >= DOOR_FADE;
            }
            (false, false) => {
                self.player.autowalk(dt, interior::doorway());
                if w.t >= DOOR_WALK + DOOR_FADE {
                    self.inside = None;
                    let mut p = Player::new(self.player.character);
                    p.pos = Self::door_spot(a, self.room, w.pi, w.back.x);
                    p.facing = world::Side::N.inward_angle();
                    self.player = p;
                    w.swapped = true;
                    w.t = 0.0;
                }
            }
            (false, true) => {
                let arrived = self.player.autowalk(dt, w.back);
                self.last_pos = self.player.pos;
                done = arrived && w.t >= DOOR_FADE;
            }
        }
        self.scene(a);
        rect(0.0, 0.0, VW, 28.0, Color::from_rgba(0, 0, 0, 120));
        rect(0.0, VH - 26.0, VW, 26.0, Color::from_rgba(0, 0, 0, 120));
        let dark = if w.swapped { 1.0 - w.t / DOOR_FADE } else { (w.t - DOOR_WALK) / DOOR_FADE };
        rect(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, dark.clamp(0.0, 1.0)));
        if !done {
            self.door = Some(w);
        }
    }

    /// One frame inside a building: walk about, look at the furnishings, and leave by the door.
    fn indoors(&mut self, a: &Assets, mouse: Vec2, click: bool, dt: f32) {
        let Some(h) = &self.inside else { return };
        self.player.update(dt, &self.controls, &h.ins.room);
        let art = self.player.pos / 2.0;
        let at_door =
            art.x >= h.ins.door.x0 && art.x <= h.ins.door.x1 && art.y >= h.ins.door.y0 && art.y <= h.ins.door.y1;
        self.scene(a);
        rect(0.0, 0.0, VW, 28.0, Color::from_rgba(0, 0, 0, 120));
        rect(0.0, VH - 26.0, VW, 26.0, Color::from_rgba(0, 0, 0, 120));
        let who = format!(
            "SLOT {}  {}  {}",
            self.slot + 1,
            CHARS[self.player.character].name,
            save::fmt_time(self.play_secs)
        );
        text_shadow(&who, 16.0, 9.0, 2.0, rgb(240, 240, 240));
        let name = h.name;
        let mut leave = false;
        if at_door {
            let label = format!("{} LEAVE", self.controls.hint(Action::Use));
            let (px, py, pw, ph) = (VW / 2.0 - 130.0, VH - 92.0, 260.0, 32.0);
            let over = in_rect(mouse, px, py, pw, ph);
            draw_button(&label, px, py, pw, ph, 2.0, over);
            leave = (over && click) || self.controls.pressed(Action::Use);
        }
        text_center(name, 40.0, 3.0, GOLD);
        let (bx, by, bw, bh) = (VW - 136.0, 4.0, 124.0, 24.0);
        let hover = in_rect(mouse, bx, by, bw, bh);
        draw_button("PAUSE", bx, by, bw, bh, 2.0, hover);
        if leave {
            self.door = Some(DoorWalk { enter: false, pi: h.pi, back: h.back, t: 0.0, swapped: false });
        } else if (hover && click) || is_key_pressed(KeyCode::Escape) || self.controls.pressed(Action::Pause) {
            self.scene = Scene::Paused;
            self.sel = 0;
        }
    }

    /// The world map, over the frozen game. It is closed by the map key, Escape or a click on CLOSE.
    fn map_screen(&mut self, a: &Assets, mouse: Vec2, click: bool) {
        if !self.options.world_map {
            // switched off while open (it cannot be, but stay safe)
            self.scene = Scene::Playing;
            return;
        }
        self.scene(a);
        let hovered = worldmap::draw(&a.rooms, &a.world, self.room, self.map_view, self.t, mouse);
        let (x, y, w, h) = (VW - 136.0, 4.0, 124.0, 24.0);
        let hover = in_rect(mouse, x, y, w, h);
        draw_button("CLOSE", x, y, w, h, 2.0, hover);
        let inside = matches!(self.map_view, worldmap::View::Cluster(_));
        let back = (VW - 272.0, 4.0, 124.0, 24.0);
        let back_hover = inside && in_rect(mouse, back.0, back.1, back.2, back.3);
        if inside {
            draw_button("BACK", back.0, back.1, back.2, back.3, 2.0, back_hover);
        }
        let key = self.controls.hint(Action::Map);
        let hint = if inside { "ESC GOES BACK" } else { "ESC CLOSES THE MAP" };
        text_center(&format!("{key} OR {hint}"), 516.0, 2.0, rgb(150, 156, 196));
        if hover && click {
            self.scene = Scene::Playing;
        } else if let (worldmap::View::Overview, Some(i), true) = (self.map_view, hovered, click) {
            self.map_view = worldmap::View::Cluster(i);
        } else if (back_hover && click) || (inside && is_key_pressed(KeyCode::Escape)) {
            self.map_view = worldmap::View::Overview;
        } else if is_key_pressed(KeyCode::Escape) || self.controls.pressed(Action::Map) {
            self.scene = Scene::Playing;
        }
    }

    /// Begin a journey from dock `i` of the current room to `to`.
    fn start_voyage(&mut self, a: &Assets, i: usize, to: (usize, usize)) {
        let from = &a.rooms[self.room].docks[i];
        self.player.stand_still();
        // until the boat has sailed, a save puts the hero back on the pier they left
        let back = vec2(from.stand.0, from.stand.1) * 2.0;
        self.voyage = Some(Voyage::new(i, to, (self.room, back)));
    }

    /// One frame of a boat journey.
    fn voyage_step(&mut self, a: &Assets, dt: f32) {
        let Some(mut v) = self.voyage.take() else { return };
        v.t += dt;
        let room = &a.rooms[self.room];
        let d = &room.docks[v.dock];
        let out = vec2(d.out.0, d.out.1);
        let board = vec2(d.board.0, d.board.1);
        match v.stage {
            Stage::Embark => {
                if self.player.autowalk(dt, board * 2.0) {
                    v.stage = Stage::Sail;
                    v.t = 0.0;
                }
            }
            Stage::Sail | Stage::Arrive => {
                self.player.stand_still();
                self.player.facing =
                    out.y.atan2(out.x) + std::f32::consts::PI * (v.stage == Stage::Arrive) as i32 as f32;
                let at = board + out * v.offset() + vec2(0.0, voyage::bob(self.t + v.dock as f32 * 1.7));
                self.player.pos = at * 2.0;
                self.player.animate(dt);
                if v.stage == Stage::Sail && v.t >= voyage::SAIL_SECS {
                    // out of sight: the room changes and the boat comes in
                    let (room_to, dock_to) = v.to;
                    let dest = &a.rooms[room_to].docks[dock_to];
                    self.room = room_to;
                    self.banner = BANNER_SECS;
                    v.dock = dock_to;
                    v.stage = Stage::Arrive;
                    v.t = 0.0;
                    v.save_at = (room_to, vec2(dest.stand.0, dest.stand.1) * 2.0);
                } else if v.stage == Stage::Arrive && v.t >= voyage::ARRIVE_SECS {
                    v.stage = Stage::Disembark;
                    v.t = 0.0;
                }
            }
            Stage::Disembark => {
                if self.player.autowalk(dt, vec2(d.stand.0, d.stand.1) * 2.0) {
                    return; // the journey is over: the hero is on the pier and in control again
                }
            }
        }
        self.voyage = Some(v);
    }

    fn paused(&mut self, a: &Assets, mouse: Vec2, click: bool) -> bool {
        self.scene(a);
        rect(0.0, 0.0, VW, VH, Color::from_rgba(0, 0, 0, 150));
        text_center("PAUSED", 64.0, 8.0, GOLD);

        let resume_key = is_key_pressed(KeyCode::Escape) || self.controls.pressed(Action::Pause);
        match menu(&["RESUME", "SETTINGS", "SAVE GAME", "MAIN MENU", "CLOSE GAME"], 144.0, &mut self.sel, mouse, click)
        {
            Some(0) => self.scene = Scene::Playing,
            Some(1) => self.open_settings(Scene::Paused),
            Some(2) => {
                let ok = self.save_now();
                self.say(if ok { "GAME SAVED" } else { "SAVE FAILED" });
            }
            Some(3) => {
                if self.save_now() {
                    self.sel = 0;
                    self.scene = Scene::Title;
                } else {
                    self.say("SAVE FAILED");
                }
            }
            Some(4) => {
                if self.save_now() {
                    return true;
                }
                self.say("SAVE FAILED");
            }
            _ => {
                if resume_key {
                    self.scene = Scene::Playing;
                }
            }
        }
        false
    }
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
    app.music = music::Player::load().await;
    let mut fullscreen = false;

    loop {
        if is_key_pressed(KeyCode::F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }
        let dt = get_frame_time().min(0.05);
        // the rest of the world keeps arriving while the menus are open; the game itself waits for all of it
        let waiting = !baker.done() && matches!(app.scene, Scene::Playing | Scene::Paused | Scene::Map);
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
