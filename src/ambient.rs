//! Small things that move: smoke, fire, wind, falling leaves, gulls and the like (wandering animals live in `creatures`).
//!
//! Everything here is a pure function of the time, so there is no state to save or update. It is drawn on
//! the art pixel grid (one art pixel is 2x2 render pixels) over the finished scene.

use crate::canvas::{hash, rnd};
use crate::props::Kind;
use crate::world::{AH, AW, Room, Theme, Water};
use macroquad::prelude::*;

/// A one-off creature or effect placed by a room's builder.
#[derive(Clone, Debug)]
pub enum Ambient {
    /// Koi circling in a pond centred on (cx, cy).
    Koi { cx: f32, cy: f32, rx: f32, ry: f32, n: usize },
    /// Low drifting mist over the whole room.
    Mist,
    /// A column of steam rising from (x, y).
    Steam { x: f32, y: f32 },
    /// Reef fish circling a point just outside an ellipse (an island's shore).
    School { cx: f32, cy: f32, rx: f32, ry: f32, n: usize },
    /// Dolphins swimming round an island, now and then leaping clear of the water.
    Dolphins { cx: f32, cy: f32, rx: f32, ry: f32, n: usize },
    /// Galahs flying circuits over a billabong centred on (cx, cy), and egrets wading at its edge.
    Birds { cx: f32, cy: f32, rx: f32, ry: f32, n: usize },
    /// Macaws crossing the room in flocks of two or more, high over the trees.
    Macaws { n: usize },
    /// A line of warriors performing a haka at (x, y), once in a while, between spells of standing quiet.
    Haka { x: f32, y: f32 },
    /// A night sky along the top edge with the northern lights rising over a far ridge.
    Aurora,
    /// A kangaroo hopping to and fro about (x, y) within `range` art pixels.
    Roo { x: f32, y: f32, range: f32 },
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
            Kind::Lighthouse => beacon(p.x, p.y - 118.0, t),
            Kind::Pharos => {
                let (dx, dy) = crate::marble_props::beacon_at(p.v);
                beacon(p.x + dx, p.y - dy, t)
            }
            Kind::ForumFountain if p.v % 4 == 0 => fountain(p.x, p.y - 80.0, t),
            Kind::Taberna if p.v % 3 == 1 => smoke(p.x + 46.0, p.y - 76.0, t, 4, [190, 186, 182], 0.7, p.x as i32 + 2),
            Kind::Fountain => fountain(p.x, p.y - 42.0, t),
            Kind::Bathhouse => {
                for (i, (dx, dy)) in crate::marble_props::bath_steam(p.v).iter().enumerate() {
                    smoke(p.x + dx, p.y + dy, t, 6, [244, 248, 252], 0.9, p.x as i32 + i as i32 * 5);
                }
            }
            Kind::Flags => flutter(p.x, p.y, t),
            Kind::Torii if room.in_water(p.x, p.y) => ripples(p.x, p.y, t),
            Kind::Cauldron => smoke(p.x, p.y - 34.0, t, 4, [190, 236, 160], 0.8, p.x as i32),
            _ => {}
        }
    }
    for a in &room.ambient {
        match *a {
            Ambient::Koi { cx, cy, rx, ry, n } => koi(cx, cy, rx, ry, n, t),
            Ambient::Mist => mist(t, room.seed),
            Ambient::Steam { x, y } => smoke(x, y, t, 7, [240, 246, 250], 0.85, (x + y) as i32),
            Ambient::School { cx, cy, rx, ry, n } => school(cx, cy, rx, ry, n, t),
            Ambient::Dolphins { cx, cy, rx, ry, n } => dolphins(cx, cy, rx, ry, n, t),
            Ambient::Birds { cx, cy, rx, ry, n } => birds(cx, cy, rx, ry, n, t),
            Ambient::Macaws { n } => macaws(n, t, room.seed),
            Ambient::Haka { x, y } => haka(x, y, t),
            Ambient::Aurora => {} // the sky is drawn first, by `draw_sky`, so everything stands in front of it
            Ambient::Roo { x, y, range } => roo(x, y, range, t, (x + y) as i32),
        }
    }
    match room.theme {
        Theme::Viking | Theme::Downs => wind(t, room.seed, 16, [244, 248, 255]),
        Theme::Egypt => {
            wind(t, room.seed, 22, [238, 214, 160]);
            soar(t, room.seed);
        }
        Theme::Himalaya => soar(t, room.seed),
        Theme::Arctic => {
            leaves(t, room.seed, 46, &[[255, 255, 255], [226, 236, 250]]);
            wind(t, room.seed, 12, [240, 246, 255]);
        }
        Theme::Forest => leaves(t, room.seed, 16, &[[104, 160, 60], [186, 170, 64], [160, 104, 52], [84, 132, 70]]),
        Theme::Outback | Theme::Cay => wind(t, room.seed, 10, [240, 200, 150]),
        Theme::Japan => leaves(t, room.seed, 22, &[[250, 190, 206], [244, 150, 180], [255, 226, 232]]),
        _ => {}
    }
    for w in &room.water {
        gulls(w, t, room.seed);
    }
    if !room.water.is_empty() {
        sparkles(room, t);
    }
    match room.theme {
        Theme::Forest => fireflies(t, room.seed),
        Theme::Downs | Theme::Marble | Theme::Greece | Theme::Lotus | Theme::China | Theme::Japan | Theme::Viking => {
            butterflies(room, t)
        }
        _ => {}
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

/// Gulls wheeling over the water, wings beating.
fn gulls(w: &Water, t: f32, seed: u32) {
    let (cx, cy, rx, ry) = match *w {
        Water::Sea { edge } => (edge * 0.45, 250.0, edge * 0.4, 170.0),
        Water::NorthSea { edge } => (480.0, edge * 0.5, 380.0, edge * 0.3),
        Water::Island { cx, cy, .. } => (cx, cy, 440.0, 240.0),
        Water::SouthSea { edge } => (480.0, AH as f32 - edge * 0.45, 380.0, edge * 0.3),
        Water::EastSea { edge } => (AW as f32 - edge * 0.45, 250.0, edge * 0.4, 170.0),
        Water::Pond { .. } => return,
    };
    for i in 0..3 {
        let sp = 0.16 + rnd(i, 1, seed) * 0.1;
        let a = t * sp + i as f32 * 2.1;
        let (x, y) = (cx + a.cos() * rx, cy + (a * 1.3).sin() * ry);
        let up = ((t * 4.0 + i as f32 * 1.3).sin() > 0.0) as i32 as f32;
        let c = rgba(246, 248, 252, 1.0);
        let d = rgba(120, 130, 150, 1.0);
        // body and two wings, up or down
        dot(x - 1.0, y, 3.0, 1.0, c);
        dot(x - 4.0, y - 1.0 + up * 2.0, 3.0, 1.0, c);
        dot(x + 2.0, y - 1.0 + up * 2.0, 3.0, 1.0, c);
        dot(x - 5.0, y - 2.0 + up * 4.0, 1.0, 1.0, d);
        dot(x + 5.0, y - 2.0 + up * 4.0, 1.0, 1.0, d);
        // its shadow on the water
        dot(x - 1.0, y + 14.0, 3.0, 1.0, rgba(10, 30, 60, 0.25));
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

/// Two kites riding the warm air in wide, slow circles, wings spread and still.
fn soar(t: f32, seed: u32) {
    for i in 0..2 {
        let a = t * (0.12 + rnd(i, 1, seed) * 0.05) + i as f32 * 3.4;
        let (x, y) = (480.0 + a.cos() * 340.0, 200.0 + (a * 1.2).sin() * 120.0);
        let c = rgba(46, 38, 34, 0.95);
        dot(x - 1.0, y, 3.0, 2.0, c);
        dot(x - 8.0, y - 1.0, 7.0, 1.0, c);
        dot(x + 2.0, y - 1.0, 7.0, 1.0, c);
        dot(x - 11.0, y, 3.0, 1.0, c);
        dot(x + 8.0, y, 3.0, 1.0, c);
        dot(x - 1.0, y + 2.0, 3.0, 2.0, c);
        dot(x - 1.0, y + 22.0, 5.0, 1.0, rgba(40, 30, 20, 0.18));
    }
}

/// Koi swimming in slow circles: each fish is a short chain of dots that follows its own head, so the body
/// bends and the tail trails behind.
fn koi(cx: f32, cy: f32, rx: f32, ry: f32, n: usize, t: f32) {
    let pats: [[[u8; 3]; 3]; 4] = [
        [[244, 120, 40], [250, 250, 244], [244, 120, 40]],
        [[250, 250, 244], [230, 60, 40], [250, 250, 244]],
        [[236, 70, 44], [236, 70, 44], [250, 190, 60]],
        [[30, 30, 36], [250, 250, 244], [244, 120, 40]],
    ];
    for i in 0..n {
        let speed = 0.35 + (i % 3) as f32 * 0.12;
        let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
        let (ex, ey) = (rx * (0.45 + (i % 3) as f32 * 0.2), ry * (0.45 + ((i + 1) % 3) as f32 * 0.2));
        let spot = |tt: f32| {
            let a = tt * speed * dir + i as f32 * 2.3;
            (cx + a.cos() * ex + (a * 2.3).sin() * 6.0, cy + a.sin() * ey)
        };
        let pat = &pats[i % 4];
        for k in 0..6 {
            let (x, y) = spot(t - k as f32 * 0.16 / speed.max(0.1));
            let wag = ((t * 5.0 - k as f32 * 0.9).sin()) * 1.2 * (k as f32 / 5.0);
            let c = pat[(k / 2).min(2)];
            let w = if k < 3 { 3.0 } else { 2.0 };
            dot(x - w / 2.0, y - 1.0 + wag, w, 2.0, rgba(c[0], c[1], c[2], 0.95));
        }
        // a soft ring where the fish just passed
        let (hx, hy) = spot(t);
        let r = (t * 0.9 + i as f32 * 0.37).fract();
        dot(hx - r * 8.0, hy, r * 16.0, 1.0, rgba(236, 248, 255, (1.0 - r) * 0.25));
    }
}

/// Banks of mist sliding slowly across the room.
fn mist(t: f32, seed: u32) {
    for i in 0..9 {
        let h = |k: i32| rnd(i, k, seed);
        let w = 200.0 + h(1) * 220.0;
        let x = (t * (4.0 + h(2) * 5.0) + h(3) * (AW as f32 + w)).rem_euclid(AW as f32 + w) - w;
        let y = 60.0 + h(4) * 420.0 + (t * 0.2 + h(5) * 6.0).sin() * 8.0;
        for k in 0..4 {
            let a = 0.07 - k as f32 * 0.014;
            dot(
                x + k as f32 * 14.0,
                y + k as f32 * 3.0,
                w - k as f32 * 28.0,
                22.0 - k as f32 * 4.0,
                rgba(236, 244, 250, a),
            );
        }
    }
}

/// Bright reef fish in loose rings around an island: yellow, blue and orange, each a short body of dots.
fn school(cx: f32, cy: f32, rx: f32, ry: f32, n: usize, t: f32) {
    let pats: [[[u8; 3]; 3]; 4] = [
        [[252, 214, 40], [252, 214, 40], [60, 60, 70]],
        [[40, 120, 230], [40, 120, 230], [250, 220, 60]],
        [[250, 130, 40], [250, 250, 244], [250, 130, 40]],
        [[200, 90, 220], [250, 160, 230], [200, 90, 220]],
    ];
    for i in 0..n {
        let speed = 0.28 + (i % 4) as f32 * 0.09;
        let dir = if i % 3 == 0 { -1.0 } else { 1.0 };
        let k = 1.0 + (i % 3) as f32 * 0.06;
        let spot = |tt: f32| {
            let a = tt * speed * dir + i as f32 * 1.7;
            (cx + a.cos() * rx * k, cy + a.sin() * ry * k + (a * 3.1).sin() * 3.0)
        };
        let pat = &pats[i % 4];
        for j in 0..4 {
            let (x, y) = spot(t - j as f32 * 0.2 / speed.max(0.1));
            let wag = (t * 7.0 - j as f32 * 1.1).sin() * 0.8;
            let c = pat[j.min(2)];
            dot(x - 1.0, y - 1.0 + wag, 2.0, 2.0, rgba(c[0], c[1], c[2], 0.95));
        }
    }
}

/// Dolphins on a ring of sea: each swims on, showing a fin, and every few seconds arcs out of the water
/// with a ring of splash where it leaves and lands.
fn dolphins(cx: f32, cy: f32, rx: f32, ry: f32, n: usize, t: f32) {
    for i in 0..n {
        let speed = 0.16 + i as f32 * 0.03;
        let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
        let at = |tt: f32| {
            let a = tt * speed * dir + i as f32 * std::f32::consts::PI * 2.0 / n as f32;
            (cx + a.cos() * rx, cy + a.sin() * ry)
        };
        let period = 7.0 + i as f32;
        let jump = 1.3;
        let rise = |tt: f32| {
            let u = (tt + i as f32 * 2.3).rem_euclid(period) / jump;
            if u < 1.0 { (u * std::f32::consts::PI).sin() * 22.0 } else { 0.0 }
        };
        for j in 0..7 {
            let tt = t - j as f32 * 0.07;
            let (x, y) = at(tt);
            let h = rise(tt);
            let c = if j == 0 { rgba(70, 96, 128, 1.0) } else { rgba(104, 136, 168, 1.0) };
            if h > 0.5 {
                dot(x - 2.0, y - h - 2.0, 4.0, 3.0, c);
                dot(x - 1.0, y - h + 1.0, 2.0, 1.0, rgba(236, 240, 244, 0.9));
            } else if j < 2 {
                dot(x - 1.0, y - 3.0, 2.0, 3.0, rgba(86, 116, 148, 0.95));
            }
        }
        // splash rings where it leaves and where it lands
        let u = (t + i as f32 * 2.3).rem_euclid(period) / jump;
        for off in [0.0_f32, 1.0] {
            let age = u - off;
            if (0.0..0.5).contains(&age) {
                let (x, y) = at(t - age * jump);
                let r = 2.0 + age * 18.0;
                for s in 0..12 {
                    let a = s as f32 / 12.0 * std::f32::consts::TAU;
                    dot(
                        x + a.cos() * r,
                        y + a.sin() * r * 0.45,
                        1.0,
                        1.0,
                        rgba(240, 248, 255, 0.8 * (1.0 - age * 2.0)),
                    );
                }
            }
        }
    }
}

/// Galahs (pink and grey) circling over a billabong with a flapping wing beat, and a few egrets standing at its edge.
fn birds(cx: f32, cy: f32, rx: f32, ry: f32, n: usize, t: f32) {
    for i in 0..n {
        let a = t * (0.34 + 0.035 * i as f32) + i as f32 * std::f32::consts::TAU / n as f32;
        let (x, y) = (cx + a.cos() * rx * 1.25, cy - 40.0 + a.sin() * ry * 1.1 + (t * 1.7 + i as f32).sin() * 3.0);
        let face = if a.sin() > 0.0 { -1.0 } else { 1.0 };
        let flap = (t * 9.0 + i as f32 * 1.3).sin();
        dot(x - 2.0, y, 5.0, 2.0, rgba(232, 122, 152, 1.0));
        dot(x - 2.0, y - 1.0, 5.0, 1.0, rgba(150, 150, 162, 1.0));
        dot(x + face * 3.0, y - 1.0, 2.0, 2.0, rgba(236, 226, 228, 1.0));
        dot(x - face * 4.0, y, 2.0, 1.0, rgba(150, 150, 162, 1.0));
        dot(x - 1.0, y - 3.0 - flap * 2.0, 1.0, 3.0, rgba(168, 168, 180, 1.0));
        dot(x + 1.0, y - 3.0 - flap * 2.0, 1.0, 3.0, rgba(168, 168, 180, 1.0));
        dot(x - 2.0, y + 36.0, 5.0, 1.0, rgba(20, 16, 12, 0.16));
    }
    for k in 0..3 {
        let x = cx - rx * 0.75 + k as f32 * rx * 0.75;
        let y = cy + ry * 0.85;
        let bob = (t * 1.1 + k as f32 * 2.0).sin();
        dot(x, y - 6.0, 4.0, 4.0, rgba(244, 244, 240, 1.0));
        dot(x + 3.0, y - 10.0 + bob, 1.0, 5.0, rgba(244, 244, 240, 1.0));
        dot(x + 3.0, y - 10.0 + bob, 3.0, 1.0, rgba(230, 190, 60, 1.0));
        dot(x + 1.0, y - 2.0, 1.0, 4.0, rgba(60, 50, 40, 1.0));
        dot(x + 3.0, y - 2.0, 1.0, 4.0, rgba(60, 50, 40, 1.0));
    }
}

/// Scarlet macaws with blue and yellow wings, flying across the room in pairs, each pair on its own line of flight.
fn macaws(n: usize, t: f32, seed: u32) {
    for i in 0..n {
        let h = |k: i32| rnd(i as i32, k, seed ^ 0x3a);
        let pair = (i / 2) as f32;
        let dir = if (i / 2) % 2 == 0 { 1.0 } else { -1.0 };
        let span = AW as f32 + 200.0;
        let run = (t * (36.0 + h(1) * 10.0) + h(2) * span + (i % 2) as f32 * 16.0).rem_euclid(span) - 100.0;
        let x = if dir > 0.0 { run } else { AW as f32 - run };
        let y = 100.0 + pair * 80.0 + h(3) * 50.0 + (t * 0.9 + i as f32).sin() * 8.0 + (i % 2) as f32 * 6.0;
        let flap = (t * 8.0 + i as f32 * 1.7).sin();
        dot(x - 4.0, y, 9.0, 4.0, rgba(214, 40, 36, 1.0));
        dot(x + dir * 5.0, y - 2.0, 4.0, 4.0, rgba(226, 52, 44, 1.0));
        dot(x + dir * 8.0, y - 1.0, 2.0, 2.0, rgba(244, 238, 220, 1.0));
        dot(x - dir * 15.0, y + 1.0, 12.0, 2.0, rgba(48, 92, 214, 1.0));
        dot(x - dir * 9.0, y, 6.0, 1.0, rgba(236, 190, 50, 1.0));
        dot(x - 3.0, y - 4.0 - flap * 4.0, 5.0, 4.0, rgba(48, 100, 224, 1.0));
        dot(x - 3.0, y - 5.0 - flap * 4.0, 5.0, 1.0, rgba(240, 196, 56, 1.0));
        dot(x - 3.0, y + 40.0, 6.0, 1.0, rgba(10, 30, 10, 0.18));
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

/// The cloth of a string of prayer flags: sixteen small flags in five colours that ripple in turn along the line, with
/// a strong gust now and then. The poles and string are part of the prop's sprite.
fn flutter(px: f32, py: f32, t: f32) {
    let cols: [[u8; 3]; 5] = [[56, 112, 214], [244, 244, 240], [214, 54, 46], [64, 150, 76], [244, 200, 52]];
    let n = 16;
    for i in 0..n {
        let k = i as f32 / (n - 1) as f32;
        let x = px - 58.0 + k * 116.0;
        let y = py - 70.0 + 12.0 + 10.0 * (1.0 - (k * 2.0 - 1.0).powi(2)) + 1.0;
        let gust = 0.6 + 0.4 * (t * 0.7 + k * 3.0).sin();
        let wave = (t * 4.0 - k * 9.0).sin() * gust;
        let c = cols[i % 5];
        let h = 9.0 + wave * 1.5;
        // a flag is a short column of cloth that streams a little to one side as it ripples
        for r in 0..h as i32 {
            let sway = (r as f32 / 9.0) * wave * 2.2;
            let shade = if r > h as i32 - 3 { 0.78 } else { 1.0 };
            dot(
                x + sway,
                y + r as f32,
                5.0,
                1.0,
                rgba((c[0] as f32 * shade) as u8, (c[1] as f32 * shade) as u8, (c[2] as f32 * shade) as u8, 1.0),
            );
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

/// How tall the sky of the northern-lights room is, in art pixels (the ridge that closes it stands at the bottom), and
/// how tall it stays over the pass where the north road leaves.
pub const SKY: f32 = 76.0;
const PASS_SKY: f32 = 40.0;

/// The northern lights over the horizon: a strip of night sky along the top of the room, stars, the dark line of a far
/// ridge, and three soft curtains of light rising from behind it. Each curtain is a ribbon of vertical rays drawn as one
/// smooth gradient mesh (no blocks): it brightens quickly from the horizon, is greenest low down, turns teal and then
/// violet, and fades to nothing at its top, its ends and wherever a ray is dim. The ribbons fold slowly and sway.
/// A pass through the ridge is left where the room's north exit is (`gap`, the exit's span along the edge).
fn aurora(t: f32, gap: (f32, f32)) {
    let w = AW as f32;
    // the skyline: the ridge stands at the bottom of the sky and sinks into a valley where the north road leaves
    let skyline = |x: f32| -> f32 {
        let to_pass = if x < gap.0 {
            gap.0 - x
        } else if x > gap.1 {
            x - gap.1
        } else {
            0.0
        };
        let k = (to_pass / 90.0).clamp(0.0, 1.0);
        PASS_SKY + (SKY - PASS_SKY) * k * k * (3.0 - 2.0 * k)
    };
    let in_pass = |x: f32| x >= gap.0 && x < gap.1;
    let vert = |x: f32, y: f32, c: Color| Vertex::new(x * 2.0, y * 2.0, 0.0, 0.0, 0.0, c);
    let col = |c: (u8, u8, u8), a: f32| Color::from_rgba(c.0, c.1, c.2, (a.clamp(0.0, 1.0) * 255.0) as u8);
    // the sky: one smooth gradient, deep blue overhead and paler at the horizon, faded out over the pass
    {
        let step = 8.0;
        let (mut vs, mut ix) = (Vec::new(), Vec::new());
        let mut x = 0.0;
        while x <= w + step {
            let d = skyline(x.min(w));
            let a = if in_pass(x.min(w)) { 0.0 } else { 0.97 };
            let top = col(mix_rgb([5, 9, 28], [8, 14, 40], 0.5), 0.97);
            let hor = col((52, 92, 118), a);
            let n = vs.len() as u16;
            vs.push(vert(x, 0.0, top));
            vs.push(vert(x, d, hor));
            if n >= 2 {
                ix.extend_from_slice(&[n - 2, n - 1, n, n - 1, n + 1, n]);
            }
            x += step;
        }
        draw_mesh(&Mesh { vertices: vs, indices: ix, texture: None });
    }
    for i in 0..90 {
        let (x, y) = (rnd(i, 1, 77) * w, rnd(i, 2, 77) * (SKY - 30.0));
        let tw = 0.45 + 0.4 * (t * (0.8 + rnd(i, 3, 77) * 1.6) + i as f32).sin();
        dot(x, y, 1.0, 1.0, rgba(236, 240, 255, tw));
    }
    // the curtains rise from the ridge: each is a grid of vertices, columns along the ridge and rows up the rays
    const ROWS: usize = 12;
    for (k, (lift, speed, strength)) in
        [(0.0f32, 1.0f32, 1.0f32), (7.0, 0.7, 0.8), (14.0, 1.3, 0.55)].iter().enumerate()
    {
        let kf = k as f32;
        let step = 3.0;
        let mut grid: Vec<Vec<Vertex>> = Vec::new();
        let mut x = 0.0;
        while x <= w {
            let fold =
                (x * 0.011 + t * 0.13 * speed + kf * 2.3).sin() * 6.0 + (x * 0.027 - t * 0.17 * speed).sin() * 3.0;
            let sway = (x * 0.015 + t * 0.2 * speed + kf).sin() * 3.0;
            let base = skyline(x) - 5.0 + lift * 0.3 + fold;
            let len = (skyline(x) * 0.85 + 12.0 * (x * 0.019 + t * 0.09 + kf).sin() + 6.0 * kf).max(10.0);
            let ray = 0.6 + 0.4 * (x * 0.29 + (x * 0.043 + t * 0.35).sin() * 3.0 + kf).sin();
            let swell = 0.6 + 0.4 * (t * 0.22 + x * 0.008 + kf * 1.9).sin();
            // the curtain thins to nothing towards its ends and over the pass, where there is little sky to hold it
            let edge = ((x / 60.0).min((w - x) / 60.0)).clamp(0.0, 1.0);
            let open = if in_pass(x) { 0.0 } else { 1.0 };
            let amp = 1.15 * strength * (0.4 + 0.6 * ray) * swell * edge * open;
            let mut column = Vec::with_capacity(ROWS + 1);
            for r in 0..=ROWS {
                let s = r as f32 / ROWS as f32;
                // quick rise from the horizon, long fade upwards
                let prof = (s / 0.1).min(1.0) * (1.0 - s).powf(1.1);
                let m = ((s - 0.1) / 0.7).clamp(0.0, 1.0);
                let c = (
                    (96.0 + (150.0 - 96.0) * m * m) as u8,
                    (236.0 + (110.0 - 236.0) * m) as u8,
                    (150.0 + (232.0 - 150.0) * m) as u8,
                );
                column.push(vert(x + sway * s, base - len * s, col(c, amp * prof)));
            }
            grid.push(column);
            x += step;
        }
        // macroquad batches at most 5000 indices per mesh, so the ribbon is drawn in runs of columns that share an edge
        for run in grid.windows(2).collect::<Vec<_>>().chunks(40) {
            let (mut vs, mut ix) = (Vec::new(), Vec::new());
            for (c, pair) in run.iter().enumerate() {
                if c == 0 {
                    vs.extend_from_slice(&pair[0]);
                }
                vs.extend_from_slice(&pair[1]);
                let n = ROWS as u16 + 1;
                for r in 0..ROWS as u16 {
                    let a = c as u16 * n + r;
                    ix.extend_from_slice(&[a, a + 1, a + n, a + 1, a + n + 1, a + n]);
                }
            }
            draw_mesh(&Mesh { vertices: vs, indices: ix, texture: None });
        }
    }
    // The horizon. Two ranges of hills stand in the distance, the far one pale and blue, the near one darker with a
    // fringe of spruce, and both rise and fall so that no straight line crosses the room. Below them the meadow is
    // veiled by a cold haze that fades out over some sixty pixels and takes a little of the lights' green, so the
    // sky, the hills and the grass meet softly. Over the pass there are no hills and the haze thins out.
    let hills = |x: f32, k: f32| -> f32 {
        // height of a range above the skyline at x (art pixels), k picks the range
        let a = (x * 0.0061 + k * 2.1).sin() * 5.0 + (x * 0.0147 + k * 0.7).sin() * 3.5 + (x * 0.041 + k).sin() * 1.4;
        (if k < 1.0 { 15.0 } else { 6.0 }) + a
    };
    let ranges: [(f32, (u8, u8, u8), f32); 2] = [(0.0, (30, 56, 84), 0.92), (1.0, (11, 20, 36), 0.97)];
    for (k, rgb, alpha) in ranges {
        let step = 6.0;
        let (mut vs, mut ix) = (Vec::new(), Vec::new());
        let mut x = 0.0;
        while x <= w + step {
            let xx = x.min(w);
            let d = skyline(xx);
            let open: f32 = if in_pass(xx) { 0.0 } else { 1.0 };
            let top = d - hills(xx, k) * open;
            let n = vs.len() as u16;
            // the range is lit faintly on its upper edge by the sky and darkens towards its foot
            vs.push(vert(x, top, col(mix_rgb([rgb.0, rgb.1, rgb.2], [90, 150, 150], 0.18 * (1.0 - k)), alpha * open)));
            vs.push(vert(x, d + 2.0, col(rgb, alpha * open)));
            if n >= 2 {
                ix.extend_from_slice(&[n - 2, n - 1, n, n - 1, n + 1, n]);
            }
            x += step;
        }
        draw_mesh(&Mesh { vertices: vs, indices: ix, texture: None });
    }
    // spruce along the near range
    let mut x = 0.0;
    while x < w {
        if !in_pass(x) {
            let top = skyline(x) - hills(x, 1.0);
            let u = (x / 5.0 + rnd((x / 5.0) as i32, 5, 91) * 0.6).fract();
            let tooth = 1.0 - (u - 0.5).abs() * 2.0;
            let h = 2.0 + 4.0 * rnd((x / 15.0) as i32, 6, 91) + 5.0 * tooth;
            dot(x, top - h, 3.0, h + 2.0, rgba(11, 20, 36, 0.97));
        }
        x += 3.0;
    }
    // the haze over the meadow
    {
        let glow = 0.55 + 0.45 * (t * 0.22).sin();
        let step = 8.0;
        let (mut vs, mut ix) = (Vec::new(), Vec::new());
        let mut x = 0.0;
        while x <= w + step {
            let xx = x.min(w);
            let d = skyline(xx);
            let k = if in_pass(xx) { 0.35 } else { 1.0 };
            let n = vs.len() as u16;
            vs.push(vert(x, d, col((11, 20, 36), 0.97 * k)));
            vs.push(vert(x, d + 10.0, col((14, 30, 46), 0.70 * k)));
            vs.push(vert(x, d + 26.0, col((22, 52, 66), 0.34 * k)));
            vs.push(vert(x, d + 44.0, col((40, 96, 96), 0.12 * k * glow)));
            vs.push(vert(x, d + 64.0, col((40, 96, 96), 0.0)));
            if n >= 5 {
                for r in 0..4u16 {
                    let a = n - 5 + r;
                    ix.extend_from_slice(&[a, a + 1, a + 5, a + 1, a + 6, a + 5]);
                }
            }
            x += step;
        }
        draw_mesh(&Mesh { vertices: vs, indices: ix, texture: None });
    }
}

fn mix_rgb(a: [u8; 3], b: [u8; 3], k: f32) -> (u8, u8, u8) {
    let m = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * k) as u8;
    (m(0), m(1), m(2))
}

/// A kangaroo hopping back and forth: each bound is a parabola, it pauses at the ends to look about.
fn roo(x: f32, y: f32, range: f32, t: f32, seed: i32) {
    let period = 9.0;
    let ph = (t / period + rnd(seed, 3, 11)).fract();
    // out for the first 40% of the period, rest, back for 40%, rest
    let (u, dir, moving) = if ph < 0.4 {
        (ph / 0.4, 1.0, true)
    } else if ph < 0.5 {
        (1.0, 1.0, false)
    } else if ph < 0.9 {
        (1.0 - (ph - 0.5) / 0.4, -1.0, true)
    } else {
        (0.0, -1.0, false)
    };
    let px = x - range + u * range * 2.0;
    let hop = if moving { (u * range * 2.0 / 14.0).fract() } else { 0.0 };
    let lift = if moving { (hop * std::f32::consts::PI).sin() * 9.0 } else { 0.0 };
    let py = y - lift;
    let fur = rgba(190, 124, 72, 1.0);
    let belly = rgba(228, 196, 150, 1.0);
    let dark = rgba(70, 44, 32, 1.0);
    // a shadow stays on the ground
    dot(px - 6.0, y, 12.0, 2.0, rgba(60, 30, 20, 0.28));
    let f = |dx: f32| px + dir * dx;
    let r = |dx: f32, dy: f32, w: f32, h: f32, c: Color| {
        let x0 = if dir > 0.0 { f(dx) } else { f(dx) - w };
        dot(x0, py + dy, w, h, c);
    };
    // tail, haunch, body, chest, head with long ears
    r(-12.0, -4.0, 9.0, 2.0, fur);
    r(-5.0, -11.0, 7.0, 10.0, fur);
    r(-2.0, -16.0, 6.0, 10.0, fur);
    r(1.0, -22.0, 4.0, 7.0, fur);
    r(3.0, -22.0, 4.0, 4.0, belly);
    r(5.0, -23.0, 1.0, 3.0, dark);
    r(2.0, -25.0, 1.0, 3.0, fur);
    r(3.0, -4.0, 1.0, 4.0, dark);
    r(-4.0, -1.0, 6.0, 1.0, dark);
    r(1.0, -13.0, 4.0, 2.0, belly);
}

/// Cloud shadows sliding slowly across the ground: stacked ellipses make soft edges.
fn clouds(t: f32, seed: u32) {
    // faint, wide shadows that drift slowly; they must never read as the whole screen flashing
    for i in 0..3 {
        let h = |k: i32| rnd(i, k, seed ^ 0x51);
        let w = 200.0 + h(1) * 160.0;
        let span = AW as f32 + w * 2.0;
        let x = (t * (2.5 + h(2) * 2.0) + h(3) * span).rem_euclid(span) - w;
        let y = 90.0 + h(4) * 360.0;
        for j in 0..10 {
            let k = 1.0 - j as f32 * 0.09;
            draw_ellipse(x * 2.0, y * 2.0, w * k, w * 0.3 * k, 0.0, Color::new(0.02, 0.05, 0.12, 0.0075));
            draw_ellipse(
                (x + w * 0.5) * 2.0,
                (y + 14.0) * 2.0,
                w * 0.7 * k,
                w * 0.22 * k,
                0.0,
                Color::new(0.02, 0.05, 0.12, 0.006),
            );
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

/// A few butterflies drifting about on looping flight paths; the wings beat quickly.
fn butterflies(room: &Room, t: f32) {
    let cols: [[u8; 3]; 4] = [[250, 250, 240], [250, 200, 60], [240, 130, 170], [130, 170, 250]];
    for i in 0..5i32 {
        let h = |k: i32| rnd(i, k, room.seed ^ 0x31);
        let (cx, cy) = (120.0 + h(1) * 720.0, 120.0 + h(2) * 320.0);
        let a = t * (0.25 + h(3) * 0.2) + h(4) * std::f32::consts::TAU;
        let (x, y) = (
            cx + (a).sin() * 70.0 + (a * 2.3).cos() * 24.0,
            cy + (a * 1.4).sin() * 34.0 + (t * 3.0 + i as f32).sin() * 3.0,
        );
        if room.in_water(x, y) {
            continue;
        }
        let c = cols[i as usize % 4];
        let flap = ((t * 14.0 + i as f32 * 2.0).sin() * 0.5 + 0.5) * 3.0;
        let col = rgba(c[0], c[1], c[2], 1.0);
        dot(x - 1.0 - flap, y - 1.0, flap + 1.0, 2.0, col);
        dot(x + 1.0, y - 1.0, flap + 1.0, 2.0, col);
        dot(x, y - 1.0, 1.0, 3.0, rgba(40, 30, 30, 1.0));
    }
}

/// Fireflies in the dark forest: slow glowing dots that fade up and down.
fn fireflies(t: f32, seed: u32) {
    for i in 0..16i32 {
        let h = |k: i32| rnd(i, k, seed ^ 0x91);
        let (x, y) = (
            80.0 + h(1) * 800.0 + (t * 0.3 + h(2) * 6.0).sin() * 26.0,
            90.0 + h(3) * 380.0 + (t * 0.4 + h(4) * 6.0).cos() * 18.0,
        );
        let glow = ((t * (0.5 + h(5) * 0.5) + h(6) * 6.0).sin() * 0.5 + 0.5).powi(2);
        dot(x - 2.0, y - 2.0, 5.0, 5.0, rgba(230, 255, 120, 0.12 * glow));
        dot(x - 1.0, y - 1.0, 3.0, 3.0, rgba(240, 255, 150, 0.35 * glow));
        dot(x, y, 1.0, 1.0, rgba(255, 255, 220, 0.95 * glow));
    }
}
