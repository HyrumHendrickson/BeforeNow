//! The rooms of the world and how they connect.
//!
//! Rooms are grouped in clusters (the Green Hollows, the Rimelands, ...). `LINKS` lists every walk-through
//! connection once; both exits are made from it, so they always match. Boats connect the rest through the
//! docks. Room ids are stored in saves: only ever add new ids at the end.

mod green;
use green::*;
mod rimelands;
use rimelands::*;
mod marble;
use marble::*;
mod lotus;
use lotus::*;
mod golden;
use golden::*;
mod olive;
mod vine;
use vine::*;
mod twin_rivers;
use twin_rivers::*;
mod long_cloud;
mod southern;
use long_cloud::*;
use olive::*;
use southern::*;
mod celestial;
use celestial::*;
mod sunrise;
use sunrise::*;
mod broad;
use broad::*;
mod broad_lands;
use broad_lands::*;

use crate::ambient::Ambient;
use crate::canvas::{hash, rnd};
use crate::creatures::{Spawn, Species, Wild};
use crate::props::{self, Kind};
use crate::world::*;

mod table;
pub use table::{CLUSTERS, ROOMS, cluster};

mod reach;
use reach::*;

mod builder;
use builder::*;

pub const ROOM_COUNT: usize = 65;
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
pub const TRIUMPHAL_WAY: usize = 11;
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
pub const RED_GORGE: usize = 54;
pub const FROZEN_SHORE: usize = 55;
/// The games field below the Oracle Cliff: a running track, and the philosopher.
pub const RUNNING_FIELD: usize = 60;
pub const DRAGON_LAIR: usize = 61;
/// The tyrant's keep in the Twin Rivers: the gate, the barracks hall and the throne hall.
pub const KEEP_GATE: usize = 62;
pub const BARRACKS_HALL: usize = 63;
pub const THRONE_HALL: usize = 64;
pub const WILD_RICE_SHALLOWS: usize = 56;
pub const SPIRIT_FIELD: usize = 57;
pub const CLIFF_PALACE: usize = 58;
pub const CAIRN_COAST: usize = 59;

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
    (GRAND_FORUM, Side::S, TRIUMPHAL_WAY),
    (TRIUMPHAL_WAY, Side::E, STONE_THEATRE),
    (TRIUMPHAL_WAY, Side::S, AQUEDUCT_ROAD),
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
    (GREAT_PLAINS, Side::N, RED_GORGE),
    (GREAT_PLAINS, Side::S, PLAZA_OF_STEPS),
    (RED_GORGE, Side::E, FROZEN_SHORE),
    (FROZEN_SHORE, Side::S, GREAT_LAKES),
    (GREAT_PLAINS, Side::W, SPIRIT_FIELD),
    (RED_GORGE, Side::W, CLIFF_PALACE),
    (SPIRIT_FIELD, Side::N, CLIFF_PALACE),
    (RED_GORGE, Side::N, CAIRN_COAST),
    (FROZEN_SHORE, Side::E, WILD_RICE_SHALLOWS),
    // the one way on foot into the Southern Reach, so that its elder can be met before anyone can sail
    (VERMILION_PALACE, Side::S, GREAT_MONOLITH),
    (ORACLE_CLIFF, Side::S, RUNNING_FIELD),
    (LONG_WALL, Side::N, DRAGON_LAIR),
    (BULL_PALACE, Side::S, KEEP_GATE),
    (KEEP_GATE, Side::S, BARRACKS_HALL),
    (BARRACKS_HALL, Side::S, THRONE_HALL),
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

const WALK: R = R { x0: 44.0, y0: 56.0, x1: 916.0, y1: 500.0 };

/// Gap ranges: every gap on a north or south side is `NS_GAP`, on a west or east side `WE_GAP`.
const NS_GAP: (f32, f32) = (420.0, 540.0);
const WE_GAP: (f32, f32) = (210.0, 330.0);

/// A raised rock or terrace across the room: its face runs from `x0` to `x1` with the top edge at `y` and a stair cut into it
/// between `stair.0` and `stair.1`. The face blocks the hero everywhere but on the stair, and nothing is scattered on it.
fn terrace(b: &mut B, x0: f32, x1: f32, y: f32, h: f32, polygonal: bool, stair: (f32, f32)) {
    b.room.marks.push(Mark::Cliff { x0, x1, y, h, polygonal, stair: Some(stair) });
    b.room.extra.push(R::new(x0, y + 3.0, stair.0, y + h));
    b.room.extra.push(R::new(stair.1, y + 3.0, x1 + 4.0, y + h));
    b.reserve.push(R::new(x0, y - 4.0, x1 + 6.0, y + h + 10.0));
}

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

/// All rooms, indexed by id.
pub fn build() -> Vec<Room> {
    let ex = exits();
    let mut rooms = vec![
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
        triumphal_way(&ex),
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
        red_gorge(&ex),
        frozen_shore(&ex),
        wild_rice_shallows(&ex),
        spirit_field(&ex),
        cliff_palace(&ex),
        cairn_coast(&ex),
        running_field(&ex),
        dragon_lair(&ex),
        keep_gate(&ex),
        barracks_hall(&ex),
        throne_hall(&ex),
    ];
    debug_assert_eq!(rooms.len(), ROOM_COUNT);
    for r in &mut rooms {
        crate::creatures::add_theme_life(r);
    }
    rooms
}

#[cfg(test)]
mod tests;

/// The layout audit: finds props that overlap, sit on a road, a pier or the shore, or are cut off by the room edge.
/// `cargo test audit_report -- --nocapture` prints the findings for every room; the rooms already redone must be clean.
#[cfg(test)]
mod audit;
