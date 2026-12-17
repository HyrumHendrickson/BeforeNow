//! The Southern Reach's rock, shelters, trees, mounds and boats, drawn from scratch.
//!
//! The subjects are the real country: great red monoliths and domes streaked by the rain, painted rock shelters, bark
//! huts, boab and ghost gum, spinifex hummocks, cathedral termite mounds, pandanus on the coast, shell middens, and bark
//! canoes. There are no people; rock art is drawn as animals, hands and signs in ochre and white. Doors face south.

#![allow(clippy::too_many_arguments)]

mod boats;
pub use boats::*;
mod rock;
pub use rock::*;
mod shelters;
pub use shelters::*;
mod trees;
pub use trees::*;

use crate::canvas::{Cv, mix, rnd, vnoise};
use crate::marble_props::Pal;
use crate::marble_props::solid::{Sc, Skin};
use crate::paint::{facing, lump, ramp6, tone};
use crate::props::{Sprite, finish};
use std::f32::consts::{PI, TAU};

/// Red sandstone.
pub(super) fn red_rock() -> Pal {
    ramp6([184, 92, 56])
}

/// Yellow ochre.
pub(super) fn ochre() -> Pal {
    ramp6([214, 160, 70])
}

/// Stringybark.
pub(super) fn bark() -> Pal {
    ramp6([132, 92, 62])
}

/// Pale gum trunk.
pub(super) fn ghost() -> Pal {
    ramp6([226, 220, 206])
}

/// Dry green-gold grass.
pub(super) fn straw() -> Pal {
    ramp6([176, 170, 92])
}

/// Grey-green leaf.
pub(super) fn gumleaf() -> Pal {
    ramp6([104, 138, 104])
}
