use super::*;

pub(super) fn deep_wood(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(DEEP_WOOD, "THE DEEP WOOD", Theme::Forest, 101, ex);
    b.clear_art = true;
    b.room.water.push(Water::Sea { edge: 150.0 });
    b.west_pier(310.0, Kind::Currach, vec![(GIANTS_RING, 0)]);
    b.room.path_w = 30.0;
    let c = (480.0, 280.0);
    // three tracks wander in to a worn crossing; none of them runs straight
    b.room.paths.push(vec![(480.0, 10.0), (492.0, 70.0), (466.0, 124.0), (488.0, 182.0), (470.0, 236.0), c]);
    b.room.paths.push(vec![
        (950.0, 270.0),
        (884.0, 258.0),
        (806.0, 284.0),
        (728.0, 266.0),
        (648.0, 292.0),
        (566.0, 270.0),
        c,
    ]);
    b.room.paths.push(vec![c, (424.0, 300.0), (356.0, 288.0), (304.0, 308.0), (272.0, 310.0)]);
    b.room.plazas.push((R::new(c.0 - 40.0, c.1 - 24.0, c.0 + 40.0, c.1 + 24.0), true));
    // a waymarker where the tracks meet
    b.put_v(Kind::StandingStone, 538.0, 252.0, 0);
    b.critter(Species::Deer, 700.0, 400.0, 70.0);
    b.critter(Species::Deer, 740.0, 420.0, 70.0);
    b.critter(Species::Hare, 360.0, 200.0, 50.0);
    b.critter(Species::Hare, 620.0, 130.0, 50.0);
    b.critter(Species::Bear, 820.0, 150.0, 60.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::ForestTree, 0.86), (Kind::Bush, 0.14)], 23.0);
    let wood = R::new(236.0, 56.0, 916.0, 500.0);
    b.scatter(&[(Kind::ForestTree, 1.0)], 30, wood, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 16, wood, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 8, wood, 8.0);
    b.scatter(&[(Kind::Fern, 1.0)], 36, wood, 0.0);
    b.done()
}

pub(super) fn mistletoe_grove(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(MISTLETOE_GROVE, "MISTLETOE GROVE", Theme::Forest, 111, ex);
    b.clear_art = true;
    b.room.path_w = 28.0;
    let c = (480.0, 298.0);
    // three tracks wander in and stop at the openings of the stone circle
    b.room.paths.push(vec![
        (480.0, 10.0),
        (466.0, 62.0),
        (494.0, 112.0),
        (474.0, 168.0),
        (486.0, 214.0),
        (480.0, 252.0),
    ]);
    b.room.paths.push(vec![
        (10.0, 270.0),
        (68.0, 258.0),
        (132.0, 284.0),
        (204.0, 268.0),
        (276.0, 288.0),
        (340.0, 276.0),
        (392.0, 298.0),
    ]);
    b.room.paths.push(vec![(480.0, 530.0), (494.0, 484.0), (468.0, 436.0), (488.0, 394.0), (480.0, 350.0)]);
    // the floor of the circle is bare worn stone
    b.room.plazas.push((R::new(c.0 - 56.0, c.1 - 30.0, c.0 + 56.0, c.1 + 30.0), true));
    b.reserve.push(R::new(380.0, 230.0, 580.0, 366.0));
    // an old druid stands at the heart, ringed by standing stones with the ways in left open
    b.npc(c.0, c.1 + 10.0);
    for (k, deg) in [30.0f32, 135.0, 225.0, 330.0].iter().enumerate() {
        let a = deg.to_radians();
        b.put_v(Kind::StandingStone, c.0 + a.cos() * 98.0, c.1 + 8.0 + a.sin() * 56.0, k as u32);
    }
    b.critter(Species::Deer, 330.0, 400.0, 60.0);
    b.critter(Species::Hare, 660.0, 380.0, 50.0);
    b.critter(Species::Bear, 150.0, 140.0, 50.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::ForestTree, 0.86), (Kind::Bush, 0.14)], 23.0);
    b.scatter(&[(Kind::ForestTree, 1.0)], 14, WALK, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 14, WALK, 8.0);
    b.scatter(&[(Kind::Fern, 1.0)], 40, WALK, 0.0);
    b.scatter(&[(Kind::Rock, 1.0)], 5, WALK, 8.0);
    b.done()
}

pub(super) fn hillfort(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(HILLFORT, "HILLFORT OF THE CHALK HORSE", Theme::Downs, 121, ex);
    b.clear_art = true;
    b.room.path_w = 26.0;
    // one track winds from the north gate through both ramparts to the south gate
    b.room.paths.push(vec![
        (480.0, 10.0),
        (490.0, 66.0),
        (472.0, 118.0),
        (484.0, 164.0),
        (468.0, 214.0),
        (484.0, 262.0),
        (470.0, 312.0),
        (486.0, 366.0),
        (476.0, 418.0),
        (488.0, 462.0),
        (480.0, 530.0),
    ]);
    // two ringed ramparts with a ditch between, open where the track crosses them
    b.room.marks.push(Mark::Rampart { cx: 480.0, cy: 290.0, rx: 330.0, ry: 168.0, gap: 46.0 });
    b.room.marks.push(Mark::Rampart { cx: 480.0, cy: 290.0, rx: 262.0, ry: 128.0, gap: 46.0 });
    b.room.marks.push(Mark::ChalkHorse { x: 150.0, y: 104.0, s: 1.0 });
    // keep the whole figure clear of trees and bushes
    b.reserve.push(R::new(60.0, 52.0, 245.0, 142.0));
    b.reserve.push(R::new(420.0, 56.0, 540.0, 130.0));
    // the village inside the inner ring: four houses facing a fire, each with something against its wall
    b.put_v(Kind::Roundhouse, 330.0, 250.0, 0);
    b.put_v(Kind::Roundhouse, 392.0, 352.0, 1);
    b.put_v(Kind::Roundhouse, 600.0, 238.0, 2);
    b.put_v(Kind::Roundhouse, 650.0, 340.0, 3);
    b.put(Kind::Bonfire, 546.0, 306.0);
    b.put(Kind::Barrel, 590.0, 392.0);
    for (x, y) in [(800.0, 400.0), (846.0, 420.0), (170.0, 400.0)] {
        b.critter(Species::Sheep, x, y, 50.0);
    }
    b.critter(Species::Hare, 220.0, 240.0, 50.0);
    b.critter(Species::Bear, 130.0, 470.0, 40.0);
    // gate stones beside the outer gap
    b.put_v(Kind::StandingStone, 434.0, 132.0, 0);
    b.put_v(Kind::StandingStone, 530.0, 132.0, 2);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &[(Kind::ForestTree, 0.78), (Kind::Bush, 0.22)], 25.0);
    let out = R::new(60.0, 60.0, 900.0, 490.0);
    b.scatter(&[(Kind::ForestTree, 1.0)], 8, out, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 12, out, 8.0);
    b.scatter(&[(Kind::Rock, 1.0)], 6, out, 8.0);
    b.done()
}

pub(super) fn giants_ring(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(GIANTS_RING, "THE RING OF GIANTS", Theme::Downs, 131, ex);
    b.clear_art = true;
    b.room.water.push(Water::Island { cx: 480.0, cy: 285.0, rx: 340.0, ry: 215.0 });
    b.east_pier(300.0, Kind::Currach, vec![(DEEP_WOOD, 0), (GALE_HARBOR, 0)]);
    b.room.path_w = 22.0;
    let c = (470.0, 290.0);
    // a winding way from the landing up to the opening of the ring
    b.room.paths.push(vec![
        (720.0, 300.0),
        (684.0, 288.0),
        (640.0, 306.0),
        (596.0, 292.0),
        (552.0, 302.0),
        (516.0, 296.0),
    ]);
    // the great ring: twelve places evenly round the island's heart, a gateway of paired uprights at every third and a
    // single stone between, open towards the landing. One gateway leans and one has fallen, so it looks as old as it is.
    let mut gate = 0;
    for k in 0..12 {
        let a = (k as f32 / 12.0 * 360.0 + 15.0).to_radians();
        if a.cos() > 0.6 {
            continue;
        }
        let (x, y) = (c.0 + a.cos() * 236.0, c.1 + 14.0 + a.sin() * 116.0);
        if k % 3 == 0 {
            let v = match gate {
                1 => 1,
                3 => 2,
                _ => 0,
            };
            gate += 1;
            b.put_v(Kind::Trilithon, x, y, v);
        } else {
            b.put_v(Kind::StandingStone, x, y, k as u32);
        }
    }
    // the altar stone alone in the middle
    // (the sword in the stone is drawn on top of it while it is still there: see `sticks::draw_stone_sword`)
    b.put_v(Kind::StandingStone, c.0, c.1 + 14.0, 2);
    // a barrow on the north-east rise, and a few fallen and outlying stones
    b.put(Kind::Barrow, 718.0, 200.0);
    for (x, y) in [(210.0, 250.0), (236.0, 372.0), (420.0, 468.0), (556.0, 450.0), (440.0, 150.0)] {
        b.critter(Species::Sheep, x, y, 26.0);
    }
    b.border(&[Side::N, Side::S, Side::E], &[(Kind::Bush, 1.0)], 40.0);
    let isle = R::new(190.0, 130.0, 830.0, 440.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, isle, 10.0);
    b.done()
}
