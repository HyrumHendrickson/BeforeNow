//! Painted sprites for everything that stands in a room: trees, rocks and the buildings of each realm.
//!
//! Sprites are drawn at art resolution (one art pixel = 2x2 screen pixels). Each sprite has an anchor, the
//! point on the ground at the middle of its base, and a footprint that blocks the hero.

#![allow(clippy::too_many_arguments)]
// Sprites of the realms whose rooms are built in later stages are already here.
#![allow(dead_code)]

use crate::canvas::*;

pub struct Sprite {
    pub cv: Cv,
    /// Ground anchor inside the canvas.
    pub ox: i32,
    pub oy: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    // trees and plants
    ForestTree,
    Pine,
    SnowPine,
    Palm,
    Cypress,
    Olive,
    Cherry,
    Bamboo,
    Jungle,
    Bush,
    Fern,
    // rocks
    Rock,
    Boulder,
    SandRock,
    SnowRock,
    // viking
    Longhouse,
    Longboat,
    Runestone,
    Barrel,
    // the jungle and the Pacific
    BallCourt,
    Observatory,
    Wharenui,
    Pataka,
    CarvedPole,
    Palisade,
    TreeFern,
    Kauri,
    StoneGate,
    Waka,
    Dzong,
    PrayerWheels,
    Yak,
    Moai,
    MoaiRow,
    Gopuram,
    Shaduf,
    Ziggurat,
    GlazedGate,
    WingedBull,
    Tipi,
    Bison,
    Mesa,
    Igloo,
    Canoe,
    ShipMound,
    Bathhouse,
    ChariotRuts,
    Trireme,
    MarketStall,
    ReedBoat,
    TeaTerrace,
    Junk,
    SnowMonkey,
    RockArtCave,
    MaraeGround,
    // australia
    Gum,
    Termite,
    Monolith,
    Outcrop,
    Spinifex,
    Outrigger,
    // china and japan
    WallSection,
    Watchtower,
    PalaceHall,
    Pailou,
    GuardianLion,
    Warrior,
    Karst,
    Raft,
    Fuji,
    Castle,
    TeaHouse,
    // egypt
    Pyramid,
    SmallPyramid,
    Obelisk,
    MudHut,
    // rome and greece
    Column,
    BrokenColumn,
    Temple,
    Villa,
    Colosseum,
    Fountain,
    Statue,
    Amphora,
    // japan
    Torii,
    Pagoda,
    Lantern,
    // himalayas
    Stupa,
    Flags,
    ManiWall,
    // maya
    MayaPyramid,
    Stela,
    // celtic
    AncientOak,
    StandingStone,
    Trilithon,
    Barrow,
    Roundhouse,
    Cauldron,
    Currach,
    // egypt
    Sphinx,
    Pylon,
    PapyrusColumn,
    CliffTomb,
    Reed,
    Felucca,
    // india and the himalaya
    Monastery,
    PearlTomb,
    Shikhara,
    Elephant,
    GhatSteps,
    // roman and greek, more
    Aqueduct,
    Lighthouse,
    Galley,
    StageWall,
    Tholos,
    WhiteHouse,
    Arena,
    // viking, more
    FeastTable,
    Smithy,
    HullOnSlip,
    Bonfire,
}

/// Blocking rectangles of a kind, relative to its anchor: (left, top, right, bottom).
pub fn footprint(k: Kind) -> &'static [(f32, f32, f32, f32)] {
    use Kind::*;
    match k {
        ForestTree | Cherry | Jungle | Olive => &[(-5.0, -7.0, 5.0, 1.0)],
        Pine | SnowPine | Cypress | Palm => &[(-4.0, -6.0, 4.0, 1.0)],
        Bamboo => &[(-8.0, -6.0, 8.0, 1.0)],
        Bush => &[(-9.0, -7.0, 9.0, 1.0)],
        Fern => &[],
        Rock | SnowRock => &[(-9.0, -8.0, 9.0, 1.0)],
        Boulder | SandRock => &[(-17.0, -14.0, 17.0, 1.0)],
        Longhouse => &[(-70.0, -50.0, 70.0, 1.0)],
        Longboat => &[(-62.0, -16.0, 62.0, 1.0)],
        Runestone | Stela | Statue => &[(-7.0, -7.0, 7.0, 1.0)],
        Barrel | Amphora => &[(-6.0, -6.0, 6.0, 1.0)],
        Pyramid => &[(-100.0, -28.0, 100.0, 1.0), (-70.0, -62.0, 70.0, -28.0), (-36.0, -100.0, 36.0, -62.0)],
        SmallPyramid => &[(-52.0, -16.0, 52.0, 1.0), (-34.0, -34.0, 34.0, -16.0), (-16.0, -56.0, 16.0, -34.0)],
        Obelisk => &[(-6.0, -7.0, 6.0, 1.0)],
        MudHut => &[(-30.0, -36.0, 30.0, 1.0)],
        Column | BrokenColumn => &[(-6.0, -7.0, 6.0, 1.0)],
        Temple => &[(-92.0, -80.0, 92.0, 1.0)],
        Villa => &[(-56.0, -48.0, 56.0, 1.0)],
        Colosseum => &[(-250.0, -84.0, 250.0, 1.0)],
        Fountain => &[(-24.0, -14.0, 24.0, 1.0)],
        Torii => &[(-30.0, -6.0, -22.0, 1.0), (22.0, -6.0, 30.0, 1.0)],
        Pagoda => &[(-32.0, -34.0, 32.0, 1.0), (-24.0, -70.0, 24.0, -34.0), (-18.0, -110.0, 18.0, -70.0)],
        Lantern => &[(-6.0, -6.0, 6.0, 1.0)],
        Stupa => &[(-30.0, -24.0, 30.0, 1.0), (-24.0, -64.0, 24.0, -24.0)],
        Flags => &[(-58.0, -4.0, -52.0, 1.0), (52.0, -4.0, 58.0, 1.0)],
        ManiWall => &[(-46.0, -9.0, 46.0, 1.0)],
        MayaPyramid => &[(-110.0, -30.0, 110.0, 1.0), (-80.0, -80.0, 80.0, -30.0), (-48.0, -140.0, 48.0, -80.0)],
        BallCourt => &[(-140.0, -82.0, 140.0, -66.0), (-140.0, -82.0, -124.0, 0.0), (124.0, -82.0, 140.0, 0.0)],
        Observatory => &[(-60.0, -30.0, 60.0, 1.0)],
        Wharenui => &[(-110.0, -46.0, 110.0, 1.0)],
        Pataka => &[(-30.0, -12.0, 30.0, 1.0)],
        CarvedPole => &[(-4.0, -4.0, 4.0, 1.0)],
        Palisade => &[(-80.0, -8.0, 80.0, 1.0)],
        TreeFern => &[(-4.0, -5.0, 4.0, 1.0)],
        Kauri => &[(-10.0, -7.0, 10.0, 1.0)],
        StoneGate => &[(-72.0, -10.0, -48.0, 1.0), (48.0, -10.0, 72.0, 1.0)],
        Waka => &[],
        Dzong => &[(-146.0, -68.0, 146.0, 1.0)],
        PrayerWheels => &[(-72.0, -12.0, 72.0, 1.0)],
        Yak => &[(-28.0, -10.0, 28.0, 1.0)],
        Moai => &[(-9.0, -8.0, 9.0, 1.0)],
        MoaiRow => &[(-160.0, -40.0, 160.0, 1.0)],
        Gopuram => &[(-62.0, -40.0, 62.0, 1.0)],
        Shaduf => &[(-10.0, -8.0, 10.0, 1.0)],
        Ziggurat => &[(-100.0, -34.0, 100.0, 1.0), (-70.0, -66.0, 70.0, -34.0), (-40.0, -96.0, 40.0, -66.0)],
        GlazedGate => &[(-100.0, -26.0, -28.0, 1.0), (28.0, -26.0, 100.0, 1.0)],
        WingedBull => &[(-22.0, -10.0, 22.0, 1.0)],
        Tipi => &[(-18.0, -12.0, 18.0, 1.0)],
        Bison => &[(-28.0, -10.0, 28.0, 1.0)],
        Mesa => &[(-66.0, -26.0, 66.0, 1.0), (-54.0, -64.0, 54.0, -26.0)],
        Igloo => &[(-36.0, -18.0, 36.0, 1.0)],
        Canoe => &[(-40.0, -8.0, 40.0, 1.0)],
        ShipMound => &[(-52.0, -18.0, 52.0, 1.0)],
        Bathhouse => &[(-50.0, -24.0, 50.0, 1.0)],
        ChariotRuts => &[],
        Trireme => &[],
        MarketStall => &[(-30.0, -10.0, 30.0, 1.0)],
        ReedBoat => &[],
        TeaTerrace => &[(-84.0, -12.0, 84.0, 1.0), (-66.0, -36.0, 66.0, -12.0), (-48.0, -60.0, 48.0, -36.0)],
        Junk => &[],
        SnowMonkey => &[],
        RockArtCave => &[(-72.0, -26.0, 72.0, 1.0), (-52.0, -52.0, 52.0, -26.0)],
        MaraeGround => &[],
        Gum => &[(-4.0, -6.0, 4.0, 1.0)],
        Termite => &[(-8.0, -6.0, 8.0, 1.0)],
        Monolith => &[(-250.0, -40.0, 250.0, 1.0)],
        Outcrop => &[(-24.0, -12.0, 24.0, 1.0)],
        Spinifex | Outrigger => &[],
        WallSection => &[(-125.0, -26.0, 125.0, 1.0)],
        Watchtower => &[(-36.0, -22.0, 36.0, 1.0)],
        PalaceHall => &[(-150.0, -70.0, 150.0, 1.0)],
        Pailou => &[(-82.0, -8.0, -58.0, 1.0), (58.0, -8.0, 82.0, 1.0)],
        GuardianLion => &[(-14.0, -10.0, 14.0, 1.0)],
        Warrior => &[(-6.0, -5.0, 6.0, 1.0)],
        Karst => &[(-36.0, -18.0, 36.0, 1.0)],
        Raft => &[],
        Fuji => &[(-190.0, -34.0, 190.0, 1.0)],
        Castle => &[(-140.0, -52.0, 140.0, 1.0)],
        TeaHouse => &[(-48.0, -30.0, 48.0, 1.0)],
        Sphinx => &[(-62.0, -24.0, 62.0, 1.0)],
        Pylon => &[(-88.0, -26.0, -28.0, 1.0), (28.0, -26.0, 88.0, 1.0)],
        PapyrusColumn => &[(-7.0, -6.0, 7.0, 1.0)],
        CliffTomb => &[(-82.0, -30.0, 82.0, 1.0)],
        Reed | GhatSteps => &[],
        Felucca => &[],
        Monastery => &[(-130.0, -62.0, 130.0, 1.0)],
        PearlTomb => &[(-112.0, -50.0, 112.0, 1.0)],
        Shikhara => &[(-34.0, -22.0, 34.0, 1.0)],
        Elephant => &[(-32.0, -12.0, 32.0, 1.0)],
        Aqueduct => &[
            (-162.0, -9.0, -150.0, 1.0),
            (-110.0, -9.0, -98.0, 1.0),
            (-58.0, -9.0, -46.0, 1.0),
            (-6.0, -9.0, 6.0, 1.0),
            (46.0, -9.0, 58.0, 1.0),
            (98.0, -9.0, 110.0, 1.0),
            (150.0, -9.0, 162.0, 1.0),
        ],
        Lighthouse => &[(-16.0, -12.0, 16.0, 1.0)],
        Galley => &[],
        StageWall => &[(-104.0, -30.0, 104.0, 1.0)],
        Tholos => &[(-40.0, -22.0, 40.0, 1.0)],
        WhiteHouse => &[(-24.0, -14.0, 24.0, 1.0)],
        Arena => &[(-160.0, -76.0, 160.0, 1.0)],
        AncientOak => &[(-6.0, -8.0, 6.0, 1.0)],
        StandingStone => &[(-6.0, -6.0, 6.0, 1.0)],
        Trilithon => &[(-24.0, -7.0, -10.0, 1.0), (10.0, -7.0, 24.0, 1.0)],
        Barrow => &[(-36.0, -18.0, 36.0, 1.0)],
        Roundhouse => &[(-30.0, -28.0, 30.0, 1.0)],
        Cauldron | Bonfire => &[(-9.0, -7.0, 9.0, 1.0)],
        Currach => &[],
        FeastTable => &[(-44.0, -10.0, 44.0, 1.0)],
        Smithy => &[(-58.0, -46.0, 58.0, 1.0)],
        HullOnSlip => &[(-68.0, -16.0, 68.0, 1.0)],
    }
}

// ---------------------------------------------------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------------------------------------------------

fn finish(mut cv: Cv, ox: i32, oy: i32) -> Sprite {
    cv.outline(0.62);
    // keep one transparent pixel around the outline: the outline grew outside, so pad and shift the anchor
    let cv = cv.padded(1);
    Sprite { cv, ox: ox + 1, oy: oy + 1 }
}

/// A standing trunk that widens a little at the roots; left side lit, right side shaded.
fn trunk(cv: &mut Cv, cx: i32, y0: i32, y1: i32, w: i32, pal: &[Rgb; 4]) {
    for y in y0..y1 {
        let t = (y - y0) as f32 / (y1 - y0).max(1) as f32;
        let ww = w + (t * t * 4.0) as i32;
        let x0 = cx - ww / 2;
        for x in x0..x0 + ww {
            let u = (x - x0) as f32 / ww as f32;
            let bark = rnd(x, y / 2, 5) < 0.18;
            let tone: usize = if u < 0.3 {
                3
            } else if u < 0.62 {
                2
            } else if u < 0.88 {
                1
            } else {
                0
            };
            cv.set(x, y, pal[if bark { tone.saturating_sub(1) } else { tone }]);
        }
    }
}

/// Courses of blocks with mortar lines and a little variation between the blocks.
fn blocks(cv: &mut Cv, x: i32, y: i32, w: i32, h: i32, course: i32, bw: i32, pal: &[Rgb; 4], seed: u32) {
    for yy in 0..h {
        let row = yy / course;
        let off = if row % 2 == 0 { 0 } else { bw / 2 };
        for xx in 0..w {
            let bx = (xx + off) % bw;
            let id = hash((xx + off) / bw, row, seed);
            let mut c = pal[2];
            let v = (id % 3) as i32;
            if v == 0 {
                c = pal[3];
            } else if v == 1 && id % 7 < 2 {
                c = pal[1];
            }
            if yy % course == course - 1 || bx == bw - 1 {
                c = pal[1];
            } else if yy % course == 0 {
                c = pal[3];
            }
            cv.set(x + xx, y + yy, c);
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// trees and plants
// ---------------------------------------------------------------------------------------------------------------

/// A broad-leaved tree: a trunk under a canopy built from overlapping lumps of leaves.
fn leafy_cv(seed: u32, canopy: [u8; 3], bark: [u8; 3], size: f32) -> Cv {
    let mut cv = Cv::new(84, 92);
    let (cx, base) = (42, 84);
    let pal = ramp(canopy);
    let bk = ramp(bark);
    let s = size;
    trunk(&mut cv, cx, (base as f32 - 30.0 * s) as i32, base, 9, &bk);
    let j = |i: i32, k: i32| (rnd(i, k, seed) - 0.5) * 5.0;
    let top = base as f32 - 42.0 * s;
    // back lumps first, front lumps last
    let lumps = [
        (-17.0, 2.0, 15.0, 13.0),
        (17.0, 3.0, 15.0, 13.0),
        (0.0, -9.0, 17.0, 15.0),
        (-9.0, -2.0, 17.0, 15.0),
        (9.0, -1.0, 17.0, 15.0),
        (0.0, 6.0, 21.0, 14.0),
    ];
    for (i, (dx, dy, rx, ry)) in lumps.iter().enumerate() {
        let (x, y) = (cx as f32 + dx * s + j(i as i32, 1), top + 12.0 * s + dy * s + j(i as i32, 2));
        cv.blob(x, y, rx * s, ry * s, &pal, seed + i as u32 * 7, 0.13);
    }
    cv.leaves(cx as f32, top + 12.0 * s, 30.0 * s, 24.0 * s, &pal, (70.0 * s) as i32, seed);
    cv
}

fn leafy(seed: u32, canopy: [u8; 3], bark: [u8; 3], size: f32) -> Sprite {
    finish(leafy_cv(seed, canopy, bark, size), 42, 84)
}

/// A huge old oak with bunches of mistletoe in its branches.
fn ancient_oak(seed: u32) -> Sprite {
    let mut cv = leafy_cv(seed, [40, 88, 54], [74, 56, 42], 1.3);
    let m = ramp([188, 204, 84]);
    for i in 0..7 {
        let (x, y) = (16.0 + rnd(i, 1, seed) * 52.0, 34.0 + rnd(i, 2, seed) * 26.0);
        if cv.opaque(x as i32, y as i32) {
            cv.blob(x, y, 3.6, 3.0, &m, seed + i as u32, 0.1);
            cv.set(x as i32 - 1, y as i32 + 2, [244, 240, 224]);
            cv.set(x as i32 + 1, y as i32 + 3, [244, 240, 224]);
        }
    }
    finish(cv, 42, 84)
}

fn pine(seed: u32, snow: bool, col: [u8; 3]) -> Sprite {
    let mut cv = Cv::new(60, 96);
    let (cx, base) = (30, 90);
    let pal = ramp(col);
    let bk = ramp([88, 60, 40]);
    trunk(&mut cv, cx, base - 12, base, 5, &bk);
    let tiers = 5;
    for t in 0..tiers {
        let y0 = 4 + t * 14;
        let h = 22 + t * 2;
        let hw = 7.0 + t as f32 * 4.6 + rnd(t, 0, seed) * 1.5;
        for y in 0..h {
            let k = y as f32 / h as f32;
            let w = hw * (0.18 + 0.82 * k);
            let edge = if (y / 3) % 2 == 0 { 0.0 } else { 1.2 };
            let w = w + edge * k;
            for x in (cx as f32 - w).round() as i32..=(cx as f32 + w).round() as i32 {
                let u = (x as f32 - cx as f32) / w.max(1.0);
                let seam = u + dither(x, y + y0) * 0.25;
                let mut tone: usize = if seam < -0.25 {
                    3
                } else if seam < 0.2 {
                    2
                } else if seam < 0.7 {
                    1
                } else {
                    0
                };
                if y > h - 4 {
                    tone = tone.saturating_sub(1);
                }
                let mut c = pal[tone];
                if snow && k < 0.4 + 0.15 * rnd(x, t, seed) && u < 0.55 {
                    c = if u < 0.1 { [244, 248, 255] } else { [196, 212, 238] };
                }
                cv.set(x, y0 + y, c);
            }
        }
    }
    finish(cv, cx, base)
}

fn palm(seed: u32) -> Sprite {
    let mut cv = Cv::new(96, 104);
    let (bx, by) = (44, 98);
    let lean = (rnd(1, 1, seed) - 0.5) * 16.0;
    let (tx, ty) = (bx as f32 + lean + 6.0, 34.0);
    let bk = ramp([150, 112, 70]);
    // trunk with ring marks
    let n = 60;
    for i in 0..=n {
        let k = i as f32 / n as f32;
        let x = bx as f32 + (tx - bx as f32) * k + (k * (1.0 - k)) * 8.0;
        let y = by as f32 + (ty - by as f32) * k;
        let w = 7.0 - 2.5 * k;
        for xx in (x - w / 2.0).round() as i32..=(x + w / 2.0).round() as i32 {
            let u = (xx as f32 - (x - w / 2.0)) / w.max(1.0);
            let ring = (y as i32 / 4) % 2 == 0;
            let t: usize = if u < 0.35 {
                3
            } else if u < 0.7 {
                2
            } else {
                1
            };
            cv.set(xx, y as i32, bk[if ring { t } else { t.saturating_sub(1).max(1) }]);
        }
    }
    let gp = ramp([60, 138, 62]);
    // fronds: each a drooping arc of leaflets
    for f in 0..8 {
        let a = f as f32 / 8.0 * std::f32::consts::TAU + rnd(f, 2, seed);
        let (dx, dy) = (a.cos(), a.sin() * 0.45);
        let len = 30.0 + rnd(f, 3, seed) * 8.0;
        let steps = 22;
        let (mut px, mut py) = (tx, ty);
        for i in 0..steps {
            let k = i as f32 / steps as f32;
            let nx = tx + dx * len * k;
            let ny = ty + dy * len * k + 22.0 * k * k - 4.0 * (k * std::f32::consts::PI).sin();
            cv.thick(px, py, nx, ny, 2.6 * (1.0 - k) + 1.0, 2.6 * (1.0 - k) + 1.0, gp[if dy > 0.0 { 2 } else { 3 }]);
            if i % 2 == 0 && i > 2 {
                // leaflets hang off both sides
                cv.thick(nx, ny, nx - dy.signum() * 2.0 + dx * 2.0, ny + 5.0 * (1.0 - k) + 2.0, 1.2, 1.0, gp[1]);
                cv.thick(nx, ny, nx + dx * 2.0, ny - 2.0, 1.2, 1.0, gp[3]);
            }
            px = nx;
            py = ny;
        }
    }
    // dates
    cv.ell(tx - 2.0, ty + 3.0, 2.2, 2.2, [170, 98, 40]);
    cv.ell(tx + 2.0, ty + 4.0, 2.2, 2.2, [150, 84, 34]);
    finish(cv, bx, by)
}

fn cypress(seed: u32) -> Sprite {
    let mut cv = Cv::new(40, 100);
    let (cx, base) = (20, 94);
    let pal = ramp([40, 88, 56]);
    trunk(&mut cv, cx, base - 8, base, 4, &ramp([92, 64, 44]));
    let h = 40.0 + rnd(1, 1, seed) * 6.0;
    cv.blob(cx as f32, base as f32 - h - 4.0, 9.5, h, &pal, seed, 0.1);
    cv.leaves(cx as f32, base as f32 - h - 4.0, 9.0, h, &pal, 60, seed);
    finish(cv, cx, base)
}

fn olive(seed: u32) -> Sprite {
    let mut cv = Cv::new(80, 70);
    let (cx, base) = (40, 64);
    let bk = ramp([112, 92, 76]);
    // gnarled, forked trunk
    cv.thick(cx as f32, base as f32, cx as f32 - 4.0, base as f32 - 18.0, 8.0, 6.0, bk[2]);
    cv.thick(cx as f32 - 4.0, base as f32 - 16.0, cx as f32 - 12.0, base as f32 - 30.0, 5.0, 3.0, bk[1]);
    cv.thick(cx as f32 - 3.0, base as f32 - 16.0, cx as f32 + 9.0, base as f32 - 30.0, 5.0, 3.0, bk[2]);
    cv.thick(cx as f32 - 5.0, base as f32 - 10.0, cx as f32 - 5.0, base as f32 - 2.0, 3.0, 3.0, bk[3]);
    let pal = ramp([128, 150, 100]);
    for (i, (dx, dy, rx, ry)) in [
        (-18.0, 6.0, 15.0, 10.0),
        (18.0, 7.0, 15.0, 10.0),
        (0.0, 0.0, 19.0, 12.0),
        (-8.0, 9.0, 16.0, 9.0),
        (10.0, 10.0, 15.0, 9.0),
    ]
    .iter()
    .enumerate()
    {
        cv.blob(cx as f32 + dx, 24.0 + dy, *rx, *ry, &pal, seed + i as u32 * 11, 0.16);
    }
    cv.leaves(cx as f32, 28.0, 30.0, 16.0, &pal, 46, seed);
    // a few dark olives
    for i in 0..5 {
        cv.set(cx - 18 + (rnd(i, 4, seed) * 36.0) as i32, 22 + (rnd(i, 5, seed) * 16.0) as i32, [54, 56, 40]);
    }
    finish(cv, cx, base)
}

fn bamboo(seed: u32) -> Sprite {
    let mut cv = Cv::new(48, 100);
    let (cx, base) = (24, 94);
    let pal = ramp([112, 168, 70]);
    for i in 0..5 {
        let x = cx - 14 + i * 7 + ((rnd(i, 1, seed) - 0.5) * 3.0) as i32;
        let top = 8 + (rnd(i, 2, seed) * 30.0) as i32;
        let lean = (rnd(i, 3, seed) - 0.5) * 6.0;
        let n = base - top;
        for y in 0..n {
            let k = y as f32 / n as f32;
            let xx = x + (lean * (1.0 - k)) as i32;
            let yy = top + y;
            let node = (yy % 14) == 0;
            cv.set(xx, yy, if node { pal[0] } else { pal[3] });
            cv.set(xx + 1, yy, if node { pal[1] } else { pal[2] });
            cv.set(xx + 2, yy, pal[1]);
        }
        // leaf tufts near the top
        let xt = x as f32 + lean;
        for l in 0..4 {
            let yy = top as f32 + 4.0 + l as f32 * 7.0;
            let side = if l % 2 == 0 { -1.0 } else { 1.0 };
            cv.thick(xt + 1.0, yy, xt + 1.0 + side * 9.0, yy + 4.0, 2.0, 1.0, pal[if l % 2 == 0 { 3 } else { 2 }]);
        }
    }
    finish(cv, cx, base)
}

fn bush(seed: u32, col: [u8; 3], flower: Option<[u8; 3]>) -> Sprite {
    let mut cv = Cv::new(36, 26);
    let pal = ramp(col);
    cv.blob(11.0, 15.0, 9.0, 8.0, &pal, seed, 0.14);
    cv.blob(25.0, 15.0, 9.0, 8.0, &pal, seed + 1, 0.14);
    cv.blob(18.0, 11.0, 11.0, 9.0, &pal, seed + 2, 0.14);
    cv.leaves(18.0, 13.0, 15.0, 8.0, &pal, 22, seed);
    if let Some(f) = flower {
        for i in 0..7 {
            let (x, y) = (7 + (rnd(i, 1, seed) * 22.0) as i32, 8 + (rnd(i, 2, seed) * 11.0) as i32);
            if cv.opaque(x, y) {
                cv.set(x, y, f);
                cv.set(x + 1, y, shade(f, 1.15));
            }
        }
    }
    finish(cv, 18, 22)
}

fn fern(seed: u32) -> Sprite {
    let mut cv = Cv::new(30, 22);
    let pal = ramp([54, 124, 62]);
    for i in 0..7 {
        let a = -2.6 + i as f32 * 0.35 + (rnd(i, 1, seed) - 0.5) * 0.2;
        let len = 9.0 + rnd(i, 2, seed) * 5.0;
        cv.thick(
            15.0,
            18.0,
            15.0 + a.cos() * len,
            18.0 + a.sin() * len * 0.8,
            2.0,
            1.0,
            pal[if i % 2 == 0 { 3 } else { 2 }],
        );
    }
    finish(cv, 15, 19)
}

// ---------------------------------------------------------------------------------------------------------------
// rocks
// ---------------------------------------------------------------------------------------------------------------

fn rock(seed: u32, big: bool, col: [u8; 3], snow: bool) -> Sprite {
    let (w, h) = if big { (60, 44) } else { (32, 24) };
    let mut cv = Cv::new(w, h);
    let pal = ramp(col);
    let (rx, ry) = (w as f32 * 0.42, h as f32 * 0.36);
    cv.blob(w as f32 / 2.0, h as f32 * 0.58, rx, ry, &pal, seed, 0.09);
    if big {
        cv.blob(w as f32 * 0.32, h as f32 * 0.66, rx * 0.55, ry * 0.7, &pal, seed + 3, 0.1);
    }
    // cracks and flecks
    for i in 0..(if big { 7 } else { 3 }) {
        let (x, y) = (
            (w as f32 * 0.25 + rnd(i, 1, seed) * w as f32 * 0.5) as i32,
            (h as f32 * 0.4 + rnd(i, 2, seed) * h as f32 * 0.3) as i32,
        );
        if cv.opaque(x, y) {
            cv.line(x, y, x + 2, y + 3, pal[0]);
            cv.set(x - 1, y, pal[3]);
        }
    }
    if snow {
        for y in 0..h {
            for x in 0..w {
                if cv.opaque(x, y)
                    && (y as f32) < h as f32 * 0.52 + (rnd(x, 3, seed) * 4.0) - (x as f32 - w as f32 * 0.5).abs() * 0.1
                {
                    cv.set(x, y, if x < w / 2 { [246, 250, 255] } else { [200, 214, 240] });
                }
            }
        }
    }
    finish(cv, w / 2, (h as f32 * 0.9) as i32)
}

// ---------------------------------------------------------------------------------------------------------------
// vikings
// ---------------------------------------------------------------------------------------------------------------

fn longhouse() -> Sprite {
    let mut cv = Cv::new(160, 100);
    let wood = ramp([112, 74, 44]);
    let roof = ramp([84, 62, 52]);
    let turf = ramp([70, 112, 58]);
    // walls
    cv.rect(10, 52, 140, 38, wood[2]);
    for x in 10..150 {
        let plank = (x / 5) % 2 == 0;
        for y in 52..90 {
            let t = if plank { wood[2] } else { wood[1] };
            let c = if x % 5 == 0 {
                wood[3]
            } else if x % 5 == 4 {
                wood[0]
            } else {
                t
            };
            cv.set(x, y, if rnd(x, y / 6, 3) < 0.07 { wood[0] } else { c });
        }
    }
    cv.rect(10, 86, 140, 4, wood[0]);
    // roof: a broad low trapezoid with turf on top and shingles below
    cv.poly(&[(2.0, 56.0), (22.0, 16.0), (138.0, 16.0), (158.0, 56.0)], roof[2]);
    cv.poly_with(&[(2.0, 56.0), (22.0, 16.0), (138.0, 16.0), (158.0, 56.0)], |x, y| {
        let row = (y - 16) / 5;
        let off = if row % 2 == 0 { 0 } else { 3 };
        let k = (y - 16) as f32 / 40.0;
        if (y - 16) % 5 == 4 {
            roof[0]
        } else if (x + off) % 6 == 5 {
            roof[1]
        } else if k < 0.22 {
            if (x + y) % 5 == 0 { turf[3] } else { turf[2] }
        } else if rnd(x, y, 9) < 0.15 {
            roof[3]
        } else {
            roof[2]
        }
    });
    // ridge and carved gable ends
    cv.rect(22, 14, 116, 3, wood[0]);
    cv.thick(22.0, 15.0, 15.0, 4.0, 3.0, 2.0, wood[1]);
    cv.thick(138.0, 15.0, 145.0, 4.0, 3.0, 2.0, wood[1]);
    cv.ell(14.0, 5.0, 3.0, 2.5, wood[3]);
    cv.ell(146.0, 5.0, 3.0, 2.5, wood[3]);
    // door with iron straps, shields along the wall
    cv.rect(68, 60, 24, 30, wood[0]);
    cv.rect(70, 62, 20, 28, [38, 26, 20]);
    cv.rect(68, 60, 24, 2, wood[3]);
    for x in [72, 78, 84] {
        cv.rect(x, 62, 1, 28, [70, 70, 76]);
    }
    for i in 0..5 {
        let x = 22 + i * 18 + if i > 2 { 24 } else { 0 };
        let c = [[170, 40, 36], [226, 206, 150], [48, 84, 150], [226, 206, 150], [170, 40, 36]][i as usize];
        cv.ell(x as f32 + 5.0, 70.0, 5.0, 5.0, c);
        cv.ell(x as f32 + 5.0, 70.0, 1.5, 1.5, [150, 150, 156]);
    }
    finish(cv, 80, 92)
}

fn longboat() -> Sprite {
    let mut cv = Cv::new(156, 96);
    let wood = ramp([120, 78, 46]);
    let (cx, by) = (78, 72);
    // hull
    let hull: Vec<(f32, f32)> = vec![
        (8.0, 38.0),
        (34.0, 62.0),
        (60.0, 70.0),
        (96.0, 70.0),
        (124.0, 62.0),
        (148.0, 36.0),
        (126.0, 52.0),
        (100.0, 56.0),
        (54.0, 56.0),
        (30.0, 52.0),
    ];
    cv.poly_with(&hull, |_, y| {
        let strake = (y - 38) / 4;
        if (y - 38) % 4 == 3 {
            wood[0]
        } else if strake % 2 == 0 {
            wood[2]
        } else {
            wood[1]
        }
        .min(wood[3])
    });
    cv.poly(&[(12.0, 38.0), (30.0, 50.0), (126.0, 50.0), (144.0, 38.0), (120.0, 48.0), (34.0, 48.0)], wood[3]);
    // curved stem and stern posts, dragon head on the prow
    cv.thick(8.0, 38.0, 4.0, 22.0, 4.0, 3.0, wood[2]);
    cv.thick(4.0, 22.0, 10.0, 12.0, 3.0, 3.0, wood[2]);
    cv.ell(12.0, 11.0, 5.0, 4.0, wood[3]);
    cv.rect(13, 10, 5, 2, wood[0]);
    cv.set(11, 9, [240, 230, 200]);
    cv.thick(148.0, 36.0, 152.0, 22.0, 3.0, 3.0, wood[2]);
    cv.thick(152.0, 22.0, 148.0, 14.0, 3.0, 2.0, wood[2]);
    // shields along the side
    for i in 0..9 {
        let x = 30 + i * 11;
        let c = if i % 2 == 0 { [176, 44, 40] } else { [232, 212, 150] };
        cv.ell(x as f32, 46.0, 4.5, 4.5, c);
        cv.set(x, 46, [150, 150, 156]);
    }
    // mast and furled striped sail
    cv.rect(cx - 1, 6, 3, 52, wood[1]);
    cv.rect(cx - 1, 6, 1, 52, wood[3]);
    cv.rect(34, 18, 90, 3, wood[0]);
    for i in 0..22 {
        let c = if i % 2 == 0 { [186, 52, 44] } else { [236, 226, 196] };
        cv.rect(38 + i * 4, 21, 4, 16, c);
        cv.rect(38 + i * 4, 35, 4, 2, shade(c, 0.78));
    }
    finish(cv, cx, by)
}

fn runestone(seed: u32) -> Sprite {
    let mut cv = Cv::new(30, 52);
    let pal = ramp([128, 130, 136]);
    cv.blob(15.0, 26.0, 9.0, 21.0, &pal, seed, 0.06);
    cv.rect(8, 40, 14, 6, pal[1]);
    for i in 0..5 {
        let y = 14 + i * 6;
        cv.line(12, y, 12, y + 3, [170, 48, 44]);
        cv.line(12, y + 1, 17, y - 1 + (i % 2) * 3, [170, 48, 44]);
        cv.line(17, y, 17, y + 3, [170, 48, 44]);
    }
    finish(cv, 15, 46)
}

fn barrel() -> Sprite {
    let mut cv = Cv::new(20, 24);
    let w = ramp([128, 84, 48]);
    cv.blob(10.0, 12.0, 7.0, 9.0, &w, 3, 0.02);
    cv.rect(3, 7, 14, 1, [80, 80, 88]);
    cv.rect(3, 16, 14, 1, [80, 80, 88]);
    finish(cv, 10, 20)
}

// ---------------------------------------------------------------------------------------------------------------
// egypt
// ---------------------------------------------------------------------------------------------------------------

fn pyramid(w: i32, h: i32, seed: u32) -> Sprite {
    let mut cv = Cv::new(w + 8, h + 12);
    let pal = ramp([218, 184, 120]);
    let (cx, base) = (w / 2 + 4, h + 6);
    let course = (h / 22).max(4);
    for y in 0..h {
        let c = y / course;
        // the outline steps in at every course
        let hw = ((c + 1) * course) as f32 / h as f32 * (w as f32 / 2.0);
        let hw = hw.min(w as f32 / 2.0);
        for x in (cx as f32 - hw).round() as i32..(cx as f32 + hw).round() as i32 {
            let left = x < cx;
            let seam = (x - cx).abs();
            let bw = 12;
            let joint = (x + (c % 2) * 6) % bw == 0;
            let mut t = if left { 3 } else { 1 };
            if y % course == course - 1 || (joint && rnd(x, c, seed) < 0.55) {
                t = if left { 2 } else { 0 };
            } else if y % course == 0 && left {
                t = 3;
            }
            if seam < 1 {
                t = 2;
            }
            cv.set(x, 6 + y, pal[t]);
        }
    }
    // gold capstone
    for y in 0..course {
        let hw = (y as f32 + 1.0) / h as f32 * (w as f32 / 2.0) + 1.0;
        for x in (cx as f32 - hw) as i32..(cx as f32 + hw) as i32 {
            cv.set(x, 6 + y, if x < cx { [250, 220, 110] } else { [214, 170, 70] });
        }
    }
    // doorway
    let dw = (w / 24).max(3);
    cv.rect(cx - dw, base - 6 - (h / 8).max(7), dw * 2, (h / 8).max(7), [48, 36, 34]);
    finish(cv, cx, base)
}

fn obelisk() -> Sprite {
    let mut cv = Cv::new(30, 100);
    let pal = ramp([200, 168, 116]);
    for y in 0..82 {
        let hw = 7.0 - y as f32 * 0.02 + 0.0;
        let hw = if y < 4 { 3.0 + y as f32 } else { hw };
        for x in (15.0 - hw) as i32..(15.0 + hw) as i32 {
            cv.set(
                x,
                10 + y,
                pal[if (x as f32) < 15.0 - hw * 0.2 {
                    3
                } else if (x as f32) < 15.0 + hw * 0.5 {
                    2
                } else {
                    1
                }],
            );
        }
    }
    for y in 0..5 {
        for x in (15 - y)..(15 + y) {
            cv.set(x, 5 + y, [250, 222, 120]);
        }
    }
    cv.rect(7, 90, 16, 5, pal[1]);
    cv.rect(7, 90, 16, 1, pal[3]);
    for i in 0..7 {
        cv.set(12 + (i % 2) * 4, 20 + i * 8, pal[0]);
        cv.set(13 + (i % 2) * 4, 21 + i * 8, pal[0]);
    }
    finish(cv, 15, 95)
}

fn mudhut() -> Sprite {
    let mut cv = Cv::new(76, 60);
    let pal = ramp([206, 170, 118]);
    cv.rect(6, 22, 64, 32, pal[2]);
    cv.rect(6, 22, 64, 3, pal[3]);
    cv.rect(66, 22, 4, 32, pal[1]);
    cv.rect(6, 50, 64, 4, pal[1]);
    for i in 0..30 {
        cv.set(
            8 + (rnd(i, 1, 4) * 56.0) as i32,
            26 + (rnd(i, 2, 4) * 22.0) as i32,
            pal[if i % 2 == 0 { 1 } else { 3 }],
        );
    }
    // flat roof with reed bundles and a dark doorway and window
    cv.rect(2, 16, 72, 7, [168, 130, 84]);
    cv.rect(2, 16, 72, 1, [196, 160, 108]);
    for x in (4..72).step_by(4) {
        cv.rect(x, 12, 2, 5, [150, 126, 70]);
    }
    cv.rect(30, 32, 14, 22, [44, 32, 30]);
    cv.rect(52, 30, 8, 8, [44, 32, 30]);
    cv.rect(12, 30, 8, 8, [44, 32, 30]);
    finish(cv, 38, 54)
}

// ---------------------------------------------------------------------------------------------------------------
// rome and greece
// ---------------------------------------------------------------------------------------------------------------

/// A fluted column from a base at `y1` up to a capital at `y0`.
fn column_at(cv: &mut Cv, cx: i32, y0: i32, y1: i32, w: i32, pal: &[Rgb; 4], capital: bool) {
    let x0 = cx - w / 2;
    for y in y0..y1 {
        for x in x0..x0 + w {
            let u = (x - x0) as f32 / w as f32;
            let flute = (x - x0) % 3 == 2;
            let t: usize = if u < 0.3 {
                3
            } else if u < 0.62 {
                2
            } else if u < 0.85 {
                1
            } else {
                0
            };
            cv.set(x, y, pal[if flute { t.saturating_sub(1) } else { t }]);
        }
    }
    cv.rect(x0 - 2, y1 - 3, w + 4, 3, pal[2]);
    cv.rect(x0 - 2, y1 - 3, w + 4, 1, pal[3]);
    if capital {
        cv.rect(x0 - 2, y0, w + 4, 3, pal[2]);
        cv.rect(x0 - 3, y0 - 2, w + 6, 2, pal[3]);
        cv.rect(x0 - 3, y0, w + 6, 1, pal[3]);
        cv.rect(x0 - 2, y0 + 2, w + 4, 1, pal[1]);
    }
}

fn column(broken: bool, col: [u8; 3]) -> Sprite {
    let mut cv = Cv::new(30, 74);
    let pal = ramp(col);
    if broken {
        column_at(&mut cv, 15, 40, 66, 10, &pal, false);
        // jagged top
        for x in 10..20 {
            let j = (rnd(x, 1, 2) * 4.0) as i32;
            for y in 36..36 + j {
                cv.clear(x, y);
            }
        }
        cv.rect(2, 62, 14, 3, pal[1]);
    } else {
        column_at(&mut cv, 15, 10, 66, 10, &pal, true);
    }
    finish(cv, 15, 66)
}

fn temple(seed: u32) -> Sprite {
    let w = 200;
    let mut cv = Cv::new(w + 8, 132);
    let pal = ramp([232, 228, 214]);
    let dark = [66, 64, 76];
    let base = 124;
    // three steps
    for s in 0..3 {
        cv.bevel(4 + s * 5, base - 8 - s * 5 + 3, w - s * 10, 6, &pal);
        cv.rect(4 + s * 5, base - 3 - s * 5 + 1, w - s * 10, 1, pal[1]);
    }
    let ytop = base - 18;
    // dark cella wall behind the columns
    cv.rect(24, 40, w - 40, ytop - 40, dark);
    cv.rect(24, 40, w - 40, 2, shade(dark, 1.4));
    // columns
    let n = 8;
    for i in 0..n {
        let x = 22 + i * ((w - 36) / (n - 1));
        column_at(&mut cv, x, 40, ytop, 10, &pal, true);
    }
    // entablature: architrave, frieze with triglyphs, cornice
    cv.bevel(10, 28, w - 12, 8, &pal);
    cv.rect(10, 36, w - 12, 8, pal[2]);
    for i in 0..22 {
        let x = 14 + i * 8;
        cv.rect(x, 37, 3, 6, pal[1]);
        cv.rect(x, 37, 1, 6, pal[0]);
    }
    cv.rect(10, 28, w - 12, 1, pal[3]);
    // pediment
    let mid = w as f32 / 2.0 + 4.0;
    cv.poly(&[(6.0, 28.0), (mid, 2.0), (w as f32 + 2.0, 28.0)], pal[2]);
    cv.poly(&[(22.0, 25.0), (mid, 8.0), (w as f32 - 14.0, 25.0)], [172, 168, 160]);
    for i in 0..14 {
        cv.set(60 + (rnd(i, 1, seed) * 90.0) as i32, 18 + (rnd(i, 2, seed) * 6.0) as i32, [150, 146, 140]);
    }
    cv.line(6, 28, mid as i32, 2, pal[3]);
    finish(cv, w / 2 + 4, base)
}

fn villa() -> Sprite {
    let mut cv = Cv::new(130, 104);
    let wall = ramp([226, 206, 160]);
    let tile = ramp([196, 92, 60]);
    cv.rect(10, 44, 110, 50, wall[2]);
    cv.rect(10, 44, 110, 3, wall[3]);
    cv.rect(114, 44, 6, 50, wall[1]);
    cv.rect(10, 90, 110, 4, wall[1]);
    // terracotta roof
    cv.poly_with(&[(2.0, 48.0), (22.0, 14.0), (108.0, 14.0), (128.0, 48.0)], |x, y| {
        let row = (y - 14) / 4;
        let off = if row % 2 == 0 { 0 } else { 3 };
        if (y - 14) % 4 == 3 {
            tile[0]
        } else if (x + off) % 6 == 0 {
            tile[1]
        } else if (x + y) % 11 == 0 {
            tile[3]
        } else {
            tile[2]
        }
    });
    cv.rect(18, 12, 94, 3, tile[3]);
    // arched door and windows, a small column porch
    cv.rect(54, 62, 22, 32, [46, 34, 34]);
    cv.ell(65.0, 62.0, 11.0, 9.0, [46, 34, 34]);
    for x in [24, 90] {
        cv.rect(x, 58, 14, 18, [46, 34, 34]);
        cv.rect(x, 58, 14, 2, wall[3]);
        cv.rect(x - 1, 76, 16, 3, wall[3]);
    }
    cv.rect(48, 56, 3, 38, wall[3]);
    cv.rect(79, 56, 3, 38, wall[1]);
    finish(cv, 65, 96)
}

fn colosseum(w: i32) -> Sprite {
    let mut cv = Cv::new(w + 8, 130);
    let pal = ramp([210, 188, 146]);
    let dark = [58, 46, 44];
    let base = 124;
    // tiers: arcades with arched openings, an attic above
    let tiers = [(82, 40), (46, 36)];
    cv.rect(4, 30, w, base - 30, pal[2]);
    cv.rect(4, 30, w, 3, pal[3]);
    for (ty, th) in tiers {
        let n = w / 28;
        for i in 0..n {
            let x = 8 + i * 28;
            // pier
            cv.rect(x, ty, 8, th, pal[3]);
            cv.rect(x + 6, ty, 2, th, pal[1]);
            // arch opening
            cv.rect(x + 8, ty + 8, 16, th - 8, dark);
            cv.ell((x + 16) as f32, (ty + 9) as f32, 8.0, 7.0, dark);
            cv.rect(x + 8, ty + th - 2, 16, 2, [30, 24, 26]);
        }
        cv.rect(4, ty - 3, w, 3, pal[1]);
        cv.rect(4, ty - 3, w, 1, pal[3]);
    }
    // top attic with square windows
    for i in 0..(w / 14) {
        cv.rect(8 + i * 14, 36, 6, 6, dark);
    }
    // weathered stone blocks
    for i in 0..(w * 3) {
        let (x, y) = (4 + (rnd(i, 1, 6) * w as f32) as i32, 30 + (rnd(i, 2, 6) * 90.0) as i32);
        if cv.get(x, y) == Some(pal[2]) {
            cv.set(x, y, pal[if i % 3 == 0 { 1 } else { 3 }]);
        }
    }
    // ragged ruined top on the right
    for x in (w - 80)..w {
        let cut = ((x - (w - 80)) as f32 / 80.0 * 26.0) as i32 + (rnd(x, 1, 8) * 6.0) as i32;
        for y in 26..26 + cut {
            if y < base - 8 {
                cv.clear(x + 4, y);
            }
        }
    }
    finish(cv, w / 2 + 4, base)
}

fn fountain() -> Sprite {
    let mut cv = Cv::new(64, 56);
    let stone = ramp([200, 198, 190]);
    let water = ramp([92, 160, 214]);
    cv.ell(32.0, 40.0, 28.0, 12.0, stone[1]);
    cv.ell(32.0, 38.0, 28.0, 11.0, stone[3]);
    cv.ell(32.0, 38.0, 24.0, 9.0, water[2]);
    cv.ell(30.0, 37.0, 14.0, 5.0, water[3]);
    for i in 0..8 {
        cv.set(14 + i * 5, 36 + (i % 3), water[0]);
    }
    cv.rect(29, 16, 6, 22, stone[2]);
    cv.rect(29, 16, 2, 22, stone[3]);
    cv.ell(32.0, 18.0, 8.0, 3.0, stone[3]);
    cv.rect(31, 6, 2, 10, water[3]);
    for (dx, dy) in [(-5, 8), (5, 8), (-8, 14), (8, 14)] {
        cv.set(32 + dx, 6 + dy, water[3]);
    }
    finish(cv, 32, 50)
}

fn statue(seed: u32) -> Sprite {
    let mut cv = Cv::new(36, 70);
    let pal = ramp([218, 216, 206]);
    cv.bevel(8, 52, 20, 14, &pal);
    cv.bevel(5, 62, 26, 6, &pal);
    // a robed figure
    cv.blob(18.0, 30.0, 7.0, 18.0, &pal, seed, 0.05);
    cv.ell(18.0, 10.0, 4.5, 5.0, pal[3]);
    cv.thick(25.0, 24.0, 29.0, 10.0, 2.0, 2.0, pal[2]);
    cv.rect(27, 6, 2, 8, [150, 120, 70]);
    finish(cv, 18, 66)
}

fn amphora(col: [u8; 3]) -> Sprite {
    let mut cv = Cv::new(22, 30);
    let pal = ramp(col);
    cv.blob(11.0, 18.0, 7.0, 9.0, &pal, 4, 0.03);
    cv.rect(8, 6, 6, 6, pal[2]);
    cv.rect(8, 6, 6, 1, pal[3]);
    cv.thick(7.0, 8.0, 4.0, 14.0, 1.5, 1.5, pal[1]);
    cv.thick(15.0, 8.0, 18.0, 14.0, 1.5, 1.5, pal[1]);
    cv.rect(5, 15, 12, 1, pal[0]);
    finish(cv, 11, 26)
}

// ---------------------------------------------------------------------------------------------------------------
// japan
// ---------------------------------------------------------------------------------------------------------------

fn torii() -> Sprite {
    let mut cv = Cv::new(100, 96);
    let red = ramp([196, 48, 38]);
    // pillars
    for x in [20, 70] {
        for y in 22..88 {
            for xx in x..x + 9 {
                let u = xx - x;
                cv.set(
                    xx,
                    y,
                    red[if u < 2 {
                        3
                    } else if u < 6 {
                        2
                    } else {
                        1
                    }],
                );
            }
        }
        cv.rect(x - 1, 84, 11, 6, [34, 30, 34]);
    }
    // lower beam (nuki) and the curved top beam (kasagi)
    cv.rect(14, 38, 72, 6, red[2]);
    cv.rect(14, 38, 72, 1, red[3]);
    cv.rect(14, 43, 72, 1, red[1]);
    cv.rect(30, 26, 40, 10, red[1]);
    for x in 4..96 {
        let k = (x as f32 - 50.0) / 46.0;
        let lift = (k * k * 7.0) as i32;
        cv.rect(x, 18 - lift, 1, 8, red[2]);
        cv.set(x, 18 - lift, red[3]);
        cv.set(x, 25 - lift, red[1]);
        cv.set(x, 17 - lift, [28, 26, 30]);
    }
    cv.rect(4, 16, 92, 0, red[0]);
    finish(cv, 50, 90)
}

fn pagoda() -> Sprite {
    let mut cv = Cv::new(96, 150);
    let wall = ramp([196, 60, 44]);
    let roof = ramp([88, 92, 104]);
    let wood = ramp([92, 62, 44]);
    let base = 142;
    // stone base
    cv.rect(10, base - 10, 76, 10, [150, 148, 144]);
    cv.rect(10, base - 10, 76, 2, [190, 188, 182]);
    let mut y = base - 10;
    for (i, w) in [64, 52, 40].iter().enumerate() {
        let x0 = 48 - w / 2;
        cv.rect(x0, y - 26, *w, 26, wall[2]);
        cv.rect(x0, y - 26, *w, 2, wall[3]);
        cv.rect(x0 + w - 4, y - 26, 4, 26, wall[1]);
        for k in 1..4 {
            cv.rect(x0 + k * w / 4 - 1, y - 24, 3, 22, wood[1]);
        }
        cv.rect(x0 + w / 2 - 5, y - 18, 10, 14, [40, 28, 26]);
        // sweeping roof with upturned corners
        let rw = w + 20;
        let rx = 48 - rw / 2;
        for x in 0..rw {
            let k = (x as f32 - rw as f32 / 2.0) / (rw as f32 / 2.0);
            let lift = (k * k * 6.0) as i32;
            for yy in 0..9 {
                let t = if yy < 2 {
                    3
                } else if yy < 6 {
                    2
                } else {
                    1
                };
                cv.set(rx + x, y - 34 - lift + yy, roof[t]);
            }
            cv.set(rx + x, y - 25 - lift, roof[0]);
        }
        y -= 34;
        let _ = i;
    }
    // finial
    cv.rect(47, y - 22, 2, 24, wood[1]);
    for i in 0..4 {
        cv.rect(44, y - 20 + i * 4, 8, 1, [210, 178, 80]);
    }
    cv.ell(48.0, (y - 24) as f32, 2.0, 2.0, [230, 196, 90]);
    finish(cv, 48, base)
}

fn lantern() -> Sprite {
    let mut cv = Cv::new(30, 50);
    let st = ramp([158, 156, 150]);
    cv.rect(11, 38, 8, 8, st[1]);
    cv.rect(13, 22, 4, 16, st[2]);
    cv.bevel(7, 12, 16, 10, &st);
    cv.rect(10, 15, 10, 5, [255, 220, 130]);
    cv.rect(10, 15, 10, 1, [255, 244, 190]);
    cv.poly(&[(3.0, 12.0), (15.0, 3.0), (27.0, 12.0)], st[2]);
    cv.poly(&[(5.0, 12.0), (15.0, 5.0), (15.0, 12.0)], st[3]);
    cv.rect(13, 1, 4, 3, st[3]);
    cv.rect(8, 44, 14, 3, st[1]);
    finish(cv, 15, 46)
}

// ---------------------------------------------------------------------------------------------------------------
// himalayas
// ---------------------------------------------------------------------------------------------------------------

fn stupa() -> Sprite {
    let mut cv = Cv::new(84, 112);
    let white = ramp([240, 238, 232]);
    let gold = ramp([226, 184, 70]);
    let base = 104;
    // stepped plinth
    for (i, w) in [64, 54, 44].iter().enumerate() {
        let y = base - 8 - i as i32 * 7;
        cv.bevel(42 - w / 2, y, *w, 8, &white);
    }
    // dome
    cv.blob(42.0, 64.0, 24.0, 22.0, &white, 8, 0.0);
    for y in 0..60 {
        for x in 0..84 {
            if cv.opaque(x, y) && y > 66 && y < 70 {
                cv.set(x, y, white[1]);
            }
        }
    }
    cv.rect(38, 38, 8, 7, gold[2]);
    // harmika with painted eyes, then the thirteen rings of the spire
    cv.bevel(32, 28, 20, 12, &gold);
    cv.rect(35, 32, 3, 2, [30, 40, 120]);
    cv.rect(46, 32, 3, 2, [30, 40, 120]);
    cv.poly(&[(36.0, 28.0), (42.0, 6.0), (48.0, 28.0)], gold[2]);
    cv.poly(&[(38.0, 28.0), (42.0, 10.0), (42.0, 28.0)], gold[3]);
    for i in 0..5 {
        cv.rect(37 + i / 2, 12 + i * 3, 10 - i, 1, gold[0]);
    }
    cv.ell(42.0, 5.0, 2.5, 2.5, [250, 232, 120]);
    // a red door on the plinth
    cv.rect(38, base - 6, 8, 6, [150, 40, 36]);
    finish(cv, 42, base)
}

fn flags() -> Sprite {
    let mut cv = Cv::new(140, 74);
    let pole = ramp([124, 88, 56]);
    for x in [10, 126] {
        cv.rect(x, 8, 3, 62, pole[2]);
        cv.rect(x, 8, 1, 62, pole[3]);
    }
    // the sagging string; the cloth is drawn by `ambient::flutter` so that it can move
    for i in 0..110 {
        let k = i as f32 / 109.0;
        let x = 12.0 + k * 116.0;
        let y = 12.0 + 10.0 * (1.0 - (k * 2.0 - 1.0).powi(2));
        cv.set(x as i32, y as i32 - 1, [70, 56, 48]);
    }
    finish(cv, 70, 70)
}

fn mani() -> Sprite {
    let mut cv = Cv::new(108, 36);
    let pal = ramp([156, 152, 144]);
    blocks(&mut cv, 4, 6, 100, 22, 7, 14, &pal, 12);
    cv.rect(4, 4, 100, 3, pal[3]);
    for i in 0..9 {
        let x = 8 + i * 11;
        cv.rect(x, 12, 6, 4, [220, 214, 200]);
        cv.set(x + 2, 13, [170, 50, 44]);
        cv.set(x + 3, 14, [50, 80, 160]);
    }
    finish(cv, 54, 30)
}

// ---------------------------------------------------------------------------------------------------------------
// maya
// ---------------------------------------------------------------------------------------------------------------

fn maya_pyramid() -> Sprite {
    let mut cv = Cv::new(250, 190);
    let pal = ramp([178, 174, 150]);
    let moss = ramp([88, 128, 66]);
    let base = 182;
    let tiers = 8;
    let (th, inset) = (15, 11);
    for t in 0..tiers {
        let w = 232 - t * inset * 2;
        let y = base - (t + 1) * th;
        let x0 = 125 - w / 2;
        for yy in 0..th {
            for xx in 0..w {
                let u = xx as f32 / w as f32;
                let mut c = if u < 0.5 { pal[3] } else { pal[1] };
                if yy == 0 {
                    c = pal[3];
                } else if yy >= th - 2 {
                    c = pal[0];
                } else if (xx + t * 5) % 16 == 0 {
                    c = if u < 0.5 { pal[2] } else { pal[0] };
                } else if u < 0.5 && yy < th / 2 {
                    c = pal[2];
                }
                // moss creeping up from below and along the corners
                let m = rnd(xx, yy + t * 20, 3);
                if m < 0.14 && yy > 4 {
                    c = moss[if u < 0.5 { 2 } else { 1 }];
                }
                cv.set(x0 + xx, y + yy, c);
            }
        }
    }
    // central stair
    let sx = 125 - 14;
    for y in 0..(tiers * th) {
        for x in 0..28 {
            let step = y % 5 == 0;
            let yy = base - 1 - y;
            cv.set(sx + x, yy, if step { pal[3] } else { pal[1] });
        }
        cv.set(sx, base - 1 - y, pal[0]);
        cv.set(sx + 27, base - 1 - y, pal[0]);
    }
    // the temple on the top
    let ty = base - tiers * th;
    cv.bevel(125 - 24, ty - 28, 48, 28, &pal);
    cv.rect(125 - 8, ty - 22, 16, 22, [36, 30, 30]);
    cv.bevel(125 - 28, ty - 34, 56, 8, &pal);
    // roof comb
    cv.bevel(125 - 16, ty - 52, 32, 18, &pal);
    for i in 0..4 {
        cv.rect(125 - 12 + i * 7, ty - 48, 4, 8, pal[0]);
    }
    finish(cv, 125, base)
}

fn stela(seed: u32) -> Sprite {
    let mut cv = Cv::new(34, 70);
    let pal = ramp([172, 168, 146]);
    cv.bevel(8, 6, 18, 56, &pal);
    cv.rect(4, 58, 26, 6, pal[1]);
    cv.rect(4, 58, 26, 1, pal[3]);
    // a carved face and glyph blocks
    cv.rect(12, 12, 10, 12, pal[1]);
    cv.rect(14, 15, 2, 2, pal[0]);
    cv.rect(18, 15, 2, 2, pal[0]);
    cv.rect(14, 20, 6, 1, pal[0]);
    for i in 0..4 {
        let (x, y) = (12 + (i % 2) * 6, 28 + (i / 2) * 7);
        cv.rect(x, y, 5, 5, pal[0]);
        cv.set(x + 1 + (hash(i, 1, seed) % 3) as i32, y + 1, pal[3]);
    }
    cv.blob(13.0, 7.0, 6.0, 2.5, &ramp([88, 128, 66]), seed, 0.1);
    finish(cv, 17, 62)
}

fn jungle(seed: u32) -> Sprite {
    let mut cv = Cv::new(116, 120);
    let (cx, base) = (58, 112);
    let bk = ramp([108, 86, 62]);
    // a tall trunk with buttress roots
    trunk(&mut cv, cx, 56, base - 6, 12, &bk);
    for s in [-1.0f32, 1.0] {
        cv.thick(
            cx as f32 + s * 3.0,
            base as f32 - 22.0,
            cx as f32 + s * 14.0,
            base as f32,
            4.0,
            5.0,
            bk[if s < 0.0 { 3 } else { 1 }],
        );
    }
    let pal = ramp([62, 148, 62]);
    for (i, (dx, dy, rx, ry)) in [
        (-30.0, 14.0, 22.0, 16.0),
        (30.0, 14.0, 22.0, 16.0),
        (0.0, -10.0, 28.0, 20.0),
        (-18.0, -2.0, 24.0, 18.0),
        (18.0, -2.0, 24.0, 18.0),
        (0.0, 8.0, 30.0, 17.0),
    ]
    .iter()
    .enumerate()
    {
        cv.blob(cx as f32 + dx, 42.0 + dy, *rx, *ry, &pal, seed + i as u32 * 5, 0.14);
    }
    cv.leaves(cx as f32, 42.0, 48.0, 28.0, &pal, 110, seed);
    // a few yellow-green highlights and hanging vines
    for i in 0..18 {
        let (x, y) = (22 + (rnd(i, 1, seed) * 72.0) as i32, 22 + (rnd(i, 2, seed) * 40.0) as i32);
        if cv.opaque(x, y) {
            cv.rect(x, y, 2, 1, [150, 200, 84]);
        }
    }
    for i in 0..5 {
        let x = 30 + i * 14 + (rnd(i, 3, seed) * 6.0) as i32;
        let len = 14 + (rnd(i, 4, seed) * 22.0) as i32;
        for y in 0..len {
            cv.set(x + ((y as f32 * 0.4).sin() * 1.5) as i32, 58 + y, pal[if y % 3 == 0 { 3 } else { 1 }]);
        }
    }
    finish(cv, cx, base)
}

// ---------------------------------------------------------------------------------------------------------------
// celts and more vikings
// ---------------------------------------------------------------------------------------------------------------

fn lichen(cv: &mut Cv, seed: u32, n: i32) {
    for i in 0..n {
        let (x, y) = ((rnd(i, 1, seed) * cv.w as f32) as i32, (rnd(i, 2, seed) * cv.h as f32) as i32);
        if cv.opaque(x, y) {
            cv.set(x, y, [150, 168, 96]);
            if i % 2 == 0 {
                cv.set(x + 1, y, [118, 142, 78]);
            }
        }
    }
}

fn standing_stone(seed: u32) -> Sprite {
    let mut cv = Cv::new(30, 64);
    let pal = ramp([122, 126, 122]);
    let h = 22.0 + rnd(1, 1, seed) * 6.0;
    cv.blob(15.0, 56.0 - h, 8.5, h, &pal, seed, 0.07);
    cv.rect(7, 52, 16, 4, pal[1]);
    lichen(&mut cv, seed, 26);
    finish(cv, 15, 57)
}

fn trilithon(seed: u32) -> Sprite {
    let mut cv = Cv::new(64, 66);
    let pal = ramp([126, 128, 124]);
    for x in [8, 42] {
        cv.bevel(x, 18, 14, 42, &pal);
        for i in 0..18 {
            cv.set(
                x + 1 + (rnd(i, 1, seed + x as u32) * 12.0) as i32,
                20 + (rnd(i, 2, seed) * 38.0) as i32,
                pal[if i % 2 == 0 { 1 } else { 3 }],
            );
        }
    }
    cv.bevel(2, 6, 60, 15, &pal);
    cv.rect(2, 19, 60, 2, pal[0]);
    lichen(&mut cv, seed + 5, 40);
    finish(cv, 32, 60)
}

fn barrow() -> Sprite {
    let mut cv = Cv::new(104, 64);
    let g = ramp([74, 122, 66]);
    let st = ramp([128, 128, 124]);
    cv.blob(52.0, 38.0, 46.0, 25.0, &g, 3, 0.05);
    for i in 0..46 {
        let (x, y) = (14 + (rnd(i, 1, 4) * 76.0) as i32, 22 + (rnd(i, 2, 4) * 26.0) as i32);
        if cv.opaque(x, y) {
            cv.set(x, y, g[3]);
            cv.set(x, y - 1, g[3]);
        }
    }
    // a stone doorway into the mound
    cv.bevel(40, 40, 7, 18, &st);
    cv.bevel(57, 40, 7, 18, &st);
    cv.rect(47, 44, 10, 14, [24, 22, 28]);
    cv.bevel(37, 34, 30, 8, &st);
    finish(cv, 52, 58)
}

fn roundhouse() -> Sprite {
    let mut cv = Cv::new(92, 86);
    let wall = ramp([196, 172, 128]);
    let thatch = ramp([190, 150, 72]);
    cv.rect(16, 46, 60, 30, wall[2]);
    for x in (16..76).step_by(5) {
        cv.rect(x, 46, 1, 30, wall[1]);
    }
    cv.rect(16, 46, 60, 2, wall[3]);
    cv.rect(16, 72, 60, 4, wall[0]);
    cv.poly_with(&[(4.0, 50.0), (46.0, 4.0), (88.0, 50.0)], |x, y| {
        let row = (y - 4) / 4;
        let off = if row % 2 == 0 { 0 } else { 3 };
        if (y - 4) % 4 == 3 {
            thatch[0]
        } else if (x + off + y / 2) % 7 == 0 {
            thatch[1]
        } else if x < 40 && (x + y) % 9 == 0 {
            thatch[3]
        } else if x < 46 {
            thatch[2]
        } else {
            thatch[1]
        }
    });
    cv.rect(40, 4, 12, 3, thatch[3]);
    cv.rect(38, 56, 16, 20, [48, 34, 28]);
    cv.rect(36, 54, 20, 3, wall[0]);
    cv.rect(36, 54, 3, 22, wall[0]);
    cv.rect(53, 54, 3, 22, wall[0]);
    finish(cv, 46, 78)
}

fn cauldron() -> Sprite {
    let mut cv = Cv::new(44, 48);
    let wood = ramp([112, 82, 52]);
    let iron = ramp([64, 66, 78]);
    cv.rect(10, 28, 24, 16, wood[2]);
    cv.rect(10, 28, 7, 16, wood[3]);
    cv.rect(28, 28, 6, 16, wood[1]);
    cv.ell(22.0, 28.0, 12.0, 3.5, wood[3]);
    cv.blob(22.0, 20.0, 12.0, 11.0, &iron, 5, 0.02);
    cv.ell(22.0, 12.0, 11.0, 3.4, [18, 18, 26]);
    cv.ell(22.0, 12.0, 9.0, 2.4, [232, 190, 70]);
    for i in 0..5 {
        cv.set(16 + i * 3, 11 + (i % 2), [255, 240, 150]);
    }
    finish(cv, 22, 44)
}

fn currach() -> Sprite {
    let mut cv = Cv::new(84, 48);
    let hide = ramp([112, 78, 50]);
    let hull: Vec<(f32, f32)> = vec![
        (4.0, 22.0),
        (14.0, 34.0),
        (42.0, 40.0),
        (70.0, 34.0),
        (80.0, 20.0),
        (60.0, 28.0),
        (40.0, 30.0),
        (22.0, 28.0),
    ];
    cv.poly_with(&hull, |_, y| {
        if y < 28 {
            hide[3]
        } else if y < 35 {
            hide[2]
        } else {
            hide[1]
        }
    });
    // wicker ribs showing along the rim, and a lashed rail
    for x in (10..76).step_by(5) {
        cv.line(x, 22, x + 1, 30, hide[0]);
    }
    cv.line(5, 21, 79, 19, hide[3]);
    cv.line(6, 22, 78, 20, hide[0]);
    // two oars resting across the boat
    cv.thick(22.0, 14.0, 34.0, 34.0, 2.0, 2.0, [150, 112, 70]);
    cv.thick(54.0, 14.0, 44.0, 34.0, 2.0, 2.0, [150, 112, 70]);
    cv.ell(22.0, 13.0, 2.5, 3.5, [176, 134, 86]);
    cv.ell(54.0, 13.0, 2.5, 3.5, [176, 134, 86]);
    finish(cv, 42, 34)
}

fn feast_table() -> Sprite {
    let mut cv = Cv::new(108, 44);
    let wood = ramp([124, 86, 52]);
    // benches front and back, the table between
    cv.bevel(6, 8, 96, 6, &wood);
    cv.bevel(6, 34, 96, 6, &wood);
    cv.bevel(4, 14, 100, 18, &wood);
    cv.rect(4, 30, 100, 3, wood[0]);
    for x in (6..104).step_by(10) {
        cv.rect(x, 15, 1, 15, wood[1]);
    }
    // food and horns: a boar, bread, apples and drinking horns
    cv.ell(30.0, 21.0, 8.0, 4.0, [150, 88, 52]);
    cv.ell(30.0, 20.0, 5.0, 2.0, [190, 120, 66]);
    cv.rect(52, 19, 9, 5, [214, 176, 108]);
    for (x, c) in [(68, [180, 40, 36]), (72, [180, 40, 36]), (76, [210, 70, 40])] {
        cv.ell(x as f32, 22.0, 2.0, 2.0, c);
    }
    for x in [16, 44, 86, 96] {
        cv.rect(x, 18, 3, 4, [236, 220, 170]);
        cv.set(x, 18, [255, 250, 220]);
    }
    finish(cv, 54, 40)
}

fn smithy() -> Sprite {
    let mut cv = Cv::new(136, 112);
    let wood = ramp([108, 76, 48]);
    let stone = ramp([128, 124, 120]);
    let roof = ramp([84, 70, 60]);
    // stone chimney on the right
    cv.bevel(94, 10, 24, 86, &stone);
    blocks(&mut cv, 95, 12, 22, 82, 7, 10, &stone, 3);
    cv.rect(92, 6, 28, 6, stone[3]);
    cv.rect(98, 4, 16, 3, [28, 24, 26]);
    // timber walls, open at the front to show the forge
    cv.rect(10, 52, 90, 44, wood[2]);
    for x in (10..100).step_by(6) {
        cv.rect(x, 52, 1, 44, wood[1]);
    }
    cv.rect(24, 60, 50, 36, [34, 24, 22]);
    cv.rect(24, 60, 50, 2, wood[0]);
    // glowing coals and an anvil
    cv.rect(32, 82, 22, 8, [214, 86, 32]);
    cv.rect(34, 80, 18, 3, [250, 160, 60]);
    cv.rect(36, 78, 10, 2, [255, 220, 120]);
    cv.rect(58, 80, 12, 4, [70, 72, 84]);
    cv.rect(60, 78, 8, 3, [96, 98, 110]);
    cv.rect(62, 84, 4, 8, [62, 62, 72]);
    // low roof with a heavy overhang
    cv.poly_with(&[(2.0, 56.0), (22.0, 28.0), (96.0, 28.0), (104.0, 56.0)], |x, y| {
        let row = (y - 28) / 4;
        let off = if row % 2 == 0 { 0 } else { 3 };
        if (y - 28) % 4 == 3 {
            roof[0]
        } else if (x + off) % 6 == 5 {
            roof[1]
        } else {
            roof[2]
        }
    });
    cv.rect(2, 54, 102, 3, roof[0]);
    cv.rect(20, 26, 78, 3, wood[0]);
    // tools hanging from the wall
    cv.line(16, 62, 16, 76, [150, 150, 162]);
    cv.rect(14, 76, 5, 2, [150, 150, 162]);
    finish(cv, 58, 100)
}

fn hull_on_slip() -> Sprite {
    let mut cv = Cv::new(176, 88);
    let wood = ramp([132, 90, 52]);
    let (x0, x1, base) = (14, 162, 68);
    // timber stocks and props holding it up
    for x in (24..156).step_by(22) {
        cv.rect(x, base - 8, 5, 16, [88, 62, 40]);
    }
    cv.rect(x0 - 4, base + 6, x1 - x0 + 8, 5, [88, 62, 40]);
    // the keel and planks along the lower hull; open ribs above
    let keel: Vec<(f32, f32)> = vec![
        (x0 as f32, 34.0),
        (36.0, 56.0),
        (70.0, base as f32),
        (110.0, base as f32),
        (142.0, 56.0),
        (x1 as f32, 34.0),
        (140.0, 44.0),
        (110.0, 52.0),
        (70.0, 52.0),
        (38.0, 44.0),
    ];
    cv.poly_with(&keel, |_, y| {
        if y < 48 {
            wood[3]
        } else if (y / 3) % 2 == 0 {
            wood[2]
        } else {
            wood[1]
        }
    });
    for x in (30..150).step_by(9) {
        let t = (x as f32 - 88.0) / 60.0;
        let top = 30.0 + t * t * 6.0;
        cv.line(x, top as i32, x, 50, wood[1]);
        cv.line(x + 1, top as i32, x + 1, 50, wood[3]);
    }
    cv.line(x0, 34, x1, 34, wood[3]);
    cv.thick(x0 as f32, 34.0, 8.0, 14.0, 4.0, 3.0, wood[2]);
    cv.thick(x1 as f32, 34.0, 168.0, 14.0, 4.0, 3.0, wood[2]);
    // a few loose planks and a mallet on the ground
    cv.rect(116, base + 8, 22, 3, wood[3]);
    cv.rect(40, base + 9, 18, 3, wood[2]);
    finish(cv, 88, base + 10)
}

fn bonfire() -> Sprite {
    let mut cv = Cv::new(44, 34);
    let st = ramp([128, 124, 120]);
    for i in 0..9 {
        let a = i as f32 / 9.0 * std::f32::consts::TAU;
        cv.blob(22.0 + a.cos() * 14.0, 22.0 + a.sin() * 6.5, 4.4, 3.4, &st, i as u32, 0.08);
    }
    cv.ell(22.0, 22.0, 11.0, 4.5, [26, 22, 24]);
    cv.thick(12.0, 24.0, 32.0, 18.0, 3.0, 3.0, [96, 66, 40]);
    cv.thick(12.0, 18.0, 32.0, 24.0, 3.0, 3.0, [116, 80, 48]);
    finish(cv, 22, 28)
}

// ---------------------------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------------------------
// romans and greeks, more
// ---------------------------------------------------------------------------------------------------------------

/// A long arcade carrying a water channel. The arches are open (transparent), so a hero walking through one
/// is seen behind the piers.
fn aqueduct() -> Sprite {
    let mut cv = Cv::new(324, 112);
    let st = ramp([204, 186, 148]);
    cv.rect(0, 14, 324, 98, st[2]);
    cv.rect(0, 14, 324, 3, st[3]);
    for k in 0..7 {
        cv.rect(k * 52, 14, 12, 98, st[3]);
        cv.rect(k * 52 + 9, 14, 3, 98, st[1]);
    }
    // each arch is cut right out of the wall
    for k in 0..6 {
        let x = k * 52 + 12;
        for y in 54..112 {
            for xx in x..x + 40 {
                cv.clear(xx, y);
            }
        }
        for y in 38..54 {
            let t = (54 - y) as f32 / 16.0;
            let half = (20.0 * (1.0 - t * t).max(0.0).sqrt()) as i32;
            for xx in (x + 20 - half)..(x + 20 + half) {
                cv.clear(xx, y);
            }
        }
        // keystone
        cv.rect(x + 18, 36, 4, 3, st[1]);
    }
    // the stone channel on top with a ribbon of water
    cv.rect(0, 4, 324, 10, st[3]);
    cv.rect(0, 4, 324, 2, st[3]);
    cv.rect(2, 7, 320, 4, [70, 150, 190]);
    cv.rect(2, 7, 320, 1, [150, 210, 236]);
    cv.rect(0, 12, 324, 2, st[0]);
    for i in 0..220 {
        let (x, y) = ((rnd(i, 1, 41) * 324.0) as i32, 17 + (rnd(i, 2, 41) * 36.0) as i32);
        if cv.opaque(x, y) {
            cv.set(x, y, st[if i % 3 == 0 { 1 } else { 3 }]);
        }
    }
    finish(cv, 162, 110)
}

fn lighthouse() -> Sprite {
    let mut cv = Cv::new(60, 150);
    let st = ramp([232, 226, 214]);
    let red = ramp([188, 56, 48]);
    // tapering tower in bands of white and red
    for y in 40..140 {
        let t = (y - 40) as f32 / 100.0;
        let half = 9.0 + t * 8.0;
        let band = ((y - 40) / 16) % 2 == 0;
        for x in (30.0 - half) as i32..(30.0 + half) as i32 {
            let u = (x as f32 - (30.0 - half)) / (half * 2.0);
            let pal = if band { &st } else { &red };
            cv.set(
                x,
                y,
                pal[if u < 0.3 {
                    3
                } else if u < 0.65 {
                    2
                } else {
                    1
                }],
            );
        }
    }
    cv.rect(10, 138, 40, 6, st[1]);
    cv.rect(14, 132, 32, 8, st[2]);
    cv.rect(26, 120, 8, 14, [50, 36, 36]);
    // gallery, lamp room and roof
    cv.rect(16, 34, 28, 4, st[1]);
    cv.rect(18, 20, 24, 14, [250, 226, 140]);
    cv.rect(18, 20, 3, 14, st[0]);
    cv.rect(39, 20, 3, 14, st[0]);
    cv.rect(18, 26, 24, 2, st[0]);
    cv.poly(&[(14.0, 20.0), (30.0, 6.0), (46.0, 20.0)], red[2]);
    cv.rect(29, 2, 2, 5, st[0]);
    finish(cv, 30, 144)
}

fn galley() -> Sprite {
    let mut cv = Cv::new(168, 92);
    let wood = ramp([104, 70, 44]);
    let hull: Vec<(f32, f32)> = vec![
        (10.0, 48.0),
        (30.0, 64.0),
        (70.0, 72.0),
        (112.0, 72.0),
        (148.0, 62.0),
        (162.0, 46.0),
        (130.0, 54.0),
        (80.0, 58.0),
        (40.0, 56.0),
    ];
    cv.poly_with(&hull, |_, y| {
        if y < 58 {
            wood[2]
        } else if (y / 3) % 2 == 0 {
            wood[1]
        } else {
            wood[0]
        }
    });
    cv.rect(26, 52, 120, 3, [196, 156, 70]);
    // a bronze ram at the bow and a curled stern
    cv.thick(10.0, 48.0, 2.0, 54.0, 3.0, 2.0, [196, 140, 60]);
    cv.thick(162.0, 46.0, 164.0, 30.0, 3.0, 2.0, wood[2]);
    cv.thick(164.0, 30.0, 158.0, 24.0, 2.0, 2.0, wood[3]);
    // a row of oars dipping into the water
    for i in 0..9 {
        let x = 36 + i * 12;
        cv.line(x, 56, x - 8, 80, wood[3]);
        cv.line(x + 1, 56, x - 7, 80, wood[2]);
        cv.rect(x - 11, 80, 5, 2, wood[3]);
    }
    // a square red sail on a short mast
    cv.rect(84, 8, 3, 48, wood[1]);
    cv.rect(58, 10, 56, 3, wood[0]);
    cv.rect(60, 13, 52, 26, [188, 52, 44]);
    cv.rect(60, 13, 52, 3, [220, 90, 70]);
    cv.rect(60, 36, 52, 3, [140, 36, 34]);
    for x in (62..110).step_by(8) {
        cv.rect(x, 14, 1, 24, [150, 40, 36]);
    }
    cv.rect(82, 22, 8, 8, [236, 206, 120]);
    finish(cv, 84, 70)
}

/// The back wall of a theatre stage: three doorways between columns under a flat roof.
fn stage_wall() -> Sprite {
    let mut cv = Cv::new(212, 80);
    let st = ramp([230, 226, 214]);
    cv.rect(4, 22, 204, 52, st[2]);
    cv.rect(4, 22, 204, 3, st[3]);
    cv.rect(4, 70, 204, 4, st[1]);
    for k in 0..3 {
        let x = 36 + k * 62;
        cv.rect(x, 36, 24, 38, [48, 40, 44]);
        cv.ell((x + 12) as f32, 36.0, 12.0, 8.0, [48, 40, 44]);
    }
    for i in 0..7 {
        column_at(&mut cv, 14 + i * 31, 24, 72, 8, &st, true);
    }
    cv.rect(0, 12, 212, 10, st[3]);
    cv.rect(0, 20, 212, 2, st[0]);
    for x in (6..206).step_by(12) {
        cv.rect(x, 14, 6, 6, st[2]);
    }
    finish(cv, 106, 74)
}

fn tholos() -> Sprite {
    let mut cv = Cv::new(100, 104);
    let st = ramp([236, 232, 220]);
    let roof = ramp([188, 96, 64]);
    cv.rect(10, 76, 80, 8, st[1]);
    cv.rect(6, 82, 88, 6, st[2]);
    cv.rect(6, 82, 88, 1, st[3]);
    cv.rect(16, 40, 68, 38, [60, 50, 52]);
    for i in 0..7 {
        let x = 16 + i * 11;
        column_at(&mut cv, x + 2, 34, 78, 7, &st, true);
    }
    cv.rect(10, 28, 80, 7, st[3]);
    cv.rect(10, 33, 80, 2, st[0]);
    cv.poly_with(&[(12.0, 30.0), (50.0, 2.0), (88.0, 30.0)], |x, y| {
        if (y / 3) % 2 == 0 {
            roof[2]
        } else if x < 50 {
            roof[3]
        } else {
            roof[1]
        }
    });
    cv.rect(49, 0, 3, 5, [214, 176, 70]);
    finish(cv, 50, 86)
}

/// A whitewashed cube house; odd variants carry a blue dome.
fn white_house(v: u32) -> Sprite {
    let mut cv = Cv::new(60, 70);
    let wall = ramp([244, 242, 236]);
    let blue = ramp([44, 108, 190]);
    cv.rect(8, 28, 44, 34, wall[2]);
    cv.rect(8, 28, 8, 34, wall[3]);
    cv.rect(44, 28, 8, 34, wall[1]);
    cv.rect(8, 28, 44, 3, wall[3]);
    cv.rect(8, 60, 44, 2, wall[1]);
    if v % 2 == 1 {
        cv.ell(30.0, 28.0, 17.0, 14.0, blue[2]);
        cv.rect(10, 28, 40, 6, wall[2]);
        cv.ell(25.0, 22.0, 6.0, 5.0, blue[3]);
        cv.rect(29, 6, 2, 6, wall[3]);
    } else {
        cv.rect(6, 25, 48, 4, wall[3]);
        cv.rect(6, 28, 48, 1, wall[0]);
    }
    cv.rect(25, 40, 12, 22, blue[1]);
    cv.rect(25, 40, 12, 2, blue[0]);
    cv.rect(30, 40, 1, 22, blue[0]);
    cv.rect(13, 38, 8, 9, blue[1]);
    cv.rect(42, 38, 6, 9, blue[1]);
    cv.rect(11, 46, 12, 2, wall[0]);
    finish(cv, 30, 62)
}

// ---------------------------------------------------------------------------------------------------------------
// the golden river
// ---------------------------------------------------------------------------------------------------------------

/// A lion-bodied guardian with a royal head, lying with its paws out in front.
fn sphinx() -> Sprite {
    let mut cv = Cv::new(150, 96);
    let st = ramp([218, 184, 124]);
    // long crouching body, haunch, tail and paws
    cv.blob(66.0, 60.0, 52.0, 20.0, &st, 3, 0.04);
    cv.blob(100.0, 52.0, 24.0, 22.0, &st, 4, 0.04);
    cv.thick(112.0, 64.0, 136.0, 78.0, 8.0, 8.0, st[2]);
    cv.rect(120, 74, 28, 8, st[2]);
    cv.rect(120, 74, 28, 2, st[3]);
    for x in [128, 136, 144] {
        cv.rect(x, 76, 1, 6, st[0]);
    }
    cv.thick(14.0, 70.0, 6.0, 52.0, 3.0, 2.0, st[1]);
    cv.rect(12, 80, 100, 4, st[1]);
    // chest, neck and head in a striped headdress
    cv.blob(118.0, 40.0, 14.0, 22.0, &st, 5, 0.03);
    cv.blob(122.0, 20.0, 13.0, 15.0, &st, 6, 0.03);
    for i in 0..7 {
        let c = if i % 2 == 0 { [60, 104, 176] } else { [226, 196, 90] };
        cv.rect(108 + i * 3, 10, 3, 24, c);
        cv.rect(134 - i * 2, 18 + i * 2, 2, 12, c);
    }
    cv.rect(112, 6, 24, 5, [226, 196, 90]);
    cv.rect(124, 22, 8, 12, st[2]);
    cv.set(128, 24, [40, 30, 30]);
    cv.set(126, 24, [40, 30, 30]);
    cv.rect(126, 34, 4, 2, [150, 70, 60]);
    finish(cv, 75, 84)
}

/// The great gate of a temple: two sloping towers joined by a lintel, with an open doorway beneath.
fn pylon() -> Sprite {
    let mut cv = Cv::new(184, 150);
    let st = ramp([222, 192, 134]);
    for (x0, x1) in [(4, 64), (120, 180)] {
        let poly: Vec<(f32, f32)> =
            vec![(x0 as f32, 140.0), ((x0 + 6) as f32, 12.0), ((x1 - 6) as f32, 12.0), (x1 as f32, 140.0)];
        cv.poly_with(&poly, |x, _| {
            let u = (x - x0) as f32 / (x1 - x0) as f32;
            st[if u < 0.3 {
                3
            } else if u < 0.7 {
                2
            } else {
                1
            }]
        });
        cv.rect(x0, 10, x1 - x0, 5, st[3]);
        cv.rect(x0 + 4, 138, x1 - x0 - 8, 4, st[0]);
        // carved reliefs: rows of tiny figures and a sun disc
        for r in 0..4 {
            for i in 0..8 {
                cv.rect(x0 + 10 + i * 6, 40 + r * 18, 2, 8, st[0]);
            }
        }
        cv.ell(((x0 + x1) / 2) as f32, 28.0, 6.0, 5.0, [226, 176, 60]);
        // flag poles
        cv.rect((x0 + x1) / 2, 0, 2, 12, [120, 84, 52]);
        cv.rect((x0 + x1) / 2 + 2, 1, 8, 5, [190, 52, 44]);
    }
    // lintel over the doorway, gap beneath left open
    cv.rect(60, 12, 64, 18, st[2]);
    cv.rect(60, 12, 64, 3, st[3]);
    cv.rect(60, 28, 64, 3, st[0]);
    cv.rect(72, 17, 40, 6, [60, 104, 176]);
    cv.ell(92.0, 20.0, 9.0, 5.0, [226, 176, 60]);
    finish(cv, 92, 140)
}

fn papyrus_column(v: u32) -> Sprite {
    let mut cv = Cv::new(36, 112);
    let st = ramp([226, 200, 146]);
    for y in 22..104 {
        for x in 12..24 {
            let u = (x - 12) as f32 / 12.0;
            cv.set(
                x,
                y,
                st[if u < 0.3 {
                    3
                } else if u < 0.65 {
                    2
                } else {
                    1
                }],
            );
        }
    }
    cv.rect(8, 100, 20, 6, st[1]);
    // painted bands
    let bands = [[196, 60, 48], [60, 120, 176], [226, 176, 60]];
    for (i, y) in [30, 56, 84].iter().enumerate() {
        cv.rect(12, *y, 12, 4, bands[(i + v as usize) % 3]);
    }
    // a papyrus-bud capital
    cv.blob(18.0, 14.0, 12.0, 14.0, &ramp([96, 150, 90]), 7 + v, 0.05);
    for x in [10, 14, 18, 22, 26] {
        cv.rect(x, 8, 1, 16, [60, 110, 70]);
    }
    cv.rect(10, 24, 16, 3, [226, 176, 60]);
    finish(cv, 18, 106)
}

/// A rock-cut tomb: a smooth cliff face with two pillars framing a dark doorway.
fn cliff_tomb(v: u32) -> Sprite {
    let mut cv = Cv::new(176, 120);
    let st = ramp([204, 160, 104]);
    let poly: Vec<(f32, f32)> =
        vec![(2.0, 112.0), (6.0, 30.0), (30.0, 10.0), (146.0, 10.0), (170.0, 30.0), (174.0, 112.0)];
    cv.poly_with(&poly, |x, y| {
        let u = x as f32 / 176.0;
        let c = st[if u < 0.35 {
            3
        } else if u < 0.7 {
            2
        } else {
            1
        }];
        if (y + (x / 9) * 3) % 17 == 0 { shade(c, 0.9) } else { c }
    });
    for i in 0..120 {
        let (x, y) = (8 + (rnd(i, 1, 50 + v) * 160.0) as i32, 14 + (rnd(i, 2, 50) * 96.0) as i32);
        if cv.opaque(x, y) {
            cv.set(x, y, st[if i % 2 == 0 { 0 } else { 3 }]);
        }
    }
    // doorway with two columns and a carved lintel
    cv.rect(66, 52, 44, 60, [34, 26, 26]);
    cv.rect(56, 40, 64, 8, st[3]);
    cv.rect(56, 46, 64, 2, st[0]);
    cv.ell(88.0, 38.0, 10.0, 4.0, [226, 176, 60]);
    for x in [58, 108] {
        cv.rect(x, 48, 10, 64, st[2]);
        cv.rect(x, 48, 3, 64, st[3]);
        cv.rect(x + 8, 48, 2, 64, st[1]);
    }
    cv.rect(52, 108, 72, 5, st[1]);
    finish(cv, 88, 112)
}

fn reeds(v: u32) -> Sprite {
    let mut cv = Cv::new(48, 64);
    for i in 0..22 {
        let x = 6 + (rnd(i, 1, 60 + v) * 36.0) as i32;
        let h = 26 + (rnd(i, 2, 60 + v) * 30.0) as i32;
        let lean = ((rnd(i, 3, 60 + v) - 0.5) * 8.0) as i32;
        let c = if i % 3 == 0 { [140, 168, 80] } else { [94, 140, 70] };
        cv.line(x, 60, x + lean, 60 - h, c);
        cv.line(x + 1, 60, x + lean + 1, 60 - h, shade(c, 0.85));
        if i % 4 == 0 {
            cv.rect(x + lean - 1, 60 - h - 5, 3, 6, [150, 104, 60]);
        }
    }
    finish(cv, 24, 60)
}

/// A small river sailboat with a tall triangular sail.
fn felucca() -> Sprite {
    let mut cv = Cv::new(140, 108);
    let wood = ramp([128, 88, 52]);
    let hull: Vec<(f32, f32)> =
        vec![(8.0, 70.0), (30.0, 84.0), (104.0, 84.0), (132.0, 66.0), (112.0, 74.0), (30.0, 74.0)];
    cv.poly_with(&hull, |_, y| {
        if y < 76 {
            wood[3]
        } else if y < 80 {
            wood[2]
        } else {
            wood[1]
        }
    });
    cv.rect(26, 74, 88, 2, wood[0]);
    cv.rect(66, 8, 3, 70, wood[1]);
    cv.rect(66, 8, 1, 70, wood[3]);
    // lateen sail: a long yard and a billowing triangle
    cv.thick(20.0, 62.0, 118.0, 14.0, 2.0, 2.0, wood[0]);
    cv.poly_with(&[(24.0, 62.0), (116.0, 16.0), (68.0, 70.0)], |x, y| {
        let c: Rgb = if (x + y) % 9 == 0 { [226, 218, 196] } else { [240, 234, 214] };
        if x < 58 { shade(c, 0.94) } else { c }
    });
    finish(cv, 70, 80)
}

// ---------------------------------------------------------------------------------------------------------------
// india and the himalaya
// ---------------------------------------------------------------------------------------------------------------

/// A hill monastery: stacked whitewashed terraces with a deep red band and golden roofs.
fn monastery() -> Sprite {
    let mut cv = Cv::new(280, 204);
    let wall = ramp([240, 236, 226]);
    let red = ramp([150, 40, 36]);
    let gold = ramp([226, 176, 60]);
    // three terraces, each narrower and higher
    let tiers = [(10, 130, 260, 64), (50, 76, 180, 56), (92, 26, 100, 54)];
    for (x, y, w, h) in tiers {
        cv.rect(x, y, w, h, wall[2]);
        cv.rect(x, y, w, 3, wall[3]);
        cv.rect(x + w - 8, y, 8, h, wall[1]);
        cv.rect(x, y + h - 4, w, 4, wall[1]);
        cv.rect(x, y + 6, w, 8, red[2]);
        cv.rect(x, y + 6, w, 2, red[3]);
        // trapezoid windows
        for i in 0..(w / 22) {
            let wx = x + 10 + i * 22;
            cv.rect(wx, y + 22, 10, 14, [48, 38, 40]);
            cv.rect(wx - 1, y + 20, 12, 2, red[1]);
        }
        // prayer-flag line under the eaves
        cv.rect(x - 2, y - 3, w + 4, 3, red[1]);
    }
    // golden roof on the top terrace, with finials
    cv.poly(&[(90.0, 28.0), (110.0, 8.0), (166.0, 8.0), (186.0, 28.0)], gold[2]);
    cv.rect(110, 8, 56, 3, gold[3]);
    cv.rect(136, 0, 4, 10, gold[3]);
    for x in [92, 176] {
        cv.rect(x, 22, 6, 8, gold[3]);
    }
    // doorway, with steps
    cv.rect(124, 154, 32, 40, [60, 36, 30]);
    cv.rect(120, 150, 40, 5, red[2]);
    for i in 0..4 {
        cv.rect(112 - i * 2, 194 + i, 56 + i * 4, 1, wall[1]);
    }
    // rows of prayer flags across the terraces
    let cols = [[196, 40, 40], [240, 240, 240], [60, 120, 200], [60, 160, 80], [240, 200, 60]];
    for i in 0..30 {
        cv.rect(20 + i * 8, 126 + ((i % 6) - 3).abs(), 4, 4, cols[(i % 5) as usize]);
    }
    finish(cv, 140, 198)
}

fn pearl_tomb() -> Sprite {
    let mut cv = Cv::new(268, 208);
    let m = ramp([246, 244, 238]);
    // platform
    cv.rect(10, 172, 248, 22, m[2]);
    cv.rect(10, 172, 248, 3, m[3]);
    cv.rect(10, 190, 248, 4, m[1]);
    // four slender minarets
    for x in [16, 232] {
        for y in 60..172 {
            for xx in x..x + 18 {
                let u = (xx - x) as f32 / 18.0;
                cv.set(
                    xx,
                    y,
                    m[if u < 0.3 {
                        3
                    } else if u < 0.7 {
                        2
                    } else {
                        1
                    }],
                );
            }
        }
        for y in [90, 124] {
            cv.rect(x - 3, y, 24, 3, m[3]);
        }
        cv.rect(x - 2, 54, 22, 6, m[3]);
        cv.ell((x + 9) as f32, 52.0, 9.0, 8.0, m[2]);
        cv.rect(x + 8, 40, 2, 10, [226, 176, 60]);
    }
    // main block with a tall central arch and side arches
    cv.rect(58, 96, 152, 76, m[2]);
    cv.rect(58, 96, 152, 3, m[3]);
    cv.rect(198, 96, 12, 76, m[1]);
    cv.rect(112, 106, 44, 66, [96, 108, 140]);
    cv.ell(134.0, 106.0, 22.0, 16.0, [96, 108, 140]);
    cv.rect(110, 104, 3, 68, m[3]);
    cv.rect(155, 104, 3, 68, m[1]);
    for x in [72, 178] {
        cv.rect(x, 118, 20, 44, [112, 122, 152]);
        cv.ell((x + 10) as f32, 118.0, 10.0, 8.0, [112, 122, 152]);
    }
    // the great onion dome on its drum, flanked by four small domes
    cv.rect(92, 78, 84, 22, m[2]);
    cv.blob(134.0, 54.0, 36.0, 34.0, &m, 11, 0.01);
    cv.poly(&[(122.0, 24.0), (134.0, 0.0), (146.0, 24.0)], m[3]);
    cv.rect(133, 0, 2, 8, [226, 176, 60]);
    for x in [70, 198] {
        cv.blob(x as f32, 90.0, 14.0, 12.0, &m, 12, 0.01);
        cv.rect(x - 1, 74, 2, 8, [226, 176, 60]);
    }
    finish(cv, 134, 194)
}

/// A temple with a curved, ribbed spire rising like a beehive.
fn shikhara() -> Sprite {
    let mut cv = Cv::new(96, 164);
    let st = ramp([226, 184, 126]);
    cv.rect(14, 108, 68, 46, st[2]);
    cv.rect(14, 108, 68, 3, st[3]);
    cv.rect(74, 108, 8, 46, st[1]);
    cv.rect(38, 124, 20, 30, [52, 36, 32]);
    cv.rect(10, 152, 76, 4, st[1]);
    // the spire: a curved taper cut with horizontal courses
    for y in 14..110 {
        let t = (y - 14) as f32 / 96.0;
        let half = 8.0 + (t.powf(0.7)) * 28.0;
        for x in (48.0 - half) as i32..(48.0 + half) as i32 {
            let u = (x as f32 - (48.0 - half)) / (half * 2.0);
            let mut c = st[if u < 0.3 {
                3
            } else if u < 0.7 {
                2
            } else {
                1
            }];
            if y % 6 == 0 {
                c = shade(c, 0.82);
            }
            if (x - 48).abs() < 1 {
                c = shade(c, 0.88);
            }
            cv.set(x, y, c);
        }
    }
    cv.rect(34, 8, 28, 7, st[3]);
    cv.ell(48.0, 8.0, 8.0, 5.0, st[2]);
    cv.rect(47, 0, 2, 8, [226, 176, 60]);
    cv.rect(49, 1, 10, 5, [226, 110, 40]);
    finish(cv, 48, 154)
}

/// A gilded roof with upturned corners, centred on `cx`.
fn gold_roof(cv: &mut Cv, cx: f32, y: f32, w: f32, gold: &[Rgb; 4]) {
    cv.poly(&[(cx - w, y), (cx + w, y), (cx + w - 7.0, y + 13.0), (cx - w + 7.0, y + 13.0)], gold[2]);
    cv.poly(&[(cx - w, y), (cx - w - 9.0, y - 8.0), (cx - w + 9.0, y)], gold[3]);
    cv.poly(&[(cx + w, y), (cx + w + 9.0, y - 8.0), (cx + w - 9.0, y)], gold[3]);
    cv.rect((cx - w + 8.0) as i32, y as i32, (w * 2.0 - 16.0) as i32, 2, gold[3]);
    cv.rect((cx - w + 7.0) as i32, y as i32 + 11, (w * 2.0 - 14.0) as i32, 2, gold[0]);
    for i in 0..(w as i32 / 5) {
        cv.rect((cx - w) as i32 + 10 + i * 10, y as i32 + 4, 1, 7, gold[1]);
    }
}

/// A fortress-monastery stacked up a cliff: battered white walls, a red band under every roofline,
/// trapezoid windows, hanging banners and a gilded temple on top.
fn dzong() -> Sprite {
    let mut cv = Cv::new(320, 236);
    let wall = ramp([238, 234, 224]);
    let red = ramp([132, 36, 36]);
    let gold = ramp([228, 178, 62]);
    let rock = ramp([128, 112, 98]);
    cv.blob(160.0, 226.0, 156.0, 12.0, &rock, 5, 0.05);
    let cx = 160.0;
    let tiers = [(150.0, 80.0, 262.0, 296.0), (98.0, 54.0, 190.0, 214.0), (54.0, 46.0, 120.0, 138.0)];
    for (i, &(y, h, wt, wb)) in tiers.iter().enumerate() {
        let (l0, r0, l1, r1) = (cx - wt / 2.0, cx + wt / 2.0, cx - wb / 2.0, cx + wb / 2.0);
        cv.poly(&[(l0, y), (r0, y), (r1, y + h), (l1, y + h)], wall[2]);
        cv.poly(&[(r0 - 16.0, y), (r0, y), (r1, y + h), (r1 - 16.0, y + h)], wall[1]);
        cv.poly(&[(l0, y), (l0 + 8.0, y), (l1 + 8.0, y + h), (l1, y + h)], wall[3]);
        cv.poly(&[(l0 - 1.0, y), (r0 + 1.0, y), (r0 + 2.0, y + 11.0), (l0 - 2.0, y + 11.0)], red[2]);
        cv.rect(l0 as i32 - 1, y as i32, wt as i32 + 2, 2, red[3]);
        cv.rect(l0 as i32 - 2, y as i32 + 11, wt as i32 + 4, 2, gold[2]);
        let rows: &[f32] = if i == 0 { &[24.0, 54.0] } else { &[24.0] };
        let n = (wt / 30.0) as i32;
        for &ry in rows {
            for k in 0..n {
                let wx = l0 + 18.0 + k as f32 * (wt - 36.0) / (n - 1).max(1) as f32;
                let wy = y + ry;
                cv.poly(&[(wx - 5.0, wy), (wx + 5.0, wy), (wx + 6.0, wy + 14.0), (wx - 6.0, wy + 14.0)], [44, 34, 38]);
                cv.rect(wx as i32 - 6, wy as i32 - 3, 12, 3, red[1]);
                cv.rect(wx as i32 - 6, wy as i32 + 14, 12, 1, wall[0]);
            }
        }
        for j in 0..90 {
            let (px, py) = (
                l0 as i32 + (rnd(j, i as i32, 31) * wt) as i32,
                y as i32 + 14 + (rnd(j, 7, 31 + i as u32) * (h - 16.0)) as i32,
            );
            if cv.opaque(px, py) {
                cv.set(px, py, wall[if j % 2 == 0 { 1 } else { 3 }]);
            }
        }
    }
    // great doorway on the lowest terrace
    cv.poly(&[(146.0, 188.0), (174.0, 188.0), (176.0, 230.0), (144.0, 230.0)], [40, 28, 30]);
    cv.rect(142, 184, 36, 4, red[2]);
    cv.rect(140, 180, 40, 4, gold[2]);
    // hanging banners on the middle terrace
    for x in [124, 148, 172, 196] {
        cv.rect(x - 4, 114, 8, 26, [240, 240, 244]);
        cv.rect(x - 4, 122, 8, 3, [40, 70, 160]);
        cv.rect(x - 4, 130, 8, 3, [40, 70, 160]);
        cv.rect(x - 4, 114, 8, 2, [60, 60, 72]);
    }
    // the temple at the top, under two gilded roofs
    cv.rect(122, 30, 76, 24, red[2]);
    cv.rect(122, 30, 76, 2, red[3]);
    for x in [132, 150, 168, 182] {
        cv.rect(x, 38, 8, 14, [236, 190, 70]);
    }
    gold_roof(&mut cv, cx, 22.0, 52.0, &gold);
    gold_roof(&mut cv, cx, 8.0, 34.0, &gold);
    cv.ell(cx, 4.0, 3.0, 3.0, gold[3]);
    cv.rect(cx as i32, 0, 1, 4, gold[1]);
    finish(cv, 160, 232)
}

/// A row of brass prayer wheels under a small red roof, each with a painted band.
fn prayer_wheels() -> Sprite {
    let mut cv = Cv::new(150, 64);
    let red = ramp([140, 40, 36]);
    let gold = ramp([226, 176, 60]);
    let stone = ramp([156, 152, 144]);
    cv.rect(4, 52, 142, 8, stone[2]);
    cv.rect(4, 52, 142, 2, stone[3]);
    cv.rect(8, 18, 134, 34, red[1]);
    for k in 0..7 {
        let x = 14 + k * 19;
        cv.rect(x, 22, 13, 28, gold[2]);
        cv.rect(x, 22, 4, 28, gold[3]);
        cv.rect(x + 9, 22, 4, 28, gold[1]);
        cv.rect(x, 22, 13, 3, [48, 76, 170]);
        cv.rect(x, 33, 13, 4, [150, 36, 34]);
        cv.rect(x, 47, 13, 3, [48, 76, 170]);
        cv.rect(x + 5, 15, 3, 7, [60, 46, 40]);
    }
    cv.poly(&[(0.0, 18.0), (150.0, 18.0), (142.0, 6.0), (8.0, 6.0)], red[2]);
    cv.rect(0, 16, 150, 3, gold[2]);
    cv.rect(8, 6, 134, 2, red[3]);
    finish(cv, 75, 60)
}

/// A shaggy yak: dark coat hanging almost to the ground, pale horns and a white blaze.
fn yak() -> Sprite {
    let mut cv = Cv::new(96, 64);
    let fur = ramp([66, 50, 42]);
    cv.blob(52.0, 30.0, 28.0, 18.0, &fur, 41, 0.12);
    cv.blob(22.0, 28.0, 13.0, 12.0, &fur, 42, 0.08);
    // the long skirt of hair
    cv.poly(
        &[
            (24.0, 36.0),
            (80.0, 36.0),
            (78.0, 54.0),
            (70.0, 50.0),
            (62.0, 55.0),
            (52.0, 50.0),
            (42.0, 55.0),
            (32.0, 50.0),
            (26.0, 54.0),
        ],
        fur[1],
    );
    cv.rect(30, 52, 6, 6, fur[0]);
    cv.rect(66, 52, 6, 6, fur[0]);
    cv.rect(18, 50, 6, 6, fur[0]);
    cv.rect(44, 52, 6, 6, fur[0]);
    // horns, ear, blaze and eye
    cv.thick(12.0, 20.0, 6.0, 10.0, 3.0, 1.0, [236, 228, 204]);
    cv.thick(28.0, 20.0, 34.0, 10.0, 3.0, 1.0, [236, 228, 204]);
    cv.rect(18, 22, 3, 6, [226, 220, 208]);
    cv.set(17, 24, [20, 16, 16]);
    cv.rect(10, 36, 8, 5, [40, 30, 28]);
    cv.thick(80.0, 30.0, 88.0, 46.0, 3.0, 2.0, fur[0]);
    finish(cv, 48, 56)
}

/// One moai: a tall rectangular head with a heavy brow, long nose, thin lips and long ears, on a narrow body.
fn moai_figure(cv: &mut Cv, cx: i32, base: i32, h: i32, topknot: bool, st: &[Rgb; 4]) {
    let (w, hh) = ((h as f32 * 0.34) as i32, (h as f32 * 0.62) as i32);
    let bw = w - 4;
    let by = base - (h - hh);
    cv.rect(cx - bw / 2, by, bw, h - hh, st[1]);
    cv.rect(cx - bw / 2, by, 3, h - hh, st[2]);
    cv.rect(cx + bw / 2 - 3, by, 3, h - hh, st[0]);
    cv.rect(cx - bw / 2 + 2, by + (h - hh) / 2, bw - 4, 2, st[0]);
    let y0 = base - h;
    cv.rect(cx - w / 2, y0, w, hh, st[2]);
    cv.rect(cx - w / 2, y0, w / 5, hh, st[3]);
    cv.rect(cx + w / 2 - w / 4, y0, w / 4, hh, st[1]);
    cv.rect(cx - w / 2 - 2, y0 + hh * 3 / 10, 2, hh / 2, st[1]);
    cv.rect(cx + w / 2, y0 + hh * 3 / 10, 2, hh / 2, st[0]);
    let brow = y0 + hh * 3 / 10;
    cv.rect(cx - w / 2, brow, w, 4, st[0]);
    cv.rect(cx - w / 2 + 3, brow + 4, 5, 3, [28, 24, 24]);
    cv.rect(cx + w / 2 - 8, brow + 4, 5, 3, [28, 24, 24]);
    cv.rect(cx - 2, brow + 2, 4, hh * 2 / 5, st[3]);
    cv.rect(cx + 2, brow + 2, 1, hh * 2 / 5, st[0]);
    cv.rect(cx - 4, y0 + hh * 7 / 10, 8, 2, st[1]);
    cv.rect(cx - w / 2 + 3, y0 + hh * 4 / 5, w - 6, 2, st[0]);
    cv.rect(cx - w / 2 + 2, y0 + hh * 87 / 100, w - 4, (hh * 13 / 100).max(2), st[3]);
    if topknot {
        cv.rect(cx - w / 2 + 1, y0 - 7, w - 2, 8, [176, 70, 50]);
        cv.rect(cx - w / 2 + 1, y0 - 7, w - 2, 2, [214, 108, 78]);
    }
}

/// A single moai standing in the grass, half buried.
fn moai(v: u32) -> Sprite {
    let mut cv = Cv::new(40, 100);
    let st = ramp([128, 112, 98]);
    moai_figure(&mut cv, 20, 96, 70 + (v % 3) as i32 * 6, v % 4 == 0, &st);
    for x in 6..34 {
        cv.set(x, 96, st[0]);
        cv.set(x, 97, st[1]);
    }
    finish(cv, 20, 96)
}

/// A long ceremonial platform with a row of moai gazing inland.
fn moai_row() -> Sprite {
    let mut cv = Cv::new(330, 150);
    let st = ramp([128, 112, 98]);
    let top = ramp([146, 130, 112]);
    cv.rect(6, 102, 318, 14, top[2]);
    cv.rect(6, 102, 318, 2, top[3]);
    blocks(&mut cv, 6, 116, 318, 26, 9, 26, &st, 77);
    cv.rect(6, 140, 318, 2, st[0]);
    for (i, h) in [74, 82, 86, 80, 76, 72].iter().enumerate() {
        moai_figure(&mut cv, 45 + i as i32 * 48, 110, *h, i == 1 || i == 4, &st);
    }
    finish(cv, 165, 142)
}

/// A southern temple gateway: a tall tapering tower of painted tiers over a dark doorway.
fn gopuram() -> Sprite {
    let mut cv = Cv::new(150, 176);
    let cream = ramp([240, 226, 196]);
    let cols: [Rgb; 4] = [[200, 84, 60], [232, 170, 64], [186, 64, 92], [64, 150, 176]];
    cv.rect(10, 138, 130, 34, cream[2]);
    cv.rect(10, 138, 130, 3, cream[3]);
    cv.rect(132, 138, 8, 34, cream[1]);
    cv.rect(10, 168, 130, 4, cream[1]);
    for i in 0..7 {
        let w = 126 - i * 14;
        let (x, y) = (75 - w / 2, 124 - i * 16);
        let c = cols[i as usize % 4];
        cv.rect(x, y, w, 15, c);
        cv.rect(x, y, w, 2, shade(c, 1.25));
        cv.rect(x, y + 13, w, 2, shade(c, 0.7));
        cv.rect(x + w - 5, y, 5, 15, shade(c, 0.8));
        for k in 0..(w / 10) {
            cv.rect(x + 5 + k * 10, y + 4, 4, 7, cream[2 + (k as usize % 2)]);
        }
        cv.rect(x - 2, y + 15, w + 4, 2, cream[2]);
    }
    cv.ell(75.0, 22.0, 24.0, 10.0, cols[1]);
    cv.rect(51, 22, 48, 4, cols[0]);
    for k in 0..5 {
        let x = 55 + k * 10;
        cv.rect(x, 10, 2, 10, [240, 200, 80]);
        cv.ell(x as f32 + 1.0, 9.0, 2.5, 3.0, [250, 220, 100]);
    }
    cv.poly(&[(64.0, 172.0), (66.0, 148.0), (84.0, 148.0), (86.0, 172.0)], [40, 28, 30]);
    cv.rect(62, 144, 26, 4, cols[0]);
    finish(cv, 75, 172)
}

/// A ziggurat: three tiers of mud brick, a stair up the front and a blue-glazed shrine on top.
fn ziggurat() -> Sprite {
    let mut cv = Cv::new(220, 176);
    let mud = ramp([198, 152, 100]);
    let dark = ramp([172, 128, 84]);
    bricks(&mut cv, 10, 110, 200, 50, &mud, 11);
    bricks(&mut cv, 40, 72, 140, 38, &dark, 12);
    bricks(&mut cv, 70, 44, 80, 28, &mud, 13);
    for (x, y, w) in [(10, 110, 200), (40, 72, 140), (70, 44, 80)] {
        cv.rect(x, y, w, 3, mud[3]);
        cv.rect(x, y + 3, w, 2, mud[0]);
    }
    // the stair, narrowing as it climbs
    for (i, (y, hw)) in [(150, 12), (130, 10), (112, 8), (96, 6), (76, 5), (60, 4)].iter().enumerate() {
        let h = if i < 2 { 10 } else { 8 };
        cv.rect(110 - hw, *y, hw * 2, h, mud[3]);
        for k in 0..h / 3 {
            cv.rect(110 - hw, *y + k * 3, hw * 2, 1, mud[1]);
        }
    }
    // the shrine
    let blue = ramp([40, 96, 184]);
    cv.rect(92, 24, 36, 22, blue[2]);
    cv.rect(92, 24, 36, 3, blue[3]);
    cv.rect(92, 43, 36, 3, blue[0]);
    cv.rect(104, 32, 12, 14, [24, 36, 76]);
    cv.rect(88, 20, 44, 5, [226, 180, 64]);
    cv.rect(100, 14, 20, 6, [226, 180, 64]);
    finish(cv, 110, 160)
}

/// A gate of glazed blue brick with towers, rows of golden beasts and a wall running to each side.
fn glazed_gate() -> Sprite {
    let mut cv = Cv::new(204, 134);
    let blue = ramp([34, 84, 170]);
    let mud = ramp([196, 150, 100]);
    bricks(&mut cv, 0, 70, 204, 56, &mud, 21);
    for (x0, x1) in [(14, 74), (130, 190)] {
        bricks(&mut cv, x0, 22, x1 - x0, 104, &blue, 22 + x0 as u32);
        cv.rect(x0, 22, x1 - x0, 3, blue[3]);
        for i in 0..4 {
            cv.rect(x0 + i * 16, 14, 10, 9, blue[2]);
            cv.rect(x0 + i * 16, 14, 10, 2, blue[3]);
        }
        // rows of golden beasts in relief
        for r in 0..4 {
            for i in 0..3 {
                let (x, y) = (x0 + 8 + i * 17, 38 + r * 22);
                cv.rect(x, y, 10, 5, [238, 198, 92]);
                cv.rect(x + 7, y - 3, 3, 4, [238, 198, 92]);
                cv.rect(x + 1, y + 5, 2, 3, [238, 198, 92]);
                cv.rect(x + 7, y + 5, 2, 3, [238, 198, 92]);
            }
        }
        cv.rect(x0, 118, x1 - x0, 8, blue[0]);
    }
    // the arch between the towers
    cv.rect(74, 46, 56, 14, blue[2]);
    cv.rect(74, 46, 56, 2, blue[3]);
    cv.rect(74, 58, 56, 3, blue[0]);
    for i in 0..5 {
        cv.rect(80 + i * 10, 50, 6, 5, [238, 198, 92]);
    }
    finish(cv, 102, 126)
}

/// A tipi: a cone of painted hide on crossed poles, with a dark doorway.
fn tipi() -> Sprite {
    let mut cv = Cv::new(60, 76);
    let hide = ramp([226, 196, 146]);
    cv.poly_with(&[(30.0, 8.0), (54.0, 68.0), (6.0, 68.0)], |x, y| {
        let band = y > 54 && y < 62;
        if band {
            [176, 64, 48]
        } else if x < 26 {
            hide[3]
        } else if x < 36 {
            hide[2]
        } else {
            hide[1]
        }
    });
    cv.poly(&[(30.0, 36.0), (38.0, 66.0), (22.0, 66.0)], [48, 30, 24]);
    cv.rect(10, 62, 40, 6, hide[0]);
    // the crossing poles and a painted band of diamonds
    cv.thick(28.0, 0.0, 26.0, 16.0, 1.0, 1.0, [120, 84, 52]);
    cv.thick(32.0, 0.0, 34.0, 16.0, 1.0, 1.0, [120, 84, 52]);
    for i in 0..4 {
        cv.rect(16 + i * 8, 44 + (i % 2) * 2, 3, 3, [60, 96, 160]);
    }
    finish(cv, 30, 68)
}

/// A bison: a huge dark head and shoulder hump, pale horns and a short tail.
fn bison() -> Sprite {
    let mut cv = Cv::new(100, 66);
    let fur = ramp([84, 58, 40]);
    cv.blob(60.0, 30.0, 28.0, 20.0, &fur, 51, 0.12);
    cv.blob(36.0, 26.0, 18.0, 18.0, &fur, 52, 0.12);
    cv.blob(22.0, 38.0, 13.0, 13.0, &fur, 53, 0.1);
    cv.ell(60.0, 44.0, 24.0, 8.0, fur[1]);
    for x in [36, 46, 66, 78] {
        cv.rect(x, 48, 5, 12, fur[0]);
    }
    cv.rect(14, 28, 5, 3, [236, 226, 200]);
    cv.rect(24, 28, 5, 3, [236, 226, 200]);
    cv.set(17, 36, [20, 16, 14]);
    cv.rect(10, 42, 8, 8, fur[1]);
    cv.thick(86.0, 28.0, 92.0, 46.0, 2.0, 2.0, fur[0]);
    finish(cv, 50, 58)
}

/// A flat-topped red butte, banded in layers of rock.
fn mesa() -> Sprite {
    let mut cv = Cv::new(150, 120);
    let bands = [[190, 96, 60], [206, 118, 70], [170, 80, 52], [216, 140, 88], [182, 92, 58]];
    cv.poly_with(&[(10.0, 112.0), (24.0, 46.0), (36.0, 22.0), (114.0, 22.0), (128.0, 46.0), (142.0, 112.0)], |x, y| {
        let b = bands[((y / 12) as usize + (x / 40) as usize) % bands.len()];
        if x < 50 {
            shade(b, 1.08)
        } else if x > 110 {
            shade(b, 0.8)
        } else {
            b
        }
    });
    cv.rect(34, 18, 82, 6, [214, 150, 96]);
    for i in 0..6 {
        cv.rect(22 + i * 22, 28 + (i % 3) * 14, 2, 36, [120, 56, 40]);
    }
    cv.rect(8, 108, 136, 4, [120, 60, 44]);
    finish(cv, 75, 112)
}

/// An igloo: a dome of snow blocks with a low tunnel entrance.
fn igloo() -> Sprite {
    let mut cv = Cv::new(96, 62);
    let snow = ramp([236, 242, 250]);
    cv.ell(48.0, 46.0, 36.0, 34.0, snow[2]);
    cv.rect(10, 46, 76, 14, snow[2]);
    for r in 0..5 {
        let y = 18 + r * 8;
        cv.rect(14, y, 68, 1, snow[1]);
        for i in 0..6 {
            let x = 14 + i * 12 + (r % 2) * 6;
            cv.rect(x, y, 1, 8, snow[1]);
        }
    }
    cv.ell(38.0, 30.0, 18.0, 12.0, snow[3]);
    cv.rect(38, 46, 22, 14, snow[3]);
    cv.rect(42, 50, 14, 10, [40, 52, 80]);
    finish(cv, 48, 58)
}

/// A birchbark canoe: pale bark over a ribbed frame, pointed at both ends, with a paddle across it.
fn canoe() -> Sprite {
    let mut cv = Cv::new(120, 56);
    let bark = ramp([226, 200, 160]);
    cv.poly_with(&[(4.0, 28.0), (20.0, 40.0), (100.0, 40.0), (116.0, 28.0), (100.0, 34.0), (20.0, 34.0)], |_, y| {
        if y < 35 {
            bark[3]
        } else if y < 38 {
            bark[2]
        } else {
            bark[1]
        }
    });
    cv.rect(20, 34, 80, 2, [96, 64, 40]);
    for i in 0..8 {
        cv.rect(26 + i * 10, 34, 1, 5, [120, 84, 52]);
    }
    cv.rect(10, 27, 6, 2, [176, 64, 48]);
    cv.rect(104, 27, 6, 2, [176, 64, 48]);
    cv.thick(40.0, 14.0, 74.0, 44.0, 1.0, 1.0, [120, 84, 52]);
    cv.ell(74.0, 44.0, 4.0, 2.0, [150, 106, 66]);
    finish(cv, 60, 38)
}

/// A ship-burial mound: a grassy barrow with the dragon prow and stern post of a longship rising out of it.
fn ship_mound() -> Sprite {
    let mut cv = Cv::new(140, 90);
    let g = ramp([76, 126, 68]);
    let wood = ramp([96, 62, 40]);
    cv.blob(70.0, 62.0, 62.0, 22.0, &g, 7, 0.05);
    for i in 0..60 {
        let (x, y) = (16 + (rnd(i, 1, 8) * 108.0) as i32, 46 + (rnd(i, 2, 8) * 26.0) as i32);
        if cv.opaque(x, y) {
            cv.set(x, y, g[3]);
            cv.set(x, y - 1, g[3]);
        }
    }
    // the hull, half sunk in the turf
    cv.poly_with(&[(18.0, 44.0), (30.0, 62.0), (110.0, 62.0), (124.0, 42.0), (110.0, 52.0), (30.0, 52.0)], |_, y| {
        if y < 54 {
            wood[3]
        } else if y < 59 {
            wood[2]
        } else {
            wood[1]
        }
    });
    for i in 0..9 {
        cv.rect(34 + i * 9, 52, 1, 9, wood[0]);
    }
    // curved prow ending in a dragon's head, and a plain stern post
    cv.thick(20.0, 44.0, 14.0, 22.0, 3.0, 2.0, wood[2]);
    cv.thick(14.0, 22.0, 20.0, 12.0, 2.0, 2.0, wood[3]);
    cv.rect(18, 8, 8, 5, wood[3]);
    cv.rect(24, 9, 4, 2, [196, 150, 60]);
    cv.set(22, 10, [230, 224, 200]);
    cv.thick(122.0, 42.0, 126.0, 28.0, 2.0, 2.0, wood[2]);
    // stones set round the foot of the mound
    let st = ramp([132, 132, 126]);
    for (x, y) in [(10, 72), (36, 80), (70, 84), (104, 80), (130, 72), (126, 56)] {
        cv.rect(x, y - 6, 8, 8, st[2]);
        cv.rect(x, y - 6, 8, 2, st[3]);
    }
    finish(cv, 70, 80)
}

/// A Roman bathhouse: marble walls and arched windows under a terracotta dome, with a chimney for the steam.
fn bathhouse() -> Sprite {
    let mut cv = Cv::new(112, 104);
    let mb = ramp([228, 218, 202]);
    let tc = ramp([190, 96, 62]);
    cv.rect(8, 50, 96, 48, mb[2]);
    cv.rect(8, 50, 12, 48, mb[3]);
    cv.rect(92, 50, 12, 48, mb[1]);
    cv.rect(8, 94, 96, 4, mb[0]);
    cv.ell(56.0, 50.0, 40.0, 26.0, tc[2]);
    cv.ell(48.0, 44.0, 26.0, 16.0, tc[3]);
    cv.rect(16, 48, 80, 3, tc[0]);
    // the chimney
    cv.rect(82, 18, 10, 34, mb[1]);
    cv.rect(80, 14, 14, 5, mb[3]);
    for i in 0..4 {
        let x = 20 + i * 20;
        cv.rect(x, 62, 10, 16, [34, 40, 66]);
        cv.ell((x + 5) as f32, 62.0, 5.0, 4.0, [34, 40, 66]);
    }
    cv.rect(48, 76, 16, 22, [28, 24, 30]);
    cv.ell(56.0, 76.0, 8.0, 6.0, [28, 24, 30]);
    // columns either side of the door
    for x in [40, 66] {
        cv.rect(x, 70, 4, 28, mb[3]);
    }
    cv.rect(38, 68, 30, 3, mb[3]);
    finish(cv, 56, 98)
}

/// The marks of chariot wheels worn into the ground: two long curving ruts. A flat decal, so its anchor is at the top.
fn chariot_ruts() -> Sprite {
    let mut cv = Cv::new(280, 120);
    let dark = [104, 82, 56];
    let mid = [128, 102, 72];
    for (off, rr) in [(0.0, 0.0), (7.0, 3.0)] {
        let pts: Vec<(f32, f32)> = (0..=60)
            .map(|i| {
                let a = 0.15 + i as f32 / 60.0 * 2.9;
                (140.0 + a.cos() * (118.0 - off), 60.0 + a.sin() * (46.0 - rr))
            })
            .collect();
        for w in pts.windows(2) {
            cv.thick(w[0].0, w[0].1, w[1].0, w[1].1, 1.5, 1.5, dark);
        }
        for w in pts.windows(2) {
            cv.thick(w[0].0, w[0].1 - 2.0, w[1].0, w[1].1 - 2.0, 0.6, 0.6, mid);
        }
    }
    finish(cv, 140, 2)
}

/// A Greek trireme: a long dark hull with a bronze ram, three banks of oars, an eye on the bow and a striped sail.
fn trireme() -> Sprite {
    let mut cv = Cv::new(176, 100);
    let wood = ramp([112, 76, 48]);
    cv.poly_with(&[(8.0, 70.0), (22.0, 84.0), (140.0, 84.0), (166.0, 62.0), (146.0, 72.0), (24.0, 72.0)], |_, y| {
        if y < 74 {
            wood[3]
        } else if y < 80 {
            wood[2]
        } else {
            wood[1]
        }
    });
    cv.rect(22, 72, 124, 2, wood[0]);
    // bronze ram at the bow and a curled stern
    cv.poly(&[(2.0, 80.0), (14.0, 76.0), (14.0, 84.0)], [190, 140, 70]);
    cv.thick(164.0, 62.0, 170.0, 46.0, 3.0, 2.0, wood[2]);
    cv.ell(24.0, 74.0, 3.0, 2.0, [240, 240, 232]);
    cv.set(24, 74, [30, 30, 40]);
    // three banks of oars
    for i in 0..9 {
        let x = 34 + i * 12;
        for (k, y) in [(0, 78), (1, 72)] {
            let _ = k;
            cv.thick(x as f32, y as f32, (x - 6) as f32, (y + 14) as f32, 1.0, 1.0, wood[1]);
        }
    }
    // mast and a square sail in red and cream
    cv.rect(86, 14, 3, 60, wood[1]);
    cv.rect(60, 18, 56, 2, wood[0]);
    cv.poly_with(&[(62.0, 20.0), (114.0, 20.0), (110.0, 60.0), (66.0, 60.0)], |x, _| {
        if (x / 7) % 2 == 0 { [196, 60, 48] } else { [240, 232, 208] }
    });
    finish(cv, 88, 82)
}

/// A pottery stall: a striped awning over a table crowded with amphorae, bowls and jugs.
fn market_stall() -> Sprite {
    let mut cv = Cv::new(72, 70);
    let wood = ramp([128, 92, 58]);
    cv.rect(6, 26, 3, 40, wood[1]);
    cv.rect(63, 26, 3, 40, wood[1]);
    cv.poly_with(&[(2.0, 28.0), (70.0, 28.0), (64.0, 8.0), (8.0, 8.0)], |x, _| {
        if (x / 6) % 2 == 0 { [206, 72, 52] } else { [244, 236, 214] }
    });
    cv.rect(2, 28, 68, 3, [150, 50, 40]);
    cv.rect(8, 46, 56, 4, wood[2]);
    cv.rect(10, 50, 52, 14, wood[1]);
    let clay = ramp([196, 112, 70]);
    for (x, h) in [(14, 16), (26, 12), (44, 18), (56, 12)] {
        cv.ell(x as f32 + 4.0, 46.0 - h as f32 / 2.0, 5.0, h as f32 / 2.0, clay[2]);
        cv.rect(x + 2, 46 - h - 2, 4, 3, clay[3]);
        cv.rect(x + 1, 46 - h / 2, 6, 2, [60, 36, 30]);
    }
    cv.ell(36.0, 44.0, 6.0, 3.0, [226, 200, 160]);
    finish(cv, 36, 66)
}

/// A papyrus fishing boat: a crescent of bound reeds with upswept ends, a fisherman standing in it with a net.
fn reed_boat() -> Sprite {
    let mut cv = Cv::new(88, 56);
    let reed = ramp([206, 178, 96]);
    cv.poly_with(&[(4.0, 28.0), (20.0, 42.0), (68.0, 42.0), (84.0, 26.0), (70.0, 36.0), (20.0, 36.0)], |x, y| {
        if y < 37 {
            reed[3]
        } else if (x / 5) % 2 == 0 {
            reed[2]
        } else {
            reed[1]
        }
    });
    for i in 0..5 {
        cv.rect(20 + i * 11, 36, 1, 6, reed[0]);
    }
    cv.rect(2, 22, 3, 8, reed[2]);
    cv.rect(83, 20, 3, 8, reed[2]);
    // the fisherman and his net
    cv.rect(40, 14, 5, 12, [150, 108, 70]);
    cv.rect(38, 24, 9, 12, [236, 228, 204]);
    cv.ell(42.0, 11.0, 4.0, 4.0, [150, 108, 70]);
    cv.thick(46.0, 22.0, 62.0, 30.0, 1.0, 1.0, [120, 84, 52]);
    for i in 0..4 {
        cv.rect(56 + i * 3, 30 + i, 2, 2, [200, 190, 160]);
    }
    finish(cv, 44, 38)
}

/// Terraced tea gardens: three tiers of stone-walled beds planted in rows of clipped bushes, with a picker's hut on top.
fn tea_terrace() -> Sprite {
    let mut cv = Cv::new(180, 112);
    let stone = ramp([150, 144, 128]);
    let soil = [112, 84, 56];
    let leaf = ramp([66, 148, 70]);
    for (w, yb) in [(168, 106), (132, 82), (96, 58)] {
        let x = 90 - w / 2;
        cv.rect(x, yb - 12, w, 12, stone[2]);
        cv.rect(x, yb - 12, w, 2, stone[3]);
        cv.rect(x, yb - 2, w, 2, stone[0]);
        for j in 0..w / 12 {
            cv.rect(x + j * 12 + (yb / 3 % 5), yb - 10, 1, 8, stone[1]);
        }
        cv.rect(x, yb - 28, w, 16, soil);
        for row in 0..2 {
            for j in 0..w / 9 {
                let (bx, by) = (x + 5 + j * 9 + row * 4, yb - 24 + row * 7);
                cv.ell(bx as f32, by as f32, 4.5, 3.2, leaf[2]);
                cv.ell(bx as f32 - 1.0, by as f32 - 1.5, 3.0, 1.8, leaf[3]);
            }
        }
    }
    // the picker's hut
    cv.rect(72, 22, 36, 18, [214, 196, 160]);
    cv.rect(72, 22, 5, 18, [232, 216, 184]);
    cv.rect(84, 28, 10, 12, [60, 44, 36]);
    cv.poly(&[(66.0, 24.0), (114.0, 24.0), (104.0, 8.0), (76.0, 8.0)], [162, 66, 48]);
    cv.rect(66, 23, 48, 2, [112, 40, 32]);
    finish(cv, 90, 106)
}

/// A Chinese junk: a dark red hull, a stern castle and three masts hung with ribbed ochre sails.
fn junk() -> Sprite {
    let mut cv = Cv::new(184, 116);
    let hull = ramp([128, 52, 36]);
    cv.poly_with(&[(8.0, 80.0), (24.0, 98.0), (152.0, 98.0), (178.0, 70.0), (156.0, 84.0), (26.0, 84.0)], |_, y| {
        if y < 86 {
            hull[3]
        } else if y < 93 {
            hull[2]
        } else {
            hull[1]
        }
    });
    cv.rect(26, 84, 128, 2, hull[0]);
    cv.rect(138, 66, 34, 16, hull[2]);
    cv.rect(138, 66, 34, 3, hull[3]);
    cv.ell(28.0, 86.0, 3.0, 2.0, [240, 236, 220]);
    for (mx, top, h) in [(48, 20, 62), (88, 8, 74), (128, 22, 60)] {
        cv.rect(mx, top, 3, h, [88, 60, 40]);
        let sail: Vec<(f32, f32)> = vec![
            (mx as f32 + 3.0, top as f32 + 2.0),
            (mx as f32 + 34.0, top as f32 + 8.0),
            (mx as f32 + 34.0, top as f32 + h as f32 - 8.0),
            (mx as f32 + 3.0, top as f32 + h as f32 - 12.0),
        ];
        cv.poly_with(&sail, |x, y| {
            if y % 9 == 0 {
                [112, 68, 36]
            } else if (x / 11) % 2 == 0 {
                [214, 156, 76]
            } else {
                [200, 142, 66]
            }
        });
    }
    finish(cv, 92, 94)
}

/// A snow monkey (macaque) sitting in the water with its red face and thick grey coat.
fn snow_monkey() -> Sprite {
    let mut cv = Cv::new(40, 44);
    let fur = ramp([168, 162, 156]);
    cv.ell(20.0, 28.0, 10.0, 11.0, fur[2]);
    cv.ell(17.0, 25.0, 6.0, 7.0, fur[3]);
    cv.ell(20.0, 15.0, 8.0, 8.0, fur[2]);
    cv.ell(20.0, 16.0, 5.0, 5.0, [226, 120, 108]);
    cv.rect(17, 14, 2, 2, [24, 20, 20]);
    cv.rect(22, 14, 2, 2, [24, 20, 20]);
    cv.rect(18, 18, 5, 1, [140, 60, 56]);
    cv.rect(10, 26, 4, 10, fur[1]);
    cv.rect(27, 26, 4, 10, fur[1]);
    cv.ell(20.0, 40.0, 11.0, 3.0, [180, 214, 224]);
    finish(cv, 20, 40)
}

/// A cliff of red sandstone with a shallow cave, its walls painted with hand stencils, dots and animals in ochre and white.
fn rock_art_cave() -> Sprite {
    let mut cv = Cv::new(176, 116);
    let red = ramp([176, 90, 54]);
    cv.blob(88.0, 70.0, 80.0, 40.0, &red, 61, 0.07);
    cv.blob(88.0, 50.0, 56.0, 30.0, &red, 62, 0.07);
    for i in 0..70 {
        let (x, y) = (14 + (rnd(i, 1, 9) * 148.0) as i32, 30 + (rnd(i, 2, 9) * 70.0) as i32);
        if cv.opaque(x, y) {
            cv.rect(x, y, 6 + (i % 4), 1, red[1]);
        }
    }
    // the cave mouth
    cv.ell(88.0, 92.0, 26.0, 22.0, [28, 18, 16]);
    cv.rect(62, 92, 52, 22, [28, 18, 16]);
    cv.ell(88.0, 70.0, 28.0, 8.0, red[3]);
    // hand stencils: a palm and four fingers in white
    let white = [242, 230, 210];
    for (x, y) in [(22, 62), (36, 52), (132, 58), (146, 70), (30, 82)] {
        cv.rect(x, y, 6, 6, white);
        for f in 0..4 {
            cv.rect(x + f * 2 - 1, y - 4 + (f % 2), 1, 4, white);
        }
        cv.rect(x - 3, y + 1, 3, 1, white);
    }
    // a kangaroo and a lizard in yellow ochre, and rows of dots
    let ochre = [232, 190, 80];
    cv.ell(130.0, 88.0, 7.0, 4.0, ochre);
    cv.rect(124, 90, 2, 8, ochre);
    cv.rect(133, 90, 2, 8, ochre);
    cv.rect(135, 80, 4, 6, ochre);
    cv.rect(138, 78, 3, 3, ochre);
    cv.rect(18, 96, 22, 2, ochre);
    cv.rect(26, 92, 2, 10, ochre);
    cv.rect(34, 92, 2, 10, ochre);
    for i in 0..8 {
        cv.rect(46 + i * 6, 52 + (i % 2) * 3, 2, 2, white);
    }
    finish(cv, 88, 112)
}

/// A marae atea, the open ground before a meeting house: beaten earth edged with stones, a flat decal anchored at its top.
fn marae_ground() -> Sprite {
    let mut cv = Cv::new(200, 80);
    let earth = ramp([150, 112, 76]);
    cv.ell(100.0, 40.0, 96.0, 36.0, earth[1]);
    cv.ell(100.0, 40.0, 90.0, 32.0, earth[2]);
    for i in 0..120 {
        let (x, y) = (14 + (rnd(i, 1, 11) * 172.0) as i32, 12 + (rnd(i, 2, 11) * 56.0) as i32);
        if cv.opaque(x, y) {
            cv.set(x, y, earth[3]);
        }
    }
    let st = ramp([126, 124, 116]);
    for k in 0..22 {
        let a = k as f32 / 22.0 * std::f32::consts::TAU;
        let (x, y) = (100.0 + a.cos() * 94.0, 40.0 + a.sin() * 34.0);
        cv.rect(x as i32 - 2, y as i32 - 1, 5, 3, st[2]);
        cv.rect(x as i32 - 2, y as i32 - 1, 5, 1, st[3]);
    }
    finish(cv, 100, 2)
}

/// A winged, human-headed bull of stone, a guardian of palace gates.
fn winged_bull() -> Sprite {
    let mut cv = Cv::new(84, 84);
    let st = ramp([218, 192, 150]);
    cv.ell(40.0, 52.0, 24.0, 14.0, st[2]);
    cv.ell(36.0, 47.0, 20.0, 8.0, st[3]);
    for x in [20, 30, 46, 56] {
        cv.rect(x, 58, 5, 16, st[1]);
        cv.rect(x, 72, 6, 3, st[0]);
    }
    // the wing, with feather rows
    let wing: Vec<(f32, f32)> = vec![(22.0, 46.0), (12.0, 18.0), (28.0, 8.0), (48.0, 14.0), (56.0, 40.0)];
    cv.poly_with(&wing, |_, y| if y % 6 < 2 { st[1] } else { st[3] });
    // head, crown and beard
    cv.ell(66.0, 38.0, 9.0, 10.0, st[2]);
    cv.rect(58, 22, 16, 6, [226, 180, 64]);
    cv.rect(60, 16, 12, 6, [226, 180, 64]);
    cv.rect(66, 44, 5, 12, [70, 52, 40]);
    cv.rect(66, 36, 2, 2, [30, 24, 20]);
    cv.rect(10, 48, 4, 10, st[1]);
    finish(cv, 42, 76)
}

/// A shaduf: a counterweighted lever that lifts river water in a bucket.
fn shaduf() -> Sprite {
    let mut cv = Cv::new(64, 70);
    let wood = ramp([128, 92, 58]);
    let mud = ramp([150, 118, 84]);
    cv.rect(20, 52, 24, 14, mud[2]);
    cv.rect(20, 52, 24, 2, mud[3]);
    cv.rect(20, 64, 24, 2, mud[0]);
    cv.rect(28, 20, 4, 36, wood[2]);
    cv.rect(34, 20, 4, 36, wood[1]);
    cv.thick(8.0, 30.0, 56.0, 14.0, 2.0, 2.0, wood[3]);
    cv.ell(56.0, 18.0, 6.0, 6.0, [140, 134, 126]);
    cv.rect(7, 32, 1, 18, [74, 56, 42]);
    cv.rect(2, 50, 10, 9, wood[1]);
    cv.rect(2, 50, 10, 2, wood[3]);
    cv.rect(3, 54, 8, 4, [60, 110, 150]);
    finish(cv, 32, 66)
}

fn elephant() -> Sprite {
    let mut cv = Cv::new(104, 84);
    let sk = ramp([132, 130, 134]);
    cv.blob(46.0, 40.0, 34.0, 24.0, &sk, 21, 0.03);
    cv.blob(78.0, 32.0, 17.0, 17.0, &sk, 22, 0.03);
    // trunk, tusk and ear
    cv.thick(86.0, 38.0, 92.0, 66.0, 6.0, 3.0, sk[2]);
    cv.thick(84.0, 42.0, 98.0, 48.0, 2.0, 1.0, [244, 240, 226]);
    cv.blob(70.0, 30.0, 11.0, 13.0, &sk, 23, 0.04);
    cv.set(84, 26, [30, 26, 30]);
    // legs
    for x in [24, 36, 56, 68] {
        cv.rect(x - 4, 56, 9, 22, sk[1]);
        cv.rect(x - 4, 56, 3, 22, sk[2]);
        cv.rect(x - 4, 76, 9, 2, [210, 204, 190]);
    }
    cv.thick(14.0, 36.0, 10.0, 62.0, 2.0, 1.0, sk[0]);
    // a richly coloured cloth and a canopy
    cv.rect(26, 22, 40, 26, [186, 44, 60]);
    cv.rect(26, 22, 40, 3, [226, 176, 60]);
    cv.rect(26, 46, 40, 3, [226, 176, 60]);
    for i in 0..6 {
        cv.rect(30 + i * 6, 30, 3, 3, [226, 176, 60]);
    }
    finish(cv, 52, 78)
}

/// Broad stone steps running down into the river.
fn ghat_steps() -> Sprite {
    let mut cv = Cv::new(212, 56);
    let st = ramp([218, 186, 132]);
    for i in 0..6 {
        let y = i * 8;
        let inset = i * 3;
        cv.rect(inset, y, 212 - inset * 2, 8, st[if i % 2 == 0 { 2 } else { 1 }]);
        cv.rect(inset, y, 212 - inset * 2, 2, st[3]);
        cv.rect(inset, y + 6, 212 - inset * 2, 2, st[0]);
    }
    for i in 0..80 {
        let (x, y) = (8 + (rnd(i, 1, 70) * 196.0) as i32, (rnd(i, 2, 70) * 48.0) as i32);
        if cv.opaque(x, y) {
            cv.set(x, y, st[if i % 2 == 0 { 0 } else { 3 }]);
        }
    }
    finish(cv, 106, 52)
}

// ---------------------------------------------------------------------------------------------------------------
// china and japan
// ---------------------------------------------------------------------------------------------------------------

fn bricks(cv: &mut Cv, x: i32, y: i32, w: i32, h: i32, pal: &[Rgb; 4], seed: u32) {
    for yy in y..y + h {
        for xx in x..x + w {
            let row = (yy - y) / 5;
            let off = if row % 2 == 0 { 0 } else { 5 };
            let c = if (yy - y) % 5 == 4 {
                pal[0]
            } else if (xx - x + off) % 10 == 9 {
                pal[1]
            } else if rnd(xx, yy, seed) < 0.12 {
                pal[3]
            } else {
                pal[2]
            };
            cv.set(xx, yy, c);
        }
    }
}

/// A stretch of the great wall: brick face, a walkway and a row of battlements.
fn wall_section() -> Sprite {
    let mut cv = Cv::new(250, 92);
    let br = ramp([150, 140, 126]);
    bricks(&mut cv, 0, 26, 250, 62, &br, 31);
    cv.rect(0, 26, 250, 3, br[3]);
    cv.rect(0, 85, 250, 3, br[0]);
    // battlements along the front edge
    for i in 0..16 {
        let x = 2 + i * 15;
        bricks(&mut cv, x, 10, 10, 18, &br, 40 + i as u32);
        cv.rect(x, 10, 10, 2, br[3]);
    }
    cv.rect(0, 26, 250, 2, br[3]);
    // the stone walkway behind
    cv.rect(0, 4, 250, 6, br[1]);
    finish(cv, 125, 88)
}

fn watchtower() -> Sprite {
    let mut cv = Cv::new(88, 150);
    let br = ramp([150, 140, 126]);
    let roof = ramp([70, 118, 104]);
    bricks(&mut cv, 8, 64, 72, 78, &br, 33);
    cv.rect(8, 64, 72, 3, br[3]);
    cv.rect(66, 64, 14, 78, br[1]);
    // arched windows
    for x in [22, 52] {
        cv.rect(x, 84, 14, 22, [34, 30, 32]);
        cv.ell((x + 7) as f32, 84.0, 7.0, 6.0, [34, 30, 32]);
    }
    cv.rect(34, 116, 20, 26, [34, 30, 32]);
    // upper room with red pillars and a green-tiled roof with upturned eaves
    cv.rect(14, 38, 60, 28, [150, 44, 38]);
    for x in [14, 36, 58, 70] {
        cv.rect(x, 38, 4, 28, [196, 62, 50]);
    }
    cv.rect(16, 46, 56, 12, [226, 176, 70]);
    cv.poly_with(&[(0.0, 40.0), (22.0, 16.0), (66.0, 16.0), (88.0, 40.0), (80.0, 36.0), (8.0, 36.0)], |x, y| {
        if (y / 3) % 2 == 0 {
            roof[2]
        } else if x % 6 < 3 {
            roof[3]
        } else {
            roof[1]
        }
    });
    cv.rect(20, 10, 48, 8, roof[2]);
    cv.rect(40, 4, 8, 8, roof[3]);
    finish(cv, 44, 142)
}

/// An imperial hall on a white marble terrace: red pillars, golden doors and a double yellow roof.
fn palace_hall() -> Sprite {
    let mut cv = Cv::new(308, 214);
    let mb = ramp([242, 238, 228]);
    let yel = ramp([226, 178, 56]);
    // three-step marble terrace
    for (i, (x, w)) in [(0, 308), (14, 280), (28, 252)].iter().enumerate() {
        let y = 176 + i as i32 * 12 - 12;
        cv.rect(*x, y + 12, *w, 12, mb[2]);
        cv.rect(*x, y + 12, *w, 2, mb[3]);
        cv.rect(*x, y + 22, *w, 2, mb[1]);
    }
    // red walls, pillars and golden doors
    cv.rect(34, 104, 240, 66, [164, 40, 36]);
    for i in 0..9 {
        let x = 34 + i * 30;
        cv.rect(x, 100, 8, 74, [206, 58, 46]);
        cv.rect(x, 100, 2, 74, [236, 100, 74]);
        cv.rect(x + 6, 100, 2, 74, [130, 28, 28]);
    }
    for x in [104, 130, 156, 182] {
        cv.rect(x, 124, 22, 46, [226, 176, 60]);
        cv.rect(x + 10, 124, 2, 46, [150, 100, 30]);
    }
    cv.rect(30, 94, 248, 8, [60, 120, 150]);
    for i in 0..30 {
        cv.rect(32 + i * 8, 95, 4, 5, [226, 176, 60]);
    }
    // lower and upper roofs with upturned corners
    let roof = |cv: &mut Cv, x0: f32, x1: f32, y0: f32, y1: f32| {
        cv.poly_with(
            &[(x0 - 8.0, y1), (x0 + 16.0, y0), (x1 - 16.0, y0), (x1 + 8.0, y1), (x1, y1 - 4.0), (x0, y1 - 4.0)],
            |x, y| {
                let row = ((y as f32 - y0) / 4.0) as i32;
                if (x + row * 3) % 8 == 7 {
                    yel[1]
                } else if row % 2 == 0 {
                    yel[2]
                } else {
                    yel[3]
                }
            },
        );
        cv.rect(x0 as i32 + 14, y0 as i32 - 3, (x1 - x0) as i32 - 28, 4, yel[3]);
    };
    roof(&mut cv, 20.0, 288.0, 72.0, 98.0);
    roof(&mut cv, 70.0, 238.0, 34.0, 62.0);
    cv.rect(72, 52, 164, 14, [164, 40, 36]);
    for i in 0..6 {
        cv.rect(80 + i * 26, 52, 6, 14, [206, 58, 46]);
    }
    cv.rect(150, 22, 8, 14, yel[3]);
    cv.ell(154.0, 20.0, 6.0, 5.0, yel[2]);
    finish(cv, 154, 200)
}

/// A ceremonial gate: two great posts, a high crossbeam and little tiled roofs. The middle is open.
fn pailou() -> Sprite {
    let mut cv = Cv::new(176, 120);
    let red = ramp([176, 44, 38]);
    let tile = ramp([70, 118, 104]);
    for x in [10, 142] {
        cv.rect(x, 36, 24, 78, red[2]);
        cv.rect(x, 36, 5, 78, red[3]);
        cv.rect(x + 20, 36, 4, 78, red[0]);
        cv.rect(x - 2, 108, 28, 6, [150, 146, 138]);
    }
    cv.rect(8, 36, 160, 12, red[2]);
    cv.rect(8, 36, 160, 2, red[3]);
    cv.rect(24, 40, 128, 6, [226, 176, 60]);
    for (x0, x1) in [(0, 44), (66, 110), (132, 176)] {
        let top = if x0 == 66 { 6 } else { 22 };
        cv.poly_with(
            &[(x0 as f32, 36.0), ((x0 + 12) as f32, top as f32), ((x1 - 12) as f32, top as f32), (x1 as f32, 36.0)],
            |x, y| {
                if (y / 3) % 2 == 0 {
                    tile[2]
                } else if x % 6 < 3 {
                    tile[3]
                } else {
                    tile[1]
                }
            },
        );
    }
    cv.rect(66, 36, 44, 8, red[2]);
    cv.rect(72, 44, 32, 4, [226, 176, 60]);
    finish(cv, 88, 114)
}

fn guardian_lion() -> Sprite {
    let mut cv = Cv::new(48, 66);
    let st = ramp([214, 208, 192]);
    cv.rect(6, 48, 36, 14, st[1]);
    cv.rect(6, 48, 36, 3, st[3]);
    cv.blob(24.0, 34.0, 12.0, 14.0, &st, 61, 0.04);
    cv.blob(24.0, 18.0, 11.0, 11.0, &st, 62, 0.04);
    for x in [16, 20, 24, 28, 32] {
        cv.rect(x, 8, 2, 4, st[3]);
    }
    cv.rect(18, 16, 3, 3, [40, 36, 36]);
    cv.rect(27, 16, 3, 3, [40, 36, 36]);
    cv.rect(20, 24, 8, 4, st[0]);
    cv.ell(34.0, 44.0, 4.0, 4.0, [140, 150, 130]);
    finish(cv, 24, 62)
}

/// One terracotta soldier, standing to attention.
fn warrior(v: u32) -> Sprite {
    let mut cv = Cv::new(30, 66);
    let cl = ramp([176, 128, 94]);
    let h = (v % 3) as i32;
    cv.rect(10, 46 + h, 4, 14 - h, cl[1]);
    cv.rect(16, 46 + h, 4, 14 - h, cl[2]);
    cv.rect(8, 58, 8, 3, cl[0]);
    cv.rect(15, 58, 8, 3, cl[0]);
    cv.rect(8, 22, 15, 26, cl[2]);
    cv.rect(8, 22, 5, 26, cl[3]);
    cv.rect(20, 22, 3, 26, cl[1]);
    // armour plates
    for y in (26..46).step_by(5) {
        cv.rect(9, y, 13, 1, cl[0]);
    }
    cv.rect(5, 24, 4, 20, cl[1]);
    cv.rect(23, 24, 4, 14, cl[1]);
    cv.rect(11, 8, 9, 14, cl[2]);
    cv.rect(11, 8, 3, 14, cl[3]);
    cv.rect(10, 6, 11, 4, cl[1]);
    cv.rect(13, 4, 5, 3, cl[0]);
    cv.rect(13, 12, 2, 1, cl[0]);
    cv.rect(17, 12, 2, 1, cl[0]);
    finish(cv, 15, 60)
}

/// A steep limestone peak crowned with greenery.
fn karst(v: u32) -> Sprite {
    let mut cv = Cv::new(132, 224);
    let st = ramp([150, 150, 138]);
    let top = 26 + (v % 4) as i32 * 10;
    let pts: Vec<(f32, f32)> = vec![
        (12.0, 214.0),
        (22.0, 120.0),
        (34.0, 70.0),
        (52.0, top as f32 + 20.0),
        (66.0, top as f32),
        (86.0, top as f32 + 26.0),
        (98.0, 80.0),
        (112.0, 130.0),
        (122.0, 214.0),
    ];
    cv.poly_with(&pts, |x, y| {
        let u = (x - 12) as f32 / 110.0;
        let c = st[if u < 0.3 {
            3
        } else if u < 0.65 {
            2
        } else {
            1
        }];
        if (x * 3 + y / 3 + (x / 7) * 5) % 13 == 0 { shade(c, 0.82) } else { c }
    });
    // greenery on the ledges and the summit
    let g = ramp([70, 130, 74]);
    cv.blob(66.0, (top + 6) as f32, 22.0, 9.0, &g, 71 + v, 0.1);
    cv.blob(30.0, 120.0, 8.0, 5.0, &g, 72, 0.1);
    cv.blob(104.0, 140.0, 8.0, 5.0, &g, 73, 0.1);
    cv.blob(50.0, 176.0, 10.0, 5.0, &g, 74, 0.1);
    // a tiny pavilion on top
    cv.rect(62, top - 8, 8, 6, [176, 44, 38]);
    cv.rect(58, top - 11, 16, 3, [70, 118, 104]);
    finish(cv, 66, 214)
}

fn raft() -> Sprite {
    let mut cv = Cv::new(124, 70);
    let bam = ramp([188, 176, 84]);
    for i in 0..6 {
        let y = 34 + i * 4;
        cv.rect(8 + i, y, 100, 4, bam[if i % 2 == 0 { 2 } else { 1 }]);
        cv.rect(8 + i, y, 100, 1, bam[3]);
        for x in (20..108).step_by(22) {
            cv.rect(x + i, y, 1, 4, bam[0]);
        }
    }
    for y in [38, 50] {
        cv.rect(14, y, 96, 2, [120, 84, 52]);
    }
    // a pole, a low canopy of woven bamboo and a lantern
    cv.rect(108, 6, 2, 50, [110, 80, 50]);
    cv.poly(&[(30.0, 30.0), (46.0, 14.0), (84.0, 14.0), (100.0, 30.0)], [150, 130, 60]);
    for x in (40..92).step_by(6) {
        cv.rect(x, 16, 1, 14, [110, 94, 44]);
    }
    cv.rect(100, 12, 6, 8, [196, 50, 40]);
    finish(cv, 62, 52)
}

/// A snowcapped cone of a mountain above a belt of forest.
fn fuji() -> Sprite {
    let mut cv = Cv::new(430, 258);
    let slope = ramp([104, 120, 160]);
    let snow = ramp([236, 242, 252]);
    for y in 16..244 {
        let t = (y - 16) as f32 / 228.0;
        let half = 10.0 + t.powf(1.45) * 204.0;
        for x in (215.0 - half) as i32..(215.0 + half) as i32 {
            let u = (x as f32 - (215.0 - half)) / (half * 2.0);
            let mut c = slope[if u < 0.3 {
                3
            } else if u < 0.62 {
                2
            } else {
                1
            }];
            // the snow line is ragged and comes down in streaks
            let line =
                74.0 + (vnoise(x as f32 / 9.0, 1.0, 5) - 0.5) * 36.0 + ((x as f32 / 6.0).sin() * 6.0).max(0.0) * 2.0;
            if (y as f32) < line {
                c = snow[if u < 0.35 {
                    3
                } else if u < 0.65 {
                    2
                } else {
                    1
                }];
            } else if y < 200 && vnoise(x as f32 / 5.0, y as f32 / 30.0, 9) > 0.7 {
                c = shade(c, 0.88);
            }
            cv.set(x, y, c);
        }
    }
    // dark pine forest hugging the base
    let g = ramp([40, 90, 70]);
    for i in 0..44 {
        let x = 12.0 + i as f32 * 9.4;
        cv.blob(x, 232.0 - rnd(i, 1, 81) * 8.0, 11.0, 12.0, &g, 80 + i as u32, 0.1);
    }
    // a band of mist across the foot of the slope
    for y in 200..230 {
        for x in 0..430 {
            if vnoise(x as f32 / 20.0, y as f32 / 4.0, 6) > 0.62 && cv.opaque(x, y) {
                cv.set(x, y, [214, 226, 238]);
            }
        }
    }
    finish(cv, 215, 244)
}

/// A white castle: a steep stone base and tiers of whitewashed walls under dark gabled roofs.
fn castle() -> Sprite {
    let mut cv = Cv::new(292, 240);
    let wh = ramp([248, 246, 240]);
    let gr = ramp([88, 92, 104]);
    let st = ramp([140, 134, 124]);
    // base: a battered stone wall
    cv.poly_with(&[(0.0, 234.0), (14.0, 176.0), (278.0, 176.0), (292.0, 234.0)], |x, y| {
        let row = (y - 176) / 6;
        let off = if row % 2 == 0 { 0 } else { 6 };
        if (y - 176) % 6 == 5 {
            st[0]
        } else if (x + off) % 12 == 11 {
            st[1]
        } else if x < 100 {
            st[3]
        } else {
            st[2]
        }
    });
    let tiers = [(24, 128, 244, 50), (62, 84, 168, 46), (98, 42, 96, 44)];
    for (x, y, w, h) in tiers {
        cv.rect(x, y, w, h, wh[2]);
        cv.rect(x, y, 6, h, wh[3]);
        cv.rect(x + w - 8, y, 8, h, wh[1]);
        for i in 0..(w / 40) {
            cv.rect(x + 14 + i * 40, y + 18, 12, 14, [52, 52, 64]);
            cv.rect(x + 14 + i * 40, y + 18, 12, 2, wh[0]);
        }
        // a dark curved-gable roof
        cv.poly_with(
            &[
                ((x - 12) as f32, (y + 2) as f32),
                ((x + 8) as f32, (y - 20) as f32),
                ((x + w - 8) as f32, (y - 20) as f32),
                ((x + w + 12) as f32, (y + 2) as f32),
            ],
            |xx, yy| {
                if (yy / 3) % 2 == 0 {
                    gr[2]
                } else if xx % 6 < 3 {
                    gr[3]
                } else {
                    gr[1]
                }
            },
        );
        cv.rect(x - 12, y, w + 24, 3, gr[0]);
    }
    // the gold dolphin finials on the top ridge
    cv.rect(100, 12, 90, 3, gr[3]);
    for x in [96, 188] {
        cv.rect(x, 4, 4, 10, [226, 176, 60]);
    }
    cv.rect(138, 186, 20, 48, [52, 40, 40]);
    finish(cv, 146, 232)
}

fn tea_house() -> Sprite {
    let mut cv = Cv::new(128, 96);
    let wood = ramp([128, 92, 60]);
    let thatch = ramp([200, 170, 90]);
    cv.rect(12, 46, 104, 38, wood[2]);
    cv.rect(12, 46, 104, 3, wood[3]);
    cv.rect(12, 80, 104, 4, wood[0]);
    for x in (12..116).step_by(26) {
        cv.rect(x, 48, 3, 34, wood[0]);
    }
    // paper sliding doors
    for x in [20, 46, 72, 92] {
        cv.rect(x, 54, 20, 26, [246, 238, 214]);
        cv.rect(x + 10, 54, 1, 26, wood[1]);
        for y in [60, 68, 74] {
            cv.rect(x, y, 20, 1, wood[1]);
        }
    }
    cv.poly_with(&[(2.0, 50.0), (24.0, 14.0), (104.0, 14.0), (126.0, 50.0)], |x, y| {
        let row = (y - 14) / 4;
        let off = if row % 2 == 0 { 0 } else { 3 };
        if (y - 14) % 4 == 3 {
            thatch[0]
        } else if (x + off) % 7 == 0 {
            thatch[1]
        } else if x < 60 {
            thatch[3]
        } else {
            thatch[2]
        }
    });
    cv.rect(22, 12, 84, 3, thatch[3]);
    finish(cv, 64, 88)
}

// ---------------------------------------------------------------------------------------------------------------
// the southern lands
// ---------------------------------------------------------------------------------------------------------------

/// A ghost gum: a pale, mottled trunk with crooked limbs and loose clumps of grey-green leaves.
fn gum(v: u32) -> Sprite {
    let mut cv = Cv::new(104, 120);
    let bark = ramp([222, 214, 192]);
    let leaf = ramp([92, 134, 104]);
    let lean = (v % 3) as f32 * 3.0 - 3.0;
    let top = (52.0 + lean, 56.0);
    cv.thick(52.0, 116.0, top.0, top.1, 7.0, 4.0, bark[2]);
    cv.thick(50.0, 116.0, top.0 - 2.0, top.1, 3.0, 2.0, bark[3]);
    cv.thick(55.0, 116.0, top.0 + 2.0, top.1, 3.0, 2.0, bark[1]);
    for i in 0..12 {
        let (x, y) = (48 + (rnd(i, 1, 90 + v) * 7.0) as i32, 66 + (rnd(i, 2, 90 + v) * 46.0) as i32);
        cv.rect(x, y, 2, 3, if i % 2 == 0 { [208, 168, 138] } else { [176, 168, 148] });
    }
    let limbs = [(20.0, 38.0), (84.0, 34.0), (38.0, 20.0), (68.0, 18.0)];
    for (i, (lx, ly)) in limbs.iter().enumerate() {
        let from = (top.0, top.1 + 4.0 - (i as f32) * 3.0);
        cv.thick(from.0, from.1, *lx, *ly, 3.0, 2.0, bark[2]);
    }
    for (i, (lx, ly)) in limbs.iter().enumerate() {
        cv.blob(*lx, *ly + 2.0, 16.0, 8.0, &leaf, 100 + v + i as u32, 0.22);
        cv.blob(*lx - 5.0, *ly + 7.0, 9.0, 5.0, &leaf, 110 + v + i as u32, 0.25);
    }
    cv.blob(top.0, top.1 - 12.0, 18.0, 8.0, &leaf, 120 + v, 0.2);
    finish(cv, 52, 116)
}

/// A termite mound: a rough red spire with ribs.
fn termite(v: u32) -> Sprite {
    let mut cv = Cv::new(44, 84);
    let c = ramp([176, 86, 48]);
    let h = 52.0 + (v % 3) as f32 * 8.0;
    let base = 80.0;
    cv.poly_with(
        &[
            (2.0, base),
            (10.0, base - h * 0.55),
            (17.0, base - h),
            (23.0, base - h * 0.85),
            (28.0, base - h * 0.5),
            (42.0, base),
        ],
        |x, y| {
            let streak = (x * 3 + y / 4) % 7;
            if x < 16 {
                c[3]
            } else if x > 28 || streak == 0 {
                c[1]
            } else {
                c[2]
            }
        },
    );
    for i in 0..9 {
        let (x, y) = (8 + (rnd(i, 1, 70 + v) * 28.0) as i32, (base - h * 0.8 + rnd(i, 2, 70 + v) * h * 0.75) as i32);
        if cv.opaque(x, y) {
            cv.rect(x, y, 3, 1, c[0]);
        }
    }
    finish(cv, 22, 80)
}

/// A great red monolith rising from the plain: fluted flanks, a rounded back and old paintings at its foot.
fn monolith() -> Sprite {
    let mut cv = Cv::new(540, 190);
    let c = ramp([176, 78, 44]);
    let base = 176;
    for x in 8..532 {
        let u = (x as f32 - 270.0) / 262.0;
        let bump = (vnoise(x as f32 / 22.0, 1.0, 13) - 0.5) * 16.0 + ((x as f32) / 9.0).sin() * 2.0;
        let h = 128.0 * (1.0 - u * u).max(0.0).powf(0.42) + bump * (1.0 - u * u);
        let top = base - h as i32;
        for y in top..base {
            let depth = (y - top) as f32 / h.max(1.0);
            // light from the upper left; vertical flutes run down the flank
            let flute = vnoise(x as f32 / 7.0, y as f32 / 70.0, 14);
            let lit = (-u * 0.55 + 0.75 - depth * 0.3 + (flute - 0.5) * 0.6).clamp(0.0, 1.0);
            let ix = if lit > 0.72 {
                3
            } else if lit > 0.45 {
                2
            } else if lit > 0.2 {
                1
            } else {
                0
            };
            let mut col = c[ix];
            if flute > 0.78 && depth > 0.1 {
                col = shade(col, 0.82);
            }
            if y == top || y == top + 1 {
                col = shade(c[3], 1.08);
            }
            cv.set(x, y, col);
        }
    }
    // ochre paintings on the sheltered lower wall: concentric rings joined by lines, and rows of dots
    let ochre: Rgb = [232, 196, 130];
    let white: Rgb = [240, 232, 214];
    for (cx, cy) in [(180, 150), (232, 146), (300, 152)] {
        for r in [2, 4, 6] {
            for k in 0..(r * 8) {
                let a = k as f32 / (r * 8) as f32 * std::f32::consts::TAU;
                cv.set(cx + (a.cos() * r as f32).round() as i32, cy + (a.sin() * r as f32).round() as i32, ochre);
            }
        }
        cv.set(cx, cy, white);
    }
    cv.line(186, 150, 226, 146, ochre);
    cv.line(238, 146, 294, 152, ochre);
    for i in 0..14 {
        cv.set(200 + i * 5, 166 + (i % 2), white);
    }
    // scrub at the foot
    let g = ramp([96, 112, 64]);
    for i in 0..60 {
        let x = 10.0 + rnd(i, 1, 15) * 520.0;
        cv.blob(x, 176.0 - rnd(i, 2, 15) * 4.0, 8.0 + rnd(i, 3, 15) * 6.0, 4.0, &g, 140 + i as u32, 0.2);
    }
    finish(cv, 270, 180)
}

/// A tussock of spinifex: a dome of stiff spines.
fn spinifex(v: u32) -> Sprite {
    let mut cv = Cv::new(44, 30);
    let c = ramp([190, 176, 96]);
    for i in 0..26 {
        let a = -std::f32::consts::PI * (0.08 + 0.84 * (i as f32 / 25.0));
        let len = 12.0 + rnd(i, 1, 40 + v) * 6.0;
        cv.line(22, 26, 22 + (a.cos() * len) as i32, 26 + (a.sin() * len) as i32, c[(i % 3 + 1) as usize]);
    }
    cv.rect(20, 24, 5, 3, c[0]);
    finish(cv, 22, 27)
}

/// A sailing canoe with an outrigger float and a crab-claw sail.
fn outrigger() -> Sprite {
    let mut cv = Cv::new(150, 100);
    let wood = ramp([132, 90, 56]);
    cv.poly_with(&[(10.0, 66.0), (24.0, 80.0), (110.0, 80.0), (136.0, 62.0), (116.0, 70.0), (26.0, 70.0)], |_, y| {
        if y < 72 {
            wood[3]
        } else if y < 77 {
            wood[2]
        } else {
            wood[1]
        }
    });
    cv.rect(24, 70, 92, 2, wood[0]);
    // outrigger: two poles to a slim float on the sea side
    cv.thick(50.0, 72.0, 46.0, 90.0, 2.0, 2.0, wood[1]);
    cv.thick(92.0, 72.0, 96.0, 90.0, 2.0, 2.0, wood[1]);
    cv.poly(&[(26.0, 90.0), (40.0, 95.0), (104.0, 95.0), (118.0, 90.0), (104.0, 92.0), (40.0, 92.0)], wood[2]);
    // mast and a crab-claw sail in rust-red and cream
    cv.rect(70, 8, 3, 64, wood[1]);
    cv.rect(70, 8, 1, 64, wood[3]);
    cv.poly_with(&[(72.0, 10.0), (110.0, 6.0), (122.0, 24.0), (96.0, 58.0), (72.0, 66.0)], |x, y| {
        if (x + y / 2) % 14 < 4 { [196, 92, 52] } else { [238, 226, 196] }
    });
    cv.poly_with(&[(70.0, 12.0), (36.0, 8.0), (26.0, 28.0), (50.0, 56.0), (70.0, 64.0)], |x, y| {
        if (x + y / 2) % 14 < 4 { [176, 78, 44] } else { [226, 212, 180] }
    });
    finish(cv, 70, 78)
}

// ---------------------------------------------------------------------------------------------------------------
// the jungle and the Pacific
// ---------------------------------------------------------------------------------------------------------------

/// A sunken ball court: two long walls at the sides, a back wall with a stone ring, a sandy floor between.
fn ball_court() -> Sprite {
    let mut cv = Cv::new(288, 150);
    let st = ramp([196, 190, 160]);
    let moss = ramp([88, 128, 66]);
    // floor
    cv.rect(16, 82, 256, 66, [214, 190, 140]);
    for x in (16..272).step_by(8) {
        cv.rect(x, 84 + (x / 8 % 3), 4, 1, [196, 170, 120]);
    }
    cv.rect(16, 112, 256, 2, [186, 160, 112]);
    // back wall: block face with a carved band and a ring
    bricks(&mut cv, 0, 44, 288, 38, &st, 91);
    cv.rect(0, 28, 288, 16, st[3]);
    cv.rect(0, 28, 288, 2, shade(st[3], 1.1));
    for i in 0..24 {
        cv.rect(4 + i * 12, 34, 7, 6, st[1]);
    }
    for k in 0..40 {
        let a = k as f32 / 40.0 * std::f32::consts::TAU;
        for r in [8.0f32, 9.0, 10.0] {
            cv.set(144 + (a.cos() * r) as i32, 62 + (a.sin() * r) as i32, [222, 216, 190]);
        }
    }
    // side walls: sloped faces that step down toward the court
    for (x0, lit) in [(0, true), (272, false)] {
        bricks(&mut cv, x0, 44, 16, 104, &st, 92 + x0 as u32);
        cv.rect(x0, 28, 16, 18, if lit { st[3] } else { st[2] });
        cv.rect(x0 + if lit { 14 } else { 0 }, 44, 2, 104, st[0]);
    }
    for i in 0..14 {
        let (x, y) = ((rnd(i, 1, 93) * 280.0) as i32, 30 + (rnd(i, 2, 93) * 100.0) as i32);
        cv.blob(x as f32, y as f32, 6.0, 3.0, &moss, 94 + i as u32, 0.2);
    }
    finish(cv, 144, 148)
}

/// A round observatory tower on a stepped square base, with a dome and narrow sighting windows.
fn observatory() -> Sprite {
    let mut cv = Cv::new(150, 214);
    let st = ramp([200, 194, 166]);
    let moss = ramp([88, 128, 66]);
    for (i, (x, w)) in [(0, 150), (10, 130), (22, 106)].iter().enumerate() {
        let y = 196 - i as i32 * 12;
        cv.rect(*x, y - 12, *w, 14, st[2]);
        cv.rect(*x, y - 12, *w, 2, st[3]);
        cv.rect(*x, y, *w, 2, st[0]);
    }
    // the cylinder, shaded across its width
    for x in 36..114 {
        let u = (x - 36) as f32 / 78.0;
        let c = if u < 0.25 {
            st[3]
        } else if u < 0.6 {
            st[2]
        } else if u < 0.85 {
            st[1]
        } else {
            st[0]
        };
        for y in 84..160 {
            cv.set(x, y, if (y / 6 + x / 13) % 7 == 0 { shade(c, 0.94) } else { c });
        }
    }
    cv.rect(32, 118, 86, 6, st[3]);
    cv.rect(32, 124, 86, 2, st[0]);
    // windows and a doorway
    for (x, y) in [(58, 94), (84, 94), (96, 132)] {
        cv.rect(x, y, 5, 14, [36, 30, 30]);
    }
    cv.rect(66, 134, 18, 26, [36, 30, 30]);
    // the dome
    for y in 52..86 {
        let k = (y - 52) as f32 / 34.0;
        let half = (1.0 - (1.0 - k).powi(2)).sqrt() * 42.0;
        for x in (75.0 - half) as i32..(75.0 + half) as i32 {
            let u = (x as f32 - (75.0 - half)) / (half * 2.0).max(1.0);
            cv.set(
                x,
                y,
                if u < 0.3 {
                    st[3]
                } else if u < 0.7 {
                    st[2]
                } else {
                    st[1]
                },
            );
        }
    }
    cv.rect(72, 40, 6, 14, st[1]);
    cv.rect(68, 38, 14, 4, st[3]);
    for i in 0..8 {
        let (x, y) = (30 + (rnd(i, 1, 95) * 90.0) as i32, 90 + (rnd(i, 2, 95) * 70.0) as i32);
        cv.blob(x as f32, y as f32, 5.0, 3.0, &moss, 96 + i as u32, 0.2);
    }
    finish(cv, 75, 198)
}

/// A carved meeting house seen from the front: a wide gable with red and white scrollwork on dark timber.
fn wharenui() -> Sprite {
    let mut cv = Cv::new(240, 160);
    let wood = ramp([92, 58, 40]);
    let red = ramp([176, 48, 36]);
    // wall and porch floor
    cv.rect(8, 82, 224, 64, wood[2]);
    for x in (8..232).step_by(14) {
        cv.rect(x, 82, 2, 64, wood[0]);
    }
    cv.rect(0, 144, 240, 8, wood[1]);
    cv.rect(0, 144, 240, 2, wood[3]);
    // the gable: a steep triangle of dark timber with carved panels, framed by red bargeboards
    cv.poly_with(&[(2.0, 84.0), (120.0, 8.0), (238.0, 84.0)], |x, y| {
        if (x * 7 + y * 3) % 23 == 0 {
            wood[1]
        } else if x < 120 {
            wood[2]
        } else {
            wood[1]
        }
    });
    cv.thick(2.0, 86.0, 120.0, 8.0, 5.0, 5.0, red[2]);
    cv.thick(238.0, 86.0, 120.0, 8.0, 5.0, 5.0, red[1]);
    cv.thick(6.0, 88.0, 120.0, 14.0, 1.0, 1.0, [244, 236, 220]);
    cv.thick(234.0, 88.0, 120.0, 14.0, 1.0, 1.0, [244, 236, 220]);
    // scrollwork: spirals in a row beneath the apex and along the eaves
    let spiral = |cv: &mut Cv, cx: i32, cy: i32, r: f32, c: Rgb| {
        for k in 0..60 {
            let t = k as f32 / 60.0;
            let a = t * 9.0;
            let rr = r * (1.0 - t * 0.9);
            cv.set(cx + (a.cos() * rr) as i32, cy + (a.sin() * rr) as i32, c);
        }
    };
    for (cx, cy) in [(120, 40), (96, 56), (144, 56), (72, 68), (168, 68), (48, 76), (192, 76)] {
        spiral(&mut cv, cx, cy, 8.0, [226, 80, 60]);
        spiral(&mut cv, cx, cy + 1, 5.0, [244, 236, 220]);
    }
    // a carved central post, a doorway and two small windows, framed by porch posts
    cv.rect(116, 14, 8, 130, red[2]);
    cv.rect(116, 14, 2, 130, red[3]);
    cv.rect(100, 96, 40, 48, [30, 22, 22]);
    cv.rect(96, 92, 4, 52, red[2]);
    cv.rect(140, 92, 4, 52, red[2]);
    cv.rect(96, 90, 48, 4, red[2]);
    for x in [40, 180] {
        cv.rect(x, 100, 22, 18, [30, 22, 22]);
        cv.rect(x - 2, 98, 26, 3, red[2]);
    }
    for x in [8, 226] {
        cv.rect(x, 70, 6, 76, red[2]);
        cv.rect(x, 70, 2, 76, red[3]);
        cv.ell((x + 3) as f32, 66.0, 6.0, 7.0, wood[3]);
    }
    // a pair of white shell eyes on each face
    for x in [4, 10, 222, 228] {
        cv.rect(x, 64, 2, 2, [244, 244, 236]);
    }
    finish(cv, 120, 148)
}

/// A raised storehouse on four posts with a carved front.
fn pataka() -> Sprite {
    let mut cv = Cv::new(92, 120);
    let wood = ramp([100, 64, 42]);
    let red = ramp([176, 48, 36]);
    for x in [12, 28, 56, 72] {
        cv.rect(x, 78, 6, 38, wood[1]);
        cv.rect(x, 78, 2, 38, wood[3]);
    }
    cv.rect(8, 70, 76, 10, wood[0]);
    cv.rect(10, 34, 72, 38, wood[2]);
    cv.rect(10, 34, 72, 2, wood[3]);
    for x in (10..82).step_by(9) {
        cv.rect(x, 36, 1, 34, wood[0]);
    }
    cv.rect(38, 46, 16, 24, [30, 22, 22]);
    cv.poly(&[(4.0, 38.0), (46.0, 8.0), (88.0, 38.0)], red[2]);
    cv.poly(&[(12.0, 38.0), (46.0, 14.0), (80.0, 38.0)], wood[2]);
    for (cx, cy) in [(46, 26), (30, 32), (62, 32)] {
        for k in 0..30 {
            let t = k as f32 / 30.0;
            let a = t * 7.0;
            cv.set(cx + (a.cos() * 5.0 * (1.0 - t)) as i32, cy + (a.sin() * 5.0 * (1.0 - t)) as i32, [244, 236, 220]);
        }
    }
    cv.rect(44, 6, 4, 10, red[2]);
    finish(cv, 46, 116)
}

/// A tall carved post: stacked faces with shell eyes and a protruding tongue.
fn carved_pole(v: u32) -> Sprite {
    let mut cv = Cv::new(30, 96);
    let wood = ramp([108, 66, 42]);
    let red = ramp([176, 48, 36]);
    cv.rect(8, 8, 14, 84, wood[2]);
    cv.rect(8, 8, 3, 84, wood[3]);
    cv.rect(19, 8, 3, 84, wood[1]);
    for i in 0..4 {
        let y = 14 + i * 20;
        cv.rect(6, y, 18, 15, wood[if (i + v as i32) % 2 == 0 { 2 } else { 1 }]);
        cv.rect(9, y + 4, 4, 3, [244, 244, 236]);
        cv.rect(17, y + 4, 4, 3, [244, 244, 236]);
        cv.set(10, y + 5, [20, 16, 16]);
        cv.set(18, y + 5, [20, 16, 16]);
        cv.rect(11, y + 10, 8, 2, red[2]);
        cv.rect(13, y + 12, 4, 3, red[3]);
        cv.rect(6, y, 18, 1, wood[0]);
    }
    cv.ell(15.0, 8.0, 8.0, 6.0, wood[3]);
    cv.rect(10, 4, 2, 3, [244, 244, 236]);
    cv.rect(18, 4, 2, 3, [244, 244, 236]);
    finish(cv, 15, 92)
}

/// A run of pointed timber stakes lashed to a crossbeam.
fn palisade() -> Sprite {
    let mut cv = Cv::new(164, 80);
    let wood = ramp([120, 84, 56]);
    for i in 0..14 {
        let x = 2 + i * 11;
        let top = 8 + (rnd(i, 1, 97) * 10.0) as i32;
        cv.poly(
            &[
                (x as f32, 74.0),
                (x as f32, (top + 8) as f32),
                ((x + 4) as f32, top as f32),
                ((x + 9) as f32, (top + 8) as f32),
                ((x + 9) as f32, 74.0),
            ],
            wood[2],
        );
        cv.rect(x, top + 8, 3, 66 - top, wood[3]);
        cv.rect(x + 7, top + 8, 2, 66 - top, wood[1]);
        if i % 4 == 2 {
            cv.rect(x + 2, top + 12, 5, 3, [244, 244, 236]);
            cv.rect(x + 3, top + 18, 3, 3, red_dot());
        }
    }
    cv.rect(0, 30, 164, 4, wood[0]);
    cv.rect(0, 52, 164, 4, wood[0]);
    cv.rect(0, 30, 164, 1, wood[3]);
    finish(cv, 82, 74)
}

fn red_dot() -> Rgb {
    [176, 48, 36]
}

/// A tree fern: a dark fibrous trunk under a wheel of arching fronds.
fn tree_fern(v: u32) -> Sprite {
    let mut cv = Cv::new(112, 110);
    let trunk = ramp([84, 62, 44]);
    let g = ramp([46, 138, 66]);
    let h = 44 + (v % 3) as i32 * 8;
    cv.thick(56.0, 106.0, 56.0 + (v % 3) as f32 * 2.0 - 2.0, (106 - h) as f32, 5.0, 4.0, trunk[2]);
    for y in (106 - h..106).step_by(4) {
        cv.rect(52, y, 9, 1, trunk[0]);
    }
    let (cx, cy) = (56.0 + (v % 3) as f32 * 2.0 - 2.0, (106 - h) as f32);
    for k in 0..12 {
        let a = k as f32 / 12.0 * std::f32::consts::TAU;
        let len = 40.0 + rnd(k, 1, 98 + v) * 8.0;
        // each frond rises, then droops: a quadratic curve of short strokes
        let mut prev = (cx, cy);
        for step in 1..=10 {
            let t = step as f32 / 10.0;
            let (x, y) = (cx + a.cos() * len * t, cy + a.sin() * len * 0.5 * t - (t * (1.0 - t)) * 28.0 + t * t * 14.0);
            cv.thick(prev.0, prev.1, x, y, 2.0 - t * 1.0, 1.5, g[if a.cos() < 0.0 { 3 } else { 2 }]);
            // pinnae: little teeth along the frond
            if step % 2 == 0 {
                cv.line(x as i32, y as i32, x as i32 - 2, y as i32 + 3, g[1]);
                cv.line(x as i32, y as i32, x as i32 + 2, y as i32 + 3, g[1]);
            }
            prev = (x, y);
        }
    }
    cv.blob(cx, cy, 6.0, 4.0, &g, 99 + v, 0.1);
    finish(cv, 56, 106)
}

/// A giant kauri: a pale, straight, branchless column with a small dark crown very high up.
fn kauri(v: u32) -> Sprite {
    let mut cv = Cv::new(130, 250);
    let bark = ramp([150, 140, 124]);
    let leaf = ramp([58, 112, 64]);
    for y in 40..244 {
        let t = (y - 40) as f32 / 204.0;
        let half = 9.0 + t.powi(8) * 14.0 + (vnoise(y as f32 / 6.0, 1.0, 100 + v) - 0.5) * 2.0;
        for x in (65.0 - half) as i32..(65.0 + half) as i32 {
            let u = (x as f32 - (65.0 - half)) / (half * 2.0);
            let mut c = if u < 0.25 {
                bark[3]
            } else if u < 0.6 {
                bark[2]
            } else if u < 0.85 {
                bark[1]
            } else {
                bark[0]
            };
            if rnd(x, y / 5, 101 + v) < 0.14 {
                c = shade(c, 0.86);
            }
            cv.set(x, y, c);
        }
    }
    // a few stubs and a broad crown
    cv.thick(56.0, 70.0, 34.0, 56.0, 3.0, 2.0, bark[1]);
    cv.thick(74.0, 64.0, 96.0, 50.0, 3.0, 2.0, bark[1]);
    for (dx, dy, rx, ry) in [
        (-30.0, 34.0, 26.0, 14.0),
        (30.0, 30.0, 26.0, 14.0),
        (0.0, 18.0, 34.0, 16.0),
        (-14.0, 8.0, 24.0, 12.0),
        (16.0, 6.0, 24.0, 12.0),
    ] {
        cv.blob(65.0 + dx, 22.0 + dy, rx, ry, &leaf, 102 + v + dx as u32, 0.16);
    }
    finish(cv, 65, 244)
}

/// A gateway of two great coral-stone uprights capped by a single lintel.
fn stone_gate() -> Sprite {
    let mut cv = Cv::new(180, 140);
    let st = ramp([226, 218, 196]);
    let moss = ramp([88, 128, 66]);
    for x0 in [10, 142] {
        for y in 18..134 {
            let wob = ((y as f32 / 9.0).sin() * 1.5) as i32;
            for x in (x0 + wob)..(x0 + 28 + wob) {
                let u = (x - x0 - wob) as f32 / 28.0;
                let c = if u < 0.3 {
                    st[3]
                } else if u < 0.7 {
                    st[2]
                } else {
                    st[1]
                };
                cv.set(x, y, if rnd(x, y, 103) < 0.08 { shade(c, 0.88) } else { c });
            }
        }
    }
    // lintel: a long block resting in notches cut into the uprights, with a groove along its length
    cv.rect(0, 4, 180, 22, st[2]);
    cv.rect(0, 4, 180, 3, st[3]);
    cv.rect(0, 22, 180, 4, st[1]);
    cv.rect(0, 14, 180, 2, st[0]);
    for i in 0..10 {
        let (x, y) = ((rnd(i, 1, 104) * 170.0) as i32, 8 + (rnd(i, 2, 104) * 120.0) as i32);
        cv.blob(x as f32, y as f32, 6.0, 3.0, &moss, 105 + i as u32, 0.2);
    }
    finish(cv, 90, 134)
}

/// A great war canoe: a long dark hull with a carved, curling prow, a tall stern post with feathers and a row of paddles.
fn waka() -> Sprite {
    let mut cv = Cv::new(200, 100);
    let wood = ramp([104, 62, 40]);
    let red = ramp([176, 48, 36]);
    let hull: Vec<(f32, f32)> =
        vec![(24.0, 66.0), (44.0, 84.0), (150.0, 84.0), (180.0, 62.0), (156.0, 72.0), (46.0, 72.0)];
    cv.poly_with(&hull, |_, y| {
        if y < 74 {
            wood[3]
        } else if y < 79 {
            wood[2]
        } else {
            wood[1]
        }
    });
    cv.rect(44, 72, 110, 2, red[2]);
    cv.rect(44, 78, 110, 1, [244, 236, 220]);
    // carved prow curling up and over
    cv.thick(26.0, 66.0, 12.0, 40.0, 5.0, 4.0, wood[2]);
    cv.thick(12.0, 40.0, 24.0, 28.0, 4.0, 3.0, wood[2]);
    cv.ell(26.0, 32.0, 5.0, 5.0, red[2]);
    cv.rect(24.0 as i32, 30, 2, 2, [244, 244, 236]);
    // stern post with a plume of white feathers
    cv.thick(178.0, 62.0, 186.0, 24.0, 4.0, 3.0, wood[2]);
    for i in 0..6 {
        cv.thick(186.0, 26.0, 176.0 + i as f32 * 4.0, 6.0 + (i % 2) as f32 * 4.0, 1.5, 1.0, [244, 244, 236]);
    }
    // paddlers' blades resting along the side
    for i in 0..9 {
        let x = 54 + i * 11;
        cv.thick(x as f32, 62.0, (x + 2) as f32, 88.0, 1.5, 1.5, wood[1]);
        cv.rect(x, 86, 5, 6, wood[3]);
    }
    finish(cv, 100, 80)
}

pub fn sprite(k: Kind, v: u32) -> Sprite {
    use Kind::*;
    match k {
        ForestTree => leafy(v, [38, 96, 52], [92, 66, 46], 0.85 + (v % 4) as f32 * 0.09),
        Cherry => leafy(v, [226, 110, 156], [86, 58, 50], 0.8 + (v % 3) as f32 * 0.1),
        Pine => pine(v, false, [34, 92, 62]),
        SnowPine => pine(v, true, [40, 96, 84]),
        Palm => palm(v),
        Cypress => cypress(v),
        Olive => olive(v),
        Bamboo => bamboo(v),
        Jungle => jungle(v),
        Bush => bush(v, [40, 100, 56], if v % 3 == 0 { Some([240, 120, 150]) } else { None }),
        Fern => fern(v),
        Rock => rock(v, false, [128, 126, 128], false),
        Boulder => rock(v, true, [120, 118, 122], false),
        SandRock => rock(v, true, [196, 156, 100], false),
        SnowRock => rock(v, v % 2 == 0, [128, 124, 130], true),
        Longhouse => longhouse(),
        Longboat => longboat(),
        Runestone => runestone(v),
        Barrel => barrel(),
        Pyramid => pyramid(200, 130, v),
        SmallPyramid => pyramid(104, 70, v),
        Obelisk => obelisk(),
        MudHut => mudhut(),
        Column => column(false, [232, 228, 214]),
        BrokenColumn => column(true, [232, 228, 214]),
        Temple => temple(v),
        Villa => villa(),
        Colosseum => colosseum(500),
        Fountain => fountain(),
        Statue => statue(v),
        Amphora => amphora([186, 92, 56]),
        Torii => torii(),
        Pagoda => pagoda(),
        Lantern => lantern(),
        Stupa => stupa(),
        Flags => flags(),
        ManiWall => mani(),
        MayaPyramid => maya_pyramid(),
        Stela => stela(v),
        BallCourt => ball_court(),
        Observatory => observatory(),
        Wharenui => wharenui(),
        Pataka => pataka(),
        CarvedPole => carved_pole(v),
        Palisade => palisade(),
        TreeFern => tree_fern(v),
        Kauri => kauri(v),
        StoneGate => stone_gate(),
        Waka => waka(),
        Dzong => dzong(),
        PrayerWheels => prayer_wheels(),
        Yak => yak(),
        Moai => moai(v),
        MoaiRow => moai_row(),
        Gopuram => gopuram(),
        Shaduf => shaduf(),
        Ziggurat => ziggurat(),
        GlazedGate => glazed_gate(),
        WingedBull => winged_bull(),
        Tipi => tipi(),
        Bison => bison(),
        Mesa => mesa(),
        Igloo => igloo(),
        Canoe => canoe(),
        ShipMound => ship_mound(),
        Bathhouse => bathhouse(),
        ChariotRuts => chariot_ruts(),
        Trireme => trireme(),
        MarketStall => market_stall(),
        ReedBoat => reed_boat(),
        TeaTerrace => tea_terrace(),
        Junk => junk(),
        SnowMonkey => snow_monkey(),
        RockArtCave => rock_art_cave(),
        MaraeGround => marae_ground(),
        Gum => gum(v),
        Termite => termite(v),
        Monolith => monolith(),
        Outcrop => rock(v, v % 2 == 0, [176, 88, 56], false),
        Spinifex => spinifex(v),
        Outrigger => outrigger(),
        WallSection => wall_section(),
        Watchtower => watchtower(),
        PalaceHall => palace_hall(),
        Pailou => pailou(),
        GuardianLion => guardian_lion(),
        Warrior => warrior(v),
        Karst => karst(v),
        Raft => raft(),
        Fuji => fuji(),
        Castle => castle(),
        TeaHouse => tea_house(),
        Sphinx => sphinx(),
        Pylon => pylon(),
        PapyrusColumn => papyrus_column(v),
        CliffTomb => cliff_tomb(v),
        Reed => reeds(v),
        Felucca => felucca(),
        Monastery => monastery(),
        PearlTomb => pearl_tomb(),
        Shikhara => shikhara(),
        Elephant => elephant(),
        GhatSteps => ghat_steps(),
        Aqueduct => aqueduct(),
        Lighthouse => lighthouse(),
        Galley => galley(),
        StageWall => stage_wall(),
        Tholos => tholos(),
        WhiteHouse => white_house(v),
        Arena => colosseum(320),
        AncientOak => ancient_oak(v),
        StandingStone => standing_stone(v),
        Trilithon => trilithon(v),
        Barrow => barrow(),
        Roundhouse => roundhouse(),
        Cauldron => cauldron(),
        Currach => currach(),
        FeastTable => feast_table(),
        Smithy => smithy(),
        HullOnSlip => hull_on_slip(),
        Bonfire => bonfire(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Kind; 122] = [
        Kind::ForestTree,
        Kind::Pine,
        Kind::SnowPine,
        Kind::Palm,
        Kind::Cypress,
        Kind::Olive,
        Kind::Cherry,
        Kind::Bamboo,
        Kind::Jungle,
        Kind::Bush,
        Kind::Fern,
        Kind::Rock,
        Kind::Boulder,
        Kind::SandRock,
        Kind::SnowRock,
        Kind::Longhouse,
        Kind::Longboat,
        Kind::Runestone,
        Kind::Barrel,
        Kind::Pyramid,
        Kind::SmallPyramid,
        Kind::Obelisk,
        Kind::MudHut,
        Kind::Column,
        Kind::BrokenColumn,
        Kind::Temple,
        Kind::Villa,
        Kind::Colosseum,
        Kind::Fountain,
        Kind::Statue,
        Kind::Amphora,
        Kind::Torii,
        Kind::Pagoda,
        Kind::Lantern,
        Kind::Stupa,
        Kind::Flags,
        Kind::ManiWall,
        Kind::MayaPyramid,
        Kind::Stela,
        Kind::Bush,
        Kind::AncientOak,
        Kind::Aqueduct,
        Kind::BallCourt,
        Kind::Observatory,
        Kind::Wharenui,
        Kind::Pataka,
        Kind::CarvedPole,
        Kind::Palisade,
        Kind::TreeFern,
        Kind::Kauri,
        Kind::StoneGate,
        Kind::Waka,
        Kind::Dzong,
        Kind::PrayerWheels,
        Kind::Yak,
        Kind::Moai,
        Kind::MoaiRow,
        Kind::Gopuram,
        Kind::Shaduf,
        Kind::Ziggurat,
        Kind::GlazedGate,
        Kind::WingedBull,
        Kind::Tipi,
        Kind::Bison,
        Kind::Mesa,
        Kind::Igloo,
        Kind::Canoe,
        Kind::ShipMound,
        Kind::Bathhouse,
        Kind::ChariotRuts,
        Kind::Trireme,
        Kind::MarketStall,
        Kind::ReedBoat,
        Kind::TeaTerrace,
        Kind::Junk,
        Kind::SnowMonkey,
        Kind::RockArtCave,
        Kind::MaraeGround,
        Kind::Gum,
        Kind::Termite,
        Kind::Monolith,
        Kind::Outcrop,
        Kind::Spinifex,
        Kind::Outrigger,
        Kind::WallSection,
        Kind::Watchtower,
        Kind::PalaceHall,
        Kind::Pailou,
        Kind::GuardianLion,
        Kind::Warrior,
        Kind::Karst,
        Kind::Raft,
        Kind::Fuji,
        Kind::Castle,
        Kind::TeaHouse,
        Kind::Sphinx,
        Kind::Pylon,
        Kind::PapyrusColumn,
        Kind::CliffTomb,
        Kind::Reed,
        Kind::Felucca,
        Kind::Monastery,
        Kind::PearlTomb,
        Kind::Shikhara,
        Kind::Elephant,
        Kind::GhatSteps,
        Kind::Lighthouse,
        Kind::Galley,
        Kind::StageWall,
        Kind::Tholos,
        Kind::WhiteHouse,
        Kind::Arena,
        Kind::StandingStone,
        Kind::Trilithon,
        Kind::Barrow,
        Kind::Roundhouse,
        Kind::Cauldron,
        Kind::Currach,
        Kind::FeastTable,
        Kind::Smithy,
        Kind::HullOnSlip,
        Kind::Bonfire,
    ];

    #[test]
    fn every_sprite_has_pixels_and_its_anchor_inside() {
        for k in ALL {
            let s = sprite(k, 1);
            let n = s.cv.px.iter().filter(|p| p[3] > 0).count();
            assert!(n > 80, "{k:?} is nearly empty ({n})");
            assert!(s.ox >= 0 && s.ox < s.cv.w && s.oy >= 0 && s.oy < s.cv.h, "{k:?} anchor outside");
            for r in footprint(k) {
                assert!(r.0 < r.2 && r.1 < r.3, "{k:?} footprint inverted");
            }
        }
    }

    /// `BN_SPRITES=/tmp/s.ppm cargo test dump_sprites` writes every sprite on a green sheet.
    #[test]
    fn dump_sprites() {
        let Ok(path) = std::env::var("BN_SPRITES") else { return };
        let want: Vec<Kind> = match std::env::var("BN_KINDS") {
            Ok(list) => list.split(',').filter_map(|n| ALL.iter().copied().find(|k| format!("{k:?}") == n)).collect(),
            Err(_) => ALL.to_vec(),
        };
        let (w, h, cols) = (1000, 900, 6);
        let mut sheet = Cv::filled(w, h, [88, 140, 86]);
        let (mut x, mut y, mut row_h) = (4, 4, 0);
        for k in want {
            let s = sprite(k, 1);
            if x + s.cv.w > w {
                x = 4;
                y += row_h + 4;
                row_h = 0;
            }
            sheet.blit(&s.cv, x, y);
            x += s.cv.w + 4;
            row_h = row_h.max(s.cv.h);
        }
        let _ = cols;
        let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
        for p in &sheet.px {
            out.extend_from_slice(&p[..3]);
        }
        std::fs::write(path, out).unwrap();
    }
}
