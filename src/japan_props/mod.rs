//! The Sunrise Isles' shrines, castle, houses, gates, trees, lanterns and boats, drawn from scratch.
//!
//! The buildings stand on the same solid-geometry painter as every redone cluster (`marble_props/solid.rs`), and take their
//! roofs and posts from `china_props` (a hipped roof with upturned corners is the same solid); what is Japanese is the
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
use crate::china_props::{posts, roof};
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

#[cfg(test)]
mod tests {
    use crate::props::{Kind, sprite};

    /// `BN_REACH=1 cargo test --release japan_reach -- --nocapture` prints how far each kind's picture reaches from its
    /// anchor, the largest over its variants.
    #[test]
    fn japan_reach() {
        if std::env::var_os("BN_REACH").is_none() {
            return;
        }
        use Kind::*;
        for k in [
            ShrineHall,
            ToriiGate,
            Tenshu,
            Minka,
            FivePagoda,
            StoneLantern,
            Sakura,
            BlackPine,
            ZenStones,
            CastleWall,
            Fujiyama,
            Raft,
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
