//! The Celestial Court's halls, pagodas, gates, walls, trees and boats, drawn from scratch.
//!
//! The buildings stand on the same solid-geometry painter as every redone cluster (`marble_props/solid.rs`), so each has a
//! lit south face, a shaded east face, a thick tiled roof and a footing. The subjects are Chinese architecture: timber
//! halls on white marble terraces under double eaves of glazed tile that curl up at the corners, many-tiered pagodas,
//! memorial arches, a crenellated wall with beacon towers, kiosks and tea houses, stone lions, terracotta soldiers, karst
//! towers wrapped in mist, bamboo, plum and pine, junks and sampans. Doors face south and are clear.

#![allow(clippy::too_many_arguments)]

mod buildings;
pub use buildings::*;
mod gates;
pub use gates::*;
mod nature;
pub use nature::*;
mod statues;
pub use statues::*;

use crate::canvas::{Cv, mix, rnd, vnoise};
use crate::marble_props::Pal;
use crate::marble_props::solid::{Sc, Skin};
use crate::paint::{facing, lump, ramp6, tone};
use crate::props::{Sprite, finish};
use std::f32::consts::TAU;

/// Vermilion lacquer.
pub(super) fn vermilion() -> Pal {
    ramp6([188, 54, 44])
}

/// Imperial yellow glaze.
pub(super) fn glaze() -> Pal {
    ramp6([228, 180, 52])
}

/// Grey fired tile.
pub(super) fn tile() -> Pal {
    ramp6([104, 112, 116])
}

/// Jade green glaze.
pub(super) fn jade() -> Pal {
    ramp6([66, 154, 122])
}

/// Blue glaze.
pub(super) fn azure() -> Pal {
    ramp6([52, 108, 172])
}

/// White marble.
pub(super) fn marble() -> Pal {
    ramp6([238, 236, 228])
}

/// Dark timber.
pub(super) fn timber() -> Pal {
    ramp6([96, 62, 46])
}

/// Grey brick.
pub(super) fn brick() -> Pal {
    ramp6([138, 140, 136])
}

/// Terracotta clay.
pub(super) fn clay() -> Pal {
    ramp6([176, 118, 88])
}

/// Gilt.
pub(super) fn gilt() -> Pal {
    ramp6([236, 190, 70])
}

/// A tiled roof over `x0..x1`, `d0..d1` at height `z`: a hip roof, thick eaves, and the corners drawn curling up into
/// little points, with a ridge ornament at each end. `rise` is the height of the ridge above the eaves.
pub(crate) fn roof(
    s: &mut Sc,
    (x0, x1): (f32, f32),
    (d0, d1): (f32, f32),
    z: f32,
    rise: f32,
    ov: f32,
    pal: &Pal,
    seed: u32,
) {
    s.hip((x0, x1), (d0, d1), z, rise, ov, pal, seed);
    // the upturned eave corners on the front, and the tips at the east
    let m = rise / ((d0 + d1) * 0.5 - d0).max(1.0);
    let ze = z - ov * m;
    for (x, d) in [(x0 - ov, d0 - ov), (x1 + ov, d0 - ov)] {
        let (px, py) = s.p(x, d, ze);
        let dir = if x < (x0 + x1) * 0.5 { -1 } else { 1 };
        for k in 1..4 {
            s.cv.set(px as i32 + dir * k, py as i32 - k / 2 - 1, pal[if dir < 0 { 4 } else { 2 }]);
            s.cv.set(px as i32 + dir * k, py as i32 - k / 2, pal[3]);
        }
        s.cv.set(px as i32 + dir * 4, py as i32 - 3, pal[5]);
    }
    // the ridge ornaments
    let (a, b) =
        (s.p(x0 + (d1 - d0) * 0.5, (d0 + d1) * 0.5, z + rise), s.p(x1 - (d1 - d0) * 0.5, (d0 + d1) * 0.5, z + rise));
    s.cv.rect(a.0 as i32 - 1, a.1 as i32 - 3, 3, 3, pal[5]);
    s.cv.rect(b.0 as i32 - 1, b.1 as i32 - 3, 3, 3, pal[3]);
}

/// A row of timber columns across a front, each one a red lacquered post, lit on the left, with a gilt capital
/// bracket, from `z0` to `z1` at depth `d`. The columns are placed at `xs`.
pub(crate) fn posts(s: &mut Sc, xs: &[f32], d: f32, z0: f32, z1: f32, pal: &Pal, seed: u32) {
    for (i, &x) in xs.iter().enumerate() {
        s.block((x - 2.0, x + 2.0), (d - 2.0, d + 2.0), (z0, z1), pal, Skin::Polished, seed + i as u32);
        s.block((x - 3.0, x + 3.0), (d - 3.0, d + 3.0), (z1 - 3.0, z1), &gilt(), Skin::Polished, seed + 9);
    }
}

/// A marble terrace with `n` tiers, `hw` half wide, with a carved balustrade of short posts along the front of the top.
pub(crate) fn terrace(s: &mut Sc, hw: f32, d0: f32, d1: f32, n: u32, seed: u32) -> f32 {
    let m = marble();
    let mut z = 0.0;
    for k in 0..n {
        let inset = k as f32 * 6.0;
        s.block(
            (-hw + inset, hw - inset),
            (d0 + inset * 0.5, d1 - inset * 0.5),
            (z, z + 5.0),
            &m,
            Skin::Slabs(14.0, 6.0),
            seed + k,
        );
        z += 5.0;
    }
    let inset = n as f32 * 6.0 - 6.0;
    let mut x = -hw + inset + 4.0;
    while x < hw - inset {
        s.block(
            (x - 1.0, x + 1.0),
            (d0 + inset * 0.5 + 1.0, d0 + inset * 0.5 + 3.0),
            (z, z + 5.0),
            &m,
            Skin::Polished,
            seed + 20,
        );
        x += 9.0;
    }
    z
}

#[cfg(test)]
mod tests {
    use crate::props::{Kind, sprite};

    /// `BN_REACH=1 cargo test --release china_reach -- --nocapture` prints how far each kind's picture reaches from its
    /// anchor, the largest over its variants.
    #[test]
    fn china_reach() {
        if std::env::var_os("BN_REACH").is_none() {
            return;
        }
        use Kind::*;
        for k in [
            ImperialHall,
            TierPagoda,
            TeaPavilion,
            Gazebo,
            Paifang,
            Rampart,
            StoneLion,
            ClayWarrior,
            KarstPeak,
            BambooStand,
            PlumTree,
            PalaceLantern,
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
