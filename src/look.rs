//! The one table that says how each redone cluster paints its ground.
//!
//! Every redone cluster supplies the same ten painters (ground, roads, paving, water, shore, jetties, ground detail and
//! the worn skirts round big props). `world/ground.rs` and `hollows.rs` ask this table instead of knowing the clusters,
//! so a new cluster is added in one place here and nowhere else in the ground code. The shadow pass (`shadows::cast`)
//! and the water's frame count are the same for every cluster and live outside this table.

use crate::canvas::{Cv, Rgb};
use crate::world::{Prop, Theme};
use crate::{heights, lotus, marble, olive, regions, rimelands};

pub type Ok<'a> = &'a dyn Fn(i32, i32) -> bool;

/// A rectangle as `(x0, y0, x1, y1)`.
pub type Rect4 = (f32, f32, f32, f32);

/// Paints the front face of a paved court.
pub type FrontFn = fn(&mut Cv, Rect4, u32);

/// Paints a jetty or bridge over water.
pub type DeckFn = fn(&mut Cv, Rect4, u32, Ok);

/// A raised rock or terrace: `(x0, x1, top y, height, fitted blocks, stair gap, seed)`.
pub type CliffFn = fn(&mut Cv, f32, f32, f32, f32, bool, Option<(f32, f32)>, u32);

pub struct Look {
    pub terrain: fn(i32, i32, u32, f32) -> Rgb,
    pub path: fn(f32, (f32, f32), i32, i32, u32) -> Rgb,
    pub plaza: fn(i32, i32, bool, u32) -> Rgb,
    /// The front face of a rectangular paved court `(x0, y0, x1, y1)`, if the cluster gives its paving thickness.
    pub plaza_front: Option<FrontFn>,
    pub water: fn(f32, i32, i32, u32, u32, u32) -> Rgb,
    pub beach: fn(f32, i32, i32, u32, Rgb) -> Rgb,
    pub deck: DeckFn,
    pub decorate: fn(u32, &mut Cv, Ok),
    pub skirts: fn(&mut Cv, &[Prop], u32),
    /// The raised rock or terrace of `Mark::Cliff`.
    pub cliff: CliffFn,
    /// The painted range along the top of a room with `Mark::Mountains`, if the cluster has one.
    pub range: Option<fn(&mut Cv, u32)>,
}

fn marble_front(cv: &mut Cv, r: (f32, f32, f32, f32), seed: u32) {
    marble::plaza_front(cv, r.0, r.1, r.2, r.3, seed)
}

fn olive_front(cv: &mut Cv, r: (f32, f32, f32, f32), seed: u32) {
    olive::plaza_front(cv, r.0, r.2, r.3, seed)
}

static RIME: Look = Look {
    terrain: rimelands::terrain,
    path: rimelands::path_pixel,
    plaza: rimelands::plaza_pixel,
    plaza_front: None,
    water: rimelands::water,
    beach: rimelands::beach,
    deck: rimelands::deck,
    decorate: rimelands::decorate,
    skirts: rimelands::skirts,
    cliff: olive::cliff,
    range: None,
};

static MARBLE: Look = Look {
    terrain: marble::terrain,
    path: marble::path_pixel,
    plaza: marble::plaza_pixel,
    plaza_front: Some(marble_front),
    water: marble::water,
    beach: marble::beach,
    deck: marble::deck,
    decorate: marble::decorate,
    skirts: marble::skirts,
    cliff: olive::cliff,
    range: None,
};

static OLIVE: Look = Look {
    terrain: olive::terrain,
    path: olive::path_pixel,
    plaza: olive::plaza_pixel,
    plaza_front: Some(olive_front),
    water: olive::water,
    beach: olive::beach,
    deck: olive::deck,
    decorate: olive::decorate,
    skirts: olive::skirts,
    cliff: olive::cliff,
    range: None,
};

/// The cays differ from the mainland only in their sand.
/// A `Look` made of the shared region painters of `regions.rs`.
macro_rules! shared {
    ($name:ident, $m:ident) => {
        static $name: Look = Look {
            terrain: regions::$m::terrain,
            path: regions::$m::path_pixel,
            plaza: regions::$m::plaza_pixel,
            plaza_front: Some(regions::$m::plaza_front),
            water: regions::$m::water,
            beach: regions::$m::beach,
            deck: regions::$m::deck,
            decorate: regions::$m::decorate,
            skirts: regions::$m::skirts,
            cliff: regions::$m::cliff,
            range: None,
        };
    };
}

shared!(GOLDEN, golden);
shared!(CELESTIAL, celestial);
shared!(SUNRISE, sunrise);
shared!(SOUTHERN, southern);
shared!(CAY, cay);
shared!(VINE, vine);
shared!(LONG_CLOUD, long_cloud);
shared!(TWIN_RIVERS, twin_rivers);
shared!(PRAIRIE, prairie);
shared!(CANYON, canyon);
shared!(TUNDRA, tundra);

static HEIGHTS: Look = Look {
    terrain: heights::terrain,
    path: heights::path_pixel,
    plaza: heights::plaza_pixel,
    plaza_front: Some(heights::plaza_front),
    water: heights::water,
    beach: heights::beach,
    deck: heights::deck,
    decorate: heights::decorate,
    skirts: heights::skirts,
    cliff: heights::cliff,
    range: Some(heights::range),
};

static LOTUS: Look = Look {
    terrain: lotus::terrain,
    path: lotus::path_pixel,
    plaza: lotus::plaza_pixel,
    plaza_front: Some(lotus::plaza_front),
    water: lotus::water,
    beach: lotus::beach,
    deck: lotus::deck,
    decorate: lotus::decorate,
    skirts: lotus::skirts,
    cliff: lotus::cliff,
    range: None,
};

/// The painters of a redone cluster; `None` for the Green Hollows, which `hollows.rs` paints.
pub fn of(theme: Theme) -> Option<&'static Look> {
    match theme {
        Theme::Rime => Some(&RIME),
        Theme::Marble => Some(&MARBLE),
        Theme::Olive => Some(&OLIVE),
        Theme::Heights => Some(&HEIGHTS),
        Theme::Lotus => Some(&LOTUS),
        Theme::Golden => Some(&GOLDEN),
        Theme::Celestial => Some(&CELESTIAL),
        Theme::Sunrise => Some(&SUNRISE),
        Theme::Southern => Some(&SOUTHERN),
        Theme::Cay => Some(&CAY),
        Theme::Vine => Some(&VINE),
        Theme::Prairie => Some(&PRAIRIE),
        Theme::Canyon => Some(&CANYON),
        Theme::Arctic => Some(&TUNDRA),
        Theme::TwinRivers => Some(&TWIN_RIVERS),
        Theme::LongCloud | Theme::Lagoon => Some(&LONG_CLOUD),
        _ => None,
    }
}
