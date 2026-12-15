use super::*;

/// The mix of trees at the edge of the Rimelands: spruce and pine on the heights, birch in the lee, a boulder now and then.
pub(super) const NORTH_WOOD: [(Kind, f32); 4] =
    [(Kind::Spruce, 0.42), (Kind::Pine, 0.26), (Kind::Birch, 0.2), (Kind::Bush, 0.12)];

pub(super) fn gale_harbor(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(GALE_HARBOR, "GALE HARBOR", Theme::Viking, 202, ex);
    b.clear_art = true;
    b.room.water.push(Water::Sea { edge: 214.0 });
    b.west_pier(300.0, Kind::Longboat, vec![(GIANTS_RING, 0), (JUNGLE_SHORE, 0), (GREAT_LAKES, 0)]);
    b.room.path_w = 26.0;
    let s = side_exit(&b, Side::S);
    // the shore road: in from the east, winding past the hall, down to the pier
    b.room.paths.push(vec![
        (950.0, 272.0),
        (880.0, 292.0),
        (800.0, 284.0),
        (720.0, 306.0),
        (640.0, 296.0),
        (560.0, 312.0),
        (470.0, 298.0),
        (380.0, 308.0),
        (320.0, 298.0),
        (272.0, 300.0),
    ]);
    b.room.paths.push(from_gap(&s, (560.0, 312.0)));
    // the chieftain's hall above the road and a farm hall below it
    b.put_v(Kind::Longhouse, 690.0, 196.0, 0);
    b.put_v(Kind::Longhouse, 790.0, 424.0, 4 + 3);
    // boat sheds on the shingle, their mouths to the sea
    b.put_v(Kind::Naust, 330.0, 196.0, 0);
    b.put_v(Kind::Naust, 436.0, 176.0, 4);
    // stockfish drying in the wind off the water, and a mooring-side heap of barrels and creels
    b.put_v(Kind::FishRack, 338.0, 424.0, 1);
    for (x, y) in [(292.0, 338.0), (322.0, 346.0)] {
        b.put(Kind::Barrel, x, y);
    }
    b.put_v(Kind::Runestone, 548.0, 214.0, 0);
    b.put(Kind::Bonfire, 610.0, 360.0);
    b.critter(Species::Sheep, 560.0, 410.0, 40.0);
    // a Viking waits by the hall
    b.folk(0, 470.0, 330.0);
    b.critter(Species::Goat, 690.0, 372.0, 40.0);
    b.border(&[Side::N, Side::S, Side::E], &NORTH_WOOD, 34.0);
    let land = R::new(250.0, 56.0, 916.0, 500.0);
    b.scatter(&[(Kind::Spruce, 0.4), (Kind::Pine, 0.35), (Kind::Birch, 0.25)], 5, land, 14.0);
    b.scatter(&[(Kind::Rock, 0.7), (Kind::Boulder, 0.3)], 3, land, 8.0);
    b.scatter(&[(Kind::Bush, 1.0)], 3, land, 8.0);
    b.done()
}

pub(super) fn mead_hall(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(MEAD_HALL, "THE MEAD HALL", Theme::Viking, 212, ex);
    b.clear_art = true;
    b.room.path_w = 28.0;
    let c = (490.0, 350.0);
    let (w, s) = (side_exit(&b, Side::W), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&w, c));
    b.room.paths.push(from_gap(&s, c));
    b.room.paths.push(vec![c, (496.0, 290.0), (492.0, 250.0), (500.0, 214.0)]);
    // the great hall at the head of the court, a lesser hall to each side
    b.put_v(Kind::Longhouse, 500.0, 190.0, 0);
    b.put_v(Kind::Longhouse, 170.0, 200.0, 1);
    b.put_v(Kind::Longhouse, 812.0, 224.0, 3 + 4);
    // the long tables set out for the feast, and the fire between them
    b.put_v(Kind::FeastTable, 330.0, 280.0, 0);
    b.put_v(Kind::FeastTable, 650.0, 280.0, 1);
    b.put(Kind::Bonfire, 584.0, c.1 - 16.0);
    b.put_v(Kind::Runestone, 330.0, 190.0, 1);
    b.put_v(Kind::Runestone, 672.0, 192.0, 2);
    b.put(Kind::Barrel, 790.0, 410.0);
    b.critter(Species::Sheep, 780.0, 480.0, 30.0);
    b.critter(Species::Horse, 250.0, 430.0, 60.0);
    // the one room of the northern lights: its north edge is open sky over a far ridge, not a wall of trees, and
    // there is no road north, so the sky is closed all the way across
    b.room.ambient.push(Ambient::Aurora);
    b.room.extra.push(R::new(-400.0, -400.0, AW as f32 + 400.0, crate::ambient::SKY + 8.0));
    b.border(&[Side::S, Side::W, Side::E], &NORTH_WOOD, 34.0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, R::new(60.0, 104.0, 900.0, 130.0), 8.0);
    b.scatter(&[(Kind::Spruce, 0.4), (Kind::Pine, 0.3), (Kind::Birch, 0.3)], 4, WALK, 14.0);
    b.scatter(&[(Kind::Rock, 0.7), (Kind::Boulder, 0.3)], 2, WALK, 8.0);
    b.scatter(&[(Kind::Bush, 1.0)], 3, WALK, 8.0);
    // trees may stand in front of the sky, but no bush, stone or house may be half hidden by it
    b.room
        .props
        .retain(|p| props::has_canopy(p.kind) || p.y - props::sprite(p.kind, p.v).oy as f32 >= crate::ambient::SKY);
    b.done()
}

pub(super) fn rune_ridge(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(RUNE_RIDGE, "RUNE RIDGE", Theme::Viking, 222, ex);
    b.clear_art = true;
    b.room.path_w = 26.0;
    let c = (480.0, 310.0);
    for (side, bend) in [(Side::N, 1.0f32), (Side::W, -1.0), (Side::S, 1.0)] {
        let e = side_exit(&b, side);
        let mut p = from_gap(&e, c);
        // a bend in the middle of every road, so none runs ruler-straight
        if p.len() >= 3 {
            let m = p.len() / 2;
            p[m].0 += 10.0 * bend;
            p[m].1 += 8.0 * bend;
        }
        b.room.paths.push(p);
    }
    b.reserve.push(R::new(380.0, 230.0, 590.0, 400.0));
    // a stone ship: boulders set out in the outline of a hull, tall stones at the stem and stern
    let (sx, sy) = (710.0, 214.0);
    for k in 0..18 {
        let t = k as f32 / 18.0 * std::f32::consts::TAU;
        let (dx, dy) = (t.cos() * 90.0, t.sin() * 28.0 * (1.0 - 0.3 * t.cos().max(0.0)));
        if [1, 2, 3, 7, 8, 10, 11, 16, 17].contains(&k) {
            continue;
        }
        let end = k == 0 || k == 9;
        b.put_v(if end { Kind::StandingStone } else { Kind::Rock }, sx + dx, sy + dy, if end { 1 } else { 0 });
    }
    // the runestones that line the way up to the ridge
    for (x, y, v) in [(330.0, 190.0, 0), (630.0, 420.0, 2), (800.0, 380.0, 3)] {
        b.put_v(Kind::Runestone, x, y, v);
    }
    // the ship burial, its prow breaking out of the mound
    b.put_v(Kind::ShipMound, 190.0, 220.0, 1);
    b.critter(Species::Goat, 520.0, 130.0, 50.0);
    b.critter(Species::Goat, 300.0, 460.0, 50.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &NORTH_WOOD, 34.0);
    b.scatter(&[(Kind::Spruce, 0.5), (Kind::Pine, 0.3), (Kind::Birch, 0.2)], 3, WALK, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 2, WALK, 8.0);
    b.done()
}

pub(super) fn ember_forge(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(EMBER_FORGE, "THE EMBER FORGE", Theme::Viking, 232, ex);
    b.clear_art = true;
    b.room.path_w = 28.0;
    let c = (480.0, 316.0);
    for (side, bend) in [(Side::N, 1.0f32), (Side::E, -1.0), (Side::S, 1.0)] {
        let e = side_exit(&b, side);
        let mut p = from_gap(&e, c);
        if p.len() >= 3 {
            let m = p.len() / 2;
            p[m].0 += 8.0 * bend;
            p[m].1 += 6.0 * bend;
        }
        b.room.paths.push(p);
    }
    b.reserve.push(R::new(420.0, 240.0, 570.0, 400.0));
    // the smith's open shed, and the shipwright's slip beside the yard
    b.put_v(Kind::Smithy, 270.0, 226.0, 0);
    b.put_v(Kind::HullOnSlip, 716.0, 410.0, 1);
    b.put_v(Kind::Longhouse, 760.0, 194.0, 1 + 4);
    // charcoal burners' clamps in the wood behind
    b.put_v(Kind::Charcoal, 150.0, 400.0, 0);
    b.put_v(Kind::Charcoal, 262.0, 416.0, 1);
    for (x, y) in [(364.0, 262.0), (640.0, 250.0)] {
        b.put(Kind::Barrel, x, y);
    }
    b.put(Kind::Bonfire, 370.0, 366.0);
    b.critter(Species::Horse, 600.0, 470.0, 50.0);
    b.critter(Species::Goat, 170.0, 280.0, 40.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &NORTH_WOOD, 34.0);
    b.scatter(&[(Kind::Spruce, 0.5), (Kind::Pine, 0.3), (Kind::Birch, 0.2)], 4, WALK, 14.0);
    b.scatter(&[(Kind::Rock, 0.6), (Kind::Boulder, 0.4)], 3, WALK, 8.0);
    b.scatter(&[(Kind::Bush, 1.0)], 2, WALK, 8.0);
    b.done()
}
