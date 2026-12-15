use super::*;

pub(super) const MARBLE_WOOD: [(Kind, f32); 3] = [(Kind::Cypress, 0.45), (Kind::StonePine, 0.3), (Kind::Bush, 0.25)];

pub(super) fn grand_forum(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(GRAND_FORUM, "THE GRAND FORUM", Theme::Marble, 404, ex);
    b.clear_art = true;
    b.room.path_w = 28.0;
    let (e, s) = (side_exit(&b, Side::E), side_exit(&b, Side::S));
    // three roads meet at the paving: one winding down from the north, one from the east past the temple, one from the south
    b.room.paths.push(vec![(480.0, 10.0), (492.0, 78.0), (470.0, 142.0), (486.0, 196.0), (480.0, 240.0)]);
    b.room.paths.push(from_gap(&e, (800.0, 286.0)));
    b.room.paths.push(vec![(800.0, 286.0), (750.0, 318.0), (690.0, 330.0)]);
    b.room.paths.push(from_gap(&s, (480.0, 396.0)));
    // the roads meet in the middle of the forum and run on through it
    b.room.paths.push(vec![(480.0, 240.0), (484.0, 320.0), (480.0, 396.0)]);
    // the hall of law on the west and the temple on the east, each facing the paving
    b.put_v(Kind::Basilica, 176.0, 226.0, 0);
    b.put_v(Kind::ForumTemple, 780.0, 226.0, 0);
    // the she-wolf of the city in the middle of the forum, a fountain on its west and an honorary column on its east
    b.put_v(Kind::ForumStatue, 556.0, 330.0, 2);
    b.put_v(Kind::ForumFountain, 380.0, 360.0, 0);
    b.put_v(Kind::ForumColumn, 640.0, 360.0, 0);
    b.critter(Species::Sheep, 860.0, 400.0, 40.0);
    // a legionary on the forum
    b.folk(1, 400.0, 330.0);
    b.border(&[Side::S, Side::W, Side::E], &MARBLE_WOOD, 52.0);
    b.border(&[Side::N], &[(Kind::Cypress, 0.7), (Kind::StonePine, 0.3)], 56.0);
    b.scatter(&[(Kind::StonePine, 0.5), (Kind::Cypress, 0.5)], 2, WALK, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 2, WALK, 8.0);
    b.done()
}

pub(super) fn triumphal_way(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(TRIUMPHAL_WAY, "THE TRIUMPHAL WAY", Theme::Marble, 414, ex);
    b.folk(crate::characters::SENATOR, 560.0, 330.0);
    b.clear_art = true;
    b.room.path_w = 28.0;
    let (e, s) = (side_exit(&b, Side::E), side_exit(&b, Side::S));
    b.room.paths.push(vec![(480.0, 10.0), (466.0, 80.0), (490.0, 150.0), (474.0, 214.0), (484.0, 276.0)]);
    b.room.paths.push(from_gap(&s, (484.0, 276.0)));
    b.room.paths.push(from_gap(&e, (650.0, 310.0)));
    b.room.paths.push(vec![(484.0, 276.0), (560.0, 296.0), (650.0, 310.0)]);
    // a tomb by the road on the west, two posts and two statues of victors to the east of it
    b.put_v(Kind::WaysideTomb, 250.0, 230.0, 0);
    b.put_v(Kind::Milestone, 548.0, 344.0, 0);
    b.put_v(Kind::Milestone, 858.0, 344.0, 0);
    for (i, x) in [640.0f32, 770.0].iter().enumerate() {
        b.put_v(Kind::ForumStatue, *x, 262.0, [0, 3][i]);
    }
    // a villa in the south-west
    b.put_v(Kind::Villa, 150.0, 424.0, 1 + 3);
    b.critter(Species::Horse, 660.0, 380.0, 70.0);
    b.critter(Species::Horse, 780.0, 400.0, 60.0);
    b.border(&[Side::S, Side::W, Side::E], &MARBLE_WOOD, 52.0);
    b.border(&[Side::N], &[(Kind::Cypress, 0.7), (Kind::StonePine, 0.3)], 56.0);
    b.scatter(&[(Kind::StonePine, 0.5), (Kind::Cypress, 0.5)], 2, WALK, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 2, WALK, 8.0);
    b.done()
}

pub(super) fn aqueduct_road(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(AQUEDUCT_ROAD, "CYPRESS ROAD", Theme::Marble, 424, ex);
    b.clear_art = true;
    b.room.path_w = 28.0;
    let c = (484.0, 340.0);
    let (s, e) = (side_exit(&b, Side::S), side_exit(&b, Side::E));
    b.room.paths.push(vec![(480.0, 10.0), (494.0, 70.0), (472.0, 130.0), (482.0, 190.0), (480.0, 250.0), c]);
    b.room.paths.push(from_gap(&s, c));
    b.room.paths.push(from_gap(&e, c));
    b.reserve.push(R::new(430.0, 56.0, 540.0, 470.0));
    // the baths to the west, a tomb and a wayside inn on the east
    b.put_v(Kind::Bathhouse, 150.0, 240.0, 0);
    b.put_v(Kind::WaysideTomb, 770.0, 214.0, 0);
    b.put_v(Kind::Taberna, 730.0, 420.0, 1);
    b.put_v(Kind::ForumFountain, 300.0, 410.0, 2);
    b.put_v(Kind::Milestone, 530.0, 392.0, 1);
    b.critter(Species::Goat, 640.0, 450.0, 50.0);
    b.critter(Species::Sheep, 240.0, 340.0, 50.0);
    b.border(&[Side::S, Side::W, Side::E], &MARBLE_WOOD, 52.0);
    b.border(&[Side::N], &[(Kind::Cypress, 0.7), (Kind::StonePine, 0.3)], 56.0);
    b.scatter(&[(Kind::StonePine, 0.5), (Kind::Cypress, 0.5)], 2, WALK, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 2, WALK, 8.0);
    b.done()
}

pub(super) fn lantern_harbor(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(LANTERN_HARBOR, "LANTERN HARBOR", Theme::Marble, 434, ex);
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
    b.room.paths.push(vec![(470.0, 318.0), (520.0, 340.0)]);
    // the lighthouse on the mole west of the pier, the round temple of the harbour god on the quay, a tavern and a villa
    b.put_v(Kind::Pharos, 206.0, 280.0, 0);
    b.put_v(Kind::ForumTemple, 736.0, 304.0, 1);
    b.put_v(Kind::Taberna, 104.0, 384.0, 0);
    b.put_v(Kind::Villa, 760.0, 150.0, 2 + 3 * 2);
    b.put_v(Kind::ForumStatue, 602.0, 366.0, 3);
    b.critter(Species::Goat, 190.0, 392.0, 20.0);
    b.border(&[Side::N, Side::W, Side::E], &MARBLE_WOOD, 52.0);
    let land = R::new(44.0, 56.0, 916.0, 400.0);
    b.scatter(&[(Kind::StonePine, 0.5), (Kind::Cypress, 0.5)], 2, land, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 4, land, 8.0);
    b.done()
}
