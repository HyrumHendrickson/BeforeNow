//! Cast shadows: one system for every redone cluster (see `STYLE.md`, section 1).
//!
//! The light comes from the upper left, so a thing throws its own silhouette onto the ground to the right and a little
//! towards the viewer. Every opaque sprite pixel at height `h` above the foot lands `RIGHT * h` to the right and
//! `DOWN * h` below it, which gives a trunk, a crown, a column or a figure a shadow of its own shape. The pass runs
//! after the ground, the roads and the paving are painted, so a shadow falls across all of them.

use crate::canvas::{Cv, mix, rnd, shade};
use crate::props::{self, Kind};
use crate::world::Prop;
use std::collections::{HashMap, HashSet};

/// How far right a shadow reaches for each pixel of height.
const RIGHT: f32 = 0.46;
/// How far towards the viewer (down the screen) it reaches for each pixel of height.
const DOWN: f32 = 0.20;
/// Tallest height that still throws a shadow; towers and the like stop here so a shadow never crosses the room.
const MAX_H: i32 = 110;
/// The tint a shadow leans towards: cool blue-violet.
const COOL: [u8; 3] = [40, 48, 96];

/// Whether a prop throws a shadow onto the ground. Flat things, things on water, and things that move on their own
/// (animals, boats) do not.
pub fn casts(kind: Kind) -> bool {
    use Kind::*;
    !matches!(
        kind,
        PrayerFlags
            | Barque
            | PapyrusStand
            | Reed
            | Raft
            | Fern
            | Bonfire
            | MaraeGround
            | Longboat
            | Galley
            | Waka
            | Canoe
            | Currach
            | Outrigger
            | Felucca
            | Penteconter
            | ReedBoat
            | Junk
            | Amphora
    )
}

/// Throw the shadows of `props` onto the painted ground `cv`.
pub fn cast(cv: &mut Cv, props: &[Prop], seed: u32) {
    type Pts = Vec<(i32, i32)>;
    let mut cache: HashMap<(Kind, u32), Pts> = HashMap::new();
    for p in props.iter().filter(|p| casts(p.kind)) {
        let v = if props::has_canopy(p.kind) { p.v % 4 } else { p.v };
        let pts = cache.entry((p.kind, v)).or_insert_with(|| {
            let sp = props::sprite(p.kind, v);
            let mut pts = Vec::new();
            for y in 0..sp.cv.h {
                for x in 0..sp.cv.w {
                    let h = sp.oy - y;
                    if h > 0 && h <= MAX_H && sp.cv.opaque(x, y) {
                        pts.push((x - sp.ox, h));
                    }
                }
            }
            pts
        });
        if pts.iter().map(|q| q.1).max().unwrap_or(0) < 6 {
            continue;
        }
        let mut hit: HashSet<(i32, i32)> = HashSet::new();
        for &(dx, h) in pts.iter() {
            let (gx, gy) = (p.x as i32 + dx + (h as f32 * RIGHT) as i32, p.y as i32 + (h as f32 * DOWN) as i32);
            hit.insert((gx, gy));
            hit.insert((gx, gy - 1));
        }
        for (x, y) in hit {
            if let Some(c) = cv.get(x, y) {
                let k = 0.66 + rnd(x, y, seed + 11) * 0.05;
                cv.set(x, y, shade(mix(c, COOL, 0.2), k));
            }
        }
    }
}
