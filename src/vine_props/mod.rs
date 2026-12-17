//! The Vine Kingdoms' pyramids, palaces, observatory, ball courts, houses, stelae, trees and canoes, drawn from scratch.
//!
//! The buildings stand on the same solid-geometry painter as every redone cluster (`marble_props/solid.rs`), so each has a
//! lit south face, a shaded east face and a footing. The subjects are real Maya architecture: stepped pyramids with a
//! temple and a roof comb on top, long palaces with a mosaic frieze, a round observatory tower, a ball court between
//! sloping walls, thatched houses, carved stelae, and the jungle that has crept over it all: ceiba, cohune palm and
//! vines. Doors face south and are clear.

#![allow(clippy::too_many_arguments)]

mod jungle;
pub use jungle::*;
mod temples;
pub use temples::*;

use crate::canvas::{Cv, rnd};
use crate::marble_props::Pal;
use crate::marble_props::solid::{Sc, Skin};
use crate::paint::{facing, lump, ramp6, tone};
use crate::props::{Sprite, finish};
use std::f32::consts::{PI, TAU};

/// Cream limestone.
pub(super) fn limestone() -> Pal {
    ramp6([216, 208, 178])
}

/// Weathered grey limestone, green with moss.
pub(super) fn mossy() -> Pal {
    ramp6([150, 156, 124])
}

/// Red-painted stucco.
pub(super) fn stucco_red() -> Pal {
    ramp6([176, 76, 60])
}

/// Dark doorway.
pub(super) fn gloom() -> Pal {
    ramp6([40, 36, 36])
}

/// Palm thatch.
pub(super) fn thatch() -> Pal {
    ramp6([170, 146, 84])
}

/// Wattle and daub.
pub(super) fn wattle() -> Pal {
    ramp6([220, 204, 168])
}

/// Dark timber.
pub(super) fn timber() -> Pal {
    ramp6([110, 78, 52])
}
