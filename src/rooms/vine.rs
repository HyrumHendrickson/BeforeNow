use super::*;

/// Low things for an edge that must not hide the ground behind it: undergrowth, ferns.
const LOW: [(Kind, f32); 2] = [(Kind::Bush, 0.6), (Kind::Fern, 0.4)];

/// The tall trees of the forest, kept to the lower part of a room where they fit on the screen.
const TALL: [(Kind, f32); 2] = [(Kind::Jungle, 0.7), (Kind::CohunePalm, 0.3)];

pub(super) fn jungle_shore(ex: &[Vec<Exit>]) -> Room {
    // the Jungle Shore: a landing between two seas, houses of wattle and thatch, a pair of stelae at the crossing, a
    // ceiba, an overgrown ruin, macaws overhead and mist off the water
    let mut b = B::new(JUNGLE_SHORE, "THE JUNGLE SHORE", Theme::Vine, 806, ex);
    b.clear_art = true;
    b.room.water.push(Water::EastSea { edge: 200.0 });
    b.room.water.push(Water::NorthSea { edge: 100.0 });
    b.east_pier(320.0, Kind::VineCanoe, vec![(GALE_HARBOR, 0)]);
    b.north_pier(330.0, Kind::VineCanoe, vec![(GREAT_LAKES, 1)]);
    b.room.path_w = 24.0;
    let (w, s) = (side_exit(&b, Side::W), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&w, (470.0, 320.0)));
    b.room.paths.push(from_gap(&s, (470.0, 320.0)));
    b.room.paths.push(vec![(470.0, 320.0), (600.0, 322.0), (688.0, 320.0)]);
    b.room.paths.push(vec![(470.0, 320.0), (400.0, 260.0), (330.0, 200.0)]);
    b.put_v(Kind::Stela, 560.0, 266.0, 0);
    b.put_v(Kind::Stela, 560.0, 376.0, 1);
    b.put_v(Kind::VineHouse, 620.0, 450.0, 0);
    b.put_v(Kind::VineHouse, 350.0, 450.0, 2);
    b.put_v(Kind::Ceiba, 160.0, 470.0, 0);
    b.put_v(Kind::VineRuin, 250.0, 200.0, 0);
    b.put_v(Kind::CohunePalm, 640.0, 250.0, 0);
    b.flock(Wild::Macaw, (480.0, 240.0), (420.0, 120.0), 4);
    b.room.ambient.push(Ambient::Mist);
    b.border(&[Side::S, Side::W], &LOW, 28.0);
    let land = R::new(44.0, 330.0, 690.0, 500.0);
    b.scatter(&TALL, 4, land, 14.0);
    b.scatter(&[(Kind::Fern, 1.0)], 14, R::new(44.0, 140.0, 690.0, 500.0), 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, R::new(44.0, 140.0, 690.0, 500.0), 8.0);
    b.done()
}

pub(super) fn plaza_of_steps(ex: &[Vec<Exit>]) -> Room {
    // the Plaza of Steps: a nine-terrace pyramid beside a plaza of stucco flags, a ball court on the far side, stelae
    // along the white causeway
    let mut b = B::new(PLAZA_OF_STEPS, "THE PLAZA OF STEPS", Theme::Vine, 816, ex);
    b.clear_art = true;
    b.room.path_w = 26.0;
    let (n, e, s) = (side_exit(&b, Side::N), side_exit(&b, Side::E), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    b.room.paths.push(from_gap(&s, (480.0, 300.0)));
    b.room.paths.push(from_gap(&n, (480.0, 300.0)));
    b.room.paths.push(vec![(480.0, 300.0), (380.0, 296.0), (300.0, 270.0)]);
    b.room.plazas.push((R::new(420.0, 214.0, 540.0, 246.0), false));
    b.put_v(Kind::StepPyramid, 270.0, 250.0, 0);
    b.put_v(Kind::BallCourt, 740.0, 190.0, 0);
    for (x, y, v) in [(420.0, 380.0, 0), (540.0, 380.0, 1), (600.0, 256.0, 1)] {
        b.put_v(Kind::Stela, x, y, v);
    }
    b.put_v(Kind::VineHouse, 780.0, 440.0, 1);
    b.flock(Wild::Macaw, (480.0, 240.0), (420.0, 120.0), 4);
    b.room.ambient.push(Ambient::Mist);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &LOW, 28.0);
    b.scatter(&TALL, 4, R::new(44.0, 420.0, 916.0, 500.0), 14.0);
    b.scatter(&[(Kind::Fern, 1.0)], 14, WALK, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, WALK, 8.0);
    b.folk(crate::characters::YOUTH, 640.0, 320.0);
    b.done()
}

pub(super) fn sacred_sinkhole(ex: &[Vec<Exit>]) -> Room {
    // the Sacred Sinkhole: a round pool deep in the limestone, stelae and altars at its rim, a small temple above it,
    // ruins and a giant ceiba
    let mut b = B::new(SACRED_SINKHOLE, "THE SACRED SINKHOLE", Theme::Vine, 826, ex);
    b.clear_art = true;
    b.room.path_w = 24.0;
    let (n, w) = (side_exit(&b, Side::N), side_exit(&b, Side::W));
    b.room.water.push(Water::Pond { cx: 580.0, cy: 320.0, rx: 190.0, ry: 110.0 });
    b.room.paths.push(from_gap(&n, (330.0, 200.0)));
    b.room.paths.push(from_gap(&w, (330.0, 200.0)));
    b.put_v(Kind::TempleHall, 760.0, 200.0, 2);
    b.put_v(Kind::Stela, 400.0, 262.0, 2);
    b.put_v(Kind::Stela, 372.0, 352.0, 2);
    b.put_v(Kind::Stela, 560.0, 190.0, 0);
    b.put_v(Kind::VineRuin, 380.0, 450.0, 1);
    b.put_v(Kind::VineRuin, 170.0, 280.0, 2);
    b.put_v(Kind::Ceiba, 820.0, 480.0, 1);
    b.flock(Wild::Macaw, (480.0, 240.0), (420.0, 120.0), 2);
    b.room.ambient.push(Ambient::Mist);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &LOW, 28.0);
    b.scatter(&TALL, 4, R::new(44.0, 450.0, 916.0, 500.0), 14.0);
    b.scatter(&[(Kind::Fern, 1.0)], 14, WALK, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, WALK, 8.0);
    b.done()
}

pub(super) fn star_tower(ex: &[Vec<Exit>]) -> Room {
    // the Star Tower: a round observatory beside a steep pyramid, a long palace with its frieze of masks, houses of the
    // town, stelae
    let mut b = B::new(STAR_TOWER, "THE STAR TOWER", Theme::Vine, 836, ex);
    b.clear_art = true;
    b.room.path_w = 26.0;
    let (n, e) = (side_exit(&b, Side::N), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&n, (480.0, 330.0)));
    b.room.paths.push(from_gap(&e, (480.0, 330.0)));
    b.put_v(Kind::StarTower, 740.0, 240.0, 0);
    b.put_v(Kind::StepPyramid, 250.0, 250.0, 1);
    b.put_v(Kind::TempleHall, 600.0, 460.0, 1);
    b.put_v(Kind::VineHouse, 130.0, 450.0, 1);
    for (x, y, v) in [(560.0, 180.0, 0), (400.0, 400.0, 1)] {
        b.put_v(Kind::Stela, x, y, v);
    }
    b.flock(Wild::Macaw, (480.0, 240.0), (420.0, 120.0), 2);
    b.room.ambient.push(Ambient::Mist);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &LOW, 28.0);
    b.scatter(&TALL, 3, R::new(44.0, 330.0, 916.0, 500.0), 14.0);
    b.scatter(&[(Kind::Fern, 1.0)], 14, WALK, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, WALK, 8.0);
    b.done()
}
