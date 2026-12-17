//! The one table of where things are: each cluster (its name, tune, tile and colour on the world map) and each room
//! (its cluster and its square on the map grid). A new room is one more line in `ROOMS`; a new cluster one more in
//! `CLUSTERS`.

use super::ROOM_COUNT;
use crate::music::Track;

/// A cluster of rooms: one land of the old world.
pub struct Cluster {
    /// Shown under a room's name as the hero comes in.
    pub name: &'static str,
    pub track: Track,
    /// Where its tile sits on the world map's overview (column, row).
    pub tile: (i32, i32),
    /// Its colour on the world map.
    pub colour: (u8, u8, u8),
}

/// Where a room lies: its cluster (an index into `CLUSTERS`) and its square on the map grid (column, row; columns grow
/// eastward and rows southward, so a room's east exit reaches the room to its east).
pub struct Place {
    pub cluster: usize,
    pub grid: (i32, i32),
}

const GREEN_HOLLOWS: usize = 0;
const RIMELANDS: usize = 1;
const MARBLE_DOMINION: usize = 2;
const OLIVE_COAST: usize = 3;
const LOTUS_HEIGHTS: usize = 4;
const GOLDEN_RIVER: usize = 5;
const CELESTIAL_COURT: usize = 6;
const SUNRISE_ISLES: usize = 7;
const SOUTHERN_REACH: usize = 8;
const VINE_KINGDOMS: usize = 9;
const LONG_CLOUD_ISLES: usize = 10;
const TWIN_RIVERS: usize = 11;
const BROAD_LANDS: usize = 12;

/// The clusters, in the order their first room appears.
pub const CLUSTERS: [Cluster; 13] = [
    Cluster { name: "THE GREEN HOLLOWS", track: Track::GreenHollows, tile: (1, 1), colour: (96, 190, 96) },
    Cluster { name: "THE RIMELANDS", track: Track::Rimelands, tile: (2, 0), colour: (130, 170, 230) },
    Cluster { name: "THE MARBLE DOMINION", track: Track::Marble, tile: (1, 2), colour: (214, 120, 100) },
    Cluster { name: "THE OLIVE COAST", track: Track::OliveCoast, tile: (2, 2), colour: (236, 236, 244) },
    Cluster { name: "THE LOTUS HEIGHTS", track: Track::LotusHeights, tile: (3, 2), colour: (210, 110, 190) },
    Cluster { name: "THE GOLDEN RIVER", track: Track::GoldenRiver, tile: (2, 3), colour: (232, 196, 90) },
    Cluster { name: "THE CELESTIAL COURT", track: Track::CelestialCourt, tile: (4, 2), colour: (230, 84, 70) },
    Cluster { name: "THE SUNRISE ISLES", track: Track::SunriseIsles, tile: (5, 2), colour: (248, 160, 190) },
    Cluster { name: "THE SOUTHERN REACH", track: Track::SouthernReach, tile: (4, 3), colour: (240, 148, 60) },
    Cluster { name: "THE VINE KINGDOMS", track: Track::VineKingdoms, tile: (0, 1), colour: (176, 232, 56) },
    Cluster { name: "THE LONG CLOUD ISLES", track: Track::LongCloudIsles, tile: (5, 3), colour: (96, 214, 226) },
    Cluster { name: "THE TWIN RIVERS", track: Track::TwinRivers, tile: (3, 3), colour: (70, 120, 226) },
    Cluster { name: "THE BROAD LANDS", track: Track::BroadLands, tile: (0, 0), colour: (176, 124, 78) },
];

/// Every room, by id.
pub const ROOMS: [Place; ROOM_COUNT] = [
    Place { cluster: GREEN_HOLLOWS, grid: (0, 2) },    // Deep Wood
    Place { cluster: GREEN_HOLLOWS, grid: (1, 2) },    // Mistletoe Grove
    Place { cluster: GREEN_HOLLOWS, grid: (1, 3) },    // Hillfort
    Place { cluster: GREEN_HOLLOWS, grid: (-1, 2) },   // Ring of Giants
    Place { cluster: RIMELANDS, grid: (0, 0) },        // Gale Harbor
    Place { cluster: RIMELANDS, grid: (1, 0) },        // Mead Hall
    Place { cluster: RIMELANDS, grid: (1, 1) },        // Rune Ridge
    Place { cluster: RIMELANDS, grid: (0, 1) },        // Ember Forge
    Place { cluster: MARBLE_DOMINION, grid: (1, 4) },  // Grand Forum
    Place { cluster: OLIVE_COAST, grid: (2, 4) },      // High Citadel
    Place { cluster: LOTUS_HEIGHTS, grid: (4, 4) },    // High Meadows
    Place { cluster: MARBLE_DOMINION, grid: (1, 5) },  // Triumphal Way
    Place { cluster: MARBLE_DOMINION, grid: (1, 6) },  // Cypress Road
    Place { cluster: MARBLE_DOMINION, grid: (1, 7) },  // Lantern Harbor
    Place { cluster: OLIVE_COAST, grid: (2, 5) },      // Stone Theatre
    Place { cluster: OLIVE_COAST, grid: (3, 5) },      // Oracle Cliff
    Place { cluster: OLIVE_COAST, grid: (2, 6) },      // Whitewash Harbor
    Place { cluster: GOLDEN_RIVER, grid: (2, 7) },     // Reed Landing
    Place { cluster: GOLDEN_RIVER, grid: (3, 7) },     // Great Peaks
    Place { cluster: GOLDEN_RIVER, grid: (2, 8) },     // Hall of Pillars
    Place { cluster: GOLDEN_RIVER, grid: (3, 8) },     // Valley of Sleepers
    Place { cluster: LOTUS_HEIGHTS, grid: (4, 5) },    // Cliff Monastery
    Place { cluster: LOTUS_HEIGHTS, grid: (5, 4) },    // Pearl Tomb
    Place { cluster: LOTUS_HEIGHTS, grid: (5, 5) },    // Stair Ghats
    Place { cluster: CELESTIAL_COURT, grid: (6, 4) },  // Long Wall
    Place { cluster: CELESTIAL_COURT, grid: (6, 5) },  // Vermilion Palace
    Place { cluster: CELESTIAL_COURT, grid: (7, 4) },  // Clay Army
    Place { cluster: CELESTIAL_COURT, grid: (7, 5) },  // Mist River
    Place { cluster: SUNRISE_ISLES, grid: (8, 5) },    // Floating Gate Cove
    Place { cluster: SUNRISE_ISLES, grid: (9, 5) },    // Sacred Peak
    Place { cluster: SUNRISE_ISLES, grid: (8, 6) },    // White Heron
    Place { cluster: SUNRISE_ISLES, grid: (9, 6) },    // Quiet Garden
    Place { cluster: SOUTHERN_REACH, grid: (7, 6) },   // Red Plains
    Place { cluster: SOUTHERN_REACH, grid: (6, 6) },   // Great Monolith
    Place { cluster: SOUTHERN_REACH, grid: (7, 7) },   // Shell Beach
    Place { cluster: SOUTHERN_REACH, grid: (8, 7) },   // Coral Reef
    Place { cluster: VINE_KINGDOMS, grid: (-2, 0) },   // Jungle Shore
    Place { cluster: VINE_KINGDOMS, grid: (-3, 0) },   // Plaza of Steps
    Place { cluster: VINE_KINGDOMS, grid: (-2, 1) },   // Sacred Sinkhole
    Place { cluster: VINE_KINGDOMS, grid: (-3, 1) },   // Star Tower
    Place { cluster: LONG_CLOUD_ISLES, grid: (7, 8) }, // Tide Landing
    Place { cluster: LONG_CLOUD_ISLES, grid: (8, 8) }, // Great Fern Wood
    Place { cluster: LONG_CLOUD_ISLES, grid: (8, 9) }, // Steaming Vale
    Place { cluster: LONG_CLOUD_ISLES, grid: (7, 9) }, // Stone Gate Isle
    Place { cluster: LONG_CLOUD_ISLES, grid: (9, 8) }, // Watchers Isle
    Place { cluster: OLIVE_COAST, grid: (0, 8) },      // Dolphin Isle
    Place { cluster: OLIVE_COAST, grid: (1, 8) },      // Shrine Isle
    Place { cluster: GOLDEN_RIVER, grid: (4, 7) },     // Great River
    Place { cluster: TWIN_RIVERS, grid: (5, 6) },      // Glazed Gate
    Place { cluster: TWIN_RIVERS, grid: (4, 6) },      // Brick Mountain
    Place { cluster: TWIN_RIVERS, grid: (5, 7) },      // Bull Palace
    Place { cluster: TWIN_RIVERS, grid: (6, 7) },      // Canal Gardens
    Place { cluster: BROAD_LANDS, grid: (-2, -1) },    // Great Lakes
    Place { cluster: BROAD_LANDS, grid: (-3, -1) },    // Great Plains
    Place { cluster: BROAD_LANDS, grid: (-3, -2) },    // Grand Canyon
    Place { cluster: BROAD_LANDS, grid: (-2, -2) },    // Frozen Shore
    Place { cluster: BROAD_LANDS, grid: (-1, -2) },    // Wild Rice Shallows
    Place { cluster: BROAD_LANDS, grid: (-4, -1) },    // Spirit Field
    Place { cluster: BROAD_LANDS, grid: (-4, -2) },    // Cliff Palace
    Place { cluster: BROAD_LANDS, grid: (-3, -3) },    // Inuksuk Coast
    Place { cluster: OLIVE_COAST, grid: (3, 6) },      // Running Field
    Place { cluster: CELESTIAL_COURT, grid: (6, 3) },  // Dragon's Lair
    Place { cluster: TWIN_RIVERS, grid: (5, 8) },      // Keep Gate
    Place { cluster: TWIN_RIVERS, grid: (5, 9) },      // Barracks Hall
    Place { cluster: TWIN_RIVERS, grid: (5, 10) },     // Throne Hall
];

/// The cluster room `id` belongs to.
pub fn cluster(id: usize) -> &'static Cluster {
    &CLUSTERS[ROOMS[id].cluster]
}
