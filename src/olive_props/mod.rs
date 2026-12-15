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

#[cfg(test)]
mod tests {
    use crate::props::{Kind, sprite};

    /// `BN_REACH=1 cargo test --release olive_reach -- --nocapture` prints how far each kind's picture reaches from its
    /// anchor (half width, height above, depth below), the largest over its variants.
    #[test]
    fn olive_reach() {
        if std::env::var_os("BN_REACH").is_none() {
            return;
        }
        use Kind::*;
        for k in [
            OliveTree,
            GreekTemple,
            RoundTemple,
            Stoa,
            Propylon,
            Treasury,
            Skene,
            Krene,
            Altar,
            CubeHouse,
            Windmill,
            GreekStatue,
            Ruin,
            Penteconter,
            Caique,
        ] {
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
