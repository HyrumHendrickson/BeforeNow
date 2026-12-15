//! The Broad Lands' tipis and wigwams, bark longhouses, pueblos and cliff dwellings, igloos, totem poles, buttes and
//! hoodoos, cactus, inukshuk, birchbark canoes and kayaks, drawn from scratch.
//!
//! Buildings and rocks stand on the same solid-geometry painter as every redone cluster (`marble_props/solid.rs`): a lit
//! south face, a shaded east face and a footing. The subjects are real ones from the three regions: the woodland and
//! the prairie, the red desert country of the south-west, and the snow of the far north. Doors face south and are clear.

#![allow(clippy::too_many_arguments)]

mod boats;
pub use boats::*;
mod homes;
pub use homes::*;
mod land;
pub use land::*;
pub mod mvp;

use crate::canvas::{Cv, rnd};
use crate::marble_props::Pal;
use crate::marble_props::solid::{Sc, Skin};
use crate::paint::{facing, lump, ramp6, tone};
use crate::props::{Sprite, finish};

pub(super) fn gloom() -> Pal {
    ramp6([40, 34, 32])
}

pub(super) fn timber() -> Pal {
    ramp6([112, 84, 58])
}

pub(super) fn adobe() -> Pal {
    ramp6([208, 164, 118])
}

pub(super) fn snow() -> Pal {
    ramp6([232, 240, 250])
}

#[cfg(test)]
mod tests {
    use crate::props::{Kind, sprite};

    /// `BN_REACH=1 cargo test --release broad_reach -- --nocapture` prints how far each kind's picture reaches from its
    /// anchor, the largest over its variants.
    #[test]
    fn broad_reach() {
        if std::env::var_os("BN_REACH").is_none() {
            return;
        }
        use Kind::*;
        for k in [
            Tipi,
            Wigwam,
            BarkLonghouse,
            Pueblo,
            CliffDwelling,
            Igloo,
            Totem,
            Mesa,
            Hoodoo,
            Saguaro,
            Inukshuk,
            Sage,
            Canoe,
            Kayak,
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
