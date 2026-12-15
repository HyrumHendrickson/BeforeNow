use super::*;

pub(super) fn red_plains(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(RED_PLAINS, "THE RED PLAINS", Theme::Outback, 706, ex);
    b.room.water.push(Water::NorthSea { edge: 100.0 });
    b.north_pier(420.0, Kind::Outrigger, vec![(MIST_RIVER, 1)]);
    b.room.path_w = 24.0;
    for side in [Side::W, Side::S] {
        let e = side_exit(&b, side);
        b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    }
    b.room.paths.push(vec![(480.0, 300.0), (450.0, 260.0), (420.0, 215.0)]);
    for (x, y) in [(330.0, 200.0), (660.0, 210.0), (700.0, 400.0), (300.0, 410.0)] {
        b.put(Kind::Termite, x, y);
    }
    for (x, y) in [(200.0, 170.0), (780.0, 170.0), (820.0, 300.0), (180.0, 300.0)] {
        b.put(Kind::Gum, x, y);
    }
    for (x, y, r) in [(250.0, 330.0, 40.0), (700.0, 300.0, 50.0), (560.0, 200.0, 40.0)] {
        b.room.ambient.push(Ambient::Roo { x, y, range: r });
    }
    b.border(&[Side::S, Side::W, Side::E], &[(Kind::Gum, 0.45), (Kind::Outcrop, 0.4), (Kind::Bush, 0.15)], 30.0);
    b.scatter(&[(Kind::Outcrop, 1.0)], 8, WALK, 10.0);
    b.scatter(&[(Kind::Gum, 1.0)], 5, WALK, 14.0);
    b.scatter(&[(Kind::Spinifex, 1.0)], 24, WALK, 4.0);
    b.done()
}

pub(super) fn great_monolith(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(GREAT_MONOLITH, "THE GREAT MONOLITH", Theme::Outback, 716, ex);
    b.room.path_w = 24.0;
    for side in [Side::E, Side::N] {
        let e = side_exit(&b, side);
        b.room.paths.push(from_gap(&e, (400.0, 270.0)));
    }
    b.reserve.push(R::new(150.0, 240.0, 900.0, 300.0));
    b.put(Kind::Monolith, 470.0, 200.0);
    b.put(Kind::RockArtCave, 730.0, 190.0);
    // a billabong, with galahs overhead and egrets at its edge
    b.room.water.push(Water::Pond { cx: 250.0, cy: 420.0, rx: 120.0, ry: 36.0 });
    b.room.ambient.push(Ambient::Birds { cx: 250.0, cy: 420.0, rx: 120.0, ry: 36.0, n: 4 });
    for (x, y) in [(60.0, 380.0), (840.0, 420.0), (860.0, 130.0), (130.0, 140.0)] {
        b.put(Kind::Gum, x, y);
    }
    for (x, y, r) in [(560.0, 400.0, 50.0), (650.0, 340.0, 40.0)] {
        b.room.ambient.push(Ambient::Roo { x, y, range: r });
    }
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::Gum, 0.45), (Kind::Outcrop, 0.4), (Kind::Bush, 0.15)],
        30.0,
    );
    b.scatter(&[(Kind::Outcrop, 1.0)], 6, WALK, 10.0);
    b.scatter(&[(Kind::Spinifex, 1.0)], 20, WALK, 4.0);
    b.scatter(&[(Kind::Termite, 1.0)], 3, WALK, 10.0);
    b.done()
}

pub(super) fn shell_beach(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(SHELL_BEACH, "SHELL BEACH", Theme::Outback, 726, ex);
    b.room.water.push(Water::EastSea { edge: 200.0 });
    // the shallows can be waded (and the sharks of Bennelong's trial hunt there)
    b.room.wade = 40.0;
    b.east_pier(320.0, Kind::Outrigger, vec![(CORAL_REEF, 0), (TIDE_LANDING, 0)]);
    b.room.path_w = 24.0;
    let n = side_exit(&b, Side::N);
    b.room.paths.push(from_gap(&n, (470.0, 320.0)));
    b.room.paths.push(vec![(470.0, 320.0), (600.0, 322.0), (688.0, 320.0)]);
    for (x, y) in [(640.0, 220.0), (660.0, 420.0), (600.0, 160.0), (620.0, 470.0)] {
        b.put(Kind::Palm, x, y);
    }
    for (x, y) in [(200.0, 200.0), (260.0, 430.0), (140.0, 330.0)] {
        b.put(Kind::Gum, x, y);
    }
    b.room.ambient.push(Ambient::Roo { x: 300.0, y: 260.0, range: 45.0 });
    b.folk(crate::characters::ELDER, 540.0, 380.0);
    b.border(&[Side::S, Side::W], &[(Kind::Gum, 0.4), (Kind::Outcrop, 0.4), (Kind::Palm, 0.2)], 30.0);
    b.border(&[Side::N], &[(Kind::Gum, 0.5), (Kind::Outcrop, 0.5)], 30.0);
    let land = R::new(44.0, 90.0, 690.0, 500.0);
    b.scatter(&[(Kind::Palm, 1.0)], 4, land, 14.0);
    b.scatter(&[(Kind::Outcrop, 1.0)], 5, land, 10.0);
    b.scatter(&[(Kind::Spinifex, 1.0)], 16, land, 4.0);
    b.done()
}

pub(super) fn coral_reef(ex: &[Vec<Exit>]) -> Room {
    // a sand cay in a lagoon: the only way here is by boat from Shell Beach
    let mut b = B::new(CORAL_REEF, "THE CORAL REEF", Theme::Cay, 736, ex);
    b.room.water.push(Water::Island { cx: 520.0, cy: 285.0, rx: 330.0, ry: 170.0 });
    b.room.marks.push(Mark::Reef);
    b.west_pier(300.0, Kind::Outrigger, vec![(SHELL_BEACH, 0)]);
    b.room.path_w = 22.0;
    b.room.paths.push(vec![(272.0, 300.0), (380.0, 296.0), (500.0, 280.0)]);
    for (x, y) in [(330.0, 190.0), (640.0, 180.0), (700.0, 330.0), (420.0, 400.0), (600.0, 410.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.put(Kind::Outcrop, 560.0, 300.0);
    b.put(Kind::Outcrop, 760.0, 250.0);
    b.room.ambient.push(Ambient::School { cx: 520.0, cy: 285.0, rx: 352.0, ry: 190.0, n: 12 });
    let isle = R::new(230.0, 140.0, 800.0, 430.0);
    b.scatter(&[(Kind::Spinifex, 1.0)], 12, isle, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 4, isle, 8.0);
    b.done()
}

pub(super) fn jungle_shore(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(JUNGLE_SHORE, "THE JUNGLE SHORE", Theme::Maya, 806, ex);
    b.room.water.push(Water::EastSea { edge: 200.0 });
    b.room.water.push(Water::NorthSea { edge: 100.0 });
    b.east_pier(320.0, Kind::Longboat, vec![(GALE_HARBOR, 0)]);
    b.north_pier(330.0, Kind::Canoe, vec![(GREAT_LAKES, 1)]);
    b.room.path_w = 24.0;
    let (w, s) = (side_exit(&b, Side::W), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&w, (470.0, 320.0)));
    b.room.paths.push(from_gap(&s, (470.0, 320.0)));
    b.room.paths.push(vec![(470.0, 320.0), (600.0, 322.0), (688.0, 320.0)]);
    b.room.paths.push(vec![(470.0, 320.0), (400.0, 260.0), (330.0, 200.0)]);
    for (x, y) in [(620.0, 230.0), (650.0, 410.0), (600.0, 190.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.put(Kind::Stela, 560.0, 280.0);
    b.put(Kind::Stela, 560.0, 370.0);
    b.room.ambient.push(Ambient::Macaws { n: 4 });
    b.room.ambient.push(Ambient::Mist);
    b.border(&[Side::S, Side::W], &[(Kind::Jungle, 0.75), (Kind::Bush, 0.25)], 28.0);
    let land = R::new(44.0, 140.0, 690.0, 500.0);
    b.scatter(&[(Kind::Jungle, 1.0)], 10, land, 14.0);
    b.scatter(&[(Kind::Fern, 1.0)], 14, land, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, land, 8.0);
    b.done()
}

pub(super) fn plaza_of_steps(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(PLAZA_OF_STEPS, "THE PLAZA OF STEPS", Theme::Maya, 816, ex);
    b.room.path_w = 26.0;
    let (n, e, s) = (side_exit(&b, Side::N), side_exit(&b, Side::E), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    b.room.paths.push(from_gap(&s, (480.0, 300.0)));
    b.room.paths.push(from_gap(&n, (480.0, 300.0)));
    b.reserve.push(R::new(440.0, 56.0, 520.0, 300.0));
    b.room.paths.push(vec![(480.0, 300.0), (380.0, 296.0), (300.0, 270.0)]);
    b.put(Kind::MayaPyramid, 290.0, 240.0);
    b.put(Kind::BallCourt, 740.0, 190.0);
    b.folk(crate::characters::YOUTH, 640.0, 320.0);
    for (x, y) in [(400.0, 160.0), (570.0, 160.0), (420.0, 380.0), (560.0, 380.0)] {
        b.put(Kind::Stela, x, y);
    }
    b.room.ambient.push(Ambient::Macaws { n: 4 });
    b.room.ambient.push(Ambient::Mist);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::Jungle, 0.75), (Kind::Bush, 0.25)], 28.0);
    b.scatter(&[(Kind::Jungle, 1.0)], 8, WALK, 14.0);
    b.scatter(&[(Kind::Fern, 1.0)], 14, WALK, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, WALK, 8.0);
    b.done()
}

pub(super) fn sacred_sinkhole(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(SACRED_SINKHOLE, "THE SACRED SINKHOLE", Theme::Maya, 826, ex);
    b.room.path_w = 24.0;
    let (n, w) = (side_exit(&b, Side::N), side_exit(&b, Side::W));
    b.room.water.push(Water::Pond { cx: 580.0, cy: 320.0, rx: 190.0, ry: 110.0 });
    b.room.paths.push(from_gap(&n, (330.0, 200.0)));
    b.room.paths.push(from_gap(&w, (330.0, 200.0)));
    for (x, y) in [(400.0, 250.0), (390.0, 350.0), (560.0, 190.0), (770.0, 230.0), (760.0, 420.0)] {
        b.put(Kind::Stela, x, y);
    }
    b.room.ambient.push(Ambient::Macaws { n: 2 });
    b.room.ambient.push(Ambient::Mist);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::Jungle, 0.75), (Kind::Bush, 0.25)], 28.0);
    b.scatter(&[(Kind::Jungle, 1.0)], 10, WALK, 14.0);
    b.scatter(&[(Kind::Fern, 1.0)], 14, WALK, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, WALK, 8.0);
    b.done()
}

pub(super) fn star_tower(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(STAR_TOWER, "THE STAR TOWER", Theme::Maya, 836, ex);
    b.room.path_w = 26.0;
    let (n, e) = (side_exit(&b, Side::N), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&n, (480.0, 330.0)));
    b.room.paths.push(from_gap(&e, (480.0, 330.0)));
    b.reserve.push(R::new(440.0, 56.0, 530.0, 400.0));
    b.put(Kind::Observatory, 730.0, 230.0);
    b.put(Kind::MayaPyramid, 250.0, 250.0);
    for (x, y) in [(560.0, 180.0), (400.0, 400.0), (620.0, 400.0)] {
        b.put(Kind::Stela, x, y);
    }
    b.room.ambient.push(Ambient::Macaws { n: 2 });
    b.room.ambient.push(Ambient::Mist);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::Jungle, 0.75), (Kind::Bush, 0.25)], 28.0);
    b.scatter(&[(Kind::Jungle, 1.0)], 8, WALK, 14.0);
    b.scatter(&[(Kind::Fern, 1.0)], 14, WALK, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, WALK, 8.0);
    b.done()
}

pub(super) fn glazed_gate(ex: &[Vec<Exit>]) -> Room {
    // the walled city: a gate of glazed blue brick, with the river and its canals outside the wall
    let mut b = B::new(GLAZED_GATE, "THE GLAZED GATE", Theme::Egypt, 926, ex);
    b.room.water.push(Water::Pond { cx: 190.0, cy: 130.0, rx: 140.0, ry: 40.0 });
    b.room.path_w = 28.0;
    let (w, s) = (side_exit(&b, Side::W), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&w, (480.0, 360.0)));
    b.room.paths.push(from_gap(&s, (480.0, 360.0)));
    b.room.paths.push(vec![(480.0, 360.0), (480.0, 300.0), (480.0, 190.0)]);
    b.reserve.push(R::new(440.0, 56.0, 520.0, 500.0));
    b.put(Kind::GlazedGate, 480.0, 270.0);
    for (x, y) in [(300.0, 400.0), (680.0, 400.0), (300.0, 230.0), (690.0, 220.0)] {
        b.put(Kind::MudHut, x, y);
    }
    for (x, y) in [(120.0, 320.0), (820.0, 170.0), (810.0, 400.0), (620.0, 150.0), (370.0, 160.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.put(Kind::WingedBull, 420.0, 400.0);
    b.put(Kind::WingedBull, 540.0, 400.0);
    b.folk(crate::characters::RIDER, 380.0, 330.0);
    b.put(Kind::Amphora, 700.0, 330.0);
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::Palm, 0.5), (Kind::SandRock, 0.3), (Kind::Reed, 0.2)],
        30.0,
    );
    b.scatter(&[(Kind::Palm, 0.5), (Kind::Reed, 0.5)], 6, WALK, 12.0);
    b.scatter(&[(Kind::SandRock, 1.0)], 4, WALK, 10.0);
    b.done()
}

pub(super) fn brick_mountain(ex: &[Vec<Exit>]) -> Room {
    // a great ziggurat above the plain, with a river and irrigated fields to the east
    let mut b = B::new(BRICK_MOUNTAIN, "THE BRICK MOUNTAIN", Theme::Egypt, 936, ex);
    b.room.water.push(Water::Pond { cx: 640.0, cy: 470.0, rx: 300.0, ry: 70.0 });
    b.room.path_w = 28.0;
    let (n, e) = (side_exit(&b, Side::N), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&n, (480.0, 280.0)));
    b.room.paths.push(from_gap(&e, (480.0, 280.0)));
    b.room.paths.push(vec![(480.0, 280.0), (420.0, 290.0), (350.0, 310.0)]);
    b.reserve.push(R::new(440.0, 56.0, 520.0, 300.0));
    b.put(Kind::Ziggurat, 250.0, 330.0);
    for (x, y) in [(600.0, 200.0), (700.0, 300.0), (820.0, 230.0), (110.0, 450.0)] {
        b.put(Kind::MudHut, x, y);
    }
    for (x, y) in [(580.0, 340.0), (130.0, 160.0), (720.0, 150.0), (400.0, 420.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.put(Kind::Shaduf, 560.0, 420.0);
    b.put(Kind::Shaduf, 780.0, 420.0);
    b.put(Kind::Felucca, 620.0, 480.0);
    b.put(Kind::Felucca, 780.0, 490.0);
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::Palm, 0.5), (Kind::SandRock, 0.3), (Kind::Reed, 0.2)],
        30.0,
    );
    b.scatter(&[(Kind::Palm, 0.4), (Kind::Reed, 0.6)], 6, WALK, 12.0);
    b.scatter(&[(Kind::SandRock, 1.0)], 4, WALK, 10.0);
    b.done()
}

pub(super) fn bull_palace(ex: &[Vec<Exit>]) -> Room {
    // a processional way lined with winged bulls leads to the palace gate, with columned halls beside it
    let mut b = B::new(BULL_PALACE, "THE BULL PALACE", Theme::Egypt, 946, ex);
    b.room.path_w = 30.0;
    let (w, n, e) = (side_exit(&b, Side::W), side_exit(&b, Side::N), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&w, (480.0, 300.0)));
    b.room.paths.push(from_gap(&n, (480.0, 300.0)));
    b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    let s = side_exit(&b, Side::S);
    b.room.paths.push(from_gap(&s, (480.0, 300.0)));
    b.room.paths.push(vec![(480.0, 300.0), (600.0, 340.0), (700.0, 380.0)]);
    b.reserve.push(R::new(440.0, 56.0, 520.0, 330.0));
    b.put(Kind::GlazedGate, 720.0, 420.0);
    for (x, y) in [(560.0, 390.0), (560.0, 450.0), (640.0, 390.0), (640.0, 450.0)] {
        b.put(Kind::WingedBull, x, y);
    }
    for i in 0..4 {
        for j in 0..2 {
            b.put(Kind::Column, 160.0 + i as f32 * 60.0, 150.0 + j as f32 * 80.0);
        }
    }
    b.put(Kind::Fountain, 300.0, 400.0);
    for (x, y) in [(700.0, 200.0), (800.0, 180.0), (860.0, 330.0), (180.0, 420.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::Palm, 0.5), (Kind::SandRock, 0.3), (Kind::Cypress, 0.2)],
        30.0,
    );
    b.scatter(&[(Kind::Palm, 0.5), (Kind::Reed, 0.5)], 4, WALK, 12.0);
    b.scatter(&[(Kind::SandRock, 1.0)], 3, WALK, 10.0);
    b.done()
}

pub(super) fn canal_gardens(ex: &[Vec<Exit>]) -> Room {
    // green terraces of date palms, cut by canals where small boats drift
    let mut b = B::new(CANAL_GARDENS, "THE CANAL GARDENS", Theme::Egypt, 956, ex);
    b.room.water.push(Water::Pond { cx: 480.0, cy: 440.0, rx: 360.0, ry: 58.0 });
    b.room.water.push(Water::Pond { cx: 200.0, cy: 140.0, rx: 70.0, ry: 50.0 });
    b.room.water.push(Water::Pond { cx: 800.0, cy: 140.0, rx: 70.0, ry: 50.0 });
    b.room.path_w = 26.0;
    let w = side_exit(&b, Side::W);
    b.room.paths.push(from_gap(&w, (480.0, 300.0)));
    b.room.paths.push(vec![(480.0, 300.0), (360.0, 320.0), (260.0, 330.0)]);
    b.room.paths.push(vec![(480.0, 300.0), (600.0, 320.0), (700.0, 330.0)]);
    b.reserve.push(R::new(44.0, 270.0, 520.0, 340.0));
    b.put(Kind::Fountain, 480.0, 190.0);
    for (x, y) in [
        (300.0, 150.0),
        (380.0, 250.0),
        (580.0, 250.0),
        (660.0, 150.0),
        (250.0, 380.0),
        (710.0, 380.0),
        (400.0, 380.0),
        (560.0, 380.0),
    ] {
        b.put(Kind::Palm, x, y);
    }
    b.put(Kind::Felucca, 300.0, 440.0);
    b.put(Kind::ReedBoat, 650.0, 450.0);
    b.put(Kind::Shaduf, 250.0, 330.0);
    b.put(Kind::Shaduf, 700.0, 330.0);
    b.put(Kind::WingedBull, 420.0, 130.0);
    b.put(Kind::WingedBull, 540.0, 130.0);
    for (x, y) in [(60.0, 400.0), (900.0, 400.0)] {
        b.put(Kind::Reed, x, y);
    }
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::Palm, 0.7), (Kind::Reed, 0.3)], 28.0);
    let land = R::new(44.0, 90.0, 916.0, 380.0);
    b.scatter(&[(Kind::Palm, 0.6), (Kind::Reed, 0.4)], 10, land, 12.0);
    b.done()
}

pub(super) fn great_lakes(ex: &[Vec<Exit>]) -> Room {
    // the arrival: forested lake shore, with tipis and a carved pole, open water to the east and south
    let mut b = B::new(GREAT_LAKES, "THE GREAT LAKES", Theme::Downs, 966, ex);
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
    b.put(Kind::Tipi, 220.0, 210.0);
    b.put(Kind::Tipi, 290.0, 180.0);
    b.put(Kind::CarvedPole, 600.0, 220.0);
    b.put(Kind::Canoe, 160.0, 380.0);
    b.put(Kind::Barrel, 560.0, 380.0);
    b.border(&[Side::N, Side::W], &[(Kind::Pine, 0.7), (Kind::Bush, 0.2), (Kind::Rock, 0.1)], 26.0);
    let land = R::new(44.0, 90.0, 690.0, 400.0);
    b.scatter(&[(Kind::Pine, 1.0)], 14, land, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 8, land, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 4, land, 8.0);
    b.done()
}

pub(super) fn great_plains(ex: &[Vec<Exit>]) -> Room {
    // endless grass under a wide sky, with herds of bison and a camp of tipis
    let mut b = B::new(GREAT_PLAINS, "THE GREAT PLAINS", Theme::Downs, 976, ex);
    b.room.path_w = 28.0;
    for side in [Side::E, Side::N, Side::S, Side::W] {
        let e = side_exit(&b, side);
        b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    }
    b.reserve.push(R::new(440.0, 56.0, 520.0, 500.0));
    for (x, y) in [(260.0, 370.0), (320.0, 410.0), (210.0, 430.0), (360.0, 340.0), (680.0, 400.0)] {
        b.critter(Species::Bison, x, y, 46.0);
    }
    b.put(Kind::Tipi, 680.0, 190.0);
    b.put(Kind::Tipi, 740.0, 220.0);
    b.put(Kind::Tipi, 640.0, 240.0);
    b.put(Kind::Bonfire, 690.0, 270.0);
    b.put(Kind::StandingStone, 240.0, 200.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::Bush, 0.6), (Kind::Pine, 0.2), (Kind::Rock, 0.2)], 28.0);
    b.scatter(&[(Kind::Bush, 1.0)], 12, WALK, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 4, WALK, 8.0);
    b.done()
}

pub(super) fn grand_canyon(ex: &[Vec<Exit>]) -> Room {
    // red buttes and a river far below, in layers of stone
    let mut b = B::new(GRAND_CANYON, "THE GRAND CANYON", Theme::Outback, 986, ex);
    b.room.water.push(Water::Pond { cx: 230.0, cy: 400.0, rx: 190.0, ry: 36.0 });
    b.room.path_w = 28.0;
    for side in [Side::S, Side::E, Side::W, Side::N] {
        let e = side_exit(&b, side);
        b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    }
    b.reserve.push(R::new(440.0, 56.0, 520.0, 500.0));
    b.put(Kind::Mesa, 200.0, 200.0);
    b.put(Kind::Mesa, 720.0, 170.0);
    b.put(Kind::Mesa, 760.0, 450.0);
    b.put(Kind::Outcrop, 360.0, 290.0);
    b.put(Kind::Outcrop, 600.0, 360.0);
    b.put(Kind::Termite, 560.0, 250.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::Outcrop, 0.6), (Kind::Spinifex, 0.4)], 30.0);
    b.scatter(&[(Kind::Spinifex, 1.0)], 10, WALK, 8.0);
    b.scatter(&[(Kind::Outcrop, 0.5), (Kind::Rock, 0.5)], 5, WALK, 8.0);
    b.done()
}

pub(super) fn frozen_shore(ex: &[Vec<Exit>]) -> Room {
    // snow and drifting ice, with igloos and a cold sea to the north
    let mut b = B::new(FROZEN_SHORE, "THE FROZEN SHORE", Theme::Arctic, 996, ex);
    b.room.water.push(Water::NorthSea { edge: 120.0 });
    b.room.path_w = 26.0;
    for side in [Side::W, Side::S, Side::E] {
        let e = side_exit(&b, side);
        b.room.paths.push(from_gap(&e, (480.0, 320.0)));
    }
    b.room.paths.push(vec![(480.0, 320.0), (600.0, 300.0), (680.0, 270.0)]);
    b.reserve.push(R::new(440.0, 200.0, 520.0, 500.0));
    b.put(Kind::Igloo, 680.0, 250.0);
    b.put(Kind::Igloo, 780.0, 300.0);
    b.put(Kind::Igloo, 300.0, 250.0);
    b.put(Kind::Canoe, 220.0, 390.0);
    b.put(Kind::SnowRock, 400.0, 200.0);
    b.put(Kind::SnowRock, 860.0, 420.0);
    b.border(&[Side::S, Side::W, Side::E], &[(Kind::SnowPine, 0.6), (Kind::SnowRock, 0.4)], 28.0);
    let land = R::new(44.0, 170.0, 916.0, 500.0);
    b.scatter(&[(Kind::SnowPine, 1.0)], 8, land, 14.0);
    b.scatter(&[(Kind::SnowRock, 0.6), (Kind::Boulder, 0.4)], 7, land, 8.0);
    b.done()
}

/// The sea lanes of the Long Cloud Isles: for each island, the rooms its west and east piers sail to.
/// Outside rooms have a single pier (dock 0); between islands the arrival pier is the one that sails back.
pub(super) fn isle_lanes(id: usize) -> [Vec<(usize, usize)>; 2] {
    const LANES: [(usize, [&[usize]; 2]); 5] = [
        (TIDE_LANDING, [&[SHELL_BEACH, MIST_RIVER], &[FERN_WOOD, STEAMING_VALE, STONE_GATE_ISLE]]),
        (FERN_WOOD, [&[TIDE_LANDING, STONE_GATE_ISLE], &[STEAMING_VALE, WATCHERS_ISLE]]),
        (STEAMING_VALE, [&[TIDE_LANDING, FERN_WOOD], &[STONE_GATE_ISLE, WATCHERS_ISLE]]),
        (STONE_GATE_ISLE, [&[TIDE_LANDING, FERN_WOOD], &[STEAMING_VALE, WATCHERS_ISLE]]),
        (WATCHERS_ISLE, [&[FERN_WOOD, STEAMING_VALE], &[STONE_GATE_ISLE, FERN_WOOD]]),
    ];
    let me = LANES.iter().find(|l| l.0 == id).expect("an island");
    let arrive = |to: usize| match LANES.iter().find(|l| l.0 == to) {
        Some(t) => (to, t.1.iter().position(|d| d.contains(&id)).expect("lanes are two-way")),
        None => (to, 0),
    };
    [me.1[0].iter().map(|&t| arrive(t)).collect(), me.1[1].iter().map(|&t| arrive(t)).collect()]
}

pub(super) fn tide_landing(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(TIDE_LANDING, "TIDE LANDING", Theme::Pacific, 846, ex);
    b.folk(crate::characters::DANCER, 500.0, 340.0);
    b.room.water.push(Water::Island { cx: 480.0, cy: 285.0, rx: 330.0, ry: 172.0 });
    let [west, east] = isle_lanes(TIDE_LANDING);
    b.west_pier(300.0, Kind::Waka, west);
    b.east_pier(320.0, Kind::Waka, east);
    b.north_pier(480.0, Kind::Waka, vec![(WHITE_HERON, 0)]);
    b.room.path_w = 24.0;
    b.room.paths.push(vec![(272.0, 300.0), (380.0, 302.0), (480.0, 306.0), (600.0, 316.0), (690.0, 320.0)]);
    b.room.paths.push(vec![(480.0, 306.0), (480.0, 240.0), (480.0, 130.0)]);
    b.put(Kind::CarvedPole, 330.0, 262.0);
    b.put(Kind::CarvedPole, 330.0, 350.0);
    b.put(Kind::Pataka, 580.0, 214.0);
    b.put(Kind::Pataka, 700.0, 380.0);
    // the marae: stamped earth before the meeting house, where the haka is performed
    b.reserve.push(R::new(360.0, 350.0, 610.0, 440.0));
    b.put(Kind::MaraeGround, 480.0, 366.0);
    b.put(Kind::CarvedPole, 388.0, 388.0);
    b.put(Kind::CarvedPole, 572.0, 388.0);
    b.room.ambient.push(Ambient::Haka { x: 480.0, y: 412.0 });
    for (x, y) in [(250.0, 190.0), (700.0, 200.0), (260.0, 400.0)] {
        b.put(Kind::Palm, x, y);
    }
    let isle = R::new(190.0, 140.0, 780.0, 440.0);
    b.scatter(&[(Kind::TreeFern, 1.0)], 7, isle, 14.0);
    b.scatter(&[(Kind::Fern, 1.0)], 10, isle, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 4, isle, 8.0);
    b.done()
}

pub(super) fn fern_wood(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(FERN_WOOD, "THE GREAT FERN WOOD", Theme::Pacific, 856, ex);
    b.room.water.push(Water::Island { cx: 480.0, cy: 285.0, rx: 330.0, ry: 172.0 });
    let [west, east] = isle_lanes(FERN_WOOD);
    b.west_pier(300.0, Kind::Waka, west);
    b.east_pier(320.0, Kind::Waka, east);
    b.north_pier(480.0, Kind::Waka, vec![(WHITE_HERON, 0)]);
    b.room.path_w = 22.0;
    b.room.paths.push(vec![(272.0, 300.0), (380.0, 300.0), (480.0, 308.0), (600.0, 316.0), (690.0, 320.0)]);
    b.room.paths.push(vec![(480.0, 308.0), (480.0, 240.0), (480.0, 130.0)]);
    for (x, y) in [(300.0, 390.0), (440.0, 420.0), (600.0, 400.0), (700.0, 380.0), (250.0, 340.0)] {
        b.put(Kind::Kauri, x, y);
    }
    b.room.ambient.push(Ambient::Mist);
    let isle = R::new(190.0, 140.0, 780.0, 440.0);
    b.scatter(&[(Kind::TreeFern, 1.0)], 10, isle, 12.0);
    b.scatter(&[(Kind::Fern, 1.0)], 16, isle, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 4, isle, 8.0);
    b.done()
}

pub(super) fn steaming_vale(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(STEAMING_VALE, "THE STEAMING VALE", Theme::Pacific, 866, ex);
    b.room.water.push(Water::Island { cx: 480.0, cy: 285.0, rx: 330.0, ry: 172.0 });
    let [west, east] = isle_lanes(STEAMING_VALE);
    b.west_pier(300.0, Kind::Waka, west);
    b.east_pier(320.0, Kind::Waka, east);
    b.room.path_w = 22.0;
    b.room.paths.push(vec![(272.0, 300.0), (380.0, 300.0), (480.0, 306.0), (580.0, 312.0), (690.0, 320.0)]);
    // three steaming pools, each solid and each with a column of steam
    for (cx, cy, rx, ry) in [(610.0, 205.0, 66.0, 34.0), (680.0, 390.0, 56.0, 30.0), (540.0, 400.0, 40.0, 24.0)] {
        b.room.marks.push(Mark::Pool { cx, cy, rx, ry });
        b.room.extra.push(R::new(cx - rx * 0.9, cy - ry * 0.9, cx + rx * 0.9, cy + ry * 0.9));
        b.room.ambient.push(Ambient::Steam { x: cx, y: cy - 4.0 });
    }
    // the village: a meeting house, a storehouse, carved posts and a palisade
    b.put(Kind::Wharenui, 340.0, 232.0);
    b.put(Kind::Pataka, 250.0, 380.0);
    b.put(Kind::CarvedPole, 270.0, 280.0);
    b.put(Kind::CarvedPole, 420.0, 280.0);
    b.put(Kind::Palisade, 400.0, 400.0);
    for (x, y) in [(230.0, 190.0), (470.0, 170.0)] {
        b.put(Kind::TreeFern, x, y);
    }
    let isle = R::new(190.0, 140.0, 780.0, 440.0);
    b.scatter(&[(Kind::TreeFern, 1.0)], 4, isle, 14.0);
    b.scatter(&[(Kind::Fern, 1.0)], 10, isle, 4.0);
    b.scatter(&[(Kind::Rock, 1.0)], 5, isle, 8.0);
    b.done()
}

pub(super) fn stone_gate_isle(ex: &[Vec<Exit>]) -> Room {
    // a coral isle in a lagoon
    let mut b = B::new(STONE_GATE_ISLE, "THE STONE GATE ISLE", Theme::Cay, 876, ex);
    b.room.water.push(Water::Island { cx: 480.0, cy: 285.0, rx: 330.0, ry: 172.0 });
    b.room.marks.push(Mark::Reef);
    let [west, east] = isle_lanes(STONE_GATE_ISLE);
    b.west_pier(300.0, Kind::Outrigger, west);
    b.east_pier(320.0, Kind::Outrigger, east);
    b.room.path_w = 22.0;
    b.room.paths.push(vec![(272.0, 300.0), (380.0, 300.0), (480.0, 306.0), (600.0, 314.0), (690.0, 320.0)]);
    b.put(Kind::StoneGate, 480.0, 250.0);
    for (x, y) in [(280.0, 200.0), (700.0, 200.0), (720.0, 400.0), (330.0, 400.0), (520.0, 410.0)] {
        b.put(Kind::Palm, x, y);
    }
    b.put(Kind::Rock, 400.0, 340.0);
    b.put(Kind::Rock, 640.0, 360.0);
    b.room.ambient.push(Ambient::School { cx: 480.0, cy: 285.0, rx: 352.0, ry: 190.0, n: 12 });
    let isle = R::new(190.0, 150.0, 780.0, 430.0);
    b.scatter(&[(Kind::Fern, 1.0)], 8, isle, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 4, isle, 8.0);
    b.done()
}

pub(super) fn watchers_isle(ex: &[Vec<Exit>]) -> Room {
    // a grassy island of giant stone heads, in the manner of Rapa Nui
    let mut b = B::new(WATCHERS_ISLE, "THE WATCHERS ISLE", Theme::Pacific, 886, ex);
    b.room.water.push(Water::Island { cx: 480.0, cy: 285.0, rx: 330.0, ry: 172.0 });
    let [west, east] = isle_lanes(WATCHERS_ISLE);
    b.west_pier(300.0, Kind::Outrigger, west);
    b.east_pier(320.0, Kind::Outrigger, east);
    b.room.path_w = 22.0;
    b.room.paths.push(vec![(272.0, 300.0), (380.0, 302.0), (480.0, 306.0), (600.0, 314.0), (690.0, 320.0)]);
    // the great platform faces the sea, the quarry heads stand in the grass behind it
    b.put(Kind::MoaiRow, 480.0, 262.0);
    for (x, y) in [(260.0, 380.0), (330.0, 420.0), (620.0, 400.0), (700.0, 420.0), (250.0, 190.0), (720.0, 190.0)] {
        b.put(Kind::Moai, x, y);
    }
    let isle = R::new(190.0, 140.0, 780.0, 440.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, isle, 8.0);
    b.scatter(&[(Kind::Fern, 1.0)], 8, isle, 4.0);
    b.scatter(&[(Kind::Rock, 1.0)], 6, isle, 8.0);
    b.done()
}

/// A hall of the tyrant's keep: a way south between two files of columns.
fn keep_hall(b: &mut B, columns: &[f32], bulls: bool, south: bool) {
    b.room.path_w = 46.0;
    let n = side_exit(b, Side::N);
    b.room.paths.push(from_gap(&n, (480.0, 270.0)));
    if south {
        let s = side_exit(b, Side::S);
        b.room.paths.push(from_gap(&s, (480.0, 270.0)));
    } else {
        b.room.paths.push(vec![(480.0, 270.0), (480.0, 400.0)]);
    }
    b.reserve.push(R::new(400.0, 44.0, 560.0, 500.0));
    for &y in columns {
        b.put(Kind::Column, 340.0, y);
        b.put(Kind::Column, 620.0, y);
    }
    if bulls {
        b.put(Kind::WingedBull, 220.0, 300.0);
        b.put(Kind::WingedBull, 740.0, 300.0);
    }
}

pub(super) fn keep_gate(ex: &[Vec<Exit>]) -> Room {
    // the outer gate of the tyrant's keep: a glazed gate between two pylons, with braziers
    let mut b = B::new(KEEP_GATE, "THE TYRANT'S GATE", Theme::Egypt, 976, ex);
    b.clear_art = true;
    keep_hall(&mut b, &[200.0, 320.0, 440.0], true, true);
    b.put(Kind::GlazedGate, 480.0, 120.0);
    b.put(Kind::Pylon, 200.0, 170.0);
    b.put(Kind::Pylon, 760.0, 170.0);
    b.put(Kind::Bonfire, 420.0, 400.0);
    b.put(Kind::Bonfire, 540.0, 400.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::SandRock, 0.6), (Kind::Boulder, 0.4)], 26.0);
    b.done()
}

pub(super) fn barracks_hall(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(BARRACKS_HALL, "THE BARRACKS HALL", Theme::Egypt, 986, ex);
    b.clear_art = true;
    keep_hall(&mut b, &[160.0, 260.0, 360.0, 460.0], false, true);
    b.put(Kind::Amphora, 250.0, 200.0);
    b.put(Kind::Amphora, 720.0, 360.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::SandRock, 0.7), (Kind::Boulder, 0.3)], 26.0);
    b.done()
}

pub(super) fn throne_hall(ex: &[Vec<Exit>]) -> Room {
    // the end of the keep: a ziggurat-stepped dais where the warlord sits
    let mut b = B::new(THRONE_HALL, "THE THRONE HALL", Theme::Egypt, 996, ex);
    b.clear_art = true;
    keep_hall(&mut b, &[180.0, 300.0], true, false);
    b.put(Kind::Ziggurat, 480.0, 150.0);
    b.put(Kind::Bonfire, 400.0, 360.0);
    b.put(Kind::Bonfire, 560.0, 360.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::SandRock, 0.7), (Kind::Boulder, 0.3)], 26.0);
    b.done()
}
