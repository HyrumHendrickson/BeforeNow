use super::*;

pub(super) const ROMAN_WOOD: [(Kind, f32); 3] = [(Kind::Cypress, 0.45), (Kind::StonePine, 0.3), (Kind::Bush, 0.25)];

pub(super) fn grand_forum(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(GRAND_FORUM, "THE GRAND FORUM", Theme::Rome, 404, ex);
    b.clear_art = true;
    b.room.path_w = 28.0;
    let (e, s) = (side_exit(&b, Side::E), side_exit(&b, Side::S));
    // the three ways in meet at the paving: a winding road from the north, a road from the east past the temple and
    // another from the south
    b.room.paths.push(vec![(480.0, 10.0), (492.0, 78.0), (470.0, 142.0), (486.0, 200.0), (480.0, 250.0)]);
    b.room.paths.push(from_gap(&e, (650.0, 340.0)));
    b.room.paths.push(from_gap(&s, (480.0, 392.0)));
    b.room.plazas.push((R::new(312.0, 250.0, 650.0, 394.0), false));
    // the basilica on the west side and the temple on the east, each facing the paving
    b.put_v(Kind::Basilica, 196.0, 234.0, 0);
    b.put_v(Kind::RomeTemple, 764.0, 224.0, 0);
    // the great equestrian statue in the middle of the forum, a fountain on its west side, and a triumphal arch standing
    // alone on the south-east; nothing else, so the paving can breathe
    b.put_v(Kind::RomeStatue, 500.0, 330.0, 1);
    b.put_v(Kind::RomeFountain, 372.0, 346.0, 0);
    b.put_v(Kind::Arch, 780.0, 440.0, 0);
    b.critter(Species::Sheep, 840.0, 380.0, 40.0);
    b.border(&[Side::S, Side::W, Side::E], &ROMAN_WOOD, 52.0);
    b.border(&[Side::N], &[(Kind::Cypress, 0.7), (Kind::StonePine, 0.3)], 56.0);
    b.scatter(&[(Kind::StonePine, 0.5), (Kind::Cypress, 0.5)], 2, WALK, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 2, WALK, 8.0);
    b.done()
}

pub(super) fn sand_arena(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(SAND_ARENA, "THE SAND ARENA", Theme::Rome, 414, ex);
    b.clear_art = true;
    b.room.path_w = 28.0;
    let (e, s) = (side_exit(&b, Side::E), side_exit(&b, Side::S));
    b.room.paths.push(vec![(480.0, 10.0), (466.0, 80.0), (490.0, 150.0), (474.0, 214.0), (484.0, 276.0)]);
    b.room.paths.push(from_gap(&s, (484.0, 276.0)));
    b.room.paths.push(from_gap(&e, (650.0, 310.0)));
    b.room.paths.push(vec![(484.0, 276.0), (560.0, 296.0), (650.0, 310.0)]);
    // the amphitheatre fills the north-west; the training ground of sand lies to the east of the road
    b.room.marks.push(Mark::Sand { cx: 664.0, cy: 332.0, rx: 190.0, ry: 92.0 });
    b.reserve.push(R::new(450.0, 56.0, 520.0, 460.0));
    b.put_v(Kind::Arena, 258.0, 214.0, 0);
    b.reserve.push(R::new(480.0, 250.0, 860.0, 440.0));
    // the turning posts at the two ends of the track and four statues of victors along its north side
    for (i, x) in [600.0, 740.0].iter().enumerate() {
        b.put_v(Kind::RomeStatue, *x, 236.0, [0, 3][i]);
    }
    // the trainer's house and shop below the Colosseum
    b.put_v(Kind::Villa, 150.0, 440.0, 1 + 4);
    b.critter(Species::Horse, 640.0, 410.0, 70.0);
    b.critter(Species::Horse, 760.0, 440.0, 60.0);
    b.border(&[Side::S, Side::W, Side::E], &ROMAN_WOOD, 52.0);
    b.border(&[Side::N], &[(Kind::Cypress, 0.7), (Kind::StonePine, 0.3)], 56.0);
    b.scatter(&[(Kind::StonePine, 0.5), (Kind::Cypress, 0.5)], 2, WALK, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 2, WALK, 8.0);
    b.done()
}

pub(super) fn aqueduct_road(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(AQUEDUCT_ROAD, "CYPRESS ROAD", Theme::Rome, 424, ex);
    b.clear_art = true;
    b.room.path_w = 28.0;
    let c = (484.0, 340.0);
    let (s, e) = (side_exit(&b, Side::S), side_exit(&b, Side::E));
    b.room.paths.push(vec![(480.0, 10.0), (494.0, 70.0), (472.0, 130.0), (482.0, 190.0), (480.0, 250.0), c]);
    b.room.paths.push(from_gap(&s, c));
    b.room.paths.push(from_gap(&e, c));
    b.reserve.push(R::new(430.0, 56.0, 530.0, 470.0));
    // the baths on the west, a tomb and a wayside inn on the east, as lined every Roman road
    // a triumphal arch spans the road at the north, as arches stood on the roads out of Rome
    b.put_v(Kind::Arch, 482.0, 300.0, 0);
    b.put_v(Kind::Bathhouse, 156.0, 236.0, 0);
    b.put_v(Kind::RomanTomb, 790.0, 214.0, 0);
    b.put_v(Kind::Taberna, 760.0, 410.0, 1);
    b.put_v(Kind::RomeFountain, 330.0, 398.0, 2);
    b.critter(Species::Goat, 640.0, 440.0, 50.0);
    b.critter(Species::Sheep, 240.0, 330.0, 50.0);
    b.border(&[Side::S, Side::W, Side::E], &ROMAN_WOOD, 52.0);
    b.border(&[Side::N], &[(Kind::Cypress, 0.7), (Kind::StonePine, 0.3)], 56.0);
    // the road is lined with cypresses and stone pines
    b.scatter(&[(Kind::StonePine, 0.5), (Kind::Cypress, 0.5)], 2, WALK, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 2, WALK, 8.0);
    b.done()
}

pub(super) fn lantern_harbor(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(LANTERN_HARBOR, "LANTERN HARBOR", Theme::Rome, 434, ex);
    b.clear_art = true;
    b.room.water.push(Water::SouthSea { edge: 110.0 });
    b.south_pier(330.0, Kind::Galley, vec![(DOLPHIN_ISLE, 0), (REED_LANDING, 0)]);
    b.room.path_w = 28.0;
    // the harbour road from the north to the quay, and along the quay to the pier
    b.room.paths.push(vec![
        (480.0, 10.0),
        (492.0, 76.0),
        (470.0, 140.0),
        (484.0, 206.0),
        (478.0, 262.0),
        (470.0, 318.0),
    ]);
    b.room.paths.push(vec![(470.0, 318.0), (420.0, 334.0), (370.0, 340.0), (330.0, 346.0)]);
    b.room.plazas.push((R::new(520.0, 310.0, 820.0, 372.0), false));
    b.room.paths.push(vec![(470.0, 318.0), (520.0, 338.0)]);
    // the lighthouse on the mole to the west of the pier, the round temple of the harbour god on the east
    b.put_v(Kind::Pharos, 214.0, 270.0, 1);
    b.put_v(Kind::RomeTemple, 724.0, 300.0, 2);
    b.put_v(Kind::Taberna, 130.0, 372.0, 3);
    b.put_v(Kind::Villa, 780.0, 130.0, 2 + 4 * 2);
    // cargo waiting on the quay and a statue of the founder
    b.put_v(Kind::RomeStatue, 600.0, 358.0, 3);
    b.critter(Species::Goat, 200.0, 380.0, 20.0);
    b.border(&[Side::N, Side::W, Side::E], &ROMAN_WOOD, 52.0);
    let land = R::new(44.0, 56.0, 916.0, 400.0);
    b.scatter(&[(Kind::StonePine, 0.5), (Kind::Cypress, 0.5)], 2, land, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 4, land, 8.0);
    b.done()
}
