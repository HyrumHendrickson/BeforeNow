//! Rooms: one screen each, built from a painted ground, sprites that stand on it and a list of blocking
//! rectangles. Leaving through a gap in a room's border walks the hero into the next room.
//!
//! Coordinates here are art pixels (960x540, one art pixel is 2x2 render pixels) unless a function says
//! otherwise. `pos` of the hero in the game is in render pixels; `Room::resolve` converts.

mod ground;
use ground::*;
mod bake;
pub use bake::*;

use crate::canvas::*;
use crate::hollows;
use crate::marble;
use crate::props::{self, Kind};
use crate::rimelands;
use macroquad::prelude::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

pub const AW: i32 = 960;
pub const AH: i32 = 540;
/// Thickness of the impassable border on each side (art pixels).
pub const BAND_N: f32 = 40.0;
pub const BAND_S: f32 = 36.0;
pub const BAND_W: f32 = 34.0;
pub const BAND_E: f32 = 34.0;

/// Half the width and the depth of the hero's feet box, in art pixels.
const FEET_HALF: f32 = 6.0;
const FEET_DEPTH: f32 = 4.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    N,
    E,
    S,
    W,
}

impl Side {
    #[cfg(test)]
    pub fn opposite(self) -> Side {
        match self {
            Side::N => Side::S,
            Side::S => Side::N,
            Side::E => Side::W,
            Side::W => Side::E,
        }
    }

    /// Screen angle the hero faces when walking in through this side (0 = east, pi/2 = south).
    pub fn inward_angle(self) -> f32 {
        match self {
            Side::N => std::f32::consts::FRAC_PI_2,
            Side::S => -std::f32::consts::FRAC_PI_2,
            Side::W => 0.0,
            Side::E => std::f32::consts::PI,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(dead_code)]
pub enum Theme {
    Forest,
    Downs,
    Lotus,
    China,
    /// Red earth, gum trees and a turquoise sea.
    Outback,
    /// A pale coral sand cay.
    Cay,
    /// Lush fern country with dark volcanic sand.
    Pacific,
    Viking,
    #[allow(dead_code)] // rooms of these themes arrive in later stages
    Egypt,
    Marble,
    Greece,
    Japan,
    Himalaya,
    #[allow(dead_code)]
    Maya,
    /// Snow and ice under a pale sky.
    Arctic,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl R {
    pub fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> R {
        R { x0, y0, x1, y1 }
    }
    fn hits(&self, o: &R) -> bool {
        self.x0 < o.x1 && self.x1 > o.x0 && self.y0 < o.y1 && self.y1 > o.y0
    }
}

/// A gap in the border: spans `lo..hi` along its side and leads to exit `to_exit` of room `to`.
#[derive(Clone, Debug)]
pub struct Exit {
    pub side: Side,
    pub lo: f32,
    pub hi: f32,
    pub to: usize,
    pub to_exit: usize,
}

#[derive(Clone, Debug)]
pub struct Prop {
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    pub v: u32,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub enum Water {
    /// The sea along the west edge; the shore wanders around `edge`.
    Sea { edge: f32 },
    /// The sea along the north edge.
    NorthSea { edge: f32 },
    /// The sea along the east edge.
    EastSea { edge: f32 },
    /// The river or sea along the south edge.
    SouthSea { edge: f32 },
    #[allow(dead_code)]
    Pond { cx: f32, cy: f32, rx: f32, ry: f32 },
    /// Sea everywhere except an island (an ellipse of land).
    Island { cx: f32, cy: f32, rx: f32, ry: f32 },
}

/// Things painted straight onto the ground.
#[derive(Clone, Debug)]
pub enum Mark {
    /// A ring-shaped earthwork (bank and ditch), open for `gap` pixels either side of north and south.
    Rampart { cx: f32, cy: f32, rx: f32, ry: f32, gap: f32 },
    /// A horse drawn in chalk on a hillside, `s` times its natural size.
    ChalkHorse { x: f32, y: f32, s: f32 },
    /// The stepped seating of a theatre: the upper half of an ellipse climbing away from a flat floor.
    Seats { cx: f32, cy: f32, rx: f32, ry: f32 },
    /// An excavation: the floor of a dug pit in a rectangle, with a raised earth rim.
    Pit { x0: f32, y0: f32, x1: f32, y1: f32 },
    /// A steaming geothermal pool with a crust of pale mineral around it.
    Pool { cx: f32, cy: f32, rx: f32, ry: f32 },
    /// Coral gardens seen through the shallows of every water body in the room.
    Reef,
    /// Snowy mountains filling the top of the screen.
    Mountains,
    /// A deep ravine with a ragged rim; everything east of `x0` is chasm.
    Chasm { x0: f32 },
}

/// A place to board a boat. All points are art pixels.
#[derive(Clone, Debug)]
pub struct Dock {
    /// Where the hero stands to be offered the boat.
    pub stand: (f32, f32),
    /// Where the boat floats (the sprite's base-centre).
    pub berth: (f32, f32),
    /// Where the hero's feet are while aboard.
    pub board: (f32, f32),
    /// Unit direction in which the boat leaves, and from which it arrives.
    pub out: (f32, f32),
    pub boat: Kind,
    /// Destinations as (room, dock index).
    pub to: Vec<(usize, usize)>,
}

#[derive(Clone, Debug)]
pub struct Room {
    #[allow(dead_code)]
    pub id: usize,
    pub name: &'static str,
    pub theme: Theme,
    pub seed: u32,
    pub exits: Vec<Exit>,
    pub props: Vec<Prop>,
    pub solids: Vec<R>,
    /// Low obstacles with their heights (see `props::low_height`): solid on foot, but a high enough jump clears them.
    pub soft: Vec<(R, f32)>,
    pub water: Vec<Water>,
    /// How far into the water (art pixels) the hero may wade; 0 keeps all water out of reach.
    pub wade: f32,
    /// Walkable planks and bridges laid over water.
    pub decks: Vec<R>,
    /// Paved or dirt paths as polylines.
    pub paths: Vec<Vec<(f32, f32)>>,
    pub path_w: f32,
    /// Paved plazas (rectangles or ellipses) painted into the ground.
    pub plazas: Vec<(R, bool)>,
    /// Extra blocking rectangles (mountain ranges and the like).
    pub extra: Vec<R>,
    pub docks: Vec<Dock>,
    /// Large features painted into the ground.
    pub marks: Vec<Mark>,
    /// Moving things placed by hand (see `ambient`).
    pub ambient: Vec<crate::ambient::Ambient>,
    /// Animals that wander about the room (see `creatures`).
    pub critters: Vec<crate::creatures::Spawn>,
    /// People who stand about the room (feet in art pixels); each also blocks the ground it stands on.
    pub npcs: Vec<(f32, f32)>,
    /// Figures who stand in the room and watch the hero: (figure in `characters::CHARS`, x, y). One to a room.
    pub folk: Vec<(usize, f32, f32)>,
}

impl Water {
    /// How far inside the water a point is (negative on land), in art pixels.
    pub fn depth(&self, x: f32, y: f32, seed: u32) -> f32 {
        match self {
            Water::Sea { edge } => shore(*edge, y, seed) - x,
            Water::NorthSea { edge } => shore(*edge, x, seed) - y,
            Water::EastSea { edge } => x - (AW as f32 - shore(*edge, y, seed)),
            Water::SouthSea { edge } => y - (AH as f32 - shore(*edge, x, seed)),
            Water::Pond { cx, cy, rx, ry } => {
                let d = (((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2)).sqrt();
                (1.0 - d) * rx.min(*ry) + (vnoise(x / 9.0, y / 9.0, seed) - 0.5) * 5.0
            }
            Water::Island { cx, cy, rx, ry } => {
                let d = (((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2)).sqrt();
                (d - 1.0) * rx.min(*ry) + (vnoise(x / 9.0, y / 9.0, seed) - 0.5) * 7.0
            }
        }
    }
}

fn shore(edge: f32, t: f32, seed: u32) -> f32 {
    edge + (t / 52.0).sin() * 16.0 + (vnoise(t / 28.0, 1.0, seed) - 0.5) * 30.0
}

impl Room {
    pub fn in_water(&self, x: f32, y: f32) -> bool {
        self.water.iter().any(|w| w.depth(x, y, self.seed) > 0.0)
    }

    /// Rebuild `solids` from the border, props, water and decks.
    pub fn finish(&mut self) {
        self.props.sort_by(|a, b| a.y.partial_cmp(&b.y).unwrap());
        let mut s = Vec::new();
        // the border, with a gap wherever there is an exit
        for side in [Side::N, Side::E, Side::S, Side::W] {
            let (len, band) = match side {
                Side::N => (AW as f32, BAND_N),
                Side::S => (AW as f32, BAND_S),
                Side::W => (AH as f32, BAND_W),
                Side::E => (AH as f32, BAND_E),
            };
            let mut gaps: Vec<(f32, f32)> =
                self.exits.iter().filter(|e| e.side == side).map(|e| (e.lo, e.hi)).collect();
            gaps.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            let mut at = 0.0;
            gaps.push((len, len));
            for (lo, hi) in gaps {
                if lo > at {
                    s.push(match side {
                        Side::N => R::new(at, -400.0, lo, band),
                        Side::S => R::new(at, AH as f32 - band, lo, AH as f32 + 400.0),
                        Side::W => R::new(-400.0, at, band, lo),
                        Side::E => R::new(AW as f32 - band, at, AW as f32 + 400.0, lo),
                    });
                }
                at = hi;
            }
        }
        let mut soft = Vec::new();
        for p in &self.props {
            for f in props::footprint(p.kind) {
                let r = R::new(p.x + f.0, p.y + f.1, p.x + f.2, p.y + f.3);
                match props::low_height(p.kind) {
                    Some(h) => soft.push((r, h)),
                    None => s.push(r),
                }
            }
        }
        self.soft = soft;
        s.extend(self.extra.iter().copied());
        // water blocks in strips so the shore can be ragged; decks cut holes in it
        let step = 6.0;
        let mut y = 0.0;
        while y < AH as f32 {
            let yc = y + step / 2.0;
            let mut x = 0.0;
            while x < AW as f32 {
                let w = 12.0;
                let wet = self.water.iter().any(|wt| wt.depth(x + 12.0, yc, self.seed) > 1.0 + self.wade);
                if wet {
                    let r = R::new(x, y, x + w, y + step);
                    if !self.decks.iter().any(|d| d.hits(&r)) {
                        s.push(r);
                    }
                }
                x += w;
            }
            y += step;
        }
        self.solids = s;
    }

    /// Is the hero's feet box at `p` (art pixels) overlapping anything solid, with his feet on the ground?
    pub fn blocked(&self, p: Vec2) -> bool {
        self.blocked_at(p, 0.0)
    }

    /// The same with his feet `z` render pixels above the ground: low obstacles lower than that are cleared.
    pub fn blocked_at(&self, p: Vec2, z: f32) -> bool {
        let b = R::new(p.x - FEET_HALF, p.y - FEET_DEPTH, p.x + FEET_HALF, p.y + 1.0);
        self.solids.iter().any(|r| r.hits(&b)) || self.soft.iter().any(|(r, h)| *h >= z && r.hits(&b))
    }

    /// Free ground with some space around it, so a hero put here is not in a tiny pocket.
    fn roomy(&self, c: Vec2) -> bool {
        [vec2(0.0, 0.0), vec2(14.0, 0.0), vec2(-14.0, 0.0), vec2(0.0, 12.0), vec2(0.0, -12.0)]
            .iter()
            .all(|d| !self.blocked(c + *d))
    }

    /// Move a hero from `old` to `new` (render pixels), sliding along whatever is in the way.
    pub fn resolve(&self, old: Vec2, new: Vec2, z: f32) -> Vec2 {
        let (o, n) = (old / 2.0, new / 2.0);
        if self.blocked_at(o, z) {
            return new; // already stuck inside something: let them walk out
        }
        let mut p = o;
        if !self.blocked_at(vec2(n.x, p.y), z) {
            p.x = n.x;
        }
        if !self.blocked_at(vec2(p.x, n.y), z) {
            p.y = n.y;
        }
        p * 2.0
    }

    /// The nearest free spot to `p` (render pixels), for saves made in an older layout.
    pub fn free_spot(&self, p: Vec2) -> Vec2 {
        let a = p / 2.0;
        if !self.blocked(a) && a.x > 0.0 && a.y > 0.0 && a.x < AW as f32 && a.y < AH as f32 {
            return p;
        }
        for r in (4..400).step_by(4) {
            for k in 0..(r / 2).max(8) {
                let t = k as f32 / (r / 2).max(8) as f32 * std::f32::consts::TAU;
                let c = a + vec2(t.cos(), t.sin()) * r as f32;
                if c.x > BAND_W && c.x < AW as f32 - BAND_E && c.y > BAND_N && c.y < AH as f32 - BAND_S && self.roomy(c)
                {
                    return c * 2.0;
                }
            }
        }
        self.arrival(0).0 * 2.0
    }

    /// Which exit the hero (render pixels) has walked out of, if any.
    pub fn exit_at(&self, p: Vec2) -> Option<usize> {
        let a = p / 2.0;
        self.exits.iter().position(|e| match e.side {
            Side::N => a.y < 6.0 && a.x >= e.lo && a.x <= e.hi,
            Side::S => a.y > AH as f32 - 2.0 && a.x >= e.lo && a.x <= e.hi,
            Side::W => a.x < 4.0 && a.y >= e.lo && a.y <= e.hi,
            Side::E => a.x > AW as f32 - 4.0 && a.y >= e.lo && a.y <= e.hi,
        })
    }

    /// Where the hero appears (art pixels) after coming in through exit `i`, and the angle they face.
    pub fn arrival(&self, i: usize) -> (Vec2, f32) {
        let e = &self.exits[i];
        let mid = (e.lo + e.hi) / 2.0;
        let p = match e.side {
            Side::N => vec2(mid, BAND_N + 6.0),
            Side::S => vec2(mid, AH as f32 - BAND_S - 6.0),
            Side::W => vec2(BAND_W + 10.0, mid),
            Side::E => vec2(AW as f32 - BAND_E - 10.0, mid),
        };
        (p, e.side.inward_angle())
    }
}

// ---------------------------------------------------------------------------------------------------------------
// ground painting
// ---------------------------------------------------------------------------------------------------------------

fn band(pal: &[Rgb], v: f32, x: i32, y: i32) -> Rgb {
    let n = pal.len() as f32;
    let k = (v * n + dither(x, y) * 0.5).floor() as i32;
    pal[k.clamp(0, pal.len() as i32 - 1) as usize]
}

fn terrain(theme: Theme, x: i32, y: i32, seed: u32) -> Rgb {
    terrain_with(theme, x, y, seed, fbm(x as f32, y as f32, 64.0, seed))
}

fn path_colors(theme: Theme) -> [Rgb; 4] {
    match theme {
        Theme::Forest => [[70, 52, 36], [92, 68, 46], [112, 84, 56], [132, 102, 70]],
        Theme::China => [[150, 142, 128], [172, 164, 148], [192, 184, 166], [212, 204, 184]],
        Theme::Outback => [[168, 128, 90], [190, 148, 104], [208, 168, 122], [224, 186, 140]],
        Theme::Cay => [[196, 176, 128], [210, 190, 142], [224, 206, 158], [236, 218, 174]],
        Theme::Pacific => [[104, 92, 80], [126, 112, 98], [148, 134, 114], [170, 156, 132]],
        Theme::Lotus => [[176, 150, 112], [200, 176, 136], [220, 198, 158], [236, 218, 182]],
        Theme::Downs => [[150, 140, 112], [176, 166, 134], [198, 190, 156], [218, 212, 180]],
        Theme::Viking => [[104, 92, 80], [126, 112, 96], [148, 132, 112], [168, 152, 128]],
        Theme::Egypt => [[170, 134, 90], [186, 150, 102], [200, 166, 114], [214, 182, 128]],
        Theme::Marble => [[140, 130, 116], [166, 154, 136], [190, 178, 158], [208, 196, 174]],
        Theme::Greece => [[170, 166, 154], [196, 192, 180], [220, 216, 204], [238, 234, 224]],
        Theme::Japan => [[140, 138, 132], [164, 162, 156], [188, 186, 180], [210, 208, 202]],
        Theme::Himalaya => [[96, 80, 62], [118, 98, 76], [140, 118, 90], [160, 138, 108]],
        Theme::Maya => [[112, 78, 50], [134, 96, 62], [156, 116, 76], [176, 138, 94]],
        Theme::Arctic => [[150, 166, 186], [176, 192, 210], [200, 214, 228], [222, 232, 242]],
    }
}

fn plaza_colors(theme: Theme) -> [Rgb; 4] {
    match theme {
        Theme::Forest | Theme::Maya | Theme::Downs => [[98, 96, 86], [120, 118, 104], [142, 140, 122], [164, 162, 140]],
        Theme::Japan => [[150, 148, 142], [188, 186, 178], [204, 202, 194], [220, 218, 212]],
        t => path_colors(t),
    }
}

fn dist_to_segment(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 == 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0) };
    ((p.0 - a.0 - t * dx).powi(2) + (p.1 - a.1 - t * dy).powi(2)).sqrt()
}

/// Smooth a polyline into many short segments (Catmull-Rom) so paths curve.
pub fn smooth_path(pts: &[(f32, f32)]) -> Vec<(f32, f32)> {
    if pts.len() < 3 {
        return pts.to_vec();
    }
    let mut out = Vec::new();
    for i in 0..pts.len() - 1 {
        let p0 = pts[i.saturating_sub(1)];
        let (p1, p2) = (pts[i], pts[i + 1]);
        let p3 = pts[(i + 2).min(pts.len() - 1)];
        for k in 0..12 {
            let t = k as f32 / 12.0;
            let f = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * ((2.0 * b)
                    + (-a + c) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                    + (-a + 3.0 * b - 3.0 * c + d) * t * t * t)
            };
            out.push((f(p0.0, p1.0, p2.0, p3.0), f(p0.1, p1.1, p2.1, p3.1)));
        }
    }
    out.push(*pts.last().unwrap());
    out
}

fn stamp_flower(cv: &mut Cv, x: i32, y: i32, petal: Rgb) {
    cv.set(x, y + 1, [40, 96, 44]);
    cv.set(x, y, petal);
    cv.set(x - 1, y - 1, petal);
    cv.set(x + 1, y - 1, petal);
    cv.set(x, y - 2, petal);
    cv.set(x, y - 1, [250, 214, 72]);
}

fn stamp_tuft(cv: &mut Cv, x: i32, y: i32, light: Rgb, dark: Rgb) {
    cv.set(x, y, dark);
    cv.set(x, y - 1, light);
    cv.set(x + 1, y - 2, light);
    cv.set(x - 1, y - 1, dark);
}

fn stamp_pebble(cv: &mut Cv, x: i32, y: i32, base: Rgb) {
    let p = ramp(base);
    cv.rect(x, y, 3, 2, p[2]);
    cv.set(x, y, p[3]);
    cv.rect(x + 1, y + 2, 3, 1, shade(p[1], 0.9));
}

/// One frame of a room's ground.
#[allow(dead_code)]
pub fn paint_ground(room: &Room, phase: u32) -> Cv {
    paint_rest(room, paint_base(room), phase)
}

/// Ground that decoration may cover: just not water.
fn cv_is_ground_light(room: &Room, x: i32, y: i32) -> bool {
    !room.in_water(x as f32, y as f32)
}

/// Decoration stays off paths, plazas and decks so those read cleanly.
fn cv_is_ground(room: &Room, x: i32, y: i32) -> bool {
    let (fx, fy) = (x as f32, y as f32);
    if room.decks.iter().any(|d| fx >= d.x0 - 2.0 && fx <= d.x1 + 2.0 && fy >= d.y0 - 2.0 && fy <= d.y1 + 2.0) {
        return false;
    }
    if room.plazas.iter().any(|(r, _)| fx >= r.x0 - 2.0 && fx <= r.x1 + 2.0 && fy >= r.y0 - 2.0 && fy <= r.y1 + 2.0) {
        return false;
    }
    for path in &room.paths {
        let pts = smooth_path(path);
        if pts.windows(2).any(|w| dist_to_segment((fx, fy), w[0], w[1]) < room.path_w / 2.0 + 5.0) {
            return false;
        }
    }
    for p in &room.props {
        for f in props::footprint(p.kind) {
            if fx >= p.x + f.0 - 3.0 && fx <= p.x + f.2 + 3.0 && fy >= p.y + f.1 - 3.0 && fy <= p.y + f.3 + 3.0 {
                return false;
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------------------------------------------
// drawing
// ---------------------------------------------------------------------------------------------------------------

/// The ground shrunk tenfold with a box filter (graded, as RGBA bytes), for the world map.
fn thumb_bytes(cv: &Cv) -> (u16, u16, Vec<u8>) {
    let g = cv.graded();
    let (w, h) = (cv.w / 10, cv.h / 10);
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for ty in 0..h {
        for tx in 0..w {
            let mut sum = [0u32; 3];
            for dy in 0..10 {
                for dx in 0..10 {
                    let c = g.get(tx * 10 + dx, ty * 10 + dy).unwrap_or([0, 0, 0]);
                    for k in 0..3 {
                        sum[k] += c[k] as u32;
                    }
                }
            }
            px.extend([(sum[0] / 100) as u8, (sum[1] / 100) as u8, (sum[2] / 100) as u8, 255]);
        }
    }
    (w as u16, h as u16, px)
}

fn upload(w: u16, h: u16, rgba: &[u8], filter: FilterMode) -> Texture2D {
    let t = Texture2D::from_rgba8(w, h, rgba);
    t.set_filter(filter);
    t
}

/// A finished picture from a worker thread, waiting to become a texture.
enum Baked {
    Ground { room: usize, frame: usize, w: u16, h: u16, rgba: Vec<u8> },
    Thumb { room: usize, w: u16, h: u16, rgba: Vec<u8> },
    Sprite { key: (Kind, u32), w: u16, h: u16, rgba: Vec<u8>, ox: i32, oy: i32 },
}

/// The GPU side: one ground texture per room (two for rooms with moving water) and the prop sprites.
/// Frames in the water's wave loop.
const WATER_FRAMES: u32 = 4;

/// How many frames a room's water animation has: the redone rooms use more, cross-faded when drawn.
pub fn frames_for(room: &Room) -> usize {
    if room.water.is_empty() {
        1
    } else if hollows::redone(room.theme) {
        12
    } else {
        WATER_FRAMES as usize
    }
}

/// How opaque a tree's crown should be: `crown` is its area (left, top, right, bottom, art pixels) and `hero` is where
/// his feet are, behind the tree. The more of him the crown covers, the more it fades (never below half).
pub fn canopy_alpha(hero: Vec2, crown: (f32, f32, f32, f32)) -> f32 {
    let (hl, hr, ht, hb) = (hero.x - 8.0, hero.x + 8.0, hero.y - 36.0, hero.y);
    let across = (hr.min(crown.2) - hl.max(crown.0)).max(0.0) / 16.0;
    let down = (hb.min(crown.3) - ht.max(crown.1)).max(0.0) / 24.0;
    let cover = (across.min(1.0) * down.min(1.0)).clamp(0.0, 1.0);
    1.0 - 0.5 * cover * cover * (3.0 - 2.0 * cover)
}

impl Room {
    /// Index of the first prop that stands in front of a hero whose feet are at `y` (art pixels).
    pub fn split_at(&self, y: f32) -> usize {
        self.props.partition_point(|p| p.y <= y)
    }
}

/// Radius (render pixels) of a prop's contact shadow, or none for things that float or lie flat.
fn shadow_radius(kind: Kind, tex_w: f32) -> Option<f32> {
    use Kind::*;
    let w = match kind {
        Raft | Outrigger | Spinifex | Flags | Reed | Lantern | Barrel | Fern => return None,
        ForestTree | Cherry | Pine | Spruce | Birch | SnowPine | Palm | Cypress | Olive | Jungle | AncientOak | Gum => {
            tex_w * 0.3
        }
        Bamboo | Bush => tex_w * 0.34,
        k => {
            let fp = props::footprint(k);
            if fp.is_empty() {
                return None;
            }
            let (a, b) = fp.iter().fold((f32::MAX, f32::MIN), |(a, b), f| (a.min(f.0), b.max(f.2)));
            (b - a) * 0.55
        }
    };
    Some((w * 2.0).clamp(10.0, 300.0))
}

/// How far (radians) a prop rocks in the wind. Trunks are pinned at their base.
fn sway_of(kind: Kind) -> f32 {
    use Kind::*;
    match kind {
        ForestTree | Cherry | Olive | Jungle | AncientOak | Gum => 0.014,
        Pine | Spruce | Birch | SnowPine | Cypress => 0.009,
        Palm => 0.022,
        Bamboo | Reed => 0.03,
        Bush | Fern | Spinifex => 0.012,
        _ => 0.0,
    }
}

#[cfg(test)]
mod timing {
    use super::*;

    /// `BN_TIME=1 cargo test --release where_the_time_goes -- --nocapture` shows where loading time goes.
    #[test]
    fn where_the_time_goes() {
        if std::env::var_os("BN_TIME").is_none() {
            return;
        }
        let rooms = crate::rooms::build();
        let (mut tb, mut tr, mut tg) = (Duration::ZERO, Duration::ZERO, Duration::ZERO);
        for r in &rooms {
            let t = Instant::now();
            let base = paint_base(r);
            tb += t.elapsed();
            let t = Instant::now();
            let cv = paint_rest(r, base, 0);
            tr += t.elapsed();
            let t = Instant::now();
            let _ = cv.graded().rgba_bytes();
            tg += t.elapsed();
        }
        eprintln!("base {tb:?} rest {tr:?} grade {tg:?}");
    }
}

#[cfg(test)]
mod strobe_probe {
    use super::*;

    /// Prints how much each water frame differs from the next (a steady sea changes a little every frame).
    #[test]
    fn probe_water_frames() {
        let Ok(r) = std::env::var("BN_PROBE") else { return };
        if r == "list" {
            for (i, rm) in crate::rooms::build().iter().enumerate() {
                if !rm.water.is_empty() {
                    eprintln!("water room {i} {:?}", rm.theme);
                }
            }
            return;
        }
        let rooms = crate::rooms::build();
        let room = &rooms[r.parse::<usize>().unwrap()];
        let n = frames_for(room) as u32;
        let frames: Vec<Cv> = (0..n).map(|p| paint_ground(room, p)).collect();
        for i in 0..n as usize {
            let (a, b) = (&frames[i], &frames[(i + 1) % n as usize]);
            let (mut diff, mut lum, mut cnt) = (0.0f64, 0.0f64, 0.0f64);
            for y in 0..AH {
                for x in 0..AW {
                    if let (Some(p), Some(q)) = (a.get(x, y), b.get(x, y)) {
                        let l = |c: Rgb| c[0] as f64 * 0.3 + c[1] as f64 * 0.59 + c[2] as f64 * 0.11;
                        diff += (l(p) - l(q)).abs();
                        lum += l(p);
                        cnt += 1.0;
                    }
                }
            }
            let mut reg = 0.0f64;
            for y in 150..250 {
                for x in 10..150 {
                    if let Some(c) = a.get(x, y) {
                        reg += c[0] as f64 * 0.3 + c[1] as f64 * 0.59 + c[2] as f64 * 0.11;
                    }
                }
            }
            eprintln!("frame {i}: left-sea luminance {:.2}", reg / 14000.0);
            eprintln!("frame {i}: mean luminance {:.2}, mean change to next {:.2}", lum / cnt, diff / cnt);
        }
    }
}

#[cfg(test)]
mod hero_tests {
    use super::*;

    #[test]
    fn a_crown_fades_only_while_it_hides_the_hero() {
        let crown = (100.0, 40.0, 140.0, 100.0);
        let hidden = canopy_alpha(vec2(120.0, 90.0), crown);
        let beside = canopy_alpha(vec2(60.0, 90.0), crown);
        let far = canopy_alpha(vec2(120.0, 260.0), crown);
        assert!((0.49..0.6).contains(&hidden), "{hidden}");
        assert_eq!(beside, 1.0);
        assert_eq!(far, 1.0);
        let edge = canopy_alpha(vec2(139.0, 90.0), crown);
        assert!(edge > hidden && edge < 1.0, "the fade is gradual: {edge}");
    }

    #[test]
    fn a_high_jump_clears_a_low_obstacle_but_never_a_tree() {
        let rooms = crate::rooms::build();
        let room = rooms.iter().find(|r| r.props.iter().any(|p| p.kind == Kind::Rock)).expect("some room has a rock");
        let rock = room.props.iter().find(|p| p.kind == Kind::Rock).unwrap();
        let spot = vec2(rock.x, rock.y - 2.0);
        assert!(room.blocked(spot), "the rock blocks a hero on foot");
        assert!(room.blocked_at(spot, 10.0), "a hop that is lower than the rock does not clear it");
        assert!(!room.blocked_at(spot, 60.0), "a full jump clears a small rock");
        let tree = room.props.iter().find(|p| p.kind == Kind::ForestTree);
        if let Some(t) = tree {
            assert!(room.blocked_at(vec2(t.x, t.y - 2.0), 75.0), "no jump clears a tree");
        }
    }
}
