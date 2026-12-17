//! The Olive Coast's trees, temples, civic buildings, island houses, statues and ships, drawn from scratch.
//!
//! The buildings stand on the same solid-geometry painter as the Marble Dominion's (`marble_props/solid.rs`): boxes,
//! roofs, drums and columns projected with the game's oblique rule, so every building has a lit south face, a shaded
//! east face, a roof of real thickness and a footing. The subjects are real Greek architecture (see `AGENTS.md`):
//! Doric and Ionic temples, tholoi, treasuries, stoas, gateways, theatre stage buildings, fountain houses and the
//! whitewashed cubes of the islands. Colours follow `STYLE.md`: warm marble, blue tympana, terracotta roofs.

#![allow(clippy::too_many_arguments)]

mod boats;
pub use boats::*;
mod civic;
pub use civic::*;
mod stone;
use stone::*;
mod temples;
pub use temples::*;
mod town;
pub use town::*;
mod trees;
pub use trees::*;

use crate::canvas::{Cv, Rgb, rnd, vnoise};
use crate::marble_props::Pal;
use crate::marble_props::helpers::{CLOTH, wood};
use crate::marble_props::solid::{Sc, Skin};
use crate::paint::{facing, lump, put, ramp6, tone};
use crate::props::{Sprite, finish};
use std::f32::consts::{PI, TAU};
