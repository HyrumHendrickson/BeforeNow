use super::*;
use crate::canvas::Cv;
use macroquad::prelude::vec2;
use std::collections::{HashSet, VecDeque};

#[test]
fn exits_lead_back_where_they_came_from() {
    let rooms = build();
    assert_eq!(rooms.len(), ROOM_COUNT);
    for r in &rooms {
        assert!(!r.exits.is_empty() || !r.docks.is_empty(), "{} cannot be left", r.name);
        for (i, e) in r.exits.iter().enumerate() {
            let t = &rooms[e.to];
            let back = &t.exits[e.to_exit];
            assert_eq!((back.to, back.to_exit), (r.id, i), "{} exit {i} is not reciprocal", r.name);
            assert_eq!(back.side, e.side.opposite(), "{} exit {i} sides do not face", r.name);
        }
    }
}

/// Every place the hero can start from in a room: each entrance and each dock.
fn starts(r: &Room) -> Vec<macroquad::prelude::Vec2> {
    let mut v: Vec<_> = (0..r.exits.len()).map(|i| r.arrival(i).0).collect();
    v.extend(r.docks.iter().map(|d| vec2(d.stand.0, d.stand.1)));
    v
}

fn flood(r: &Room, start: macroquad::prelude::Vec2, step: f32) -> HashSet<(i32, i32)> {
    let key = |p: macroquad::prelude::Vec2| ((p.x / step) as i32, (p.y / step) as i32);
    let mut seen = HashSet::new();
    let mut q = VecDeque::new();
    seen.insert(key(start));
    q.push_back(start);
    while let Some(p) = q.pop_front() {
        for d in [vec2(step, 0.0), vec2(-step, 0.0), vec2(0.0, step), vec2(0.0, -step)] {
            let n = p + d;
            if n.x < 0.0 || n.y < 0.0 || n.x > AW as f32 || n.y > AH as f32 {
                continue;
            }
            if !r.blocked(n) && seen.insert(key(n)) {
                q.push_back(n);
            }
        }
    }
    seen
}

#[test]
fn every_exit_can_be_reached_from_every_arrival() {
    let rooms = build();
    for r in &rooms {
        let step = 4.0;
        let key = |p: macroquad::prelude::Vec2| ((p.x / step) as i32, (p.y / step) as i32);
        let points = starts(r);
        for (i, &start) in points.iter().enumerate() {
            assert!(!r.blocked(start), "{}: start {i} is inside something", r.name);
            let seen = flood(r, start, step);
            for (j, &goal) in points.iter().enumerate() {
                assert!(seen.contains(&key(goal)), "{}: cannot walk from start {i} to start {j}", r.name);
            }
            for (j, e) in r.exits.iter().enumerate() {
                // and out through the gap itself
                let mid = (e.lo + e.hi) / 2.0;
                let out = match e.side {
                    Side::N => vec2(mid, 2.0),
                    Side::S => vec2(mid, AH as f32 - 1.0),
                    Side::W => vec2(2.0, mid),
                    Side::E => vec2(AW as f32 - 2.0, mid),
                };
                assert!(seen.contains(&key(out)), "{}: the gap of exit {j} cannot be reached", r.name);
                assert_eq!(r.exit_at(out * 2.0), Some(j));
            }
        }
    }
}

#[test]
fn most_of_each_room_is_open_and_connected() {
    for r in &build() {
        let step = 6.0;
        let start = starts(r)[0];
        let key = |p: macroquad::prelude::Vec2| ((p.x / step) as i32, (p.y / step) as i32);
        let seen = flood(r, start, step);
        let mut free = 0;
        let mut cut_off = 0;
        let mut y = BAND_N + 4.0;
        while y < AH as f32 - BAND_S {
            let mut x = BAND_W + 4.0;
            while x < AW as f32 - BAND_E {
                if !r.blocked(vec2(x, y)) {
                    free += 1;
                    if !seen.contains(&key(vec2(x, y))) {
                        cut_off += 1;
                    }
                }
                x += step;
            }
            y += step;
        }
        assert!(free > 1500, "{} is too cramped ({free})", r.name);
        assert!(cut_off * 20 < free, "{}: {cut_off} of {free} free spots are walled off", r.name);
    }
}

#[test]
fn docks_lead_somewhere_and_back() {
    let rooms = build();
    for r in &rooms {
        for (i, d) in r.docks.iter().enumerate() {
            assert!(!d.to.is_empty(), "{} dock {i} goes nowhere", r.name);
            for &(room, dock) in &d.to {
                assert!(rooms[room].docks.len() > dock, "{} dock {i} leads to a missing dock", r.name);
            }
            assert!((d.out.0 * d.out.0 + d.out.1 * d.out.1 - 1.0).abs() < 1e-3);
        }
    }
    // every room can be reached on foot or by boat from the start
    let mut seen = vec![false; rooms.len()];
    let mut q = VecDeque::from([FOREST]);
    seen[FOREST] = true;
    while let Some(i) = q.pop_front() {
        let next =
            rooms[i].exits.iter().map(|e| e.to).chain(rooms[i].docks.iter().flat_map(|d| d.to.iter().map(|t| t.0)));
        for n in next.collect::<Vec<_>>() {
            if !seen[n] {
                seen[n] = true;
                q.push_back(n);
            }
        }
    }
    assert!(seen.iter().all(|&s| s), "unreachable rooms: {:?}", seen);
}

#[test]
fn links_agree_with_the_world_map() {
    use crate::worldmap::POS;
    for &(a, side, b) in LINKS {
        let (pa, pb) = (POS[a], POS[b]);
        let (dx, dy) = (pb.0 - pa.0, pb.1 - pa.1);
        let ok = match side {
            Side::E => dy == 0 && dx > 0,
            Side::W => dy == 0 && dx < 0,
            Side::S => dx == 0 && dy > 0,
            Side::N => dx == 0 && dy < 0,
        };
        assert!(ok, "link {a} -> {b} leaves by {side:?} but the map puts them at {pa:?} and {pb:?}");
        // nothing may sit between two linked rooms on the map
        let steps = dx.abs().max(dy.abs());
        for k in 1..steps {
            let cell = (pa.0 + dx.signum() * k, pa.1 + dy.signum() * k);
            assert!(!POS.contains(&cell), "link {a} -> {b} passes through the room at {cell:?}");
        }
    }
}

#[test]
fn every_arrival_is_clear_and_does_not_bounce_back() {
    let rooms = build();
    for r in &rooms {
        for (i, e) in r.exits.iter().enumerate() {
            let (p, _) = r.arrival(i);
            assert!(!r.blocked(p), "{}: arrival through exit {i} is blocked", r.name);
            assert_eq!(r.exit_at(p * 2.0), None, "{}: arrival through exit {i} would leave again at once", r.name);
            // the gap on this side must be where the other room's gap is, so the hero comes out in line
            let back = &rooms[e.to].exits[e.to_exit];
            assert_eq!((e.lo, e.hi), (back.lo, back.hi), "{} exit {i} gaps are not aligned", r.name);
        }
        for (i, d) in r.docks.iter().enumerate() {
            let p = vec2(d.stand.0, d.stand.1);
            assert_eq!(r.exit_at(p * 2.0), None, "{}: dock {i} stands in an exit", r.name);
        }
    }
}

#[test]
fn boat_trips_can_be_made_both_ways() {
    let rooms = build();
    for r in &rooms {
        for (i, d) in r.docks.iter().enumerate() {
            for &(room, dock) in &d.to {
                let back = &rooms[room].docks[dock];
                assert!(
                    back.to.iter().any(|t| t.0 == r.id),
                    "{} dock {i} sails to {} but there is no way back by boat",
                    r.name,
                    rooms[room].name
                );
            }
        }
    }
}

#[test]
fn the_coral_reef_is_reached_only_from_inside_its_cluster() {
    let rooms = build();
    let reef = &rooms[CORAL_REEF];
    assert!(reef.exits.is_empty(), "the reef must have no walking exits");
    let mut entrances = 0;
    for r in &rooms {
        let by_foot = r.exits.iter().any(|e| e.to == CORAL_REEF);
        let by_boat = r.docks.iter().any(|d| d.to.iter().any(|t| t.0 == CORAL_REEF));
        if by_foot || by_boat {
            entrances += 1;
            assert_eq!(cluster(r.id), cluster(CORAL_REEF), "{} leads to the reef from outside its cluster", r.name);
        }
    }
    assert!(entrances >= 1, "nothing leads to the reef");
    // the Southern Reach can be walked to only from the Vermilion Palace (where its elder teaches sailing), and is entered
    // by sea only at Red Plains and Shell Beach
    for r in &rooms {
        if cluster(r.id) == cluster(SHELL_BEACH) || r.id == VERMILION_PALACE {
            continue;
        }
        assert!(
            r.exits.iter().all(|e| cluster(e.to) != cluster(SHELL_BEACH)),
            "{} has a walking exit into the Southern Reach",
            r.name
        );
        for d in &r.docks {
            assert!(
                d.to.iter().all(|t| cluster(t.0) != cluster(SHELL_BEACH) || t.0 == SHELL_BEACH || t.0 == RED_PLAINS),
                "{} sails into the Southern Reach anywhere but Shell Beach and Red Plains",
                r.name
            );
        }
    }
    assert!(rooms[MIST_RIVER].docks.iter().any(|d| d.to.iter().any(|t| t.0 == RED_PLAINS)));
}

#[test]
fn the_long_cloud_isles_are_all_islands_with_busy_docks() {
    let rooms = build();
    for r in &rooms[TIDE_LANDING..=WATCHERS_ISLE] {
        assert!(r.exits.is_empty(), "{} must have no walking exits", r.name);
        assert!(r.docks.len() >= 2, "{} should have piers on at least two sides", r.name);
        let total: usize = r.docks.iter().map(|d| d.to.len()).sum();
        assert!(total >= 4, "{} offers only {total} sea routes", r.name);
        for d in r.docks.iter().take(2) {
            assert!(d.to.len() >= 2, "{} has a pier with fewer than two destinations", r.name);
        }
    }
}

/// Where a docked room lies on the overview map (east is +x, south is +y).
fn geo(id: usize) -> Option<(f32, f32)> {
    Some(match id {
        GIANTS_RING => (0.5, 1.0),
        GALE_HARBOR => (2.0, 0.0),
        JUNGLE_SHORE => (0.0, 2.0),
        GREAT_LAKES => (0.2, -0.6),
        LANTERN_HARBOR => (1.0, 2.0),
        WHITEWASH_HARBOR => (2.0, 2.0),
        DOLPHIN_ISLE => (1.2, 2.55),
        SHRINE_ISLE => (1.8, 2.55),
        REED_LANDING => (1.6, 3.0),
        MIST_RIVER => (4.0, 2.0),
        SUNRISE_COVE => (5.0, 2.0),
        WHITE_HERON => (5.0, 2.3),
        RED_PLAINS => (4.0, 3.0),
        SHELL_BEACH => (4.4, 3.4),
        TIDE_LANDING => (5.5, 3.0),
        FERN_WOOD => (5.2, 3.2),
        _ => return None,
    })
}

fn toward(from: (f32, f32), to: (f32, f32)) -> (f32, f32) {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    if dx.abs() >= dy.abs() { (dx.signum(), 0.0) } else { (0.0, dy.signum()) }
}

#[test]
fn every_pier_faces_the_way_the_boat_goes() {
    let rooms = build();
    for r in &rooms {
        for (i, d) in r.docks.iter().enumerate() {
            for &(to, at) in &d.to {
                if cluster(r.id) == cluster(to) {
                    continue;
                }
                let (a, b) = (geo(r.id).expect("geo"), geo(to).expect("geo"));
                assert_eq!(d.out, toward(a, b), "{} pier {i} faces the wrong way for {}", r.name, rooms[to].name);
                assert_eq!(
                    rooms[to].docks[at].out,
                    toward(b, a),
                    "{} arrives at the wrong pier of {}",
                    r.name,
                    rooms[to].name
                );
            }
        }
    }
}

#[test]
fn exactly_the_island_rooms_need_a_boat() {
    let rooms = build();
    let mut seen = vec![false; rooms.len()];
    let mut q = VecDeque::from([FOREST]);
    seen[FOREST] = true;
    while let Some(i) = q.pop_front() {
        for e in &rooms[i].exits {
            if !seen[e.to] {
                seen[e.to] = true;
                q.push_back(e.to);
            }
        }
    }
    let boat_only: Vec<usize> = (0..rooms.len()).filter(|&i| !seen[i]).collect();
    let expected = vec![
        GIANTS_RING,
        SUNRISE_COVE,
        SACRED_PEAK,
        WHITE_HERON,
        QUIET_GARDEN,
        CORAL_REEF,
        JUNGLE_SHORE,
        PLAZA_OF_STEPS,
        SACRED_SINKHOLE,
        STAR_TOWER,
        TIDE_LANDING,
        FERN_WOOD,
        STEAMING_VALE,
        STONE_GATE_ISLE,
        WATCHERS_ISLE,
        DOLPHIN_ISLE,
        SHRINE_ISLE,
        GREAT_LAKES,
        GREAT_PLAINS,
        GRAND_CANYON,
        FROZEN_SHORE,
        WILD_RICE_SHALLOWS,
        SPIRIT_FIELD,
        CLIFF_PALACE,
        INUKSUK_COAST,
    ];
    assert_eq!(boat_only, expected, "the set of rooms that cannot be walked to has changed");
}

#[test]
fn leaving_and_stepping_out_of_trees() {
    let rooms = build();
    let r = &rooms[FOREST];
    assert_eq!(r.exit_at(vec2(960.0, 560.0)), None);
    // a spot inside the north wall is moved to open ground
    let p = r.free_spot(vec2(100.0, 40.0));
    assert!(!r.blocked(p / 2.0));
    // the props are drawn back to front
    assert!(r.props.windows(2).all(|w| w[0].y <= w[1].y));
    assert_eq!(r.split_at(-1.0), 0);
    assert_eq!(r.split_at(1e6), r.props.len());
}

#[test]
fn sliding_along_a_wall() {
    let rooms = build();
    let r = &rooms[FOREST];
    // walking diagonally into the top wall keeps the sideways motion
    let from = vec2(480.0, 60.0 * 2.0);
    let to = from + vec2(10.0, -30.0);
    let p = r.resolve(from, to, 0.0);
    assert!(p.x > from.x, "should slide sideways");
    assert!(p.y >= from.y - 0.01 || !r.blocked(p / 2.0));
}

/// `BN_ROOMS=/tmp/room cargo test dump_rooms` writes /tmp/room0.ppm ... for every room.
#[test]
fn dump_rooms() {
    let Ok(prefix) = std::env::var("BN_ROOMS") else { return };
    assert!(prefix.contains('/'), "BN_ROOMS must be a path prefix such as /tmp/room, not a bare name");
    for r in &build() {
        let mut cv = paint_ground(r, 0);
        for p in &r.props {
            let s = props::sprite(p.kind, p.v);
            cv.blit(&s.cv, p.x.round() as i32 - s.ox, p.y.round() as i32 - s.oy);
        }
        for i in 0..r.exits.len() {
            if std::env::var("BN_NOMARK").is_ok() {
                break;
            }
            let (a, _) = r.arrival(i);
            let mut hero = Cv::new(10, 30);
            hero.rect(0, 0, 10, 30, [230, 60, 60]);
            cv.blit(&hero, a.x as i32 - 5, a.y as i32 - 30);
        }
        let cv = cv.graded();
        let mut out = format!("P6\n{} {}\n255\n", cv.w, cv.h).into_bytes();
        for p in &cv.px {
            out.extend_from_slice(&p[..3]);
        }
        std::fs::write(format!("{prefix}{}.ppm", r.id), out).unwrap();
    }
}
