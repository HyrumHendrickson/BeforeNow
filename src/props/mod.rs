//! Painted sprites for everything that stands in a room: trees, rocks and the buildings of each realm.
//!
//! Sprites are drawn at art resolution (one art pixel = 2x2 screen pixels). Each sprite has an anchor, the
//! point on the ground at the middle of its base, and a footprint that blocks the hero.

#![allow(clippy::too_many_arguments)]

mod animals;
use animals::*;
mod misc;
use misc::*;
mod plants;
use plants::*;
mod wild;
pub use wild::*;

use crate::canvas::*;

mod shape;
pub use shape::*;

mod dispatch;
pub use dispatch::*;

pub struct Sprite {
    pub cv: Cv,
    /// Ground anchor inside the canvas.
    pub ox: i32,
    pub oy: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Cypress,
    // trees and plants
    ForestTree,
    Pine,
    SnowPine,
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
    Wharenui,
    Pataka,
    CarvedPole,
    Palisade,
    TreeFern,
    Kauri,
    StoneGate,
    Waka,
    Yak,
    StoneHead,
    StoneHeadRow,
    Shaduf,
    Ziggurat,
    GlazedGate,
    WingedBull,
    Tipi,
    RiceRack,
    BurialScaffold,
    Kiva,
    CliffHouse,
    WhaleArch,
    Mesa,
    Igloo,
    Canoe,
    ShipMound,
    Bathhouse,
    ReedBoat,
    Junk,
    SnowMonkey,
    MaraeGround,
    // australia
    Gum,
    Termite,
    Outcrop,
    Spinifex,
    Outrigger,
    // china and japan
    Raft,
    // egypt
    MudHut,
    // rome and greece
    Villa,
    Amphora,
    // japan
    // himalayas
    // maya
    Stela,
    // celtic
    StandingStone,
    Trilithon,
    Barrow,
    Roundhouse,
    Currach,
    // egypt
    Reed,
    Felucca,
    // india and the himalaya
    Elephant,
    // roman and greek, more
    Galley,
    // viking, more
    FeastTable,
    Smithy,
    HullOnSlip,
    Bonfire,
    // the Rimelands, second pass
    Spruce,
    Birch,
    Naust,
    FishRack,
    Charcoal,
    // the Marble Dominion
    StonePine,
    ForumColumn,
    ForumStatue,
    Milestone,
    ForumTemple,
    Basilica,
    ForumFountain,
    Pharos,
    Taberna,
    WaysideTomb,
    // the Olive Coast
    OliveTree,
    OliveTemple,
    RoundTemple,
    Stoa,
    Propylon,
    Treasury,
    Skene,
    Krene,
    Altar,
    CubeHouse,
    Windmill,
    OliveStatue,
    Ruin,
    Penteconter,
    Caique,
    // Lotus Heights, redone
    Chorten,
    Gompa,
    WheelHouse,
    PrayerFlags,
    ManiRow,
    AlpinePine,
    Rhododendron,
    CragRock,
    Mausoleum,
    Darwaza,
    Chhatri,
    Gopura,
    Vimana,
    Ghat,
    LampPillar,
    Banyan,
    MangoTree,
    // Golden River, redone
    GreatPyramid,
    Androsphinx,
    PylonGate,
    Hypostyle,
    Needle,
    LotusColumn,
    RockTomb,
    GoldenHouse,
    WaterLift,
    DatePalm,
    PapyrusStand,
    Barque,
    Colossus,
    // Celestial Court, redone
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
    // Sunrise Isles, redone
    ShrineHall,
    ToriiGate,
    Tenshu,
    Minka,
    FivePagoda,
    StoneLantern,
    Sakura,
    BlackPine,
    RakedStones,
    CastleWall,
    SnowPeak,
    // Southern Reach, redone
    RedMonolith,
    RockShelter,
    BarkHut,
    Boab,
    Pandanus,
    ShellMidden,
    BarkCanoe,
    // Vine Kingdoms, redone
    StepPyramid,
    TempleHall,
    StarTower,
    VineHouse,
    Ceiba,
    CohunePalm,
    VineRuin,
    VineCanoe,
    // Long Cloud Isles, redone
    Fale,
    Pohutukawa,
    Coconut,
    // Twin Rivers, redone
    Apadana,
    Badgir,
    BrickWall,
    Pavilion,
    Pomegranate,
    // Broad Lands, redone
    Totem,
    Wigwam,
    BarkLonghouse,
    Pueblo,
    CliffDwelling,
    Hoodoo,
    Saguaro,
    Inukshuk,
    Sage,
    Kayak,
}

// ---------------------------------------------------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------------------------------------------------

pub(crate) fn finish(mut cv: Cv, ox: i32, oy: i32) -> Sprite {
    cv.outline(0.62);
    // keep one transparent pixel around the outline: the outline grew outside, so pad and shift the anchor
    let cv = cv.padded(1);
    Sprite { cv, ox: ox + 1, oy: oy + 1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: &[Kind] = &[
        Kind::ForestTree,
        Kind::Pine,
        Kind::SnowPine,
        Kind::Cypress,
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
        Kind::MudHut,
        Kind::Villa,
        Kind::Amphora,
        Kind::Stela,
        Kind::Bush,
        Kind::BallCourt,
        Kind::Wharenui,
        Kind::Pataka,
        Kind::CarvedPole,
        Kind::Palisade,
        Kind::TreeFern,
        Kind::Kauri,
        Kind::StoneGate,
        Kind::Waka,
        Kind::Yak,
        Kind::StoneHead,
        Kind::StoneHeadRow,
        Kind::Shaduf,
        Kind::Ziggurat,
        Kind::GlazedGate,
        Kind::WingedBull,
        Kind::Tipi,
        Kind::RiceRack,
        Kind::BurialScaffold,
        Kind::Kiva,
        Kind::CliffHouse,
        Kind::WhaleArch,
        Kind::Mesa,
        Kind::Igloo,
        Kind::Canoe,
        Kind::ShipMound,
        Kind::Bathhouse,
        Kind::ReedBoat,
        Kind::Junk,
        Kind::SnowMonkey,
        Kind::MaraeGround,
        Kind::Gum,
        Kind::Termite,
        Kind::Outcrop,
        Kind::Spinifex,
        Kind::Outrigger,
        Kind::Raft,
        Kind::Reed,
        Kind::Felucca,
        Kind::Elephant,
        Kind::Galley,
        Kind::StandingStone,
        Kind::Trilithon,
        Kind::Barrow,
        Kind::Roundhouse,
        Kind::Currach,
        Kind::FeastTable,
        Kind::Smithy,
        Kind::HullOnSlip,
        Kind::Bonfire,
        Kind::Spruce,
        Kind::Birch,
        Kind::Naust,
        Kind::FishRack,
        Kind::Charcoal,
        Kind::StonePine,
        Kind::ForumColumn,
        Kind::ForumStatue,
        Kind::Milestone,
        Kind::ForumTemple,
        Kind::Basilica,
        Kind::ForumFountain,
        Kind::Pharos,
        Kind::Taberna,
        Kind::WaysideTomb,
        Kind::OliveTree,
        Kind::OliveTemple,
        Kind::RoundTemple,
        Kind::Stoa,
        Kind::Propylon,
        Kind::Treasury,
        Kind::Skene,
        Kind::Krene,
        Kind::Altar,
        Kind::CubeHouse,
        Kind::Windmill,
        Kind::OliveStatue,
        Kind::Ruin,
        Kind::Penteconter,
        Kind::Caique,
        Kind::Chorten,
        Kind::Gompa,
        Kind::WheelHouse,
        Kind::PrayerFlags,
        Kind::ManiRow,
        Kind::AlpinePine,
        Kind::Rhododendron,
        Kind::CragRock,
        Kind::Mausoleum,
        Kind::Darwaza,
        Kind::Chhatri,
        Kind::Gopura,
        Kind::Vimana,
        Kind::Ghat,
        Kind::LampPillar,
        Kind::Banyan,
        Kind::MangoTree,
        Kind::GreatPyramid,
        Kind::Androsphinx,
        Kind::PylonGate,
        Kind::Hypostyle,
        Kind::Needle,
        Kind::LotusColumn,
        Kind::RockTomb,
        Kind::GoldenHouse,
        Kind::WaterLift,
        Kind::DatePalm,
        Kind::PapyrusStand,
        Kind::Barque,
        Kind::Colossus,
        Kind::ImperialHall,
        Kind::TierPagoda,
        Kind::TeaPavilion,
        Kind::Gazebo,
        Kind::Paifang,
        Kind::Rampart,
        Kind::StoneLion,
        Kind::ClayWarrior,
        Kind::KarstPeak,
        Kind::BambooStand,
        Kind::PlumTree,
        Kind::PalaceLantern,
        Kind::ShrineHall,
        Kind::ToriiGate,
        Kind::Tenshu,
        Kind::Minka,
        Kind::FivePagoda,
        Kind::StoneLantern,
        Kind::Sakura,
        Kind::BlackPine,
        Kind::RakedStones,
        Kind::CastleWall,
        Kind::SnowPeak,
        Kind::RedMonolith,
        Kind::RockShelter,
        Kind::BarkHut,
        Kind::Boab,
        Kind::Pandanus,
        Kind::ShellMidden,
        Kind::BarkCanoe,
        Kind::StepPyramid,
        Kind::TempleHall,
        Kind::StarTower,
        Kind::VineHouse,
        Kind::Ceiba,
        Kind::CohunePalm,
        Kind::VineRuin,
        Kind::VineCanoe,
        Kind::Fale,
        Kind::Pohutukawa,
        Kind::Coconut,
        Kind::Apadana,
        Kind::Badgir,
        Kind::BrickWall,
        Kind::Pavilion,
        Kind::Pomegranate,
        Kind::Totem,
        Kind::Wigwam,
        Kind::BarkLonghouse,
        Kind::Pueblo,
        Kind::CliffDwelling,
        Kind::Hoodoo,
        Kind::Saguaro,
        Kind::Inukshuk,
        Kind::Sage,
        Kind::Kayak,
    ];

    #[test]
    fn every_sprite_has_pixels_and_its_anchor_inside() {
        for &k in ALL {
            let s = sprite(k, 1);
            let n = s.cv.px.iter().filter(|p| p[3] > 0).count();
            assert!(n > 80, "{k:?} is nearly empty ({n})");
            assert!(s.ox >= 0 && s.ox < s.cv.w && s.oy >= 0 && s.oy < s.cv.h, "{k:?} anchor outside");
            for r in footprint(k) {
                assert!(r.0 < r.2 && r.1 < r.3, "{k:?} footprint inverted");
            }
        }
    }

    /// Kinds named in `BN_KINDS=A,B` (all when unset).
    fn chosen() -> Vec<Kind> {
        match std::env::var("BN_KINDS") {
            Ok(list) => list.split(',').filter_map(|n| ALL.iter().copied().find(|k| format!("{k:?}") == n)).collect(),
            Err(_) => ALL.to_vec(),
        }
    }

    /// `BN_REACH=1 cargo test --release reach -- --nocapture` prints how far each kind's picture reaches from its
    /// anchor, the largest over its variants (for `rooms::wide_reach`).
    #[test]
    fn reach() {
        if std::env::var_os("BN_REACH").is_none() {
            return;
        }
        for k in chosen() {
            let (mut l, mut r, mut u, mut d) = (0, 0, 0, 0);
            for v in 0..5 {
                let s = sprite(k, v);
                (l, r, u, d) = (l.max(s.ox), r.max(s.cv.w - s.ox), u.max(s.oy), d.max(s.cv.h - s.oy));
            }
            println!("{k:?}: left {l} right {r} up {u} down {d}");
        }
    }

    /// `BN_SPRITES=/tmp/s.ppm cargo test dump_sprites` writes every sprite on a green sheet.
    #[test]
    fn dump_sprites() {
        let Ok(path) = std::env::var("BN_SPRITES") else { return };
        let want = chosen();
        let dim = |k: &str, d: i32| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        let (w, h) = (dim("BN_W", 1000), dim("BN_H", 900));
        let mut sheet = Cv::filled(w, h, [88, 140, 86]);
        let (mut x, mut y, mut row_h) = (4, 4, 0);
        let vlist: Vec<u32> = std::env::var("BN_VS")
            .or_else(|_| std::env::var("BN_V"))
            .map(|l| l.split(',').filter_map(|v| v.parse().ok()).collect())
            .unwrap_or_else(|_| vec![1]);
        for (k, vs) in want.iter().flat_map(|k| vlist.iter().map(move |v| (*k, *v))) {
            let s = sprite(k, vs);
            if x + s.cv.w > w {
                x = 4;
                y += row_h + 4;
                row_h = 0;
            }
            sheet.blit(&s.cv, x, y);
            x += s.cv.w + 4;
            row_h = row_h.max(s.cv.h);
        }
        // BN_GRADE=1 shows the sprites as they look in the game, with the colour grade on top
        let sheet = if std::env::var_os("BN_GRADE").is_some() { sheet.graded() } else { sheet };
        let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
        for p in &sheet.px {
            out.extend_from_slice(&p[..3]);
        }
        std::fs::write(path, out).unwrap();
    }
}
