use super::*;

/// The trees of the Olive Coast: olives first, with cypress, stone pine and the odd rock between them.
pub(super) const OLIVE_WOOD: [(Kind, f32); 4] =
    [(Kind::OliveTree, 0.45), (Kind::Cypress, 0.25), (Kind::StonePine, 0.2), (Kind::Bush, 0.1)];

/// Cut the pier built by the last `*_pier` call back to the shore, so that a pier of planks does not run across the land:
/// only the stretch over the water and a short landing remain. `side` is the way it points (N, S, E or W).
fn trim_pier(b: &mut B, side: Side, to: f32) {
    if let Some(d) = b.room.decks.last_mut() {
        match side {
            Side::N => d.y1 = to,
            Side::S => d.y0 = to,
            Side::E => d.x0 = to,
            Side::W => d.x1 = to,
        }
    }
}

pub(super) fn high_citadel(ex: &[Vec<Exit>]) -> Room {
    // the Acropolis: a limestone rock across the north of the room, a stair up its face to a gateway, and on the top the
    // great temple of the goddess, a small Ionic temple on the bastion and her bronze statue
    let mut b = B::new(HIGH_CITADEL, "THE HIGH CITADEL", Theme::Greece, 505, ex);
    b.clear_art = true;
    b.room.path_w = 28.0;
    let (e, s) = (side_exit(&b, Side::E), side_exit(&b, Side::S));
    let stair = (462.0, 514.0);
    terrace(&mut b, 0.0, 960.0, 162.0, 40.0, false, stair);
    // the sacred way: from the west gate to the foot of the stair, a branch to the east and one from the south
    b.room.paths.push(vec![(10.0, 270.0), (120.0, 292.0), (260.0, 268.0), (380.0, 252.0), (470.0, 228.0)]);
    b.room.paths.push(from_gap(&e, (480.0, 240.0)));
    b.room.paths.push(from_gap(&s, (480.0, 380.0)));
    b.room.paths.push(vec![(480.0, 380.0), (472.0, 320.0), (486.0, 262.0), (488.0, 226.0)]);
    // on the rock: the gateway at the stair's head, the temple, the little temple on the bastion, the statue
    b.put_v(Kind::Propylon, 480.0, 160.0, 0);
    b.put_v(Kind::GreekTemple, 770.0, 142.0, 0);
    b.put_v(Kind::GreekTemple, 190.0, 142.0, 1);
    b.put_v(Kind::GreekStatue, 352.0, 152.0, 1);
    b.put_v(Kind::Altar, 646.0, 156.0, 0);
    // the lower town: a long stoa with a spring beside it, a ruin and a grove of olives
    b.put_v(Kind::Stoa, 236.0, 428.0, 1);
    b.put_v(Kind::Krene, 600.0, 330.0, 1);
    b.put_v(Kind::Ruin, 770.0, 398.0, 2);
    b.put_v(Kind::GreekStatue, 724.0, 300.0, 0);
    b.critter(Species::Goat, 160.0, 350.0, 50.0);
    b.critter(Species::Sheep, 820.0, 360.0, 50.0);
    b.critter(Species::Sheep, 850.0, 380.0, 40.0);
    b.border(&[Side::S, Side::W, Side::E], &OLIVE_WOOD, 52.0);
    b.border(&[Side::N], &[(Kind::Cypress, 0.5), (Kind::OliveTree, 0.5)], 60.0);
    b.scatter(&[(Kind::OliveTree, 1.0)], 7, R::new(44.0, 214.0, 916.0, 500.0), 14.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 3, R::new(44.0, 214.0, 916.0, 500.0), 14.0);
    b.scatter(&[(Kind::Rock, 1.0)], 3, R::new(44.0, 214.0, 916.0, 500.0), 8.0);
    b.folk(4, 400.0, 310.0);
    b.done()
}

pub(super) fn stone_theatre(ex: &[Vec<Exit>]) -> Room {
    // the theatre in the hills: a bowl of limestone seats cut into the slope, the orchestra of beaten earth, the stage
    // building on its south side with the side ways round it, a round tholos, a treasury, a spring and a grove
    let mut b = B::new(STONE_THEATRE, "THE STONE THEATRE", Theme::Greece, 515, ex);
    b.clear_art = true;
    b.room.path_w = 26.0;
    b.room.marks.push(Mark::Seats { cx: 480.0, cy: 292.0, rx: 252.0, ry: 192.0 });
    b.reserve.push(R::new(224.0, 96.0, 736.0, 296.0));
    let (n, w, e, s) = (side_exit(&b, Side::N), side_exit(&b, Side::W), side_exit(&b, Side::E), side_exit(&b, Side::S));
    // from the north gate straight down the middle stair to the orchestra; the side ways come in from east and west; the
    // south road goes round the west end of the stage building
    b.room.paths.push(from_gap(&n, (480.0, 250.0)));
    b.room.paths.push(from_gap(&w, (424.0, 300.0)));
    b.room.paths.push(from_gap(&e, (536.0, 300.0)));
    b.room.paths.push(vec![(480.0, 530.0), (484.0, 470.0), (350.0, 438.0), (322.0, 372.0), (404.0, 322.0)]);
    let _ = s;
    b.put_v(Kind::Skene, 484.0, 394.0, 0);
    b.put_v(Kind::RoundTemple, 170.0, 442.0, 0);
    b.put_v(Kind::Treasury, 800.0, 176.0, 0);
    b.put_v(Kind::Ruin, 120.0, 170.0, 0);
    b.put_v(Kind::Krene, 760.0, 450.0, 0);
    b.put_v(Kind::GreekStatue, 210.0, 330.0, 3);
    b.put_v(Kind::GreekStatue, 760.0, 340.0, 2);
    b.critter(Species::Goat, 140.0, 380.0, 40.0);
    b.critter(Species::Sheep, 840.0, 330.0, 50.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &OLIVE_WOOD, 52.0);
    let land = R::new(44.0, 90.0, 916.0, 500.0);
    b.scatter(&[(Kind::OliveTree, 1.0)], 6, land, 14.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 3, land, 14.0);
    b.scatter(&[(Kind::Rock, 1.0)], 3, land, 8.0);
    b.done()
}

pub(super) fn oracle_cliff(ex: &[Vec<Exit>]) -> Room {
    // the sanctuary on the mountain: a gorge on the east, the sacred way climbing in bends past treasuries to a terrace
    // held by a wall of fitted blocks, and above it the great temple of the god
    let mut b = B::new(ORACLE_CLIFF, "ORACLE CLIFF", Theme::Greece, 525, ex);
    b.clear_art = true;
    b.room.path_w = 26.0;
    b.room.marks.push(Mark::Chasm { x0: 706.0 });
    b.room.extra.push(R::new(710.0, -400.0, 1400.0, 940.0));
    let w = side_exit(&b, Side::W);
    let stair = (436.0, 488.0);
    terrace(&mut b, 0.0, 706.0, 196.0, 36.0, true, stair);
    b.room.paths.push(from_gap(&w, (190.0, 292.0)));
    let s = side_exit(&b, Side::S);
    b.room.paths.push(from_gap(&s, (500.0, 292.0)));
    b.room.paths.push(vec![(190.0, 292.0), (310.0, 262.0), (400.0, 270.0), (452.0, 244.0), (462.0, 232.0)]);
    b.room.paths.push(vec![(400.0, 270.0), (500.0, 332.0), (590.0, 340.0)]);
    b.put_v(Kind::GreekTemple, 446.0, 178.0, 0);
    b.put_v(Kind::Altar, 628.0, 180.0, 2);
    b.put_v(Kind::GreekStatue, 270.0, 184.0, 0);
    b.put_v(Kind::Treasury, 250.0, 392.0, 0);
    b.put_v(Kind::RoundTemple, 720.0, 450.0, 0);
    b.put_v(Kind::Krene, 130.0, 396.0, 2);
    b.put_v(Kind::Ruin, 610.0, 270.0, 1);
    b.critter(Species::Goat, 300.0, 330.0, 40.0);
    b.border(&[Side::N, Side::S, Side::W], &OLIVE_WOOD, 52.0);
    let land = R::new(44.0, 92.0, 690.0, 500.0);
    b.scatter(&[(Kind::OliveTree, 1.0)], 5, land, 14.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 4, land, 14.0);
    b.scatter(&[(Kind::Rock, 1.0)], 3, land, 8.0);
    b.done()
}

pub(super) fn whitewash_harbor(ex: &[Vec<Exit>]) -> Room {
    // an island harbour town: cubes of whitewash, a chapel on the hill, a windmill on the headland, slate lanes, a paved
    // square by the quay and caiques drawn up on the shingle
    let mut b = B::new(WHITEWASH_HARBOR, "WHITEWASH HARBOR", Theme::Greece, 535, ex);
    b.clear_art = true;
    b.room.water.push(Water::SouthSea { edge: 110.0 });
    b.south_pier(620.0, Kind::Penteconter, vec![(SHRINE_ISLE, 0), (REED_LANDING, 0)]);
    trim_pier(&mut b, Side::S, 396.0);
    b.room.path_w = 24.0;
    let (n, w) = (side_exit(&b, Side::N), side_exit(&b, Side::W));
    b.room.paths.push(from_gap(&n, (520.0, 250.0)));
    b.room.paths.push(vec![(520.0, 250.0), (566.0, 296.0), (606.0, 340.0), (618.0, 366.0)]);
    b.room.paths.push(from_gap(&w, (330.0, 290.0)));
    b.room.paths.push(vec![(330.0, 290.0), (440.0, 300.0), (540.0, 326.0), (618.0, 362.0)]);
    b.room.plazas.push((R::new(540.0, 346.0, 700.0, 386.0), false));
    // the town
    b.put_v(Kind::Windmill, 112.0, 176.0, 0);
    b.put_v(Kind::CubeHouse, 260.0, 190.0, 1);
    b.put_v(Kind::CubeHouse, 400.0, 160.0, 0);
    b.put_v(Kind::CubeHouse, 250.0, 392.0, 0);
    b.put_v(Kind::CubeHouse, 420.0, 392.0, 1);
    b.put_v(Kind::CubeHouse, 770.0, 244.0, 0);
    b.put_v(Kind::CubeHouse, 700.0, 160.0, 1);
    b.put_v(Kind::CubeHouse, 850.0, 150.0, 2);
    b.put_v(Kind::Krene, 590.0, 206.0, 2);
    b.put_v(Kind::Caique, 356.0, 412.0, 0);
    b.put_v(Kind::Caique, 496.0, 418.0, 1);
    b.critter(Species::Goat, 150.0, 330.0, 40.0);
    b.critter(Species::Sheep, 840.0, 360.0, 40.0);
    b.border(&[Side::N, Side::W, Side::E], &OLIVE_WOOD, 52.0);
    let land = R::new(44.0, 90.0, 916.0, 410.0);
    b.scatter(&[(Kind::OliveTree, 1.0)], 4, land, 14.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 3, land, 14.0);
    b.scatter(&[(Kind::Rock, 1.0)], 3, land, 8.0);
    b.done()
}

pub(super) fn dolphin_isle(ex: &[Vec<Exit>]) -> Room {
    // a sanctuary island in the open sea: a tholos in a grove, a fountain house, an altar with a fire and kouroi, dolphins
    let mut b = B::new(DOLPHIN_ISLE, "DOLPHIN ISLE", Theme::Greece, 896, ex);
    b.clear_art = true;
    b.room.water.push(Water::Island { cx: 480.0, cy: 285.0, rx: 330.0, ry: 172.0 });
    b.north_pier(480.0, Kind::Penteconter, vec![(LANTERN_HARBOR, 0)]);
    trim_pier(&mut b, Side::N, 126.0);
    b.east_pier(320.0, Kind::Penteconter, vec![(SHRINE_ISLE, 1)]);
    trim_pier(&mut b, Side::E, 786.0);
    b.south_pier(480.0, Kind::Penteconter, vec![(REED_LANDING, 0)]);
    trim_pier(&mut b, Side::S, 446.0);
    b.room.path_w = 22.0;
    b.room.paths.push(vec![(480.0, 120.0), (470.0, 210.0), (486.0, 300.0), (478.0, 380.0), (480.0, 452.0)]);
    b.room.paths.push(vec![(486.0, 318.0), (600.0, 312.0), (690.0, 320.0), (796.0, 320.0)]);
    b.room.paths.push(vec![(470.0, 240.0), (436.0, 256.0), (412.0, 262.0)]);
    b.reserve.push(R::new(450.0, 56.0, 510.0, 500.0));
    b.put_v(Kind::RoundTemple, 330.0, 268.0, 1);
    b.put_v(Kind::Krene, 590.0, 252.0, 1);
    b.put_v(Kind::Altar, 600.0, 390.0, 1);
    b.put_v(Kind::GreekStatue, 410.0, 392.0, 0);
    b.put_v(Kind::GreekStatue, 690.0, 232.0, 0);
    b.room.ambient.push(Ambient::Dolphins { cx: 480.0, cy: 285.0, rx: 392.0, ry: 218.0, n: 3 });
    b.critter(Species::Goat, 390.0, 330.0, 40.0);
    let isle = R::new(190.0, 140.0, 780.0, 440.0);
    b.scatter(&[(Kind::OliveTree, 1.0)], 6, isle, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 5, isle, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 3, isle, 8.0);
    b.done()
}

pub(super) fn shrine_isle(ex: &[Vec<Exit>]) -> Room {
    // a rocky isle with the temple of the sea god on its headland above a stair, an altar below it, a lone column and a
    // small round shrine among the cypresses
    let mut b = B::new(SHRINE_ISLE, "SHRINE ISLE", Theme::Greece, 906, ex);
    b.clear_art = true;
    b.room.water.push(Water::Island { cx: 480.0, cy: 285.0, rx: 330.0, ry: 172.0 });
    b.north_pier(480.0, Kind::Penteconter, vec![(WHITEWASH_HARBOR, 0)]);
    trim_pier(&mut b, Side::N, 126.0);
    b.west_pier(300.0, Kind::Penteconter, vec![(DOLPHIN_ISLE, 1)]);
    trim_pier(&mut b, Side::W, 190.0);
    b.south_pier(480.0, Kind::Penteconter, vec![(REED_LANDING, 0)]);
    trim_pier(&mut b, Side::S, 446.0);
    b.room.path_w = 22.0;
    let stair = (576.0, 628.0);
    terrace(&mut b, 504.0, 716.0, 198.0, 32.0, false, stair);
    b.room.paths.push(vec![(480.0, 120.0), (472.0, 214.0), (486.0, 300.0), (478.0, 380.0), (480.0, 452.0)]);
    b.room.paths.push(vec![(180.0, 300.0), (290.0, 302.0), (380.0, 296.0), (486.0, 304.0)]);
    b.room.paths.push(vec![(486.0, 290.0), (550.0, 272.0), (596.0, 252.0), (602.0, 236.0)]);
    b.reserve.push(R::new(450.0, 56.0, 510.0, 500.0));
    b.put_v(Kind::GreekTemple, 600.0, 188.0, 0);
    b.put_v(Kind::Altar, 700.0, 296.0, 0);
    b.put_v(Kind::RoundTemple, 330.0, 236.0, 1);
    b.put_v(Kind::Ruin, 300.0, 392.0, 1);
    b.put_v(Kind::GreekStatue, 560.0, 382.0, 4);
    b.room.ambient.push(Ambient::Dolphins { cx: 480.0, cy: 285.0, rx: 392.0, ry: 218.0, n: 2 });
    b.critter(Species::Goat, 620.0, 400.0, 40.0);
    let isle = R::new(190.0, 140.0, 780.0, 440.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 6, isle, 14.0);
    b.scatter(&[(Kind::OliveTree, 1.0)], 3, isle, 14.0);
    b.scatter(&[(Kind::Rock, 1.0)], 4, isle, 8.0);
    b.done()
}

/// The games field below the Oracle Cliff: a long running track between two pairs of columns, statues of victors, and the
/// philosopher, who teaches only those with a strong body.
pub(super) fn running_field(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(RUNNING_FIELD, "THE RUNNING FIELD", Theme::Greece, 545, ex);
    b.clear_art = true;
    b.room.path_w = 34.0;
    let n = side_exit(&b, Side::N);
    b.room.paths.push(from_gap(&n, (480.0, 300.0)));
    b.room.paths.push(vec![(90.0, 300.0), (480.0, 300.0), (870.0, 300.0)]);
    b.reserve.push(R::new(60.0, 240.0, 900.0, 360.0));
    // the start and finish: a pair of columns each, with a victor's statue beyond
    for x in [112.0, 846.0] {
        b.put(Kind::ForumColumn, x, 225.0);
        b.put(Kind::ForumColumn, x, 385.0);
    }
    b.put(Kind::GreekStatue, 250.0, 190.0);
    b.put(Kind::GreekStatue, 710.0, 190.0);
    b.put(Kind::Amphora, 330.0, 400.0);
    b.put(Kind::Amphora, 346.0, 406.0);
    b.folk(crate::characters::THINKER, 480.0, 190.0);
    b.border(
        &[Side::N, Side::S, Side::W, Side::E],
        &[(Kind::OliveTree, 0.45), (Kind::Cypress, 0.3), (Kind::Bush, 0.25)],
        28.0,
    );
    let land = R::new(44.0, 90.0, 916.0, 500.0);
    b.scatter(&[(Kind::OliveTree, 1.0)], 6, land, 14.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 4, land, 14.0);
    b.scatter(&[(Kind::Rock, 1.0)], 4, land, 8.0);
    b.done()
}
