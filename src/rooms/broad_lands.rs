//! The second half of the Broad Lands: a lake of wild rice, the sacred Spirit Field of the Plains, a cliff dwelling in
//! a canyon of red rock, and an Arctic coast of inuksuit and whale bone.

use super::*;

pub(super) fn wild_rice_shallows(ex: &[Vec<Exit>]) -> Room {
    // Anishinaabe country: birchbark wigwams on a marshy lake shore, canoes among the rice beds and the racks where the harvest dries
    let mut b = B::new(WILD_RICE_SHALLOWS, "THE WILD RICE SHALLOWS", Theme::Downs, 1006, ex);
    b.clear_art = true;
    b.room.water.push(Water::SouthSea { edge: 150.0 });
    b.room.water.push(Water::Pond { cx: 700.0, cy: 250.0, rx: 150.0, ry: 52.0 });
    b.room.path_w = 26.0;
    let w = side_exit(&b, Side::W);
    b.room.paths.push(from_gap(&w, (360.0, 270.0)));
    b.room.paths.push(vec![(360.0, 270.0), (310.0, 285.0)]);
    b.room.paths.push(vec![(360.0, 270.0), (440.0, 300.0), (520.0, 330.0)]);
    b.reserve.push(R::new(40.0, 140.0, 560.0, 360.0));
    b.put_v(Kind::Wigwam, 250.0, 205.0, 0);
    b.put_v(Kind::Wigwam, 400.0, 175.0, 1);
    b.put_v(Kind::RiceRack, 180.0, 330.0, 0);
    b.put_v(Kind::RiceRack, 330.0, 345.0, 1);
    b.put(Kind::Bonfire, 330.0, 240.0);
    b.put(Kind::Canoe, 640.0, 380.0);
    b.put(Kind::Canoe, 560.0, 410.0);
    b.critter(Species::Deer, 160.0, 160.0, 60.0);
    b.critter(Species::Hare, 470.0, 260.0, 40.0);
    b.flock(Wild::Galah, (700.0, 250.0), (187.5, 57.2), 5);
    for k in 0..3 {
        b.critter(Species::Wild(Wild::Egret), 587.5 + k as f32 * 112.5, 294.2, 6.0);
    }
    b.border(&[Side::N, Side::W, Side::E], &[(Kind::Pine, 0.7), (Kind::Birch, 0.2), (Kind::Bush, 0.1)], 26.0);
    let land = R::new(44.0, 90.0, 900.0, 380.0);
    b.scatter(&[(Kind::Birch, 0.6), (Kind::Pine, 0.4)], 9, land, 14.0);
    b.scatter(&[(Kind::Reed, 1.0)], 8, R::new(560.0, 330.0, 900.0, 440.0), 6.0);
    b.scatter(&[(Kind::Bush, 1.0)], 5, land, 8.0);
    b.done()
}

pub(super) fn spirit_field(ex: &[Vec<Exit>]) -> Room {
    // the burial scaffolds of the Plains people, a tipi where the medicine man keeps his fire, and long grass under a wide sky
    let mut b = B::new(SPIRIT_FIELD, "THE SPIRIT FIELD", Theme::Downs, 1016, ex);
    b.clear_art = true;
    b.room.path_w = 26.0;
    let (e, n) = (side_exit(&b, Side::E), side_exit(&b, Side::N));
    b.room.paths.push(from_gap(&e, (470.0, 300.0)));
    b.room.paths.push(from_gap(&n, (470.0, 300.0)));
    b.room.paths.push(vec![(470.0, 300.0), (390.0, 300.0), (330.0, 280.0)]);
    b.reserve.push(R::new(240.0, 140.0, 960.0, 480.0));
    // his tipi and cooking fire, on the west side
    b.put_v(Kind::Tipi, 230.0, 230.0, 0);
    b.put(Kind::Bonfire, 300.0, 292.0);
    b.folk(crate::characters::SHAMAN, 340.0, 300.0);
    // the graveyard: scaffolds in a loose arc on the rise to the east, with the old stones between them
    for (x, y, v) in [(610.0, 190.0, 0u32), (700.0, 240.0, 1), (770.0, 330.0, 2), (680.0, 370.0, 0), (590.0, 320.0, 1)]
    {
        b.put_v(Kind::BurialScaffold, x, y, v);
    }
    b.put(Kind::StandingStone, 760.0, 230.0);
    b.critter(Species::Bison, 820.0, 160.0, 50.0);
    b.critter(Species::Bison, 860.0, 190.0, 40.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::Bush, 0.7), (Kind::Pine, 0.3)], 28.0);
    b.scatter(&[(Kind::Bush, 1.0)], 8, WALK, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 4, WALK, 8.0);
    b.done()
}

pub(super) fn cliff_palace(ex: &[Vec<Exit>]) -> Room {
    // Ancestral Puebloan stonework in an alcove of the canyon wall, with round kivas on the terrace below
    let mut b = B::new(CLIFF_PALACE, "THE CLIFF PALACE", Theme::Southern, 1026, ex);
    b.clear_art = true;
    b.room.water.push(Water::Pond { cx: 180.0, cy: 440.0, rx: 150.0, ry: 30.0 });
    b.room.path_w = 28.0;
    let (e, s) = (side_exit(&b, Side::E), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&e, (480.0, 330.0)));
    b.room.paths.push(from_gap(&s, (480.0, 330.0)));
    b.room.paths.push(vec![(480.0, 330.0), (480.0, 300.0), (480.0, 285.0)]);
    b.reserve.push(R::new(340.0, 56.0, 620.0, 480.0));
    b.put(Kind::CliffHouse, 480.0, 232.0);
    b.put(Kind::Kiva, 330.0, 370.0);
    b.put(Kind::Kiva, 680.0, 410.0);
    b.put(Kind::Mesa, 150.0, 190.0);
    b.put(Kind::Mesa, 800.0, 200.0);
    b.put(Kind::Outcrop, 780.0, 430.0);
    b.critter(Species::Goat, 800.0, 300.0, 50.0);
    b.flock(Wild::Galah, (480.0, 90.0), (200.0, 44.0), 3);
    for k in 0..3 {
        b.critter(Species::Wild(Wild::Egret), 360.0 + k as f32 * 120.0, 124.0, 6.0);
    }
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::Outcrop, 0.6), (Kind::Spinifex, 0.4)], 30.0);
    b.scatter(&[(Kind::Spinifex, 1.0)], 10, WALK, 8.0);
    b.scatter(&[(Kind::Outcrop, 0.5), (Kind::Rock, 0.5)], 4, WALK, 8.0);
    b.done()
}

pub(super) fn cairn_coast(ex: &[Vec<Exit>]) -> Room {
    // stone figures along a snowy shore, an arch of whale bone, igloos and a skin boat drawn up on the ice
    let mut b = B::new(CAIRN_COAST, "THE CAIRN COAST", Theme::Arctic, 1036, ex);
    b.clear_art = true;
    b.room.water.push(Water::NorthSea { edge: 130.0 });
    b.room.ambient.push(Ambient::Aurora);
    b.room.path_w = 26.0;
    let s = side_exit(&b, Side::S);
    b.room.paths.push(from_gap(&s, (480.0, 320.0)));
    b.room.paths.push(vec![(480.0, 320.0), (400.0, 290.0), (300.0, 270.0)]);
    b.room.paths.push(vec![(480.0, 320.0), (580.0, 300.0), (680.0, 270.0)]);
    b.reserve.push(R::new(200.0, 190.0, 780.0, 500.0));
    b.put(Kind::WhaleArch, 480.0, 270.0);
    b.put_v(Kind::Inukshuk, 270.0, 230.0, 0);
    b.put_v(Kind::Inukshuk, 700.0, 240.0, 1);
    b.put_v(Kind::Inukshuk, 820.0, 330.0, 2);
    b.put(Kind::Igloo, 250.0, 380.0);
    b.put(Kind::Igloo, 360.0, 420.0);
    b.put(Kind::Canoe, 660.0, 420.0);
    b.critter(Species::Hare, 580.0, 360.0, 40.0);
    b.border(&[Side::S, Side::W, Side::E], &[(Kind::Sage, 1.0)], 28.0);
    b.scatter(&[(Kind::SnowPine, 1.0)], 2, R::new(44.0, 300.0, 916.0, 480.0), 16.0);
    b.scatter(&[(Kind::SnowRock, 0.6), (Kind::Boulder, 0.4)], 2, R::new(44.0, 170.0, 916.0, 500.0), 8.0);
    b.done()
}
