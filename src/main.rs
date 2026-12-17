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
mod bits;
mod bones;
mod broad_props;
mod butcher;
mod canvas;
mod carcass;
mod celestial_props;
mod characters;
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
mod golden_props;
mod heights;
mod heights_props;
mod heroes;
mod hollows;
mod hollows_props;
mod interior;
mod kit;
mod long_cloud_props;
mod look;
mod lotus;
mod lotus_props;
mod marble;
mod marble_props;
mod music;
mod olive;
mod olive_props;
mod options;
mod paint;
mod player;
mod southern_props;
mod sunrise_props;
mod twin_rivers_props;
mod vine_props;
use player::*;
mod progress;
use progress::{Count, Flag};
mod props;
mod regions;
mod rig;
mod rimelands;
mod rimelands_props;
mod rooms;
mod save;
mod shadows;
mod sticks;
mod voyage;
mod world;
mod worldmap;

use anim::{AnimInput, Animator, Stepper};
use characters::{ARTHUR, CHARS, Heroes, PLAYABLE};
use combat::Missile;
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

const GOLD: Color = Color::new(0.957, 0.831, 0.282, 1.0);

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

/// What is painted once and drawn every frame: the figures, the rooms, the animals and the dragon.
struct Assets {
    heroes: Heroes,
    world: WorldGfx,
    rooms: std::sync::Arc<Vec<Room>>,
    critters: creatures::Gfx,
    dragon: app::dragon::Gfx,
}

struct App {
    // ----- screens and settings
    scene: Scene,
    /// The selected row of the menu showing, the slot being played and what the slots hold.
    sel: usize,
    slot: usize,
    slots: [Option<SaveData>; SLOTS],
    /// The figure and the map choice on the new-world screen, and the figure walking in its preview.
    char_sel: usize,
    new_map: bool,
    preview: (usize, Animator, Stepper),
    controls: Controls,
    options: Options,
    settings: SettingsUi,
    settings_from: Scene,
    music: music::Player,
    /// Seconds since the game started (for animation), and a message shown for a moment (text, seconds left).
    t: f32,
    toast: Option<(String, f32)>,
    /// The last progress written to the slot.
    saved_mark: Option<u64>,

    // ----- the world being played
    /// The world has the full map: every room shown and travel by the map (otherwise the map fills as the hero explores).
    map_on: bool,
    /// The level of the world map that is showing.
    map_view: worldmap::View,
    play_secs: f32,
    room: usize,
    /// Everything learned and done, the names heard and the ways seen: what a save keeps.
    pr: progress::Progress,
    /// What is being said, and the question or hand-over on it.
    talk: app::talk::Talk,
    /// The life of the room the hero is in.
    here: app::here::Here,
    /// The state of the teachers' tasks that is not saved.
    tasks: app::tasks::Tasks,
    /// The old druid (made when the hero first comes into his room) and the room he is in.
    druid: Option<druid::Druid>,
    druid_room: usize,
    /// The hero's horse, drawn as an animal.
    horse_crit: Option<creatures::Critter>,
    /// Seconds into the opening of a new world (black screen, two lines, then the fade to Arthur lying on the ground).
    intro: Option<f32>,
    /// The fade between rooms, and seconds left of the room's name shown on entering.
    fade: Option<Fade>,
    banner: f32,
    /// A boat journey in progress, and the destination menu of a dock with several routes (dock, selected row).
    voyage: Option<Voyage>,
    choice: Option<(usize, usize)>,
    /// The building the hero is inside, and a walk through a door in progress.
    inside: Option<Indoors>,
    door: Option<DoorWalk>,

    // ----- the hero
    player: Player,
    /// Hearts, seconds towards the next heart, seconds of safety after a blow, and the hearts last frame (a blow kills
    /// the flower he carries).
    hp: i32,
    regen: f32,
    invuln: f32,
    last_hp: i32,
    /// Puffs of dust kicked up by his feet (position in render pixels, age in seconds), where he stood last frame and
    /// seconds since the last puff.
    dust: Vec<(Vec2, f32)>,
    last_pos: Vec2,
    dust_clock: f32,
    /// Seconds he has lain fallen, and seconds left of getting up after a respawn.
    fall_t: f32,
    rise: f32,
    /// The dead animal on his shoulders (it goes with him from room to room), and one being lifted or set down.
    carried: Option<creatures::Critter>,
    lift_anim: Option<LiftAnim>,
    /// Seconds the grab key has been held, and the carcass being butchered (index, seconds of work).
    grab_hold: f32,
    butcher: Option<(usize, f32)>,
    /// He holds a branch, is pulling one off a tree (seconds), or works a fire drill over one on the ground (index,
    /// seconds).
    stick: bool,
    pull: Option<f32>,
    lighting: Option<(usize, f32)>,
    /// Kneeling to plant the heron flower (seconds).
    planting: Option<f32>,
    /// Where he sits down for the flute lesson (render pixels), and whether he is playing the flute this frame.
    sit_spot: Option<Vec2>,
    want_flute: bool,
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
            carried: None,
            lift_anim: None,
            fall_t: 0.0,
            rise: 0.0,
            sit_spot: None,
            druid: None,
            druid_room: 0,
            grab_hold: 0.0,
            intro: None,
            stick: false,
            planting: None,
            last_hp: HERO_HP,
            pull: None,
            lighting: None,
            pr: Default::default(),
            talk: Default::default(),
            here: Default::default(),
            tasks: Default::default(),
            horse_crit: None,
            saved_mark: None,
            butcher: None,
            want_flute: false,
            hp: HERO_HP,
            regen: 0.0,
            invuln: 0.0,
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

    fn say(&mut self, msg: &str) {
        self.toast = Some((msg.to_owned(), 2.0));
    }

    /// One frame of logic and drawing. Returns true when the game should exit.
    fn frame(&mut self, a: &Assets, mouse: Vec2, click: bool, dt: f32) -> bool {
        self.t += dt;
        // menus play the first room's tune; in the world each cluster plays its own
        let in_world = matches!(self.scene, Scene::Playing | Scene::Paused | Scene::Fallen | Scene::Map);
        let want = Some(rooms::cluster(if in_world { self.room } else { rooms::FOREST }).track);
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
    let mut assets =
        Assets { heroes, world, rooms, critters: creatures::Gfx::bake(), dragon: app::dragon::Gfx::bake() };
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
