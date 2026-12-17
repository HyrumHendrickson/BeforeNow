//! The world map, on two levels. The overview shows every cluster as a tile (a mosaic of its rooms), laid out
//! roughly as the lands lie on the globe, with the walking links as solid lines and the boat links as dashed ones.
//! Choosing a tile opens that cluster: its rooms on their grid, larger, with the ways out to other clusters named.

use crate::gfx::*;
use crate::rooms::{self, ROOM_COUNT};
use crate::world::{Room, WorldGfx};
use macroquad::prelude::*;
use std::collections::BTreeSet;

/// What the hero has found out: the rooms they have been in and the ways they have taken between rooms. A world with the
/// full map knows everything.
pub struct Known<'a> {
    pub full: bool,
    pub seen: &'a crate::bits::Bits,
    pub paths: &'a [(u16, u16)],
}

impl Known<'_> {
    fn room(&self, id: usize) -> bool {
        self.full || self.seen.has(id)
    }

    fn path(&self, a: usize, b: usize) -> bool {
        self.full || self.paths.contains(&(a.min(b) as u16, a.max(b) as u16))
    }

    fn cluster(&self, ids: &[usize]) -> bool {
        ids.iter().any(|&i| self.room(i))
    }
}

/// Which level of the map is showing.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum View {
    Overview,
    /// A cluster, by its index in [`clusters`].
    Cluster(usize),
}

/// The clusters in table order, each with the rooms it holds.
pub fn clusters() -> Vec<(&'static str, Vec<usize>)> {
    rooms::CLUSTERS
        .iter()
        .enumerate()
        .map(|(c, cl)| (cl.name, (0..ROOM_COUNT).filter(|&id| rooms::ROOMS[id].cluster == c).collect()))
        .collect()
}

fn colour_of(cluster_index: usize) -> Color {
    let (r, g, b) = rooms::CLUSTERS[cluster_index % rooms::CLUSTERS.len()].colour;
    rgb(r, g, b)
}

const OV_ORIGIN: (f32, f32) = (30.0, 62.0);
const OV_CELL: (f32, f32) = (150.0, 104.0);
const TILE: (f32, f32) = (144.0, 78.0);

fn tile_rect(name: &str) -> (f32, f32, f32, f32) {
    let (c, r) = rooms::CLUSTERS.iter().find(|c| c.name == name).map_or((5, 0), |c| c.tile);
    (
        OV_ORIGIN.0 + c as f32 * OV_CELL.0 + (OV_CELL.0 - TILE.0) / 2.0,
        OV_ORIGIN.1 + r as f32 * OV_CELL.1 + (OV_CELL.1 - TILE.1) / 2.0,
        TILE.0,
        TILE.1,
    )
}

fn line(a: Vec2, b: Vec2, th: f32, c: Color) {
    draw_line(a.x, a.y, b.x, b.y, th, c);
}

fn dashed(a: Vec2, b: Vec2, c: Color) {
    let d = b - a;
    let n = (d.length() / 8.0).max(1.0) as i32;
    for i in (0..n).step_by(2) {
        let (p, q) = (a + d * (i as f32 / n as f32), a + d * ((i + 1) as f32 / n as f32));
        line(p, q, 2.0, c);
    }
}

const FOOT: (u8, u8, u8) = (150, 156, 190);
const BOAT: (u8, u8, u8) = (110, 200, 240);

fn legend() {
    rect(16.0, 13.0, 22.0, 3.0, rgb(FOOT.0, FOOT.1, FOOT.2));
    text_shadow("ON FOOT", 46.0, 9.0, 2.0, rgb(214, 218, 240));
    for i in 0..3 {
        rect(16.0 + i as f32 * 8.0, 29.0, 5.0, 3.0, rgb(BOAT.0, BOAT.1, BOAT.2));
    }
    text_shadow("BY BOAT", 46.0, 25.0, 2.0, rgb(214, 218, 240));
}

/// A pulsing gold frame round a rectangle: you are here.
fn you_are_here(x: f32, y: f32, w: f32, h: f32, t: f32) {
    let k = 0.5 + 0.5 * (t * 4.0).sin();
    let g = Color::new(GOLD.r, GOLD.g, GOLD.b, 0.6 + 0.4 * k);
    for (rx, ry, rw, rh) in [(x, y, w, 3.0), (x, y + h - 3.0, w, 3.0), (x, y, 3.0, h), (x + w - 3.0, y, 3.0, h)] {
        rect(rx, ry, rw, rh, g);
    }
}

/// Draw the map at the given level. Returns what is under the mouse: a cluster index on the overview, a room id
/// inside a cluster.
pub fn draw(
    rooms: &[Room],
    gfx: &WorldGfx,
    current: usize,
    view: View,
    t: f32,
    mouse: Vec2,
    known: &Known,
) -> Option<usize> {
    rect(0.0, 0.0, VW, VH, Color::from_rgba(8, 10, 24, 238));
    match view {
        View::Overview => overview(rooms, gfx, current, t, mouse, known),
        View::Cluster(i) => detail(rooms, gfx, current, i, t, mouse, known),
    }
}

fn overview(rooms: &[Room], gfx: &WorldGfx, current: usize, t: f32, mouse: Vec2, known: &Known) -> Option<usize> {
    let groups = clusters();
    let cluster_of = |id: usize| groups.iter().position(|g| g.1.contains(&id)).unwrap_or(0);
    text_center("WORLD MAP", 12.0, 4.0, GOLD);
    legend();

    let centre = |i: usize| {
        let (x, y, w, h) = tile_rect(groups[i].0);
        vec2(x + w / 2.0, y + h / 2.0)
    };
    // which pairs of clusters are joined, on foot and by boat
    let (mut foot, mut boat) = (BTreeSet::new(), BTreeSet::new());
    for r in rooms {
        let a = cluster_of(r.id);
        for e in &r.exits {
            let b = cluster_of(e.to);
            if a != b && known.path(r.id, e.to) {
                foot.insert((a.min(b), a.max(b)));
            }
        }
        for d in &r.docks {
            for &(to, _) in &d.to {
                let b = cluster_of(to);
                if a != b && known.path(r.id, to) {
                    boat.insert((a.min(b), a.max(b)));
                }
            }
        }
    }
    for &(a, b) in &foot {
        line(centre(a), centre(b), 4.0, rgb(FOOT.0, FOOT.1, FOOT.2));
    }
    for &(a, b) in &boat {
        dashed(centre(a), centre(b), rgb(BOAT.0, BOAT.1, BOAT.2));
    }

    let mut hovered = None;
    for (i, (name, ids)) in groups.iter().enumerate() {
        let (x, y, w, h) = tile_rect(name);
        let c = colour_of(i);
        if !known.cluster(ids) {
            // a land nobody has seen yet
            rect(x, y, w, h, rgb(14, 18, 36));
            rect(x, y, w, 2.0, rgb(40, 46, 80));
            rect(x, y + h - 2.0, w, 2.0, rgb(40, 46, 80));
            rect(x, y, 2.0, h, rgb(40, 46, 80));
            rect(x + w - 2.0, y, 2.0, h, rgb(40, 46, 80));
            text_center_at("?", x + w / 2.0, y + h / 2.0 - 12.0, 4.0, rgb(70, 78, 120));
            continue;
        }
        if in_rect(mouse, x, y, w, h) {
            hovered = Some(i);
        }
        rect(x - 3.0, y - 3.0, w + 6.0, h + 6.0, c);
        rect(x, y, w, h, rgb(12, 16, 34));
        let label = name.trim_start_matches("THE ");
        let sc = if text_w(label, 2.0) <= w - 8.0 { 2.0 } else { 1.0 };
        text_shadow(label, x + 5.0, y + 4.0, sc, rgb(236, 238, 250));
        // a mosaic of the cluster's rooms
        let cols = if ids.len() > 6 { 4 } else { 3 };
        let tw = (w - 12.0 - (cols - 1) as f32 * 3.0) / cols as f32;
        let th = tw * 9.0 / 16.0;
        for (k, &id) in ids.iter().enumerate() {
            let (col, row) = ((k % cols) as f32, (k / cols) as f32);
            let (tx, ty) = (x + 6.0 + col * (tw + 3.0), y + 22.0 + row * (th + 3.0));
            if known.room(id) {
                gfx.draw_thumb(id, tx, ty, tw, th);
            } else {
                rect(tx, ty, tw, th, rgb(22, 26, 50));
            }
        }
    }
    if let Some(cur) = groups.iter().position(|g| g.1.contains(&current)) {
        let (x, y, w, h) = tile_rect(groups[cur].0);
        you_are_here(x - 5.0, y - 5.0, w + 10.0, h + 10.0, t);
    }
    if let Some(i) = hovered {
        let (x, y, w, h) = tile_rect(groups[i].0);
        rect(x - 5.0, y - 5.0, w + 10.0, 2.0, WHITE);
        rect(x - 5.0, y + h + 3.0, w + 10.0, 2.0, WHITE);
        let n = groups[i].1.iter().filter(|&&r| known.room(r)).count();
        text_center(&format!("{}   {} ROOMS FOUND", groups[i].0, n), 45.0, 2.0, WHITE);
    } else {
        text_center("CLICK A LAND TO OPEN IT", 45.0, 2.0, rgb(244, 212, 72));
    }
    hovered
}

fn detail(
    rooms: &[Room],
    gfx: &WorldGfx,
    current: usize,
    cluster: usize,
    t: f32,
    mouse: Vec2,
    known: &Known,
) -> Option<usize> {
    let groups = clusters();
    let (name, ids) = groups.get(cluster)?;
    let colour = colour_of(cluster);
    text_center(name, 8.0, 3.0, colour);
    legend();

    // the cluster's own grid, filled into the space below the title
    let (c0, c1) = (
        ids.iter().map(|&i| rooms::ROOMS[i].grid.0).min().unwrap_or(0),
        ids.iter().map(|&i| rooms::ROOMS[i].grid.0).max().unwrap_or(0),
    );
    let (r0, r1) = (
        ids.iter().map(|&i| rooms::ROOMS[i].grid.1).min().unwrap_or(0),
        ids.iter().map(|&i| rooms::ROOMS[i].grid.1).max().unwrap_or(0),
    );
    let (cols, rows) = ((c1 - c0 + 1) as f32, (r1 - r0 + 1) as f32);
    let cell = ((VW - 80.0) / cols).min(300.0).min((VH - 150.0) / rows / (9.0 / 16.0 * 1.15));
    let cell = vec2(cell, cell * 9.0 / 16.0 * 1.15);
    let bw = (cell.x * 0.72).min(cell.y * 0.7 * 16.0 / 9.0);
    let bh = bw * 9.0 / 16.0;
    let (ox, oy) = ((VW - cols * cell.x) / 2.0, 66.0 + (VH - 150.0 - rows * cell.y) / 2.0);
    let centre = |id: usize| {
        let (c, r) = rooms::ROOMS[id].grid;
        vec2(ox + (c - c0) as f32 * cell.x + cell.x / 2.0, oy + (r - r0) as f32 * cell.y + cell.y / 2.0 - 6.0)
    };

    for &id in ids {
        for e in &rooms[id].exits {
            if e.to > id && ids.contains(&e.to) && known.path(id, e.to) {
                line(centre(id), centre(e.to), 5.0, rgb(FOOT.0, FOOT.1, FOOT.2));
            }
        }
        for d in &rooms[id].docks {
            for &(to, _) in &d.to {
                if ids.contains(&to)
                    && known.path(id, to)
                    && (to > id || !rooms[to].docks.iter().any(|x| x.to.iter().any(|t| t.0 == id)))
                {
                    dashed(centre(id), centre(to), rgb(BOAT.0, BOAT.1, BOAT.2));
                }
            }
        }
    }

    let mut hovered = None;
    for &id in ids {
        if !known.room(id) {
            continue;
        }
        let p = centre(id);
        let (x, y) = (p.x - bw / 2.0, p.y - bh / 2.0);
        if in_rect(mouse, x - 4.0, y - 4.0, bw + 8.0, bh + 8.0) {
            hovered = Some(id);
        }
        rect(x - 3.0, y - 3.0, bw + 6.0, bh + 6.0, colour);
        gfx.draw_thumb(id, x, y, bw, bh);
        // the ways out of the cluster, named under the room
        let mut outs: Vec<(String, bool)> = Vec::new();
        for e in &rooms[id].exits {
            if !ids.contains(&e.to) && known.path(id, e.to) {
                outs.push((rooms::cluster(e.to).name.trim_start_matches("THE ").to_string(), true));
            }
        }
        for d in &rooms[id].docks {
            for &(to, _) in &d.to {
                if !ids.contains(&to) && known.path(id, to) {
                    let n = rooms::cluster(to).name.trim_start_matches("THE ").to_string();
                    if !outs.iter().any(|o| o.0 == n && !o.1) {
                        outs.push((n, false));
                    }
                }
            }
        }
        for (k, (n, foot)) in outs.iter().enumerate() {
            let col = if *foot { rgb(FOOT.0 + 40, FOOT.1 + 40, FOOT.2 + 50) } else { rgb(BOAT.0, BOAT.1, BOAT.2) };
            let label = format!("{} {}", if *foot { "FOOT TO" } else { "BOAT TO" }, n);
            text_center_at(&label, p.x, y + bh + 6.0 + k as f32 * 9.0, 1.0, col);
        }
    }
    if ids.contains(&current) {
        let p = centre(current);
        you_are_here(p.x - bw / 2.0 - 5.0, p.y - bh / 2.0 - 5.0, bw + 10.0, bh + 10.0, t);
    }
    if let Some(h) = hovered.filter(|&h| h != current) {
        let p = centre(h);
        rect(p.x - bw / 2.0 - 4.0, p.y - bh / 2.0 - 4.0, bw + 8.0, 2.0, WHITE);
    }
    let shown = hovered.unwrap_or(current);
    let shown = if ids.contains(&shown) { shown } else { ids[0] };
    text_center(rooms[shown].name, 40.0, 2.0, if hovered.is_some() { WHITE } else { rgb(244, 212, 72) });
    hovered
}
