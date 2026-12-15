use super::*;

/// The trees of the high meadows: blue pines, juniper and larch, with rhododendron and crag rocks between.
/// Low things for an edge that must not hide the ground behind it.
const LOW: [(Kind, f32); 2] = [(Kind::CragRock, 0.55), (Kind::Rhododendron, 0.45)];

const ALPINE: [(Kind, f32); 3] = [(Kind::AlpinePine, 0.55), (Kind::CragRock, 0.3), (Kind::Rhododendron, 0.15)];

/// The trees of the Indian gardens: cypress, mango and the clipped bush.
const GARDEN: [(Kind, f32); 3] = [(Kind::Cypress, 0.45), (Kind::MangoTree, 0.35), (Kind::Bush, 0.2)];

pub(super) fn high_meadows(ex: &[Vec<Exit>]) -> Room {
    // the Flag Pass: a great chorten in the middle of a high saddle, strings of prayer flags across the road, a wheel
    // house and a small temple off the road, a mani wall, a glacial tarn, yaks, and the white range behind
    let mut b = B::new(HIGH_MEADOWS, "THE FLAG PASS", Theme::Himalaya, 707, ex);
    b.clear_art = true;
    b.room.marks.push(Mark::Mountains);
    b.room.extra.push(R::new(0.0, -400.0, AW as f32, 96.0));
    b.room.path_w = 26.0;
    let (w, e, s) = (side_exit(&b, Side::W), side_exit(&b, Side::E), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&w, (200.0, 316.0)));
    b.room.paths.push(vec![(200.0, 316.0), (300.0, 334.0), (400.0, 306.0), (470.0, 292.0)]);
    b.room.paths.push(from_gap(&e, (760.0, 306.0)));
    b.room.paths.push(vec![(760.0, 306.0), (680.0, 286.0), (580.0, 304.0), (470.0, 292.0)]);
    b.room.paths.push(from_gap(&s, (470.0, 430.0)));
    b.room.paths.push(vec![(470.0, 430.0), (452.0, 366.0), (470.0, 292.0)]);
    b.room.paths.push(vec![(470.0, 292.0), (482.0, 276.0)]);
    // the way up to the temple and to the wheel house
    b.room.paths.push(vec![(300.0, 334.0), (296.0, 306.0), (292.0, 286.0)]);
    b.room.paths.push(vec![(580.0, 304.0), (606.0, 284.0), (620.0, 264.0)]);
    b.put_v(Kind::Chorten, 482.0, 252.0, 0);
    b.put_v(Kind::PrayerFlags, 700.0, 160.0, 0);
    b.put_v(Kind::PrayerFlags, 760.0, 410.0, 1);
    b.put_v(Kind::WheelHouse, 620.0, 244.0, 0);
    b.put_v(Kind::Gompa, 290.0, 266.0, 1);
    b.put_v(Kind::ManiRow, 336.0, 452.0, 0);
    b.put_v(Kind::ManiRow, 640.0, 450.0, 2);
    b.put_v(Kind::Chorten, 140.0, 466.0, 2);
    b.room.water.push(Water::Pond { cx: 820.0, cy: 452.0, rx: 100.0, ry: 30.0 });
    for (x, y) in [(350.0, 372.0), (380.0, 412.0), (552.0, 380.0)] {
        b.put(Kind::Yak, x, y);
    }
    b.critter(Species::Goat, 150.0, 410.0, 40.0);
    b.critter(Species::Goat, 580.0, 440.0, 40.0);
    b.border(&[Side::W, Side::E], &ALPINE, 28.0);
    b.border(&[Side::S], &LOW, 28.0);
    let land = R::new(44.0, 110.0, 916.0, 440.0);
    b.scatter(&[(Kind::AlpinePine, 1.0)], 4, land, 14.0);
    b.scatter(&[(Kind::CragRock, 1.0)], 5, land, 8.0);
    b.scatter(&[(Kind::Rhododendron, 1.0)], 5, land, 8.0);
    b.done()
}

pub(super) fn cliff_monastery(ex: &[Vec<Exit>]) -> Room {
    // the Cliff Gompa: a terrace of rock across the north with a stair, the great gompa and a fort tower on top of it,
    // below it the lower meadow with a chorten, a wheel house, a mani wall and the yak herd
    let mut b = B::new(CLIFF_MONASTERY, "THE CLIFF GOMPA", Theme::Himalaya, 727, ex);
    b.clear_art = true;
    b.room.path_w = 26.0;
    let (n, e, s) = (side_exit(&b, Side::N), side_exit(&b, Side::E), side_exit(&b, Side::S));
    terrace(&mut b, 0.0, 960.0, 214.0, 44.0, false, (446.0, 500.0));
    b.room.paths.push(from_gap(&n, (470.0, 150.0)));
    b.room.paths.push(vec![(470.0, 150.0), (474.0, 214.0), (470.0, 262.0), (470.0, 306.0)]);
    b.room.paths.push(vec![(470.0, 150.0), (560.0, 192.0), (640.0, 202.0), (700.0, 202.0)]);
    b.room.paths.push(vec![(470.0, 150.0), (400.0, 182.0), (300.0, 194.0), (196.0, 196.0)]);
    b.room.paths.push(from_gap(&e, (720.0, 336.0)));
    b.room.paths.push(vec![(720.0, 336.0), (620.0, 330.0), (540.0, 322.0), (470.0, 306.0)]);
    b.room.paths.push(from_gap(&s, (470.0, 440.0)));
    b.room.paths.push(vec![(470.0, 440.0), (456.0, 380.0), (470.0, 306.0)]);
    b.put_v(Kind::Gompa, 700.0, 172.0, 0);
    b.put_v(Kind::Gompa, 196.0, 170.0, 2);
    b.put_v(Kind::WheelHouse, 600.0, 302.0, 1);
    b.put_v(Kind::Chorten, 250.0, 330.0, 1);
    b.put_v(Kind::PrayerFlags, 780.0, 440.0, 0);
    b.put_v(Kind::ManiRow, 330.0, 450.0, 1);
    for (x, y) in [(190.0, 396.0), (254.0, 426.0), (320.0, 388.0)] {
        b.put(Kind::Yak, x, y);
    }
    b.critter(Species::Goat, 700.0, 440.0, 40.0);
    b.critter(Species::Goat, 770.0, 420.0, 40.0);
    b.border(&[Side::W, Side::E, Side::N], &ALPINE, 28.0);
    b.border(&[Side::S], &LOW, 28.0);
    let land = R::new(44.0, 270.0, 916.0, 440.0);
    b.scatter(&[(Kind::AlpinePine, 1.0)], 5, land, 14.0);
    b.scatter(&[(Kind::CragRock, 1.0)], 5, land, 8.0);
    b.scatter(&[(Kind::Rhododendron, 1.0)], 5, land, 8.0);
    b.done()
}

pub(super) fn pearl_tomb(ex: &[Vec<Exit>]) -> Room {
    // the Pearl Tomb: a charbagh. A white mausoleum with four minarets above a marble forecourt, a long reflecting canal
    // down the middle with a walk on each side, a red sandstone gate at the south through which the road passes,
    // garden pavilions, a peepal and mangoes, and deer
    let mut b = B::new(PEARL_TOMB, "THE PEARL TOMB", Theme::Lotus, 828, ex);
    b.clear_art = true;
    b.room.path_w = 28.0;
    let (w, e, s) = (side_exit(&b, Side::W), side_exit(&b, Side::E), side_exit(&b, Side::S));
    b.room.water.push(Water::Pond { cx: 480.0, cy: 296.0, rx: 26.0, ry: 40.0 });
    b.room.plazas.push((R::new(300.0, 236.0, 660.0, 262.0), false));
    b.room.paths.push(from_gap(&s, (480.0, 508.0)));
    b.room.paths.push(vec![
        (480.0, 508.0),
        (480.0, 460.0),
        (480.0, 372.0),
        (436.0, 352.0),
        (420.0, 316.0),
        (430.0, 284.0),
        (440.0, 262.0),
    ]);
    b.room.paths.push(vec![(480.0, 372.0), (524.0, 352.0), (540.0, 316.0), (530.0, 284.0), (520.0, 262.0)]);
    b.room.paths.push(from_gap(&w, (300.0, 300.0)));
    b.room.paths.push(vec![(300.0, 300.0), (370.0, 306.0), (430.0, 290.0)]);
    b.room.paths.push(from_gap(&e, (660.0, 300.0)));
    b.room.paths.push(vec![(660.0, 300.0), (590.0, 306.0), (530.0, 290.0)]);
    b.put_v(Kind::Mausoleum, 480.0, 234.0, 0);
    b.put_v(Kind::Darwaza, 480.0, 418.0, 2);
    b.put_v(Kind::Chhatri, 250.0, 392.0, 0);
    b.put_v(Kind::Chhatri, 710.0, 392.0, 0);
    b.put_v(Kind::Chhatri, 220.0, 190.0, 2);
    b.put_v(Kind::Chhatri, 740.0, 190.0, 2);
    b.put_v(Kind::Banyan, 100.0, 440.0, 2);
    b.put_v(Kind::MangoTree, 830.0, 350.0, 0);
    b.put_v(Kind::MangoTree, 800.0, 470.0, 2);
    b.critter(Species::Deer, 250.0, 330.0, 50.0);
    b.critter(Species::Deer, 720.0, 310.0, 50.0);
    b.border(&[Side::N, Side::W, Side::E], &GARDEN, 30.0);
    b.border(&[Side::S], &[(Kind::Bush, 1.0)], 30.0);
    let land = R::new(44.0, 90.0, 916.0, 440.0);
    b.scatter(&[(Kind::Cypress, 1.0)], 6, land, 14.0);
    b.scatter(&[(Kind::Bush, 1.0)], 8, land, 8.0);
    b.done()
}

pub(super) fn stair_ghats(ex: &[Vec<Exit>]) -> Room {
    // the Lamp Temple on the river: a southern gateway and a spired sanctum on the bank, lamp pillars before the gate,
    // a broad flight of river steps with kiosks, a banyan, elephants and the green river along the south
    let mut b = B::new(STAIR_GHATS, "THE LAMP TEMPLE", Theme::Lotus, 838, ex);
    b.clear_art = true;
    b.room.water.push(Water::SouthSea { edge: 118.0 });
    b.room.path_w = 28.0;
    let (n, w) = (side_exit(&b, Side::N), side_exit(&b, Side::W));
    b.room.paths.push(from_gap(&n, (480.0, 250.0)));
    b.room.paths.push(vec![(480.0, 250.0), (486.0, 318.0), (480.0, 380.0)]);
    b.room.paths.push(from_gap(&w, (300.0, 306.0)));
    b.room.paths.push(vec![(300.0, 306.0), (400.0, 322.0), (486.0, 318.0)]);
    b.room.paths.push(vec![(300.0, 306.0), (288.0, 284.0), (284.0, 272.0)]);
    b.room.paths.push(vec![(486.0, 318.0), (600.0, 300.0), (690.0, 284.0), (700.0, 274.0)]);
    b.room.paths.push(vec![(690.0, 284.0), (790.0, 340.0), (800.0, 392.0), (868.0, 398.0)]);
    b.put_v(Kind::Vimana, 270.0, 250.0, 1);
    b.put_v(Kind::Gopura, 700.0, 250.0, 0);
    b.put_v(Kind::Vimana, 870.0, 380.0, 2);
    b.put_v(Kind::LampPillar, 590.0, 262.0, 0);
    b.put_v(Kind::LampPillar, 836.0, 262.0, 0);
    b.put_v(Kind::Ghat, 480.0, 392.0, 0);
    b.put_v(Kind::Chhatri, 300.0, 410.0, 0);
    b.put_v(Kind::Chhatri, 650.0, 396.0, 0);
    b.put_v(Kind::Banyan, 140.0, 190.0, 0);
    b.put_v(Kind::MangoTree, 860.0, 170.0, 2);
    b.put(Kind::Elephant, 350.0, 352.0);
    b.put(Kind::Elephant, 720.0, 360.0);
    b.border(&[Side::N, Side::W], &GARDEN, 30.0);
    b.border(&[Side::E], &[(Kind::Bush, 1.0)], 30.0);
    let land = R::new(44.0, 90.0, 916.0, 400.0);
    b.scatter(&[(Kind::Bush, 1.0)], 8, land, 8.0);
    b.folk(crate::characters::MONK, 400.0, 330.0);
    b.done()
}
