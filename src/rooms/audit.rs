use super::*;

/// Kinds that are meant to crowd together (the forest wall, undergrowth) and are left out of the overlap checks.
fn filler(k: Kind) -> bool {
    matches!(
        k,
        Kind::ForestTree
            | Kind::Bush
            | Kind::Fern
            | Kind::Rock
            | Kind::Boulder
            | Kind::Pine
            | Kind::Spruce
            | Kind::Birch
            | Kind::Cypress
            | Kind::StonePine
            | Kind::OliveTree
            | Kind::AlpinePine
            | Kind::MangoTree
            | Kind::Rhododendron
            | Kind::CragRock
            | Kind::SandRock
            | Kind::PlumTree
            | Kind::Fujiyama
            | Kind::Sakura
            | Kind::BlackPine
            | Kind::BambooStand
            | Kind::ClayWarrior
            | Kind::DatePalm
            | Kind::Gum
            | Kind::Spinifex
            | Kind::Outcrop
            | Kind::Termite
            | Kind::Pandanus
            | Kind::CohunePalm
            | Kind::Jungle
            | Kind::TreeFern
            | Kind::Kauri
            | Kind::Pohutukawa
            | Kind::Coconut
            | Kind::Pomegranate
            | Kind::Reed
            | Kind::Sage
    )
}

fn rect_hit(a: &R, b: &R, pad: f32) -> bool {
    a.x0 < b.x1 + pad && a.x1 > b.x0 - pad && a.y0 < b.y1 + pad && a.y1 > b.y0 - pad
}

fn rects(p: &Prop) -> Vec<R> {
    props::footprint(p.kind).iter().map(|f| R::new(p.x + f.0, p.y + f.1, p.x + f.2, p.y + f.3)).collect()
}

/// The opaque bounding box of a prop's sprite, in room coordinates.
fn art_box(p: &Prop) -> R {
    let s = props::sprite(p.kind, p.v);
    let (mut x0, mut y0, mut x1, mut y1) = (s.cv.w, s.cv.h, 0, 0);
    for y in 0..s.cv.h {
        for x in 0..s.cv.w {
            if s.cv.opaque(x, y) {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    R::new(p.x + (x0 - s.ox) as f32, p.y + (y0 - s.oy) as f32, p.x + (x1 - s.ox) as f32, p.y + (y1 - s.oy) as f32)
}

fn area(r: &R) -> f32 {
    (r.x1 - r.x0).max(0.0) * (r.y1 - r.y0).max(0.0)
}

fn overlap(a: &R, b: &R) -> f32 {
    area(&R::new(a.x0.max(b.x0), a.y0.max(b.y0), a.x1.min(b.x1), a.y1.min(b.y1)))
}

fn near_path(r: &Room, f: &R, margin: f32) -> bool {
    r.paths.iter().any(|path| {
        smooth_path(path).iter().any(|&(x, y)| {
            let (cx, cy) = (x.clamp(f.x0, f.x1), y.clamp(f.y0, f.y1));
            ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() < r.path_w / 2.0 + margin
        })
    })
}

pub fn audit(r: &Room) -> Vec<String> {
    let mut out = Vec::new();
    let name = |p: &Prop| format!("{:?} at ({:.0}, {:.0})", p.kind, p.x, p.y);
    let walk = R::new(BAND_W, BAND_N, AW as f32 - BAND_E, AH as f32 - BAND_S + 10.0);
    let boxes: Vec<(R, Vec<R>)> = r.props.iter().map(|p| (art_box(p), rects(p))).collect();
    for (i, p) in r.props.iter().enumerate() {
        let (art, fp) = &boxes[i];
        if filler(p.kind) && !matches!(p.kind, Kind::Rock | Kind::Boulder) {
            // trees and bushes may stand in the border, but not on a road, a pier or the water
            if fp.iter().any(|f| near_path(r, f, -2.0)) {
                out.push(format!("{} stands on a road", name(p)));
            }
            if r.decks.iter().any(|d| rect_hit(&R::new(p.x - 4.0, p.y - 4.0, p.x + 4.0, p.y + 2.0), d, 0.0)) {
                out.push(format!("{} stands on a pier", name(p)));
            }
            if r.in_water(p.x, p.y) {
                out.push(format!("{} stands in the water", name(p)));
            }
            continue;
        }
        for f in fp {
            if r.exits.iter().any(|e| rect_hit(f, &exit_zone(e), 0.0)) {
                out.push(format!("{} blocks an exit", name(p)));
            }
            if fp.iter().any(|f| near_path(r, f, 2.0)) {
                out.push(format!("{} stands on a road", name(p)));
                break;
            }
            if r.decks.iter().any(|d| rect_hit(f, d, 1.0)) {
                out.push(format!("{} overlaps a pier", name(p)));
            }
            if !matches!(p.kind, Kind::Cauldron | Kind::Bonfire | Kind::ZenStones)
                && !matches!(p.kind, Kind::ForumStatue | Kind::ForumFountain | Kind::ForumColumn)
                && r.plazas.iter().any(|(pr, _)| rect_hit(f, pr, 0.0))
            {
                out.push(format!("{} overlaps a plaza", name(p)));
            }
        }
        if !matches!(
            p.kind,
            Kind::Barque
                | Kind::PapyrusStand
                | Kind::Junk
                | Kind::ToriiGate
                | Kind::SnowMonkey
                | Kind::ReedBoat
                | Kind::Shaduf
        ) && (r.in_water(p.x, p.y) || r.in_water(p.x, p.y - 8.0))
        {
            out.push(format!("{} stands in the water", name(p)));
        }
        if art.x0 < 2.0 || art.x1 > AW as f32 - 2.0 || art.y0 < 2.0 || art.y1 > AH as f32 + 2.0 {
            out.push(format!("{} is cut off by the room edge", name(p)));
        }
        let _ = walk;
        for (j, q) in r.props.iter().enumerate().skip(i + 1) {
            if filler(p.kind) && filler(q.kind) {
                continue;
            }
            let (art2, fp2) = &boxes[j];
            if fp.iter().any(|a| fp2.iter().any(|b| rect_hit(a, b, 1.0))) {
                out.push(format!("{} touches {}", name(p), name(q)));
                continue;
            }
            if q.kind == Kind::Fern || p.kind == Kind::Fern {
                continue;
            }
            let small = area(art).min(area(art2));
            let limit = if filler(p.kind) || filler(q.kind) { 0.3 } else { 0.18 };
            if small > 0.0 && overlap(art, art2) / small > limit {
                out.push(format!("{} and {} overlap in the picture", name(p), name(q)));
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

#[test]
fn audit_report() {
    let rooms = build();
    for r in &rooms {
        let found = audit(r);
        if std::env::var("BN_AUDIT").is_ok() || r.id < 8 {
            println!("{} ({}): {} findings", r.name, r.id, found.len());
            for f in &found {
                println!("    {f}");
            }
        }
    }
}

#[test]
fn the_redone_rooms_pass_the_audit() {
    let rooms = build();
    for r in rooms.iter().filter(|r| {
        r.id < 8
            || (r.theme == Theme::Marble && [8, 11, 12, 13].contains(&r.id))
            || matches!(
                r.theme,
                Theme::Greece
                    | Theme::Himalaya
                    | Theme::Lotus
                    | Theme::Egypt
                    | Theme::China
                    | Theme::Japan
                    | Theme::Outback
                    | Theme::Cay
                    | Theme::Maya
                    | Theme::Pacific
                    | Theme::Lagoon
                    | Theme::Mesopotamia
                    | Theme::Prairie
                    | Theme::Canyon
                    | Theme::Arctic
            )
    }) {
        let found = audit(r);
        assert!(found.is_empty(), "{}: {:#?}", r.name, found);
    }
}

#[test]
fn no_door_is_blocked_by_a_stone_or_a_tree() {
    for r in &build() {
        for b in r.props.iter().filter(|p| crate::interior::enterable(p.kind)) {
            let z = R::new(b.x - 36.0, b.y - 4.0, b.x + 36.0, b.y + 36.0);
            for p in r.props.iter().filter(|p| !std::ptr::eq(*p, b) && !crate::interior::enterable(p.kind)) {
                let hit = props::footprint(p.kind).iter().any(|f| {
                    let (x0, y0, x1, y1) = (p.x + f.0, p.y + f.1, p.x + f.2, p.y + f.3);
                    x0 < z.x1 && x1 > z.x0 && y0 < z.y1 && y1 > z.y0
                });
                assert!(!hit, "{}: a {:?} stands in front of a {:?}", r.name, p.kind, b.kind);
            }
        }
    }
}

#[test]
fn no_bush_or_house_stands_half_in_the_northern_lights() {
    for r in build().iter().filter(|r| r.ambient.iter().any(|a| matches!(a, Ambient::Aurora))) {
        // trees may stand in front of the sky, as at any edge; bushes, stones and buildings must clear it
        for p in r.props.iter().filter(|p| !props::has_canopy(p.kind)) {
            let top = p.y - props::sprite(p.kind, p.v).oy as f32;
            assert!(top >= crate::ambient::SKY, "{}: a {:?} reaches up into the sky ({top})", r.name, p.kind);
        }
    }
}
