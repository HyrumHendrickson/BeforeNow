use super::*;
use crate::canvas::Cv;
use macroquad::prelude::vec2;
use std::collections::{HashSet, VecDeque};

#[test]
fn exits_lead_back_where_they_came_from() {
    let rooms = build();
    assert_eq!(rooms.len(), ROOM_COUNT);
    for (i, r) in rooms.iter().enumerate() {
        assert_eq!(r.id, i, "{} is built out of id order", r.name);
    }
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
fn every_room_has_its_own_square_on_the_map() {
    for (i, a) in ROOMS.iter().enumerate() {
        for (j, b) in ROOMS.iter().enumerate().skip(i + 1) {
            assert_ne!(a.grid, b.grid, "rooms {i} and {j} share a square");
        }
    }
}

#[test]
fn links_agree_with_the_world_map() {
    for &(a, side, b) in LINKS {
        let (pa, pb) = (ROOMS[a].grid, ROOMS[b].grid);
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
            assert!(!ROOMS.iter().any(|r| r.grid == cell), "link {a} -> {b} passes through the room at {cell:?}");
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
