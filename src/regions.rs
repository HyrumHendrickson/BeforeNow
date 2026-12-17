//! The ground of the realms that share one look: turf, track, paved court, water, bank, landing stage, cliff, scattered
//! detail and worn ground round the great buildings, painted once and stamped out per region by `region!` with that
//! region's palette (see `palettes.rs`). Sea, shore, jetty and cliff come from `kit.rs`. A new region is one palette.

#![allow(clippy::too_many_arguments)]

use crate::canvas::{Cv, Rgb, dither, hash, mix, rnd, shade, vnoise};
use crate::kit::{self, Crag, Jetty, Sea, Shore};
use crate::paint::{LIGHT, ramp6, tone};
use crate::props::Kind;
use crate::world::{AH, AW, Prop};
use std::sync::OnceLock;

/// The colours of one region.
pub(crate) struct Pals {
    sand: [Rgb; 6],
    gold: [Rgb; 6],
    scrub: [Rgb; 6],
    track: [Rgb; 6],
    flag: [Rgb; 6],
    silt: [Rgb; 6],
    blades: [Rgb; 6],
    coral: [Rgb; 6],
    turf: [Rgb; 6],
    shore_sand: [Rgb; 6],
    shore_rock: [Rgb; 6],
    face: [Rgb; 6],
    plant: [Rgb; 6],
    dark: Rgb,
    accent: Rgb,
    deck: (Rgb, Rgb),
    bloom: [Rgb; 3],
    bloom_stem: Rgb,
}

fn sstep(e: f32) -> f32 {
    let e = e.clamp(0.0, 1.0);
    e * e * (3.0 - 2.0 * e)
}

/// How far worn, trodden ground reaches round a great building: half width, half depth and strength.
fn skirt(kind: Kind) -> Option<(f32, f32, f32)> {
    Some(match kind {
        Kind::ImperialHall => (130.0, 12.0, 0.45),
        Kind::TierPagoda | Kind::FivePagoda => (50.0, 9.0, 0.4),
        Kind::TeaPavilion => (50.0, 8.0, 0.3),
        Kind::Paifang => (80.0, 8.0, 0.4),
        Kind::Rampart => (60.0, 6.0, 0.25),
        Kind::PylonGate => (90.0, 11.0, 0.5),
        Kind::Hypostyle => (110.0, 12.0, 0.45),
        Kind::GoldenHouse => (36.0, 7.0, 0.3),
        Kind::RockTomb => (60.0, 8.0, 0.4),
        Kind::GreatPyramid | Kind::Androsphinx | Kind::Colossus => (70.0, 9.0, 0.25),
        Kind::ShrineHall => (80.0, 10.0, 0.45),
        Kind::Tenshu => (110.0, 10.0, 0.4),
        Kind::Minka => (60.0, 8.0, 0.3),
        Kind::ToriiGate => (46.0, 7.0, 0.3),
        Kind::RedMonolith => (110.0, 12.0, 0.4),
        Kind::RockShelter => (70.0, 9.0, 0.4),
        Kind::BarkHut => (40.0, 7.0, 0.3),
        Kind::ShellMidden => (34.0, 6.0, 0.25),
        Kind::StepPyramid => (130.0, 14.0, 0.45),
        Kind::TempleHall => (110.0, 11.0, 0.4),
        Kind::StarTower => (60.0, 9.0, 0.35),
        Kind::VineHouse => (44.0, 7.0, 0.3),
        Kind::Wharenui => (96.0, 12.0, 0.4),
        Kind::Fale | Kind::Pataka => (46.0, 8.0, 0.3),
        Kind::StoneHeadRow => (150.0, 10.0, 0.4),
        Kind::StoneGate => (86.0, 10.0, 0.35),
        Kind::Ziggurat => (130.0, 14.0, 0.45),
        Kind::Apadana => (120.0, 12.0, 0.4),
        Kind::GlazedGate => (110.0, 10.0, 0.4),
        Kind::Badgir | Kind::MudHut | Kind::Pavilion => (44.0, 7.0, 0.3),
        Kind::Pueblo | Kind::CliffDwelling => (60.0, 9.0, 0.35),
        Kind::BarkLonghouse => (96.0, 11.0, 0.4),
        Kind::Wigwam | Kind::Tipi => (34.0, 6.0, 0.3),
        Kind::Totem => (18.0, 5.0, 0.3),
        _ => return None,
    })
}

macro_rules! region {
    ($name:ident, $mk:expr, $sea:expr) => {
        pub mod $name {
            use super::*;

            fn pals() -> &'static Pals {
                static P: OnceLock<Pals> = OnceLock::new();
                P.get_or_init(|| $mk)
            }

            /// A ground pixel: dense, deep green undergrowth in slow drifts of lighter and darker leaf, with patches of brown fallen
            /// leaves and the odd bed of mossy shade. Never flat, never busy.
            pub fn terrain(x: i32, y: i32, seed: u32, n: f32) -> Rgb {
                let p = pals();
                let (fx, fy) = (x as f32, y as f32);
                let broad =
                    vnoise(fx / 110.0, fy / 80.0, seed + 3) * 0.6 + vnoise(fx / 44.0, fy / 34.0, seed + 4) * 0.4;
                let l = 0.5 + (n - 0.5) * 0.14 + (broad - 0.5) * 0.2;
                let t = tone(l, x, y, 0.3);
                let moss = sstep((vnoise(fx / 140.0 + 3.0, fy / 100.0, seed + 9) - 0.5) / 0.3);
                let c = mix(p.sand[t], p.gold[t], moss * 0.5);
                let litter = sstep((vnoise(fx / 70.0 + 8.0, fy / 50.0, seed + 11) - 0.62) / 0.2);
                let c = mix(c, p.coral[tone(l - 0.05, x, y, 0.3)], litter * 0.6);
                let shade_bed = sstep((vnoise(fx / 90.0 + 1.0, fy / 70.0, seed + 15) - 0.7) / 0.15);
                mix(c, p.scrub[t], shade_bed * 0.5)
            }

            /// A road pixel: beaten earth with a darker trodden band and a lit bank on the lower right.
            pub fn path_pixel(t: f32, g: (f32, f32), x: i32, y: i32, seed: u32) -> Rgb {
                let p = pals();
                let s = g.0 * LIGHT.0 + g.1 * LIGHT.1;
                let bank = sstep((t - 0.6) / 0.4);
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                if t > 0.94 && rnd(x, y / 2, seed + 26) < (t - 0.94) * 10.0 {
                    return p.sand[tone(0.5, x, y, 0.3)];
                }
                let worn = ((t - 0.35).abs() < 0.18) as i32 as f32;
                let mut l = 0.62 - s * 0.3 * bank - worn * 0.06 + (vnoise(fx / 6.0, fy / 4.0, seed + 30) - 0.5) * 0.07;
                if rnd(x / 2, y / 2, seed + 31) < 0.04 {
                    l -= 0.1;
                }
                p.track[tone(l, x, y, 0.3)]
            }

            /// A paved court: pale grey slabs laid in a plain grid, each domed a little, with a lit upper left edge.
            pub fn plaza_pixel(x: i32, y: i32, edge: bool, seed: u32) -> Rgb {
                let p = pals();
                const SX: i32 = 34;
                const SY: i32 = 18;
                let (col, row) = ((x + (y.div_euclid(SY) % 2) * 17).div_euclid(SX), y.div_euclid(SY));
                let (u, v) = ((x + (y.div_euclid(SY) % 2) * 17).rem_euclid(SX), y.rem_euclid(SY));
                let id = hash(col, row, seed + 51);
                if u == 0 || v == 0 {
                    return p.silt[tone(0.3, x, y, 0.2)];
                }
                let mut l = 0.64 + ((id % 100) as f32 / 100.0 - 0.5) * 0.1;
                // an accent slab showing in some slabs
                if id % 7 == 0 {
                    return mix(p.flag[tone(l, x, y, 0.4)], p.accent, 0.35);
                }
                if edge {
                    l += 0.06;
                }
                l += (vnoise(x as f32 * 0.25, y as f32 * 0.25, seed + 57) - 0.5) * 0.06;
                p.flag[tone(l, x, y, 0.4)]
            }

            /// The front face of a raised court: two courses of cut stone with a lit lip and a soft contact shadow.
            pub fn plaza_front(cv: &mut Cv, r: (f32, f32, f32, f32), seed: u32) {
                let p = pals();
                let (x0, x1, top, depth) = (r.0 as i32, r.2 as i32, r.3 as i32 + 1, 8);
                for y in top..top + depth {
                    for x in x0..=x1 {
                        let row = (y - top) / 4;
                        let sx = x + if row == 1 { 11 } else { 0 };
                        let id = hash(sx.div_euclid(22), row, seed + 53);
                        let seam =
                            sx.rem_euclid(22) == 0 || (y - top) % 4 == 3 || (row == 0 && sx.rem_euclid(22) == 11);
                        let l = 0.44 + ((id % 100) as f32 / 100.0 - 0.5) * 0.08 + if y == top { 0.2 } else { 0.0 }
                            - if seam { 0.14 } else { 0.0 };
                        cv.set(x, y, p.flag[tone(l + 0.05, x, y, 0.3)]);
                    }
                }
                for k in 0..5 {
                    for x in x0 + 3..=x1 + 3 {
                        if let Some(c) = cv.get(x, top + depth + k) {
                            let s = 1.0 - k as f32 / 5.0;
                            cv.set(x, top + depth + k, shade(mix(c, [70, 56, 100], 0.2 * s), 1.0 - 0.2 * s));
                        }
                    }
                }
            }

            /// Water: shallows deepening away from the shore, with a slow swell and glints.
            pub fn water(d: f32, x: i32, y: i32, phase: u32, frames: u32, seed: u32) -> Rgb {
                static SEA: Sea = $sea;
                kit::sea(&SEA, d, x, y, phase, frames, seed)
            }

            /// A bank of sand and stones with the first growth creeping down to it.
            pub fn beach(d: f32, x: i32, y: i32, seed: u32, under: Rgb) -> Rgb {
                let p = pals();
                let s = Shore {
                    sand: p.shore_sand,
                    rock: p.shore_rock,
                    turf: p.turf,
                    dark_stone: p.dark,
                    weed: [[60, 112, 84], [80, 132, 92], [54, 98, 76]],
                };
                kit::shore(&s, d, x, y, seed, under)
            }

            /// A landing stage of weathered timber.
            pub fn deck(cv: &mut Cv, d: (f32, f32, f32, f32), seed: u32, in_water: &dyn Fn(i32, i32) -> bool) {
                let p = pals();
                kit::jetty(&Jetty::new(p.deck.0, p.deck.1), cv, d, seed, in_water)
            }

            /// Rock cliffs in rough strata, a stair cut in paler stone.
            pub fn cliff(
                cv: &mut Cv,
                x0: f32,
                x1: f32,
                y_top: f32,
                h: f32,
                polygonal: bool,
                stair: Option<(f32, f32)>,
                seed: u32,
            ) {
                let p = pals();
                let c = Crag { face: p.face, stair: p.flag, plant: p.plant };
                kit::cliff(&c, cv, x0, x1, y_top, h, polygonal, stair, seed)
            }

            fn tuft(cv: &mut Cv, x: i32, y: i32, pal: &[Rgb; 6], h: i32, lean: i32) {
                for i in 0..h {
                    let off = lean * i / h.max(1);
                    cv.set(x + off, y - i, pal[(2 + i * 3 / h.max(1)).min(5) as usize]);
                }
                cv.set(x - 1, y, pal[1]);
                cv.set(x + 1, y, pal[1]);
            }

            fn pebble(cv: &mut Cv, x: i32, y: i32, base: Rgb) {
                cv.rect(x, y, 3, 2, shade(base, 0.9));
                cv.set(x, y, shade(base, 1.2));
                cv.set(x + 2, y + 1, shade(base, 0.7));
            }

            fn bloom(cv: &mut Cv, x: i32, y: i32, k: usize) {
                let p = pals();
                let c = p.bloom[k % 3];
                cv.set(x, y, p.bloom_stem);
                cv.rect(x - 1, y - 2, 3, 2, c);
                cv.set(x, y - 2, shade(c, 1.2));
            }

            /// Scattered detail: grass tufts, small stones and a few flowers. Little, and soft.
            pub fn decorate(seed: u32, cv: &mut Cv, ok: &dyn Fn(i32, i32) -> bool) {
                let p = pals();
                let n = |k: u32| (hash(k as i32, 7, seed) % 10_000) as f32 / 10_000.0;
                for i in 0..900u32 {
                    let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                    if !ok(x, y) || y < 60 {
                        continue;
                    }
                    let k = n(i * 3 + 2);
                    if k < 0.5 {
                        tuft(cv, x, y, &p.blades, 2 + (k * 9.0) as i32 % 3, (i % 3) as i32 - 1);
                    } else if k < 0.8 {
                        pebble(cv, x, y, p.silt[3]);
                    } else if k < 0.9 {
                        bloom(cv, x, y, i as usize);
                    }
                }
            }

            /// Worn ground round the big props: trodden sand before temples and houses, and a pale gravel apron before the great
            /// monuments.
            pub fn skirts(cv: &mut Cv, props: &[Prop], seed: u32) {
                let p = pals();
                for pr in props {
                    let Some((rx, ry, k)) = skirt(pr.kind) else { continue };
                    let (cx, cy) = (pr.x, pr.y - 2.0);
                    for y in (cy - ry - 1.0) as i32..(cy + ry + 2.0) as i32 {
                        for x in (cx - rx - 1.0) as i32..(cx + rx + 2.0) as i32 {
                            let (ddx, ddy) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry);
                            let r2 = ddx * ddx + ddy * ddy + (vnoise(x as f32 * 0.2, y as f32 * 0.3, seed) - 0.5) * 0.4;
                            if r2 >= 1.0 {
                                continue;
                            }
                            let strength = (1.0 - r2).clamp(0.0, 1.0);
                            if strength * 1.1 + 0.05 > dither(x, y) + rnd(x, y, seed + 2) * 0.3 {
                                if let Some(c) = cv.get(x, y) {
                                    cv.set(x, y, shade(mix(c, p.track[3], k * strength + 0.1), 0.99));
                                }
                            }
                        }
                    }
                }
            }
        }
    };
}

mod palettes;
pub use palettes::*;
