//! Small things that move: smoke, fire, wind, falling leaves, gulls and wandering sheep.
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
    /// A sheep that grazes and wanders about (x, y) within `range` art pixels.
    Sheep { x: f32, y: f32, range: f32 },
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
    /// Dawn over a ring of standing stones centred on (cx, cy): a slow sunrise sends warm light across the stones.
    Dawn { cx: f32, cy: f32, rx: f32, ry: f32 },
    /// Curtains of green and violet light drifting over the north of the room.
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

/// Draw every moving thing of a room at time `t` seconds.
pub fn draw(room: &Room, t: f32) {
    for p in &room.props {
        match p.kind {
            Kind::Bonfire => {
                fire(p.x, p.y - 4.0, 1.0, t, p.x as i32);
                smoke(p.x, p.y - 20.0, t, 5, [176, 172, 168], 0.85, p.x as i32);
            }
            Kind::Longhouse => smoke(p.x + 34.0, p.y - 72.0, t, 6, [214, 210, 204], 1.0, p.x as i32),
            Kind::Smithy => {
                smoke(p.x + 48.0, p.y - 96.0, t, 7, [104, 100, 100], 1.0, p.x as i32);
                coals(p.x - 26.0, p.y - 22.0, 22.0, 12.0, t, p.y as i32);
            }
            Kind::Roundhouse => smoke(p.x, p.y - 76.0, t, 4, [214, 210, 204], 0.8, p.x as i32 + 3),
            Kind::Lighthouse => beacon(p.x, p.y - 118.0, t),
            Kind::Fountain => fountain(p.x, p.y - 42.0, t),
            Kind::Bathhouse => {
                smoke(p.x + 36.0, p.y - 84.0, t, 6, [244, 248, 252], 0.9, p.x as i32);
                smoke(p.x - 4.0, p.y - 40.0, t, 3, [244, 248, 252], 0.55, p.x as i32 + 5);
            }
            Kind::Flags => flutter(p.x, p.y, t),
            Kind::Torii if room.in_water(p.x, p.y) => ripples(p.x, p.y, t),
            Kind::Cauldron => smoke(p.x, p.y - 34.0, t, 4, [190, 236, 160], 0.8, p.x as i32),
            _ => {}
        }
    }
    for a in &room.ambient {
        match *a {
            Ambient::Sheep { x, y, range } => sheep(x, y, range, t, (x + y) as i32),
            Ambient::Koi { cx, cy, rx, ry, n } => koi(cx, cy, rx, ry, n, t),
            Ambient::Mist => mist(t, room.seed),
            Ambient::Steam { x, y } => smoke(x, y, t, 7, [240, 246, 250], 0.85, (x + y) as i32),
            Ambient::School { cx, cy, rx, ry, n } => school(cx, cy, rx, ry, n, t),
            Ambient::Dolphins { cx, cy, rx, ry, n } => dolphins(cx, cy, rx, ry, n, t),
            Ambient::Birds { cx, cy, rx, ry, n } => birds(cx, cy, rx, ry, n, t),
            Ambient::Macaws { n } => macaws(n, t, room.seed),
            Ambient::Haka { x, y } => haka(x, y, t),
            Ambient::Dawn { cx, cy, rx, ry } => dawn(cx, cy, rx, ry, t),
            Ambient::Aurora => aurora(t),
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
        Theme::Downs | Theme::Rome | Theme::Greece | Theme::Lotus | Theme::China | Theme::Japan | Theme::Viking => {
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

/// A sheep that ambles about its spot, stopping now and then to graze.
fn sheep(x: f32, y: f32, range: f32, t: f32, seed: i32) {
    let slow = t * 0.11 + rnd(seed, 1, 9) * 10.0;
    let (ax, ay) = ((slow).sin() * range, (slow * 1.3 + 1.0).cos() * range * 0.45);
    let next = ((slow + 0.04).sin() * range, ((slow + 0.04) * 1.3 + 1.0).cos() * range * 0.45);
    let dir = if next.0 >= ax { 1.0 } else { -1.0 };
    // graze (head down) for half of every ten-second spell
    let grazing = (t * 0.1 + rnd(seed, 2, 9)).fract() < 0.5;
    let (px, py) = (x + ax, y + ay);
    let wool = rgba(246, 242, 230, 1.0);
    let shade = rgba(196, 190, 176, 1.0);
    let dark = rgba(52, 44, 40, 1.0);
    // a round fleecy body, a dark face and four thin legs
    dot(px - 6.0, py - 9.0, 12.0, 7.0, wool);
    dot(px - 5.0, py - 10.0, 10.0, 1.0, wool);
    dot(px - 6.0, py - 3.0, 12.0, 1.0, shade);
    dot(px - 3.0, py - 6.0, 5.0, 2.0, shade);
    let hx = if dir > 0.0 { px + 6.0 } else { px - 9.0 };
    dot(hx, py - 8.0 + grazing as i32 as f32 * 3.0, 3.0, 4.0, dark);
    for lx in [-5.0, -2.0, 2.0, 4.0] {
        dot(px + lx, py - 2.0, 1.0, 3.0, dark);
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

/// A slow sunrise (about 26 seconds from first light to full day and back): a low sun to the east, long bars of
/// warm light running across the ring, and a golden wash over the stones.
fn dawn(cx: f32, cy: f32, rx: f32, ry: f32, t: f32) {
    let ph = (t / 26.0).fract();
    let k = (ph * std::f32::consts::PI).sin().max(0.0).powf(0.8);
    if k <= 0.01 {
        return;
    }
    let sun = (cx + rx * 2.05, cy - ry * 0.35 - k * 12.0);
    for i in -3..=3 {
        let end = (cx - rx * 1.3, cy + i as f32 * ry * 0.34 + 20.0);
        draw_line(sun.0 * 2.0, sun.1 * 2.0, end.0 * 2.0, end.1 * 2.0, 26.0, Color::new(1.0, 0.82, 0.46, 0.15 * k));
    }
    for j in 0..5 {
        let s = 1.25 - j as f32 * 0.2;
        draw_ellipse(
            cx * 2.0,
            (cy + 10.0) * 2.0,
            rx * 2.0 * s,
            ry * 2.0 * s,
            0.0,
            Color::new(1.0, 0.8, 0.42, 0.07 * k),
        );
    }
    draw_circle(sun.0 * 2.0, sun.1 * 2.0, 48.0, Color::new(1.0, 0.8, 0.4, 0.22 * k));
    draw_circle(sun.0 * 2.0, sun.1 * 2.0, 30.0, Color::new(1.0, 0.94, 0.66, 1.0 * k));
}

/// Northern lights: three drifting curtains of green, teal and violet, brightest at their lower edge.
fn aurora(t: f32) {
    let cols: [[u8; 3]; 3] = [[96, 255, 164], [88, 214, 236], [190, 120, 244]];
    for (band, c) in cols.iter().enumerate() {
        let b = band as f32;
        let mut x = 0.0;
        while x < AW as f32 {
            let drift = (x * 0.016 + t * (0.28 + b * 0.07) + b * 2.0).sin();
            let ripple = (x * 0.047 - t * 0.5 + b).sin();
            let top = 52.0 + b * 12.0 + drift * 14.0;
            let h = 66.0 + ripple * 18.0 + drift * 10.0;
            let glow = 0.5 + 0.5 * (t * 0.35 + x * 0.01 + b * 1.7).sin();
            for s in 0..5 {
                let f = (s + 1) as f32 / 5.0;
                let a = 0.08 + 0.32 * f * f * (0.4 + 0.6 * glow);
                dot(x, top + h * s as f32 / 5.0, 6.0, h / 5.0 + 1.0, rgba(c[0], c[1], c[2], a));
            }
            x += 6.0;
        }
    }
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
    for i in 0..3 {
        let h = |k: i32| rnd(i, k, seed ^ 0x51);
        let w = 240.0 + h(1) * 220.0;
        let span = AW as f32 + w * 2.0;
        let x = (t * (5.0 + h(2) * 4.0) + h(3) * span).rem_euclid(span) - w;
        let y = 90.0 + h(4) * 360.0;
        for j in 0..7 {
            let k = 1.0 - j as f32 * 0.13;
            draw_ellipse(x * 2.0, y * 2.0, w * k, w * 0.34 * k, 0.0, Color::new(0.02, 0.05, 0.12, 0.022));
            draw_ellipse(
                (x + w * 0.5) * 2.0,
                (y + 14.0) * 2.0,
                w * 0.7 * k,
                w * 0.26 * k,
                0.0,
                Color::new(0.02, 0.05, 0.12, 0.016),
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
