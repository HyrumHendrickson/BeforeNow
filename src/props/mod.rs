//! Painted sprites for everything that stands in a room: trees, rocks and the buildings of each realm.
//!
//! Sprites are drawn at art resolution (one art pixel = 2x2 screen pixels). Each sprite has an anchor, the
//! point on the ground at the middle of its base, and a footprint that blocks the hero.

#![allow(clippy::too_many_arguments)]
// Sprites of the realms whose rooms are built in later stages are already here.
#![allow(dead_code)]

mod sprites_plants;
use sprites_plants::*;
mod sprites_mediterranean;
use sprites_mediterranean::*;
mod sprites_asia;
use sprites_asia::*;
mod sprites_americas_pacific;
use sprites_americas_pacific::*;

use crate::canvas::*;
use crate::hollows;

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
    Wigwam,
    RiceRack,
    BurialScaffold,
    Kiva,
    CliffHouse,
    Inuksuk,
    WhaleArch,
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
    Lighthouse,
    Galley,
    StageWall,
    Tholos,
    WhiteHouse,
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
    Colonnade,
    ForumFountain,
    Pharos,
    Taberna,
    WaysideTomb,
}

/// Trees whose crowns hang over the hero when he walks behind them; the crown fades while he is hidden by it.
pub fn has_canopy(k: Kind) -> bool {
    use Kind::*;
    matches!(
        k,
        ForestTree
            | Pine
            | SnowPine
            | Spruce
            | Birch
            | Palm
            | Cypress
            | Olive
            | Cherry
            | Jungle
            | Kauri
            | AncientOak
            | StonePine
    )
}

/// How high a low obstacle is, in the hero's render pixels (the unit of his jump height). A jump that is higher than
/// this carries him over the obstacle; anything not listed is too big to jump over. A full jump reaches about 75.
pub fn low_height(k: Kind) -> Option<f32> {
    use Kind::*;
    match k {
        Rock | SnowRock => Some(26.0),
        Bush => Some(42.0),
        Barrel | Amphora => Some(40.0),
        _ => None,
    }
}

/// Blocking rectangles of a kind, relative to its anchor: (left, top, right, bottom).
pub fn footprint(k: Kind) -> &'static [(f32, f32, f32, f32)] {
    use Kind::*;
    match k {
        ForestTree | Cherry | Jungle | Olive => &[(-5.0, -7.0, 5.0, 1.0)],
        Pine | SnowPine | Spruce | Birch | Cypress | Palm => &[(-4.0, -6.0, 4.0, 1.0)],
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
        Villa => &[(-76.0, -26.0, 102.0, 1.0)],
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
        Wigwam => &[(-34.0, -22.0, 34.0, 1.0)],
        RiceRack => &[(-38.0, -6.0, 38.0, 1.0)],
        BurialScaffold => &[(-18.0, -6.0, 18.0, 1.0)],
        Kiva => &[(-38.0, -14.0, 38.0, 1.0)],
        CliffHouse => &[(-100.0, -30.0, 100.0, 1.0)],
        Inuksuk => &[(-12.0, -8.0, 12.0, 1.0)],
        WhaleArch => &[(-46.0, -8.0, -34.0, 1.0), (34.0, -8.0, 46.0, 1.0)],
        Bison => &[(-28.0, -10.0, 28.0, 1.0)],
        Mesa => &[(-66.0, -26.0, 66.0, 1.0), (-54.0, -64.0, 54.0, -26.0)],
        Igloo => &[(-36.0, -18.0, 36.0, 1.0)],
        Canoe => &[(-40.0, -8.0, 40.0, 1.0)],
        ShipMound => &[(-52.0, -18.0, 52.0, 1.0)],
        Bathhouse => &[(-80.0, -33.0, 106.0, 1.0)],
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
        Lighthouse => &[(-16.0, -12.0, 16.0, 1.0)],
        Galley => &[],
        StageWall => &[(-104.0, -30.0, 104.0, 1.0)],
        Tholos => &[(-40.0, -22.0, 40.0, 1.0)],
        WhiteHouse => &[(-24.0, -14.0, 24.0, 1.0)],
        AncientOak => &[(-9.0, -8.0, 9.0, 1.0)],
        StandingStone => &[(-8.0, -6.0, 8.0, 1.0)],
        Trilithon => &[(-34.0, -8.0, -14.0, 1.0), (14.0, -8.0, 34.0, 1.0)],
        Barrow => &[(-54.0, -16.0, 54.0, 1.0)],
        Roundhouse => &[(-31.0, -24.0, 31.0, 1.0)],
        Cauldron => &[(-14.0, -8.0, 14.0, 1.0)],
        Bonfire => &[(-12.0, -8.0, 12.0, 1.0)],
        Currach => &[],
        FeastTable => &[(-44.0, -10.0, 44.0, 1.0)],
        Smithy => &[(-58.0, -46.0, 70.0, 1.0)],
        HullOnSlip => &[(-68.0, -16.0, 68.0, 1.0)],
        Naust => &[(-38.0, -26.0, 56.0, 1.0)],
        FishRack => &[(-44.0, -8.0, 44.0, 1.0)],
        Charcoal => &[(-24.0, -14.0, 24.0, 1.0)],
        StonePine => &[(-4.0, -6.0, 4.0, 1.0)],
        ForumColumn => &[(-12.0, -6.0, 20.0, 1.0)],
        ForumStatue => &[(-26.0, -9.0, 34.0, 1.0)],
        Milestone => &[(-9.0, -6.0, 16.0, 1.0)],
        ForumTemple => &[(-48.0, -37.0, 70.0, 1.0)],
        Basilica => &[(-92.0, -33.0, 110.0, 1.0)],
        Colonnade => &[
            (-80.0, -7.0, -70.0, 1.0),
            (-50.0, -7.0, -40.0, 1.0),
            (-20.0, -7.0, -10.0, 1.0),
            (10.0, -7.0, 20.0, 1.0),
            (40.0, -7.0, 50.0, 1.0),
            (70.0, -7.0, 80.0, 1.0),
        ],
        ForumFountain => &[(-52.0, -16.0, 52.0, 1.0)],
        Pharos => &[(-32.0, -22.0, 56.0, 1.0)],
        Taberna => &[(-44.0, -18.0, 60.0, 1.0)],
        WaysideTomb => &[(-46.0, -31.0, 64.0, 1.0)],
    }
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

pub fn sprite(k: Kind, v: u32) -> Sprite {
    use Kind::*;
    match k {
        ForestTree => hollows::leafy(v, [46, 118, 52], [96, 68, 46], 0.85 + (v % 4) as f32 * 0.09),
        Cherry => hollows::leafy(v, [226, 110, 156], [86, 58, 50], 0.8 + (v % 3) as f32 * 0.1),
        Pine => crate::rimelands_props::scots_pine(v),
        Spruce => crate::rimelands_props::spruce(v),
        Birch => crate::rimelands_props::birch(v),
        SnowPine => pine(v, true, [40, 96, 84]),
        Palm => palm(v),
        Cypress => cypress(v),
        Olive => olive(v),
        Bamboo => bamboo(v),
        Jungle => jungle(v),
        Bush => hollows::bush(v, [48, 128, 56], if v % 3 == 0 { Some([240, 120, 150]) } else { None }),
        Fern => hollows::fern(v),
        Rock => hollows::rock(v, false, [138, 138, 150], false),
        Boulder => hollows::rock(v, true, [132, 130, 142], false),
        SandRock => hollows::rock(v, true, [196, 156, 100], false),
        SnowRock => hollows::rock(v, v % 2 == 0, [128, 124, 130], true),
        Longhouse => crate::rimelands_props::longhouse(v),
        Longboat => crate::rimelands_props::longship(v),
        Runestone => crate::rimelands_props::runestone(v),
        Barrel => crate::hollows_props::barrel(v),
        Pyramid => pyramid(200, 130, v),
        SmallPyramid => pyramid(104, 70, v),
        Obelisk => obelisk(),
        MudHut => mudhut(),
        Column => column(false, [232, 228, 214]),
        BrokenColumn => column(true, [232, 228, 214]),
        Temple => temple(v),
        Villa => crate::marble_props::villa(v),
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
        Wigwam => crate::broad_props::wigwam(v),
        RiceRack => crate::broad_props::rice_rack(v),
        BurialScaffold => crate::broad_props::burial_scaffold(v),
        Kiva => crate::broad_props::kiva(),
        CliffHouse => crate::broad_props::cliff_house(),
        Inuksuk => crate::broad_props::inuksuk(v),
        WhaleArch => crate::broad_props::whale_arch(),
        Bison => bison(),
        Mesa => mesa(),
        Igloo => igloo(),
        Canoe => canoe(),
        ShipMound => crate::rimelands_props::ship_mound(v),
        Bathhouse => crate::marble_props::bathhouse(v),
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
        Outcrop => hollows::rock(v, v % 2 == 0, [176, 88, 56], false),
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
        Lighthouse => lighthouse(),
        Galley => crate::marble_props::galley(v),
        StageWall => stage_wall(),
        Tholos => tholos(),
        WhiteHouse => white_house(v),
        AncientOak => crate::hollows_props::ancient_oak(v),
        StandingStone => crate::hollows_props::standing_stone(v),
        Trilithon => crate::hollows_props::trilithon(v),
        Barrow => crate::hollows_props::barrow(),
        Roundhouse => crate::hollows_props::roundhouse(v),
        Cauldron => crate::hollows_props::cauldron(),
        Currach => crate::hollows_props::currach(v),
        FeastTable => crate::rimelands_props::feast_table(v),
        Smithy => crate::rimelands_props::smithy(v),
        HullOnSlip => crate::rimelands_props::hull_on_slip(v),
        Naust => crate::rimelands_props::naust(v),
        FishRack => crate::rimelands_props::fish_rack(v),
        Charcoal => crate::rimelands_props::charcoal(v),
        StonePine => crate::marble_props::stone_pine(v),
        ForumColumn => crate::marble_props::forum_column(v),
        ForumStatue => crate::marble_props::forum_statue(v),
        Milestone => crate::marble_props::milestone(v),
        ForumTemple => crate::marble_props::forum_temple(v),
        Basilica => crate::marble_props::basilica(v),
        Colonnade => crate::marble_props::colonnade(v),
        ForumFountain => crate::marble_props::forum_fountain(v),
        Pharos => crate::marble_props::pharos(v),
        Taberna => crate::marble_props::taberna(v),
        WaysideTomb => crate::marble_props::wayside_tomb(v),
        Bonfire => crate::hollows_props::bonfire(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Kind; 143] = [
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
        Kind::Wigwam,
        Kind::RiceRack,
        Kind::BurialScaffold,
        Kind::Kiva,
        Kind::CliffHouse,
        Kind::Inuksuk,
        Kind::WhaleArch,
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
        Kind::Colonnade,
        Kind::ForumFountain,
        Kind::Pharos,
        Kind::Taberna,
        Kind::WaysideTomb,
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
        let dim = |k: &str, d: i32| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        let (w, h, cols) = (dim("BN_W", 1000), dim("BN_H", 900), 6);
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
        let _ = cols;
        // BN_GRADE=1 shows the sprites as they look in the game, with the colour grade on top
        let sheet = if std::env::var_os("BN_GRADE").is_some() { sheet.graded() } else { sheet };
        let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
        for p in &sheet.px {
            out.extend_from_slice(&p[..3]);
        }
        std::fs::write(path, out).unwrap();
    }
}
