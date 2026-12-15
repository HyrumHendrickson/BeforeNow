use super::*;

/// The trees of the isles: cherry, pine and bamboo, with clipped bushes between.
const GROVE: [(Kind, f32); 3] = [(Kind::Sakura, 0.4), (Kind::BambooStand, 0.4), (Kind::Bush, 0.2)];

/// Low things for an edge that must not hide the ground behind it.
const LOW: [(Kind, f32); 1] = [(Kind::Bush, 1.0)];

pub(super) fn sunrise_cove(ex: &[Vec<Exit>]) -> Room {
    // Floating Gate Cove: great red gates stand in the tide, a lantern road leads up the beach to a vermilion hall and
    // a five-storey pagoda among cherries and pines
    let mut b = B::new(SUNRISE_COVE, "FLOATING GATE COVE", Theme::Japan, 656, ex);
    b.clear_art = true;
    b.room.water.push(Water::Sea { edge: 210.0 });
    b.west_pier(300.0, Kind::Raft, vec![(MIST_RIVER, 0)]);
    b.room.path_w = 24.0;
    let (e, s) = (side_exit(&b, Side::E), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    b.room.paths.push(from_gap(&s, (480.0, 300.0)));
    b.room.paths.push(vec![(480.0, 300.0), (380.0, 302.0), (272.0, 300.0)]);
    b.put_v(Kind::ToriiGate, 100.0, 470.0, 0);
    b.put_v(Kind::ToriiGate, 90.0, 180.0, 0);
    b.put_v(Kind::ToriiGate, 150.0, 250.0, 2);
    b.put_v(Kind::ToriiGate, 130.0, 370.0, 0);
    b.put_v(Kind::ShrineHall, 640.0, 250.0, 1);
    b.put_v(Kind::FivePagoda, 800.0, 440.0, 0);
    for (x, y) in [(330.0, 266.0), (330.0, 338.0), (420.0, 266.0), (420.0, 338.0)] {
        b.put_v(Kind::StoneLantern, x, y, 0);
    }
    b.put_v(Kind::BlackPine, 330.0, 440.0, 2);
    b.put_v(Kind::Sakura, 560.0, 440.0, 0);
    b.border(&[Side::N, Side::E], &GROVE, 26.0);
    b.border(&[Side::S], &LOW, 26.0);
    let land = R::new(260.0, 56.0, 916.0, 500.0);
    b.scatter(&[(Kind::Sakura, 0.5), (Kind::BlackPine, 0.5)], 5, land, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, land, 8.0);
    b.done()
}

pub(super) fn sacred_peak(ex: &[Vec<Exit>]) -> Room {
    // the Sacred Peak: Fuji above the shrine gate, a hot spring with soaking monkeys and drifting steam, lanterns on
    // the road, a shrine hall, a farmhouse and maples
    let mut b = B::new(SACRED_PEAK, "THE SACRED PEAK", Theme::Japan, 666, ex);
    b.clear_art = true;
    b.room.path_w = 24.0;
    b.room.extra.push(R::new(0.0, -400.0, AW as f32, 176.0));
    let (w, s) = (side_exit(&b, Side::W), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&w, (480.0, 300.0)));
    b.room.paths.push(from_gap(&s, (480.0, 300.0)));
    b.room.water.push(Water::Pond { cx: 760.0, cy: 380.0, rx: 140.0, ry: 56.0 });
    b.put_v(Kind::Fujiyama, 480.0, 208.0, 0);
    b.put_v(Kind::ToriiGate, 480.0, 270.0, 0);
    for (x, y) in [(720.0, 380.0), (790.0, 396.0), (760.0, 360.0), (830.0, 372.0)] {
        b.put(Kind::SnowMonkey, x, y);
    }
    b.put(Kind::SnowMonkey, 640.0, 440.0);
    for (x, y) in [(730.0, 370.0), (800.0, 380.0), (770.0, 400.0)] {
        b.room.ambient.push(Ambient::Steam { x, y });
    }
    b.put_v(Kind::StoneLantern, 400.0, 340.0, 1);
    b.put_v(Kind::StoneLantern, 400.0, 420.0, 1);
    b.put_v(Kind::ShrineHall, 220.0, 430.0, 0);
    b.put_v(Kind::Minka, 640.0, 270.0, 2);
    b.put_v(Kind::Sakura, 130.0, 200.0, 2);
    b.put_v(Kind::Sakura, 880.0, 280.0, 2);
    b.border(&[Side::W, Side::E], &GROVE, 26.0);
    b.border(&[Side::S], &LOW, 26.0);
    b.reserve.push(R::new(430.0, 190.0, 560.0, 380.0));
    let land = R::new(44.0, 190.0, 916.0, 440.0);
    b.scatter(&[(Kind::Sakura, 0.4), (Kind::BlackPine, 0.6)], 5, land, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, land, 8.0);
    b.done()
}

pub(super) fn white_heron(ex: &[Vec<Exit>]) -> Room {
    // the Castle of the White Heron: a five-storey keep above a long plastered wall, a pagoda on the far side, a pier on
    // the southern sea, pines and lanterns
    let mut b = B::new(WHITE_HERON, "CASTLE OF THE WHITE HERON", Theme::Japan, 676, ex);
    b.clear_art = true;
    b.room.water.push(Water::SouthSea { edge: 110.0 });
    b.south_pier(400.0, Kind::Raft, vec![(TIDE_LANDING, 2), (FERN_WOOD, 2)]);
    b.room.path_w = 24.0;
    let (n, e) = (side_exit(&b, Side::N), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&n, (480.0, 330.0)));
    b.room.paths.push(from_gap(&e, (480.0, 330.0)));
    b.room.paths.push(vec![(480.0, 330.0), (440.0, 345.0), (400.0, 360.0)]);
    b.put_v(Kind::Tenshu, 250.0, 290.0, 0);
    b.put_v(Kind::CastleWall, 240.0, 410.0, 1);
    b.put_v(Kind::FivePagoda, 790.0, 220.0, 1);
    for (x, y) in [(600.0, 280.0), (600.0, 380.0)] {
        b.put_v(Kind::StoneLantern, x, y, 0);
    }
    b.put_v(Kind::BlackPine, 700.0, 420.0, 0);
    b.put_v(Kind::BlackPine, 130.0, 150.0, 1);
    b.border(&[Side::N, Side::W, Side::E], &GROVE, 26.0);
    b.scatter(&[(Kind::Sakura, 0.5), (Kind::BlackPine, 0.5)], 4, WALK, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, WALK, 8.0);
    b.folk(crate::characters::SENSEI, 420.0, 340.0);
    b.done()
}

pub(super) fn quiet_garden(ex: &[Vec<Exit>]) -> Room {
    // the Quiet Garden: a raked gravel garden with its stones, a koi pond crossed by a red bridge, a tea house, a tahoto
    // and stone lanterns, weeping cherry and pine
    let mut b = B::new(QUIET_GARDEN, "THE QUIET GARDEN", Theme::Japan, 686, ex);
    b.clear_art = true;
    b.room.path_w = 22.0;
    let (n, w) = (side_exit(&b, Side::N), side_exit(&b, Side::W));
    b.room.water.push(Water::Pond { cx: 650.0, cy: 390.0, rx: 140.0, ry: 56.0 });
    b.room.decks.push(R::new(634.0, 326.0, 666.0, 454.0));
    b.room.ambient.push(Ambient::Koi { cx: 650.0, cy: 390.0, rx: 140.0, ry: 56.0, n: 6 });
    b.room.plazas.push((R::new(150.0, 110.0, 330.0, 220.0), false));
    b.room.paths.push(from_gap(&n, (480.0, 290.0)));
    b.room.paths.push(from_gap(&w, (480.0, 290.0)));
    b.room.paths.push(vec![(480.0, 290.0), (600.0, 300.0), (650.0, 330.0)]);
    b.put_v(Kind::ZenStones, 240.0, 190.0, 0);
    b.put_v(Kind::FivePagoda, 810.0, 200.0, 2);
    b.put_v(Kind::Minka, 290.0, 420.0, 0);
    for (x, y) in [(420.0, 250.0), (420.0, 330.0)] {
        b.put_v(Kind::StoneLantern, x, y, 0);
    }
    b.put_v(Kind::Sakura, 540.0, 480.0, 1);
    b.put_v(Kind::BlackPine, 500.0, 200.0, 0);
    b.border(&[Side::N, Side::W, Side::E], &GROVE, 26.0);
    b.border(&[Side::S], &LOW, 26.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, WALK, 8.0);
    b.done()
}
