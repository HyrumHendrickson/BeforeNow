use super::*;

/// Low things for an edge that must not hide the ground behind it.
const LOW: [(Kind, f32); 2] = [(Kind::Bush, 0.5), (Kind::Sage, 0.5)];

pub(super) fn great_lakes(ex: &[Vec<Exit>]) -> Room {
    // the arrival: forested lake shore with wigwams, a bark longhouse, a carved pole and a canoe on the beach; open water
    // east and south
    let mut b = B::new(GREAT_LAKES, "THE GREAT LAKES", Theme::Prairie, 966, ex);
    b.room.water.push(Water::EastSea { edge: 200.0 });
    b.room.water.push(Water::SouthSea { edge: 110.0 });
    b.east_pier(300.0, Kind::Canoe, vec![(GALE_HARBOR, 0)]);
    b.south_pier(330.0, Kind::Canoe, vec![(JUNGLE_SHORE, 1)]);
    b.room.path_w = 26.0;
    let (w, n) = (side_exit(&b, Side::W), side_exit(&b, Side::N));
    b.room.paths.push(from_gap(&w, (480.0, 290.0)));
    b.room.paths.push(from_gap(&n, (480.0, 290.0)));
    b.room.paths.push(vec![(480.0, 290.0), (580.0, 296.0), (688.0, 300.0)]);
    b.room.paths.push(vec![(480.0, 290.0), (400.0, 330.0), (330.0, 370.0)]);
    b.reserve.push(R::new(440.0, 56.0, 520.0, 290.0));
    b.put_v(Kind::BarkLonghouse, 250.0, 210.0, 0);
    b.put_v(Kind::Wigwam, 160.0, 370.0, 0);
    b.put_v(Kind::Wigwam, 560.0, 190.0, 1);
    b.put_v(Kind::Totem, 700.0, 190.0, 0);
    b.put_v(Kind::Canoe, 200.0, 440.0, 1);
    b.put(Kind::Barrel, 560.0, 380.0);
    b.border(&[Side::N, Side::W], &LOW, 26.0);
    b.scatter(&[(Kind::Pine, 1.0)], 4, R::new(44.0, 250.0, 690.0, 400.0), 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 8, R::new(44.0, 90.0, 690.0, 400.0), 8.0);
    b.done()
}

pub(super) fn great_plains(ex: &[Vec<Exit>]) -> Room {
    // endless grass under a wide sky: herds of bison, a camp of painted tipis round a fire
    let mut b = B::new(GREAT_PLAINS, "THE GREAT PLAINS", Theme::Prairie, 976, ex);
    b.room.path_w = 28.0;
    for side in [Side::E, Side::N, Side::S] {
        let e = side_exit(&b, side);
        b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    }
    b.reserve.push(R::new(440.0, 56.0, 520.0, 500.0));
    for (x, y) in [(260.0, 370.0), (320.0, 410.0), (210.0, 430.0), (360.0, 340.0), (680.0, 400.0)] {
        b.critter(Species::Bison, x, y, 46.0);
    }
    b.put_v(Kind::Tipi, 680.0, 200.0, 0);
    b.put_v(Kind::Tipi, 770.0, 235.0, 1);
    b.put_v(Kind::Tipi, 610.0, 250.0, 2);
    b.put(Kind::Bonfire, 700.0, 350.0);
    b.put(Kind::StandingStone, 240.0, 200.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &LOW, 28.0);
    b.scatter(&[(Kind::Sage, 0.6), (Kind::Bush, 0.4)], 12, WALK, 8.0);
    b.done()
}

pub(super) fn grand_canyon(ex: &[Vec<Exit>]) -> Room {
    // red buttes in layers of stone, hoodoos, a cliff dwelling in its alcove, a pueblo, and the river below
    let mut b = B::new(GRAND_CANYON, "THE GRAND CANYON", Theme::Canyon, 986, ex);
    b.room.water.push(Water::Pond { cx: 230.0, cy: 400.0, rx: 190.0, ry: 36.0 });
    b.room.path_w = 28.0;
    let (s, e) = (side_exit(&b, Side::S), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&s, (480.0, 300.0)));
    b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    b.reserve.push(R::new(440.0, 56.0, 520.0, 500.0));
    b.put_v(Kind::Mesa, 190.0, 200.0, 0);
    b.put_v(Kind::Mesa, 780.0, 180.0, 1);
    b.put_v(Kind::CliffDwelling, 480.0, 190.0, 0);
    b.put_v(Kind::Pueblo, 700.0, 390.0, 0);
    b.put_v(Kind::Hoodoo, 360.0, 290.0, 1);
    b.put_v(Kind::Hoodoo, 590.0, 330.0, 0);
    b.put_v(Kind::Hoodoo, 640.0, 250.0, 2);
    for (x, y, v) in [(320.0, 340.0, 0), (560.0, 440.0, 1), (850.0, 430.0, 2), (250.0, 300.0, 0)] {
        b.put_v(Kind::Saguaro, x, y, v);
    }
    b.border(&[Side::N, Side::S, Side::W, Side::E], &LOW, 30.0);
    b.scatter(&[(Kind::Sage, 1.0)], 8, WALK, 8.0);
    b.done()
}

pub(super) fn frozen_shore(ex: &[Vec<Exit>]) -> Room {
    // snow and drifting ice under the northern lights: igloos, a kayak on the shore, stone figures, a cold sea
    let mut b = B::new(FROZEN_SHORE, "THE FROZEN SHORE", Theme::Arctic, 996, ex);
    b.room.water.push(Water::NorthSea { edge: 120.0 });
    b.room.path_w = 26.0;
    let (w, s) = (side_exit(&b, Side::W), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&w, (480.0, 320.0)));
    b.room.paths.push(from_gap(&s, (480.0, 320.0)));
    b.room.paths.push(vec![(480.0, 320.0), (560.0, 310.0), (640.0, 300.0)]);
    b.reserve.push(R::new(440.0, 200.0, 520.0, 500.0));
    b.put_v(Kind::Igloo, 690.0, 250.0, 1);
    b.put_v(Kind::Igloo, 790.0, 340.0, 0);
    b.put_v(Kind::Igloo, 300.0, 250.0, 2);
    b.put_v(Kind::Kayak, 220.0, 400.0, 1);
    b.put_v(Kind::Inukshuk, 400.0, 220.0, 0);
    b.put_v(Kind::Inukshuk, 860.0, 440.0, 2);
    b.room.ambient.push(Ambient::Aurora);
    b.border(&[Side::S, Side::W, Side::E], &[(Kind::Sage, 1.0)], 28.0);
    b.scatter(&[(Kind::SnowPine, 1.0)], 2, R::new(44.0, 300.0, 916.0, 480.0), 16.0);
    b.scatter(&[(Kind::SnowRock, 0.6), (Kind::Boulder, 0.4)], 2, R::new(44.0, 170.0, 916.0, 500.0), 8.0);
    b.done()
}
