use super::*;

pub(super) fn cliff_monastery(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(CLIFF_MONASTERY, "THE CLIFF GOMPA", Theme::Himalaya, 727, ex);
    b.room.path_w = 26.0;
    let (n, e) = (side_exit(&b, Side::N), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&n, (480.0, 300.0)));
    b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    let s = side_exit(&b, Side::S);
    b.room.paths.push(from_gap(&s, (480.0, 300.0)));
    b.room.paths.push(vec![(480.0, 300.0), (580.0, 296.0), (680.0, 278.0)]);
    b.reserve.push(R::new(440.0, 56.0, 520.0, 500.0));
    b.put(Kind::Dzong, 690.0, 262.0);
    b.put(Kind::Stupa, 250.0, 250.0);
    b.put(Kind::PrayerWheels, 340.0, 350.0);
    b.put(Kind::Flags, 560.0, 430.0);
    b.put(Kind::ManiWall, 720.0, 440.0);
    b.put(Kind::Yak, 200.0, 400.0);
    b.put(Kind::Yak, 270.0, 440.0);
    b.put(Kind::SnowRock, 150.0, 170.0);
    b.put(Kind::SnowRock, 860.0, 420.0);
    b.border(&[Side::S, Side::W, Side::E], &[(Kind::SnowPine, 0.5), (Kind::SnowRock, 0.5)], 26.0);
    let land = R::new(44.0, 110.0, 916.0, 500.0);
    b.scatter(&[(Kind::SnowPine, 1.0)], 8, land, 14.0);
    b.scatter(&[(Kind::SnowRock, 0.6), (Kind::Boulder, 0.4)], 8, land, 8.0);
    b.done()
}

pub(super) fn pearl_tomb(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(PEARL_TOMB, "THE PEARL TOMB", Theme::Lotus, 828, ex);
    b.room.path_w = 30.0;
    let (w, s) = (side_exit(&b, Side::W), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&w, (480.0, 310.0)));
    b.room.paths.push(from_gap(&s, (480.0, 310.0)));
    b.room.paths.push(vec![(480.0, 310.0), (480.0, 250.0)]);
    // two long reflecting pools with a causeway between them
    b.room.water.push(Water::Pond { cx: 330.0, cy: 330.0, rx: 120.0, ry: 30.0 });
    b.room.water.push(Water::Pond { cx: 630.0, cy: 330.0, rx: 120.0, ry: 30.0 });
    b.reserve.push(R::new(440.0, 240.0, 520.0, 480.0));
    b.put(Kind::PearlTomb, 480.0, 250.0);
    for (x, y) in [(220.0, 200.0), (740.0, 200.0), (220.0, 440.0), (740.0, 440.0)] {
        b.put(Kind::Cypress, x, y);
    }
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::Cypress, 0.5), (Kind::Bush, 0.4), (Kind::Palm, 0.1)],
        26.0,
    );
    b.scatter(&[(Kind::Bush, 1.0)], 10, WALK, 8.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 6, WALK, 14.0);
    b.done()
}

pub(super) fn stair_ghats(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(STAIR_GHATS, "THE LAMP TEMPLE", Theme::Lotus, 838, ex);
    b.folk(crate::characters::MONK, 400.0, 330.0);
    b.room.water.push(Water::SouthSea { edge: 120.0 });
    b.room.path_w = 28.0;
    let (n, w) = (side_exit(&b, Side::N), side_exit(&b, Side::W));
    b.room.paths.push(from_gap(&n, (480.0, 290.0)));
    b.room.paths.push(from_gap(&w, (480.0, 290.0)));
    b.room.paths.push(vec![(480.0, 290.0), (480.0, 340.0)]);
    b.room.paths.push(vec![(480.0, 290.0), (600.0, 284.0), (700.0, 250.0)]);
    b.reserve.push(R::new(380.0, 240.0, 580.0, 400.0));
    b.put(Kind::Shikhara, 270.0, 220.0);
    b.put(Kind::Gopuram, 700.0, 236.0);
    b.put(Kind::GhatSteps, 480.0, 392.0);
    b.put(Kind::Elephant, 240.0, 350.0);
    b.put(Kind::Elephant, 740.0, 340.0);
    b.put(Kind::Flags, 480.0, 170.0);
    for (x, y) in [(150.0, 150.0), (820.0, 140.0), (130.0, 420.0), (850.0, 420.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.border(&[Side::N, Side::W, Side::E], &[(Kind::Palm, 0.4), (Kind::Bush, 0.4), (Kind::Cypress, 0.2)], 28.0);
    b.scatter(&[(Kind::Bush, 1.0)], 8, R::new(44.0, 90.0, 916.0, 400.0), 8.0);
    b.done()
}

pub(super) fn long_wall(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(LONG_WALL, "THE LONG WALL", Theme::China, 616, ex);
    b.room.path_w = 28.0;
    let c = (480.0, 320.0);
    for side in [Side::N, Side::W, Side::S, Side::E] {
        let e = side_exit(&b, side);
        b.room.paths.push(from_gap(&e, c));
    }
    for x in [130.0, 370.0, 850.0] {
        b.put(Kind::WallSection, x, 150.0);
    }
    // a gate in the wall, flanked by a tower
    b.put(Kind::Pailou, 610.0, 150.0);
    b.put(Kind::Watchtower, 250.0, 170.0);
    b.put(Kind::Watchtower, 730.0, 170.0);
    for (x, y) in [(300.0, 250.0), (660.0, 250.0), (300.0, 400.0), (660.0, 400.0)] {
        b.put(Kind::Lantern, x, y);
    }
    b.put(Kind::GuardianLion, 440.0, 230.0);
    b.put(Kind::GuardianLion, 520.0, 230.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::Bamboo, 0.5), (Kind::Bush, 0.3), (Kind::Rock, 0.2)], 26.0);
    let land = R::new(44.0, 190.0, 916.0, 500.0);
    b.scatter(&[(Kind::Bamboo, 0.5), (Kind::Cherry, 0.5)], 8, land, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 8, land, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 5, land, 8.0);
    b.done()
}

pub(super) fn vermilion_palace(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(VERMILION_PALACE, "THE VERMILION PALACE", Theme::China, 626, ex);
    b.room.path_w = 28.0;
    for side in [Side::N, Side::E, Side::S] {
        let e = side_exit(&b, side);
        b.room.paths.push(from_gap(&e, (480.0, 310.0)));
    }
    b.reserve.push(R::new(440.0, 56.0, 530.0, 470.0));
    b.put(Kind::Pailou, 480.0, 150.0);
    b.put(Kind::PalaceHall, 285.0, 280.0);
    b.put(Kind::GuardianLion, 440.0, 200.0);
    b.put(Kind::GuardianLion, 520.0, 200.0);
    b.put(Kind::Pagoda, 780.0, 200.0);
    b.put(Kind::TeaTerrace, 760.0, 440.0);
    b.put(Kind::TeaTerrace, 130.0, 460.0);
    for (x, y) in [(600.0, 260.0), (600.0, 360.0), (340.0, 410.0), (230.0, 410.0)] {
        b.put(Kind::Lantern, x, y);
    }
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::Bamboo, 0.4), (Kind::Cherry, 0.3), (Kind::Bush, 0.3)],
        26.0,
    );
    b.scatter(&[(Kind::Cherry, 0.6), (Kind::Bamboo, 0.4)], 8, WALK, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 8, WALK, 8.0);
    b.done()
}

pub(super) fn clay_army(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(CLAY_ARMY, "THE CLAY ARMY", Theme::China, 636, ex);
    b.room.path_w = 26.0;
    let (w, s) = (side_exit(&b, Side::W), side_exit(&b, Side::S));
    b.room.marks.push(Mark::Pit { x0: 200.0, y0: 130.0, x1: 780.0, y1: 380.0 });
    b.room.extra.push(R::new(192.0, 122.0, 788.0, 388.0));
    b.room.paths.push(vec![(10.0, 270.0), (100.0, 280.0), (130.0, 420.0), (300.0, 440.0), (480.0, 430.0)]);
    let _ = w;
    b.room.paths.push(from_gap(&s, (480.0, 430.0)));
    // ranks of soldiers in the pit
    for row in 0..4 {
        for col in 0..11 {
            let (x, y) = (225.0 + col as f32 * 52.0 + (row % 2) as f32 * 4.0, 215.0 + row as f32 * 54.0);
            b.put(Kind::Warrior, x, y);
        }
    }
    b.put(Kind::GuardianLion, 840.0, 440.0);
    b.put(Kind::Lantern, 170.0, 130.0);
    b.put(Kind::Lantern, 810.0, 130.0);
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::Cherry, 0.3), (Kind::Bamboo, 0.4), (Kind::Bush, 0.3)],
        26.0,
    );
    let strip = R::new(44.0, 410.0, 916.0, 500.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, strip, 8.0);
    b.done()
}

pub(super) fn mist_river(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(MIST_RIVER, "MIST RIVER", Theme::China, 646, ex);
    b.room.water.push(Water::EastSea { edge: 200.0 });
    b.room.water.push(Water::SouthSea { edge: 110.0 });
    b.east_pier(320.0, Kind::Junk, vec![(SUNRISE_COVE, 0), (TIDE_LANDING, 0)]);
    b.south_pier(420.0, Kind::Junk, vec![(RED_PLAINS, 0)]);
    b.put(Kind::Junk, 840.0, 150.0);
    b.put(Kind::Junk, 830.0, 470.0);
    b.room.path_w = 26.0;
    let (n, w) = (side_exit(&b, Side::N), side_exit(&b, Side::W));
    b.room.paths.push(from_gap(&n, (470.0, 320.0)));
    b.room.paths.push(from_gap(&w, (470.0, 320.0)));
    b.room.paths.push(vec![(470.0, 320.0), (600.0, 322.0), (688.0, 320.0)]);
    b.room.paths.push(vec![(470.0, 320.0), (440.0, 345.0), (420.0, 380.0)]);
    for (x, y) in [(190.0, 160.0), (330.0, 120.0), (610.0, 150.0), (240.0, 390.0), (560.0, 396.0), (130.0, 300.0)] {
        b.put(Kind::Karst, x, y);
    }
    b.put(Kind::Lantern, 640.0, 290.0);
    b.put(Kind::Lantern, 640.0, 350.0);
    b.folk(crate::characters::SAGE, 540.0, 360.0);
    b.room.ambient.push(Ambient::Mist);
    b.border(&[Side::N, Side::W], &[(Kind::Bamboo, 0.6), (Kind::Bush, 0.2), (Kind::Rock, 0.2)], 24.0);
    let land = R::new(44.0, 90.0, 690.0, 400.0);
    b.scatter(&[(Kind::Bamboo, 1.0)], 10, land, 12.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, land, 8.0);
    b.done()
}

pub(super) fn sunrise_cove(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(SUNRISE_COVE, "FLOATING GATE COVE", Theme::Japan, 656, ex);
    b.room.water.push(Water::Sea { edge: 210.0 });
    b.west_pier(300.0, Kind::Raft, vec![(MIST_RIVER, 0)]);
    b.room.path_w = 24.0;
    let (e, s) = (side_exit(&b, Side::E), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    b.room.paths.push(from_gap(&s, (480.0, 300.0)));
    b.room.paths.push(vec![(480.0, 300.0), (380.0, 302.0), (272.0, 300.0)]);
    // the great red gate stands in the tide
    b.put(Kind::Torii, 110.0, 420.0);
    b.put(Kind::Torii, 90.0, 170.0);
    b.put(Kind::Torii, 150.0, 240.0);
    b.put(Kind::Torii, 140.0, 370.0);
    for (x, y) in [(330.0, 270.0), (330.0, 336.0), (420.0, 270.0), (420.0, 336.0)] {
        b.put(Kind::Lantern, x, y);
    }
    b.border(&[Side::N, Side::S, Side::E], &[(Kind::Cherry, 0.6), (Kind::Bamboo, 0.25), (Kind::Bush, 0.15)], 26.0);
    let land = R::new(260.0, 56.0, 916.0, 500.0);
    b.scatter(&[(Kind::Cherry, 1.0)], 12, land, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, land, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 5, land, 8.0);
    b.done()
}

pub(super) fn sacred_peak(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(SACRED_PEAK, "THE SACRED PEAK", Theme::Japan, 666, ex);
    b.room.path_w = 24.0;
    b.room.extra.push(R::new(0.0, -400.0, AW as f32, 176.0));
    let (w, s) = (side_exit(&b, Side::W), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&w, (480.0, 300.0)));
    b.room.paths.push(from_gap(&s, (480.0, 300.0)));
    b.room.water.push(Water::Pond { cx: 760.0, cy: 380.0, rx: 140.0, ry: 56.0 });
    b.put(Kind::Fuji, 480.0, 208.0);
    b.put(Kind::Torii, 480.0, 270.0);
    // the pond is a hot spring: steam, and snow monkeys soaking in it
    for (x, y) in [(720.0, 380.0), (790.0, 396.0), (760.0, 360.0), (830.0, 372.0)] {
        b.put(Kind::SnowMonkey, x, y);
    }
    b.put(Kind::SnowMonkey, 640.0, 440.0);
    for (x, y) in [(730.0, 370.0), (800.0, 380.0), (770.0, 400.0)] {
        b.room.ambient.push(Ambient::Steam { x, y });
    }
    for (x, y) in [(400.0, 330.0), (400.0, 390.0)] {
        b.put(Kind::Lantern, x, y);
    }
    b.border(&[Side::S, Side::W, Side::E], &[(Kind::Cherry, 0.6), (Kind::Bamboo, 0.25), (Kind::Bush, 0.15)], 26.0);
    let land = R::new(44.0, 190.0, 916.0, 500.0);
    b.scatter(&[(Kind::Cherry, 1.0)], 14, land, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, land, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 5, land, 8.0);
    b.done()
}

pub(super) fn white_heron(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(WHITE_HERON, "CASTLE OF THE WHITE HERON", Theme::Japan, 676, ex);
    b.folk(crate::characters::SENSEI, 420.0, 340.0);
    b.room.water.push(Water::SouthSea { edge: 110.0 });
    b.south_pier(400.0, Kind::Raft, vec![(TIDE_LANDING, 2), (FERN_WOOD, 2)]);
    b.room.path_w = 24.0;
    let (n, e) = (side_exit(&b, Side::N), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&n, (480.0, 330.0)));
    b.room.paths.push(from_gap(&e, (480.0, 330.0)));
    b.room.paths.push(vec![(480.0, 330.0), (440.0, 345.0), (400.0, 360.0)]);
    b.reserve.push(R::new(440.0, 56.0, 530.0, 400.0));
    b.put(Kind::Castle, 290.0, 290.0);
    b.put(Kind::Pagoda, 780.0, 190.0);
    for (x, y) in [(600.0, 280.0), (600.0, 380.0), (460.0, 396.0)] {
        b.put(Kind::Lantern, x, y);
    }
    b.border(&[Side::N, Side::W, Side::E], &[(Kind::Cherry, 0.6), (Kind::Bamboo, 0.25), (Kind::Bush, 0.15)], 26.0);
    b.scatter(&[(Kind::Cherry, 1.0)], 12, WALK, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, WALK, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 5, WALK, 8.0);
    b.done()
}

pub(super) fn quiet_garden(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(QUIET_GARDEN, "THE QUIET GARDEN", Theme::Japan, 686, ex);
    b.room.path_w = 22.0;
    let (n, w) = (side_exit(&b, Side::N), side_exit(&b, Side::W));
    // the koi pond with a red bridge, and a raked gravel garden
    b.room.water.push(Water::Pond { cx: 650.0, cy: 390.0, rx: 140.0, ry: 56.0 });
    b.room.decks.push(R::new(634.0, 326.0, 666.0, 454.0));
    b.room.ambient.push(Ambient::Koi { cx: 650.0, cy: 390.0, rx: 140.0, ry: 56.0, n: 6 });
    b.room.plazas.push((R::new(150.0, 110.0, 330.0, 220.0), false));
    b.room.paths.push(from_gap(&n, (480.0, 290.0)));
    b.room.paths.push(from_gap(&w, (480.0, 290.0)));
    b.room.paths.push(vec![(480.0, 290.0), (600.0, 300.0), (650.0, 330.0)]);
    for (x, y) in [(190.0, 150.0), (250.0, 180.0), (300.0, 140.0)] {
        b.put(Kind::Rock, x, y);
    }
    b.put(Kind::Pagoda, 800.0, 190.0);
    b.put(Kind::TeaHouse, 280.0, 400.0);
    for (x, y) in [(420.0, 250.0), (420.0, 330.0), (560.0, 250.0)] {
        b.put(Kind::Lantern, x, y);
    }
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::Cherry, 0.6), (Kind::Bamboo, 0.28), (Kind::Bush, 0.12)],
        26.0,
    );
    b.scatter(&[(Kind::Cherry, 1.0)], 12, WALK, 14.0);
    b.scatter(&[(Kind::Bamboo, 1.0)], 4, WALK, 12.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, WALK, 8.0);
    b.done()
}

/// The ancient dragon's lair: a bare scorched cavern mouth of karst pillars, with the dragon coiled at the far end.
pub(super) fn dragon_lair(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(DRAGON_LAIR, "THE DRAGON'S LAIR", Theme::China, 686, ex);
    b.clear_art = true;
    b.room.path_w = 40.0;
    let s = side_exit(&b, Side::S);
    b.room.paths.push(from_gap(&s, (480.0, 400.0)));
    b.room.paths.push(vec![(480.0, 400.0), (480.0, 220.0)]);
    b.reserve.push(R::new(60.0, 170.0, 900.0, 500.0));
    // the course: boulders to weave between, so that every lane of fire has a place to hide behind
    for (x, y) in [
        (262.0, 410.0),
        (700.0, 410.0),
        (408.0, 340.0),
        (552.0, 340.0),
        (190.0, 280.0),
        (770.0, 280.0),
        (335.0, 230.0),
        (625.0, 230.0),
    ] {
        b.put(Kind::Boulder, x, y);
    }
    b.put(Kind::Karst, 110.0, 250.0);
    b.put(Kind::Karst, 850.0, 250.0);
    b.room.ambient.push(Ambient::Mist);
    b.border(&[Side::N, Side::W, Side::E, Side::S], &[(Kind::Rock, 0.6), (Kind::Boulder, 0.4)], 24.0);
    b.done()
}
