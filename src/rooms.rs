//! The rooms of the world and how they connect.
//!
//! Rooms are grouped in clusters (the Green Hollows, the Rimelands, ...). `LINKS` lists every walk-through
//! connection once; both exits are made from it, so they always match. Boats connect the rest through the
//! docks. Room ids are stored in saves: only ever add new ids at the end.

use crate::ambient::Ambient;
use crate::canvas::{hash, rnd};
use crate::creatures::{Spawn, Species};
use crate::props::{self, Kind};
use crate::world::*;

pub const ROOM_COUNT: usize = 56;
/// The room a new game, and an old save, starts in.
pub const FOREST: usize = 0;

pub const DEEP_WOOD: usize = 0;
pub const MISTLETOE_GROVE: usize = 1;
pub const HILLFORT: usize = 2;
pub const GIANTS_RING: usize = 3;
pub const GALE_HARBOR: usize = 4;
pub const MEAD_HALL: usize = 5;
pub const RUNE_RIDGE: usize = 6;
pub const EMBER_FORGE: usize = 7;
pub const GRAND_FORUM: usize = 8;
pub const HIGH_CITADEL: usize = 9;
pub const HIGH_MEADOWS: usize = 10;
pub const SAND_ARENA: usize = 11;
pub const AQUEDUCT_ROAD: usize = 12;
pub const LANTERN_HARBOR: usize = 13;
pub const STONE_THEATRE: usize = 14;
pub const ORACLE_CLIFF: usize = 15;
pub const WHITEWASH_HARBOR: usize = 16;
pub const REED_LANDING: usize = 17;
pub const GREAT_PEAKS: usize = 18;
pub const HALL_OF_PILLARS: usize = 19;
pub const VALLEY_OF_SLEEPERS: usize = 20;
pub const CLIFF_MONASTERY: usize = 21;
pub const PEARL_TOMB: usize = 22;
pub const STAIR_GHATS: usize = 23;
pub const LONG_WALL: usize = 24;
pub const VERMILION_PALACE: usize = 25;
pub const CLAY_ARMY: usize = 26;
pub const MIST_RIVER: usize = 27;
pub const SUNRISE_COVE: usize = 28;
pub const SACRED_PEAK: usize = 29;
pub const WHITE_HERON: usize = 30;
pub const QUIET_GARDEN: usize = 31;
pub const RED_PLAINS: usize = 32;
pub const GREAT_MONOLITH: usize = 33;
pub const SHELL_BEACH: usize = 34;
pub const CORAL_REEF: usize = 35;
pub const JUNGLE_SHORE: usize = 36;
pub const PLAZA_OF_STEPS: usize = 37;
pub const SACRED_SINKHOLE: usize = 38;
pub const STAR_TOWER: usize = 39;
pub const TIDE_LANDING: usize = 40;
pub const FERN_WOOD: usize = 41;
pub const STEAMING_VALE: usize = 42;
pub const STONE_GATE_ISLE: usize = 43;
pub const WATCHERS_ISLE: usize = 44;
pub const DOLPHIN_ISLE: usize = 45;
pub const SHRINE_ISLE: usize = 46;
pub const GREAT_RIVER: usize = 47;
pub const GLAZED_GATE: usize = 48;
pub const BRICK_MOUNTAIN: usize = 49;
pub const BULL_PALACE: usize = 50;
pub const CANAL_GARDENS: usize = 51;
pub const GREAT_LAKES: usize = 52;
pub const GREAT_PLAINS: usize = 53;
pub const GRAND_CANYON: usize = 54;
pub const FROZEN_SHORE: usize = 55;

/// Which cluster a room belongs to, for the banner under the room name.
pub fn cluster(id: usize) -> &'static str {
    match id {
        0..=3 => "THE GREEN HOLLOWS",
        4..=7 => "THE RIMELANDS",
        8 | 11..=13 => "THE MARBLE DOMINION",
        9 | 14..=16 | 45 | 46 => "THE OLIVE COAST",
        17..=20 | 47 => "THE GOLDEN RIVER",
        24..=27 => "THE CELESTIAL COURT",
        48..=51 => "THE TWIN RIVERS",
        52..=55 => "THE BROAD LANDS",
        28..=31 => "THE SUNRISE ISLES",
        32..=35 => "THE SOUTHERN REACH",
        36..=39 => "THE VINE KINGDOMS",
        40..=44 => "THE LONG CLOUD ISLES",
        _ => "THE LOTUS HEIGHTS",
    }
}

/// Walk-through connections: (room, side it leaves by, room it reaches). The second room's exit is on the
/// opposite side. The order here fixes each room's exit numbers.
const LINKS: &[(usize, Side, usize)] = &[
    (DEEP_WOOD, Side::E, MISTLETOE_GROVE),
    (DEEP_WOOD, Side::N, EMBER_FORGE),
    (MISTLETOE_GROVE, Side::N, RUNE_RIDGE),
    (MISTLETOE_GROVE, Side::S, HILLFORT),
    (HILLFORT, Side::S, GRAND_FORUM),
    (GALE_HARBOR, Side::E, MEAD_HALL),
    (GALE_HARBOR, Side::S, EMBER_FORGE),
    (MEAD_HALL, Side::S, RUNE_RIDGE),
    (RUNE_RIDGE, Side::W, EMBER_FORGE),
    (GRAND_FORUM, Side::E, HIGH_CITADEL),
    (HIGH_CITADEL, Side::E, HIGH_MEADOWS),
    (GRAND_FORUM, Side::S, SAND_ARENA),
    (SAND_ARENA, Side::E, STONE_THEATRE),
    (SAND_ARENA, Side::S, AQUEDUCT_ROAD),
    (AQUEDUCT_ROAD, Side::S, LANTERN_HARBOR),
    (AQUEDUCT_ROAD, Side::E, WHITEWASH_HARBOR),
    (HIGH_CITADEL, Side::S, STONE_THEATRE),
    (STONE_THEATRE, Side::E, ORACLE_CLIFF),
    (STONE_THEATRE, Side::S, WHITEWASH_HARBOR),
    (REED_LANDING, Side::E, GREAT_PEAKS),
    (REED_LANDING, Side::S, HALL_OF_PILLARS),
    (GREAT_PEAKS, Side::S, VALLEY_OF_SLEEPERS),
    (HALL_OF_PILLARS, Side::E, VALLEY_OF_SLEEPERS),
    (HIGH_MEADOWS, Side::S, CLIFF_MONASTERY),
    (HIGH_MEADOWS, Side::E, PEARL_TOMB),
    (CLIFF_MONASTERY, Side::E, STAIR_GHATS),
    (PEARL_TOMB, Side::S, STAIR_GHATS),
    (PEARL_TOMB, Side::E, LONG_WALL),
    (LONG_WALL, Side::S, VERMILION_PALACE),
    (LONG_WALL, Side::E, CLAY_ARMY),
    (CLAY_ARMY, Side::S, MIST_RIVER),
    (VERMILION_PALACE, Side::E, MIST_RIVER),
    (SUNRISE_COVE, Side::E, SACRED_PEAK),
    (SUNRISE_COVE, Side::S, WHITE_HERON),
    (SACRED_PEAK, Side::S, QUIET_GARDEN),
    (WHITE_HERON, Side::E, QUIET_GARDEN),
    (RED_PLAINS, Side::W, GREAT_MONOLITH),
    (GREAT_PEAKS, Side::E, GREAT_RIVER),
    (RED_PLAINS, Side::S, SHELL_BEACH),
    (JUNGLE_SHORE, Side::W, PLAZA_OF_STEPS),
    (JUNGLE_SHORE, Side::S, SACRED_SINKHOLE),
    (PLAZA_OF_STEPS, Side::S, STAR_TOWER),
    (SACRED_SINKHOLE, Side::W, STAR_TOWER),
    (CLIFF_MONASTERY, Side::S, BRICK_MOUNTAIN),
    (BRICK_MOUNTAIN, Side::E, GLAZED_GATE),
    (GLAZED_GATE, Side::S, BULL_PALACE),
    (GREAT_RIVER, Side::E, BULL_PALACE),
    (BULL_PALACE, Side::E, CANAL_GARDENS),
    (GREAT_PLAINS, Side::E, GREAT_LAKES),
    (GREAT_PLAINS, Side::N, GRAND_CANYON),
    (GREAT_PLAINS, Side::S, PLAZA_OF_STEPS),
    (GRAND_CANYON, Side::E, FROZEN_SHORE),
    (FROZEN_SHORE, Side::S, GREAT_LAKES),
];

fn opposite(s: Side) -> Side {
    match s {
        Side::N => Side::S,
        Side::S => Side::N,
        Side::E => Side::W,
        Side::W => Side::E,
    }
}

/// The exits of every room, built from `LINKS`.
fn exits() -> Vec<Vec<Exit>> {
    let mut out: Vec<Vec<Exit>> = vec![Vec::new(); ROOM_COUNT];
    for &(a, side, b) in LINKS {
        let gap = |s: Side| if matches!(s, Side::N | Side::S) { NS_GAP } else { WE_GAP };
        let (ia, ib) = (out[a].len(), out[b].len());
        let other = opposite(side);
        out[a].push(Exit { side, lo: gap(side).0, hi: gap(side).1, to: b, to_exit: ib });
        out[b].push(Exit { side: other, lo: gap(other).0, hi: gap(other).1, to: a, to_exit: ia });
    }
    out
}

struct B {
    room: Room,
    n: u32,
    /// Ground kept clear of scattered trees, such as the front of a gate.
    reserve: Vec<R>,
    /// Whether the picture of every large feature put here also keeps scattered props away (rooms already redone).
    clear_art: bool,
}

/// How far the picture of a large feature reaches: (half width, height above its anchor, depth below it).
fn art_reach(kind: Kind) -> Option<(f32, f32, f32)> {
    Some(match kind {
        Kind::Roundhouse => (56.0, 84.0, 6.0),
        Kind::AncientOak => (64.0, 106.0, 8.0),
        Kind::Barrow => (62.0, 58.0, 10.0),
        Kind::Trilithon => (44.0, 66.0, 6.0),
        Kind::StandingStone => (16.0, 66.0, 6.0),
        Kind::Cauldron => (24.0, 58.0, 6.0),
        Kind::Bonfire => (38.0, 34.0, 8.0),
        Kind::Barrel => (20.0, 28.0, 6.0),
        Kind::Longhouse => (96.0, 100.0, 6.0),
        Kind::Runestone => (26.0, 78.0, 6.0),
        Kind::ShipMound => (74.0, 86.0, 10.0),
        Kind::FeastTable => (56.0, 56.0, 4.0),
        Kind::Smithy => (78.0, 112.0, 6.0),
        Kind::HullOnSlip => (86.0, 92.0, 8.0),
        Kind::Naust => (64.0, 86.0, 6.0),
        Kind::FishRack => (56.0, 58.0, 6.0),
        Kind::Charcoal => (42.0, 50.0, 6.0),
        _ => return None,
    })
}

/// The strip of ground just inside an exit that nothing may block.
fn exit_zone(e: &Exit) -> R {
    match e.side {
        Side::N => R::new(e.lo - 6.0, 0.0, e.hi + 6.0, BAND_N + 74.0),
        Side::S => R::new(e.lo - 6.0, AH as f32 - BAND_S - 74.0, e.hi + 6.0, AH as f32),
        Side::W => R::new(0.0, e.lo - 6.0, BAND_W + 74.0, e.hi + 6.0),
        Side::E => R::new(AW as f32 - BAND_E - 74.0, e.lo - 6.0, AW as f32, e.hi + 6.0),
    }
}

impl B {
    fn new(id: usize, name: &'static str, theme: Theme, seed: u32, exits: &[Vec<Exit>]) -> B {
        B {
            room: Room {
                id,
                name,
                theme,
                seed,
                exits: exits[id].clone(),
                props: Vec::new(),
                solids: Vec::new(),
                soft: Vec::new(),
                water: Vec::new(),
                decks: Vec::new(),
                paths: Vec::new(),
                path_w: 30.0,
                plazas: Vec::new(),
                extra: Vec::new(),
                docks: Vec::new(),
                marks: Vec::new(),
                ambient: Vec::new(),
                critters: Vec::new(),
            },
            n: 0,
            reserve: Vec::new(),
            clear_art: false,
        }
    }

    fn rng(&mut self) -> f32 {
        self.n += 1;
        rnd(self.n as i32, 17, self.room.seed)
    }

    /// A pier on the west shore with a boat moored at its end: `y` is the pier's centre line.
    fn west_pier(&mut self, y: f32, boat: Kind, to: Vec<(usize, usize)>) {
        self.room.decks.push(R::new(104.0, y - 9.0, 270.0, y + 9.0));
        self.room.docks.push(Dock {
            stand: (150.0, y),
            berth: (112.0, y + 50.0),
            board: (112.0, y + 38.0),
            out: (-1.0, 0.0),
            boat,
            to,
        });
    }

    /// A pier on the south shore reaching down into the sea, with a boat moored beside its end.
    fn south_pier(&mut self, x: f32, boat: Kind, to: Vec<(usize, usize)>) {
        self.room.decks.push(R::new(x - 9.0, 330.0, x + 9.0, 496.0));
        self.room.docks.push(Dock {
            stand: (x, 462.0),
            berth: (x + 62.0, 494.0),
            board: (x + 50.0, 494.0),
            out: (0.0, 1.0),
            boat,
            to,
        });
    }

    /// A pier on the north shore reaching up into the sea.
    fn north_pier(&mut self, x: f32, boat: Kind, to: Vec<(usize, usize)>) {
        self.room.decks.push(R::new(x - 9.0, 44.0, x + 9.0, 210.0));
        self.room.docks.push(Dock {
            stand: (x, 88.0),
            berth: (x + 62.0, 56.0),
            board: (x + 50.0, 56.0),
            out: (0.0, -1.0),
            boat,
            to,
        });
    }

    /// The same on the east shore: a pier reaching east with a boat moored at its end.
    fn east_pier(&mut self, y: f32, boat: Kind, to: Vec<(usize, usize)>) {
        self.room.decks.push(R::new(690.0, y - 9.0, 856.0, y + 9.0));
        self.room.docks.push(Dock {
            stand: (810.0, y),
            berth: (848.0, y + 50.0),
            board: (848.0, y + 38.0),
            out: (1.0, 0.0),
            boat,
            to,
        });
    }

    /// A wandering animal that starts at (x, y) and roams within `range` of it.
    fn critter(&mut self, species: Species, x: f32, y: f32, range: f32) {
        self.room.critters.push(Spawn { species, x, y, range });
    }

    fn put(&mut self, kind: Kind, x: f32, y: f32) {
        // trees have 81 looks (see `hollows::crown`); everything else has up to eight
        let looks = if kind == Kind::ForestTree { 81 } else { 8 };
        let v = hash(x as i32, y as i32, self.room.seed) % looks;
        self.put_v(kind, x, y, v);
    }

    /// Like `put`, but with a chosen variant (a stone's shape, a house's lean-to).
    fn put_v(&mut self, kind: Kind, x: f32, y: f32, v: u32) {
        self.room.props.push(Prop { kind, x, y, v });
        if let (true, Some((hw, up, down))) = (self.clear_art, art_reach(kind)) {
            self.reserve.push(R::new(x - hw, y - up, x + hw, y + down));
        }
    }

    /// Whether a solid `kind` standing at (x, y) would leave room to walk around it.
    fn fits(&self, kind: Kind, x: f32, y: f32, pad: f32) -> bool {
        let r = &self.room;
        let fp = props::footprint(kind);
        let mine: Vec<R> =
            fp.iter().map(|f| R::new(x + f.0 - pad, y + f.1 - pad, x + f.2 + pad, y + f.3 + pad)).collect();
        let (minx, maxx) = (BAND_W + 4.0, AW as f32 - BAND_E - 4.0);
        let (miny, maxy) = (BAND_N + 4.0, AH as f32 - BAND_S - 2.0);
        if x < minx || x > maxx || y < miny + 6.0 || y > maxy {
            return false;
        }
        let hit = |a: &R, b: &R| a.x0 < b.x1 && a.x1 > b.x0 && a.y0 < b.y1 && a.y1 > b.y0;
        for e in &r.exits {
            let z = exit_zone(e);
            if mine.iter().any(|m| hit(m, &z)) {
                return false;
            }
        }
        for (pr, _) in &r.plazas {
            if mine.iter().any(|m| hit(m, pr)) {
                return false;
            }
        }
        for d in &r.decks {
            if mine.iter().any(|m| hit(m, d)) {
                return false;
            }
        }
        for e in r.extra.iter().chain(self.reserve.iter()) {
            if mine.iter().any(|m| hit(m, e)) {
                return false;
            }
        }
        // in the rooms already redone, a tree's crown must not hide a house or a stone either
        if self.clear_art {
            let reach = match kind {
                Kind::ForestTree | Kind::Cherry => Some((40.0, 84.0, 4.0)),
                Kind::Pine | Kind::Spruce | Kind::Birch => Some((38.0, 100.0, 4.0)),
                Kind::Bush => Some((18.0, 22.0, 2.0)),
                Kind::Rock => Some((16.0, 22.0, 2.0)),
                _ => None,
            };
            if let Some((hw, up, down)) = reach {
                let art = R::new(x - hw, y - up, x + hw, y + down);
                if self.reserve.iter().any(|e| hit(&art, e)) {
                    return false;
                }
            }
        }
        if r.in_water(x, y)
            || r.in_water(x, y - 10.0)
            || r.in_water(x - 14.0, y)
            || r.in_water(x + 14.0, y)
            || r.in_water(x, y + 8.0)
        {
            return false;
        }
        for path in &r.paths {
            let pts = smooth_path(path);
            if pts.windows(2).any(|w| seg_dist((x, y - 4.0), w[0], w[1]) < r.path_w / 2.0 + 16.0) {
                return false;
            }
        }
        for p in &r.props {
            for f in props::footprint(p.kind) {
                let o = R::new(p.x + f.0, p.y + f.1, p.x + f.2, p.y + f.3);
                if mine.iter().any(|m| hit(m, &o)) {
                    return false;
                }
            }
        }
        true
    }

    /// Scatter `count` props of the given kinds (chosen in turn by weight) inside `area`.
    fn scatter(&mut self, kinds: &[(Kind, f32)], count: usize, area: R, pad: f32) {
        let total: f32 = kinds.iter().map(|k| k.1).sum();
        let mut placed = 0;
        let mut tries = 0;
        while placed < count && tries < count * 60 {
            tries += 1;
            let (x, y) = (area.x0 + self.rng() * (area.x1 - area.x0), area.y0 + self.rng() * (area.y1 - area.y0));
            let mut pick = self.rng() * total;
            let mut kind = kinds[0].0;
            for (k, w) in kinds {
                if pick < *w {
                    kind = *k;
                    break;
                }
                pick -= w;
            }
            if self.fits(kind, x, y, pad) {
                self.put(kind, x, y);
                placed += 1;
            }
        }
    }

    /// Two staggered rows of trees along the given sides, except across the exits and over water.
    fn border(&mut self, sides: &[Side], kinds: &[(Kind, f32)], step: f32) {
        let total: f32 = kinds.iter().map(|k| k.1).sum();
        for &side in sides {
            for row in 0..2 {
                let len = if matches!(side, Side::N | Side::S) { AW as f32 } else { AH as f32 };
                let mut t = if row == 0 { 4.0 } else { 4.0 + step * 0.5 };
                while t < len {
                    let jitter = (self.rng() - 0.5) * step * 0.45;
                    let along = t + jitter;
                    let depth = (self.rng() - 0.5) * 5.0;
                    let (x, y) = match side {
                        Side::N => (along, if row == 0 { 30.0 } else { 47.0 } + depth),
                        Side::S => (along, if row == 0 { AH as f32 - 3.0 } else { AH as f32 - 20.0 } + depth),
                        Side::W => (if row == 0 { 8.0 } else { 25.0 } + depth, along),
                        Side::E => (if row == 0 { AW as f32 - 8.0 } else { AW as f32 - 25.0 } + depth, along),
                    };
                    t += step;
                    let in_gap =
                        self.room.exits.iter().any(|e| e.side == side && along > e.lo - 20.0 && along < e.hi + 20.0);
                    if in_gap || self.room.in_water(x, y - 6.0) || self.room.in_water(x, y) {
                        continue;
                    }
                    if self.clear_art && self.reserve.iter().any(|r| x > r.x0 && x < r.x1 && y > r.y0 && y < r.y1) {
                        continue;
                    }
                    let mut pick = self.rng() * total;
                    let mut kind = kinds[0].0;
                    for (k, w) in kinds {
                        if pick < *w {
                            kind = *k;
                            break;
                        }
                        pick -= w;
                    }
                    self.put(kind, x, y);
                }
            }
        }
    }

    /// Take away whatever stands in front of the door of a building the hero can enter, so that no door is blocked by a
    /// rock or a tree (the way to it is the strip below the building, as wide as its door).
    fn keep_doors_clear(&mut self) {
        let zones: Vec<(usize, R)> = self
            .room
            .props
            .iter()
            .enumerate()
            .filter(|(_, p)| crate::interior::enterable(p.kind))
            .map(|(i, p)| (i, R::new(p.x - 36.0, p.y - 4.0, p.x + 36.0, p.y + 36.0)))
            .collect();
        let hit = |a: &R, b: &R| a.x0 < b.x1 && a.x1 > b.x0 && a.y0 < b.y1 && a.y1 > b.y0;
        let mut i = 0;
        self.room.props.retain(|p| {
            let me = i;
            i += 1;
            let mine: Vec<R> =
                props::footprint(p.kind).iter().map(|f| R::new(p.x + f.0, p.y + f.1, p.x + f.2, p.y + f.3)).collect();
            crate::interior::enterable(p.kind)
                || !zones.iter().any(|(zi, z)| *zi != me && mine.iter().any(|m| hit(m, z)))
        });
    }

    fn done(mut self) -> Room {
        self.keep_doors_clear();
        self.room.finish();
        self.room
    }
}

fn seg_dist(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 == 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0) };
    ((p.0 - a.0 - t * dx).powi(2) + (p.1 - a.1 - t * dy).powi(2)).sqrt()
}

const WALK: R = R { x0: 44.0, y0: 56.0, x1: 916.0, y1: 500.0 };

/// Gap ranges: every gap on a north or south side is `NS_GAP`, on a west or east side `WE_GAP`.
const NS_GAP: (f32, f32) = (420.0, 540.0);
const WE_GAP: (f32, f32) = (210.0, 330.0);

/// A path from the middle of a gap to a point inside the room.
fn from_gap(e: &Exit, to: (f32, f32)) -> Vec<(f32, f32)> {
    let mid = (e.lo + e.hi) / 2.0;
    let start = match e.side {
        Side::N => (mid, 10.0),
        Side::S => (mid, AH as f32 - 10.0),
        Side::W => (10.0, mid),
        Side::E => (AW as f32 - 10.0, mid),
    };
    let m = ((start.0 + to.0) / 2.0, (start.1 + to.1) / 2.0 + (start.0 - to.0).abs().min(60.0) * 0.15);
    vec![start, m, to]
}

fn side_exit(b: &B, side: Side) -> Exit {
    b.room.exits.iter().find(|e| e.side == side).expect("room has that exit").clone()
}

fn deep_wood(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(DEEP_WOOD, "THE DEEP WOOD", Theme::Forest, 101, ex);
    b.clear_art = true;
    b.room.water.push(Water::Sea { edge: 150.0 });
    b.west_pier(310.0, Kind::Currach, vec![(GIANTS_RING, 0)]);
    b.room.path_w = 30.0;
    let c = (480.0, 280.0);
    // three tracks wander in to a worn crossing; none of them runs straight
    b.room.paths.push(vec![(480.0, 10.0), (492.0, 70.0), (466.0, 124.0), (488.0, 182.0), (470.0, 236.0), c]);
    b.room.paths.push(vec![
        (950.0, 270.0),
        (884.0, 258.0),
        (806.0, 284.0),
        (728.0, 266.0),
        (648.0, 292.0),
        (566.0, 270.0),
        c,
    ]);
    b.room.paths.push(vec![c, (424.0, 300.0), (356.0, 288.0), (304.0, 308.0), (272.0, 310.0)]);
    b.room.plazas.push((R::new(c.0 - 40.0, c.1 - 24.0, c.0 + 40.0, c.1 + 24.0), true));
    // a waymarker where the tracks meet
    b.put_v(Kind::StandingStone, 538.0, 252.0, 0);
    b.critter(Species::Deer, 700.0, 400.0, 70.0);
    b.critter(Species::Deer, 740.0, 420.0, 70.0);
    b.critter(Species::Hare, 360.0, 200.0, 50.0);
    b.critter(Species::Hare, 620.0, 130.0, 50.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::ForestTree, 0.86), (Kind::Bush, 0.14)], 23.0);
    let wood = R::new(236.0, 56.0, 916.0, 500.0);
    b.scatter(&[(Kind::ForestTree, 1.0)], 30, wood, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 16, wood, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 8, wood, 8.0);
    b.scatter(&[(Kind::Fern, 1.0)], 36, wood, 0.0);
    b.done()
}

fn mistletoe_grove(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(MISTLETOE_GROVE, "MISTLETOE GROVE", Theme::Forest, 111, ex);
    b.clear_art = true;
    b.room.path_w = 28.0;
    let c = (480.0, 298.0);
    // three tracks wander in and stop at the openings of the stone circle
    b.room.paths.push(vec![
        (480.0, 10.0),
        (466.0, 62.0),
        (494.0, 112.0),
        (474.0, 168.0),
        (486.0, 214.0),
        (480.0, 252.0),
    ]);
    b.room.paths.push(vec![
        (10.0, 270.0),
        (68.0, 258.0),
        (132.0, 284.0),
        (204.0, 268.0),
        (276.0, 288.0),
        (340.0, 276.0),
        (392.0, 298.0),
    ]);
    b.room.paths.push(vec![(480.0, 530.0), (494.0, 484.0), (468.0, 436.0), (488.0, 394.0), (480.0, 350.0)]);
    // the floor of the circle is bare worn stone
    b.room.plazas.push((R::new(c.0 - 56.0, c.1 - 30.0, c.0 + 56.0, c.1 + 30.0), true));
    b.reserve.push(R::new(380.0, 230.0, 580.0, 366.0));
    // a cauldron on its tripod at the heart, ringed by standing stones with the ways in left open
    b.put(Kind::Cauldron, c.0, c.1 + 10.0);
    for (k, deg) in [30.0f32, 135.0, 225.0, 330.0].iter().enumerate() {
        let a = deg.to_radians();
        b.put_v(Kind::StandingStone, c.0 + a.cos() * 98.0, c.1 + 8.0 + a.sin() * 56.0, k as u32);
    }
    b.critter(Species::Deer, 330.0, 400.0, 60.0);
    b.critter(Species::Hare, 660.0, 380.0, 50.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::ForestTree, 0.86), (Kind::Bush, 0.14)], 23.0);
    b.scatter(&[(Kind::ForestTree, 1.0)], 14, WALK, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 14, WALK, 8.0);
    b.scatter(&[(Kind::Fern, 1.0)], 40, WALK, 0.0);
    b.scatter(&[(Kind::Rock, 1.0)], 5, WALK, 8.0);
    b.done()
}

fn hillfort(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(HILLFORT, "HILLFORT OF THE CHALK HORSE", Theme::Downs, 121, ex);
    b.clear_art = true;
    b.room.path_w = 26.0;
    // one track winds from the north gate through both ramparts to the south gate
    b.room.paths.push(vec![
        (480.0, 10.0),
        (490.0, 66.0),
        (472.0, 118.0),
        (484.0, 164.0),
        (468.0, 214.0),
        (484.0, 262.0),
        (470.0, 312.0),
        (486.0, 366.0),
        (476.0, 418.0),
        (488.0, 462.0),
        (480.0, 530.0),
    ]);
    // two ringed ramparts with a ditch between, open where the track crosses them
    b.room.marks.push(Mark::Rampart { cx: 480.0, cy: 290.0, rx: 330.0, ry: 168.0, gap: 46.0 });
    b.room.marks.push(Mark::Rampart { cx: 480.0, cy: 290.0, rx: 262.0, ry: 128.0, gap: 46.0 });
    b.room.marks.push(Mark::ChalkHorse { x: 150.0, y: 104.0, s: 1.0 });
    // keep the whole figure clear of trees and bushes
    b.reserve.push(R::new(60.0, 52.0, 245.0, 142.0));
    b.reserve.push(R::new(420.0, 56.0, 540.0, 130.0));
    // the village inside the inner ring: four houses facing a fire, each with something against its wall
    b.put_v(Kind::Roundhouse, 330.0, 250.0, 0);
    b.put_v(Kind::Roundhouse, 392.0, 352.0, 1);
    b.put_v(Kind::Roundhouse, 600.0, 238.0, 2);
    b.put_v(Kind::Roundhouse, 650.0, 340.0, 3);
    b.put(Kind::Bonfire, 546.0, 306.0);
    b.put(Kind::Barrel, 590.0, 392.0);
    for (x, y) in [(800.0, 400.0), (846.0, 420.0), (170.0, 400.0)] {
        b.critter(Species::Sheep, x, y, 50.0);
    }
    b.critter(Species::Hare, 220.0, 240.0, 50.0);
    // gate stones beside the outer gap
    b.put_v(Kind::StandingStone, 434.0, 132.0, 0);
    b.put_v(Kind::StandingStone, 530.0, 132.0, 2);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::ForestTree, 0.78), (Kind::Bush, 0.22)], 25.0);
    let out = R::new(60.0, 60.0, 900.0, 490.0);
    b.scatter(&[(Kind::ForestTree, 1.0)], 8, out, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 12, out, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 6, out, 8.0);
    b.done()
}

fn giants_ring(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(GIANTS_RING, "THE RING OF GIANTS", Theme::Downs, 131, ex);
    b.clear_art = true;
    b.room.water.push(Water::Island { cx: 480.0, cy: 285.0, rx: 340.0, ry: 215.0 });
    b.east_pier(300.0, Kind::Currach, vec![(DEEP_WOOD, 0), (GALE_HARBOR, 0)]);
    b.room.path_w = 22.0;
    let c = (470.0, 290.0);
    // a winding way from the landing up to the opening of the ring
    b.room.paths.push(vec![
        (720.0, 300.0),
        (684.0, 288.0),
        (640.0, 306.0),
        (596.0, 292.0),
        (552.0, 302.0),
        (516.0, 296.0),
    ]);
    // the great ring: twelve places evenly round the island's heart, a gateway of paired uprights at every third and a
    // single stone between, open towards the landing. One gateway leans and one has fallen, so it looks as old as it is.
    let mut gate = 0;
    for k in 0..12 {
        let a = (k as f32 / 12.0 * 360.0 + 15.0).to_radians();
        if a.cos() > 0.6 {
            continue;
        }
        let (x, y) = (c.0 + a.cos() * 236.0, c.1 + 14.0 + a.sin() * 116.0);
        if k % 3 == 0 {
            let v = match gate {
                1 => 1,
                3 => 2,
                _ => 0,
            };
            gate += 1;
            b.put_v(Kind::Trilithon, x, y, v);
        } else {
            b.put_v(Kind::StandingStone, x, y, k as u32);
        }
    }
    // the altar stone alone in the middle
    b.put_v(Kind::StandingStone, c.0, c.1 + 14.0, 1);
    // a barrow on the north-east rise, and a few fallen and outlying stones
    b.put(Kind::Barrow, 718.0, 200.0);
    for (x, y) in [(210.0, 250.0), (236.0, 372.0), (420.0, 468.0), (556.0, 450.0), (440.0, 150.0)] {
        b.critter(Species::Sheep, x, y, 26.0);
    }
    b.border(&[Side::N, Side::S, Side::E], &[(Kind::Bush, 1.0)], 40.0);
    let isle = R::new(190.0, 130.0, 830.0, 440.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, isle, 10.0);
    b.done()
}

/// The mix of trees at the edge of the Rimelands: spruce and pine on the heights, birch in the lee, a boulder now and then.
const NORTH_WOOD: [(Kind, f32); 4] = [(Kind::Spruce, 0.42), (Kind::Pine, 0.26), (Kind::Birch, 0.2), (Kind::Bush, 0.12)];

fn gale_harbor(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(GALE_HARBOR, "GALE HARBOR", Theme::Viking, 202, ex);
    b.clear_art = true;
    b.room.water.push(Water::Sea { edge: 214.0 });
    b.west_pier(300.0, Kind::Longboat, vec![(GIANTS_RING, 0), (JUNGLE_SHORE, 0), (GREAT_LAKES, 0)]);
    b.room.path_w = 26.0;
    let s = side_exit(&b, Side::S);
    // the shore road: in from the east, winding past the hall, down to the pier
    b.room.paths.push(vec![
        (950.0, 272.0),
        (880.0, 292.0),
        (800.0, 284.0),
        (720.0, 306.0),
        (640.0, 296.0),
        (560.0, 312.0),
        (470.0, 298.0),
        (380.0, 308.0),
        (320.0, 298.0),
        (272.0, 300.0),
    ]);
    b.room.paths.push(from_gap(&s, (560.0, 312.0)));
    // the chieftain's hall above the road and a farm hall below it
    b.put_v(Kind::Longhouse, 690.0, 196.0, 0);
    b.put_v(Kind::Longhouse, 790.0, 424.0, 4 + 3);
    // boat sheds on the shingle, their mouths to the sea
    b.put_v(Kind::Naust, 330.0, 196.0, 0);
    b.put_v(Kind::Naust, 436.0, 176.0, 4);
    // stockfish drying in the wind off the water, and a mooring-side heap of barrels and creels
    b.put_v(Kind::FishRack, 338.0, 424.0, 1);
    for (x, y) in [(292.0, 338.0), (322.0, 346.0)] {
        b.put(Kind::Barrel, x, y);
    }
    b.put_v(Kind::Runestone, 548.0, 214.0, 0);
    b.put(Kind::Bonfire, 610.0, 360.0);
    b.critter(Species::Sheep, 560.0, 410.0, 40.0);
    b.critter(Species::Goat, 690.0, 372.0, 40.0);
    b.border(&[Side::N, Side::S, Side::E], &NORTH_WOOD, 34.0);
    let land = R::new(250.0, 56.0, 916.0, 500.0);
    b.scatter(&[(Kind::Spruce, 0.4), (Kind::Pine, 0.35), (Kind::Birch, 0.25)], 5, land, 14.0);
    b.scatter(&[(Kind::Rock, 0.7), (Kind::Boulder, 0.3)], 3, land, 8.0);
    b.scatter(&[(Kind::Bush, 1.0)], 3, land, 8.0);
    b.done()
}

fn mead_hall(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(MEAD_HALL, "THE MEAD HALL", Theme::Viking, 212, ex);
    b.clear_art = true;
    b.room.path_w = 28.0;
    let c = (490.0, 350.0);
    let (w, s) = (side_exit(&b, Side::W), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&w, c));
    b.room.paths.push(from_gap(&s, c));
    b.room.paths.push(vec![c, (496.0, 290.0), (492.0, 250.0), (500.0, 214.0)]);
    // the great hall at the head of the court, a lesser hall to each side
    b.put_v(Kind::Longhouse, 500.0, 190.0, 0);
    b.put_v(Kind::Longhouse, 170.0, 200.0, 1);
    b.put_v(Kind::Longhouse, 812.0, 224.0, 3 + 4);
    // the long tables set out for the feast, and the fire between them
    b.put_v(Kind::FeastTable, 330.0, 280.0, 0);
    b.put_v(Kind::FeastTable, 650.0, 280.0, 1);
    b.put(Kind::Bonfire, 584.0, c.1 - 16.0);
    b.put_v(Kind::Runestone, 330.0, 190.0, 1);
    b.put_v(Kind::Runestone, 672.0, 192.0, 2);
    b.put(Kind::Barrel, 790.0, 410.0);
    b.critter(Species::Sheep, 780.0, 480.0, 30.0);
    b.critter(Species::Horse, 250.0, 430.0, 60.0);
    // the one room of the northern lights: its north edge is open sky over a far ridge, not a wall of trees, and
    // there is no road north, so the sky is closed all the way across
    b.room.ambient.push(Ambient::Aurora);
    b.room.extra.push(R::new(-400.0, -400.0, AW as f32 + 400.0, crate::ambient::SKY + 8.0));
    b.border(&[Side::S, Side::W, Side::E], &NORTH_WOOD, 34.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, R::new(60.0, 104.0, 900.0, 130.0), 8.0);
    b.scatter(&[(Kind::Spruce, 0.4), (Kind::Pine, 0.3), (Kind::Birch, 0.3)], 4, WALK, 14.0);
    b.scatter(&[(Kind::Rock, 0.7), (Kind::Boulder, 0.3)], 2, WALK, 8.0);
    b.scatter(&[(Kind::Bush, 1.0)], 3, WALK, 8.0);
    // trees may stand in front of the sky, but no bush, stone or house may be half hidden by it
    b.room
        .props
        .retain(|p| props::has_canopy(p.kind) || p.y - props::sprite(p.kind, p.v).oy as f32 >= crate::ambient::SKY);
    b.done()
}

fn rune_ridge(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(RUNE_RIDGE, "RUNE RIDGE", Theme::Viking, 222, ex);
    b.clear_art = true;
    b.room.path_w = 26.0;
    let c = (480.0, 310.0);
    for (side, bend) in [(Side::N, 1.0f32), (Side::W, -1.0), (Side::S, 1.0)] {
        let e = side_exit(&b, side);
        let mut p = from_gap(&e, c);
        // a bend in the middle of every road, so none runs ruler-straight
        if p.len() >= 3 {
            let m = p.len() / 2;
            p[m].0 += 10.0 * bend;
            p[m].1 += 8.0 * bend;
        }
        b.room.paths.push(p);
    }
    b.reserve.push(R::new(380.0, 230.0, 590.0, 400.0));
    // a stone ship: boulders set out in the outline of a hull, tall stones at the stem and stern
    let (sx, sy) = (710.0, 214.0);
    for k in 0..18 {
        let t = k as f32 / 18.0 * std::f32::consts::TAU;
        let (dx, dy) = (t.cos() * 90.0, t.sin() * 28.0 * (1.0 - 0.3 * t.cos().max(0.0)));
        if [1, 2, 3, 7, 8, 10, 11, 16, 17].contains(&k) {
            continue;
        }
        let end = k == 0 || k == 9;
        b.put_v(if end { Kind::StandingStone } else { Kind::Rock }, sx + dx, sy + dy, if end { 1 } else { 0 });
    }
    // the runestones that line the way up to the ridge
    for (x, y, v) in [(330.0, 190.0, 0), (630.0, 420.0, 2), (800.0, 380.0, 3)] {
        b.put_v(Kind::Runestone, x, y, v);
    }
    // the ship burial, its prow breaking out of the mound
    b.put_v(Kind::ShipMound, 190.0, 220.0, 1);
    b.critter(Species::Goat, 520.0, 130.0, 50.0);
    b.critter(Species::Goat, 300.0, 460.0, 50.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &NORTH_WOOD, 34.0);
    b.scatter(&[(Kind::Spruce, 0.5), (Kind::Pine, 0.3), (Kind::Birch, 0.2)], 3, WALK, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 2, WALK, 8.0);
    b.done()
}

fn ember_forge(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(EMBER_FORGE, "THE EMBER FORGE", Theme::Viking, 232, ex);
    b.clear_art = true;
    b.room.path_w = 28.0;
    let c = (480.0, 316.0);
    for (side, bend) in [(Side::N, 1.0f32), (Side::E, -1.0), (Side::S, 1.0)] {
        let e = side_exit(&b, side);
        let mut p = from_gap(&e, c);
        if p.len() >= 3 {
            let m = p.len() / 2;
            p[m].0 += 8.0 * bend;
            p[m].1 += 6.0 * bend;
        }
        b.room.paths.push(p);
    }
    b.reserve.push(R::new(420.0, 240.0, 570.0, 400.0));
    // the smith's open shed, and the shipwright's slip beside the yard
    b.put_v(Kind::Smithy, 270.0, 226.0, 0);
    b.put_v(Kind::HullOnSlip, 716.0, 410.0, 1);
    b.put_v(Kind::Longhouse, 760.0, 194.0, 1 + 4);
    // charcoal burners' clamps in the wood behind
    b.put_v(Kind::Charcoal, 150.0, 400.0, 0);
    b.put_v(Kind::Charcoal, 262.0, 416.0, 1);
    for (x, y) in [(364.0, 262.0), (640.0, 250.0)] {
        b.put(Kind::Barrel, x, y);
    }
    b.put(Kind::Bonfire, 370.0, 366.0);
    b.critter(Species::Horse, 600.0, 470.0, 50.0);
    b.critter(Species::Goat, 170.0, 280.0, 40.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &NORTH_WOOD, 34.0);
    b.scatter(&[(Kind::Spruce, 0.5), (Kind::Pine, 0.3), (Kind::Birch, 0.2)], 4, WALK, 14.0);
    b.scatter(&[(Kind::Rock, 0.6), (Kind::Boulder, 0.4)], 3, WALK, 8.0);
    b.scatter(&[(Kind::Bush, 1.0)], 2, WALK, 8.0);
    b.done()
}

fn grand_forum(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(GRAND_FORUM, "THE GRAND FORUM", Theme::Rome, 404, ex);
    b.room.path_w = 30.0;
    let (n, e) = (side_exit(&b, Side::N), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&n, (480.0, 300.0)));
    b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    b.room.plazas.push((R::new(390.0, 240.0, 570.0, 360.0), true));
    b.put(Kind::Fountain, 480.0, 312.0);
    b.put(Kind::Villa, 170.0, 440.0);
    for (x, y) in [(412.0, 262.0), (548.0, 262.0), (412.0, 360.0), (548.0, 360.0)] {
        b.put(Kind::Statue, x, y);
    }
    // a colonnade along each side of the way in from the north
    for (i, y) in [150.0, 190.0].iter().enumerate() {
        for x in [370.0, 590.0] {
            b.put(if (i + x as usize) % 3 == 0 { Kind::BrokenColumn } else { Kind::Column }, x, *y);
        }
    }
    for (x, y) in [(720.0, 400.0), (770.0, 410.0), (820.0, 396.0)] {
        b.put(if x as i32 % 3 == 0 { Kind::BrokenColumn } else { Kind::Column }, x, y);
    }
    b.put(Kind::Amphora, 250.0, 380.0);
    b.put(Kind::Amphora, 266.0, 386.0);
    b.border(&[Side::S, Side::W, Side::E], &[(Kind::Cypress, 0.55), (Kind::Bush, 0.25), (Kind::Rock, 0.2)], 26.0);
    b.border(&[Side::N], &[(Kind::Cypress, 1.0)], 40.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 10, WALK, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 8, WALK, 8.0);
    b.done()
}

fn high_citadel(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(HIGH_CITADEL, "THE HIGH CITADEL", Theme::Greece, 505, ex);
    b.room.water.push(Water::NorthSea { edge: 50.0 });
    b.room.path_w = 30.0;
    let (w, e) = (side_exit(&b, Side::W), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&w, (470.0, 280.0)));
    b.room.paths.push(from_gap(&e, (470.0, 280.0)));
    b.room.plazas.push((R::new(330.0, 232.0, 590.0, 330.0), false));
    b.put(Kind::Temple, 460.0, 232.0);
    for (x, y) in [(160.0, 150.0), (210.0, 390.0), (130.0, 430.0), (780.0, 390.0)] {
        b.put(if (x as i32 / 10) % 2 == 0 { Kind::BrokenColumn } else { Kind::Column }, x, y);
    }
    b.put(Kind::Statue, 640.0, 380.0);
    b.put(Kind::Amphora, 300.0, 340.0);
    b.put(Kind::Amphora, 316.0, 346.0);
    b.put(Kind::Amphora, 600.0, 232.0);
    b.border(&[Side::S, Side::W, Side::E], &[(Kind::Olive, 0.45), (Kind::Cypress, 0.3), (Kind::Rock, 0.25)], 28.0);
    let land = R::new(44.0, 90.0, 916.0, 500.0);
    b.scatter(&[(Kind::Olive, 1.0)], 14, land, 14.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 6, land, 14.0);
    b.scatter(&[(Kind::Rock, 1.0)], 6, land, 8.0);
    b.done()
}

fn high_meadows(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(HIGH_MEADOWS, "THE FLAG PASS", Theme::Himalaya, 707, ex);
    // the great range fills the top of the screen
    b.room.marks.push(Mark::Mountains);
    b.room.extra.push(R::new(0.0, -400.0, AW as f32, 96.0));
    b.room.path_w = 26.0;
    for side in [Side::W, Side::E, Side::S] {
        let e = side_exit(&b, side);
        b.room.paths.push(from_gap(&e, (470.0, 290.0)));
    }
    b.room.paths.push(vec![(470.0, 290.0), (480.0, 256.0)]);
    b.put(Kind::Stupa, 480.0, 226.0);
    b.put(Kind::Flags, 300.0, 200.0);
    b.put(Kind::Flags, 680.0, 200.0);
    b.put(Kind::Flags, 190.0, 330.0);
    b.put(Kind::Flags, 780.0, 340.0);
    b.put(Kind::Flags, 560.0, 440.0);
    b.put(Kind::ManiWall, 240.0, 410.0);
    b.put(Kind::ManiWall, 740.0, 420.0);
    b.put(Kind::SnowRock, 140.0, 180.0);
    b.put(Kind::SnowRock, 820.0, 170.0);
    for (x, y) in [(330.0, 360.0), (400.0, 390.0), (600.0, 370.0), (680.0, 330.0)] {
        b.put(Kind::Yak, x, y);
    }
    b.border(&[Side::S, Side::W, Side::E], &[(Kind::SnowPine, 0.3), (Kind::SnowRock, 0.7)], 26.0);
    let land = R::new(44.0, 110.0, 916.0, 500.0);
    b.scatter(&[(Kind::SnowPine, 1.0)], 4, land, 14.0);
    b.scatter(&[(Kind::SnowRock, 0.6), (Kind::Boulder, 0.4)], 10, land, 8.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, land, 8.0);
    b.done()
}

fn sand_arena(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(SAND_ARENA, "THE SAND ARENA", Theme::Rome, 414, ex);
    b.room.path_w = 30.0;
    let (n, e, s) = (side_exit(&b, Side::N), side_exit(&b, Side::E), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&n, (480.0, 270.0)));
    b.room.paths.push(from_gap(&s, (480.0, 270.0)));
    b.room.paths.push(from_gap(&e, (640.0, 300.0)));
    b.room.paths.push(vec![(480.0, 270.0), (560.0, 290.0), (640.0, 300.0)]);
    b.room.marks.push(Mark::Sand { cx: 650.0, cy: 300.0, rx: 190.0, ry: 96.0 });
    b.reserve.push(R::new(450.0, 56.0, 520.0, 460.0));
    b.put(Kind::ChariotRuts, 650.0, 250.0);
    b.put(Kind::Arena, 270.0, 205.0);
    // a ring of statues and columns round the sand
    for k in 0..10 {
        let a = k as f32 / 10.0 * std::f32::consts::TAU + 0.2;
        let (x, y) = (650.0 + a.cos() * 214.0, 300.0 + a.sin() * 116.0);
        if x > 860.0 || !(130.0..=450.0).contains(&y) || (a.sin().abs() < 0.2 && a.cos() > 0.0) {
            continue;
        }
        b.put(if k % 3 == 0 { Kind::Statue } else { Kind::Column }, x, y);
    }
    b.put(Kind::Amphora, 230.0, 380.0);
    b.put(Kind::Amphora, 246.0, 386.0);
    b.put(Kind::Villa, 190.0, 460.0);
    b.border(&[Side::S, Side::W, Side::E], &[(Kind::Cypress, 0.55), (Kind::Bush, 0.25), (Kind::Rock, 0.2)], 26.0);
    b.border(&[Side::N], &[(Kind::Cypress, 1.0)], 40.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 6, WALK, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, WALK, 8.0);
    b.done()
}

fn aqueduct_road(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(AQUEDUCT_ROAD, "AQUEDUCT ROAD", Theme::Rome, 424, ex);
    b.room.path_w = 30.0;
    let c = (480.0, 330.0);
    for side in [Side::N, Side::S, Side::E] {
        let e = side_exit(&b, side);
        b.room.paths.push(from_gap(&e, c));
    }
    b.reserve.push(R::new(430.0, 56.0, 530.0, 470.0));
    // the arch at x = 480 lets the road pass under the channel
    b.put(Kind::Aqueduct, 506.0, 236.0);
    b.put(Kind::Bathhouse, 170.0, 220.0);
    b.put(Kind::Villa, 800.0, 440.0);
    b.put(Kind::Fountain, 300.0, 400.0);
    b.put(Kind::Amphora, 640.0, 400.0);
    b.put(Kind::Amphora, 656.0, 406.0);
    for (x, y) in [(260.0, 300.0), (720.0, 150.0), (770.0, 190.0)] {
        b.put(if x as i32 % 3 == 0 { Kind::BrokenColumn } else { Kind::Column }, x, y);
    }
    b.border(&[Side::S, Side::W, Side::E], &[(Kind::Cypress, 0.55), (Kind::Bush, 0.25), (Kind::Rock, 0.2)], 26.0);
    b.border(&[Side::N], &[(Kind::Cypress, 1.0)], 40.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 8, WALK, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 8, WALK, 8.0);
    b.done()
}

fn lantern_harbor(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(LANTERN_HARBOR, "LANTERN HARBOR", Theme::Rome, 434, ex);
    b.room.water.push(Water::SouthSea { edge: 110.0 });
    b.south_pier(330.0, Kind::Galley, vec![(DOLPHIN_ISLE, 0), (REED_LANDING, 0)]);
    b.room.path_w = 28.0;
    let n = side_exit(&b, Side::N);
    b.room.paths.push(from_gap(&n, (480.0, 330.0)));
    b.room.paths.push(vec![(480.0, 330.0), (400.0, 336.0), (330.0, 344.0)]);
    b.put(Kind::Lighthouse, 250.0, 200.0);
    b.put(Kind::Villa, 700.0, 190.0);
    for (x, y) in [(560.0, 372.0), (576.0, 378.0), (700.0, 310.0)] {
        b.put(Kind::Amphora, x, y);
    }
    b.put(Kind::Statue, 640.0, 380.0);
    b.border(&[Side::N, Side::W, Side::E], &[(Kind::Cypress, 0.5), (Kind::Bush, 0.25), (Kind::Rock, 0.25)], 26.0);
    let land = R::new(44.0, 56.0, 916.0, 400.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 8, land, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 8, land, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 6, land, 8.0);
    b.done()
}

fn stone_theatre(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(STONE_THEATRE, "THE STONE THEATRE", Theme::Greece, 515, ex);
    b.room.path_w = 28.0;
    b.room.marks.push(Mark::Seats { cx: 480.0, cy: 300.0, rx: 250.0, ry: 190.0 });
    b.reserve.push(R::new(200.0, 100.0, 760.0, 300.0));
    let (n, w, e, s) = (side_exit(&b, Side::N), side_exit(&b, Side::W), side_exit(&b, Side::E), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&n, (480.0, 250.0)));
    b.room.paths.push(from_gap(&w, (420.0, 280.0)));
    b.room.paths.push(from_gap(&e, (540.0, 280.0)));
    b.room.paths.push(vec![(480.0, 530.0), (470.0, 440.0), (330.0, 400.0), (290.0, 330.0), (400.0, 290.0)]);
    let _ = s;
    b.put(Kind::StageWall, 480.0, 356.0);
    for (x, y) in [(200.0, 400.0), (780.0, 400.0)] {
        b.put(Kind::Statue, x, y);
    }
    b.put(Kind::Amphora, 380.0, 410.0);
    b.put(Kind::Amphora, 396.0, 416.0);
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::Olive, 0.4), (Kind::Cypress, 0.35), (Kind::Rock, 0.25)],
        28.0,
    );
    let land = R::new(44.0, 90.0, 916.0, 500.0);
    b.scatter(&[(Kind::Olive, 1.0)], 6, land, 14.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 4, land, 14.0);
    b.scatter(&[(Kind::Rock, 1.0)], 5, land, 8.0);
    b.done()
}

fn oracle_cliff(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(ORACLE_CLIFF, "ORACLE CLIFF", Theme::Greece, 525, ex);
    b.room.path_w = 26.0;
    b.room.marks.push(Mark::Chasm { x0: 700.0 });
    b.room.extra.push(R::new(704.0, -400.0, 1400.0, 940.0));
    b.room.plazas.push((R::new(400.0, 240.0, 600.0, 340.0), true));
    let w = side_exit(&b, Side::W);
    b.room.paths.push(from_gap(&w, (500.0, 292.0)));
    b.put(Kind::Tholos, 500.0, 290.0);
    for (x, y) in [(660.0, 140.0), (668.0, 420.0), (330.0, 160.0), (300.0, 420.0)] {
        b.put(Kind::Column, x, y);
    }
    b.put(Kind::Statue, 600.0, 360.0);
    b.put(Kind::Amphora, 420.0, 350.0);
    b.border(&[Side::N, Side::S, Side::W], &[(Kind::Olive, 0.45), (Kind::Cypress, 0.3), (Kind::Rock, 0.25)], 28.0);
    let land = R::new(44.0, 90.0, 690.0, 500.0);
    b.scatter(&[(Kind::Olive, 1.0)], 8, land, 14.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 5, land, 14.0);
    b.scatter(&[(Kind::Rock, 1.0)], 6, land, 8.0);
    b.done()
}

fn whitewash_harbor(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(WHITEWASH_HARBOR, "WHITEWASH HARBOR", Theme::Greece, 535, ex);
    b.room.water.push(Water::SouthSea { edge: 110.0 });
    b.south_pier(620.0, Kind::Trireme, vec![(SHRINE_ISLE, 0), (REED_LANDING, 0)]);
    b.room.path_w = 26.0;
    let (n, w) = (side_exit(&b, Side::N), side_exit(&b, Side::W));
    b.room.paths.push(from_gap(&n, (470.0, 320.0)));
    b.room.paths.push(from_gap(&w, (470.0, 320.0)));
    b.room.paths.push(vec![(470.0, 320.0), (560.0, 328.0), (620.0, 340.0)]);
    for (i, (x, y)) in [
        (190.0, 160.0),
        (330.0, 130.0),
        (230.0, 370.0),
        (600.0, 150.0),
        (400.0, 392.0),
        (110.0, 270.0),
        (480.0, 130.0),
        (700.0, 200.0),
        (790.0, 330.0),
        (820.0, 160.0),
        (760.0, 390.0),
    ]
    .iter()
    .enumerate()
    {
        b.put(Kind::WhiteHouse, *x, *y + (i as f32 * 3.0) % 7.0);
    }
    b.put(Kind::MarketStall, 380.0, 262.0);
    b.put(Kind::MarketStall, 570.0, 262.0);
    b.put(Kind::MarketStall, 700.0, 340.0);
    b.put(Kind::Amphora, 540.0, 372.0);
    b.put(Kind::Amphora, 556.0, 378.0);
    b.border(&[Side::N, Side::W, Side::E], &[(Kind::Olive, 0.45), (Kind::Cypress, 0.3), (Kind::Rock, 0.25)], 28.0);
    let land = R::new(44.0, 90.0, 916.0, 400.0);
    b.scatter(&[(Kind::Olive, 1.0)], 8, land, 14.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 4, land, 14.0);
    b.scatter(&[(Kind::Rock, 1.0)], 5, land, 8.0);
    b.done()
}

fn reed_landing(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(REED_LANDING, "REED LANDING", Theme::Egypt, 313, ex);
    b.room.water.push(Water::NorthSea { edge: 100.0 });
    b.north_pier(
        340.0,
        Kind::Felucca,
        vec![(LANTERN_HARBOR, 0), (WHITEWASH_HARBOR, 0), (DOLPHIN_ISLE, 2), (SHRINE_ISLE, 2)],
    );
    b.room.path_w = 26.0;
    let (e, s) = (side_exit(&b, Side::E), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    b.room.paths.push(from_gap(&s, (480.0, 300.0)));
    b.room.paths.push(vec![(480.0, 300.0), (400.0, 260.0), (340.0, 215.0)]);
    for (x, y) in [(440.0, 160.0), (520.0, 150.0), (600.0, 165.0), (250.0, 160.0), (200.0, 180.0), (720.0, 150.0)] {
        b.put(Kind::Reed, x, y);
    }
    for (x, y) in [(640.0, 220.0), (780.0, 250.0), (700.0, 420.0)] {
        b.put(Kind::MudHut, x, y);
    }
    for (x, y) in [(560.0, 190.0), (330.0, 420.0), (820.0, 330.0), (180.0, 330.0), (900.0, 200.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.put(Kind::Amphora, 330.0, 350.0);
    b.put(Kind::Amphora, 346.0, 356.0);
    b.border(&[Side::S, Side::E, Side::W], &[(Kind::SandRock, 0.55), (Kind::Palm, 0.45)], 30.0);
    let land = R::new(44.0, 130.0, 916.0, 500.0);
    b.scatter(&[(Kind::SandRock, 0.6), (Kind::Rock, 0.4)], 7, land, 10.0);
    b.scatter(&[(Kind::Palm, 1.0)], 3, land, 14.0);
    b.done()
}

fn great_peaks(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(GREAT_PEAKS, "THE GREAT PEAKS", Theme::Egypt, 323, ex);
    b.room.path_w = 28.0;
    let (w, s, e) = (side_exit(&b, Side::W), side_exit(&b, Side::S), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&w, (500.0, 360.0)));
    b.room.paths.push(from_gap(&s, (500.0, 360.0)));
    b.room.paths.push(from_gap(&e, (500.0, 360.0)));
    b.reserve.push(R::new(440.0, 300.0, 560.0, 480.0));
    b.put(Kind::Pyramid, 300.0, 250.0);
    b.put(Kind::Pyramid, 650.0, 200.0);
    b.put(Kind::SmallPyramid, 800.0, 330.0);
    b.put(Kind::Sphinx, 470.0, 300.0);
    b.put(Kind::Obelisk, 420.0, 400.0);
    b.put(Kind::Obelisk, 580.0, 400.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::SandRock, 0.55), (Kind::Palm, 0.45)], 30.0);
    b.scatter(&[(Kind::SandRock, 0.5), (Kind::Rock, 0.5)], 9, WALK, 10.0);
    b.scatter(&[(Kind::Palm, 1.0)], 3, WALK, 14.0);
    b.done()
}

fn hall_of_pillars(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(HALL_OF_PILLARS, "THE HALL OF PILLARS", Theme::Egypt, 333, ex);
    b.room.path_w = 28.0;
    let (n, e) = (side_exit(&b, Side::N), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&n, (480.0, 270.0)));
    b.room.paths.push(vec![(480.0, 270.0), (480.0, 350.0)]);
    b.room.paths.push(from_gap(&e, (480.0, 350.0)));
    b.reserve.push(R::new(380.0, 56.0, 580.0, 300.0));
    b.put(Kind::Pylon, 480.0, 190.0);
    b.put(Kind::Obelisk, 360.0, 260.0);
    b.put(Kind::Obelisk, 600.0, 260.0);
    for (i, y) in [330.0f32, 390.0, 450.0].iter().enumerate() {
        for x in [380.0, 580.0] {
            b.put(Kind::PapyrusColumn, x + (i as f32) * 0.0, *y);
        }
    }
    for (x, y) in [(180.0, 160.0), (240.0, 400.0), (820.0, 150.0), (790.0, 420.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::SandRock, 0.55), (Kind::Palm, 0.45)], 30.0);
    b.scatter(&[(Kind::SandRock, 0.5), (Kind::Rock, 0.5)], 8, WALK, 10.0);
    b.done()
}

fn valley_of_sleepers(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(VALLEY_OF_SLEEPERS, "THE VALLEY OF SLEEPERS", Theme::Egypt, 343, ex);
    b.room.path_w = 26.0;
    let (n, w) = (side_exit(&b, Side::N), side_exit(&b, Side::W));
    b.room.paths.push(from_gap(&n, (480.0, 310.0)));
    b.room.paths.push(from_gap(&w, (480.0, 310.0)));
    for x in [140.0, 300.0, 660.0, 820.0] {
        b.put(Kind::CliffTomb, x, 160.0);
    }
    b.put(Kind::Obelisk, 400.0, 220.0);
    b.put(Kind::Obelisk, 560.0, 220.0);
    b.put(Kind::MudHut, 780.0, 400.0);
    b.put(Kind::Amphora, 230.0, 380.0);
    b.put(Kind::Amphora, 246.0, 386.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::SandRock, 0.7), (Kind::Palm, 0.3)], 30.0);
    let land = R::new(44.0, 190.0, 916.0, 500.0);
    b.scatter(&[(Kind::SandRock, 0.6), (Kind::Rock, 0.4)], 9, land, 10.0);
    b.scatter(&[(Kind::Palm, 1.0)], 3, land, 14.0);
    b.done()
}

fn cliff_monastery(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(CLIFF_MONASTERY, "THE CLIFF GOMPA", Theme::Himalaya, 727, ex);
    b.room.path_w = 26.0;
    let (n, e) = (side_exit(&b, Side::N), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&n, (480.0, 300.0)));
    b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    let s = side_exit(&b, Side::S);
    b.room.paths.push(from_gap(&s, (480.0, 300.0)));
    b.room.paths.push(vec![(480.0, 300.0), (580.0, 296.0), (680.0, 278.0)]);
    b.reserve.push(R::new(440.0, 56.0, 520.0, 500.0));
    b.put(Kind::Dzong, 690.0, 262.0);
    b.put(Kind::Stupa, 250.0, 250.0);
    b.put(Kind::PrayerWheels, 340.0, 350.0);
    b.put(Kind::Flags, 560.0, 430.0);
    b.put(Kind::ManiWall, 720.0, 440.0);
    b.put(Kind::Yak, 200.0, 400.0);
    b.put(Kind::Yak, 270.0, 440.0);
    b.put(Kind::SnowRock, 150.0, 170.0);
    b.put(Kind::SnowRock, 860.0, 420.0);
    b.border(&[Side::S, Side::W, Side::E], &[(Kind::SnowPine, 0.5), (Kind::SnowRock, 0.5)], 26.0);
    let land = R::new(44.0, 110.0, 916.0, 500.0);
    b.scatter(&[(Kind::SnowPine, 1.0)], 8, land, 14.0);
    b.scatter(&[(Kind::SnowRock, 0.6), (Kind::Boulder, 0.4)], 8, land, 8.0);
    b.done()
}

fn pearl_tomb(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(PEARL_TOMB, "THE PEARL TOMB", Theme::Lotus, 828, ex);
    b.room.path_w = 30.0;
    let (w, s) = (side_exit(&b, Side::W), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&w, (480.0, 310.0)));
    b.room.paths.push(from_gap(&s, (480.0, 310.0)));
    b.room.paths.push(vec![(480.0, 310.0), (480.0, 250.0)]);
    // two long reflecting pools with a causeway between them
    b.room.water.push(Water::Pond { cx: 330.0, cy: 330.0, rx: 120.0, ry: 30.0 });
    b.room.water.push(Water::Pond { cx: 630.0, cy: 330.0, rx: 120.0, ry: 30.0 });
    b.reserve.push(R::new(440.0, 240.0, 520.0, 480.0));
    b.put(Kind::PearlTomb, 480.0, 250.0);
    for (x, y) in [(220.0, 200.0), (740.0, 200.0), (220.0, 440.0), (740.0, 440.0)] {
        b.put(Kind::Cypress, x, y);
    }
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::Cypress, 0.5), (Kind::Bush, 0.4), (Kind::Palm, 0.1)],
        26.0,
    );
    b.scatter(&[(Kind::Bush, 1.0)], 10, WALK, 8.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 6, WALK, 14.0);
    b.done()
}

fn stair_ghats(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(STAIR_GHATS, "THE LAMP TEMPLE", Theme::Lotus, 838, ex);
    b.room.water.push(Water::SouthSea { edge: 120.0 });
    b.room.path_w = 28.0;
    let (n, w) = (side_exit(&b, Side::N), side_exit(&b, Side::W));
    b.room.paths.push(from_gap(&n, (480.0, 290.0)));
    b.room.paths.push(from_gap(&w, (480.0, 290.0)));
    b.room.paths.push(vec![(480.0, 290.0), (480.0, 340.0)]);
    b.room.paths.push(vec![(480.0, 290.0), (600.0, 284.0), (700.0, 250.0)]);
    b.reserve.push(R::new(380.0, 240.0, 580.0, 400.0));
    b.put(Kind::Shikhara, 270.0, 220.0);
    b.put(Kind::Gopuram, 700.0, 236.0);
    b.put(Kind::GhatSteps, 480.0, 392.0);
    b.put(Kind::Elephant, 240.0, 350.0);
    b.put(Kind::Elephant, 740.0, 340.0);
    b.put(Kind::Flags, 480.0, 170.0);
    for (x, y) in [(150.0, 150.0), (820.0, 140.0), (130.0, 420.0), (850.0, 420.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.border(&[Side::N, Side::W, Side::E], &[(Kind::Palm, 0.4), (Kind::Bush, 0.4), (Kind::Cypress, 0.2)], 28.0);
    b.scatter(&[(Kind::Bush, 1.0)], 8, R::new(44.0, 90.0, 916.0, 400.0), 8.0);
    b.done()
}

fn long_wall(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(LONG_WALL, "THE LONG WALL", Theme::China, 616, ex);
    b.room.path_w = 28.0;
    let c = (480.0, 320.0);
    for side in [Side::W, Side::S, Side::E] {
        let e = side_exit(&b, side);
        b.room.paths.push(from_gap(&e, c));
    }
    for x in [130.0, 370.0, 850.0] {
        b.put(Kind::WallSection, x, 150.0);
    }
    // a gate in the wall, flanked by a tower
    b.put(Kind::Pailou, 610.0, 150.0);
    b.put(Kind::Watchtower, 250.0, 170.0);
    b.put(Kind::Watchtower, 730.0, 170.0);
    for (x, y) in [(300.0, 250.0), (660.0, 250.0), (300.0, 400.0), (660.0, 400.0)] {
        b.put(Kind::Lantern, x, y);
    }
    b.put(Kind::GuardianLion, 440.0, 230.0);
    b.put(Kind::GuardianLion, 520.0, 230.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::Bamboo, 0.5), (Kind::Bush, 0.3), (Kind::Rock, 0.2)], 26.0);
    let land = R::new(44.0, 190.0, 916.0, 500.0);
    b.scatter(&[(Kind::Bamboo, 0.5), (Kind::Cherry, 0.5)], 8, land, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 8, land, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 5, land, 8.0);
    b.done()
}

fn vermilion_palace(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(VERMILION_PALACE, "THE VERMILION PALACE", Theme::China, 626, ex);
    b.room.path_w = 28.0;
    let (n, e) = (side_exit(&b, Side::N), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&n, (480.0, 310.0)));
    b.room.paths.push(from_gap(&e, (480.0, 310.0)));
    b.reserve.push(R::new(440.0, 56.0, 530.0, 470.0));
    b.put(Kind::Pailou, 480.0, 150.0);
    b.put(Kind::PalaceHall, 285.0, 280.0);
    b.put(Kind::GuardianLion, 440.0, 200.0);
    b.put(Kind::GuardianLion, 520.0, 200.0);
    b.put(Kind::Pagoda, 780.0, 200.0);
    b.put(Kind::TeaTerrace, 760.0, 440.0);
    b.put(Kind::TeaTerrace, 130.0, 460.0);
    for (x, y) in [(600.0, 260.0), (600.0, 360.0), (340.0, 410.0), (230.0, 410.0)] {
        b.put(Kind::Lantern, x, y);
    }
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::Bamboo, 0.4), (Kind::Cherry, 0.3), (Kind::Bush, 0.3)],
        26.0,
    );
    b.scatter(&[(Kind::Cherry, 0.6), (Kind::Bamboo, 0.4)], 8, WALK, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 8, WALK, 8.0);
    b.done()
}

fn clay_army(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(CLAY_ARMY, "THE CLAY ARMY", Theme::China, 636, ex);
    b.room.path_w = 26.0;
    let (w, s) = (side_exit(&b, Side::W), side_exit(&b, Side::S));
    b.room.marks.push(Mark::Pit { x0: 200.0, y0: 130.0, x1: 780.0, y1: 380.0 });
    b.room.extra.push(R::new(192.0, 122.0, 788.0, 388.0));
    b.room.paths.push(vec![(10.0, 270.0), (100.0, 280.0), (130.0, 420.0), (300.0, 440.0), (480.0, 430.0)]);
    let _ = w;
    b.room.paths.push(from_gap(&s, (480.0, 430.0)));
    // ranks of soldiers in the pit
    for row in 0..4 {
        for col in 0..11 {
            let (x, y) = (225.0 + col as f32 * 52.0 + (row % 2) as f32 * 4.0, 215.0 + row as f32 * 54.0);
            b.put(Kind::Warrior, x, y);
        }
    }
    b.put(Kind::GuardianLion, 840.0, 440.0);
    b.put(Kind::Lantern, 170.0, 130.0);
    b.put(Kind::Lantern, 810.0, 130.0);
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::Cherry, 0.3), (Kind::Bamboo, 0.4), (Kind::Bush, 0.3)],
        26.0,
    );
    let strip = R::new(44.0, 410.0, 916.0, 500.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, strip, 8.0);
    b.done()
}

fn mist_river(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(MIST_RIVER, "MIST RIVER", Theme::China, 646, ex);
    b.room.water.push(Water::EastSea { edge: 200.0 });
    b.room.water.push(Water::SouthSea { edge: 110.0 });
    b.east_pier(320.0, Kind::Junk, vec![(SUNRISE_COVE, 0), (TIDE_LANDING, 0)]);
    b.south_pier(420.0, Kind::Junk, vec![(RED_PLAINS, 0)]);
    b.put(Kind::Junk, 840.0, 150.0);
    b.put(Kind::Junk, 830.0, 470.0);
    b.room.path_w = 26.0;
    let (n, w) = (side_exit(&b, Side::N), side_exit(&b, Side::W));
    b.room.paths.push(from_gap(&n, (470.0, 320.0)));
    b.room.paths.push(from_gap(&w, (470.0, 320.0)));
    b.room.paths.push(vec![(470.0, 320.0), (600.0, 322.0), (688.0, 320.0)]);
    b.room.paths.push(vec![(470.0, 320.0), (440.0, 345.0), (420.0, 380.0)]);
    for (x, y) in [(190.0, 160.0), (330.0, 120.0), (610.0, 150.0), (240.0, 390.0), (560.0, 396.0), (130.0, 300.0)] {
        b.put(Kind::Karst, x, y);
    }
    b.put(Kind::Lantern, 640.0, 290.0);
    b.put(Kind::Lantern, 640.0, 350.0);
    b.room.ambient.push(Ambient::Mist);
    b.border(&[Side::N, Side::W], &[(Kind::Bamboo, 0.6), (Kind::Bush, 0.2), (Kind::Rock, 0.2)], 24.0);
    let land = R::new(44.0, 90.0, 690.0, 400.0);
    b.scatter(&[(Kind::Bamboo, 1.0)], 10, land, 12.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, land, 8.0);
    b.done()
}

fn sunrise_cove(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(SUNRISE_COVE, "FLOATING GATE COVE", Theme::Japan, 656, ex);
    b.room.water.push(Water::Sea { edge: 210.0 });
    b.west_pier(300.0, Kind::Raft, vec![(MIST_RIVER, 0)]);
    b.room.path_w = 24.0;
    let (e, s) = (side_exit(&b, Side::E), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    b.room.paths.push(from_gap(&s, (480.0, 300.0)));
    b.room.paths.push(vec![(480.0, 300.0), (380.0, 302.0), (272.0, 300.0)]);
    // the great red gate stands in the tide
    b.put(Kind::Torii, 110.0, 420.0);
    b.put(Kind::Torii, 90.0, 170.0);
    b.put(Kind::Torii, 150.0, 240.0);
    b.put(Kind::Torii, 140.0, 370.0);
    for (x, y) in [(330.0, 270.0), (330.0, 336.0), (420.0, 270.0), (420.0, 336.0)] {
        b.put(Kind::Lantern, x, y);
    }
    b.border(&[Side::N, Side::S, Side::E], &[(Kind::Cherry, 0.6), (Kind::Bamboo, 0.25), (Kind::Bush, 0.15)], 26.0);
    let land = R::new(260.0, 56.0, 916.0, 500.0);
    b.scatter(&[(Kind::Cherry, 1.0)], 12, land, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, land, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 5, land, 8.0);
    b.done()
}

fn sacred_peak(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(SACRED_PEAK, "THE SACRED PEAK", Theme::Japan, 666, ex);
    b.room.path_w = 24.0;
    b.room.extra.push(R::new(0.0, -400.0, AW as f32, 176.0));
    let (w, s) = (side_exit(&b, Side::W), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&w, (480.0, 300.0)));
    b.room.paths.push(from_gap(&s, (480.0, 300.0)));
    b.room.water.push(Water::Pond { cx: 760.0, cy: 380.0, rx: 140.0, ry: 56.0 });
    b.put(Kind::Fuji, 480.0, 208.0);
    b.put(Kind::Torii, 480.0, 270.0);
    // the pond is a hot spring: steam, and snow monkeys soaking in it
    for (x, y) in [(720.0, 380.0), (790.0, 396.0), (760.0, 360.0), (830.0, 372.0)] {
        b.put(Kind::SnowMonkey, x, y);
    }
    b.put(Kind::SnowMonkey, 640.0, 440.0);
    for (x, y) in [(730.0, 370.0), (800.0, 380.0), (770.0, 400.0)] {
        b.room.ambient.push(Ambient::Steam { x, y });
    }
    for (x, y) in [(400.0, 330.0), (400.0, 390.0)] {
        b.put(Kind::Lantern, x, y);
    }
    b.border(&[Side::S, Side::W, Side::E], &[(Kind::Cherry, 0.6), (Kind::Bamboo, 0.25), (Kind::Bush, 0.15)], 26.0);
    let land = R::new(44.0, 190.0, 916.0, 500.0);
    b.scatter(&[(Kind::Cherry, 1.0)], 14, land, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, land, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 5, land, 8.0);
    b.done()
}

fn white_heron(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(WHITE_HERON, "CASTLE OF THE WHITE HERON", Theme::Japan, 676, ex);
    b.room.water.push(Water::SouthSea { edge: 110.0 });
    b.south_pier(400.0, Kind::Raft, vec![(TIDE_LANDING, 2), (FERN_WOOD, 2)]);
    b.room.path_w = 24.0;
    let (n, e) = (side_exit(&b, Side::N), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&n, (480.0, 330.0)));
    b.room.paths.push(from_gap(&e, (480.0, 330.0)));
    b.room.paths.push(vec![(480.0, 330.0), (440.0, 345.0), (400.0, 360.0)]);
    b.reserve.push(R::new(440.0, 56.0, 530.0, 400.0));
    b.put(Kind::Castle, 290.0, 290.0);
    b.put(Kind::Pagoda, 780.0, 190.0);
    for (x, y) in [(600.0, 280.0), (600.0, 380.0), (460.0, 396.0)] {
        b.put(Kind::Lantern, x, y);
    }
    b.border(&[Side::N, Side::W, Side::E], &[(Kind::Cherry, 0.6), (Kind::Bamboo, 0.25), (Kind::Bush, 0.15)], 26.0);
    b.scatter(&[(Kind::Cherry, 1.0)], 12, WALK, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, WALK, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 5, WALK, 8.0);
    b.done()
}

fn quiet_garden(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(QUIET_GARDEN, "THE QUIET GARDEN", Theme::Japan, 686, ex);
    b.room.path_w = 22.0;
    let (n, w) = (side_exit(&b, Side::N), side_exit(&b, Side::W));
    // the koi pond with a red bridge, and a raked gravel garden
    b.room.water.push(Water::Pond { cx: 650.0, cy: 390.0, rx: 140.0, ry: 56.0 });
    b.room.decks.push(R::new(634.0, 326.0, 666.0, 454.0));
    b.room.ambient.push(Ambient::Koi { cx: 650.0, cy: 390.0, rx: 140.0, ry: 56.0, n: 6 });
    b.room.plazas.push((R::new(150.0, 110.0, 330.0, 220.0), false));
    b.room.paths.push(from_gap(&n, (480.0, 290.0)));
    b.room.paths.push(from_gap(&w, (480.0, 290.0)));
    b.room.paths.push(vec![(480.0, 290.0), (600.0, 300.0), (650.0, 330.0)]);
    for (x, y) in [(190.0, 150.0), (250.0, 180.0), (300.0, 140.0)] {
        b.put(Kind::Rock, x, y);
    }
    b.put(Kind::Pagoda, 800.0, 190.0);
    b.put(Kind::TeaHouse, 280.0, 400.0);
    for (x, y) in [(420.0, 250.0), (420.0, 330.0), (560.0, 250.0)] {
        b.put(Kind::Lantern, x, y);
    }
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::Cherry, 0.6), (Kind::Bamboo, 0.28), (Kind::Bush, 0.12)],
        26.0,
    );
    b.scatter(&[(Kind::Cherry, 1.0)], 12, WALK, 14.0);
    b.scatter(&[(Kind::Bamboo, 1.0)], 4, WALK, 12.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, WALK, 8.0);
    b.done()
}

fn red_plains(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(RED_PLAINS, "THE RED PLAINS", Theme::Outback, 706, ex);
    b.room.water.push(Water::NorthSea { edge: 100.0 });
    b.north_pier(420.0, Kind::Outrigger, vec![(MIST_RIVER, 1)]);
    b.room.path_w = 24.0;
    for side in [Side::W, Side::S] {
        let e = side_exit(&b, side);
        b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    }
    b.room.paths.push(vec![(480.0, 300.0), (450.0, 260.0), (420.0, 215.0)]);
    for (x, y) in [(330.0, 200.0), (660.0, 210.0), (700.0, 400.0), (300.0, 410.0)] {
        b.put(Kind::Termite, x, y);
    }
    for (x, y) in [(200.0, 170.0), (780.0, 170.0), (820.0, 300.0), (180.0, 300.0)] {
        b.put(Kind::Gum, x, y);
    }
    for (x, y, r) in [(250.0, 330.0, 40.0), (700.0, 300.0, 50.0), (560.0, 200.0, 40.0)] {
        b.room.ambient.push(Ambient::Roo { x, y, range: r });
    }
    b.border(&[Side::S, Side::W, Side::E], &[(Kind::Gum, 0.45), (Kind::Outcrop, 0.4), (Kind::Bush, 0.15)], 30.0);
    b.scatter(&[(Kind::Outcrop, 1.0)], 8, WALK, 10.0);
    b.scatter(&[(Kind::Gum, 1.0)], 5, WALK, 14.0);
    b.scatter(&[(Kind::Spinifex, 1.0)], 24, WALK, 4.0);
    b.done()
}

fn great_monolith(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(GREAT_MONOLITH, "THE GREAT MONOLITH", Theme::Outback, 716, ex);
    b.room.path_w = 24.0;
    let e = side_exit(&b, Side::E);
    b.room.paths.push(from_gap(&e, (400.0, 270.0)));
    b.reserve.push(R::new(150.0, 240.0, 900.0, 300.0));
    b.put(Kind::Monolith, 470.0, 200.0);
    b.put(Kind::RockArtCave, 730.0, 190.0);
    // a billabong, with galahs overhead and egrets at its edge
    b.room.water.push(Water::Pond { cx: 250.0, cy: 420.0, rx: 120.0, ry: 36.0 });
    b.room.ambient.push(Ambient::Birds { cx: 250.0, cy: 420.0, rx: 120.0, ry: 36.0, n: 4 });
    for (x, y) in [(60.0, 380.0), (840.0, 420.0), (860.0, 130.0), (130.0, 140.0)] {
        b.put(Kind::Gum, x, y);
    }
    for (x, y, r) in [(560.0, 400.0, 50.0), (650.0, 340.0, 40.0)] {
        b.room.ambient.push(Ambient::Roo { x, y, range: r });
    }
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::Gum, 0.45), (Kind::Outcrop, 0.4), (Kind::Bush, 0.15)],
        30.0,
    );
    b.scatter(&[(Kind::Outcrop, 1.0)], 6, WALK, 10.0);
    b.scatter(&[(Kind::Spinifex, 1.0)], 20, WALK, 4.0);
    b.scatter(&[(Kind::Termite, 1.0)], 3, WALK, 10.0);
    b.done()
}

fn shell_beach(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(SHELL_BEACH, "SHELL BEACH", Theme::Outback, 726, ex);
    b.room.water.push(Water::EastSea { edge: 200.0 });
    b.east_pier(320.0, Kind::Outrigger, vec![(CORAL_REEF, 0), (TIDE_LANDING, 0)]);
    b.room.path_w = 24.0;
    let n = side_exit(&b, Side::N);
    b.room.paths.push(from_gap(&n, (470.0, 320.0)));
    b.room.paths.push(vec![(470.0, 320.0), (600.0, 322.0), (688.0, 320.0)]);
    for (x, y) in [(640.0, 220.0), (660.0, 420.0), (600.0, 160.0), (620.0, 470.0)] {
        b.put(Kind::Palm, x, y);
    }
    for (x, y) in [(200.0, 200.0), (260.0, 430.0), (140.0, 330.0)] {
        b.put(Kind::Gum, x, y);
    }
    b.room.ambient.push(Ambient::Roo { x: 300.0, y: 260.0, range: 45.0 });
    b.border(&[Side::S, Side::W], &[(Kind::Gum, 0.4), (Kind::Outcrop, 0.4), (Kind::Palm, 0.2)], 30.0);
    b.border(&[Side::N], &[(Kind::Gum, 0.5), (Kind::Outcrop, 0.5)], 30.0);
    let land = R::new(44.0, 90.0, 690.0, 500.0);
    b.scatter(&[(Kind::Palm, 1.0)], 4, land, 14.0);
    b.scatter(&[(Kind::Outcrop, 1.0)], 5, land, 10.0);
    b.scatter(&[(Kind::Spinifex, 1.0)], 16, land, 4.0);
    b.done()
}

fn coral_reef(ex: &[Vec<Exit>]) -> Room {
    // a sand cay in a lagoon: the only way here is by boat from Shell Beach
    let mut b = B::new(CORAL_REEF, "THE CORAL REEF", Theme::Cay, 736, ex);
    b.room.water.push(Water::Island { cx: 520.0, cy: 285.0, rx: 330.0, ry: 170.0 });
    b.room.marks.push(Mark::Reef);
    b.west_pier(300.0, Kind::Outrigger, vec![(SHELL_BEACH, 0)]);
    b.room.path_w = 22.0;
    b.room.paths.push(vec![(272.0, 300.0), (380.0, 296.0), (500.0, 280.0)]);
    for (x, y) in [(330.0, 190.0), (640.0, 180.0), (700.0, 330.0), (420.0, 400.0), (600.0, 410.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.put(Kind::Outcrop, 560.0, 300.0);
    b.put(Kind::Outcrop, 760.0, 250.0);
    b.room.ambient.push(Ambient::School { cx: 520.0, cy: 285.0, rx: 352.0, ry: 190.0, n: 12 });
    let isle = R::new(230.0, 140.0, 800.0, 430.0);
    b.scatter(&[(Kind::Spinifex, 1.0)], 12, isle, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 4, isle, 8.0);
    b.done()
}

fn jungle_shore(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(JUNGLE_SHORE, "THE JUNGLE SHORE", Theme::Maya, 806, ex);
    b.room.water.push(Water::EastSea { edge: 200.0 });
    b.room.water.push(Water::NorthSea { edge: 100.0 });
    b.east_pier(320.0, Kind::Longboat, vec![(GALE_HARBOR, 0)]);
    b.north_pier(330.0, Kind::Canoe, vec![(GREAT_LAKES, 1)]);
    b.room.path_w = 24.0;
    let (w, s) = (side_exit(&b, Side::W), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&w, (470.0, 320.0)));
    b.room.paths.push(from_gap(&s, (470.0, 320.0)));
    b.room.paths.push(vec![(470.0, 320.0), (600.0, 322.0), (688.0, 320.0)]);
    b.room.paths.push(vec![(470.0, 320.0), (400.0, 260.0), (330.0, 200.0)]);
    for (x, y) in [(620.0, 230.0), (650.0, 410.0), (600.0, 190.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.put(Kind::Stela, 560.0, 280.0);
    b.put(Kind::Stela, 560.0, 370.0);
    b.room.ambient.push(Ambient::Macaws { n: 4 });
    b.room.ambient.push(Ambient::Mist);
    b.border(&[Side::S, Side::W], &[(Kind::Jungle, 0.75), (Kind::Bush, 0.25)], 28.0);
    let land = R::new(44.0, 140.0, 690.0, 500.0);
    b.scatter(&[(Kind::Jungle, 1.0)], 10, land, 14.0);
    b.scatter(&[(Kind::Fern, 1.0)], 14, land, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, land, 8.0);
    b.done()
}

fn plaza_of_steps(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(PLAZA_OF_STEPS, "THE PLAZA OF STEPS", Theme::Maya, 816, ex);
    b.room.path_w = 26.0;
    let (e, s) = (side_exit(&b, Side::E), side_exit(&b, Side::S));
    let n = side_exit(&b, Side::N);
    b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    b.room.paths.push(from_gap(&s, (480.0, 300.0)));
    b.room.paths.push(from_gap(&n, (480.0, 300.0)));
    b.reserve.push(R::new(440.0, 56.0, 520.0, 300.0));
    b.room.paths.push(vec![(480.0, 300.0), (380.0, 296.0), (300.0, 270.0)]);
    b.put(Kind::MayaPyramid, 290.0, 240.0);
    b.put(Kind::BallCourt, 740.0, 190.0);
    for (x, y) in [(400.0, 160.0), (570.0, 160.0), (420.0, 380.0), (560.0, 380.0)] {
        b.put(Kind::Stela, x, y);
    }
    b.room.ambient.push(Ambient::Macaws { n: 4 });
    b.room.ambient.push(Ambient::Mist);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::Jungle, 0.75), (Kind::Bush, 0.25)], 28.0);
    b.scatter(&[(Kind::Jungle, 1.0)], 8, WALK, 14.0);
    b.scatter(&[(Kind::Fern, 1.0)], 14, WALK, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, WALK, 8.0);
    b.done()
}

fn sacred_sinkhole(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(SACRED_SINKHOLE, "THE SACRED SINKHOLE", Theme::Maya, 826, ex);
    b.room.path_w = 24.0;
    let (n, w) = (side_exit(&b, Side::N), side_exit(&b, Side::W));
    b.room.water.push(Water::Pond { cx: 580.0, cy: 320.0, rx: 190.0, ry: 110.0 });
    b.room.paths.push(from_gap(&n, (330.0, 200.0)));
    b.room.paths.push(from_gap(&w, (330.0, 200.0)));
    for (x, y) in [(400.0, 250.0), (390.0, 350.0), (560.0, 190.0), (770.0, 230.0), (760.0, 420.0)] {
        b.put(Kind::Stela, x, y);
    }
    b.room.ambient.push(Ambient::Macaws { n: 2 });
    b.room.ambient.push(Ambient::Mist);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::Jungle, 0.75), (Kind::Bush, 0.25)], 28.0);
    b.scatter(&[(Kind::Jungle, 1.0)], 10, WALK, 14.0);
    b.scatter(&[(Kind::Fern, 1.0)], 14, WALK, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, WALK, 8.0);
    b.done()
}

fn star_tower(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(STAR_TOWER, "THE STAR TOWER", Theme::Maya, 836, ex);
    b.room.path_w = 26.0;
    let (n, e) = (side_exit(&b, Side::N), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&n, (480.0, 330.0)));
    b.room.paths.push(from_gap(&e, (480.0, 330.0)));
    b.reserve.push(R::new(440.0, 56.0, 530.0, 400.0));
    b.put(Kind::Observatory, 730.0, 230.0);
    b.put(Kind::MayaPyramid, 250.0, 250.0);
    for (x, y) in [(560.0, 180.0), (400.0, 400.0), (620.0, 400.0)] {
        b.put(Kind::Stela, x, y);
    }
    b.room.ambient.push(Ambient::Macaws { n: 2 });
    b.room.ambient.push(Ambient::Mist);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::Jungle, 0.75), (Kind::Bush, 0.25)], 28.0);
    b.scatter(&[(Kind::Jungle, 1.0)], 8, WALK, 14.0);
    b.scatter(&[(Kind::Fern, 1.0)], 14, WALK, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, WALK, 8.0);
    b.done()
}

fn dolphin_isle(ex: &[Vec<Exit>]) -> Room {
    // a small Greek island of olive groves and a round temple, with dolphins in the bay
    let mut b = B::new(DOLPHIN_ISLE, "DOLPHIN ISLE", Theme::Greece, 896, ex);
    b.room.water.push(Water::Island { cx: 480.0, cy: 285.0, rx: 330.0, ry: 172.0 });
    b.north_pier(480.0, Kind::Trireme, vec![(LANTERN_HARBOR, 0)]);
    b.east_pier(320.0, Kind::Trireme, vec![(SHRINE_ISLE, 1)]);
    b.south_pier(480.0, Kind::Trireme, vec![(REED_LANDING, 0)]);
    b.room.path_w = 22.0;
    b.room.paths.push(vec![(480.0, 130.0), (480.0, 300.0), (480.0, 440.0)]);
    b.room.paths.push(vec![(480.0, 320.0), (600.0, 322.0), (690.0, 320.0)]);
    b.reserve.push(R::new(450.0, 56.0, 510.0, 500.0));
    b.put(Kind::Tholos, 330.0, 240.0);
    b.put(Kind::Fountain, 610.0, 250.0);
    for (x, y) in [(260.0, 330.0), (560.0, 400.0), (680.0, 200.0), (370.0, 170.0)] {
        b.put(Kind::Olive, x, y);
    }
    for (x, y) in [(260.0, 200.0), (720.0, 350.0)] {
        b.put(Kind::Cypress, x, y);
    }
    b.put(Kind::Statue, 400.0, 380.0);
    b.put(Kind::Amphora, 630.0, 380.0);
    b.room.ambient.push(Ambient::Dolphins { cx: 480.0, cy: 285.0, rx: 392.0, ry: 218.0, n: 3 });
    let isle = R::new(190.0, 140.0, 780.0, 440.0);
    b.scatter(&[(Kind::Olive, 1.0)], 4, isle, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, isle, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 4, isle, 8.0);
    b.done()
}

fn shrine_isle(ex: &[Vec<Exit>]) -> Room {
    // a rocky isle with a hilltop temple of columns, and a lighthouse for the ships
    let mut b = B::new(SHRINE_ISLE, "SHRINE ISLE", Theme::Greece, 906, ex);
    b.room.water.push(Water::Island { cx: 480.0, cy: 285.0, rx: 330.0, ry: 172.0 });
    b.north_pier(480.0, Kind::Trireme, vec![(WHITEWASH_HARBOR, 0)]);
    b.west_pier(300.0, Kind::Trireme, vec![(DOLPHIN_ISLE, 1)]);
    b.south_pier(480.0, Kind::Trireme, vec![(REED_LANDING, 0)]);
    b.room.path_w = 22.0;
    b.room.paths.push(vec![(480.0, 130.0), (480.0, 300.0), (480.0, 440.0)]);
    b.room.paths.push(vec![(272.0, 300.0), (380.0, 300.0), (480.0, 304.0)]);
    b.reserve.push(R::new(450.0, 56.0, 510.0, 500.0));
    b.put(Kind::Temple, 640.0, 250.0);
    b.put(Kind::Lighthouse, 300.0, 230.0);
    for (x, y) in [(560.0, 400.0), (380.0, 400.0), (720.0, 360.0)] {
        b.put(Kind::Cypress, x, y);
    }
    b.put(Kind::Olive, 260.0, 350.0);
    b.put(Kind::BrokenColumn, 400.0, 170.0);
    b.put(Kind::Column, 560.0, 160.0);
    b.room.ambient.push(Ambient::Dolphins { cx: 480.0, cy: 285.0, rx: 392.0, ry: 218.0, n: 2 });
    let isle = R::new(190.0, 140.0, 780.0, 440.0);
    b.scatter(&[(Kind::Rock, 1.0)], 6, isle, 8.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, isle, 8.0);
    b.done()
}

fn great_river(ex: &[Vec<Exit>]) -> Room {
    // the great river runs north to south; one long bridge carries the road across
    let mut b = B::new(GREAT_RIVER, "THE GREAT RIVER", Theme::Egypt, 916, ex);
    b.room.water.push(Water::Pond { cx: 600.0, cy: 280.0, rx: 120.0, ry: 330.0 });
    b.room.decks.push(R::new(468.0, 290.0, 732.0, 314.0));
    b.room.path_w = 28.0;
    let w = side_exit(&b, Side::W);
    b.room.paths.push(from_gap(&w, (472.0, 302.0)));
    let e = side_exit(&b, Side::E);
    b.room.paths.push(from_gap(&e, (730.0, 302.0)));
    for (x, y) in [(560.0, 130.0), (640.0, 210.0), (580.0, 400.0), (650.0, 470.0)] {
        b.put(Kind::Felucca, x, y);
    }
    for (x, y) in [(540.0, 240.0), (660.0, 350.0), (540.0, 450.0), (680.0, 90.0)] {
        b.put(Kind::ReedBoat, x, y);
    }
    for (x, y) in [(448.0, 200.0), (440.0, 250.0), (452.0, 360.0), (440.0, 420.0), (744.0, 190.0), (750.0, 410.0)] {
        b.put(Kind::Reed, x, y);
    }
    b.put(Kind::Shaduf, 770.0, 250.0);
    b.put(Kind::Shaduf, 400.0, 400.0);
    b.put(Kind::Obelisk, 820.0, 380.0);
    for (x, y) in [(830.0, 190.0), (880.0, 420.0)] {
        b.put(Kind::MudHut, x, y);
    }
    for (x, y) in [(330.0, 180.0), (360.0, 440.0), (800.0, 130.0), (880.0, 260.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::SandRock, 0.55), (Kind::Palm, 0.45)], 30.0);
    b.scatter(&[(Kind::SandRock, 0.5), (Kind::Rock, 0.5)], 6, WALK, 10.0);
    b.scatter(&[(Kind::Palm, 1.0)], 4, WALK, 14.0);
    b.done()
}

fn glazed_gate(ex: &[Vec<Exit>]) -> Room {
    // the walled city: a gate of glazed blue brick, with the river and its canals outside the wall
    let mut b = B::new(GLAZED_GATE, "THE GLAZED GATE", Theme::Egypt, 926, ex);
    b.room.water.push(Water::Pond { cx: 190.0, cy: 130.0, rx: 140.0, ry: 40.0 });
    b.room.path_w = 28.0;
    let (w, s) = (side_exit(&b, Side::W), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&w, (480.0, 360.0)));
    b.room.paths.push(from_gap(&s, (480.0, 360.0)));
    b.room.paths.push(vec![(480.0, 360.0), (480.0, 300.0), (480.0, 190.0)]);
    b.reserve.push(R::new(440.0, 56.0, 520.0, 500.0));
    b.put(Kind::GlazedGate, 480.0, 270.0);
    for (x, y) in [(300.0, 400.0), (680.0, 400.0), (300.0, 230.0), (690.0, 220.0)] {
        b.put(Kind::MudHut, x, y);
    }
    for (x, y) in [(120.0, 320.0), (820.0, 170.0), (810.0, 400.0), (620.0, 150.0), (370.0, 160.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.put(Kind::WingedBull, 420.0, 400.0);
    b.put(Kind::WingedBull, 540.0, 400.0);
    b.put(Kind::Amphora, 700.0, 330.0);
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::Palm, 0.5), (Kind::SandRock, 0.3), (Kind::Reed, 0.2)],
        30.0,
    );
    b.scatter(&[(Kind::Palm, 0.5), (Kind::Reed, 0.5)], 6, WALK, 12.0);
    b.scatter(&[(Kind::SandRock, 1.0)], 4, WALK, 10.0);
    b.done()
}

fn brick_mountain(ex: &[Vec<Exit>]) -> Room {
    // a great ziggurat above the plain, with a river and irrigated fields to the east
    let mut b = B::new(BRICK_MOUNTAIN, "THE BRICK MOUNTAIN", Theme::Egypt, 936, ex);
    b.room.water.push(Water::Pond { cx: 640.0, cy: 470.0, rx: 300.0, ry: 70.0 });
    b.room.path_w = 28.0;
    let (n, e) = (side_exit(&b, Side::N), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&n, (480.0, 280.0)));
    b.room.paths.push(from_gap(&e, (480.0, 280.0)));
    b.room.paths.push(vec![(480.0, 280.0), (420.0, 290.0), (350.0, 310.0)]);
    b.reserve.push(R::new(440.0, 56.0, 520.0, 300.0));
    b.put(Kind::Ziggurat, 250.0, 330.0);
    for (x, y) in [(600.0, 200.0), (700.0, 300.0), (820.0, 230.0), (110.0, 450.0)] {
        b.put(Kind::MudHut, x, y);
    }
    for (x, y) in [(580.0, 340.0), (130.0, 160.0), (720.0, 150.0), (400.0, 420.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.put(Kind::Shaduf, 560.0, 420.0);
    b.put(Kind::Shaduf, 780.0, 420.0);
    b.put(Kind::Felucca, 620.0, 480.0);
    b.put(Kind::Felucca, 780.0, 490.0);
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::Palm, 0.5), (Kind::SandRock, 0.3), (Kind::Reed, 0.2)],
        30.0,
    );
    b.scatter(&[(Kind::Palm, 0.4), (Kind::Reed, 0.6)], 6, WALK, 12.0);
    b.scatter(&[(Kind::SandRock, 1.0)], 4, WALK, 10.0);
    b.done()
}

fn bull_palace(ex: &[Vec<Exit>]) -> Room {
    // a processional way lined with winged bulls leads to the palace gate, with columned halls beside it
    let mut b = B::new(BULL_PALACE, "THE BULL PALACE", Theme::Egypt, 946, ex);
    b.room.path_w = 30.0;
    let (w, n, e) = (side_exit(&b, Side::W), side_exit(&b, Side::N), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&w, (480.0, 300.0)));
    b.room.paths.push(from_gap(&n, (480.0, 300.0)));
    b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    b.room.paths.push(vec![(480.0, 300.0), (600.0, 340.0), (700.0, 380.0)]);
    b.reserve.push(R::new(440.0, 56.0, 520.0, 330.0));
    b.put(Kind::GlazedGate, 720.0, 420.0);
    for (x, y) in [(560.0, 390.0), (560.0, 450.0), (640.0, 390.0), (640.0, 450.0)] {
        b.put(Kind::WingedBull, x, y);
    }
    for i in 0..4 {
        for j in 0..2 {
            b.put(Kind::Column, 160.0 + i as f32 * 60.0, 150.0 + j as f32 * 80.0);
        }
    }
    b.put(Kind::Fountain, 300.0, 400.0);
    for (x, y) in [(700.0, 200.0), (800.0, 180.0), (860.0, 330.0), (180.0, 420.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::Palm, 0.5), (Kind::SandRock, 0.3), (Kind::Cypress, 0.2)],
        30.0,
    );
    b.scatter(&[(Kind::Palm, 0.5), (Kind::Reed, 0.5)], 4, WALK, 12.0);
    b.scatter(&[(Kind::SandRock, 1.0)], 3, WALK, 10.0);
    b.done()
}

fn canal_gardens(ex: &[Vec<Exit>]) -> Room {
    // green terraces of date palms, cut by canals where small boats drift
    let mut b = B::new(CANAL_GARDENS, "THE CANAL GARDENS", Theme::Egypt, 956, ex);
    b.room.water.push(Water::Pond { cx: 480.0, cy: 440.0, rx: 360.0, ry: 58.0 });
    b.room.water.push(Water::Pond { cx: 200.0, cy: 140.0, rx: 70.0, ry: 50.0 });
    b.room.water.push(Water::Pond { cx: 800.0, cy: 140.0, rx: 70.0, ry: 50.0 });
    b.room.path_w = 26.0;
    let w = side_exit(&b, Side::W);
    b.room.paths.push(from_gap(&w, (480.0, 300.0)));
    b.room.paths.push(vec![(480.0, 300.0), (360.0, 320.0), (260.0, 330.0)]);
    b.room.paths.push(vec![(480.0, 300.0), (600.0, 320.0), (700.0, 330.0)]);
    b.reserve.push(R::new(44.0, 270.0, 520.0, 340.0));
    b.put(Kind::Fountain, 480.0, 190.0);
    for (x, y) in [
        (300.0, 150.0),
        (380.0, 250.0),
        (580.0, 250.0),
        (660.0, 150.0),
        (250.0, 380.0),
        (710.0, 380.0),
        (400.0, 380.0),
        (560.0, 380.0),
    ] {
        b.put(Kind::Palm, x, y);
    }
    b.put(Kind::Felucca, 300.0, 440.0);
    b.put(Kind::ReedBoat, 650.0, 450.0);
    b.put(Kind::Shaduf, 250.0, 330.0);
    b.put(Kind::Shaduf, 700.0, 330.0);
    b.put(Kind::WingedBull, 420.0, 130.0);
    b.put(Kind::WingedBull, 540.0, 130.0);
    for (x, y) in [(60.0, 400.0), (900.0, 400.0)] {
        b.put(Kind::Reed, x, y);
    }
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::Palm, 0.7), (Kind::Reed, 0.3)], 28.0);
    let land = R::new(44.0, 90.0, 916.0, 380.0);
    b.scatter(&[(Kind::Palm, 0.6), (Kind::Reed, 0.4)], 10, land, 12.0);
    b.done()
}

fn great_lakes(ex: &[Vec<Exit>]) -> Room {
    // the arrival: forested lake shore, with tipis and a carved pole, open water to the east and south
    let mut b = B::new(GREAT_LAKES, "THE GREAT LAKES", Theme::Downs, 966, ex);
    b.room.water.push(Water::EastSea { edge: 200.0 });
    b.room.water.push(Water::SouthSea { edge: 110.0 });
    b.east_pier(300.0, Kind::Canoe, vec![(GALE_HARBOR, 0)]);
    b.south_pier(330.0, Kind::Canoe, vec![(JUNGLE_SHORE, 1)]);
    b.room.path_w = 26.0;
    let (w, n) = (side_exit(&b, Side::W), side_exit(&b, Side::N));
    b.room.paths.push(from_gap(&w, (480.0, 290.0)));
    b.room.paths.push(from_gap(&n, (480.0, 290.0)));
    b.room.paths.push(vec![(480.0, 290.0), (580.0, 296.0), (688.0, 300.0)]);
    b.room.paths.push(vec![(480.0, 290.0), (400.0, 330.0), (330.0, 370.0)]);
    b.reserve.push(R::new(440.0, 56.0, 520.0, 290.0));
    b.put(Kind::Tipi, 220.0, 210.0);
    b.put(Kind::Tipi, 290.0, 180.0);
    b.put(Kind::CarvedPole, 600.0, 220.0);
    b.put(Kind::Canoe, 160.0, 380.0);
    b.put(Kind::Barrel, 560.0, 380.0);
    b.border(&[Side::N, Side::W], &[(Kind::Pine, 0.7), (Kind::Bush, 0.2), (Kind::Rock, 0.1)], 26.0);
    let land = R::new(44.0, 90.0, 690.0, 400.0);
    b.scatter(&[(Kind::Pine, 1.0)], 14, land, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 8, land, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 4, land, 8.0);
    b.done()
}

fn great_plains(ex: &[Vec<Exit>]) -> Room {
    // endless grass under a wide sky, with herds of bison and a camp of tipis
    let mut b = B::new(GREAT_PLAINS, "THE GREAT PLAINS", Theme::Downs, 976, ex);
    b.room.path_w = 28.0;
    for side in [Side::E, Side::N, Side::S] {
        let e = side_exit(&b, side);
        b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    }
    b.reserve.push(R::new(440.0, 56.0, 520.0, 500.0));
    for (x, y) in [(260.0, 370.0), (320.0, 410.0), (210.0, 430.0), (360.0, 340.0), (680.0, 400.0)] {
        b.critter(Species::Bison, x, y, 46.0);
    }
    b.put(Kind::Tipi, 680.0, 190.0);
    b.put(Kind::Tipi, 740.0, 220.0);
    b.put(Kind::Tipi, 640.0, 240.0);
    b.put(Kind::Bonfire, 690.0, 270.0);
    b.put(Kind::StandingStone, 240.0, 200.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::Bush, 0.6), (Kind::Pine, 0.2), (Kind::Rock, 0.2)], 28.0);
    b.scatter(&[(Kind::Bush, 1.0)], 12, WALK, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 4, WALK, 8.0);
    b.done()
}

fn grand_canyon(ex: &[Vec<Exit>]) -> Room {
    // red buttes and a river far below, in layers of stone
    let mut b = B::new(GRAND_CANYON, "THE GRAND CANYON", Theme::Outback, 986, ex);
    b.room.water.push(Water::Pond { cx: 230.0, cy: 400.0, rx: 190.0, ry: 36.0 });
    b.room.path_w = 28.0;
    let (s, e) = (side_exit(&b, Side::S), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&s, (480.0, 300.0)));
    b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    b.reserve.push(R::new(440.0, 56.0, 520.0, 500.0));
    b.put(Kind::Mesa, 200.0, 200.0);
    b.put(Kind::Mesa, 720.0, 170.0);
    b.put(Kind::Mesa, 760.0, 450.0);
    b.put(Kind::Outcrop, 360.0, 290.0);
    b.put(Kind::Outcrop, 600.0, 360.0);
    b.put(Kind::Termite, 560.0, 250.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::Outcrop, 0.6), (Kind::Spinifex, 0.4)], 30.0);
    b.scatter(&[(Kind::Spinifex, 1.0)], 10, WALK, 8.0);
    b.scatter(&[(Kind::Outcrop, 0.5), (Kind::Rock, 0.5)], 5, WALK, 8.0);
    b.done()
}

fn frozen_shore(ex: &[Vec<Exit>]) -> Room {
    // snow and drifting ice, with igloos and a cold sea to the north
    let mut b = B::new(FROZEN_SHORE, "THE FROZEN SHORE", Theme::Arctic, 996, ex);
    b.room.water.push(Water::NorthSea { edge: 120.0 });
    b.room.path_w = 26.0;
    let (w, s) = (side_exit(&b, Side::W), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&w, (480.0, 320.0)));
    b.room.paths.push(from_gap(&s, (480.0, 320.0)));
    b.room.paths.push(vec![(480.0, 320.0), (600.0, 300.0), (680.0, 270.0)]);
    b.reserve.push(R::new(440.0, 200.0, 520.0, 500.0));
    b.put(Kind::Igloo, 680.0, 250.0);
    b.put(Kind::Igloo, 780.0, 300.0);
    b.put(Kind::Igloo, 300.0, 250.0);
    b.put(Kind::Canoe, 220.0, 390.0);
    b.put(Kind::SnowRock, 400.0, 200.0);
    b.put(Kind::SnowRock, 860.0, 420.0);
    b.border(&[Side::S, Side::W, Side::E], &[(Kind::SnowPine, 0.6), (Kind::SnowRock, 0.4)], 28.0);
    let land = R::new(44.0, 170.0, 916.0, 500.0);
    b.scatter(&[(Kind::SnowPine, 1.0)], 8, land, 14.0);
    b.scatter(&[(Kind::SnowRock, 0.6), (Kind::Boulder, 0.4)], 7, land, 8.0);
    b.done()
}

/// The sea lanes of the Long Cloud Isles: for each island, the rooms its west and east piers sail to.
/// Outside rooms have a single pier (dock 0); between islands the arrival pier is the one that sails back.
fn isle_lanes(id: usize) -> [Vec<(usize, usize)>; 2] {
    const LANES: [(usize, [&[usize]; 2]); 5] = [
        (TIDE_LANDING, [&[SHELL_BEACH, MIST_RIVER], &[FERN_WOOD, STEAMING_VALE, STONE_GATE_ISLE]]),
        (FERN_WOOD, [&[TIDE_LANDING, STONE_GATE_ISLE], &[STEAMING_VALE, WATCHERS_ISLE]]),
        (STEAMING_VALE, [&[TIDE_LANDING, FERN_WOOD], &[STONE_GATE_ISLE, WATCHERS_ISLE]]),
        (STONE_GATE_ISLE, [&[TIDE_LANDING, FERN_WOOD], &[STEAMING_VALE, WATCHERS_ISLE]]),
        (WATCHERS_ISLE, [&[FERN_WOOD, STEAMING_VALE], &[STONE_GATE_ISLE, FERN_WOOD]]),
    ];
    let me = LANES.iter().find(|l| l.0 == id).expect("an island");
    let arrive = |to: usize| match LANES.iter().find(|l| l.0 == to) {
        Some(t) => (to, t.1.iter().position(|d| d.contains(&id)).expect("lanes are two-way")),
        None => (to, 0),
    };
    [me.1[0].iter().map(|&t| arrive(t)).collect(), me.1[1].iter().map(|&t| arrive(t)).collect()]
}

fn tide_landing(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(TIDE_LANDING, "TIDE LANDING", Theme::Pacific, 846, ex);
    b.room.water.push(Water::Island { cx: 480.0, cy: 285.0, rx: 330.0, ry: 172.0 });
    let [west, east] = isle_lanes(TIDE_LANDING);
    b.west_pier(300.0, Kind::Waka, west);
    b.east_pier(320.0, Kind::Waka, east);
    b.north_pier(480.0, Kind::Waka, vec![(WHITE_HERON, 0)]);
    b.room.path_w = 24.0;
    b.room.paths.push(vec![(272.0, 300.0), (380.0, 302.0), (480.0, 306.0), (600.0, 316.0), (690.0, 320.0)]);
    b.room.paths.push(vec![(480.0, 306.0), (480.0, 240.0), (480.0, 130.0)]);
    b.put(Kind::CarvedPole, 330.0, 262.0);
    b.put(Kind::CarvedPole, 330.0, 350.0);
    b.put(Kind::Pataka, 580.0, 214.0);
    b.put(Kind::Pataka, 700.0, 380.0);
    // the marae: stamped earth before the meeting house, where the haka is performed
    b.reserve.push(R::new(360.0, 350.0, 610.0, 440.0));
    b.put(Kind::MaraeGround, 480.0, 366.0);
    b.put(Kind::CarvedPole, 388.0, 388.0);
    b.put(Kind::CarvedPole, 572.0, 388.0);
    b.room.ambient.push(Ambient::Haka { x: 480.0, y: 412.0 });
    for (x, y) in [(250.0, 190.0), (700.0, 200.0), (260.0, 400.0)] {
        b.put(Kind::Palm, x, y);
    }
    let isle = R::new(190.0, 140.0, 780.0, 440.0);
    b.scatter(&[(Kind::TreeFern, 1.0)], 7, isle, 14.0);
    b.scatter(&[(Kind::Fern, 1.0)], 10, isle, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 4, isle, 8.0);
    b.done()
}

fn fern_wood(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(FERN_WOOD, "THE GREAT FERN WOOD", Theme::Pacific, 856, ex);
    b.room.water.push(Water::Island { cx: 480.0, cy: 285.0, rx: 330.0, ry: 172.0 });
    let [west, east] = isle_lanes(FERN_WOOD);
    b.west_pier(300.0, Kind::Waka, west);
    b.east_pier(320.0, Kind::Waka, east);
    b.north_pier(480.0, Kind::Waka, vec![(WHITE_HERON, 0)]);
    b.room.path_w = 22.0;
    b.room.paths.push(vec![(272.0, 300.0), (380.0, 300.0), (480.0, 308.0), (600.0, 316.0), (690.0, 320.0)]);
    b.room.paths.push(vec![(480.0, 308.0), (480.0, 240.0), (480.0, 130.0)]);
    for (x, y) in [(300.0, 390.0), (440.0, 420.0), (600.0, 400.0), (700.0, 380.0), (250.0, 340.0)] {
        b.put(Kind::Kauri, x, y);
    }
    b.room.ambient.push(Ambient::Mist);
    let isle = R::new(190.0, 140.0, 780.0, 440.0);
    b.scatter(&[(Kind::TreeFern, 1.0)], 10, isle, 12.0);
    b.scatter(&[(Kind::Fern, 1.0)], 16, isle, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 4, isle, 8.0);
    b.done()
}

fn steaming_vale(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(STEAMING_VALE, "THE STEAMING VALE", Theme::Pacific, 866, ex);
    b.room.water.push(Water::Island { cx: 480.0, cy: 285.0, rx: 330.0, ry: 172.0 });
    let [west, east] = isle_lanes(STEAMING_VALE);
    b.west_pier(300.0, Kind::Waka, west);
    b.east_pier(320.0, Kind::Waka, east);
    b.room.path_w = 22.0;
    b.room.paths.push(vec![(272.0, 300.0), (380.0, 300.0), (480.0, 306.0), (580.0, 312.0), (690.0, 320.0)]);
    // three steaming pools, each solid and each with a column of steam
    for (cx, cy, rx, ry) in [(610.0, 205.0, 66.0, 34.0), (680.0, 390.0, 56.0, 30.0), (540.0, 400.0, 40.0, 24.0)] {
        b.room.marks.push(Mark::Pool { cx, cy, rx, ry });
        b.room.extra.push(R::new(cx - rx * 0.9, cy - ry * 0.9, cx + rx * 0.9, cy + ry * 0.9));
        b.room.ambient.push(Ambient::Steam { x: cx, y: cy - 4.0 });
    }
    // the village: a meeting house, a storehouse, carved posts and a palisade
    b.put(Kind::Wharenui, 340.0, 232.0);
    b.put(Kind::Pataka, 250.0, 380.0);
    b.put(Kind::CarvedPole, 270.0, 280.0);
    b.put(Kind::CarvedPole, 420.0, 280.0);
    b.put(Kind::Palisade, 400.0, 400.0);
    for (x, y) in [(230.0, 190.0), (470.0, 170.0)] {
        b.put(Kind::TreeFern, x, y);
    }
    let isle = R::new(190.0, 140.0, 780.0, 440.0);
    b.scatter(&[(Kind::TreeFern, 1.0)], 4, isle, 14.0);
    b.scatter(&[(Kind::Fern, 1.0)], 10, isle, 4.0);
    b.scatter(&[(Kind::Rock, 1.0)], 5, isle, 8.0);
    b.done()
}

fn stone_gate_isle(ex: &[Vec<Exit>]) -> Room {
    // a coral isle in a lagoon
    let mut b = B::new(STONE_GATE_ISLE, "THE STONE GATE ISLE", Theme::Cay, 876, ex);
    b.room.water.push(Water::Island { cx: 480.0, cy: 285.0, rx: 330.0, ry: 172.0 });
    b.room.marks.push(Mark::Reef);
    let [west, east] = isle_lanes(STONE_GATE_ISLE);
    b.west_pier(300.0, Kind::Outrigger, west);
    b.east_pier(320.0, Kind::Outrigger, east);
    b.room.path_w = 22.0;
    b.room.paths.push(vec![(272.0, 300.0), (380.0, 300.0), (480.0, 306.0), (600.0, 314.0), (690.0, 320.0)]);
    b.put(Kind::StoneGate, 480.0, 250.0);
    for (x, y) in [(280.0, 200.0), (700.0, 200.0), (720.0, 400.0), (330.0, 400.0), (520.0, 410.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.put(Kind::Rock, 400.0, 340.0);
    b.put(Kind::Rock, 640.0, 360.0);
    b.room.ambient.push(Ambient::School { cx: 480.0, cy: 285.0, rx: 352.0, ry: 190.0, n: 12 });
    let isle = R::new(190.0, 150.0, 780.0, 430.0);
    b.scatter(&[(Kind::Fern, 1.0)], 8, isle, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 4, isle, 8.0);
    b.done()
}

fn watchers_isle(ex: &[Vec<Exit>]) -> Room {
    // a grassy island of giant stone heads, in the manner of Rapa Nui
    let mut b = B::new(WATCHERS_ISLE, "THE WATCHERS ISLE", Theme::Pacific, 886, ex);
    b.room.water.push(Water::Island { cx: 480.0, cy: 285.0, rx: 330.0, ry: 172.0 });
    let [west, east] = isle_lanes(WATCHERS_ISLE);
    b.west_pier(300.0, Kind::Outrigger, west);
    b.east_pier(320.0, Kind::Outrigger, east);
    b.room.path_w = 22.0;
    b.room.paths.push(vec![(272.0, 300.0), (380.0, 302.0), (480.0, 306.0), (600.0, 314.0), (690.0, 320.0)]);
    // the great platform faces the sea, the quarry heads stand in the grass behind it
    b.put(Kind::MoaiRow, 480.0, 262.0);
    for (x, y) in [(260.0, 380.0), (330.0, 420.0), (620.0, 400.0), (700.0, 420.0), (250.0, 190.0), (720.0, 190.0)] {
        b.put(Kind::Moai, x, y);
    }
    let isle = R::new(190.0, 140.0, 780.0, 440.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, isle, 8.0);
    b.scatter(&[(Kind::Fern, 1.0)], 8, isle, 4.0);
    b.scatter(&[(Kind::Rock, 1.0)], 6, isle, 8.0);
    b.done()
}

/// All rooms, indexed by id.
pub fn build() -> Vec<Room> {
    let ex = exits();
    let rooms = vec![
        deep_wood(&ex),
        mistletoe_grove(&ex),
        hillfort(&ex),
        giants_ring(&ex),
        gale_harbor(&ex),
        mead_hall(&ex),
        rune_ridge(&ex),
        ember_forge(&ex),
        grand_forum(&ex),
        high_citadel(&ex),
        high_meadows(&ex),
        sand_arena(&ex),
        aqueduct_road(&ex),
        lantern_harbor(&ex),
        stone_theatre(&ex),
        oracle_cliff(&ex),
        whitewash_harbor(&ex),
        reed_landing(&ex),
        great_peaks(&ex),
        hall_of_pillars(&ex),
        valley_of_sleepers(&ex),
        cliff_monastery(&ex),
        pearl_tomb(&ex),
        stair_ghats(&ex),
        long_wall(&ex),
        vermilion_palace(&ex),
        clay_army(&ex),
        mist_river(&ex),
        sunrise_cove(&ex),
        sacred_peak(&ex),
        white_heron(&ex),
        quiet_garden(&ex),
        red_plains(&ex),
        great_monolith(&ex),
        shell_beach(&ex),
        coral_reef(&ex),
        jungle_shore(&ex),
        plaza_of_steps(&ex),
        sacred_sinkhole(&ex),
        star_tower(&ex),
        tide_landing(&ex),
        fern_wood(&ex),
        steaming_vale(&ex),
        stone_gate_isle(&ex),
        watchers_isle(&ex),
        dolphin_isle(&ex),
        shrine_isle(&ex),
        great_river(&ex),
        glazed_gate(&ex),
        brick_mountain(&ex),
        bull_palace(&ex),
        canal_gardens(&ex),
        great_lakes(&ex),
        great_plains(&ex),
        grand_canyon(&ex),
        frozen_shore(&ex),
    ];
    debug_assert_eq!(rooms.len(), ROOM_COUNT);
    rooms
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Cv;
    use macroquad::prelude::vec2;
    use std::collections::{HashSet, VecDeque};

    #[test]
    fn exits_lead_back_where_they_came_from() {
        let rooms = build();
        assert_eq!(rooms.len(), ROOM_COUNT);
        for r in &rooms {
            assert!(!r.exits.is_empty() || !r.docks.is_empty(), "{} cannot be left", r.name);
            for (i, e) in r.exits.iter().enumerate() {
                let t = &rooms[e.to];
                let back = &t.exits[e.to_exit];
                assert_eq!((back.to, back.to_exit), (r.id, i), "{} exit {i} is not reciprocal", r.name);
                assert_eq!(back.side, e.side.opposite(), "{} exit {i} sides do not face", r.name);
            }
        }
    }

    /// Every place the hero can start from in a room: each entrance and each dock.
    fn starts(r: &Room) -> Vec<macroquad::prelude::Vec2> {
        let mut v: Vec<_> = (0..r.exits.len()).map(|i| r.arrival(i).0).collect();
        v.extend(r.docks.iter().map(|d| vec2(d.stand.0, d.stand.1)));
        v
    }

    fn flood(r: &Room, start: macroquad::prelude::Vec2, step: f32) -> HashSet<(i32, i32)> {
        let key = |p: macroquad::prelude::Vec2| ((p.x / step) as i32, (p.y / step) as i32);
        let mut seen = HashSet::new();
        let mut q = VecDeque::new();
        seen.insert(key(start));
        q.push_back(start);
        while let Some(p) = q.pop_front() {
            for d in [vec2(step, 0.0), vec2(-step, 0.0), vec2(0.0, step), vec2(0.0, -step)] {
                let n = p + d;
                if n.x < 0.0 || n.y < 0.0 || n.x > AW as f32 || n.y > AH as f32 {
                    continue;
                }
                if !r.blocked(n) && seen.insert(key(n)) {
                    q.push_back(n);
                }
            }
        }
        seen
    }

    #[test]
    fn every_exit_can_be_reached_from_every_arrival() {
        let rooms = build();
        for r in &rooms {
            let step = 4.0;
            let key = |p: macroquad::prelude::Vec2| ((p.x / step) as i32, (p.y / step) as i32);
            let points = starts(r);
            for (i, &start) in points.iter().enumerate() {
                assert!(!r.blocked(start), "{}: start {i} is inside something", r.name);
                let seen = flood(r, start, step);
                for (j, &goal) in points.iter().enumerate() {
                    assert!(seen.contains(&key(goal)), "{}: cannot walk from start {i} to start {j}", r.name);
                }
                for (j, e) in r.exits.iter().enumerate() {
                    // and out through the gap itself
                    let mid = (e.lo + e.hi) / 2.0;
                    let out = match e.side {
                        Side::N => vec2(mid, 2.0),
                        Side::S => vec2(mid, AH as f32 - 1.0),
                        Side::W => vec2(2.0, mid),
                        Side::E => vec2(AW as f32 - 2.0, mid),
                    };
                    assert!(seen.contains(&key(out)), "{}: the gap of exit {j} cannot be reached", r.name);
                    assert_eq!(r.exit_at(out * 2.0), Some(j));
                }
            }
        }
    }

    #[test]
    fn most_of_each_room_is_open_and_connected() {
        for r in &build() {
            let step = 6.0;
            let start = starts(r)[0];
            let key = |p: macroquad::prelude::Vec2| ((p.x / step) as i32, (p.y / step) as i32);
            let seen = flood(r, start, step);
            let mut free = 0;
            let mut cut_off = 0;
            let mut y = BAND_N + 4.0;
            while y < AH as f32 - BAND_S {
                let mut x = BAND_W + 4.0;
                while x < AW as f32 - BAND_E {
                    if !r.blocked(vec2(x, y)) {
                        free += 1;
                        if !seen.contains(&key(vec2(x, y))) {
                            cut_off += 1;
                        }
                    }
                    x += step;
                }
                y += step;
            }
            assert!(free > 1500, "{} is too cramped ({free})", r.name);
            assert!(cut_off * 20 < free, "{}: {cut_off} of {free} free spots are walled off", r.name);
        }
    }

    #[test]
    fn docks_lead_somewhere_and_back() {
        let rooms = build();
        for r in &rooms {
            for (i, d) in r.docks.iter().enumerate() {
                assert!(!d.to.is_empty(), "{} dock {i} goes nowhere", r.name);
                for &(room, dock) in &d.to {
                    assert!(rooms[room].docks.len() > dock, "{} dock {i} leads to a missing dock", r.name);
                }
                assert!((d.out.0 * d.out.0 + d.out.1 * d.out.1 - 1.0).abs() < 1e-3);
            }
        }
        // every room can be reached on foot or by boat from the start
        let mut seen = vec![false; rooms.len()];
        let mut q = VecDeque::from([FOREST]);
        seen[FOREST] = true;
        while let Some(i) = q.pop_front() {
            let next =
                rooms[i].exits.iter().map(|e| e.to).chain(rooms[i].docks.iter().flat_map(|d| d.to.iter().map(|t| t.0)));
            for n in next.collect::<Vec<_>>() {
                if !seen[n] {
                    seen[n] = true;
                    q.push_back(n);
                }
            }
        }
        assert!(seen.iter().all(|&s| s), "unreachable rooms: {:?}", seen);
    }

    #[test]
    fn links_agree_with_the_world_map() {
        use crate::worldmap::POS;
        for &(a, side, b) in LINKS {
            let (pa, pb) = (POS[a], POS[b]);
            let (dx, dy) = (pb.0 - pa.0, pb.1 - pa.1);
            let ok = match side {
                Side::E => dy == 0 && dx > 0,
                Side::W => dy == 0 && dx < 0,
                Side::S => dx == 0 && dy > 0,
                Side::N => dx == 0 && dy < 0,
            };
            assert!(ok, "link {a} -> {b} leaves by {side:?} but the map puts them at {pa:?} and {pb:?}");
            // nothing may sit between two linked rooms on the map
            let steps = dx.abs().max(dy.abs());
            for k in 1..steps {
                let cell = (pa.0 + dx.signum() * k, pa.1 + dy.signum() * k);
                assert!(!POS.contains(&cell), "link {a} -> {b} passes through the room at {cell:?}");
            }
        }
    }

    #[test]
    fn every_arrival_is_clear_and_does_not_bounce_back() {
        let rooms = build();
        for r in &rooms {
            for (i, e) in r.exits.iter().enumerate() {
                let (p, _) = r.arrival(i);
                assert!(!r.blocked(p), "{}: arrival through exit {i} is blocked", r.name);
                assert_eq!(r.exit_at(p * 2.0), None, "{}: arrival through exit {i} would leave again at once", r.name);
                // the gap on this side must be where the other room's gap is, so the hero comes out in line
                let back = &rooms[e.to].exits[e.to_exit];
                assert_eq!((e.lo, e.hi), (back.lo, back.hi), "{} exit {i} gaps are not aligned", r.name);
            }
            for (i, d) in r.docks.iter().enumerate() {
                let p = vec2(d.stand.0, d.stand.1);
                assert_eq!(r.exit_at(p * 2.0), None, "{}: dock {i} stands in an exit", r.name);
            }
        }
    }

    #[test]
    fn boat_trips_can_be_made_both_ways() {
        let rooms = build();
        for r in &rooms {
            for (i, d) in r.docks.iter().enumerate() {
                for &(room, dock) in &d.to {
                    let back = &rooms[room].docks[dock];
                    assert!(
                        back.to.iter().any(|t| t.0 == r.id),
                        "{} dock {i} sails to {} but there is no way back by boat",
                        r.name,
                        rooms[room].name
                    );
                }
            }
        }
    }

    #[test]
    fn the_coral_reef_is_reached_only_from_inside_its_cluster() {
        let rooms = build();
        let reef = &rooms[CORAL_REEF];
        assert!(reef.exits.is_empty(), "the reef must have no walking exits");
        let mut entrances = 0;
        for r in &rooms {
            let by_foot = r.exits.iter().any(|e| e.to == CORAL_REEF);
            let by_boat = r.docks.iter().any(|d| d.to.iter().any(|t| t.0 == CORAL_REEF));
            if by_foot || by_boat {
                entrances += 1;
                assert_eq!(cluster(r.id), cluster(CORAL_REEF), "{} leads to the reef from outside its cluster", r.name);
            }
        }
        assert!(entrances >= 1, "nothing leads to the reef");
        // the Southern Reach cannot be walked to, and is entered by sea only at Red Plains and Shell Beach
        for r in &rooms {
            if cluster(r.id) == cluster(SHELL_BEACH) {
                continue;
            }
            assert!(
                r.exits.iter().all(|e| cluster(e.to) != cluster(SHELL_BEACH)),
                "{} has a walking exit into the Southern Reach",
                r.name
            );
            for d in &r.docks {
                assert!(
                    d.to.iter()
                        .all(|t| cluster(t.0) != cluster(SHELL_BEACH) || t.0 == SHELL_BEACH || t.0 == RED_PLAINS),
                    "{} sails into the Southern Reach anywhere but Shell Beach and Red Plains",
                    r.name
                );
            }
        }
        assert!(rooms[MIST_RIVER].docks.iter().any(|d| d.to.iter().any(|t| t.0 == RED_PLAINS)));
    }

    #[test]
    fn the_long_cloud_isles_are_all_islands_with_busy_docks() {
        let rooms = build();
        for r in &rooms[TIDE_LANDING..=WATCHERS_ISLE] {
            assert!(r.exits.is_empty(), "{} must have no walking exits", r.name);
            assert!(r.docks.len() >= 2, "{} should have piers on at least two sides", r.name);
            let total: usize = r.docks.iter().map(|d| d.to.len()).sum();
            assert!(total >= 4, "{} offers only {total} sea routes", r.name);
            for d in r.docks.iter().take(2) {
                assert!(d.to.len() >= 2, "{} has a pier with fewer than two destinations", r.name);
            }
        }
    }

    /// Where a docked room lies on the overview map (east is +x, south is +y).
    fn geo(id: usize) -> Option<(f32, f32)> {
        Some(match id {
            GIANTS_RING => (0.5, 1.0),
            GALE_HARBOR => (2.0, 0.0),
            JUNGLE_SHORE => (0.0, 2.0),
            GREAT_LAKES => (0.2, -0.6),
            LANTERN_HARBOR => (1.0, 2.0),
            WHITEWASH_HARBOR => (2.0, 2.0),
            DOLPHIN_ISLE => (1.2, 2.55),
            SHRINE_ISLE => (1.8, 2.55),
            REED_LANDING => (1.6, 3.0),
            MIST_RIVER => (4.0, 2.0),
            SUNRISE_COVE => (5.0, 2.0),
            WHITE_HERON => (5.0, 2.3),
            RED_PLAINS => (4.0, 3.0),
            SHELL_BEACH => (4.4, 3.4),
            TIDE_LANDING => (5.5, 3.0),
            FERN_WOOD => (5.2, 3.2),
            _ => return None,
        })
    }

    fn toward(from: (f32, f32), to: (f32, f32)) -> (f32, f32) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        if dx.abs() >= dy.abs() { (dx.signum(), 0.0) } else { (0.0, dy.signum()) }
    }

    #[test]
    fn every_pier_faces_the_way_the_boat_goes() {
        let rooms = build();
        for r in &rooms {
            for (i, d) in r.docks.iter().enumerate() {
                for &(to, at) in &d.to {
                    if cluster(r.id) == cluster(to) {
                        continue;
                    }
                    let (a, b) = (geo(r.id).expect("geo"), geo(to).expect("geo"));
                    assert_eq!(d.out, toward(a, b), "{} pier {i} faces the wrong way for {}", r.name, rooms[to].name);
                    assert_eq!(
                        rooms[to].docks[at].out,
                        toward(b, a),
                        "{} arrives at the wrong pier of {}",
                        r.name,
                        rooms[to].name
                    );
                }
            }
        }
    }

    #[test]
    fn exactly_the_island_rooms_need_a_boat() {
        let rooms = build();
        let mut seen = vec![false; rooms.len()];
        let mut q = VecDeque::from([FOREST]);
        seen[FOREST] = true;
        while let Some(i) = q.pop_front() {
            for e in &rooms[i].exits {
                if !seen[e.to] {
                    seen[e.to] = true;
                    q.push_back(e.to);
                }
            }
        }
        let boat_only: Vec<usize> = (0..rooms.len()).filter(|&i| !seen[i]).collect();
        let expected = vec![
            GIANTS_RING,
            SUNRISE_COVE,
            SACRED_PEAK,
            WHITE_HERON,
            QUIET_GARDEN,
            RED_PLAINS,
            GREAT_MONOLITH,
            SHELL_BEACH,
            CORAL_REEF,
            JUNGLE_SHORE,
            PLAZA_OF_STEPS,
            SACRED_SINKHOLE,
            STAR_TOWER,
            TIDE_LANDING,
            FERN_WOOD,
            STEAMING_VALE,
            STONE_GATE_ISLE,
            WATCHERS_ISLE,
            DOLPHIN_ISLE,
            SHRINE_ISLE,
            GREAT_LAKES,
            GREAT_PLAINS,
            GRAND_CANYON,
            FROZEN_SHORE,
        ];
        assert_eq!(boat_only, expected, "the set of rooms that cannot be walked to has changed");
    }

    #[test]
    fn leaving_and_stepping_out_of_trees() {
        let rooms = build();
        let r = &rooms[FOREST];
        assert_eq!(r.exit_at(vec2(960.0, 560.0)), None);
        // a spot inside the north wall is moved to open ground
        let p = r.free_spot(vec2(100.0, 40.0));
        assert!(!r.blocked(p / 2.0));
        // the props are drawn back to front
        assert!(r.props.windows(2).all(|w| w[0].y <= w[1].y));
        assert_eq!(r.split_at(-1.0), 0);
        assert_eq!(r.split_at(1e6), r.props.len());
    }

    #[test]
    fn sliding_along_a_wall() {
        let rooms = build();
        let r = &rooms[FOREST];
        // walking diagonally into the top wall keeps the sideways motion
        let from = vec2(480.0, 60.0 * 2.0);
        let to = from + vec2(10.0, -30.0);
        let p = r.resolve(from, to, 0.0);
        assert!(p.x > from.x, "should slide sideways");
        assert!(p.y >= from.y - 0.01 || !r.blocked(p / 2.0));
    }

    /// `BN_ROOMS=/tmp/room cargo test dump_rooms` writes /tmp/room0.ppm ... for every room.
    #[test]
    fn dump_rooms() {
        let Ok(prefix) = std::env::var("BN_ROOMS") else { return };
        assert!(prefix.contains('/'), "BN_ROOMS must be a path prefix such as /tmp/room, not a bare name");
        for r in &build() {
            let mut cv = paint_ground(r, 0);
            for p in &r.props {
                let s = props::sprite(p.kind, p.v);
                cv.blit(&s.cv, p.x.round() as i32 - s.ox, p.y.round() as i32 - s.oy);
            }
            for i in 0..r.exits.len() {
                if std::env::var("BN_NOMARK").is_ok() {
                    break;
                }
                let (a, _) = r.arrival(i);
                let mut hero = Cv::new(10, 30);
                hero.rect(0, 0, 10, 30, [230, 60, 60]);
                cv.blit(&hero, a.x as i32 - 5, a.y as i32 - 30);
            }
            let cv = cv.graded();
            let mut out = format!("P6\n{} {}\n255\n", cv.w, cv.h).into_bytes();
            for p in &cv.px {
                out.extend_from_slice(&p[..3]);
            }
            std::fs::write(format!("{prefix}{}.ppm", r.id), out).unwrap();
        }
    }
}

/// The layout audit: finds props that overlap, sit on a road, a pier or the shore, or are cut off by the room edge.
/// `cargo test audit_report -- --nocapture` prints the findings for every room; the rooms already redone must be clean.
#[cfg(test)]
mod audit {
    use super::*;

    /// Kinds that are meant to crowd together (the forest wall, undergrowth) and are left out of the overlap checks.
    fn filler(k: Kind) -> bool {
        matches!(
            k,
            Kind::ForestTree
                | Kind::Bush
                | Kind::Fern
                | Kind::Rock
                | Kind::Boulder
                | Kind::Cherry
                | Kind::Pine
                | Kind::Spruce
                | Kind::Birch
        )
    }

    fn rect_hit(a: &R, b: &R, pad: f32) -> bool {
        a.x0 < b.x1 + pad && a.x1 > b.x0 - pad && a.y0 < b.y1 + pad && a.y1 > b.y0 - pad
    }

    fn rects(p: &Prop) -> Vec<R> {
        props::footprint(p.kind).iter().map(|f| R::new(p.x + f.0, p.y + f.1, p.x + f.2, p.y + f.3)).collect()
    }

    /// The opaque bounding box of a prop's sprite, in room coordinates.
    fn art_box(p: &Prop) -> R {
        let s = props::sprite(p.kind, p.v);
        let (mut x0, mut y0, mut x1, mut y1) = (s.cv.w, s.cv.h, 0, 0);
        for y in 0..s.cv.h {
            for x in 0..s.cv.w {
                if s.cv.opaque(x, y) {
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x + 1);
                    y1 = y1.max(y + 1);
                }
            }
        }
        R::new(p.x + (x0 - s.ox) as f32, p.y + (y0 - s.oy) as f32, p.x + (x1 - s.ox) as f32, p.y + (y1 - s.oy) as f32)
    }

    fn area(r: &R) -> f32 {
        (r.x1 - r.x0).max(0.0) * (r.y1 - r.y0).max(0.0)
    }

    fn overlap(a: &R, b: &R) -> f32 {
        area(&R::new(a.x0.max(b.x0), a.y0.max(b.y0), a.x1.min(b.x1), a.y1.min(b.y1)))
    }

    fn near_path(r: &Room, f: &R, margin: f32) -> bool {
        r.paths.iter().any(|path| {
            smooth_path(path).iter().any(|&(x, y)| {
                let (cx, cy) = (x.clamp(f.x0, f.x1), y.clamp(f.y0, f.y1));
                ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() < r.path_w / 2.0 + margin
            })
        })
    }

    pub fn audit(r: &Room) -> Vec<String> {
        let mut out = Vec::new();
        let name = |p: &Prop| format!("{:?} at ({:.0}, {:.0})", p.kind, p.x, p.y);
        let walk = R::new(BAND_W, BAND_N, AW as f32 - BAND_E, AH as f32 - BAND_S + 10.0);
        let boxes: Vec<(R, Vec<R>)> = r.props.iter().map(|p| (art_box(p), rects(p))).collect();
        for (i, p) in r.props.iter().enumerate() {
            let (art, fp) = &boxes[i];
            if filler(p.kind) && !matches!(p.kind, Kind::Rock | Kind::Boulder) {
                // trees and bushes may stand in the border, but not on a road, a pier or the water
                if fp.iter().any(|f| near_path(r, f, -2.0)) {
                    out.push(format!("{} stands on a road", name(p)));
                }
                if r.decks.iter().any(|d| rect_hit(&R::new(p.x - 4.0, p.y - 4.0, p.x + 4.0, p.y + 2.0), d, 0.0)) {
                    out.push(format!("{} stands on a pier", name(p)));
                }
                if r.in_water(p.x, p.y) {
                    out.push(format!("{} stands in the water", name(p)));
                }
                continue;
            }
            for f in fp {
                if r.exits.iter().any(|e| rect_hit(f, &exit_zone(e), 0.0)) {
                    out.push(format!("{} blocks an exit", name(p)));
                }
                if fp.iter().any(|f| near_path(r, f, 2.0)) {
                    out.push(format!("{} stands on a road", name(p)));
                    break;
                }
                if r.decks.iter().any(|d| rect_hit(f, d, 1.0)) {
                    out.push(format!("{} overlaps a pier", name(p)));
                }
                if !matches!(p.kind, Kind::Cauldron | Kind::Bonfire)
                    && r.plazas.iter().any(|(pr, _)| rect_hit(f, pr, 0.0))
                {
                    out.push(format!("{} overlaps a plaza", name(p)));
                }
            }
            if r.in_water(p.x, p.y) || r.in_water(p.x, p.y - 8.0) {
                out.push(format!("{} stands in the water", name(p)));
            }
            if art.x0 < 2.0 || art.x1 > AW as f32 - 2.0 || art.y0 < 2.0 || art.y1 > AH as f32 + 2.0 {
                out.push(format!("{} is cut off by the room edge", name(p)));
            }
            let _ = walk;
            for (j, q) in r.props.iter().enumerate().skip(i + 1) {
                if filler(p.kind) && filler(q.kind) {
                    continue;
                }
                let (art2, fp2) = &boxes[j];
                if fp.iter().any(|a| fp2.iter().any(|b| rect_hit(a, b, 1.0))) {
                    out.push(format!("{} touches {}", name(p), name(q)));
                    continue;
                }
                if q.kind == Kind::Fern || p.kind == Kind::Fern {
                    continue;
                }
                let small = area(art).min(area(art2));
                let limit = if filler(p.kind) || filler(q.kind) { 0.3 } else { 0.18 };
                if small > 0.0 && overlap(art, art2) / small > limit {
                    out.push(format!("{} and {} overlap in the picture", name(p), name(q)));
                }
            }
        }
        out.sort();
        out.dedup();
        out
    }

    #[test]
    fn audit_report() {
        let rooms = build();
        for r in &rooms {
            let found = audit(r);
            if std::env::var("BN_AUDIT").is_ok() || r.id < 8 {
                println!("{} ({}): {} findings", r.name, r.id, found.len());
                for f in &found {
                    println!("    {f}");
                }
            }
        }
    }

    #[test]
    fn the_redone_rooms_pass_the_audit() {
        let rooms = build();
        for r in rooms.iter().take(8) {
            let found = audit(r);
            assert!(found.is_empty(), "{}: {:#?}", r.name, found);
        }
    }

    #[test]
    fn no_door_is_blocked_by_a_stone_or_a_tree() {
        for r in &build() {
            for b in r.props.iter().filter(|p| crate::interior::enterable(p.kind)) {
                let z = R::new(b.x - 36.0, b.y - 4.0, b.x + 36.0, b.y + 36.0);
                for p in r.props.iter().filter(|p| !std::ptr::eq(*p, b) && !crate::interior::enterable(p.kind)) {
                    let hit = props::footprint(p.kind).iter().any(|f| {
                        let (x0, y0, x1, y1) = (p.x + f.0, p.y + f.1, p.x + f.2, p.y + f.3);
                        x0 < z.x1 && x1 > z.x0 && y0 < z.y1 && y1 > z.y0
                    });
                    assert!(!hit, "{}: a {:?} stands in front of a {:?}", r.name, p.kind, b.kind);
                }
            }
        }
    }

    #[test]
    fn no_bush_or_house_stands_half_in_the_northern_lights() {
        for r in build().iter().filter(|r| r.ambient.iter().any(|a| matches!(a, Ambient::Aurora))) {
            // trees may stand in front of the sky, as at any edge; bushes, stones and buildings must clear it
            for p in r.props.iter().filter(|p| !props::has_canopy(p.kind)) {
                let top = p.y - props::sprite(p.kind, p.v).oy as f32;
                assert!(top >= crate::ambient::SKY, "{}: a {:?} reaches up into the sky ({top})", r.name, p.kind);
            }
        }
    }
}
