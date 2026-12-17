//! Small things that move: smoke, fire, wind, falling leaves, mist and glints on the water (every animal is a
//! `creatures` critter).
//!
//! Everything here is a pure function of the time, so there is no state to save or update. It is drawn on
//! the art pixel grid (one art pixel is 2x2 render pixels) over the finished scene.

use crate::canvas::{hash, rnd};
use crate::props::Kind;
use crate::world::{AH, AW, Room, Theme};
use macroquad::prelude::*;

mod sky;
pub use sky::*;

/// A one-off effect placed by a room's builder (animals are `creatures`).
#[derive(Clone, Debug)]
pub enum Ambient {
    /// Low drifting mist over the whole room.
    Mist,
    /// A column of steam rising from (x, y).
    Steam { x: f32, y: f32 },
    /// A line of warriors performing a haka at (x, y), once in a while, between spells of standing quiet.
    Haka { x: f32, y: f32 },
    /// A night sky along the top edge with the northern lights rising over a far ridge.
    Aurora,
}

fn dot(x: f32, y: f32, w: f32, h: f32, c: Color) {
    draw_rectangle(x.round() * 2.0, y.round() * 2.0, w * 2.0, h * 2.0, c);
}

fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color::from_rgba(r, g, b, (a.clamp(0.0, 1.0) * 255.0) as u8)
}

/// The sky of a room that has one (the northern lights). It is drawn right after the ground, before the props and the
/// hero, so that trees, smoke and the hero are all in front of it and nothing walks under the lights.
pub fn draw_sky(room: &Room, t: f32) {
    for a in &room.ambient {
        if let Ambient::Aurora = a {
            let gap =
                room.exits.iter().find(|e| e.side == crate::world::Side::N).map_or((-1.0e4, -1.0e4), |e| (e.lo, e.hi));
            aurora(t, gap);
        }
    }
}

/// Draw every moving thing of a room at time `t` seconds.
pub fn draw(room: &Room, t: f32) {
    for p in &room.props {
        match p.kind {
            Kind::Bonfire => {
                fire(p.x, p.y - 4.0, 1.0, t, p.x as i32);
                smoke(p.x, p.y - 20.0, t, 5, [176, 172, 168], 0.85, p.x as i32);
            }
            Kind::Longhouse => {
                smoke(p.x + (p.v % 3) as f32 * 8.0 - 3.0, p.y - 94.0, t, 6, [214, 210, 204], 1.0, p.x as i32)
            }
            Kind::Smithy => {
                smoke(p.x + 28.0, p.y - 108.0, t, 7, [104, 100, 100], 1.0, p.x as i32);
                coals(p.x + 28.0, p.y - 12.0, 22.0, 10.0, t, p.y as i32);
            }
            Kind::Charcoal if p.v % 3 != 2 => smoke(p.x - 4.0, p.y - 34.0, t, 4, [150, 164, 178], 0.7, p.x as i32 + 1),
            Kind::Roundhouse => smoke(p.x, p.y - 76.0, t, 4, [214, 210, 204], 0.8, p.x as i32 + 3),
            Kind::Pharos => {
                let (dx, dy) = crate::marble_props::beacon_at(p.v);
                beacon(p.x + dx, p.y - dy, t)
            }
            Kind::ForumFountain if p.v % 4 == 0 => fountain(p.x, p.y - 80.0, t),
            Kind::Taberna if p.v % 3 == 1 => smoke(p.x + 46.0, p.y - 76.0, t, 4, [190, 186, 182], 0.7, p.x as i32 + 2),
            Kind::Bathhouse => {
                for (i, (dx, dy)) in crate::marble_props::bath_steam(p.v).iter().enumerate() {
                    smoke(p.x + dx, p.y + dy, t, 6, [244, 248, 252], 0.9, p.x as i32 + i as i32 * 5);
                }
            }
            Kind::Altar => {
                let (dx, dy) = [(8.0, 24.0), (0.0, 36.0), (1.0, 28.0)][(p.v % 3) as usize];
                fire(p.x + dx, p.y - dy, 0.8, t, p.x as i32);
                smoke(p.x + dx, p.y - dy - 6.0, t, 4, [176, 172, 168], 0.7, p.x as i32 + 3);
            }
            Kind::VineHouse if p.v % 3 != 1 => smoke(p.x, p.y - 62.0, t, 4, [200, 196, 190], 0.7, p.x as i32),
            Kind::MudHut if p.v % 3 == 0 => smoke(p.x - 14.0, p.y - 34.0, t, 4, [200, 196, 190], 0.6, p.x as i32),
            Kind::Rampart if p.v % 3 == 2 => fire(p.x + 7.0, p.y - 92.0, 0.4, t, p.x as i32),
            Kind::LampPillar if p.v % 3 < 2 => {
                // the lamps burn: a small flame in each of the top ring's niches
                let (z, xs): (f32, [f32; 3]) =
                    if p.v % 3 == 0 { (76.0, [-7.0, 0.0, 7.0]) } else { (92.0, [-4.6, 0.0, 4.6]) };
                for (i, x) in xs.into_iter().enumerate() {
                    fire(p.x + x - 3.0, p.y - z, 0.3, t, p.x as i32 + i as i32 * 7);
                }
            }
            Kind::CubeHouse if p.v % 3 == 1 => smoke(p.x + 38.0, p.y - 70.0, t, 4, [200, 196, 190], 0.7, p.x as i32),
            Kind::ToriiGate if room.in_water(p.x, p.y) => ripples(p.x, p.y, t),
            Kind::StoneLantern => fire(p.x - 3.0, p.y - [60.0, 36.0, 62.0][(p.v % 3) as usize], 0.25, t, p.x as i32),
            _ => {}
        }
    }
    for a in &room.ambient {
        match *a {
            Ambient::Mist => mist(t, room.seed),
            Ambient::Steam { x, y } => smoke(x, y, t, 7, [240, 246, 250], 0.85, (x + y) as i32),
            Ambient::Haka { x, y } => haka(x, y, t),
            Ambient::Aurora => {} // the sky is drawn first, by `draw_sky`, so everything stands in front of it
        }
    }
    match room.theme {
        Theme::Rime | Theme::Downs | Theme::Prairie => wind(t, room.seed, 16, [244, 248, 255]),
        Theme::Golden | Theme::TwinRivers => {
            wind(t, room.seed, 22, [238, 214, 160]);
        }
        Theme::Arctic => {
            leaves(t, room.seed, 46, &[[255, 255, 255], [226, 236, 250]]);
            wind(t, room.seed, 12, [240, 246, 255]);
        }
        Theme::Forest => leaves(t, room.seed, 16, &[[104, 160, 60], [186, 170, 64], [160, 104, 52], [84, 132, 70]]),
        Theme::Southern | Theme::Canyon | Theme::Cay | Theme::Lagoon => wind(t, room.seed, 10, [240, 200, 150]),
        Theme::Sunrise => leaves(t, room.seed, 22, &[[250, 190, 206], [244, 150, 180], [255, 226, 232]]),
        _ => {}
    }
    if !room.water.is_empty() {
        sparkles(room, t);
    }
    if room.theme != Theme::Forest {
        clouds(t, room.seed);
    }
}

/// Flames: a few tongues of fire that flicker about ten times a second, over a soft glow.
fn fire(x: f32, y: f32, size: f32, t: f32, seed: i32) {
    let tick = (t * 10.0) as i32;
    let glow = 0.16 + rnd(tick, seed, 1) * 0.06;
    dot(x - 17.0 * size, y - 3.0, 34.0 * size, 8.0 * size, rgba(255, 150, 50, glow));
    for k in -2..=2i32 {
        let h = (4.0 + rnd(tick + k * 7, seed + k, 5) * 7.0) * size * (1.0 - k.abs() as f32 * 0.16);
        let fx = x + k as f32 * 3.0 * size;
        dot(fx - 1.0, y - h, 3.0, h, rgba(214, 70, 28, 0.95));
        dot(fx - 1.0, y - h * 0.7, 2.0, h * 0.7, rgba(250, 150, 40, 0.95));
        dot(fx, y - h * 0.4, 1.0, h * 0.4, rgba(255, 232, 130, 0.95));
    }
}

/// A small camp fire the hero lit: flames and a column of smoke.
pub fn campfire(x: f32, y: f32, t: f32, seed: i32) {
    fire(x, y - 2.0, 0.8, t, seed);
    smoke(x, y - 14.0, t, 5, [176, 172, 168], 0.7, seed);
}

/// Thin smoke and a glowing ember over a drill that is about to catch; `k` is 0..1.
pub fn wisp(x: f32, y: f32, t: f32, k: f32) {
    smoke(x, y - 4.0, t, 3, [196, 192, 188], 0.2 + 0.6 * k, x as i32);
    let glow = 0.3 + 0.7 * k;
    dot(x - 1.0, y - 2.0, 3.0, 2.0, rgba(255, 140, 40, glow * (0.7 + 0.3 * (t * 20.0).sin())));
}

/// Glowing coals in a forge: the colour breathes and sparks jump off now and then.
fn coals(x: f32, y: f32, w: f32, h: f32, t: f32, seed: i32) {
    let tick = (t * 8.0) as i32;
    let k = 0.22 + rnd(tick, seed, 2) * 0.2;
    dot(x, y, w, h, rgba(255, 130, 40, k));
    for i in 0..3 {
        let life = (t * 0.9 + i as f32 * 0.37 + rnd(i, seed, 3)).fract();
        let sx = x + w * 0.5 + (rnd(i, seed, 4) - 0.5) * w * 0.9 + (life * 7.0).sin() * 2.0;
        dot(sx, y + 4.0 - life * 26.0, 1.0, 1.0, rgba(255, 210, 90, 1.0 - life));
    }
}

/// Puffs of smoke rising from (x, y): each grows, drifts downwind and fades.
fn smoke(x: f32, y: f32, t: f32, n: usize, col: [u8; 3], strength: f32, seed: i32) {
    for i in 0..n {
        let age = (t * 0.32 + i as f32 / n as f32 + rnd(i as i32, seed, 6) * 0.05).fract();
        let px = x + age * 18.0 + (age * 9.0 + i as f32 * 2.0).sin() * 2.5;
        let py = y - age * 34.0;
        let s = 3.0 + age * 7.0;
        let a = (1.0 - age).powf(0.6) * strength * (age * 5.0).min(1.0);
        dot(px - s / 2.0, py - s / 2.0, s.round(), s.round(), rgba(col[0], col[1], col[2], a * 0.95));
        // a lighter patch on the lit side keeps the puffs from looking like flat squares
        dot(px - s / 2.0, py - s / 2.0, (s * 0.55).round(), (s * 0.55).round(), rgba(255, 255, 255, a * 0.4));
    }
}

/// Streaks of wind blowing across the screen from the sea side, each a wavering line that fades in and out.
fn wind(t: f32, seed: u32, n: usize, col: [u8; 3]) {
    for i in 0..n as i32 {
        let h = |k: i32| rnd(i, k, seed);
        let speed = 55.0 + h(1) * 70.0;
        let span = AW as f32 + 120.0;
        let x = (t * speed + h(2) * span).rem_euclid(span) - 60.0;
        let life = (x + 60.0) / span;
        let fade = (life * 8.0).min(1.0).min((1.0 - life) * 8.0);
        let y = 70.0 + h(3) * (AH as f32 - 140.0) + (t * 0.8 + h(4) * 6.0).sin() * 5.0;
        let len = 14 + (h(5) * 14.0) as i32;
        let phase = h(6) * 6.0 + t * 3.0;
        for k in 0..len {
            let a = (k as f32 / len as f32) * fade * 0.9;
            dot(x + k as f32, y + (k as f32 * 0.35 + phase).sin() * 1.6, 1.0, 1.0, rgba(col[0], col[1], col[2], a));
        }
        // a curl at the head of the streak
        let head = x + len as f32;
        dot(
            head,
            y + (len as f32 * 0.35 + phase).sin() * 1.6 - 1.0,
            1.0,
            1.0,
            rgba(col[0], col[1], col[2], fade * 0.7),
        );
    }
}

/// Leaves drifting down through the forest.
fn leaves(t: f32, seed: u32, n: usize, cols: &[[u8; 3]]) {
    for i in 0..n as i32 {
        let h = |k: i32| rnd(i, k, seed);
        let fall = 14.0 + h(1) * 12.0;
        let y = (t * fall + h(2) * AH as f32).rem_euclid(AH as f32 + 20.0) - 10.0;
        let x = (h(3) * AW as f32 + (t * 0.8 + h(4) * 6.0).sin() * 16.0 + t * 6.0).rem_euclid(AW as f32);
        let c = cols[(hash(i, 9, seed) as usize) % cols.len()];
        let flip = ((t * 2.0 + h(5) * 5.0).sin() > 0.0) as i32 as f32;
        dot(x, y, 2.0, 1.0, rgba(c[0], c[1], c[2], 0.9));
        dot(x + flip, y + 1.0, 1.0, 1.0, rgba(c[0] / 2, c[1] / 2, c[2] / 2, 0.8));
    }
}

/// The lamp of a lighthouse: a slow pulse of light with a ring of rays.
fn beacon(x: f32, y: f32, t: f32) {
    let k = 0.5 + 0.5 * (t * 1.6).sin();
    dot(x - 14.0, y - 5.0, 28.0, 10.0, rgba(255, 236, 150, 0.10 + 0.14 * k));
    dot(x - 22.0, y - 1.0, 44.0, 2.0, rgba(255, 240, 170, 0.15 + 0.3 * k));
    dot(x - 2.0, y - 14.0, 4.0, 28.0, rgba(255, 240, 170, 0.10 + 0.2 * k));
}

/// Drops thrown up by a fountain and falling back into the basin.
fn fountain(x: f32, y: f32, t: f32) {
    for i in 0..7 {
        let life = (t * 1.1 + i as f32 / 7.0).fract();
        let dir = (i as f32 - 3.0) / 3.0;
        let px = x + dir * life * 14.0;
        let py = y - (life * (1.0 - life)) * 52.0 + life * 10.0;
        dot(px, py, 1.0, 2.0, rgba(214, 240, 255, 1.0 - life * 0.5));
    }
}

/// Six warriors in a row. Every fourteen seconds they break from quiet standing into a haka: knees bent, stamping, arms
/// thrown out and up in turn, tongues out, with dust at their feet.
fn haka(x: f32, y: f32, t: f32) {
    let ph = (t / 14.0).fract();
    let act = (0.55..0.93).contains(&ph);
    let skin = rgba(172, 114, 80, 1.0);
    for i in 0..6 {
        let wx = x + i as f32 * 16.0 - 40.0;
        let beat = (t * 5.0 + i as f32 * 0.15).sin();
        let bob = if act { -beat.abs() * 3.0 } else { (t * 1.2 + i as f32).sin() * 0.4 };
        let spread = if act { 2.0 } else { 0.0 };
        dot(wx - 3.0 - spread, y - 6.0, 2.0, 6.0, skin);
        dot(wx + 2.0 + spread, y - 6.0, 2.0, 6.0, skin);
        for s in 0..7 {
            let c = if s % 2 == 0 { rgba(196, 158, 78, 1.0) } else { rgba(150, 108, 52, 1.0) };
            dot(wx - 3.0 + s as f32, y - 10.0 + bob, 1.0, 5.0, c);
        }
        dot(wx - 3.0, y - 17.0 + bob, 7.0, 7.0, skin);
        dot(wx - 3.0, y - 12.0 + bob, 7.0, 1.0, rgba(170, 40, 32, 1.0));
        dot(wx - 2.0, y - 22.0 + bob, 5.0, 5.0, skin);
        dot(wx - 2.0, y - 23.0 + bob, 5.0, 2.0, rgba(28, 22, 20, 1.0));
        if act {
            dot(wx, y - 18.0 + bob, 1.0, 1.0, rgba(214, 56, 56, 1.0));
            let left = (t * 5.0 + i as f32).sin() > 0.0;
            if left {
                dot(wx - 6.0, y - 26.0 + bob, 2.0, 8.0, skin);
                dot(wx + 4.0, y - 17.0 + bob, 6.0, 2.0, skin);
            } else {
                dot(wx + 4.0, y - 26.0 + bob, 2.0, 8.0, skin);
                dot(wx - 9.0, y - 17.0 + bob, 6.0, 2.0, skin);
            }
            if beat > 0.9 {
                dot(wx - 6.0, y - 1.0, 4.0, 2.0, rgba(214, 190, 150, 0.6));
                dot(wx + 3.0, y - 1.0, 4.0, 2.0, rgba(214, 190, 150, 0.6));
            }
        } else {
            dot(wx - 5.0, y - 17.0 + bob, 2.0, 7.0, skin);
            dot(wx + 4.0, y - 17.0 + bob, 2.0, 7.0, skin);
        }
    }
}

/// Slow rings spreading from the feet of a gate standing in the tide.
fn ripples(px: f32, py: f32, t: f32) {
    for foot in [-26.0_f32, 26.0] {
        for k in 0..2 {
            let age = (t * 0.35 + k as f32 * 0.5 + foot * 0.01).fract();
            let (rx, ry) = (4.0 + age * 16.0, 2.0 + age * 6.0);
            let a = (1.0 - age) * 0.7;
            for s in 0..16 {
                let ang = s as f32 / 16.0 * std::f32::consts::TAU;
                dot(px + foot + ang.cos() * rx, py - 1.0 + ang.sin() * ry, 1.0, 1.0, rgba(236, 248, 255, a));
            }
        }
    }
}

/// Glints that wink on the water: each spot lights for a moment, then moves elsewhere.
fn sparkles(room: &Room, t: f32) {
    for i in 0..70i32 {
        let period = 2.4 + rnd(i, 1, room.seed) * 2.6;
        let cycle = (t / period + rnd(i, 2, room.seed)) as i32;
        let life = (t / period + rnd(i, 2, room.seed)).fract();
        let (x, y) = (rnd(i, cycle, room.seed ^ 0x77) * AW as f32, rnd(i, cycle + 99, room.seed ^ 0x78) * AH as f32);
        if life > 0.35 || !room.in_water(x, y) {
            continue;
        }
        let k = (life / 0.35 * std::f32::consts::PI).sin();
        let a = rgba(255, 255, 255, 0.85 * k);
        dot(x - 1.0, y, 3.0, 1.0, a);
        dot(x, y - 1.0, 1.0, 3.0, a);
    }
}
