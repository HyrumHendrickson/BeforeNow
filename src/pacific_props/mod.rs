//! The Long Cloud Isles' meeting houses, storehouses, carved posts, stone heads, canoes and island trees, drawn from
//! scratch.
//!
//! Buildings and stones stand on the same solid-geometry painter as every redone cluster (`marble_props/solid.rs`):
//! a lit south face, a shaded east face and a footing. The subjects are real Polynesian ones: the carved meeting house
//! of Aotearoa with its red-ochre bargeboards, the raised storehouse, the open round house of Samoa, the moai of Rapa
//! Nui on their platform, the trilithon of Tonga, war canoes and outriggers, tree ferns, kauri and coconut palms.
//! Doors face south and are clear.

#![allow(clippy::too_many_arguments)]

mod boats;
pub use boats::*;
mod houses;
pub use houses::*;
mod nature;
pub use nature::*;
mod stones;
pub use stones::*;

use crate::canvas::{Cv, rnd};
use crate::marble_props::Pal;
use crate::marble_props::solid::{Sc, Skin};
use crate::paint::{facing, lump, ramp6, tone};
use crate::props::{Sprite, finish};
use std::f32::consts::PI;

/// Red ochre, the colour of carved wood.
pub(super) fn ochre() -> Pal {
    ramp6([158, 54, 42])
}

/// Dark carved timber.
pub(super) fn timber() -> Pal {
    ramp6([104, 72, 48])
}

/// Pale timber.
pub(super) fn pale() -> Pal {
    ramp6([186, 150, 106])
}

/// Raupo and palm thatch.
pub(super) fn thatch() -> Pal {
    ramp6([188, 162, 92])
}

/// Weathered grey basalt.
pub(super) fn basalt() -> Pal {
    ramp6([112, 112, 116])
}

/// Dark doorway.
pub(super) fn gloom() -> Pal {
    ramp6([38, 34, 34])
}

/// Black.
pub(super) fn black() -> Pal {
    ramp6([52, 46, 46])
}

/// A koru, the unfurling fern frond: a spiral of `r` radius painted at (`x`, `y`) in colour `c`.
pub(super) fn koru(cv: &mut Cv, x: f32, y: f32, r: f32, c: [u8; 3]) {
    let mut a = 0.0f32;
    let mut rr = r;
    while rr > 0.6 {
        cv.set((x + a.cos() * rr) as i32, (y + a.sin() * rr) as i32, c);
        a += 0.5;
        rr -= r * 0.04;
    }
}

#[cfg(test)]
mod tests {
    use crate::props::{Kind, sprite};

    /// `BN_REACH=1 cargo test --release pacific_reach -- --nocapture` prints how far each kind's picture reaches from
    /// its anchor, the largest over its variants.
    #[test]
    fn pacific_reach() {
        if std::env::var_os("BN_REACH").is_none() {
            return;
        }
        use Kind::*;
        for k in [
            Wharenui, Pataka, Fale, CarvedPole, Moai, MoaiRow, StoneGate, Palisade, TreeFern, Kauri, Pohutukawa,
            Coconut, Waka, Outrigger,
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
