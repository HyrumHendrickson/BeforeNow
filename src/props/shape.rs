//! What each kind of prop occupies: its canopy, its low height and its footprint on the ground.

use super::*;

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
            | Cypress
            | Jungle
            | Kauri
            | StonePine
            | OliveTree
            | AlpinePine
            | Banyan
            | MangoTree
            | DatePalm
            | PlumTree
            | Sakura
            | BlackPine
            | Boab
            | Pandanus
            | Ceiba
            | CohunePalm
            | Pohutukawa
            | Coconut
            | Pomegranate
    )
}

/// How high a low obstacle is, in the hero's render pixels (the unit of his jump height). A jump that is higher than
/// this carries him over the obstacle; anything not listed is too big to jump over. A full jump reaches about 75.
pub fn low_height(k: Kind) -> Option<f32> {
    use Kind::*;
    match k {
        Rock | SnowRock | CragRock => Some(26.0),
        Bush | Rhododendron => Some(42.0),
        Barrel | Amphora => Some(40.0),
        _ => None,
    }
}

/// Blocking rectangles of a kind, relative to its anchor: (left, top, right, bottom).
pub fn footprint(k: Kind) -> &'static [(f32, f32, f32, f32)] {
    use Kind::*;
    match k {
        ForestTree | Jungle => &[(-5.0, -7.0, 5.0, 1.0)],
        Pine | SnowPine | Spruce | Birch | Cypress => &[(-4.0, -6.0, 4.0, 1.0)],
        Bush => &[(-9.0, -7.0, 9.0, 1.0)],
        Fern => &[],
        Rock | SnowRock => &[(-9.0, -8.0, 9.0, 1.0)],
        Boulder | SandRock => &[(-17.0, -14.0, 17.0, 1.0)],
        Longhouse => &[(-70.0, -50.0, 70.0, 1.0)],
        Longboat => &[(-62.0, -16.0, 62.0, 1.0)],
        Runestone | Stela => &[(-7.0, -7.0, 7.0, 1.0)],
        Barrel | Amphora => &[(-6.0, -6.0, 6.0, 1.0)],
        MudHut => &[(-34.0, -20.0, 34.0, 1.0)],
        Villa => &[(-76.0, -26.0, 102.0, 1.0)],
        BallCourt => &[(-140.0, -82.0, 140.0, -66.0), (-140.0, -82.0, -124.0, 0.0), (124.0, -82.0, 140.0, 0.0)],
        Wharenui => &[(-80.0, -34.0, 80.0, 1.0)],
        Pataka => &[(-32.0, -18.0, 32.0, 1.0)],
        CarvedPole => &[(-4.0, -4.0, 4.0, 1.0)],
        Palisade => &[(-82.0, -8.0, 82.0, 1.0)],
        TreeFern => &[(-4.0, -5.0, 4.0, 1.0)],
        Kauri => &[(-10.0, -7.0, 10.0, 1.0)],
        StoneGate => &[(-72.0, -10.0, -48.0, 1.0), (48.0, -10.0, 72.0, 1.0)],
        Waka => &[],
        Yak => &[(-28.0, -10.0, 28.0, 1.0)],
        StoneHead => &[(-11.0, -8.0, 11.0, 1.0)],
        StoneHeadRow => &[(-160.0, -40.0, 160.0, 1.0)],
        Shaduf => &[(-10.0, -8.0, 10.0, 1.0)],
        Ziggurat => &[(-100.0, -60.0, 100.0, 1.0)],
        GlazedGate => &[(-100.0, -26.0, -28.0, 1.0), (28.0, -26.0, 100.0, 1.0)],
        WingedBull => &[(-22.0, -10.0, 22.0, 1.0)],
        Tipi => &[(-20.0, -12.0, 20.0, 1.0)],
        RiceRack => &[(-38.0, -6.0, 38.0, 1.0)],
        BurialScaffold => &[(-18.0, -6.0, 18.0, 1.0)],
        Kiva => &[(-38.0, -14.0, 38.0, 1.0)],
        CliffHouse => &[(-100.0, -30.0, 100.0, 1.0)],
        WhaleArch => &[(-46.0, -8.0, -34.0, 1.0), (34.0, -8.0, 46.0, 1.0)],
        Mesa => &[(-66.0, -62.0, 66.0, 1.0)],
        Igloo => &[(-36.0, -18.0, 36.0, 1.0)],
        Canoe => &[(-40.0, -8.0, 40.0, 1.0)],
        ShipMound => &[(-52.0, -18.0, 52.0, 1.0)],
        Bathhouse => &[(-80.0, -33.0, 106.0, 1.0)],
        ReedBoat => &[],
        Junk => &[],
        SnowMonkey => &[],
        MaraeGround => &[],
        Gum => &[(-4.0, -6.0, 4.0, 1.0)],
        Termite => &[(-8.0, -6.0, 8.0, 1.0)],
        Outcrop => &[(-24.0, -12.0, 24.0, 1.0)],
        Spinifex | Outrigger => &[],
        Raft => &[],
        Reed => &[],
        Felucca => &[],
        Elephant => &[(-32.0, -12.0, 32.0, 1.0)],
        Galley => &[],
        StandingStone => &[(-8.0, -6.0, 8.0, 1.0)],
        Trilithon => &[(-34.0, -8.0, -14.0, 1.0), (14.0, -8.0, 34.0, 1.0)],
        Barrow => &[(-54.0, -16.0, 54.0, 1.0)],
        Roundhouse => &[(-31.0, -24.0, 31.0, 1.0)],
        Bonfire => &[(-12.0, -8.0, 12.0, 1.0)],
        Currach => &[],
        OliveTree => &[(-5.0, -7.0, 5.0, 1.0)],
        OliveTemple => &[(-52.0, -44.0, 92.0, 1.0)],
        RoundTemple => &[(-46.0, -20.0, 46.0, 1.0)],
        Stoa => &[(-112.0, -18.0, 146.0, 1.0)],
        Propylon => &[(-72.0, -22.0, -8.0, 1.0), (24.0, -22.0, 92.0, 1.0)],
        Treasury => &[(-30.0, -29.0, 84.0, 1.0)],
        Skene => &[(-100.0, -15.0, 128.0, 1.0)],
        Krene => &[(-48.0, -12.0, 70.0, 1.0)],
        Altar => &[(-26.0, -9.0, 36.0, 1.0)],
        CubeHouse => &[(-34.0, -18.0, 68.0, 1.0)],
        Windmill => &[(-22.0, -9.0, 32.0, 1.0)],
        OliveStatue => &[(-7.0, -7.0, 7.0, 1.0)],
        Ruin => &[(-44.0, -12.0, 66.0, 1.0)],
        Penteconter => &[],
        Caique => &[(-26.0, -9.0, 26.0, 1.0)],
        Chorten => &[(-46.0, -22.0, 50.0, 1.0)],
        Gompa => &[(-102.0, -24.0, 120.0, 1.0)],
        WheelHouse => &[(-36.0, -16.0, 52.0, 1.0)],
        ManiRow => &[(-68.0, -8.0, 68.0, 1.0)],
        AlpinePine => &[(-5.0, -6.0, 5.0, 1.0)],
        Rhododendron => &[(-16.0, -8.0, 16.0, 1.0)],
        CragRock => &[(-24.0, -10.0, 24.0, 1.0)],
        Mausoleum => &[(-90.0, -40.0, 120.0, 1.0)],
        Darwaza => &[(-78.0, -18.0, -21.0, 1.0), (21.0, -18.0, 106.0, 1.0)],
        Chhatri => &[(-18.0, -10.0, 34.0, 1.0)],
        Gopura => &[(-60.0, -24.0, 80.0, 1.0)],
        Vimana => &[(-44.0, -20.0, 64.0, 1.0)],
        LampPillar => &[(-5.0, -5.0, 5.0, 1.0)],
        Banyan => &[(-10.0, -10.0, 10.0, 1.0)],
        MangoTree => &[(-6.0, -7.0, 6.0, 1.0)],
        GreatPyramid => &[(-118.0, -42.0, 118.0, 1.0)],
        Androsphinx => &[(-26.0, -50.0, 60.0, 1.0)],
        PylonGate => &[(-100.0, -8.0, -28.0, 1.0), (28.0, -8.0, 100.0, 1.0)],
        Hypostyle => &[(-94.0, -26.0, 120.0, 1.0)],
        Needle => &[(-9.0, -6.0, 9.0, 1.0)],
        LotusColumn => &[(-9.0, -5.0, 9.0, 1.0)],
        RockTomb => &[(-70.0, -20.0, 90.0, 1.0)],
        GoldenHouse => &[(-34.0, -14.0, 50.0, 1.0)],
        WaterLift => &[(-8.0, -6.0, 8.0, 1.0)],
        DatePalm => &[(-5.0, -6.0, 5.0, 1.0)],
        Colossus => &[(-22.0, -17.0, 30.0, 1.0)],
        PapyrusStand | Barque => &[],
        ImperialHall => &[(-136.0, -12.0, 136.0, 1.0)],
        TierPagoda => &[(-42.0, -30.0, 42.0, 1.0)],
        TeaPavilion => &[(-44.0, -30.0, 44.0, 1.0)],
        Gazebo => &[(-30.0, -24.0, 30.0, 1.0)],
        Paifang => {
            &[(-90.0, -8.0, -78.0, 1.0), (-34.0, -8.0, -22.0, 1.0), (22.0, -8.0, 34.0, 1.0), (78.0, -8.0, 90.0, 1.0)]
        }
        Rampart => &[(-110.0, -16.0, 110.0, 1.0)],
        StoneLion => &[(-14.0, -10.0, 14.0, 1.0)],
        ClayWarrior => &[(-10.0, -8.0, 10.0, 1.0)],
        KarstPeak => &[(-34.0, -14.0, 34.0, 1.0)],
        BambooStand => &[(-8.0, -6.0, 8.0, 1.0)],
        PlumTree => &[(-5.0, -6.0, 5.0, 1.0)],
        PalaceLantern => &[(-5.0, -5.0, 5.0, 1.0)],
        ShrineHall => &[(-70.0, -14.0, 70.0, 1.0)],
        ToriiGate => &[(-36.0, -7.0, -20.0, 1.0), (20.0, -7.0, 36.0, 1.0)],
        Tenshu => &[(-80.0, -30.0, 80.0, 1.0)],
        Minka => &[(-50.0, -12.0, 50.0, 1.0)],
        FivePagoda => &[(-40.0, -30.0, 40.0, 1.0)],
        StoneLantern => &[(-8.0, -6.0, 8.0, 1.0)],
        Sakura => &[(-5.0, -6.0, 5.0, 1.0)],
        BlackPine => &[(-5.0, -6.0, 5.0, 1.0)],
        RakedStones => &[(-30.0, -10.0, 30.0, 1.0)],
        CastleWall => &[(-100.0, -12.0, 100.0, 1.0)],
        SnowPeak => &[(-190.0, -34.0, 190.0, 1.0)],
        RedMonolith => &[(-250.0, -40.0, 250.0, 1.0)],
        RockShelter => &[(-72.0, -24.0, 72.0, 1.0)],
        BarkHut => &[(-40.0, -14.0, 40.0, 1.0)],
        Boab => &[(-14.0, -10.0, 14.0, 1.0)],
        Pandanus => &[(-8.0, -6.0, 8.0, 1.0)],
        ShellMidden => &[(-30.0, -8.0, 30.0, 1.0)],
        BarkCanoe => &[],
        StepPyramid => &[(-110.0, -30.0, 110.0, 1.0), (-80.0, -80.0, 80.0, -30.0), (-48.0, -140.0, 48.0, -80.0)],
        TempleHall => &[(-116.0, -20.0, 116.0, 1.0)],
        StarTower => &[(-50.0, -30.0, 50.0, 1.0)],
        VineHouse => &[(-40.0, -14.0, 40.0, 1.0)],
        Ceiba => &[(-9.0, -8.0, 9.0, 1.0)],
        CohunePalm => &[(-4.0, -5.0, 4.0, 1.0)],
        VineRuin => &[(-40.0, -12.0, 40.0, 1.0)],
        VineCanoe => &[],
        Fale => &[(-52.0, -22.0, 52.0, 1.0)],
        Pohutukawa => &[(-10.0, -8.0, 10.0, 1.0)],
        Coconut => &[(-5.0, -5.0, 5.0, 1.0)],
        Apadana => &[(-110.0, -40.0, 110.0, 1.0)],
        Badgir => &[(-40.0, -22.0, 40.0, 1.0)],
        BrickWall => &[(-82.0, -8.0, 82.0, 1.0)],
        Pavilion => &[(-34.0, -20.0, 34.0, 1.0)],
        Pomegranate => &[(-8.0, -6.0, 8.0, 1.0)],
        Totem => &[(-7.0, -6.0, 7.0, 1.0)],
        Wigwam => &[(-34.0, -20.0, 34.0, 1.0)],
        BarkLonghouse => &[(-80.0, -22.0, 80.0, 1.0)],
        Pueblo => &[(-46.0, -22.0, 46.0, 1.0)],
        CliffDwelling => &[(-76.0, -26.0, 76.0, 1.0)],
        Hoodoo => &[(-18.0, -8.0, 18.0, 1.0)],
        Saguaro => &[(-8.0, -5.0, 8.0, 1.0)],
        Inukshuk => &[(-16.0, -8.0, 16.0, 1.0)],
        Sage => &[(-10.0, -5.0, 10.0, 1.0)],
        Kayak => &[(-40.0, -8.0, 40.0, 1.0)],
        PrayerFlags | Ghat => &[],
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
        ForumFountain => &[(-52.0, -16.0, 52.0, 1.0)],
        Pharos => &[(-32.0, -22.0, 56.0, 1.0)],
        Taberna => &[(-44.0, -18.0, 60.0, 1.0)],
        WaysideTomb => &[(-46.0, -31.0, 64.0, 1.0)],
    }
}
