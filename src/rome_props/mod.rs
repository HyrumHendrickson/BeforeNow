//! The Marble Dominion's trees, houses, temples, monuments and ships, drawn from scratch for the third pass.
//!
//! Every sprite is based on something that stood in Imperial Rome: the stone pine of the Appian Way, the atrium house
//! with its terracotta roof, the podium temple with its Corinthian porch, the basilica, the triumphal arch, the column
//! of Trajan, the round tomb of Caecilia Metella, the Colosseum, the thermae with their great
//! windows and the lighthouse of Ostia. See `paint.rs` for the lighting model: light from the upper left, six tones,
//! cool shadows and warm lights. Buildings show a second face (an end wall receding up and to the right, in shade),
//! the thickness of the roof and a footing, so they read as solid objects and not as front elevations.

#![allow(clippy::too_many_arguments)]

mod helpers;
use helpers::*;
mod figures;
pub use figures::*;
mod buildings;
pub use buildings::*;
mod monuments;
pub use monuments::*;
mod statuary;

use crate::canvas::{Cv, Rgb, mix, rnd, shade, vnoise};
use crate::paint::{facing, lump, put, ramp6, specks, tone};
use crate::props::{Sprite, finish};
use std::f32::consts::{PI, TAU};

type Pal = [Rgb; 6];

// ---------------------------------------------------------------------------------------------------------------
// palettes and light
// ---------------------------------------------------------------------------------------------------------------
