use super::*;

/// Low things for an edge that must not hide the ground behind it.
const LOW: [(Kind, f32); 2] = [(Kind::Outcrop, 0.6), (Kind::Spinifex, 0.4)];

pub(super) fn red_plains(ex: &[Vec<Exit>]) -> Room {
    // the Red Plains: red earth under dry grass, termite spires, a bark hut, ghost gums and a boab, kangaroos grazing,
    // a bark-canoe pier on the northern sea
    let mut b = B::new(RED_PLAINS, "THE RED PLAINS", Theme::Southern, 706, ex);
    b.clear_art = true;
    b.room.water.push(Water::NorthSea { edge: 100.0 });
    b.north_pier(420.0, Kind::BarkCanoe, vec![(MIST_RIVER, 1)]);
    b.room.path_w = 24.0;
    for side in [Side::W, Side::S] {
        let e = side_exit(&b, side);
        b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    }
    b.room.paths.push(vec![(480.0, 300.0), (450.0, 260.0), (420.0, 215.0)]);
    b.put_v(Kind::BarkHut, 700.0, 270.0, 0);
    b.put_v(Kind::Termite, 330.0, 210.0, 0);
    b.put_v(Kind::Termite, 660.0, 430.0, 1);
    b.put_v(Kind::Termite, 280.0, 420.0, 2);
    b.put_v(Kind::Boab, 840.0, 190.0, 1);
    b.put_v(Kind::Gum, 190.0, 200.0, 0);
    b.put_v(Kind::Gum, 800.0, 400.0, 1);
    b.put_v(Kind::Gum, 160.0, 330.0, 2);
    for (x, y, r) in [(250.0, 330.0, 40.0), (580.0, 360.0, 50.0), (560.0, 220.0, 40.0)] {
        b.critter(Species::Wild(Wild::Kangaroo), x, y, r);
    }
    b.border(&[Side::S, Side::W, Side::E], &LOW, 30.0);
    b.scatter(&[(Kind::Outcrop, 1.0)], 6, WALK, 10.0);
    b.scatter(&[(Kind::Spinifex, 1.0)], 24, WALK, 4.0);
    b.done()
}

pub(super) fn great_monolith(ex: &[Vec<Exit>]) -> Room {
    // the Great Monolith: a long red dome above the plain, a painted rock shelter beyond it, a billabong with birds, a
    // boab, bark huts, and kangaroos
    let mut b = B::new(GREAT_MONOLITH, "THE GREAT MONOLITH", Theme::Southern, 716, ex);
    b.clear_art = true;
    b.room.path_w = 24.0;
    for side in [Side::E, Side::N] {
        let e = side_exit(&b, side);
        b.room.paths.push(from_gap(&e, (400.0, 270.0)));
    }
    b.put_v(Kind::RedMonolith, 640.0, 210.0, 0);
    b.put_v(Kind::RockShelter, 790.0, 160.0, 0);
    b.room.water.push(Water::Pond { cx: 250.0, cy: 420.0, rx: 120.0, ry: 36.0 });
    b.flock(Wild::Galah, (250.0, 420.0), (150.0, 39.6), 4);
    for k in 0..3 {
        b.critter(Species::Wild(Wild::Egret), 160.0 + k as f32 * 90.0, 450.6, 6.0);
    }
    b.put_v(Kind::Boab, 860.0, 420.0, 0);
    b.put_v(Kind::Gum, 70.0, 400.0, 0);
    b.put_v(Kind::Gum, 130.0, 150.0, 1);
    b.put_v(Kind::BarkHut, 620.0, 420.0, 1);
    for (x, y, r) in [(540.0, 350.0, 50.0), (700.0, 330.0, 40.0)] {
        b.critter(Species::Wild(Wild::Kangaroo), x, y, r);
    }
    b.border(&[Side::N, Side::S, Side::W, Side::E], &LOW, 30.0);
    b.scatter(&[(Kind::Outcrop, 1.0)], 4, WALK, 10.0);
    b.scatter(&[(Kind::Spinifex, 1.0)], 20, WALK, 4.0);
    b.scatter(&[(Kind::Termite, 1.0)], 2, WALK, 10.0);
    b.done()
}

pub(super) fn shell_beach(ex: &[Vec<Exit>]) -> Room {
    // Shell Beach: white sand and a heaped shell midden, pandanus along the shore, a bark hut, gums, bark canoes at the
    // pier
    let mut b = B::new(SHELL_BEACH, "SHELL BEACH", Theme::Southern, 726, ex);
    b.clear_art = true;
    b.room.water.push(Water::EastSea { edge: 200.0 });
    // the shallows can be waded (and the sharks of Bennelong's trial hunt there)
    b.room.wade = 40.0;
    b.east_pier(320.0, Kind::BarkCanoe, vec![(CORAL_REEF, 0), (TIDE_LANDING, 0)]);
    b.room.path_w = 24.0;
    let n = side_exit(&b, Side::N);
    b.room.paths.push(from_gap(&n, (470.0, 320.0)));
    b.room.paths.push(vec![(470.0, 320.0), (600.0, 322.0), (688.0, 320.0)]);
    b.put_v(Kind::ShellMidden, 600.0, 440.0, 1);
    b.put_v(Kind::ShellMidden, 570.0, 200.0, 0);
    b.put_v(Kind::Pandanus, 690.0, 240.0, 0);
    b.put_v(Kind::Pandanus, 700.0, 430.0, 1);
    b.put_v(Kind::BarkHut, 250.0, 430.0, 2);
    b.put_v(Kind::Gum, 200.0, 200.0, 0);
    b.put_v(Kind::Gum, 120.0, 330.0, 1);
    b.critter(Species::Wild(Wild::Kangaroo), 320.0, 270.0, 45.0);
    b.folk(crate::characters::ELDER, 540.0, 380.0);
    b.border(&[Side::S, Side::W, Side::N], &LOW, 30.0);
    let land = R::new(44.0, 90.0, 690.0, 500.0);
    b.scatter(&[(Kind::Outcrop, 1.0)], 4, land, 10.0);
    b.scatter(&[(Kind::Spinifex, 1.0)], 16, land, 4.0);
    b.done()
}

pub(super) fn coral_reef(ex: &[Vec<Exit>]) -> Room {
    // a sand cay in a lagoon: the only way here is by boat from Shell Beach. Pandanus, a shell midden, red stones, and
    // fish over the reef
    let mut b = B::new(CORAL_REEF, "THE CORAL REEF", Theme::Cay, 736, ex);
    b.clear_art = true;
    b.room.water.push(Water::Island { cx: 520.0, cy: 285.0, rx: 330.0, ry: 170.0 });
    b.room.marks.push(Mark::Reef);
    b.west_pier(300.0, Kind::BarkCanoe, vec![(SHELL_BEACH, 0)]);
    b.room.path_w = 22.0;
    b.room.paths.push(vec![(272.0, 300.0), (380.0, 296.0), (500.0, 280.0)]);
    b.put_v(Kind::Pandanus, 330.0, 200.0, 0);
    b.put_v(Kind::Pandanus, 640.0, 190.0, 2);
    b.put_v(Kind::Pandanus, 700.0, 340.0, 1);
    b.put_v(Kind::Pandanus, 420.0, 400.0, 1);
    b.put_v(Kind::ShellMidden, 580.0, 400.0, 2);
    b.put_v(Kind::Outcrop, 560.0, 300.0, 2);
    b.put_v(Kind::Outcrop, 760.0, 250.0, 0);
    b.flock(Wild::Fish, (520.0, 285.0), (352.0, 190.0), 12);
    let isle = R::new(230.0, 140.0, 800.0, 430.0);
    b.scatter(&[(Kind::Spinifex, 1.0)], 10, isle, 4.0);
    b.done()
}
