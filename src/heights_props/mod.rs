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
