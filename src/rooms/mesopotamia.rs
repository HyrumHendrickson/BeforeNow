use super::*;

/// Low things for a border that must not hide the plain behind it.
const LOW: [(Kind, f32); 2] = [(Kind::Bush, 0.6), (Kind::SandRock, 0.4)];

pub(super) fn glazed_gate(ex: &[Vec<Exit>]) -> Room {
    // the walled city: the glazed gate in its wall, the river and its canals outside, houses and a wind tower within
    let mut b = B::new(GLAZED_GATE, "THE GLAZED GATE", Theme::Mesopotamia, 926, ex);
    b.room.water.push(Water::Pond { cx: 190.0, cy: 130.0, rx: 140.0, ry: 40.0 });
    b.room.path_w = 28.0;
    let (w, s) = (side_exit(&b, Side::W), side_exit(&b, Side::S));
    b.room.paths.push(from_gap(&w, (480.0, 360.0)));
    b.room.paths.push(from_gap(&s, (480.0, 360.0)));
    b.room.paths.push(vec![(480.0, 360.0), (480.0, 300.0), (480.0, 190.0)]);
    b.reserve.push(R::new(440.0, 56.0, 520.0, 500.0));
    b.put_v(Kind::GlazedGate, 480.0, 270.0, 0);
    b.put_v(Kind::BrickWall, 240.0, 270.0, 0);
    b.put_v(Kind::BrickWall, 720.0, 270.0, 1);
    b.put_v(Kind::MudHut, 300.0, 410.0, 0);
    b.put_v(Kind::MudHut, 680.0, 410.0, 1);
    b.put_v(Kind::Badgir, 800.0, 420.0, 0);
    b.put_v(Kind::MudHut, 270.0, 180.0, 2);
    b.put_v(Kind::Badgir, 650.0, 190.0, 1);
    for (x, y) in [(120.0, 330.0), (830.0, 170.0), (620.0, 140.0), (380.0, 150.0)] {
        b.put(Kind::DatePalm, x, y);
    }
    b.put_v(Kind::WingedBull, 420.0, 400.0, 0);
    b.put_v(Kind::WingedBull, 540.0, 400.0, 0);
    b.put(Kind::Amphora, 700.0, 330.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &LOW, 30.0);
    b.folk(crate::characters::RIDER, 380.0, 330.0);
    b.done()
}

pub(super) fn brick_mountain(ex: &[Vec<Exit>]) -> Room {
    // the great ziggurat above the plain, a village of brick, and the river with its well sweeps and reed boats
    let mut b = B::new(BRICK_MOUNTAIN, "THE BRICK MOUNTAIN", Theme::Mesopotamia, 936, ex);
    b.room.water.push(Water::Pond { cx: 640.0, cy: 470.0, rx: 300.0, ry: 70.0 });
    b.room.path_w = 28.0;
    let (n, e) = (side_exit(&b, Side::N), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&n, (480.0, 280.0)));
    b.room.paths.push(from_gap(&e, (480.0, 280.0)));
    b.room.paths.push(vec![(480.0, 280.0), (440.0, 300.0), (400.0, 320.0)]);
    b.reserve.push(R::new(440.0, 56.0, 520.0, 300.0));
    b.put_v(Kind::Ziggurat, 250.0, 330.0, 0);
    b.put_v(Kind::MudHut, 600.0, 200.0, 0);
    b.put_v(Kind::MudHut, 790.0, 370.0, 1);
    b.put_v(Kind::Badgir, 760.0, 170.0, 2);
    b.put_v(Kind::MudHut, 110.0, 450.0, 2);
    for (x, y) in [(580.0, 340.0), (130.0, 160.0), (720.0, 150.0), (400.0, 380.0)] {
        b.put(Kind::DatePalm, x, y);
    }
    b.put_v(Kind::Shaduf, 560.0, 410.0, 0);
    b.put_v(Kind::Shaduf, 780.0, 410.0, 1);
    b.put_v(Kind::ReedBoat, 620.0, 480.0, 1);
    b.put_v(Kind::ReedBoat, 780.0, 490.0, 2);
    b.room.ambient.push(Ambient::Mist);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &LOW, 30.0);
    b.done()
}

pub(super) fn bull_palace(ex: &[Vec<Exit>]) -> Room {
    // the palace on its terrace, its columned hall, and the processional way to the glazed gate between winged bulls
    let mut b = B::new(BULL_PALACE, "THE BULL PALACE", Theme::Mesopotamia, 946, ex);
    b.room.path_w = 30.0;
    let (w, n, e) = (side_exit(&b, Side::W), side_exit(&b, Side::N), side_exit(&b, Side::E));
    b.room.paths.push(from_gap(&w, (480.0, 300.0)));
    b.room.paths.push(from_gap(&n, (480.0, 300.0)));
    b.room.paths.push(from_gap(&e, (480.0, 300.0)));
    let s = side_exit(&b, Side::S);
    b.room.paths.push(from_gap(&s, (480.0, 300.0)));
    b.room.paths.push(vec![(480.0, 300.0), (560.0, 330.0), (700.0, 340.0), (700.0, 440.0)]);
    b.reserve.push(R::new(440.0, 56.0, 520.0, 330.0));
    b.put_v(Kind::Apadana, 250.0, 200.0, 0);
    b.put_v(Kind::GlazedGate, 700.0, 420.0, 2);
    b.put_v(Kind::WingedBull, 640.0, 480.0, 1);
    b.put_v(Kind::WingedBull, 760.0, 480.0, 1);
    b.put_v(Kind::Pavilion, 800.0, 200.0, 0);
    b.put_v(Kind::Badgir, 170.0, 420.0, 1);
    for (x, y) in [(620.0, 180.0), (860.0, 330.0), (330.0, 410.0), (420.0, 460.0)] {
        b.put(Kind::DatePalm, x, y);
    }
    b.border(&[Side::N, Side::S, Side::W, Side::E], &LOW, 30.0);
    b.done()
}

pub(super) fn canal_gardens(ex: &[Vec<Exit>]) -> Room {
    // the walled garden: green terraces of date palms and pomegranates, a pavilion, canals where reed boats drift
    let mut b = B::new(CANAL_GARDENS, "THE CANAL GARDENS", Theme::Mesopotamia, 956, ex);
    b.room.water.push(Water::Pond { cx: 480.0, cy: 440.0, rx: 360.0, ry: 58.0 });
    b.room.water.push(Water::Pond { cx: 200.0, cy: 140.0, rx: 70.0, ry: 50.0 });
    b.room.water.push(Water::Pond { cx: 800.0, cy: 140.0, rx: 70.0, ry: 50.0 });
    b.room.path_w = 26.0;
    let w = side_exit(&b, Side::W);
    b.room.paths.push(from_gap(&w, (480.0, 300.0)));
    b.room.paths.push(vec![(480.0, 300.0), (360.0, 320.0), (290.0, 330.0)]);
    b.room.paths.push(vec![(480.0, 300.0), (600.0, 320.0), (680.0, 330.0)]);
    b.reserve.push(R::new(44.0, 270.0, 520.0, 340.0));
    b.put_v(Kind::Pavilion, 480.0, 190.0, 1);
    for (x, y, k) in [
        (300.0, 150.0, Kind::DatePalm),
        (380.0, 250.0, Kind::Pomegranate),
        (580.0, 250.0, Kind::Pomegranate),
        (720.0, 240.0, Kind::DatePalm),
        (160.0, 250.0, Kind::DatePalm),
        (800.0, 250.0, Kind::DatePalm),
        (400.0, 380.0, Kind::Pomegranate),
        (560.0, 380.0, Kind::Pomegranate),
    ] {
        b.put(k, x, y);
    }
    b.put_v(Kind::ReedBoat, 300.0, 440.0, 0);
    b.put_v(Kind::ReedBoat, 650.0, 450.0, 1);
    b.put_v(Kind::Shaduf, 230.0, 345.0, 2);
    b.put_v(Kind::Shaduf, 730.0, 345.0, 0);
    b.put_v(Kind::WingedBull, 350.0, 130.0, 2);
    b.put_v(Kind::WingedBull, 610.0, 130.0, 2);
    for (x, y) in [(60.0, 400.0), (900.0, 400.0)] {
        b.put(Kind::Reed, x, y);
    }
    b.room.ambient.push(Ambient::Mist);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &LOW, 28.0);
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
        b.room.paths.push(vec![(480.0, 270.0), (480.0, 340.0)]);
    }
    b.reserve.push(R::new(400.0, 44.0, 560.0, 500.0));
    for &y in columns {
        b.put(Kind::ForumColumn, 340.0, y);
        b.put(Kind::ForumColumn, 620.0, y);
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
    keep_hall(&mut b, &[350.0], true, true);
    b.put(Kind::GlazedGate, 480.0, 190.0);
    b.put(Kind::PylonGate, 200.0, 230.0);
    b.put(Kind::PylonGate, 760.0, 230.0);
    b.put(Kind::Bonfire, 420.0, 400.0);
    b.put(Kind::Bonfire, 540.0, 400.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &LOW, 26.0);
    b.done()
}

pub(super) fn barracks_hall(ex: &[Vec<Exit>]) -> Room {
    let mut b = B::new(BARRACKS_HALL, "THE BARRACKS HALL", Theme::Egypt, 986, ex);
    b.clear_art = true;
    keep_hall(&mut b, &[170.0, 320.0, 470.0], false, true);
    b.put(Kind::Amphora, 250.0, 200.0);
    b.put(Kind::Amphora, 720.0, 360.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &LOW, 26.0);
    b.done()
}

pub(super) fn throne_hall(ex: &[Vec<Exit>]) -> Room {
    // the end of the keep: a ziggurat-stepped dais where the warlord sits
    let mut b = B::new(THRONE_HALL, "THE THRONE HALL", Theme::Egypt, 996, ex);
    b.clear_art = true;
    keep_hall(&mut b, &[250.0], true, false);
    b.put(Kind::Ziggurat, 480.0, 470.0);
    b.put(Kind::Bonfire, 410.0, 180.0);
    b.put(Kind::Bonfire, 550.0, 180.0);
    b.border(&[Side::N, Side::S, Side::W, Side::E], &LOW, 26.0);
    b.done()
}
