//! The rooms of the world and how they connect.
//!
//! Rooms are grouped in clusters (the Green Hollows, the Rimelands, ...). `LINKS` lists every walk-through
//! connection once; both exits are made from it, so they always match. Boats connect the rest through the
//! docks. Room ids are stored in saves: only ever add new ids at the end.

mod green;
use green::*;
mod viking;
use viking::*;
mod marble;
use marble::*;
mod lotus;
use lotus::*;
mod nile;
use nile::*;
mod maya;
mod olive;
use maya::*;
mod mesopotamia;
use mesopotamia::*;
mod outback;
mod pacific;
use olive::*;
use outback::*;
use pacific::*;
mod china;
use china::*;
mod japan;
use japan::*;
mod broad;
use broad::*;
mod broad_lands;
use broad_lands::*;

use crate::ambient::Ambient;
use crate::canvas::{hash, rnd};
use crate::creatures::{Spawn, Species};
use crate::props::{self, Kind};
use crate::world::*;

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
pub const GRAND_CANYON: usize = 54;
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
pub const INUKSUK_COAST: usize = 59;

/// Which cluster a room belongs to, for the banner under the room name.
pub fn cluster(id: usize) -> &'static str {
    match id {
        0..=3 => "THE GREEN HOLLOWS",
        4..=7 => "THE RIMELANDS",
        8 | 11..=13 => "THE MARBLE DOMINION",
        9 | 14..=16 | 45 | 46 | 60 => "THE OLIVE COAST",
        17..=20 | 47 => "THE GOLDEN RIVER",
        24..=27 | 61 => "THE CELESTIAL COURT",
        48..=51 | 62..=64 => "THE TWIN RIVERS",
        52..=59 => "THE BROAD LANDS",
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
    (GREAT_PLAINS, Side::N, GRAND_CANYON),
    (GREAT_PLAINS, Side::S, PLAZA_OF_STEPS),
    (GRAND_CANYON, Side::E, FROZEN_SHORE),
    (FROZEN_SHORE, Side::S, GREAT_LAKES),
    (GREAT_PLAINS, Side::W, SPIRIT_FIELD),
    (GRAND_CANYON, Side::W, CLIFF_PALACE),
    (SPIRIT_FIELD, Side::N, CLIFF_PALACE),
    (GRAND_CANYON, Side::N, INUKSUK_COAST),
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
        Kind::Villa => (148.0, 134.0, 6.0),
        Kind::ForumTemple => (124.0, 135.0, 17.0),
        Kind::Basilica => (158.0, 139.0, 6.0),
        Kind::ForumFountain => (86.0, 93.0, 5.0),
        Kind::Pharos => (76.0, 214.0, 4.0),
        Kind::Taberna => (82.0, 89.0, 6.0),
        Kind::WaysideTomb => (112.0, 128.0, 8.0),
        Kind::Bathhouse => (148.0, 120.0, 9.0),
        Kind::ForumColumn => (46.0, 168.0, 5.0),
        Kind::ForumStatue => (55.0, 107.0, 2.0),
        _ => return None,
    })
}

/// How far the picture of a large feature of a redone cluster reaches: (left, right, up, down). Their pictures lean to the
/// east, so a symmetric reach would waste half of it. Trees are not listed: they may overlap each other.
fn wide_reach(kind: Kind) -> Option<(f32, f32, f32, f32)> {
    Some(match kind {
        Kind::GreekTemple => (58.0, 147.0, 125.0, 10.0),
        Kind::RoundTemple => (57.0, 65.0, 103.0, 6.0),
        Kind::Stoa => (116.0, 150.0, 117.0, 3.0),
        Kind::Propylon => (74.0, 116.0, 96.0, 3.0),
        Kind::Treasury => (33.0, 88.0, 106.0, 11.0),
        Kind::Skene => (105.0, 133.0, 89.0, 10.0),
        Kind::Krene => (51.0, 72.0, 73.0, 8.0),
        Kind::Altar => (31.0, 48.0, 56.0, 4.0),
        Kind::CubeHouse => (47.0, 74.0, 86.0, 8.0),
        Kind::Windmill => (31.0, 55.0, 99.0, 6.0),
        Kind::GreekStatue => (18.0, 37.0, 105.0, 2.0),
        Kind::Ruin => (53.0, 86.0, 68.0, 4.0),
        Kind::Caique => (49.0, 49.0, 45.0, 11.0),
        Kind::Chorten => (77.0, 77.0, 118.0, 13.0),
        Kind::Gompa => (103.0, 147.0, 168.0, 6.0),
        Kind::WheelHouse => (37.0, 63.0, 58.0, 6.0),
        Kind::PrayerFlags => (111.0, 111.0, 110.0, 12.0),
        Kind::ManiRow => (81.0, 81.0, 53.0, 13.0),
        Kind::Mausoleum => (101.0, 166.0, 148.0, 8.0),
        Kind::Darwaza => (93.0, 108.0, 142.0, 8.0),
        Kind::Chhatri => (35.0, 42.0, 64.0, 6.0),
        Kind::Gopura => (65.0, 102.0, 163.0, 6.0),
        Kind::Vimana => (46.0, 75.0, 163.0, 6.0),
        Kind::Ghat => (101.0, 98.0, 78.0, 18.0),
        Kind::GreatPyramid => (121.0, 161.0, 151.0, 5.0),
        Kind::Androsphinx => (33.0, 72.0, 74.0, 6.0),
        Kind::PylonGate => (94.0, 113.0, 144.0, 9.0),
        Kind::Hypostyle => (104.0, 146.0, 98.0, 6.0),
        Kind::Needle => (43.0, 44.0, 133.0, 7.0),
        Kind::LotusColumn => (26.0, 26.0, 110.0, 12.0),
        Kind::RockTomb => (85.0, 114.0, 99.0, 13.0),
        Kind::NileHouse => (35.0, 62.0, 87.0, 6.0),
        Kind::WaterLift => (56.0, 56.0, 91.0, 11.0),
        Kind::DatePalm => (71.0, 71.0, 144.0, 8.0),
        Kind::PapyrusStand => (46.0, 46.0, 94.0, 8.0),
        Kind::Barque => (131.0, 131.0, 123.0, 29.0),
        Kind::Colossus => (27.0, 58.0, 119.0, 4.0),
        Kind::ImperialHall => (149.0, 181.0, 120.0, 10.0),
        Kind::TierPagoda => (55.0, 111.0, 238.0, 5.0),
        Kind::TeaPavilion => (67.0, 91.0, 87.0, 6.0),
        Kind::Gazebo => (57.0, 76.0, 75.0, 4.0),
        Kind::Paifang => (122.0, 118.0, 82.0, 4.0),
        Kind::Rampart => (115.0, 128.0, 101.0, 3.0),
        Kind::StoneLion => (21.0, 34.0, 50.0, 4.0),
        Kind::ClayWarrior => (16.0, 29.0, 95.0, 3.0),
        Kind::KarstPeak => (101.0, 101.0, 218.0, 14.0),
        Kind::BambooStand => (56.0, 56.0, 152.0, 10.0),
        Kind::PlumTree => (81.0, 81.0, 152.0, 10.0),
        Kind::PalaceLantern => (31.0, 31.0, 108.0, 4.0),
        Kind::ShrineHall => (95.0, 122.0, 69.0, 7.0),
        Kind::ToriiGate => (50.0, 51.0, 83.0, 5.0),
        Kind::Tenshu => (87.0, 161.0, 219.0, 9.0),
        Kind::Minka => (69.0, 92.0, 83.0, 6.0),
        Kind::FivePagoda => (63.0, 109.0, 188.0, 5.0),
        Kind::StoneLantern => (31.0, 31.0, 98.0, 4.0),
        Kind::Sakura => (86.0, 86.0, 162.0, 10.0),
        Kind::BlackPine => (81.0, 91.0, 142.0, 10.0),
        Kind::ZenStones => (66.0, 66.0, 85.0, 7.0),
        Kind::CastleWall => (113.0, 131.0, 78.0, 2.0),
        Kind::Fujiyama => (201.0, 201.0, 188.0, 14.0),
        Kind::RedMonolith => (261.0, 261.0, 142.0, 10.0),
        Kind::RockShelter => (75.0, 118.0, 134.0, 6.0),
        Kind::BarkHut => (47.0, 75.0, 50.0, 6.0),
        Kind::Boab => (86.0, 86.0, 142.0, 10.0),
        Kind::Pandanus => (71.0, 71.0, 132.0, 10.0),
        Kind::ShellMidden => (56.0, 56.0, 58.0, 4.0),
        Kind::BarkCanoe => (101.0, 101.0, 79.0, 23.0),
        Kind::StepPyramid => (111.0, 151.0, 236.0, 4.0),
        Kind::TempleHall => (127.0, 161.0, 100.0, 6.0),
        Kind::Caracol => (67.0, 111.0, 135.0, 5.0),
        Kind::BallCourt => (142.0, 181.0, 103.0, 2.0),
        Kind::MayaHouse => (57.0, 84.0, 61.0, 6.0),
        Kind::Stela => (17.0, 28.0, 82.0, 4.0),
        Kind::Ceiba => (111.0, 111.0, 232.0, 10.0),
        Kind::CohunePalm => (76.0, 76.0, 150.0, 12.0),
        Kind::Jungle => (66.0, 66.0, 162.0, 10.0),
        Kind::VineRuin => (41.0, 67.0, 60.0, 2.0),
        Kind::MayaCanoe => (101.0, 101.0, 79.0, 23.0),
        Kind::Wharenui => (93.0, 146.0, 86.0, 9.0),
        Kind::Pataka => (31.0, 62.0, 102.0, 1.0),
        Kind::Fale => (69.0, 94.0, 77.0, 5.0),
        Kind::CarvedPole => (28.0, 28.0, 123.0, 9.0),
        Kind::Moai => (16.0, 25.0, 87.0, 6.0),
        Kind::MoaiRow => (154.0, 190.0, 108.0, 9.0),
        Kind::StoneGate => (99.0, 111.0, 126.0, 4.0),
        Kind::Palisade => (84.0, 98.0, 60.0, 2.0),
        Kind::TreeFern => (76.0, 76.0, 143.0, 9.0),
        Kind::Kauri => (101.0, 101.0, 230.0, 12.0),
        Kind::Pohutukawa => (101.0, 101.0, 150.0, 12.0),
        Kind::Coconut => (86.0, 86.0, 161.0, 11.0),
        Kind::Waka => (111.0, 111.0, 87.0, 25.0),
        Kind::Outrigger => (111.0, 111.0, 139.0, 13.0),
        Kind::Ziggurat => (105.0, 161.0, 187.0, 4.0),
        Kind::GlazedGate => (117.0, 148.0, 134.0, 4.0),
        Kind::WingedBull => (27.0, 40.0, 65.0, 3.0),
        Kind::MudHut => (39.0, 72.0, 75.0, 6.0),
        Kind::Badgir => (42.0, 80.0, 124.0, 3.0),
        Kind::Apadana => (117.0, 166.0, 134.0, 10.0),
        Kind::BrickWall => (84.0, 96.0, 56.0, 3.0),
        Kind::Pavilion => (39.0, 72.0, 97.0, 4.0),
        Kind::Pomegranate => (56.0, 56.0, 102.0, 10.0),
        Kind::Shaduf => (46.0, 64.0, 54.0, 2.0),
        Kind::ReedBoat => (101.0, 101.0, 79.0, 23.0),
        Kind::Tipi => (46.0, 46.0, 106.0, 6.0),
        Kind::Wigwam => (45.0, 72.0, 51.0, 4.0),
        Kind::BarkLonghouse => (89.0, 130.0, 49.0, 7.0),
        Kind::Pueblo => (75.0, 80.0, 94.0, 6.0),
        Kind::CliffDwelling => (77.0, 104.0, 104.0, 5.0),
        Kind::Igloo => (18.0, 76.0, 47.0, 9.0),
        Kind::Totem => (46.0, 46.0, 163.0, 9.0),
        Kind::Mesa => (77.0, 151.0, 155.0, 4.0),
        Kind::Hoodoo => (19.0, 42.0, 97.0, 0.0),
        Kind::Saguaro => (46.0, 46.0, 124.0, 8.0),
        Kind::Inukshuk => (38.0, 50.0, 81.0, 2.0),
        Kind::Sage => (26.0, 26.0, 31.0, 7.0),
        Kind::Canoe => (101.0, 101.0, 79.0, 23.0),
        Kind::Kayak => (101.0, 101.0, 80.0, 22.0),
        Kind::LampPillar => (14.0, 19.0, 125.0, 4.0),
        Kind::Yak => (36.0, 36.0, 36.0, 8.0),
        Kind::Elephant => (42.0, 42.0, 56.0, 8.0),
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
                wade: 0.0,
                decks: Vec::new(),
                paths: Vec::new(),
                path_w: 30.0,
                plazas: Vec::new(),
                extra: Vec::new(),
                docks: Vec::new(),
                marks: Vec::new(),
                ambient: Vec::new(),
                critters: Vec::new(),
                npcs: Vec::new(),
                folk: Vec::new(),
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

    /// An old druid who starts at (x, y); the game moves and draws him (`druid.rs`).
    fn npc(&mut self, x: f32, y: f32) {
        self.room.npcs.push((x, y));
    }

    /// One of the folk (a figure of `characters::CHARS`) who stands near (x, y) and watches the hero.
    fn folk(&mut self, ch: usize, x: f32, y: f32) {
        self.room.folk.push((ch, x, y));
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
        } else if let (true, Some((l, r, up, down))) = (self.clear_art, wide_reach(kind)) {
            self.reserve.push(R::new(x - l, y - up, x + r, y + down));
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
                Kind::ForestTree => Some((40.0, 84.0, 4.0)),
                Kind::OliveTree | Kind::AlpinePine | Kind::MangoTree => Some((44.0, 100.0, 4.0)),
                Kind::Banyan => Some((90.0, 130.0, 4.0)),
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
            if self.clear_art
                && self.reserve.iter().any(|r| x > r.x0 - 24.0 && x < r.x1 + 24.0 && y > r.y0 && y < r.y1 + 64.0)
            {
                continue;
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
        grand_canyon(&ex),
        frozen_shore(&ex),
        wild_rice_shallows(&ex),
        spirit_field(&ex),
        cliff_palace(&ex),
        inuksuk_coast(&ex),
        running_field(&ex),
        dragon_lair(&ex),
        keep_gate(&ex),
        barracks_hall(&ex),
        throne_hall(&ex),
    ];
    debug_assert_eq!(rooms.len(), ROOM_COUNT);
    rooms
}

#[cfg(test)]
mod tests;

/// The layout audit: finds props that overlap, sit on a road, a pier or the shore, or are cut off by the room edge.
/// `cargo test audit_report -- --nocapture` prints the findings for every room; the rooms already redone must be clean.
#[cfg(test)]
mod audit;
