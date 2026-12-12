//! The Golden River's monuments, temples, tombs, houses, trees and boats, drawn from scratch.
//!
//! The buildings stand on the same solid-geometry painter as every redone cluster (`marble_props/solid.rs`): boxes and
//! leaning-walled frusta, projected with the game's oblique rule, so every building has a lit south face, a shaded east
//! face, a cavetto cornice and a footing. The subjects are real Egyptian architecture (see `AGENTS.md`): pyramids, a
//! sphinx, pylon gates, a hypostyle hall, terraced and rock-cut temples, obelisks, papyrus and lotus columns, colossi,
//! mud-brick houses, shadufs, date palms and the Nile's boats. Doors face south and are clear.

#![allow(clippy::too_many_arguments)]

mod boats;
pub use boats::*;
mod monuments;
pub use monuments::*;
mod nature;
pub use nature::*;
mod temples;
pub use temples::*;
mod village;
pub use village::*;

use crate::canvas::{Cv, mix, rnd, shade, vnoise};
use crate::marble_props::Pal;
use crate::marble_props::solid::{Sc, Skin};
use crate::paint::{facing, lump, ramp6, tone};
use crate::props::{Sprite, finish};
use std::f32::consts::{PI, TAU};

/// Pale limestone.
pub(super) fn limestone() -> Pal {
    ramp6([232, 214, 170])
}

/// Golden sandstone.
pub(super) fn sandstone() -> Pal {
    ramp6([214, 178, 116])
}

/// Rose granite.
pub(super) fn granite() -> Pal {
    ramp6([196, 122, 104])
}

/// Sun-dried mud brick.
pub(super) fn mud() -> Pal {
    ramp6([188, 140, 98])
}

/// Whitewash over mud.
pub(super) fn plaster() -> Pal {
    ramp6([240, 230, 206])
}

pub(super) fn lapis() -> Pal {
    ramp6([52, 98, 176])
}

pub(super) fn vermilion() -> Pal {
    ramp6([196, 72, 52])
}

pub(super) fn turquoise() -> Pal {
    ramp6([62, 168, 158])
}

pub(super) fn gold() -> Pal {
    ramp6([232, 184, 70])
}

pub(super) fn cedar() -> Pal {
    ramp6([120, 76, 48])
}

/// A cavetto cornice: the Egyptian flaring crown of a wall, a roll below it, and a lit lip. `x0..x1` is the wall's front.
pub(super) fn cornice(s: &mut Sc, (x0, x1): (f32, f32), (d0, d1): (f32, f32), z: f32, pal: &Pal, seed: u32) {
    s.block((x0 - 1.0, x1 + 1.0), (d0 - 1.0, d1 + 1.0), (z, z + 2.0), pal, Skin::Polished, seed);
    s.block((x0 - 3.0, x1 + 3.0), (d0 - 3.0, d1 + 2.0), (z + 2.0, z + 5.0), pal, Skin::Polished, seed + 1);
}

/// A column: a bundled papyrus shaft (`kind` 0, with a closed bud capital), a lotus column (1, an open fan of petals) or
/// a palm column (2, a ring of fronds), painted at the neck in bands of blue, red and gold. Its foot is at the screen
/// point (`cx`, `foot`), `h` tall and `w` wide. Lit on the left, shaded on the right.
pub(super) fn column(cv: &mut Cv, cx: f32, foot: f32, h: f32, w: f32, kind: u32, pal: &Pal, seed: u32) {
    let top = foot - h;
    let cap = h * 0.26;
    for y in (top + cap) as i32..foot as i32 {
        let t = (foot - y as f32) / (h - cap).max(1.0);
        // bundled shaft: swells to the foot, narrows to the neck
        let hw = w * 0.5 * (0.78 + 0.22 * (1.0 - t));
        for px in (cx - hw).floor() as i32..=(cx + hw).ceil() as i32 {
            let u = ((px as f32 + 0.5 - cx) / hw).clamp(-1.0, 1.0);
            let nz = (1.0 - u * u).max(0.0).sqrt();
            let stalk = ((u * 3.2 + 0.5).fract() - 0.5).abs() < 0.08;
            let l = 0.44 + facing(u * 0.95, 0.0, nz) * 0.44 - if stalk { 0.1 } else { 0.0 };
            cv.set(px, y, pal[tone(l, px, y, 0.35)]);
        }
    }
    // the painted neck: three bands
    let neck = top + cap;
    for (i, c) in [[52, 98, 176], [196, 72, 52], [232, 184, 70]].into_iter().enumerate() {
        let y = neck as i32 + i as i32;
        let hw = w * 0.5 * 0.78;
        for px in (cx - hw).floor() as i32..=(cx + hw).ceil() as i32 {
            let u = ((px as f32 + 0.5 - cx) / hw).clamp(-1.0, 1.0);
            cv.set(px, y, shade(c, 0.78 + (1.0 - u) * 0.18));
        }
    }
    let cw = w * 0.5;
    match kind % 3 {
        0 => {
            // a closed bud: an oval lit as a ball, with ribs
            lump(cv, cx, top + cap * 0.5, cw * 1.1, cap * 0.55, pal, seed, 0.04, 0.04, 0.0);
            for k in [-0.5f32, 0.0, 0.5] {
                cv.line(
                    (cx + k * cw) as i32,
                    (top + cap * 0.2) as i32,
                    (cx + k * cw * 0.7) as i32,
                    (neck - 1.0) as i32,
                    pal[1],
                );
            }
        }
        1 => {
            // an open lotus fan: petals spreading from the neck
            for k in -3..=3 {
                let a = k as f32 * 0.3;
                let (tx, ty) = (cx + a.sin() * cw * 1.9, top + cap * 0.1 + (1.0 - a.cos()) * cap * 0.4);
                cv.thick(
                    cx,
                    neck - 1.0,
                    tx,
                    ty,
                    2.4,
                    1.2,
                    pal[if k < 0 {
                        5
                    } else if k == 0 {
                        4
                    } else {
                        3
                    }],
                );
            }
        }
        _ => {
            for k in -3..=3 {
                let a = k as f32 * 0.42;
                let (tx, ty) = (cx + a.sin() * cw * 2.1, top + cap * 0.3 + (a.abs()) * cap * 0.5);
                cv.thick(cx, neck - 1.0, tx, ty, 1.8, 1.0, [92, 140, 70]);
            }
            lump(cv, cx, top + cap * 0.55, cw * 0.7, cap * 0.35, pal, seed, 0.04, 0.0, 0.0);
        }
    }
    // the base: a flat disc of stone
    cv.rect(cx as i32 - (cw * 1.2) as i32, foot as i32 - 1, (cw * 2.4) as i32, 2, pal[2]);
}

#[cfg(test)]
mod tests {
    use crate::props::{Kind, sprite};

    /// `BN_REACH=1 cargo test --release nile_reach -- --nocapture` prints how far each kind's picture reaches from its
    /// anchor, the largest over its variants.
    #[test]
    fn nile_reach() {
        if std::env::var_os("BN_REACH").is_none() {
            return;
        }
        use Kind::*;
        for k in [
            GreatPyramid,
            Androsphinx,
            PylonGate,
            Hypostyle,
            Needle,
            LotusColumn,
            RockTomb,
            NileHouse,
            WaterLift,
            DatePalm,
            PapyrusStand,
            Barque,
            Colossus,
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
