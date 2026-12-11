//! Rooms: one screen each, built from a painted ground, sprites that stand on it and a list of blocking
//! rectangles. Leaving through a gap in a room's border walks the hero into the next room.
//!
//! Coordinates here are art pixels (960x540, one art pixel is 2x2 render pixels) unless a function says
//! otherwise. `pos` of the hero in the game is in render pixels; `Room::resolve` converts.

use crate::canvas::*;
use crate::hollows;
use crate::props::{self, Kind};
use crate::rimelands;
use macroquad::prelude::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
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
    Rome,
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
    /// A raked sand arena ringed by a low stone kerb.
    Sand { cx: f32, cy: f32, rx: f32, ry: f32 },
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
                let wet = self.water.iter().any(|wt| wt.depth(x + 12.0, yc, self.seed) > 1.0);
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

/// The ground colour at a pixel, given the room's base noise `n` there (it varies slowly, so it can be shared by
/// neighbouring pixels).
fn terrain_with(theme: Theme, x: i32, y: i32, seed: u32, n: f32) -> Rgb {
    if hollows::redone(theme) {
        return hollows::terrain(theme, x, y, seed, n);
    }
    let (fx, fy) = (x as f32, y as f32);
    match theme {
        Theme::Forest => {
            let v = n * 1.3 - 0.2;
            let mut c = band(&[[22, 54, 36], [28, 66, 40], [35, 78, 45], [44, 92, 50]], v, x, y);
            // leaf litter and moss in drifts
            let m = vnoise(fx / 26.0, fy / 26.0, seed + 7);
            if m > 0.68 && rnd(x / 2, y / 2, seed) < 0.5 {
                c = [58, 104, 52];
            } else if m < 0.22 && rnd(x / 2, y / 2, seed + 1) < 0.35 {
                c = [74, 56, 36];
            }
            c
        }
        Theme::Pacific => {
            let v = n * 1.25 - 0.1;
            band(&[[56, 124, 74], [68, 140, 82], [82, 156, 92], [98, 170, 104]], v, x, y)
        }
        Theme::Cay => {
            let v = n * 1.2 - 0.1;
            band(&[[222, 204, 152], [232, 214, 164], [240, 224, 178], [246, 232, 192]], v, x, y)
        }
        Theme::Outback => {
            let v = n * 1.3 - 0.15;
            let mut c = band(&[[168, 92, 56], [182, 104, 64], [196, 118, 74], [208, 134, 88]], v, x, y);
            // drifts of dry grass on the red earth
            let m = vnoise(fx / 30.0, fy / 30.0, seed + 9);
            if m > 0.66 && rnd(x / 2, y / 2, seed) < 0.45 {
                c = [196, 170, 96];
            }
            c
        }
        Theme::China => {
            let v = n * 1.25 - 0.1;
            band(&[[84, 130, 76], [98, 146, 84], [114, 160, 92], [132, 172, 104]], v, x, y)
        }
        Theme::Lotus => {
            let v = n * 1.25 - 0.1;
            band(&[[78, 146, 84], [92, 162, 90], [108, 176, 98], [128, 188, 110]], v, x, y)
        }
        Theme::Downs => {
            let v = n * 1.25 - 0.1;
            band(&[[92, 142, 66], [106, 158, 72], [122, 172, 80], [140, 184, 92]], v, x, y)
        }
        Theme::Viking => {
            let v = n * 1.25 - 0.1;
            band(&[[66, 104, 72], [78, 118, 80], [90, 132, 88], [104, 146, 96]], v, x, y)
        }
        Theme::Egypt => {
            let v = n * 1.2 - 0.05;
            let mut c = band(&[[206, 172, 112], [218, 186, 124], [228, 200, 140], [238, 214, 158]], v, x, y);
            // long dune ripples
            let r = ((fx * 0.06 + fy * 0.045 + n * 9.0).sin() * 0.5 + 0.5) * 6.0;
            if (r % 1.0) > 0.86 && vnoise(fx / 40.0, fy / 40.0, seed + 3) > 0.35 {
                c = shade(c, 0.9);
            }
            c
        }
        Theme::Rome => {
            let v = n * 1.25 - 0.1;
            band(&[[96, 124, 60], [108, 138, 66], [122, 152, 72], [136, 164, 82]], v, x, y)
        }
        Theme::Greece => {
            let v = n * 1.25 - 0.1;
            band(&[[140, 144, 84], [154, 156, 92], [168, 168, 104], [184, 182, 120]], v, x, y)
        }
        Theme::Japan => {
            let v = n * 1.25 - 0.1;
            band(&[[70, 130, 84], [82, 146, 92], [96, 160, 102], [112, 172, 114]], v, x, y)
        }
        Theme::Arctic => {
            let v = n * 1.2 - 0.1;
            let mut c = band(&[[206, 222, 238], [220, 232, 246], [232, 242, 252], [244, 250, 255]], v, x, y);
            // wind-scoured drifts, a little bluer in the hollows
            let r = ((fx * 0.05 - fy * 0.035 + n * 8.0).sin() * 0.5 + 0.5) * 5.0;
            if (r % 1.0) > 0.84 && vnoise(fx / 36.0, fy / 36.0, seed + 4) > 0.3 {
                c = shade(c, 0.93);
            }
            c
        }
        Theme::Himalaya => {
            let v = n * 1.3 - 0.15;
            let mut c = band(&[[96, 112, 64], [112, 126, 72], [128, 140, 82], [146, 152, 96]], v, x, y);
            let m = vnoise(fx / 34.0, fy / 34.0, seed + 5);
            if m < 0.3 {
                c = band(&[[116, 100, 84], [132, 114, 94]], rnd(x / 2, y / 2, seed), x, y);
            }
            // snow drifts, more of it towards the mountains
            let snow = vnoise(fx / 22.0, fy / 22.0, seed + 9) + (1.0 - fy / 300.0).max(0.0) * 0.5;
            if snow > 0.98 {
                c = if snow > 1.08 { [238, 244, 252] } else { [214, 226, 242] };
            }
            c
        }
        Theme::Maya => {
            let v = n * 1.25 - 0.1;
            let mut c = band(&[[36, 90, 44], [46, 106, 52], [58, 122, 58], [72, 138, 66]], v, x, y);
            let m = vnoise(fx / 30.0, fy / 30.0, seed + 11);
            if m < 0.25 && rnd(x / 2, y / 2, seed) < 0.5 {
                c = [112, 78, 50];
            }
            c
        }
    }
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
        Theme::Rome => [[140, 130, 116], [166, 154, 136], [190, 178, 158], [208, 196, 174]],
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

/// The painted ground of a room. `phase` flips the sparkle on moving water.
/// The ground, plazas and paths: the same in every frame of the water loop.
fn paint_base(room: &Room) -> Cv {
    let mut cv = Cv::filled(AW, AH, [0, 0, 0]);
    let sd = room.seed;
    let grassy = matches!(
        room.theme,
        Theme::Downs
            | Theme::Rome
            | Theme::Greece
            | Theme::China
            | Theme::Japan
            | Theme::Lotus
            | Theme::Viking
            | Theme::Pacific
    );
    let grassy = grassy && !hollows::redone(room.theme);
    // the slow base noise is shared by each 2x2 block of pixels
    let mut row = vec![0.0f32; AW as usize / 2 + 1];
    for y in 0..AH {
        if y % 2 == 0 {
            for (i, v) in row.iter_mut().enumerate() {
                *v = fbm((i as i32 * 2 + 1) as f32, (y + 1) as f32, 64.0, sd);
            }
        }
        for x in 0..AW {
            let n = row[x as usize / 2];
            let mut c = terrain_with(room.theme, x, y, sd, n);
            if grassy {
                // lush and dry patches at a middle scale, and fine light blades, so open meadows are not flat
                let (fx, fy) = (x as f32, y as f32);
                let m = vnoise(fx / 46.0, fy / 40.0, sd + 77);
                if m > 0.64 {
                    c = mix(c, [54, 132, 66], 0.2);
                } else if m < 0.3 {
                    c = mix(c, [200, 188, 100], 0.18);
                }
                if rnd(x / 2, y, sd + 79) < 0.05 {
                    c = shade(c, 1.12);
                } else if rnd(x, y / 2, sd + 80) < 0.04 {
                    c = shade(c, 0.9);
                }
            }
            cv.set(x, y, c);
        }
    }
    let pc = path_colors(room.theme);
    let qc = plaza_colors(room.theme);

    // plazas first so paths run over them
    for (r, round) in &room.plazas {
        let (cx, cy) = ((r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0);
        for y in r.y0 as i32..=r.y1 as i32 {
            for x in r.x0 as i32..=r.x1 as i32 {
                let (dx, dy) = ((x as f32 - cx) / ((r.x1 - r.x0) / 2.0), (y as f32 - cy) / ((r.y1 - r.y0) / 2.0));
                let inside = if *round { dx * dx + dy * dy <= 1.0 } else { true };
                if !inside {
                    continue;
                }
                let edge = if *round {
                    dx * dx + dy * dy > 0.88
                } else {
                    (x as f32 - r.x0) < 2.0
                        || (r.x1 - x as f32) < 2.0
                        || (y as f32 - r.y0) < 2.0
                        || (r.y1 - y as f32) < 2.0
                };
                if hollows::redone(room.theme) {
                    cv.set(
                        x,
                        y,
                        if room.theme == Theme::Viking {
                            rimelands::plaza_pixel(x, y, edge, sd)
                        } else {
                            hollows::plaza_pixel(x, y, edge, sd)
                        },
                    );
                    continue;
                }
                if room.theme == Theme::Japan {
                    // raked gravel: soft ripples that swirl a little, inside a dark stone kerb
                    let wave = ((y as f32) * 0.8 + ((x as f32) / 11.0).sin() * 1.6).sin();
                    let mut c = if wave > 0.55 {
                        qc[1]
                    } else if rnd(x, y, sd) < 0.1 {
                        qc[3]
                    } else {
                        qc[2]
                    };
                    if edge {
                        c = [96, 94, 92];
                    }
                    cv.set(x, y, c);
                    continue;
                }
                let (tw, th) = (14, 10);
                let row = y.div_euclid(th);
                let off = if row % 2 == 0 { 0 } else { tw / 2 };
                let joint = (y.rem_euclid(th)) == th - 1 || (x + off).rem_euclid(tw) == tw - 1;
                let id = hash((x + off).div_euclid(tw), row, sd);
                let mut c = qc[if id % 5 == 0 {
                    3
                } else if id % 5 == 1 {
                    1
                } else {
                    2
                }];
                if joint {
                    c = qc[0];
                }
                if edge {
                    c = qc[0];
                }
                cv.set(x, y, c);
            }
        }
    }

    // paths: first the distance to the nearest part of the path, found segment by segment so that each
    // pixel is only compared with the pieces near it
    // each path's distance field; in the redone rooms the fields are merged with a smooth minimum so that roads
    // fuse into one surface at a junction instead of being painted one over the other
    let reach = room.path_w / 2.0 + 4.0;
    let field_of = |path: &Vec<(f32, f32)>| {
        let pts = smooth_path(path);
        let mut dist = vec![f32::MAX; (AW * AH) as usize];
        for w in pts.windows(2) {
            let (x0, x1) = (w[0].0.min(w[1].0) - reach, w[0].0.max(w[1].0) + reach);
            let (y0, y1) = (w[0].1.min(w[1].1) - reach, w[0].1.max(w[1].1) + reach);
            for y in (y0.max(0.0) as i32)..(y1.min(AH as f32 - 1.0) as i32) {
                for x in (x0.max(0.0) as i32)..(x1.min(AW as f32 - 1.0) as i32) {
                    let d = dist_to_segment((x as f32, y as f32), w[0], w[1]);
                    let k = (y * AW + x) as usize;
                    if d < dist[k] {
                        dist[k] = d;
                    }
                }
            }
        }
        dist
    };
    let mut fields: Vec<Vec<f32>> = Vec::new();
    for path in &room.paths {
        let f = field_of(path);
        match fields.last_mut() {
            Some(all) if hollows::redone(room.theme) => {
                for (a, b) in all.iter_mut().zip(f) {
                    *a = if *a == f32::MAX {
                        b
                    } else if b == f32::MAX {
                        *a
                    } else {
                        let h = (12.0 - (*a - b).abs()).max(0.0) / 12.0;
                        a.min(b) - h * h * 3.0
                    };
                }
            }
            _ => fields.push(f),
        }
    }
    for dist in &fields {
        for y in 0..AH {
            for x in 0..AW {
                let d = dist[(y * AW + x) as usize];
                if d > reach {
                    continue;
                }
                let wob = (vnoise(x as f32 / 10.0, y as f32 / 10.0, sd + 21) - 0.5) * 7.0;
                let half = room.path_w / 2.0 + wob;
                if d < half {
                    if hollows::redone(room.theme) {
                        let at = |xx: i32, yy: i32| {
                            let v = dist[(yy.clamp(0, AH - 1) * AW + xx.clamp(0, AW - 1)) as usize];
                            if v == f32::MAX { d + 1.5 } else { v }
                        };
                        let (gx, gy) = (at(x + 1, y) - at(x - 1, y), at(x, y + 1) - at(x, y - 1));
                        let len = (gx * gx + gy * gy).sqrt().max(0.001);
                        cv.set(
                            x,
                            y,
                            hollows::path_pixel(room.theme, d / half.max(1.0), (gx / len, gy / len), x, y, sd),
                        );
                        continue;
                    }
                    let edge = d > half - 2.0;
                    let n = rnd(x, y, sd + 4);
                    let c = if edge {
                        pc[0]
                    } else if d > half - 4.0 {
                        pc[1]
                    } else if n < 0.1 {
                        pc[3]
                    } else if n < 0.2 {
                        pc[1]
                    } else {
                        pc[2]
                    };
                    cv.set(x, y, c);
                }
            }
        }
    }

    cv
}

/// Everything after the ground, plazas and paths: water (the only part that changes from frame to frame), decks,
/// mountains, scattered detail, marks and the shaded border.
fn paint_rest(room: &Room, mut cv: Cv, phase: u32) -> Cv {
    let sd = room.seed;
    // water
    for w in &room.water {
        for y in 0..AH {
            for x in 0..AW {
                let d = w.depth(x as f32, y as f32, sd);
                let (fx, fy) = (x as f32, y as f32);
                if d > 0.0 {
                    if hollows::redone(room.theme) {
                        let frames = frames_for(room) as u32;
                        cv.set(
                            x,
                            y,
                            if room.theme == Theme::Viking {
                                rimelands::water(d, x, y, phase, frames, sd)
                            } else {
                                hollows::water(d, x, y, phase, frames, sd)
                            },
                        );
                        continue;
                    }
                    let deep = (d / if matches!(room.theme, Theme::Outback | Theme::Cay | Theme::Pacific) {
                        130.0
                    } else {
                        60.0
                    })
                    .clamp(0.0, 1.0);
                    let (shallow, dark): (Rgb, Rgb) = match room.theme {
                        Theme::Viking | Theme::Greece => ([72, 150, 186], [22, 64, 124]),
                        Theme::Japan => ([88, 160, 168], [38, 96, 120]),
                        Theme::Maya => ([60, 156, 150], [20, 80, 96]),
                        Theme::Arctic => ([150, 204, 226], [34, 86, 134]),
                        Theme::Outback | Theme::Cay | Theme::Pacific => ([96, 218, 206], [14, 90, 152]),
                        _ => ([80, 170, 196], [36, 104, 148]),
                    };
                    let mut c = band(
                        &[
                            mix(shallow, dark, deep),
                            mix(shallow, dark, deep * 0.8 + 0.1),
                            mix(shallow, dark, deep * 0.5),
                        ],
                        0.45 + deep * 0.5,
                        x,
                        y,
                    );
                    c = mix(c, shade(c, 0.85), vnoise(fx / 18.0, fy / 12.0, sd + 31));
                    // wave streaks that shift with the phase
                    let ph = phase as f32 * std::f32::consts::TAU / frames_for(room) as f32;
                    let wv = ((fx * 0.35 + fy * 0.12 + ph).sin() + (fy * 0.5 - fx * 0.11 - ph).sin()) * 0.5;
                    if wv > 0.93 {
                        c = mix(c, [226, 244, 255], 0.6);
                    }
                    // foam along the shore
                    if d < 5.0 {
                        let f = rnd((x + phase as i32 * 2) / 3, y / 2, sd);
                        if d < 2.0 || f < 0.4 {
                            c = [232, 244, 250];
                        } else {
                            c = mix(c, [200, 232, 244], 0.5);
                        }
                    }
                    cv.set(x, y, c);
                } else if d > -7.0 {
                    if hollows::redone(room.theme) {
                        let under = cv.get(x, y).unwrap_or([60, 120, 60]);
                        cv.set(
                            x,
                            y,
                            if room.theme == Theme::Viking {
                                rimelands::beach(d, x, y, sd, under)
                            } else {
                                hollows::beach(d, x, y, sd, under)
                            },
                        );
                        continue;
                    }
                    // a wet beach or rim of stones around the water
                    let sand: [Rgb; 3] = match room.theme {
                        Theme::Viking => [[150, 140, 122], [170, 158, 136], [188, 176, 150]],
                        Theme::Maya => [[150, 146, 126], [168, 164, 142], [184, 180, 156]],
                        Theme::Arctic => [[190, 206, 222], [212, 226, 238], [232, 242, 250]],
                        Theme::Outback | Theme::Cay => [[214, 192, 146], [230, 212, 166], [242, 228, 188]],
                        Theme::Pacific => [[70, 68, 70], [92, 88, 88], [116, 112, 108]],
                        _ => [[158, 140, 100], [182, 164, 118], [200, 182, 134]],
                    };
                    let c = if d > -2.0 {
                        sand[0]
                    } else if d > -4.5 {
                        sand[1]
                    } else {
                        sand[2]
                    };
                    cv.set(x, y, mix(c, terrain(room.theme, x, y, sd), (rnd(x, y, sd + 2) * 0.3).max(0.0)));
                }
            }
        }
    }

    // decks and bridges
    let wet = |x: i32, y: i32| room.in_water(x as f32, y as f32);
    for d in &room.decks {
        if hollows::redone(room.theme) {
            if room.theme == Theme::Viking {
                rimelands::deck(&mut cv, (d.x0, d.y0, d.x1, d.y1), sd, &wet);
            } else {
                hollows::deck(&mut cv, (d.x0, d.y0, d.x1, d.y1), sd, &wet);
            }
            continue;
        }
        let vertical = d.y1 - d.y0 > d.x1 - d.x0;
        let wood = if room.theme == Theme::Japan { ramp([176, 50, 40]) } else { ramp([138, 98, 62]) };
        for y in d.y0 as i32..d.y1 as i32 {
            for x in d.x0 as i32..d.x1 as i32 {
                let u = if vertical { y - d.y0 as i32 } else { x - d.x0 as i32 };
                let plank = u / 5;
                let side = if vertical {
                    (x as f32 - d.x0).min(d.x1 - x as f32)
                } else {
                    (y as f32 - d.y0).min(d.y1 - y as f32)
                };
                let c = if side < 2.0 {
                    wood[0]
                } else if u % 5 == 4 {
                    wood[1]
                } else if hash(plank, if vertical { 0 } else { 1 }, sd) % 3 == 0 {
                    wood[3]
                } else {
                    wood[2]
                };
                cv.set(x, y, c);
            }
        }
    }

    if room.marks.iter().any(|m| matches!(m, Mark::Mountains)) {
        paint_mountains(&mut cv, sd);
    }

    // worn ground round the big props, then scattered ground detail
    if hollows::redone(room.theme) {
        if room.theme == Theme::Viking {
            rimelands::skirts(&mut cv, &room.props, sd);
        } else {
            hollows::skirts(&mut cv, &room.props, sd);
        }
    }
    decorate(room, &mut cv);
    paint_marks(room, &mut cv);

    // the sides of a pier or bridge cast a little shadow on the water
    // the forest and the like fall into shadow towards the border
    let dark = match room.theme {
        Theme::Forest => 0.5,
        Theme::Maya => 0.38,
        Theme::Himalaya | Theme::Arctic => 0.2,
        Theme::Downs => 0.25,
        Theme::Lotus => 0.22,
        Theme::China => 0.3,
        Theme::Outback | Theme::Cay | Theme::Pacific => 0.28,
        Theme::Egypt | Theme::Greece => 0.18,
        _ => 0.3,
    };
    for y in 0..AH {
        for x in 0..AW {
            let dx = ((BAND_W + 26.0 - x as f32).max(0.0)).max((x as f32 - (AW as f32 - BAND_E - 26.0)).max(0.0));
            let dy = ((BAND_N + 26.0 - y as f32).max(0.0)).max((y as f32 - (AH as f32 - BAND_S - 26.0)).max(0.0));
            let d = dx.max(dy) / 26.0;
            if d > 0.0 {
                if let Some(c) = cv.get(x, y) {
                    let k = 1.0 - (d * dark).min(0.6) * (0.75 + 0.25 * dither(x, y) * 2.0);
                    cv.set(
                        x,
                        y,
                        [(c[0] as f32 * k) as u8, (c[1] as f32 * k) as u8, (c[2] as f32 * k * 1.03).min(255.0) as u8],
                    );
                }
            }
        }
    }
    cv
}

/// One frame of a room's ground.
#[allow(dead_code)]
pub fn paint_ground(room: &Room, phase: u32) -> Cv {
    paint_rest(room, paint_base(room), phase)
}

/// A snow-capped range along the top of the Himalayan room, with dark forest at its foot.
fn paint_mountains(cv: &mut Cv, seed: u32) {
    let ridge = |x: f32| {
        let k = (x / 150.0 + 0.6).sin().abs().powf(0.8) * 0.5
            + (x / 87.0 + 2.0).sin().abs().powf(1.2) * 0.35
            + vnoise(x / 30.0, 3.0, seed) * 0.3;
        86.0 - k * 74.0
    };
    for x in 0..AW {
        let top = ridge(x as f32);
        let slope = ridge(x as f32 + 7.0) - ridge(x as f32 - 7.0);
        for y in 0..100 {
            let fy = y as f32;
            if fy < top {
                let t = fy / 60.0;
                cv.set(x, y, mix([96, 150, 222], [176, 210, 244], t));
            } else {
                let depth = fy - top;
                let snow_line = 14.0 + vnoise(x as f32 / 14.0, fy / 9.0, seed + 2) * 18.0;
                // light comes from the upper left: slopes that rise to the right face it
                let lit = slope > 1.5;
                let dim = slope < -1.5;
                let c = if depth < snow_line {
                    if lit {
                        [250, 252, 255]
                    } else if dim {
                        [176, 194, 226]
                    } else {
                        [222, 232, 248]
                    }
                } else if fy > 82.0 + vnoise(x as f32 / 8.0, 1.0, seed) * 8.0 {
                    [30, 62, 56]
                } else if lit {
                    [136, 128, 140]
                } else if dim {
                    [74, 70, 96]
                } else {
                    [104, 98, 120]
                };
                let c = if rnd(x / 2, y / 2, seed) < 0.1 { shade(c, 0.93) } else { c };
                cv.set(x, y, c);
            }
        }
    }
}

fn paint_marks(room: &Room, cv: &mut Cv) {
    for m in &room.marks {
        match *m {
            Mark::Rampart { cx, cy, rx, ry, gap } => {
                hollows::rampart(cv, cx, cy, rx, ry, gap, &|x, y| !cv_is_ground_light(room, x, y));
            }
            Mark::Sand { cx, cy, rx, ry } => {
                for y in 0..AH {
                    for x in 0..AW {
                        let d = (((x as f32 - cx) / rx).powi(2) + ((y as f32 - cy) / ry).powi(2)).sqrt();
                        let t = (d - 1.0) * rx.min(ry);
                        if t > 5.0 {
                            continue;
                        }
                        let c = if t > 0.0 {
                            [150, 140, 126]
                        } else if t > -3.0 {
                            [212, 206, 190]
                        } else {
                            let rake = (x as f32 * 0.5 + y as f32 * 0.25).sin() > 0.7;
                            let n = rnd(x / 2, y / 2, room.seed);
                            let base: Rgb = if n < 0.2 { [214, 184, 124] } else { [226, 200, 142] };
                            if rake { shade(base, 0.92) } else { base }
                        };
                        cv.set(x, y, c);
                    }
                }
            }
            Mark::Seats { cx, cy, rx, ry } => {
                for y in 0..AH {
                    for x in 0..AW {
                        let (fx, fy) = (x as f32, y as f32);
                        if fy > cy {
                            continue;
                        }
                        let d = (((fx - cx) / rx).powi(2) + ((fy - cy) / ry).powi(2)).sqrt();
                        if d > 1.0 {
                            continue;
                        }
                        if d < 0.3 {
                            let c: Rgb =
                                if rnd(x / 3, y / 3, room.seed) < 0.3 { [210, 196, 170] } else { [222, 210, 184] };
                            cv.set(x, y, c);
                        } else {
                            let k = (d - 0.3) / 0.7 * 11.0;
                            let step = k as i32;
                            let f = k.fract();
                            let dark = (step * 2) as u8;
                            let base: Rgb = [226 - dark, 222 - dark, 208 - dark];
                            let c = if f < 0.18 {
                                shade(base, 0.78)
                            } else if f > 0.88 {
                                shade(base, 1.06)
                            } else {
                                base
                            };
                            cv.set(x, y, c);
                        }
                    }
                }
                for k in [-0.55f32, 0.0, 0.55] {
                    for i in 0..(ry as i32) {
                        let u = i as f32 / ry;
                        if u < 0.3 {
                            continue;
                        }
                        let (px, py) = (cx + k * u * rx * 0.9, cy - u * ry * 0.98);
                        cv.rect(px as i32 - 1, py as i32, 3, 1, [196, 184, 158]);
                    }
                }
            }
            Mark::Mountains => {}
            Mark::Pool { cx, cy, rx, ry } => {
                for y in (cy - ry - 10.0) as i32..(cy + ry + 10.0) as i32 {
                    for x in (cx - rx - 10.0) as i32..(cx + rx + 10.0) as i32 {
                        let (fx, fy) = (x as f32, y as f32);
                        let wob = (vnoise(fx / 7.0, fy / 7.0, room.seed + 61) - 0.5) * 0.18;
                        let d = (((fx - cx) / rx).powi(2) + ((fy - cy) / ry).powi(2)).sqrt() + wob;
                        if d < 0.78 {
                            // milky turquoise, paler towards the middle, with a few bright bubbles
                            let k = d / 0.78;
                            let mut c = mix([170, 244, 232], [64, 178, 190], k);
                            if rnd(x / 2, y / 2, room.seed + 62) < 0.04 {
                                c = [240, 255, 250];
                            }
                            cv.set(x, y, c);
                        } else if d < 1.0 {
                            // the crust: cream and rust-orange bands
                            let band = ((d - 0.78) / 0.22 * 3.0) as i32;
                            let c: Rgb = match band {
                                0 => [238, 222, 176],
                                1 => [226, 164, 88],
                                _ => [246, 236, 206],
                            };
                            cv.set(x, y, if rnd(x, y, room.seed + 63) < 0.15 { shade(c, 0.9) } else { c });
                        } else if d < 1.12 {
                            cv.set(x, y, [112, 92, 74]);
                        }
                    }
                }
            }
            Mark::Reef => {
                let coral: [Rgb; 5] =
                    [[236, 108, 140], [244, 152, 72], [160, 104, 196], [196, 206, 92], [96, 150, 226]];
                for y in 0..AH {
                    for x in 0..AW {
                        let (fx, fy) = (x as f32, y as f32);
                        let d = room.water.iter().map(|w| w.depth(fx, fy, room.seed)).fold(f32::MIN, f32::max);
                        if !(6.0..150.0).contains(&d)
                            || room
                                .decks
                                .iter()
                                .any(|r| fx >= r.x0 - 4.0 && fx <= r.x1 + 4.0 && fy >= r.y0 - 4.0 && fy <= r.y1 + 4.0)
                        {
                            continue;
                        }
                        let Some(water) = cv.get(x, y) else { continue };
                        let patch = vnoise(fx / 15.0, fy / 15.0, room.seed + 51);
                        let fade = (d / 150.0).clamp(0.0, 1.0) * 0.32;
                        if patch > 0.57 + fade {
                            // a colony: each cell of nine pixels is one species, with a darker rim and light tips
                            let id = ((vnoise(fx / 80.0, fy / 80.0, room.seed + 7) * 5.0) as usize).min(4);
                            let c = coral[id];
                            let tip = rnd(x, y, room.seed + 3) < 0.22;
                            let c =
                                if patch > 0.66 + fade { if tip { shade(c, 1.18) } else { c } } else { shade(c, 0.72) };
                            cv.set(x, y, mix(water, c, 0.82));
                        } else if patch > 0.46 + fade * 0.5 && rnd(x / 2, y / 2, room.seed + 5) < 0.5 {
                            cv.set(x, y, mix(water, [34, 120, 84], 0.5));
                        }
                    }
                }
            }
            Mark::Pit { x0, y0, x1, y1 } => {
                for y in (y0 - 8.0) as i32..(y1 + 8.0) as i32 {
                    for x in (x0 - 8.0) as i32..(x1 + 8.0) as i32 {
                        let (fx, fy) = (x as f32, y as f32);
                        let inside = fx >= x0 && fx <= x1 && fy >= y0 && fy <= y1;
                        let c: Rgb = if inside {
                            // trenches: raised earth walls between the lanes the soldiers stand in
                            let lane = ((fx - x0) / 52.0).fract();
                            let n = rnd(x / 2, y / 2, room.seed);
                            if lane < 0.1 {
                                [150, 110, 76]
                            } else if n < 0.2 {
                                [176, 134, 96]
                            } else {
                                [190, 150, 108]
                            }
                        } else if fy < y0 || fx < x0 {
                            [226, 196, 150]
                        } else {
                            [120, 90, 64]
                        };
                        cv.set(x, y, c);
                    }
                }
            }
            Mark::Chasm { x0 } => {
                for y in 0..AH {
                    let rim =
                        x0 + (vnoise(y as f32 / 14.0, 3.0, room.seed) - 0.5) * 22.0 + (y as f32 / 37.0).sin() * 6.0;
                    for x in (rim - 8.0).max(0.0) as i32..AW {
                        let t = x as f32 - rim;
                        let c = if t < -4.0 {
                            [138, 128, 108]
                        } else if t < 0.0 {
                            [96, 88, 76]
                        } else {
                            let deep = (t / 120.0).clamp(0.0, 1.0);
                            let haze = vnoise(x as f32 / 30.0, y as f32 / 20.0, room.seed + 3);
                            mix(mix([40, 50, 84], [18, 22, 48], deep), [150, 170, 200], haze * 0.35 * (1.0 - deep))
                        };
                        cv.set(x, y, c);
                    }
                }
            }
            Mark::ChalkHorse { x, y, s } => hollows::chalk_horse(cv, x, y, s),
        }
    }
}

/// Ground that decoration may cover: just not water.
fn cv_is_ground_light(room: &Room, x: i32, y: i32) -> bool {
    !room.in_water(x as f32, y as f32)
}

fn decorate(room: &Room, cv: &mut Cv) {
    let sd = room.seed;
    let ok = |room: &Room, x: i32, y: i32| {
        !room.in_water(x as f32, y as f32)
            && !(room.marks.iter().any(|m| matches!(m, Mark::Mountains)) && y < 100)
            && cv_is_ground(room, x, y)
    };
    if hollows::redone(room.theme) {
        hollows::decorate(room.theme, sd, cv, &|x, y| ok(room, x, y));
        return;
    }
    let n = |k: u32| (hash(k as i32, 7, sd) % 10_000) as f32 / 10_000.0;
    let count = |c: u32| c;
    if matches!(room.theme, Theme::Downs | Theme::Rome | Theme::Greece | Theme::Lotus | Theme::Viking) {
        // drifts of wild flowers: a dozen small clusters in two or three colours each
        let palette: [Rgb; 5] = [[250, 250, 240], [250, 214, 70], [236, 120, 156], [150, 150, 240], [240, 150, 70]];
        for k in 0..12u32 {
            let (cx, cy) = (70.0 + n(900 + k) * 820.0, 70.0 + n(950 + k) * 400.0);
            let (c1, c2) = (palette[(k % 5) as usize], palette[((k + 2) % 5) as usize]);
            for j in 0..9u32 {
                let a = n(1000 + k * 13 + j) * std::f32::consts::TAU;
                let r = n(1300 + k * 13 + j).sqrt() * 20.0;
                let (x, y) = ((cx + a.cos() * r) as i32, (cy + a.sin() * r * 0.6) as i32);
                if ok(room, x, y) {
                    stamp_flower(cv, x, y, if j % 3 == 0 { c2 } else { c1 });
                }
            }
        }
    }
    match room.theme {
        Theme::Forest => {
            for i in 0..count(900) {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [60, 118, 62], [26, 62, 38]);
                }
            }
            for i in 0..45 {
                let (x, y) = (60 + (n(i * 7 + 400) * 840.0) as i32, 60 + (n(i * 7 + 401) * 420.0) as i32);
                if ok(room, x, y) {
                    let petals: [Rgb; 3] = [[226, 226, 236], [214, 150, 220], [240, 210, 90]];
                    stamp_flower(cv, x, y, petals[(i % 3) as usize]);
                }
            }
            // mushrooms
            for i in 0..14 {
                let (x, y) = (60 + (n(i * 5 + 900) * 840.0) as i32, 60 + (n(i * 5 + 901) * 420.0) as i32);
                if ok(room, x, y) {
                    cv.rect(x, y, 2, 3, [226, 220, 200]);
                    cv.rect(x - 2, y - 2, 6, 2, [176, 48, 44]);
                    cv.set(x, y - 2, [240, 236, 226]);
                }
            }
        }
        Theme::Pacific => {
            for i in 0..700 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [110, 184, 100], [40, 100, 56]);
                }
            }
            for i in 0..36 {
                let (x, y) = (60 + (n(i * 7 + 400) * 840.0) as i32, 60 + (n(i * 7 + 401) * 420.0) as i32);
                if ok(room, x, y) {
                    stamp_flower(cv, x, y, if i % 3 == 0 { [236, 60, 56] } else { [250, 250, 240] });
                }
            }
            for i in 0..60 {
                let (x, y) = ((n(i * 5 + 3) * AW as f32) as i32, (n(i * 5 + 4) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_pebble(cv, x, y, [96, 92, 90]);
                }
            }
        }
        Theme::Cay => {
            for i in 0..260 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [150, 180, 92], [84, 124, 62]);
                }
            }
            for i in 0..90 {
                let (x, y) = ((n(i * 5 + 3) * AW as f32) as i32, (n(i * 5 + 4) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_pebble(cv, x, y, if i % 3 == 0 { [244, 190, 190] } else { [244, 236, 224] });
                }
            }
        }
        Theme::Outback => {
            for i in 0..520 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [206, 184, 104], [150, 120, 64]);
                }
            }
            for i in 0..30 {
                let (x, y) = (60 + (n(i * 7 + 400) * 840.0) as i32, 60 + (n(i * 7 + 401) * 420.0) as i32);
                if ok(room, x, y) {
                    let petals: [Rgb; 3] = [[250, 214, 60], [236, 236, 226], [210, 90, 150]];
                    stamp_flower(cv, x, y, petals[(i % 3) as usize]);
                }
            }
            for i in 0..70 {
                let (x, y) = ((n(i * 5 + 3) * AW as f32) as i32, (n(i * 5 + 4) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_pebble(cv, x, y, [150, 74, 46]);
                }
            }
        }
        Theme::China => {
            for i in 0..800 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [124, 176, 96], [54, 100, 62]);
                }
            }
            for i in 0..40 {
                let (x, y) = (60 + (n(i * 7 + 400) * 840.0) as i32, 60 + (n(i * 7 + 401) * 420.0) as i32);
                if ok(room, x, y) {
                    let petals: [Rgb; 3] = [[250, 250, 240], [240, 130, 160], [250, 210, 70]];
                    stamp_flower(cv, x, y, petals[(i % 3) as usize]);
                }
            }
            for i in 0..40 {
                let (x, y) = ((n(i * 5 + 3) * AW as f32) as i32, (n(i * 5 + 4) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_pebble(cv, x, y, [150, 150, 142]);
                }
            }
        }
        Theme::Lotus => {
            for i in 0..800 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [128, 196, 104], [52, 112, 64]);
                }
            }
            for i in 0..70 {
                let (x, y) = (60 + (n(i * 7 + 400) * 840.0) as i32, 60 + (n(i * 7 + 401) * 420.0) as i32);
                if ok(room, x, y) {
                    let petals: [Rgb; 4] = [[250, 150, 40], [250, 206, 60], [236, 110, 170], [250, 250, 244]];
                    stamp_flower(cv, x, y, petals[(i % 4) as usize]);
                }
            }
        }
        Theme::Downs => {
            for i in 0..800 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [138, 190, 96], [64, 112, 56]);
                }
            }
            for i in 0..50 {
                let (x, y) = (60 + (n(i * 7 + 400) * 840.0) as i32, 60 + (n(i * 7 + 401) * 420.0) as i32);
                if ok(room, x, y) {
                    let petals: [Rgb; 3] = [[250, 250, 240], [250, 224, 90], [196, 150, 230]];
                    stamp_flower(cv, x, y, petals[(i % 3) as usize]);
                }
            }
            for i in 0..30 {
                let (x, y) = ((n(i * 5 + 3) * AW as f32) as i32, (n(i * 5 + 4) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_pebble(cv, x, y, [214, 212, 200]);
                }
            }
        }
        Theme::Viking => {
            for i in 0..700 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [124, 164, 108], [58, 92, 66]);
                }
            }
            for i in 0..60 {
                let (x, y) = ((n(i * 5 + 3) * AW as f32) as i32, (n(i * 5 + 4) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_pebble(cv, x, y, [140, 140, 146]);
                }
            }
            for i in 0..30 {
                let (x, y) = (260 + (n(i * 9) * 640.0) as i32, 60 + (n(i * 9 + 1) * 420.0) as i32);
                if ok(room, x, y) {
                    stamp_flower(cv, x, y, if i % 2 == 0 { [250, 250, 244] } else { [190, 150, 230] });
                }
            }
        }
        Theme::Egypt => {
            for i in 0..90 {
                let (x, y) = ((n(i * 5) * AW as f32) as i32, (n(i * 5 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_pebble(cv, x, y, [176, 140, 96]);
                }
            }
            for i in 0..50 {
                let (x, y) = ((n(i * 5 + 700) * AW as f32) as i32, (n(i * 5 + 701) * AH as f32) as i32);
                if ok(room, x, y) {
                    cv.set(x, y, [120, 130, 70]);
                    cv.set(x + 1, y - 1, [120, 130, 70]);
                    cv.set(x - 1, y - 1, [120, 130, 70]);
                }
            }
        }
        Theme::Rome => {
            for i in 0..800 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y)
                    && !room
                        .plazas
                        .iter()
                        .any(|(r, _)| x as f32 > r.x0 && (x as f32) < r.x1 && y as f32 > r.y0 && (y as f32) < r.y1)
                {
                    stamp_tuft(cv, x, y, [150, 184, 92], [70, 100, 50]);
                }
            }
            for i in 0..50 {
                let (x, y) = (60 + (n(i * 7 + 400) * 840.0) as i32, 140 + (n(i * 7 + 401) * 360.0) as i32);
                if ok(room, x, y) {
                    stamp_flower(cv, x, y, if i % 2 == 0 { [236, 90, 80] } else { [250, 240, 200] });
                }
            }
        }
        Theme::Greece => {
            for i in 0..600 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [196, 196, 124], [112, 118, 72]);
                }
            }
            for i in 0..90 {
                let (x, y) = (50 + (n(i * 7 + 400) * 860.0) as i32, 80 + (n(i * 7 + 401) * 420.0) as i32);
                if ok(room, x, y) {
                    let c: [Rgb; 3] = [[250, 250, 250], [176, 120, 226], [236, 96, 90]];
                    stamp_flower(cv, x, y, c[(i % 3) as usize]);
                }
            }
        }
        Theme::Japan => {
            for i in 0..700 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [130, 188, 120], [54, 112, 70]);
                }
            }
            // fallen petals drift everywhere
            for i in 0..900 {
                let (x, y) = ((n(i * 3 + 5000) * AW as f32) as i32, (n(i * 3 + 5001) * AH as f32) as i32);
                if ok(room, x, y) {
                    let c = if i % 3 == 0 { [252, 214, 226] } else { [240, 150, 184] };
                    cv.set(x, y, c);
                    cv.set(x + 1, y, c);
                    if i % 2 == 0 {
                        cv.set(x, y + 1, shade(c, 0.9));
                    }
                }
            }
        }
        Theme::Himalaya => {
            for i in 0..500 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [176, 176, 104], [92, 104, 60]);
                }
            }
            for i in 0..70 {
                let (x, y) = ((n(i * 5 + 3) * AW as f32) as i32, 100 + (n(i * 5 + 4) * 420.0) as i32);
                if ok(room, x, y) {
                    stamp_pebble(cv, x, y, [124, 118, 118]);
                }
            }
            for i in 0..40 {
                let (x, y) = (50 + (n(i * 9) * 860.0) as i32, 120 + (n(i * 9 + 1) * 380.0) as i32);
                if ok(room, x, y) {
                    stamp_flower(cv, x, y, if i % 2 == 0 { [214, 96, 150] } else { [250, 244, 120] });
                }
            }
        }
        Theme::Maya => {
            for i in 0..900 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [96, 168, 76], [32, 80, 44]);
                }
            }
            for i in 0..40 {
                let (x, y) = (50 + (n(i * 9) * 860.0) as i32, 60 + (n(i * 9 + 1) * 420.0) as i32);
                if ok(room, x, y) {
                    stamp_flower(cv, x, y, if i % 2 == 0 { [250, 120, 60] } else { [240, 240, 110] });
                }
            }
        }
        Theme::Arctic => {
            for i in 0..260 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_pebble(cv, x, y, [196, 212, 230]);
                }
            }
        }
    }
    // the Japanese raked-gravel garden is painted with its plaza; nothing else to add here
    let _ = cv;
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

/// The world's pictures being painted in the background.
pub struct Baker {
    rx: mpsc::Receiver<Baked>,
    total: usize,
    got: usize,
    /// The sprites of room 0, which the title screen needs.
    first_keys: Vec<(Kind, u32)>,
}

impl Baker {
    /// How much has been uploaded, from 0 to 1.
    pub fn progress(&self) -> f32 {
        self.got as f32 / self.total.max(1) as f32
    }

    pub fn done(&self) -> bool {
        self.got >= self.total
    }

    /// Room 0 and everything in it is ready, enough for the title screen.
    pub fn title_ready(&self, gfx: &WorldGfx) -> bool {
        gfx.ground[0].iter().all(|f| f.is_some()) && self.first_keys.iter().all(|k| gfx.sprites.contains_key(k))
    }

    /// Turn finished pictures into textures for up to `budget`.
    pub fn pump(&mut self, gfx: &mut WorldGfx, budget: Duration) {
        let start = Instant::now();
        while self.got < self.total && start.elapsed() < budget {
            let Ok(msg) = self.rx.recv_timeout(Duration::from_millis(2)) else { break };
            self.got += 1;
            match msg {
                Baked::Ground { room, frame, w, h, rgba } => {
                    gfx.ground[room][frame] = Some(upload(w, h, &rgba, FilterMode::Nearest));
                }
                Baked::Thumb { room, w, h, rgba } => gfx.thumbs[room] = Some(upload(w, h, &rgba, FilterMode::Linear)),
                Baked::Sprite { key, w, h, rgba, ox, oy } => {
                    gfx.sprites.insert(key, (upload(w, h, &rgba, FilterMode::Nearest), ox, oy));
                }
            }
        }
    }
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

/// The world's pictures. While `Baker` is still working some are missing; anything missing is simply not drawn.
pub struct WorldGfx {
    ground: Vec<Vec<Option<Texture2D>>>,
    /// Small smooth copies of every room, for the world map.
    thumbs: Vec<Option<Texture2D>>,
    sprites: HashMap<(Kind, u32), (Texture2D, i32, i32)>,
}

impl WorldGfx {
    /// Start painting every room and sprite on background threads. Call `Baker::pump` each frame until it
    /// returns the finished `WorldGfx`; textures can only be made on the main thread, so that is where the
    /// finished pictures are uploaded.
    pub fn start_bake(rooms: Arc<Vec<Room>>) -> (WorldGfx, Baker) {
        let keys_of = |r: &Room| -> Vec<(Kind, u32)> {
            r.docks.iter().map(|d| (d.boat, 0)).chain(r.props.iter().map(|p| (p.kind, p.v))).collect()
        };
        // the title screen shows room 0, so it and its sprites are painted first
        let first_keys: Vec<(Kind, u32)> = {
            let mut seen = std::collections::HashSet::new();
            keys_of(&rooms[0]).into_iter().filter(|k| seen.insert(*k)).collect()
        };
        let mut keys = first_keys.clone();
        let mut seen: std::collections::HashSet<_> = keys.iter().copied().collect();
        for r in rooms.iter() {
            for k in keys_of(r) {
                if seen.insert(k) {
                    keys.push(k);
                }
            }
        }
        let frames_of = frames_for;
        let total = rooms.iter().map(|r| frames_of(r) + 1).sum::<usize>() + keys.len();
        let (tx, rx) = mpsc::channel();
        let next = Arc::new(AtomicUsize::new(0));
        let keys = Arc::new(keys);
        // job order: room 0, its sprites, the other rooms, the other sprites
        let n_first = first_keys.len();
        let n_jobs = rooms.len() + keys.len();
        let job = move |i: usize, rooms_len: usize| -> (bool, usize) {
            // (is a room, index into rooms or keys)
            if i == 0 {
                (true, 0)
            } else if i <= n_first {
                (false, i - 1)
            } else if i < n_first + rooms_len {
                (true, i - n_first)
            } else {
                (false, i - rooms_len)
            }
        };
        let workers = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).max(1);
        for _ in 0..workers {
            let (tx, next, rooms, keys) = (tx.clone(), next.clone(), rooms.clone(), keys.clone());
            std::thread::spawn(move || {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= n_jobs {
                        break;
                    }
                    let (is_room, idx) = job(i, rooms.len());
                    if is_room {
                        let r = &rooms[idx];
                        let mut base = Some(paint_base(r));
                        for f in 0..frames_of(r) {
                            let b = if f + 1 == frames_of(r) {
                                base.take().expect("base is kept until the last frame")
                            } else {
                                base.clone().expect("base is kept until the last frame")
                            };
                            let cv = paint_rest(r, b, f as u32);
                            if f == 0 {
                                let (w, h, rgba) = thumb_bytes(&cv);
                                if tx.send(Baked::Thumb { room: idx, w, h, rgba }).is_err() {
                                    return;
                                }
                            }
                            let rgba = cv.graded().rgba_bytes();
                            let msg = Baked::Ground { room: idx, frame: f, w: cv.w as u16, h: cv.h as u16, rgba };
                            if tx.send(msg).is_err() {
                                return;
                            }
                        }
                    } else {
                        let key = keys[idx];
                        let sp = props::sprite(key.0, key.1);
                        let rgba = sp.cv.graded().rgba_bytes();
                        let msg =
                            Baked::Sprite { key, w: sp.cv.w as u16, h: sp.cv.h as u16, rgba, ox: sp.ox, oy: sp.oy };
                        if tx.send(msg).is_err() {
                            return;
                        }
                    }
                }
            });
        }
        let gfx = WorldGfx {
            ground: rooms.iter().map(|r| (0..frames_of(r)).map(|_| None).collect()).collect(),
            thumbs: vec![None; rooms.len()],
            sprites: HashMap::new(),
        };
        (gfx, Baker { rx, total, got: 0, first_keys })
    }

    pub fn draw_ground(&self, room: usize, t: f32) {
        let frames = &self.ground[room];
        let n = frames.len();
        let params =
            || DrawTextureParams { dest_size: Some(vec2(AW as f32 * 2.0, AH as f32 * 2.0)), ..Default::default() };
        // the longer animations flow: this frame, with the next one faded in over it
        let speed = if n > 4 { 3.0 } else { 3.2 };
        let f = t * speed;
        let i = (f as usize) % n;
        let Some(tex) = &frames[i] else { return };
        draw_texture_ex(tex, 0.0, 0.0, WHITE, params());
        if n > 4 {
            if let Some(next) = &frames[(i + 1) % n] {
                draw_texture_ex(next, 0.0, 0.0, Color::new(1.0, 1.0, 1.0, f.fract()), params());
            }
        }
    }

    /// A room's picture at menu size (x, y, w, h in menu units), for the world map.
    pub fn draw_thumb(&self, room: usize, x: f32, y: f32, w: f32, h: f32) {
        let Some(thumb) = &self.thumbs[room] else { return };
        draw_texture_ex(thumb, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    }

    /// Draw one sprite with its anchor at (x, y) art pixels.
    pub fn draw_sprite(&self, kind: Kind, v: u32, x: f32, y: f32) {
        let Some((tex, ox, oy)) = self.sprites.get(&(kind, v)) else { return };
        let (px, py) = ((x.round() - *ox as f32) * 2.0, (y.round() - *oy as f32) * 2.0);
        draw_texture_ex(
            tex,
            px,
            py,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(tex.width() * 2.0, tex.height() * 2.0)), ..Default::default() },
        );
    }

    /// Draw props `range` of a room (they are sorted by depth, so the caller splits around the hero).
    pub fn draw_props(&self, room: &Room, range: std::ops::Range<usize>, t: f32, hero: Option<Vec2>) {
        for p in &room.props[range] {
            let Some((tex, ox, oy)) = self.sprites.get(&(p.kind, p.v)) else { continue };
            let (x, y) = (((p.x.round() as i32 - ox) * 2) as f32, ((p.y.round() as i32 - oy) * 2) as f32);
            if x > 1920.0 || y > 1080.0 || x + tex.width() * 2.0 < 0.0 || y + tex.height() * 2.0 < 0.0 {
                continue;
            }
            // a soft contact shadow, thrown a little to the right and down from the upper-left light
            if let Some(rx) = shadow_radius(p.kind, tex.width()) {
                let (bx, by) = (p.x * 2.0 + rx * 0.5, p.y * 2.0 - 2.0);
                for (k, a) in [(1.0, 0.07), (0.82, 0.07), (0.6, 0.08)] {
                    draw_ellipse(bx, by, rx * k, (rx * 0.26).min(24.0) * k, 0.0, Color::new(0.02, 0.05, 0.1, a));
                }
            }
            let (w, h) = (tex.width() * 2.0, tex.height() * 2.0);
            let sway = sway_of(p.kind);
            let (mut dy, mut dh) = (y, h);
            if matches!(p.kind, Kind::Elephant | Kind::Yak | Kind::Bison | Kind::SnowMonkey) {
                // slow breathing: the body swells a little, the feet stay put
                let k = 0.014 * (t * 1.3 + p.x * 0.1).sin();
                dh = h * (1.0 + k);
                dy = y + h - dh;
            }
            // a crown that hides the hero turns see-through so that he can be seen
            let tint = match hero {
                Some(h) if props::has_canopy(p.kind) => {
                    // (the sprite's corners and top edge are empty, so the crown is a little smaller than its picture)
                    let (l, tp) = (p.x - *ox as f32, p.y - *oy as f32);
                    let crown = (l + tex.width() * 0.12, tp + 12.0, l + tex.width() * 0.88, p.y - 12.0);
                    Color::new(1.0, 1.0, 1.0, canopy_alpha(h, crown))
                }
                _ => WHITE,
            };
            draw_texture_ex(
                tex,
                x,
                dy,
                tint,
                DrawTextureParams {
                    dest_size: Some(vec2(w, dh)),
                    rotation: sway * (t * 1.15 + p.x * 0.07 + p.y * 0.031).sin(),
                    pivot: Some(vec2(p.x.round() * 2.0, p.y.round() * 2.0)),
                    ..Default::default()
                },
            );
        }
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
