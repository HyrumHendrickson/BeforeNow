use super::*;

pub(super) fn high_citadel(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(HIGH_CITADEL, "THE HIGH CITADEL", Theme::Greece, 505, ex);
    b.room.water.push(Water::NorthSea { edge: 50.0 });
    b.room.path_w = 30.0;
    let (w, e) = (side_exit(&b, Side::W), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&w, (470.0, 280.0)));
    b.room.paths.push(from_gap(&e, (470.0, 280.0)));
    b.room.plazas.push((R::new(330.0, 232.0, 590.0, 330.0), false));
    b.put(Kind::Temple, 460.0, 232.0);
    for (x, y) in [(160.0, 150.0), (210.0, 390.0), (130.0, 430.0), (780.0, 390.0)] {
        b.put(if (x as i32 / 10) % 2 == 0 { Kind::BrokenColumn } else { Kind::Column }, x, y);
    }
    b.put(Kind::Statue, 640.0, 380.0);
    // a hoplite before the temple
    b.folk(4, 400.0, 310.0);
    b.border(&[Side::S, Side::W, Side::E], &[(Kind::Olive, 0.45), (Kind::Cypress, 0.3), (Kind::Rock, 0.25)], 28.0);
    let land = R::new(44.0, 90.0, 916.0, 500.0);
    b.scatter(&[(Kind::Olive, 1.0)], 14, land, 14.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 6, land, 14.0);
    b.scatter(&[(Kind::Rock, 1.0)], 6, land, 8.0);
    b.done()
}

pub(super) fn high_meadows(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(HIGH_MEADOWS, "THE FLAG PASS", Theme::Himalaya, 707, ex);
    // the great range fills the top of the screen
    b.room.marks.push(Mark::Mountains);
    b.room.extra.push(R::new(0.0, -400.0, AW as f32, 96.0));
    b.room.path_w = 26.0;
    for side in [Side::W, Side::E, Side::S] {
        let e = side_exit(&b, side);
        b.room.paths.push(from_gap(&e, (470.0, 290.0)));
    }
    b.room.paths.push(vec![(470.0, 290.0), (480.0, 256.0)]);
    b.put(Kind::Stupa, 480.0, 226.0);
    b.put(Kind::Flags, 300.0, 200.0);
    b.put(Kind::Flags, 680.0, 200.0);
    b.put(Kind::Flags, 190.0, 330.0);
    b.put(Kind::Flags, 780.0, 340.0);
    b.put(Kind::Flags, 560.0, 440.0);
    b.put(Kind::ManiWall, 240.0, 410.0);
    b.put(Kind::ManiWall, 740.0, 420.0);
    b.put(Kind::SnowRock, 140.0, 180.0);
    b.put(Kind::SnowRock, 820.0, 170.0);
    for (x, y) in [(330.0, 360.0), (400.0, 390.0), (600.0, 370.0), (680.0, 330.0)] {
        b.put(Kind::Yak, x, y);
    }
    b.border(&[Side::S, Side::W, Side::E], &[(Kind::SnowPine, 0.3), (Kind::SnowRock, 0.7)], 26.0);
    let land = R::new(44.0, 110.0, 916.0, 500.0);
    b.scatter(&[(Kind::SnowPine, 1.0)], 4, land, 14.0);
    b.scatter(&[(Kind::SnowRock, 0.6), (Kind::Boulder, 0.4)], 10, land, 8.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, land, 8.0);
    b.done()
}

pub(super) fn stone_theatre(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(STONE_THEATRE, "THE STONE THEATRE", Theme::Greece, 515, ex);
    b.room.path_w = 28.0;
    b.room.marks.push(Mark::Seats { cx: 480.0, cy: 300.0, rx: 250.0, ry: 190.0 });
    b.reserve.push(R::new(200.0, 100.0, 760.0, 300.0));
    let (n, w, e, s) = (side_exit(&b, Side::N), side_exit(&b, Side::W), side_exit(&b, Side::E), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&n, (480.0, 250.0)));
    b.room.paths.push(from_gap(&w, (420.0, 280.0)));
    b.room.paths.push(from_gap(&e, (540.0, 280.0)));
    b.room.paths.push(vec![(480.0, 530.0), (470.0, 440.0), (330.0, 400.0), (290.0, 330.0), (400.0, 290.0)]);
    let _ = s;
    b.put(Kind::StageWall, 480.0, 356.0);
    for (x, y) in [(200.0, 400.0), (780.0, 400.0)] {
        b.put(Kind::Statue, x, y);
    }
    b.put(Kind::Amphora, 380.0, 410.0);
    b.put(Kind::Amphora, 396.0, 416.0);
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::Olive, 0.4), (Kind::Cypress, 0.35), (Kind::Rock, 0.25)],
        28.0,
    );
    let land = R::new(44.0, 90.0, 916.0, 500.0);
    b.scatter(&[(Kind::Olive, 1.0)], 6, land, 14.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 4, land, 14.0);
    b.scatter(&[(Kind::Rock, 1.0)], 5, land, 8.0);
    b.done()
}

pub(super) fn oracle_cliff(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(ORACLE_CLIFF, "ORACLE CLIFF", Theme::Greece, 525, ex);
    b.room.path_w = 26.0;
    b.room.marks.push(Mark::Chasm { x0: 700.0 });
    b.room.extra.push(R::new(704.0, -400.0, 1400.0, 940.0));
    b.room.plazas.push((R::new(400.0, 240.0, 600.0, 340.0), true));
    let w = side_exit(&b, Side::W);
    b.room.paths.push(from_gap(&w, (500.0, 292.0)));
    b.put(Kind::Tholos, 500.0, 290.0);
    for (x, y) in [(660.0, 140.0), (668.0, 420.0), (330.0, 160.0), (300.0, 420.0)] {
        b.put(Kind::Column, x, y);
    }
    let s = side_exit(&b, Side::S);
    b.room.paths.push(from_gap(&s, (500.0, 292.0)));
    b.put(Kind::Statue, 600.0, 360.0);
    b.put(Kind::Amphora, 420.0, 350.0);
    b.border(&[Side::N, Side::S, Side::W], &[(Kind::Olive, 0.45), (Kind::Cypress, 0.3), (Kind::Rock, 0.25)], 28.0);
    let land = R::new(44.0, 90.0, 690.0, 500.0);
    b.scatter(&[(Kind::Olive, 1.0)], 8, land, 14.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 5, land, 14.0);
    b.scatter(&[(Kind::Rock, 1.0)], 6, land, 8.0);
    b.done()
}

pub(super) fn whitewash_harbor(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(WHITEWASH_HARBOR, "WHITEWASH HARBOR", Theme::Greece, 535, ex);
    b.room.water.push(Water::SouthSea { edge: 110.0 });
    b.south_pier(620.0, Kind::Trireme, vec![(SHRINE_ISLE, 0), (REED_LANDING, 0)]);
    b.room.path_w = 26.0;
    let (n, w) = (side_exit(&b, Side::N), side_exit(&b, Side::W));
    b.room.paths.push(from_gap(&n, (470.0, 320.0)));
    b.room.paths.push(from_gap(&w, (470.0, 320.0)));
    b.room.paths.push(vec![(470.0, 320.0), (560.0, 328.0), (620.0, 340.0)]);
    for (i, (x, y)) in [
        (190.0, 160.0),
        (330.0, 130.0),
        (230.0, 370.0),
        (600.0, 150.0),
        (400.0, 392.0),
        (110.0, 270.0),
        (480.0, 130.0),
        (700.0, 200.0),
        (790.0, 330.0),
        (820.0, 160.0),
        (760.0, 390.0),
    ]
    .iter()
    .enumerate()
    {
        b.put(Kind::WhiteHouse, *x, *y + (i as f32 * 3.0) % 7.0);
    }
    b.put(Kind::MarketStall, 380.0, 262.0);
    b.put(Kind::MarketStall, 570.0, 262.0);
    b.put(Kind::MarketStall, 700.0, 340.0);
    b.put(Kind::Amphora, 540.0, 372.0);
    b.put(Kind::Amphora, 556.0, 378.0);
    b.border(&[Side::N, Side::W, Side::E], &[(Kind::Olive, 0.45), (Kind::Cypress, 0.3), (Kind::Rock, 0.25)], 28.0);
    let land = R::new(44.0, 90.0, 916.0, 400.0);
    b.scatter(&[(Kind::Olive, 1.0)], 8, land, 14.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 4, land, 14.0);
    b.scatter(&[(Kind::Rock, 1.0)], 5, land, 8.0);
    b.done()
}

pub(super) fn reed_landing(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(REED_LANDING, "REED LANDING", Theme::Egypt, 313, ex);
    b.room.water.push(Water::NorthSea { edge: 100.0 });
    b.north_pier(
        340.0,
        Kind::Felucca,
        vec![(LANTERN_HARBOR, 0), (WHITEWASH_HARBOR, 0), (DOLPHIN_ISLE, 2), (SHRINE_ISLE, 2)],
    );
    b.room.path_w = 26.0;
    let (e, s) = (side_exit(&b, Side::E), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    b.room.paths.push(from_gap(&s, (480.0, 300.0)));
    b.room.paths.push(vec![(480.0, 300.0), (400.0, 260.0), (340.0, 215.0)]);
    for (x, y) in [(440.0, 160.0), (520.0, 150.0), (600.0, 165.0), (250.0, 160.0), (200.0, 180.0), (720.0, 150.0)] {
        b.put(Kind::Reed, x, y);
    }
    for (x, y) in [(640.0, 220.0), (780.0, 250.0), (700.0, 420.0)] {
        b.put(Kind::MudHut, x, y);
    }
    for (x, y) in [(560.0, 190.0), (330.0, 420.0), (820.0, 330.0), (180.0, 330.0), (900.0, 200.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.put(Kind::Amphora, 330.0, 350.0);
    b.put(Kind::Amphora, 346.0, 356.0);
    // a sun-priest by the river path
    b.folk(2, 430.0, 340.0);
    b.border(&[Side::S, Side::E, Side::W], &[(Kind::SandRock, 0.55), (Kind::Palm, 0.45)], 30.0);
    let land = R::new(44.0, 130.0, 916.0, 500.0);
    b.scatter(&[(Kind::SandRock, 0.6), (Kind::Rock, 0.4)], 7, land, 10.0);
    b.scatter(&[(Kind::Palm, 1.0)], 3, land, 14.0);
    b.done()
}

pub(super) fn great_peaks(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(GREAT_PEAKS, "THE GREAT PEAKS", Theme::Egypt, 323, ex);
    b.room.path_w = 28.0;
    let (w, s, e) = (side_exit(&b, Side::W), side_exit(&b, Side::S), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&w, (500.0, 360.0)));
    b.room.paths.push(from_gap(&s, (500.0, 360.0)));
    b.room.paths.push(from_gap(&e, (500.0, 360.0)));
    b.reserve.push(R::new(440.0, 300.0, 560.0, 480.0));
    b.put(Kind::Pyramid, 300.0, 250.0);
    b.put(Kind::Pyramid, 650.0, 200.0);
    b.put(Kind::SmallPyramid, 800.0, 330.0);
    b.put(Kind::Sphinx, 470.0, 300.0);
    b.put(Kind::Obelisk, 420.0, 400.0);
    b.put(Kind::Obelisk, 580.0, 400.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::SandRock, 0.55), (Kind::Palm, 0.45)], 30.0);
    b.scatter(&[(Kind::SandRock, 0.5), (Kind::Rock, 0.5)], 9, WALK, 10.0);
    b.scatter(&[(Kind::Palm, 1.0)], 3, WALK, 14.0);
    b.done()
}

pub(super) fn hall_of_pillars(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(HALL_OF_PILLARS, "THE HALL OF PILLARS", Theme::Egypt, 333, ex);
    b.folk(crate::characters::PRIEST, 480.0, 330.0);
    b.room.path_w = 28.0;
    let (n, e) = (side_exit(&b, Side::N), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&n, (480.0, 270.0)));
    b.room.paths.push(vec![(480.0, 270.0), (480.0, 350.0)]);
    b.room.paths.push(from_gap(&e, (480.0, 350.0)));
    b.reserve.push(R::new(380.0, 56.0, 580.0, 300.0));
    b.put(Kind::Pylon, 480.0, 190.0);
    b.put(Kind::Obelisk, 360.0, 260.0);
    b.put(Kind::Obelisk, 600.0, 260.0);
    for (i, y) in [330.0f32, 390.0, 450.0].iter().enumerate() {
        for x in [380.0, 580.0] {
            b.put(Kind::PapyrusColumn, x + (i as f32) * 0.0, *y);
        }
    }
    for (x, y) in [(180.0, 160.0), (240.0, 400.0), (820.0, 150.0), (790.0, 420.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::SandRock, 0.55), (Kind::Palm, 0.45)], 30.0);
    b.scatter(&[(Kind::SandRock, 0.5), (Kind::Rock, 0.5)], 8, WALK, 10.0);
    b.done()
}

pub(super) fn valley_of_sleepers(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(VALLEY_OF_SLEEPERS, "THE VALLEY OF SLEEPERS", Theme::Egypt, 343, ex);
    b.room.path_w = 26.0;
    let (n, w) = (side_exit(&b, Side::N), side_exit(&b, Side::W));
    b.room.paths.push(from_gap(&n, (480.0, 310.0)));
    b.room.paths.push(from_gap(&w, (480.0, 310.0)));
    for x in [140.0, 300.0, 660.0, 820.0] {
        b.put(Kind::CliffTomb, x, 160.0);
    }
    b.put(Kind::Obelisk, 400.0, 220.0);
    b.put(Kind::Obelisk, 560.0, 220.0);
    b.put(Kind::MudHut, 780.0, 400.0);
    b.put(Kind::Amphora, 230.0, 380.0);
    b.put(Kind::Amphora, 246.0, 386.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::SandRock, 0.7), (Kind::Palm, 0.3)], 30.0);
    let land = R::new(44.0, 190.0, 916.0, 500.0);
    b.scatter(&[(Kind::SandRock, 0.6), (Kind::Rock, 0.4)], 9, land, 10.0);
    b.scatter(&[(Kind::Palm, 1.0)], 3, land, 14.0);
    b.done()
}

pub(super) fn dolphin_isle(ex: &[Vec<Exit>]) -> Room {
    // a small Greek island of olive groves and a round temple, with dolphins in the bay
    let mut b = B::new(DOLPHIN_ISLE, "DOLPHIN ISLE", Theme::Greece, 896, ex);
    b.room.water.push(Water::Island { cx: 480.0, cy: 285.0, rx: 330.0, ry: 172.0 });
    b.north_pier(480.0, Kind::Trireme, vec![(LANTERN_HARBOR, 0)]);
    b.east_pier(320.0, Kind::Trireme, vec![(SHRINE_ISLE, 1)]);
    b.south_pier(480.0, Kind::Trireme, vec![(REED_LANDING, 0)]);
    b.room.path_w = 22.0;
    b.room.paths.push(vec![(480.0, 130.0), (480.0, 300.0), (480.0, 440.0)]);
    b.room.paths.push(vec![(480.0, 320.0), (600.0, 322.0), (690.0, 320.0)]);
    b.reserve.push(R::new(450.0, 56.0, 510.0, 500.0));
    b.put(Kind::Tholos, 330.0, 240.0);
    b.put(Kind::Fountain, 610.0, 250.0);
    for (x, y) in [(260.0, 330.0), (560.0, 400.0), (680.0, 200.0), (370.0, 170.0)] {
        b.put(Kind::Olive, x, y);
    }
    for (x, y) in [(260.0, 200.0), (720.0, 350.0)] {
        b.put(Kind::Cypress, x, y);
    }
    b.put(Kind::Statue, 400.0, 380.0);
    b.put(Kind::Amphora, 630.0, 380.0);
    b.room.ambient.push(Ambient::Dolphins { cx: 480.0, cy: 285.0, rx: 392.0, ry: 218.0, n: 3 });
    let isle = R::new(190.0, 140.0, 780.0, 440.0);
    b.scatter(&[(Kind::Olive, 1.0)], 4, isle, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, isle, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 4, isle, 8.0);
    b.done()
}

pub(super) fn shrine_isle(ex: &[Vec<Exit>]) -> Room {
    // a rocky isle with a hilltop temple of columns, and a lighthouse for the ships
    let mut b = B::new(SHRINE_ISLE, "SHRINE ISLE", Theme::Greece, 906, ex);
    b.room.water.push(Water::Island { cx: 480.0, cy: 285.0, rx: 330.0, ry: 172.0 });
    b.north_pier(480.0, Kind::Trireme, vec![(WHITEWASH_HARBOR, 0)]);
    b.west_pier(300.0, Kind::Trireme, vec![(DOLPHIN_ISLE, 1)]);
    b.south_pier(480.0, Kind::Trireme, vec![(REED_LANDING, 0)]);
    b.room.path_w = 22.0;
    b.room.paths.push(vec![(480.0, 130.0), (480.0, 300.0), (480.0, 440.0)]);
    b.room.paths.push(vec![(272.0, 300.0), (380.0, 300.0), (480.0, 304.0)]);
    b.reserve.push(R::new(450.0, 56.0, 510.0, 500.0));
    b.put(Kind::Temple, 640.0, 250.0);
    b.put(Kind::Lighthouse, 300.0, 230.0);
    for (x, y) in [(560.0, 400.0), (380.0, 400.0), (720.0, 360.0)] {
        b.put(Kind::Cypress, x, y);
    }
    b.put(Kind::Olive, 260.0, 350.0);
    b.put(Kind::BrokenColumn, 400.0, 170.0);
    b.put(Kind::Column, 560.0, 160.0);
    b.room.ambient.push(Ambient::Dolphins { cx: 480.0, cy: 285.0, rx: 392.0, ry: 218.0, n: 2 });
    let isle = R::new(190.0, 140.0, 780.0, 440.0);
    b.scatter(&[(Kind::Rock, 1.0)], 6, isle, 8.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, isle, 8.0);
    b.done()
}

pub(super) fn great_river(ex: &[Vec<Exit>]) -> Room {
    // the great river runs north to south; one long bridge carries the road across
    let mut b = B::new(GREAT_RIVER, "THE GREAT RIVER", Theme::Egypt, 916, ex);
    b.room.water.push(Water::Pond { cx: 600.0, cy: 280.0, rx: 120.0, ry: 330.0 });
    b.room.decks.push(R::new(468.0, 290.0, 732.0, 314.0));
    b.room.path_w = 28.0;
    let w = side_exit(&b, Side::W);
    b.room.paths.push(from_gap(&w, (472.0, 302.0)));
    let e = side_exit(&b, Side::E);
    b.room.paths.push(from_gap(&e, (730.0, 302.0)));
    for (x, y) in [(560.0, 130.0), (640.0, 210.0), (580.0, 400.0), (650.0, 470.0)] {
        b.put(Kind::Felucca, x, y);
    }
    for (x, y) in [(540.0, 240.0), (660.0, 350.0), (540.0, 450.0), (680.0, 90.0)] {
        b.put(Kind::ReedBoat, x, y);
    }
    for (x, y) in [(448.0, 200.0), (440.0, 250.0), (452.0, 360.0), (440.0, 420.0), (744.0, 190.0), (750.0, 410.0)] {
        b.put(Kind::Reed, x, y);
    }
    b.put(Kind::Shaduf, 770.0, 250.0);
    b.put(Kind::Shaduf, 400.0, 400.0);
    b.put(Kind::Obelisk, 820.0, 380.0);
    for (x, y) in [(830.0, 190.0), (880.0, 420.0)] {
        b.put(Kind::MudHut, x, y);
    }
    for (x, y) in [(330.0, 180.0), (360.0, 440.0), (800.0, 130.0), (880.0, 260.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::SandRock, 0.55), (Kind::Palm, 0.45)], 30.0);
    b.scatter(&[(Kind::SandRock, 0.5), (Kind::Rock, 0.5)], 6, WALK, 10.0);
    b.scatter(&[(Kind::Palm, 1.0)], 4, WALK, 14.0);
    b.done()
}

/// The games field below the Oracle Cliff: a long running track between two pairs of columns, statues of victors, and the
/// philosopher, who teaches only those with a strong body.
pub(super) fn running_field(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(RUNNING_FIELD, "THE RUNNING FIELD", Theme::Greece, 545, ex);
    b.room.path_w = 34.0;
    let n = side_exit(&b, Side::N);
    b.room.paths.push(from_gap(&n, (480.0, 300.0)));
    b.room.paths.push(vec![(90.0, 300.0), (480.0, 300.0), (870.0, 300.0)]);
    b.reserve.push(R::new(60.0, 240.0, 900.0, 360.0));
    // the start and finish: a pair of columns each, with a victor's statue beyond
    for x in [112.0, 846.0] {
        b.put(Kind::Column, x, 262.0);
        b.put(Kind::Column, x, 346.0);
    }
    b.put(Kind::Statue, 250.0, 190.0);
    b.put(Kind::Statue, 710.0, 190.0);
    b.put(Kind::Amphora, 330.0, 400.0);
    b.put(Kind::Amphora, 346.0, 406.0);
    b.folk(crate::characters::THINKER, 480.0, 190.0);
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::Olive, 0.45), (Kind::Cypress, 0.3), (Kind::Rock, 0.25)],
        28.0,
    );
    let land = R::new(44.0, 90.0, 916.0, 500.0);
    b.scatter(&[(Kind::Olive, 1.0)], 6, land, 14.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 4, land, 14.0);
    b.scatter(&[(Kind::Rock, 1.0)], 4, land, 8.0);
    b.done()
}
