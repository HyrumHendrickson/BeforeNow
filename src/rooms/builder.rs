//! The room builder `B`: places props, paths and exits and keeps them clear of one another.

use super::*;

pub(super) struct B {
    pub(super) room: Room,
    pub(super) n: u32,
    /// Ground kept clear of scattered trees, such as the front of a gate.
    pub(super) reserve: Vec<R>,
    /// Whether the picture of every large feature put here also keeps scattered props away (rooms already redone).
    pub(super) clear_art: bool,
}

/// The strip of ground just inside an exit that nothing may block.
pub(super) fn exit_zone(e: &Exit) -> R {
    match e.side {
        Side::N => R::new(e.lo - 6.0, 0.0, e.hi + 6.0, BAND_N + 74.0),
        Side::S => R::new(e.lo - 6.0, AH as f32 - BAND_S - 74.0, e.hi + 6.0, AH as f32),
        Side::W => R::new(0.0, e.lo - 6.0, BAND_W + 74.0, e.hi + 6.0),
        Side::E => R::new(AW as f32 - BAND_E - 74.0, e.lo - 6.0, AW as f32, e.hi + 6.0),
    }
}

impl B {
    pub(super) fn new(id: usize, name: &'static str, theme: Theme, seed: u32, exits: &[Vec<Exit>]) -> B {
        B {
            room: Room {
                id,
                name,
                theme,
                seed,
                exits: exits[id].clone(),
                props: Vec::new(),
                solids: Vec::new(),
                soft: Vec::new(),
                water: Vec::new(),
                wade: 0.0,
                decks: Vec::new(),
                paths: Vec::new(),
                path_w: 30.0,
                plazas: Vec::new(),
                extra: Vec::new(),
                docks: Vec::new(),
                marks: Vec::new(),
                ambient: Vec::new(),
                critters: Vec::new(),
                npcs: Vec::new(),
                folk: Vec::new(),
            },
            n: 0,
            reserve: Vec::new(),
            clear_art: false,
        }
    }

    pub(super) fn rng(&mut self) -> f32 {
        self.n += 1;
        rnd(self.n as i32, 17, self.room.seed)
    }

    /// A pier on the west shore with a boat moored at its end: `y` is the pier's centre line.
    pub(super) fn west_pier(&mut self, y: f32, boat: Kind, to: Vec<(usize, usize)>) {
        self.room.decks.push(R::new(104.0, y - 9.0, 270.0, y + 9.0));
        self.room.docks.push(Dock {
            stand: (150.0, y),
            berth: (112.0, y + 50.0),
            board: (112.0, y + 38.0),
            out: (-1.0, 0.0),
            boat,
            to,
        });
    }

    /// A pier on the south shore reaching down into the sea, with a boat moored beside its end.
    pub(super) fn south_pier(&mut self, x: f32, boat: Kind, to: Vec<(usize, usize)>) {
        self.room.decks.push(R::new(x - 9.0, 330.0, x + 9.0, 496.0));
        self.room.docks.push(Dock {
            stand: (x, 462.0),
            berth: (x + 62.0, 494.0),
            board: (x + 50.0, 494.0),
            out: (0.0, 1.0),
            boat,
            to,
        });
    }

    /// A pier on the north shore reaching up into the sea.
    pub(super) fn north_pier(&mut self, x: f32, boat: Kind, to: Vec<(usize, usize)>) {
        self.room.decks.push(R::new(x - 9.0, 44.0, x + 9.0, 210.0));
        self.room.docks.push(Dock {
            stand: (x, 88.0),
            berth: (x + 62.0, 56.0),
            board: (x + 50.0, 56.0),
            out: (0.0, -1.0),
            boat,
            to,
        });
    }

    /// The same on the east shore: a pier reaching east with a boat moored at its end.
    pub(super) fn east_pier(&mut self, y: f32, boat: Kind, to: Vec<(usize, usize)>) {
        self.room.decks.push(R::new(690.0, y - 9.0, 856.0, y + 9.0));
        self.room.docks.push(Dock {
            stand: (810.0, y),
            berth: (848.0, y + 50.0),
            board: (848.0, y + 38.0),
            out: (1.0, 0.0),
            boat,
            to,
        });
    }

    /// An old druid who starts at (x, y); the game moves and draws him (`druid.rs`).
    pub(super) fn npc(&mut self, x: f32, y: f32) {
        self.room.npcs.push((x, y));
    }

    /// One of the folk (a figure of `characters::CHARS`) who stands near (x, y) and watches the hero.
    pub(super) fn folk(&mut self, ch: usize, x: f32, y: f32) {
        self.room.folk.push((ch, x, y));
    }

    /// A wandering animal that starts at (x, y) and roams within `range` of it.
    pub(super) fn critter(&mut self, species: Species, x: f32, y: f32, range: f32) {
        self.room.critters.push(Spawn { species, x, y, range });
    }

    /// `n` of the wild kind `w`, spread round the ellipse at (`cx`, `cy`) with radii `rx` and `ry`, each roaming over
    /// the whole of it.
    pub(super) fn flock(&mut self, w: Wild, (cx, cy): (f32, f32), (rx, ry): (f32, f32), n: usize) {
        for i in 0..n {
            let a = i as f32 * std::f32::consts::TAU / n as f32;
            self.critter(Species::Wild(w), cx + a.cos() * rx, cy + a.sin() * ry, rx);
        }
    }

    pub(super) fn put(&mut self, kind: Kind, x: f32, y: f32) {
        // trees have 81 looks (see `props::crown`); everything else has up to eight
        let looks = if kind == Kind::ForestTree { 81 } else { 8 };
        let v = hash(x as i32, y as i32, self.room.seed) % looks;
        self.put_v(kind, x, y, v);
    }

    /// Like `put`, but with a chosen variant (a stone's shape, a house's lean-to).
    pub(super) fn put_v(&mut self, kind: Kind, x: f32, y: f32, v: u32) {
        self.room.props.push(Prop { kind, x, y, v });
        if let (true, Some((hw, up, down))) = (self.clear_art, art_reach(kind)) {
            self.reserve.push(R::new(x - hw, y - up, x + hw, y + down));
        } else if let (true, Some((l, r, up, down))) = (self.clear_art, wide_reach(kind)) {
            self.reserve.push(R::new(x - l, y - up, x + r, y + down));
        }
    }

    /// Whether a solid `kind` standing at (x, y) would leave room to walk around it.
    pub(super) fn fits(&self, kind: Kind, x: f32, y: f32, pad: f32) -> bool {
        let r = &self.room;
        let fp = props::footprint(kind);
        let mine: Vec<R> =
            fp.iter().map(|f| R::new(x + f.0 - pad, y + f.1 - pad, x + f.2 + pad, y + f.3 + pad)).collect();
        let (minx, maxx) = (BAND_W + 4.0, AW as f32 - BAND_E - 4.0);
        let (miny, maxy) = (BAND_N + 4.0, AH as f32 - BAND_S - 2.0);
        if x < minx || x > maxx || y < miny + 6.0 || y > maxy {
            return false;
        }
        let hit = |a: &R, b: &R| a.x0 < b.x1 && a.x1 > b.x0 && a.y0 < b.y1 && a.y1 > b.y0;
        for e in &r.exits {
            let z = exit_zone(e);
            if mine.iter().any(|m| hit(m, &z)) {
                return false;
            }
        }
        for (pr, _) in &r.plazas {
            if mine.iter().any(|m| hit(m, pr)) {
                return false;
            }
        }
        for d in &r.decks {
            if mine.iter().any(|m| hit(m, d)) {
                return false;
            }
        }
        for e in r.extra.iter().chain(self.reserve.iter()) {
            if mine.iter().any(|m| hit(m, e)) {
                return false;
            }
        }
        // in the rooms already redone, a tree's crown must not hide a house or a stone either
        if self.clear_art {
            let reach = match kind {
                Kind::ForestTree => Some((40.0, 84.0, 4.0)),
                Kind::OliveTree | Kind::AlpinePine | Kind::MangoTree => Some((44.0, 100.0, 4.0)),
                Kind::Banyan => Some((90.0, 130.0, 4.0)),
                Kind::Pine | Kind::Spruce | Kind::Birch => Some((38.0, 100.0, 4.0)),
                Kind::Bush => Some((18.0, 22.0, 2.0)),
                Kind::Rock => Some((16.0, 22.0, 2.0)),
                _ => None,
            };
            if let Some((hw, up, down)) = reach {
                let art = R::new(x - hw, y - up, x + hw, y + down);
                if self.reserve.iter().any(|e| hit(&art, e)) {
                    return false;
                }
            }
        }
        if r.in_water(x, y)
            || r.in_water(x, y - 10.0)
            || r.in_water(x - 14.0, y)
            || r.in_water(x + 14.0, y)
            || r.in_water(x, y + 8.0)
        {
            return false;
        }
        for path in &r.paths {
            let pts = smooth_path(path);
            if pts.windows(2).any(|w| seg_dist((x, y - 4.0), w[0], w[1]) < r.path_w / 2.0 + 16.0) {
                return false;
            }
        }
        for p in &r.props {
            for f in props::footprint(p.kind) {
                let o = R::new(p.x + f.0, p.y + f.1, p.x + f.2, p.y + f.3);
                if mine.iter().any(|m| hit(m, &o)) {
                    return false;
                }
            }
        }
        true
    }

    /// Scatter `count` props of the given kinds (chosen in turn by weight) inside `area`.
    pub(super) fn scatter(&mut self, kinds: &[(Kind, f32)], count: usize, area: R, pad: f32) {
        let total: f32 = kinds.iter().map(|k| k.1).sum();
        let mut placed = 0;
        let mut tries = 0;
        while placed < count && tries < count * 60 {
            tries += 1;
            let (x, y) = (area.x0 + self.rng() * (area.x1 - area.x0), area.y0 + self.rng() * (area.y1 - area.y0));
            let mut pick = self.rng() * total;
            let mut kind = kinds[0].0;
            for (k, w) in kinds {
                if pick < *w {
                    kind = *k;
                    break;
                }
                pick -= w;
            }
            if self.clear_art
                && self.reserve.iter().any(|r| x > r.x0 - 24.0 && x < r.x1 + 24.0 && y > r.y0 && y < r.y1 + 64.0)
            {
                continue;
            }
            if self.fits(kind, x, y, pad) {
                self.put(kind, x, y);
                placed += 1;
            }
        }
    }

    /// Two staggered rows of trees along the given sides, except across the exits and over water.
    pub(super) fn border(&mut self, sides: &[Side], kinds: &[(Kind, f32)], step: f32) {
        let total: f32 = kinds.iter().map(|k| k.1).sum();
        for &side in sides {
            for row in 0..2 {
                let len = if matches!(side, Side::N | Side::S) { AW as f32 } else { AH as f32 };
                let mut t = if row == 0 { 4.0 } else { 4.0 + step * 0.5 };
                while t < len {
                    let jitter = (self.rng() - 0.5) * step * 0.45;
                    let along = t + jitter;
                    let depth = (self.rng() - 0.5) * 5.0;
                    let (x, y) = match side {
                        Side::N => (along, if row == 0 { 30.0 } else { 47.0 } + depth),
                        Side::S => (along, if row == 0 { AH as f32 - 3.0 } else { AH as f32 - 20.0 } + depth),
                        Side::W => (if row == 0 { 8.0 } else { 25.0 } + depth, along),
                        Side::E => (if row == 0 { AW as f32 - 8.0 } else { AW as f32 - 25.0 } + depth, along),
                    };
                    t += step;
                    let in_gap =
                        self.room.exits.iter().any(|e| e.side == side && along > e.lo - 20.0 && along < e.hi + 20.0);
                    if in_gap || self.room.in_water(x, y - 6.0) || self.room.in_water(x, y) {
                        continue;
                    }
                    if self.clear_art && self.reserve.iter().any(|r| x > r.x0 && x < r.x1 && y > r.y0 && y < r.y1) {
                        continue;
                    }
                    let mut pick = self.rng() * total;
                    let mut kind = kinds[0].0;
                    for (k, w) in kinds {
                        if pick < *w {
                            kind = *k;
                            break;
                        }
                        pick -= w;
                    }
                    self.put(kind, x, y);
                }
            }
        }
    }

    /// Take away whatever stands in front of the door of a building the hero can enter, so that no door is blocked by a
    /// rock or a tree (the way to it is the strip below the building, as wide as its door).
    pub(super) fn keep_doors_clear(&mut self) {
        let zones: Vec<(usize, R)> = self
            .room
            .props
            .iter()
            .enumerate()
            .filter(|(_, p)| crate::interior::enterable(p.kind))
            .map(|(i, p)| (i, R::new(p.x - 36.0, p.y - 4.0, p.x + 36.0, p.y + 36.0)))
            .collect();
        let hit = |a: &R, b: &R| a.x0 < b.x1 && a.x1 > b.x0 && a.y0 < b.y1 && a.y1 > b.y0;
        let mut i = 0;
        self.room.props.retain(|p| {
            let me = i;
            i += 1;
            let mine: Vec<R> =
                props::footprint(p.kind).iter().map(|f| R::new(p.x + f.0, p.y + f.1, p.x + f.2, p.y + f.3)).collect();
            crate::interior::enterable(p.kind)
                || !zones.iter().any(|(zi, z)| *zi != me && mine.iter().any(|m| hit(m, z)))
        });
    }

    pub(super) fn done(mut self) -> Room {
        self.keep_doors_clear();
        self.room.finish();
        self.room
    }
}

pub(super) fn seg_dist(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 == 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0) };
    ((p.0 - a.0 - t * dx).powi(2) + (p.1 - a.1 - t * dy).powi(2)).sqrt()
}
