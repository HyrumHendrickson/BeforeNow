use super::*;

/// Low things for a border that must not hide the ground behind it.
const LOW: [(Kind, f32); 1] = [(Kind::SandRock, 1.0)];

pub(super) fn reed_landing(ex: &[Vec<Exit>]) -> Room {
    // the landing: a timber pier on the sea, a papyrus fringe along the shore, mud-brick houses with their jars and
    // a water lift, and date palms; the roads go east to the Great Peaks and south to the Hall of Pillars
    let mut b = B::new(REED_LANDING, "REED LANDING", Theme::Golden, 313, ex);
    b.clear_art = true;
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
    b.put_v(Kind::GoldenHouse, 690.0, 230.0, 0);
    b.put_v(Kind::GoldenHouse, 800.0, 450.0, 1);
    b.put_v(Kind::GoldenHouse, 660.0, 430.0, 2);
    b.put_v(Kind::WaterLift, 230.0, 190.0, 0);
    for (x, y, v) in [(170.0, 150.0, 0), (560.0, 150.0, 1), (760.0, 150.0, 2), (450.0, 150.0, 2)] {
        b.put_v(Kind::PapyrusStand, x, y, v);
    }
    for (x, y, v) in [(300.0, 480.0, 1), (190.0, 340.0, 2), (880.0, 200.0, 0)] {
        b.put_v(Kind::DatePalm, x, y, v);
    }
    b.put(Kind::Amphora, 330.0, 350.0);
    b.put(Kind::Amphora, 346.0, 356.0);
    b.border(&[Side::S, Side::E, Side::W], &LOW, 30.0);
    let land = R::new(44.0, 130.0, 916.0, 500.0);
    b.scatter(&[(Kind::SandRock, 1.0)], 6, land, 10.0);
    b.scatter(&[(Kind::DatePalm, 1.0)], 2, land, 14.0);
    b.folk(2, 430.0, 340.0);
    b.done()
}

pub(super) fn great_peaks(ex: &[Vec<Exit>]) -> Room {
    // the Great Peaks: two pyramids on the desert, a sphinx watching the crossroads, a pair of needles on the south road
    // and a stepped pyramid far off
    let mut b = B::new(GREAT_PEAKS, "THE GREAT PEAKS", Theme::Golden, 323, ex);
    b.clear_art = true;
    b.room.path_w = 28.0;
    let (w, s, e) = (side_exit(&b, Side::W), side_exit(&b, Side::S), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&w, (500.0, 360.0)));
    b.room.paths.push(from_gap(&s, (500.0, 360.0)));
    b.room.paths.push(from_gap(&e, (500.0, 360.0)));
    b.put_v(Kind::GreatPyramid, 270.0, 210.0, 0);
    b.put_v(Kind::GreatPyramid, 690.0, 190.0, 2);
    b.put_v(Kind::Androsphinx, 300.0, 440.0, 0);
    b.put_v(Kind::Needle, 440.0, 405.0, 0);
    b.put_v(Kind::Needle, 560.0, 405.0, 0);
    b.put_v(Kind::DatePalm, 830.0, 340.0, 2);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &LOW, 30.0);
    b.scatter(&[(Kind::SandRock, 1.0)], 7, WALK, 10.0);
    b.scatter(&[(Kind::DatePalm, 1.0)], 2, WALK, 14.0);
    b.done()
}

pub(super) fn hall_of_pillars(ex: &[Vec<Exit>]) -> Room {
    // the Hall of Pillars: a pylon with a flagged gate at the head of an avenue, needles and seated colossi before it,
    // a columned hall off the road, palms
    let mut b = B::new(HALL_OF_PILLARS, "THE HALL OF PILLARS", Theme::Golden, 333, ex);
    b.clear_art = true;
    b.room.path_w = 28.0;
    let (n, e) = (side_exit(&b, Side::N), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&n, (480.0, 270.0)));
    b.room.paths.push(vec![(480.0, 270.0), (480.0, 350.0)]);
    b.room.paths.push(from_gap(&e, (480.0, 350.0)));
    b.room.plazas.push((R::new(420.0, 214.0, 540.0, 240.0), false));
    b.put_v(Kind::PylonGate, 480.0, 190.0, 0);
    b.put_v(Kind::Needle, 360.0, 270.0, 0);
    b.put_v(Kind::Needle, 600.0, 270.0, 0);
    b.put_v(Kind::Hypostyle, 190.0, 440.0, 0);
    for (i, y) in [300.0f32, 450.0].into_iter().enumerate() {
        for x in [416.0, 544.0] {
            b.put_v(Kind::LotusColumn, x, y, i as u32 * 2);
        }
    }
    for (x, y, v) in [(180.0, 160.0, 0), (820.0, 150.0, 1), (790.0, 420.0, 0), (870.0, 200.0, 2)] {
        b.put_v(Kind::DatePalm, x, y, v);
    }
    b.border(&[Side::N, Side::S, Side::W, Side::E], &LOW, 30.0);
    b.scatter(&[(Kind::SandRock, 1.0)], 6, WALK, 10.0);
    b.folk(crate::characters::PRIEST, 480.0, 330.0);
    b.done()
}

pub(super) fn valley_of_sleepers(ex: &[Vec<Exit>]) -> Room {
    // the Valley of Sleepers: rock tombs cut into the cliffs at the head of the valley, two seated colossi beside the
    // road, a small mortuary hall, a needle, the workmen's houses
    let mut b = B::new(VALLEY_OF_SLEEPERS, "THE VALLEY OF SLEEPERS", Theme::Golden, 343, ex);
    b.clear_art = true;
    b.room.path_w = 26.0;
    let (n, w) = (side_exit(&b, Side::N), side_exit(&b, Side::W));
    b.room.paths.push(from_gap(&n, (480.0, 310.0)));
    b.room.paths.push(from_gap(&w, (480.0, 310.0)));
    b.put_v(Kind::RockTomb, 150.0, 170.0, 0);
    b.put_v(Kind::RockTomb, 620.0, 160.0, 1);
    b.put_v(Kind::RockTomb, 800.0, 170.0, 2);
    b.put_v(Kind::Colossus, 340.0, 270.0, 0);
    b.put_v(Kind::Colossus, 640.0, 270.0, 0);
    b.put_v(Kind::Hypostyle, 200.0, 430.0, 1);
    b.put_v(Kind::GoldenHouse, 790.0, 420.0, 1);
    b.put_v(Kind::Needle, 400.0, 410.0, 2);
    b.put(Kind::Amphora, 560.0, 400.0);
    b.put(Kind::Amphora, 576.0, 406.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &LOW, 30.0);
    let land = R::new(44.0, 190.0, 916.0, 500.0);
    b.scatter(&[(Kind::SandRock, 1.0)], 7, land, 10.0);
    b.scatter(&[(Kind::DatePalm, 1.0)], 2, land, 14.0);
    b.done()
}

pub(super) fn great_river(ex: &[Vec<Exit>]) -> Room {
    // the great river runs north to south; one long bridge carries the road across. Boats of every kind sail on it,
    // lotus floats at its edge, water lifts and houses stand on the banks
    let mut b = B::new(GREAT_RIVER, "THE GREAT RIVER", Theme::Golden, 916, ex);
    b.clear_art = true;
    b.room.water.push(Water::Pond { cx: 600.0, cy: 280.0, rx: 135.0, ry: 330.0 });
    b.room.decks.push(R::new(450.0, 290.0, 750.0, 314.0));
    b.room.path_w = 28.0;
    let w = side_exit(&b, Side::W);
    b.room.paths.push(from_gap(&w, (452.0, 302.0)));
    let e = side_exit(&b, Side::E);
    b.room.paths.push(from_gap(&e, (748.0, 302.0)));
    for (x, y, v) in [(600.0, 150.0, 0), (600.0, 235.0, 1), (590.0, 410.0, 2), (600.0, 500.0, 1)] {
        b.put_v(Kind::Barque, x, y, v);
    }
    b.put_v(Kind::PapyrusStand, 722.0, 372.0, 1);
    for (x, y, v) in [(448.0, 200.0, 0), (436.0, 475.0, 2), (752.0, 190.0, 2)] {
        b.put_v(Kind::PapyrusStand, x, y, v);
    }
    b.put_v(Kind::WaterLift, 790.0, 250.0, 0);
    b.put_v(Kind::WaterLift, 400.0, 400.0, 2);
    b.put_v(Kind::Needle, 830.0, 380.0, 1);
    b.put_v(Kind::GoldenHouse, 840.0, 190.0, 0);
    b.put_v(Kind::GoldenHouse, 220.0, 190.0, 1);
    for (x, y, v) in [(330.0, 330.0, 0), (360.0, 470.0, 1), (880.0, 470.0, 0)] {
        b.put_v(Kind::DatePalm, x, y, v);
    }
    b.border(&[Side::N, Side::S], &LOW, 30.0);
    let land = R::new(44.0, 90.0, 916.0, 500.0);
    b.scatter(&[(Kind::SandRock, 1.0)], 5, land, 10.0);
    b.done()
}
