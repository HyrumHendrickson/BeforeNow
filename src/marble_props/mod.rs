//! The Marble Dominion's trees, houses, temples, monuments and ships, drawn from scratch for the fourth pass.
//!
//! Everything stands on the same solid-geometry painter (`solid.rs`): boxes, roofs, drums and columns projected with
//! the game's oblique rule, so each building has a lit south face, a shaded east face, a top or roof of real
//! thickness and a footing, and every edge meets its neighbour. The subjects are real Mediterranean architecture
//! (see `AGENTS.md` for the world guide); the lighting model (light from the upper left, six tones, cool shadows and
//! warm lights) is the one in `paint.rs`.

#![allow(clippy::too_many_arguments)]

pub(crate) mod helpers;
use helpers::*;
pub(crate) mod solid;
use solid::*;
mod small;
pub use small::*;
mod houses;
pub use houses::*;
mod civic;
pub use civic::*;
mod grand;
pub use grand::*;
pub(crate) mod statuary;

use crate::canvas::{Cv, Rgb, mix, rnd, shade, vnoise};
use crate::paint::{facing, lump, put, ramp6, tone};
use crate::props::{Sprite, finish};
use std::f32::consts::{PI, TAU};

pub(crate) type Pal = [Rgb; 6];
