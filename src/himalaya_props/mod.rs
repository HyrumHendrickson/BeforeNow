//! The Himalayan half of the Lotus Heights: chortens, monasteries, prayer-wheel houses, prayer flags, mani walls, and the
//! pines, rhododendrons and crag rocks of the high meadows, drawn from scratch.
//!
//! The buildings stand on the same solid-geometry painter as every redone cluster (`marble_props/solid.rs`), with one
//! addition here: `frustum`, a box whose walls lean in as they rise, which is how Tibetan walls are built. Whitewashed
//! walls, a maroon band under the parapet, gilded roofs and banners on the corners. No doors on the sides or the back.

#![allow(clippy::too_many_arguments)]

mod buildings;
pub use buildings::*;
mod nature;
pub use nature::*;
mod shrines;
pub use shrines::*;

use crate::canvas::{Cv, Rgb, mix, rnd, shade, vnoise};
use crate::marble_props::Pal;
use crate::marble_props::solid::{Sc, Skin};
use crate::paint::{facing, lump, ramp6, tone};
use crate::props::{Sprite, finish};
use std::f32::consts::{PI, TAU};

/// Whitewash, warm white with blue-violet shade.
pub(super) fn wash() -> Pal {
    ramp6([238, 232, 220])
}

/// The maroon of the band under a parapet and of the doors.
pub(super) fn maroon() -> Pal {
    ramp6([140, 48, 44])
}

/// Gilded copper.
pub(super) fn gold() -> Pal {
    ramp6([226, 178, 64])
}

/// Dark timber, window frames and beams.
pub(super) fn timber() -> Pal {
    ramp6([104, 64, 48])
}

/// Grey granite.
pub(super) fn granite() -> Pal {
    ramp6([150, 146, 142])
}

#[cfg(test)]
mod tests {
    use crate::props::{Kind, sprite};

    /// `BN_REACH=1 cargo test --release himalaya_reach -- --nocapture` prints how far each kind's picture reaches from its
    /// anchor, the largest over its variants.
    #[test]
    fn himalaya_reach() {
        if std::env::var_os("BN_REACH").is_none() {
            return;
        }
        use Kind::*;
        for k in [Chorten, Gompa, WheelHouse, PrayerFlags, ManiRow, AlpinePine, Rhododendron, CragRock] {
            let (mut l, mut r, mut u, mut d) = (0, 0, 0, 0);
            for v in 0..5 {
                let s = sprite(k, v);
                l = l.max(s.ox);
                r = r.max(s.cv.w - s.ox);
                u = u.max(s.oy);
                d = d.max(s.cv.h - s.oy);
            }
            println!("{k:?}: left {l} right {r} up {u} down {d}");
        }
    }
}
