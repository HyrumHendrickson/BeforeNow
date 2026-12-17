//! Twin Rivers' ziggurats, glazed gates, palaces, brick houses, wind towers, winged bulls, shadufs and reed boats, drawn
//! from scratch.
//!
//! Everything stands on the same solid-geometry painter as every redone cluster (`marble_props/solid.rs`): a lit south
//! face, a shaded east face and a footing. The subjects are real ones: the stepped temple tower of Ur and Babylon, the
//! glazed blue gate of Ishtar with its bulls and dragons, the columned audience hall of Persepolis, the flat-roofed
//! brick house, the Persian wind catcher, the human-headed winged bull that guards a gate, the well sweep and the reed
//! boat. Doors face south and are clear.

#![allow(clippy::too_many_arguments)]

mod city;
pub use city::*;
mod palace;
pub use palace::*;
mod river;
pub use river::*;

use crate::canvas::{Cv, rnd};
use crate::marble_props::Pal;
use crate::marble_props::solid::{Sc, Skin};
use crate::paint::{facing, lump, ramp6, tone};
use crate::props::{Sprite, finish};

/// Fired brick.
pub(super) fn brick() -> Pal {
    ramp6([196, 146, 96])
}

/// Pale mud brick.
pub(super) fn mud() -> Pal {
    ramp6([196, 164, 118])
}

/// Glazed blue brick.
pub(super) fn glaze() -> Pal {
    ramp6([40, 96, 168])
}

/// Yellow glazed relief.
pub(super) fn relief() -> Pal {
    ramp6([226, 188, 76])
}

/// Pale stone of the palace.
pub(super) fn stone() -> Pal {
    ramp6([204, 194, 170])
}

/// Dark doorway.
pub(super) fn gloom() -> Pal {
    ramp6([42, 34, 32])
}

/// Palm timber.
pub(super) fn timber() -> Pal {
    ramp6([128, 96, 64])
}
