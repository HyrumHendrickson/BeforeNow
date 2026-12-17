//! The Sunrise Isles' shrines, castle, houses, gates, trees, lanterns and boats, drawn from scratch.
//!
//! The buildings stand on the same solid-geometry painter as every redone cluster (`marble_props/solid.rs`), and take their
//! roofs and posts from `celestial_props` (a hipped roof with upturned corners is the same solid); what is Japanese is the
//! proportion and the colour: cypress and plaster, dark grey tile, vermilion shrine lacquer, castle keeps on leaning stone
//! walls, torii you walk through, stone lanterns that glow at night, cloud-pruned pine, cherry and maple, and Fuji.
//! Doors face south and are clear.

#![allow(clippy::too_many_arguments)]

mod buildings;
pub use buildings::*;
mod nature;
pub use nature::*;
mod objects;
pub use objects::*;

use crate::canvas::{Cv, mix, rnd, vnoise};
use crate::celestial_props::{posts, roof};
use crate::marble_props::Pal;
use crate::marble_props::solid::{Sc, Skin};
use crate::paint::{facing, lump, ramp6, tone};
use crate::props::{Sprite, finish};

/// Dark blue-grey kawara tile.
pub(super) fn kawara() -> Pal {
    ramp6([74, 86, 104])
}

/// Cypress bark shingle.
pub(super) fn hinoki() -> Pal {
    ramp6([158, 118, 78])
}

/// White plaster.
pub(super) fn plaster() -> Pal {
    ramp6([244, 240, 228])
}

/// Shrine lacquer.
pub(super) fn lacquer() -> Pal {
    ramp6([204, 62, 42])
}

/// Dark wood.
pub(super) fn wood() -> Pal {
    ramp6([104, 72, 52])
}

/// Pale unpainted cypress.
pub(super) fn cypress() -> Pal {
    ramp6([208, 170, 122])
}

/// Granite.
pub(super) fn granite() -> Pal {
    ramp6([146, 148, 150])
}

/// Thatch.
pub(super) fn thatch() -> Pal {
    ramp6([186, 158, 92])
}
