//! The Indian half of the Lotus Heights: Mughal tombs, gates and pavilions, southern temple gateways, northern spires,
//! river steps, lamp pillars, and the banyans and mangoes of the gardens, drawn from scratch.
//!
//! The buildings stand on the same solid-geometry painter as every redone cluster (`marble_props/solid.rs`). White
//! marble and red sandstone, onion domes on drums, pointed arches, and the polychrome stucco of the south. Doors face
//! south and are clear. A gate you walk through is truly see-through (`passage`); a building you enter has a door.

#![allow(clippy::too_many_arguments)]

mod nature;
pub use nature::*;
mod temple;
pub use temple::*;
mod tomb;
pub use tomb::*;

use crate::canvas::{Cv, Rgb, mix, rnd, shade, vnoise};
use crate::marble_props::Pal;
use crate::marble_props::solid::{Sc, Skin};
use crate::paint::{facing, lump, ramp6, tone};
use crate::props::{Sprite, finish};
use std::f32::consts::PI;

/// White marble: warm white with violet shade.
pub(super) fn marble() -> Pal {
    ramp6([240, 236, 226])
}

/// Red sandstone.
pub(super) fn red() -> Pal {
    ramp6([186, 92, 64])
}

/// Pale pink-buff sandstone.
pub(super) fn buff() -> Pal {
    ramp6([224, 182, 140])
}

/// Dark granite.
pub(super) fn granite() -> Pal {
    ramp6([150, 140, 130])
}

/// Gilded copper.
pub(super) fn gold() -> Pal {
    ramp6([228, 180, 66])
}

/// Dark carved timber for doors.
pub(super) fn teak() -> Pal {
    ramp6([112, 68, 44])
}

/// A pointed arch of half width `hw` springing at `z0` and rising to `h`: is (`x`, `z`) inside it?
fn in_arch(x: f32, z: f32, hw: f32, spring: f32, h: f32) -> bool {
    if x.abs() > hw || z < 0.0 || z > h {
        return false;
    }
    if z <= spring {
        return true;
    }
    // two arcs of radius `2 hw` meeting at the apex: a four-centred pointed arch
    let t = (z - spring) / (h - spring).max(1.0);
    x.abs() <= hw * (1.0 - t * t).max(0.0).sqrt().max(0.0) + 0.5 * (1.0 - t)
}

/// A passage through a solid: an opening of half width `hw` and height `h` in the front face (at depth 0) of a block `depth`
/// deep, centred at `x`. Where the near and far openings overlap the ground shows through; to the left of that the
/// passage's west wall is seen in shade. Call it after the block is painted.
pub(super) fn passage(s: &mut Sc, x: f32, hw: f32, h: f32, depth: f32, wall: &Pal) {
    let spring = h - hw * 1.1;
    let (ox, oy) = (s.ox + x, s.oy);
    let (sx, sy) = (depth, depth * 0.5);
    for py in (oy - h - 2.0) as i32..=oy as i32 {
        for px in (ox - hw - 2.0) as i32..=(ox + hw + 2.0) as i32 {
            let (fx, fz) = (px as f32 + 0.5 - ox, oy - (py as f32 + 0.5));
            if !in_arch(fx, fz, hw, spring, h) {
                continue;
            }
            let back = in_arch(fx - sx, fz + sy, hw, spring, h);
            if back || fx - sx + hw > 0.0 {
                // through the far opening, or the floor and the arch seen below it: open to the ground
                if back || fz < sy {
                    s.cv.clear(px, py);
                    continue;
                }
            }
            let t = ((fx + hw) / (2.0 * hw)).clamp(0.0, 1.0);
            s.cv.set(px, py, wall[tone(0.20 + t * 0.12 - (fz / h) * 0.04, px, py, 0.3)]);
        }
    }
}

/// An onion dome: a bulbous profile, widest above the springing, narrowing to a neck and a finial. Lit as a ball with a
/// ring of lotus petals at its foot.
pub(super) fn onion(cv: &mut Cv, cx: f32, base_y: f32, r: f32, h: f32, pal: &Pal, seed: u32) {
    for i in 0..(h * 1.4) as i32 {
        let t = i as f32 / (h * 1.4);
        // 0 at the base, 1 at the tip: swells from 0.8 r to 1.08 r a third of the way up, then rounds over and draws in
        let w = if t < 0.3 {
            r * (0.8 + 0.28 * (t / 0.3).sqrt())
        } else {
            r * 1.08 * (1.0 - ((t - 0.3) / 0.7).powf(1.9)).max(0.0).powf(0.62)
        };
        let y = base_y - t * h;
        for px in (cx - w).floor() as i32..=(cx + w).ceil() as i32 {
            let u = ((px as f32 + 0.5 - cx) / w.max(0.5)).clamp(-1.0, 1.0);
            let nz = (1.0 - u * u).max(0.0).sqrt();
            let l = 0.42 + facing(u * 0.95, -0.25, nz) * 0.46 + (vnoise(px as f32 * 0.4, y * 0.4, seed) - 0.5) * 0.04;
            cv.set(px, y as i32, pal[tone(l, px, y as i32, 0.35)]);
        }
    }
}

/// A small gilded finial: a ball, a crescent bar and a spike.
pub(super) fn finial(cv: &mut Cv, x: i32, y: i32) {
    let g = gold();
    lump(cv, x as f32, y as f32 - 2.0, 2.4, 2.4, &g, 1, 0.04, 0.12, 0.0);
    cv.rect(x - 2, y - 6, 5, 1, g[4]);
    cv.rect(x, y - 10, 1, 4, g[5]);
}

/// A chhatri: a domed pavilion on four slim pillars (it can crown a corner or stand in a garden). The pillars show the
/// sky between them.
pub(super) fn kiosk(s: &mut Sc, x: f32, d: f32, z: f32, hw: f32, h: f32, dome: &Pal, post: &Pal, seed: u32) {
    for (px, pd) in [(x - hw, d - hw * 0.5), (x + hw, d - hw * 0.5), (x - hw, d + hw * 0.5), (x + hw, d + hw * 0.5)] {
        s.column(px, pd, z, z + h, 3, post, 0, seed);
    }
    s.block(
        (x - hw - 1.5, x + hw + 1.5),
        (d - hw * 0.5 - 1.5, d + hw * 0.5 + 1.5),
        (z + h, z + h + 2.5),
        post,
        Skin::Polished,
        seed + 1,
    );
    let (cx, cy) = s.p(x, d, z + h + 2.0);
    onion(&mut s.cv, cx, cy, hw * 1.2, hw * 1.6, dome, seed + 2);
    finial(&mut s.cv, cx as i32, (cy - hw * 1.6) as i32);
}

#[cfg(test)]
mod tests {
    use crate::props::{Kind, sprite};

    /// `BN_REACH=1 cargo test --release lotus_reach -- --nocapture` prints how far each kind's picture reaches from its
    /// anchor, the largest over its variants.
    #[test]
    fn lotus_reach() {
        if std::env::var_os("BN_REACH").is_none() {
            return;
        }
        use Kind::*;
        for k in [Mausoleum, Darwaza, Chhatri, Gopura, Vimana, Ghat, LampPillar, Banyan, MangoTree] {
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
