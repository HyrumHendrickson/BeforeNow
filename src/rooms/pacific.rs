use super::*;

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

/// The land of an isle, where trees and ferns may stand.
fn land() -> R {
    R::new(190.0, 140.0, 780.0, 440.0)
}

/// The west and east piers, the road between them, and the water round an isle.
fn isle(b: &mut B, boat: Kind, id: usize, road: &[(f32, f32)]) {
    b.room.water.push(Water::Island { cx: 480.0, cy: 285.0, rx: 330.0, ry: 172.0 });
    let [west, east] = isle_lanes(id);
    b.west_pier(300.0, boat, west);
    b.east_pier(320.0, boat, east);
    b.room.paths.push(road.to_vec());
    b.reserve.push(R::new(170.0, 280.0, 290.0, 322.0));
    b.reserve.push(R::new(690.0, 296.0, 800.0, 344.0));
    b.room.ambient.push(Ambient::Dolphins { cx: 480.0, cy: 285.0, rx: 352.0, ry: 190.0, n: 2 });
}

pub(super) fn tide_landing(ex: &[Vec<Exit>]) -> Room {
    // Tide Landing: a marae of paved basalt before a carved meeting house, storehouses, posts, and the haka
    let mut b = B::new(TIDE_LANDING, "TIDE LANDING", Theme::Pacific, 846, ex);
    b.room.path_w = 24.0;
    isle(
        &mut b,
        Kind::Waka,
        TIDE_LANDING,
        &[(272.0, 300.0), (380.0, 302.0), (480.0, 306.0), (600.0, 316.0), (690.0, 320.0)],
    );
    b.north_pier(480.0, Kind::Waka, vec![(WHITE_HERON, 0)]);
    b.room.paths.push(vec![(480.0, 306.0), (480.0, 240.0), (480.0, 130.0)]);
    b.put_v(Kind::Wharenui, 620.0, 232.0, 0);
    b.put_v(Kind::Pataka, 280.0, 210.0, 0);
    b.put_v(Kind::CarvedPole, 400.0, 250.0, 0);
    b.put_v(Kind::Fale, 720.0, 400.0, 0);
    // the marae: stamped earth before the meeting house, where the haka is performed
    b.reserve.push(R::new(360.0, 350.0, 610.0, 440.0));
    b.put(Kind::MaraeGround, 480.0, 366.0);
    b.put_v(Kind::CarvedPole, 420.0, 372.0, 1);
    b.put_v(Kind::CarvedPole, 600.0, 380.0, 1);
    b.room.ambient.push(Ambient::Haka { x: 480.0, y: 412.0 });
    b.put_v(Kind::Pohutukawa, 270.0, 400.0, 0);
    b.put_v(Kind::Coconut, 360.0, 180.0, 0);
    b.put_v(Kind::Coconut, 740.0, 220.0, 1);
    b.scatter(&[(Kind::TreeFern, 1.0)], 3, land(), 16.0);
    b.scatter(&[(Kind::Fern, 1.0)], 10, land(), 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 4, land(), 8.0);
    b.folk(crate::characters::DANCER, 500.0, 340.0);
    b.done()
}

pub(super) fn fern_wood(ex: &[Vec<Exit>]) -> Room {
    // the Great Fern Wood: kauri standing like columns over a floor of tree ferns, a lone house in a clearing
    let mut b = B::new(FERN_WOOD, "THE GREAT FERN WOOD", Theme::Pacific, 856, ex);
    b.room.path_w = 22.0;
    isle(
        &mut b,
        Kind::Waka,
        FERN_WOOD,
        &[(272.0, 300.0), (380.0, 300.0), (480.0, 308.0), (600.0, 316.0), (690.0, 320.0)],
    );
    b.north_pier(480.0, Kind::Waka, vec![(WHITE_HERON, 0)]);
    b.room.paths.push(vec![(480.0, 308.0), (480.0, 240.0), (480.0, 130.0)]);
    for (x, y, v) in [(330.0, 430.0, 0), (440.0, 420.0, 1), (600.0, 410.0, 2), (720.0, 400.0, 0), (250.0, 380.0, 1)] {
        b.put_v(Kind::Kauri, x, y, v);
    }
    b.put_v(Kind::Fale, 640.0, 210.0, 1);
    b.put_v(Kind::CarvedPole, 560.0, 270.0, 1);
    b.put_v(Kind::Pohutukawa, 300.0, 200.0, 1);
    b.room.ambient.push(Ambient::Mist);
    b.scatter(&[(Kind::TreeFern, 1.0)], 6, land(), 16.0);
    b.scatter(&[(Kind::Fern, 1.0)], 9, land(), 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 4, land(), 8.0);
    b.done()
}

pub(super) fn steaming_vale(ex: &[Vec<Exit>]) -> Room {
    // the Steaming Vale: three hot pools under their steam, a village of a meeting house, storehouse and palisade
    let mut b = B::new(STEAMING_VALE, "THE STEAMING VALE", Theme::Pacific, 866, ex);
    b.room.path_w = 22.0;
    isle(
        &mut b,
        Kind::Waka,
        STEAMING_VALE,
        &[(272.0, 300.0), (380.0, 300.0), (480.0, 306.0), (580.0, 312.0), (690.0, 320.0)],
    );
    for (cx, cy, rx, ry) in [(610.0, 205.0, 66.0, 34.0), (680.0, 390.0, 56.0, 30.0), (540.0, 400.0, 40.0, 24.0)] {
        b.room.marks.push(Mark::Pool { cx, cy, rx, ry });
        b.room.extra.push(R::new(cx - rx * 0.9, cy - ry * 0.9, cx + rx * 0.9, cy + ry * 0.9));
        b.room.ambient.push(Ambient::Steam { x: cx, y: cy - 4.0 });
    }
    b.put_v(Kind::Wharenui, 340.0, 232.0, 1);
    b.put_v(Kind::Pataka, 240.0, 400.0, 1);
    b.put_v(Kind::CarvedPole, 215.0, 285.0, 0);
    b.put_v(Kind::Palisade, 390.0, 410.0, 1);
    b.put_v(Kind::TreeFern, 230.0, 190.0, 0);
    b.put_v(Kind::TreeFern, 470.0, 170.0, 2);
    b.scatter(&[(Kind::TreeFern, 1.0)], 3, land(), 16.0);
    b.scatter(&[(Kind::Fern, 1.0)], 10, land(), 4.0);
    b.scatter(&[(Kind::Rock, 1.0)], 1, land(), 8.0);
    b.done()
}

pub(super) fn stone_gate_isle(ex: &[Vec<Exit>]) -> Room {
    // the Stone Gate Isle: the great trilithon over the road, coconut palms, and a reef of fish in the lagoon
    let mut b = B::new(STONE_GATE_ISLE, "THE STONE GATE ISLE", Theme::Lagoon, 876, ex);
    b.room.marks.push(Mark::Reef);
    b.room.path_w = 22.0;
    isle(
        &mut b,
        Kind::Outrigger,
        STONE_GATE_ISLE,
        &[(272.0, 300.0), (380.0, 300.0), (480.0, 306.0), (600.0, 314.0), (690.0, 320.0)],
    );
    b.put_v(Kind::StoneGate, 480.0, 250.0, 0);
    for (x, y, v) in [(280.0, 200.0, 0), (700.0, 200.0, 1), (740.0, 380.0, 2), (330.0, 410.0, 1)] {
        b.put_v(Kind::Coconut, x, y, v);
    }
    b.put_v(Kind::Fale, 560.0, 410.0, 2);
    b.put_v(Kind::Pohutukawa, 220.0, 360.0, 2);
    b.put(Kind::Rock, 400.0, 350.0);
    b.room.ambient.push(Ambient::School { cx: 480.0, cy: 285.0, rx: 352.0, ry: 190.0, n: 12 });
    let isle = R::new(190.0, 150.0, 780.0, 430.0);
    b.scatter(&[(Kind::Fern, 1.0)], 8, isle, 4.0);
    b.scatter(&[(Kind::Bush, 1.0)], 4, isle, 8.0);
    b.done()
}

pub(super) fn watchers_isle(ex: &[Vec<Exit>]) -> Room {
    // the Watchers Isle: a bare, grassy island; the great platform faces inland, unfinished heads stand where the quarry was
    let mut b = B::new(WATCHERS_ISLE, "THE WATCHERS ISLE", Theme::Pacific, 886, ex);
    b.room.path_w = 22.0;
    isle(
        &mut b,
        Kind::Outrigger,
        WATCHERS_ISLE,
        &[(272.0, 300.0), (380.0, 302.0), (480.0, 306.0), (600.0, 314.0), (690.0, 320.0)],
    );
    b.put_v(Kind::MoaiRow, 480.0, 262.0, 1);
    for (x, y, v) in [
        (260.0, 380.0, 0),
        (330.0, 420.0, 2),
        (620.0, 400.0, 1),
        (690.0, 400.0, 0),
        (250.0, 190.0, 2),
        (720.0, 190.0, 1),
    ] {
        b.put_v(Kind::Moai, x, y, v);
    }
    b.put_v(Kind::Fale, 480.0, 410.0, 0);
    b.scatter(&[(Kind::Bush, 1.0)], 6, land(), 8.0);
    b.scatter(&[(Kind::Fern, 1.0)], 8, land(), 4.0);
    b.scatter(&[(Kind::Rock, 1.0)], 2, land(), 8.0);
    b.done()
}
