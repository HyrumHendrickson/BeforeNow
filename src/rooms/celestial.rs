use super::*;

/// The trees of the courts: bamboo, plum and pine, with clipped bushes between.
const GROVE: [(Kind, f32); 3] = [(Kind::BambooStand, 0.45), (Kind::PlumTree, 0.35), (Kind::Bush, 0.2)];

/// Low things for an edge that must not hide the ground behind it.
const LOW: [(Kind, f32); 1] = [(Kind::Bush, 1.0)];

pub(super) fn long_wall(ex: &[Vec<Exit>]) -> Room {
    // the Long Wall: a grey brick wall with a watchtower and a beacon tower across the north-west of the room, open to the east, a memorial arch
    // over the south road, guardian lions at the crossing, a garden kiosk and a tea house, plum and bamboo
    let mut b = B::new(LONG_WALL, "THE LONG WALL", Theme::Celestial, 618, ex);
    b.clear_art = true;
    b.room.path_w = 28.0;
    let c = (480.0, 320.0);
    for side in [Side::N, Side::W, Side::S, Side::E] {
        let e = side_exit(&b, side);
        b.room.paths.push(from_gap(&e, c));
    }
    for (x, v) in [(133.0, 1), (827.0, 2)] {
        b.put_v(Kind::Rampart, x, 150.0, v);
    }
    b.put_v(Kind::Paifang, 480.0, 400.0, 0);
    b.put_v(Kind::StoneLion, 440.0, 280.0, 0);
    b.put_v(Kind::StoneLion, 520.0, 280.0, 1);
    b.put_v(Kind::Gazebo, 250.0, 430.0, 0);
    b.put_v(Kind::TeaPavilion, 740.0, 440.0, 0);
    for (x, y) in [(330.0, 250.0), (630.0, 250.0)] {
        b.put_v(Kind::PalaceLantern, x, y, 0);
    }
    b.border(&[Side::N, Side::S, Side::W, Side::E], &LOW, 26.0);
    let land = R::new(44.0, 250.0, 916.0, 500.0);
    b.scatter(&[(Kind::BambooStand, 0.5), (Kind::PlumTree, 0.5)], 5, land, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 8, land, 8.0);
    b.done()
}

pub(super) fn vermilion_palace(ex: &[Vec<Exit>]) -> Room {
    // the Vermilion Palace: a great hall of nine bays on its terrace, a pagoda to the east, a memorial arch over the
    // northern road, lions before the arch, lanterns down the road, a tea house and a kiosk
    let mut b = B::new(VERMILION_PALACE, "THE VERMILION PALACE", Theme::Celestial, 629, ex);
    b.clear_art = true;
    b.room.path_w = 28.0;
    for side in [Side::N, Side::E, Side::S] {
        let e = side_exit(&b, side);
        b.room.paths.push(from_gap(&e, (480.0, 310.0)));
    }
    b.room.plazas.push((R::new(400.0, 262.0, 560.0, 292.0), false));
    b.put_v(Kind::Paifang, 480.0, 150.0, 0);
    b.put_v(Kind::ImperialHall, 190.0, 250.0, 0);
    b.put_v(Kind::TierPagoda, 800.0, 220.0, 0);
    b.put_v(Kind::StoneLion, 436.0, 210.0, 0);
    b.put_v(Kind::StoneLion, 524.0, 210.0, 1);
    b.put_v(Kind::TeaPavilion, 720.0, 440.0, 1);
    b.put_v(Kind::Gazebo, 150.0, 450.0, 2);
    for (x, y) in [(600.0, 250.0), (360.0, 410.0)] {
        b.put_v(Kind::PalaceLantern, x, y, 0);
    }
    b.border(&[Side::N, Side::W, Side::E], &GROVE, 26.0);
    b.border(&[Side::S], &LOW, 26.0);
    b.scatter(&[(Kind::PlumTree, 0.6), (Kind::BambooStand, 0.4)], 5, WALK, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 8, WALK, 8.0);
    b.done()
}

pub(super) fn clay_army(ex: &[Vec<Exit>]) -> Room {
    // the Clay Army: a long pit of earth lanes with ranks of terracotta soldiers, archers and horses, a tea house and a
    // kiosk by the road, lions at the entrance
    let mut b = B::new(CLAY_ARMY, "THE CLAY ARMY", Theme::Celestial, 636, ex);
    b.clear_art = true;
    b.room.path_w = 26.0;
    let s = side_exit(&b, Side::S);
    b.room.marks.push(Mark::Pit { x0: 200.0, y0: 130.0, x1: 780.0, y1: 380.0 });
    b.room.extra.push(R::new(192.0, 122.0, 788.0, 388.0));
    b.room.paths.push(vec![(10.0, 270.0), (100.0, 280.0), (130.0, 420.0), (300.0, 440.0), (480.0, 430.0)]);
    b.room.paths.push(from_gap(&s, (480.0, 430.0)));
    // ranks: spearmen at the front of each lane, archers behind them, the horses in the last rank
    for row in 0..4 {
        for col in 0..11 {
            let (x, y) = (225.0 + col as f32 * 52.0 + (row % 2) as f32 * 4.0, 215.0 + row as f32 * 54.0);
            let v = match row {
                0 | 1 => 0,
                2 => 1,
                _ => 2,
            };
            b.put_v(Kind::ClayWarrior, x, y, v);
        }
    }
    b.put_v(Kind::StoneLion, 840.0, 440.0, 0);
    b.put_v(Kind::StoneLion, 790.0, 440.0, 1);
    b.put_v(Kind::PalaceLantern, 170.0, 130.0, 0);
    b.put_v(Kind::PalaceLantern, 810.0, 130.0, 0);
    b.put_v(Kind::TeaPavilion, 600.0, 480.0, 2);
    b.border(&[Side::N, Side::W, Side::E], &GROVE, 26.0);
    b.border(&[Side::S], &LOW, 26.0);
    let strip = R::new(44.0, 410.0, 916.0, 500.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, strip, 8.0);
    b.done()
}

pub(super) fn mist_river(ex: &[Vec<Exit>]) -> Room {
    // Mist River: karst towers wrapped in mist above a jade river mouth, two piers with junks, lanterns along the
    // pier road, a kiosk, bamboo and plum
    let mut b = B::new(MIST_RIVER, "MIST RIVER", Theme::Celestial, 646, ex);
    b.clear_art = true;
    b.room.water.push(Water::EastSea { edge: 200.0 });
    b.room.water.push(Water::SouthSea { edge: 110.0 });
    b.east_pier(320.0, Kind::Junk, vec![(SUNRISE_COVE, 0), (TIDE_LANDING, 0)]);
    b.south_pier(420.0, Kind::Junk, vec![(RED_PLAINS, 0)]);
    b.room.path_w = 26.0;
    let (n, w) = (side_exit(&b, Side::N), side_exit(&b, Side::W));
    b.room.paths.push(from_gap(&n, (470.0, 320.0)));
    b.room.paths.push(from_gap(&w, (470.0, 320.0)));
    b.room.paths.push(vec![(470.0, 320.0), (600.0, 322.0), (688.0, 320.0)]);
    b.room.paths.push(vec![(470.0, 320.0), (440.0, 345.0), (420.0, 380.0)]);
    b.put_v(Kind::KarstPeak, 170.0, 250.0, 1);
    b.put_v(Kind::KarstPeak, 360.0, 240.0, 0);
    b.put_v(Kind::KarstPeak, 620.0, 245.0, 2);
    b.put_v(Kind::KarstPeak, 230.0, 420.0, 2);
    b.put_v(Kind::Junk, 850.0, 150.0, 0);
    b.put_v(Kind::Junk, 840.0, 470.0, 2);
    b.put_v(Kind::PalaceLantern, 560.0, 352.0, 0);
    b.put_v(Kind::PalaceLantern, 660.0, 352.0, 0);
    b.put_v(Kind::Gazebo, 630.0, 420.0, 1);
    b.room.ambient.push(Ambient::Mist);
    b.border(&[Side::N, Side::W], &GROVE, 24.0);
    let land = R::new(44.0, 90.0, 690.0, 400.0);
    b.scatter(&[(Kind::BambooStand, 0.6), (Kind::PlumTree, 0.4)], 6, land, 12.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, land, 8.0);
    b.folk(crate::characters::SAGE, 540.0, 360.0);
    b.done()
}

/// The ancient dragon's lair: a bare scorched cavern mouth of karst pillars, with the dragon coiled at the far end.
pub(super) fn dragon_lair(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(DRAGON_LAIR, "THE DRAGON'S LAIR", Theme::Celestial, 686, ex);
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
        b.put(Kind::Rock, x, y);
    }
    b.put(Kind::KarstPeak, 110.0, 250.0);
    b.put(Kind::KarstPeak, 850.0, 250.0);
    b.room.ambient.push(Ambient::Mist);
    b.border(&[Side::N, Side::W, Side::E, Side::S], &[(Kind::Bush, 1.0)], 24.0);
    b.done()
}
