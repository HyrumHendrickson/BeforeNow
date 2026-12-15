//! The insides of buildings: a small room behind every door, painted in code like everything else.
//!
//! For now an interior is only decoration. The hero walks about it, the furniture blocks him, and the door lets him out
//! again. Each interior is one picture the size of the screen, painted when the hero goes in from the building's
//! kind, its look (`Prop::v`) and the theme of the room it stands in, so a hall always has the same furniture.

use crate::canvas::{Cv, Rgb, mix, rnd, shade, vnoise};
use crate::paint::{facing, put, ramp6};
use crate::props::{self, Kind};
use crate::world::{AH, AW, R, Room, Theme};
use macroquad::prelude::*;

/// The inside of the box, in art pixels: back wall on top, floor below, the door in the middle of the front edge.
const BX0: i32 = 200;
const BX1: i32 = 760;
const WALL_TOP: i32 = 104;
const FLOOR_TOP: i32 = 190;
const FRONT: i32 = 440;

/// Which buildings can be entered.
pub fn enterable(k: Kind) -> bool {
    use Kind::*;
    matches!(
        k,
        Roundhouse
            | Longhouse
            | Smithy
            | Naust
            | MudHut
            | Villa
            | ForumTemple
            | Basilica
            | Taberna
            | WaysideTomb
            | GreekTemple
            | Gompa
            | WheelHouse
            | Mausoleum
            | NileHouse
            | TempleHall
            | Caracol
            | MayaHouse
            | Wharenui
            | Fale
            | Badgir
            | Apadana
            | Pavilion
            | Wigwam
            | BarkLonghouse
            | Pueblo
            | CliffDwelling
            | RockShelter
            | BarkHut
            | ShrineHall
            | Tenshu
            | Minka
            | FivePagoda
            | ImperialHall
            | TierPagoda
            | TeaPavilion
            | Hypostyle
            | RockTomb
            | Gopura
            | Vimana
            | RoundTemple
            | Treasury
            | CubeHouse
            | Windmill
            | Bathhouse
            | Tipi
            | CliffHouse
            | Igloo
            | Barrow
            | ShipMound
    )
}

/// What the hero reads when he stands at a door.
pub fn label(k: Kind) -> &'static str {
    use Kind::*;
    match k {
        Longhouse => "HALL",
        Smithy => "FORGE",
        Naust => "BOAT SHED",
        Roundhouse | MudHut | NileHouse | Minka | BarkHut | MayaHouse | Fale | Badgir | Wigwam | Pueblo | Tipi
        | Igloo => "HOME",
        CliffHouse => "STONE ROOMS",
        Barrow | ShipMound => "BURIAL MOUND",
        Bathhouse => "BATHS",
        Taberna => "SHOP",
        WaysideTomb => "TOMB",
        Basilica => "BASILICA",
        ForumTemple => "SHRINE",
        Villa => "VILLA",
        GreekTemple | RoundTemple => "SHRINE",
        Treasury => "TREASURY",
        Gompa => "MONASTERY",
        WheelHouse | Gopura | Vimana | Hypostyle => "SHRINE",
        ImperialHall => "HALL",
        ShrineHall | FivePagoda => "SHRINE",
        Tenshu => "CASTLE",
        TeaPavilion => "TEA HOUSE",
        RockTomb => "TOMB",
        TempleHall | Caracol => "TEMPLE",
        Wharenui => "MEETING HOUSE",
        Apadana => "AUDIENCE HALL",
        Pavilion => "PAVILION",
        BarkLonghouse => "LONGHOUSE",
        CliffDwelling => "DWELLING",
        RockShelter => "SHELTER",
        Mausoleum => "TOMB",
        Windmill => "MILL",
        _ => "HOUSE",
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Style {
    Hall,
    Hut,
    Workshop,
    Boatshed,
    Grand,
    Mound,
    Atrium,
    Baths,
    Shop,
    Cella,
}

fn style(k: Kind) -> Style {
    use Kind::*;
    match k {
        Longhouse | Wharenui | BarkLonghouse => Style::Hall,
        Roundhouse | MudHut | NileHouse | Minka | BarkHut | MayaHouse | Fale | Badgir | Wigwam | Pueblo
        | CliffDwelling | CliffHouse | Tipi | Igloo => Style::Hut,
        Barrow | ShipMound | WaysideTomb | RockTomb | RockShelter => Style::Mound,
        Villa => Style::Atrium,
        Bathhouse => Style::Baths,
        Taberna => Style::Shop,
        ForumTemple | Basilica | GreekTemple | RoundTemple | Treasury | WheelHouse | Mausoleum | Gopura | Vimana
        | Hypostyle => Style::Cella,
        CubeHouse => Style::Hut,
        Windmill => Style::Workshop,
        Smithy => Style::Workshop,
        Naust => Style::Boatshed,
        _ => Style::Grand,
    }
}

/// Wall, floor, beam and cloth colours of a theme.
fn look(theme: Theme) -> (Rgb, Rgb, Rgb, Rgb) {
    match theme {
        Theme::Viking => ([112, 82, 60], [128, 96, 68], [82, 58, 44], [150, 56, 48]),
        Theme::Forest | Theme::Downs | Theme::Prairie => ([188, 168, 126], [140, 108, 76], [98, 72, 52], [58, 98, 150]),
        Theme::Marble | Theme::Greece => ([214, 200, 176], [196, 188, 176], [150, 120, 96], [150, 40, 48]),
        Theme::Egypt | Theme::Mesopotamia => ([212, 178, 124], [190, 156, 108], [150, 108, 70], [46, 110, 150]),
        Theme::China | Theme::Japan => ([204, 176, 136], [160, 124, 88], [120, 52, 44], [176, 48, 44]),
        Theme::Arctic => ([176, 196, 214], [160, 170, 180], [98, 84, 80], [60, 100, 150]),
        Theme::Himalaya | Theme::Lotus => ([196, 150, 104], [150, 110, 80], [120, 60, 50], [176, 60, 56]),
        Theme::Maya | Theme::Pacific => ([176, 160, 128], [150, 128, 96], [96, 76, 56], [60, 130, 96]),
        _ => ([190, 150, 110], [160, 124, 90], [112, 80, 58], [150, 70, 50]),
    }
}

/// The doorway the hero comes in by and leaves through (render pixels).
pub fn doorway() -> Vec2 {
    vec2(480.0, FRONT as f32 + 2.0) * 2.0
}

/// Where he stands just inside the door (render pixels).
pub fn start() -> Vec2 {
    vec2(480.0, (FRONT - 58) as f32) * 2.0
}

/// A finished interior: its collision room, its picture and where the door is.
pub struct Inside {
    pub room: Room,
    /// The picture, graded, at art resolution.
    pub art: Cv,
    /// Where the hero may press the key to leave (art pixels).
    pub door: R,
    /// Open flames to animate over the picture: (x, y of the base in art pixels, size). The picture has only the embers.
    pub flames: Vec<(f32, f32, f32)>,
}

/// Draw the open flames of an interior over its picture, flickering with the clock `t` (render pixels).
pub fn draw_flames(flames: &[(f32, f32, f32)], t: f32) {
    for (i, &(fx, fy, k)) in flames.iter().enumerate() {
        let (x, y) = (fx * 2.0, fy * 2.0);
        let ph = t * 9.0 + i as f32 * 1.7;
        let glow = 0.8 + 0.2 * (ph * 0.7).sin() * (ph * 1.3).cos();
        for (r, a) in [(70.0, 0.05), (46.0, 0.06), (28.0, 0.07)] {
            draw_circle(x, y - 16.0 * k, r * k * glow, Color::new(1.0, 0.62, 0.25, a));
        }
        // three tongues, each swaying and rising on its own beat, and a pale core
        for (j, (w, h, c)) in [
            (13.0f32, 40.0f32, Color::new(0.93, 0.34, 0.1, 0.95)),
            (10.0, 32.0, Color::new(1.0, 0.62, 0.16, 0.95)),
            (6.0, 22.0, Color::new(1.0, 0.9, 0.5, 0.95)),
        ]
        .into_iter()
        .enumerate()
        {
            let b = ph + j as f32 * 2.3;
            let rise = h * k * (0.86 + 0.14 * b.sin());
            let sway = (b * 0.8).sin() * 5.0 * k;
            for side in [-1.0f32, 1.0] {
                let dx = side * 0.55 * w * k + (j as f32 - 1.0) * 6.0 * k;
                draw_triangle(
                    vec2(x + dx - w * k * 0.5, y),
                    vec2(x + dx + w * k * 0.5, y),
                    vec2(x + dx * 0.5 + sway * side.max(0.3), y - rise * (1.0 - 0.12 * side * (b * 1.3).cos())),
                    c,
                );
            }
        }
    }
}

/// A wooden cylinder or post, lit from the left.
fn post(cv: &mut Cv, x: i32, y0: i32, y1: i32, w: i32, pal: &[Rgb; 6]) {
    for y in y0..y1 {
        for k in 0..w {
            let u = (k as f32 + 0.5) / w as f32 * 2.0 - 1.0;
            put(cv, x + k, y, pal, 0.46 + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.34);
        }
    }
}

#[allow(clippy::too_many_arguments)]
/// A flat box seen from the front and a little above: top face lit, front face in shade.
fn block(cv: &mut Cv, x: i32, y: i32, w: i32, d: i32, h: i32, pal: &[Rgb; 6], seed: u32) {
    for yy in 0..d {
        for xx in 0..w {
            let g = vnoise(xx as f32 * 0.7, yy as f32 * 0.08, seed) - 0.5;
            put(cv, x + xx, y + yy, pal, 0.62 + g * 0.2 - xx as f32 / w as f32 * 0.08);
        }
    }
    for yy in 0..h {
        for xx in 0..w {
            let g = vnoise(xx as f32 * 0.7, yy as f32 * 0.2, seed + 3) - 0.5;
            let mut l = 0.38 + g * 0.18;
            if yy == 0 {
                l += 0.14;
            }
            put(cv, x + xx, y + d + yy, pal, l);
        }
    }
    // a soft contact shadow
    for xx in 0..w + 4 {
        cv.set(x - 2 + xx, y + d + h, [30, 22, 22]);
    }
}

/// The picture so far darkened toward the edges, and lightened round a fire.
fn light(cv: &mut Cv, fires: &[(f32, f32, f32)]) {
    for y in 0..cv.h {
        for x in 0..cv.w {
            let Some(c) = cv.get(x, y) else { continue };
            let (fx, fy) = (x as f32, y as f32);
            let dx = (fx - 480.0) / 330.0;
            let dy = (fy - 290.0) / 220.0;
            let mut k = (1.0 - (dx * dx + dy * dy * 0.9) * 0.34).clamp(0.45, 1.0);
            let mut warm = 0.0f32;
            for (cx, cy, r) in fires {
                let d = (((fx - cx) / r).powi(2) + ((fy - cy) / (r * 0.6)).powi(2)).sqrt();
                if d < 1.0 {
                    let f = (1.0 - d).powi(2);
                    k += f * 0.38;
                    warm += f;
                }
            }
            let c = mix(c, [255, 176, 84], (warm * 0.3).min(0.35));
            cv.set(x, y, shade(c, k));
        }
    }
}

/// A hearth: a ring of stones round a bed of embers. The flame above it is animated by the game.
fn hearth(cv: &mut Cv, cx: f32, cy: f32, rx: f32, ry: f32, seed: u32) {
    cv.ell(cx, cy + 2.0, rx + 4.0, ry + 3.0, [36, 28, 30]);
    let stone = ramp6([140, 138, 144]);
    let n = ((rx + ry) * 0.7) as i32;
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        let (x, y) = (cx + a.cos() * (rx + 2.0), cy + a.sin() * (ry + 1.5));
        cv.ell(x, y, 3.4, 2.6, stone[2 + (i % 3) as usize]);
        cv.set(x as i32 - 1, y as i32 - 1, stone[5]);
    }
    cv.ell(cx, cy, rx, ry, [60, 30, 26]);
    for i in 0..(rx * ry * 0.5) as i32 {
        let a = rnd(i, 1, seed) * std::f32::consts::TAU;
        let r = rnd(i, 2, seed).sqrt();
        let (x, y) = (cx + a.cos() * rx * r, cy + a.sin() * ry * r);
        let hot = 1.0 - r;
        cv.set(x as i32, y as i32, mix([150, 40, 24], [255, 200, 90], hot));
    }
}

#[allow(clippy::too_many_arguments)]
/// A bed: a frame with straw and a folded blanket.
fn bed(cv: &mut Cv, x: i32, y: i32, w: i32, d: i32, cloth: Rgb, wood: &[Rgb; 6], seed: u32) {
    block(cv, x, y, w, d, 8, wood, seed);
    let straw = ramp6([206, 176, 104]);
    for yy in 1..d - 1 {
        for xx in 2..w - 2 {
            put(cv, x + xx, y + yy, &straw, 0.6 + (rnd(xx, yy, seed) - 0.5) * 0.2);
        }
    }
    let c = ramp6(cloth);
    for yy in (d / 3)..d - 2 {
        for xx in 3..w - 3 {
            let stripe = if (xx / 4) % 2 == 0 { 0.0 } else { -0.1 };
            put(cv, x + xx, y + yy, &c, 0.55 + stripe - (yy - d / 3) as f32 * 0.004);
        }
    }
    // a pillow
    cv.rect(x + 3, y + 2, 10, d / 3 + 1, [232, 222, 200]);
}

/// A table with a few things on it.
fn table(cv: &mut Cv, x: i32, y: i32, w: i32, wood: &[Rgb; 6], seed: u32) {
    block(cv, x, y, w, 18, 6, wood, seed);
    for lx in [x + 3, x + w - 7] {
        post(cv, lx, y + 24, y + 38, 4, wood);
    }
    for i in 0..(w / 22).max(1) {
        let px = x + 8 + i * 22;
        match (i + seed as i32) % 3 {
            0 => {
                cv.ell(px as f32, y as f32 + 8.0, 5.0, 3.0, [110, 76, 52]);
                cv.ell(px as f32, y as f32 + 7.0, 3.6, 2.0, [196, 150, 96]);
            }
            1 => {
                cv.ell(px as f32, y as f32 + 8.0, 4.0, 2.4, [160, 160, 168]);
                cv.set(px, y + 6, [236, 236, 244]);
            }
            _ => {
                cv.rect(px - 1, y + 2, 3, 6, [226, 218, 190]);
                cv.set(px, y + 1, [255, 200, 80]);
            }
        }
    }
}

/// Stack of barrels or a sprite from the world, anchored at its feet.
fn sprite(cv: &mut Cv, kind: Kind, v: u32, x: i32, y: i32) {
    let s = props::sprite(kind, v);
    for yy in 0..s.cv.h {
        for xx in 0..s.cv.w {
            if s.cv.opaque(xx, yy) {
                if let Some(c) = s.cv.get(xx, yy) {
                    cv.set(x - s.ox + xx, y - s.oy + yy, c);
                }
            }
        }
    }
}

/// A sprite drawn at twice its size, for things the room is built round (a ship on its trestles).
fn sprite_big(cv: &mut Cv, kind: Kind, v: u32, x: i32, y: i32) {
    let s = props::sprite(kind, v);
    for yy in 0..s.cv.h * 2 {
        for xx in 0..s.cv.w * 2 {
            if s.cv.opaque(xx / 2, yy / 2) {
                if let Some(c) = s.cv.get(xx / 2, yy / 2) {
                    cv.set(x - s.ox * 2 + xx, y - s.oy * 2 + yy, c);
                }
            }
        }
    }
}

/// Build the interior of a building.
pub fn build(kind: Kind, v: u32, theme: Theme, seed: u32) -> Inside {
    let st = style(kind);
    let (mut wallc, mut floorc, mut beamc, cloth) = look(theme);
    if st == Style::Mound {
        (wallc, floorc, beamc) = ([112, 110, 118], [92, 80, 70], [74, 68, 68]);
    }
    let wall = ramp6(wallc);
    let floor = ramp6(floorc);
    let beam = ramp6(beamc);
    let s = seed.wrapping_add(v * 31 + kind as u32 * 7);
    let mut cv = Cv::filled(AW, AH, [10, 8, 12]);
    let mut solids: Vec<R> = Vec::new();
    let mut fires: Vec<(f32, f32, f32)> = Vec::new();
    let mut flames: Vec<(f32, f32, f32)> = Vec::new();

    // the walls and the floor
    for y in WALL_TOP..FRONT {
        for x in BX0..BX1 {
            if y < FLOOR_TOP {
                let t = (y - WALL_TOP) as f32 / (FLOOR_TOP - WALL_TOP) as f32;
                let g = vnoise(x as f32 * 0.5, y as f32 * 0.06, s) - 0.5;
                let mut l = 0.6 - t * 0.12 + g * 0.2;
                match st {
                    Style::Grand | Style::Atrium | Style::Baths | Style::Shop | Style::Cella => {
                        // plaster with painted panels
                        l = 0.62 + g * 0.1 - t * 0.1;
                        if (x - BX0) % 80 < 3 {
                            l -= 0.14;
                        }
                    }
                    Style::Mound => {
                        // dry-stone courses
                        let row = (y - WALL_TOP) / 12;
                        if (y - WALL_TOP) % 12 == 0 || (x - BX0 + row * 17) % 34 == 0 {
                            l -= 0.18;
                        }
                    }
                    _ => {
                        if (x - BX0) % 5 == 0 {
                            l -= 0.12;
                        }
                    }
                }
                put(&mut cv, x, y, &wall, l);
            } else {
                let g = vnoise(x as f32 * 0.05, y as f32 * 0.7, s + 1) - 0.5;
                let mut l = 0.5 + g * 0.2;
                if matches!(st, Style::Grand | Style::Atrium | Style::Baths | Style::Shop | Style::Cella) {
                    let tile = ((x - BX0) / 40 + (y - FLOOR_TOP) / 20) % 2 == 0;
                    l = if tile { 0.62 } else { 0.5 } + g * 0.06;
                    if (x - BX0) % 40 == 0 || (y - FLOOR_TOP) % 20 == 0 {
                        l -= 0.14;
                    }
                } else if (y - FLOOR_TOP) % 14 == 0 {
                    l -= 0.14;
                } else if (y - FLOOR_TOP + 7 * ((x - BX0) / 90 % 2)) % 14 == 1 {
                    l += 0.06;
                }
                put(&mut cv, x, y, &floor, l);
            }
        }
    }
    // the wall's foot and the beam along its top, with dark under it
    cv.rect(BX0, FLOOR_TOP - 5, BX1 - BX0, 5, beam[3]);
    cv.line(BX0, FLOOR_TOP - 5, BX1 - 1, FLOOR_TOP - 5, beam[5]);
    cv.rect(BX0, WALL_TOP, BX1 - BX0, 8, beam[2]);
    cv.line(BX0, WALL_TOP + 8, BX1 - 1, WALL_TOP + 8, beam[0]);
    for x in (BX0 + 40..BX1 - 30).step_by(120) {
        post(&mut cv, x, WALL_TOP, FLOOR_TOP, 7, &beam);
    }
    // the side walls: a post at each corner
    post(&mut cv, BX0 - 8, WALL_TOP, FRONT, 9, &beam);
    post(&mut cv, BX1 - 1, WALL_TOP, FRONT, 9, &beam);

    // the doorway in the front: the way out
    cv.rect(440, FRONT - 6, 80, 14, [24, 20, 24]);
    cv.rect(444, FRONT - 4, 72, 10, [150, 128, 90]);
    cv.rect(440, FRONT - 6, 80, 2, beam[4]);
    // a mat before the door, in the theme's cloth colour
    let mat = ramp6(cloth);
    for y in (FRONT - 34)..(FRONT - 8) {
        for x in 452..508 {
            let b = ((x - 452) % 8 < 2 || (y - FRONT) % 8 == 0) as i32;
            put(&mut cv, x, y, &mat, 0.5 + b as f32 * 0.12);
        }
    }

    // outer walls as collision
    solids.push(R::new(0.0, 0.0, AW as f32, FLOOR_TOP as f32 + 4.0));
    solids.push(R::new(0.0, 0.0, BX0 as f32 + 2.0, AH as f32));
    solids.push(R::new(BX1 as f32 - 2.0, 0.0, AW as f32, AH as f32));
    solids.push(R::new(0.0, FRONT as f32 - 4.0, AW as f32, AH as f32));

    // the furniture of each kind of building
    match st {
        Style::Hall => {
            // a long hearth down the middle, benches and sleeping platforms along the sides, a high seat at the back
            for sx in [BX0 + 10, BX1 - 52] {
                for i in 0..4 {
                    bed(&mut cv, sx, FLOOR_TOP + 14 + i * 56, 42, 40, cloth, &beam, s + i as u32 * 3);
                }
                solids.push(R::new(
                    sx as f32 - 2.0,
                    FLOOR_TOP as f32 + 10.0,
                    sx as f32 + 44.0,
                    FLOOR_TOP as f32 + 244.0,
                ));
            }
            for k in 0..3 {
                hearth(&mut cv, 400.0 + k as f32 * 80.0, 300.0, 30.0, 14.0, s + k as u32);
                flames.push((400.0 + k as f32 * 80.0, 298.0, 1.0));
            }
            fires.push((480.0, 300.0, 170.0));
            solids.push(R::new(358.0, 284.0, 602.0, 318.0));
            // a high seat and a table before it
            block(&mut cv, 450, FLOOR_TOP + 6, 60, 22, 18, &beam, s + 9);
            cv.rect(448, FLOOR_TOP - 14, 5, 40, beam[4]);
            cv.rect(508, FLOOR_TOP - 14, 5, 40, beam[3]);
            solids.push(R::new(446.0, FLOOR_TOP as f32 + 4.0, 514.0, FLOOR_TOP as f32 + 48.0));
            // woven hangings on the back wall, in stripes
            for (i, x) in [290, 380, 540, 630].iter().enumerate() {
                let c = ramp6(if i % 2 == 0 { cloth } else { [68, 98, 140] });
                for y in 118..172 {
                    for xx in 0..38 {
                        put(
                            &mut cv,
                            x + xx,
                            y,
                            &c,
                            0.5 + if (y / 6) % 2 == 0 { 0.12 } else { -0.08 } + (rnd(xx, y, s) - 0.5) * 0.1,
                        );
                    }
                }
                cv.rect(*x - 1, 116, 40, 2, beam[4]);
            }
            sprite(&mut cv, Kind::Barrel, 0, 300, FLOOR_TOP + 40);
            sprite(&mut cv, Kind::Barrel, 0, 660, FLOOR_TOP + 40);
            solids.push(R::new(280.0, FLOOR_TOP as f32 + 22.0, 320.0, FLOOR_TOP as f32 + 42.0));
            solids.push(R::new(640.0, FLOOR_TOP as f32 + 22.0, 680.0, FLOOR_TOP as f32 + 42.0));
            table(&mut cv, 270, 360, 90, &beam, s);
            table(&mut cv, 600, 360, 90, &beam, s + 1);
            solids.push(R::new(268.0, 358.0, 362.0, 392.0));
            solids.push(R::new(598.0, 358.0, 692.0, 392.0));
        }
        Style::Hut => {
            hearth(&mut cv, 480.0, 300.0, 34.0, 16.0, s);
            flames.push((480.0, 298.0, 1.2));
            fires.push((480.0, 300.0, 190.0));
            solids.push(R::new(440.0, 282.0, 520.0, 320.0));
            bed(&mut cv, BX0 + 16, FLOOR_TOP + 14, 70, 42, cloth, &beam, s + 2);
            bed(&mut cv, BX1 - 86, FLOOR_TOP + 14, 70, 42, [90, 130, 90], &beam, s + 3);
            solids.push(R::new(BX0 as f32 + 14.0, FLOOR_TOP as f32 + 10.0, BX0 as f32 + 88.0, FLOOR_TOP as f32 + 60.0));
            solids.push(R::new(BX1 as f32 - 88.0, FLOOR_TOP as f32 + 10.0, BX1 as f32 - 14.0, FLOOR_TOP as f32 + 60.0));
            table(&mut cv, 560, 340, 80, &beam, s);
            solids.push(R::new(558.0, 338.0, 642.0, 370.0));
            // pots and bundles of herbs hung on the wall
            for i in 0..5 {
                let x = 250 + i * 90;
                cv.line(x, 118, x, 138, [150, 130, 100]);
                for k in 0..6 {
                    cv.line(x + k - 3, 138, x + k - 3, 150 + (k % 3), [98 + (k as u8 * 12), 150, 84]);
                }
            }
            sprite(&mut cv, Kind::Barrel, 0, 250, 330);
            sprite(&mut cv, Kind::Barrel, 0, 276, 340);
            solids.push(R::new(232.0, 306.0, 292.0, 342.0));
            // a round rug
            for r in [46.0f32, 38.0, 30.0] {
                cv.ell(
                    340.0,
                    372.0,
                    r,
                    r * 0.4,
                    if r > 40.0 {
                        cloth
                    } else if r > 34.0 {
                        [226, 210, 168]
                    } else {
                        cloth
                    },
                );
            }
        }
        Style::Workshop => {
            // a stone forge with a hood and chimney breast at the back, a bellows beside it, an anvil on a stump, the quench
            // trough, tools on the wall and a heap of charcoal
            let st = ramp6([128, 126, 134]);
            for y in (WALL_TOP + 8)..(FLOOR_TOP + 6) {
                let hw = 30.0 + (y - WALL_TOP) as f32 * 0.2;
                for x in (605.0 - hw) as i32..=(605.0 + hw) as i32 {
                    let row = (y - WALL_TOP) / 9;
                    let mut l = 0.5 - (x as f32 - 605.0) / hw * 0.08 + (rnd((x + row * 7) / 11, row, s) - 0.5) * 0.24;
                    if (y - WALL_TOP) % 9 == 0 || (x + row * 7) % 11 == 0 {
                        l -= 0.16;
                    }
                    put(&mut cv, x, y, &st, l);
                }
            }
            block(&mut cv, 548, FLOOR_TOP + 6, 114, 22, 12, &st, s);
            cv.ell(605.0, FLOOR_TOP as f32 + 2.0, 30.0, 20.0, [18, 12, 14]);
            cv.ell(605.0, FLOOR_TOP as f32 + 12.0, 24.0, 9.0, [150, 44, 24]);
            cv.ell(605.0, FLOOR_TOP as f32 + 13.0, 16.0, 6.0, [240, 130, 40]);
            flames.push((605.0, FLOOR_TOP as f32 + 12.0, 1.5));
            fires.push((605.0, FLOOR_TOP as f32 + 24.0, 190.0));
            solids.push(R::new(546.0, FLOOR_TOP as f32 - 4.0, 664.0, FLOOR_TOP as f32 + 38.0));
            // the bellows: a leather bag between two boards, its nozzle in the fire
            cv.poly(
                &[
                    (486.0, FLOOR_TOP as f32 - 6.0),
                    (536.0, FLOOR_TOP as f32 + 4.0),
                    (536.0, FLOOR_TOP as f32 + 28.0),
                    (486.0, FLOOR_TOP as f32 + 32.0),
                ],
                [136, 92, 60],
            );
            for k in 0..5 {
                cv.line(488, FLOOR_TOP - 2 + k * 6, 534, FLOOR_TOP + 6 + k * 5, [92, 62, 44]);
            }
            cv.line(486, FLOOR_TOP - 6, 536, FLOOR_TOP + 4, [196, 150, 100]);
            cv.thick(536.0, FLOOR_TOP as f32 + 16.0, 580.0, FLOOR_TOP as f32 + 14.0, 3.0, 2.0, [70, 64, 70]);
            solids.push(R::new(482.0, FLOOR_TOP as f32 - 2.0, 540.0, FLOOR_TOP as f32 + 34.0));
            let iron = ramp6([100, 104, 120]);
            post(&mut cv, 432, 322, 352, 30, &beam);
            block(&mut cv, 412, 298, 70, 16, 12, &iron, s);
            cv.poly(&[(482.0, 300.0), (506.0, 306.0), (482.0, 312.0)], iron[3]);
            cv.rect(432, 295, 28, 4, [250, 130, 44]);
            cv.rect(436, 295, 18, 1, [255, 224, 130]);
            solids.push(R::new(408.0, 294.0, 510.0, 354.0));
            block(&mut cv, 250, 330, 90, 22, 14, &beam, s + 4);
            cv.rect(254, 334, 82, 12, [58, 98, 124]);
            cv.line(254, 334, 336, 334, [150, 196, 214]);
            solids.push(R::new(246.0, 326.0, 344.0, 368.0));
            for i in 0..7 {
                let x = 300 + i * 52;
                cv.line(x, 120, x, 150 + (i % 3) * 4, [170, 174, 190]);
                cv.rect(x - 3, 118, 7, 4, [92, 92, 104]);
            }
            for i in 0..30 {
                let x = 650.0 + rnd(i, 1, s) * 70.0;
                let y = 330.0 + rnd(i, 2, s) * 40.0;
                cv.ell(x, y, 3.4, 2.4, [34 + (i % 3) as u8 * 6, 30, 36]);
            }
            solids.push(R::new(646.0, 322.0, 726.0, 376.0));
            sprite(&mut cv, Kind::Barrel, 0, 700, FLOOR_TOP + 50);
            solids.push(R::new(680.0, FLOOR_TOP as f32 + 24.0, 720.0, FLOOR_TOP as f32 + 52.0));
        }
        Style::Boatshed => {
            // a longship on trestles in the middle of the shed, oars on the wall, rope coils
            for x in [370, 480, 590] {
                post(&mut cv, x - 5, 330, 360, 10, &beam);
            }
            sprite_big(&mut cv, Kind::Longboat, 0, 480, 352);
            solids.push(R::new(354.0, 296.0, 606.0, 362.0));
            for i in 0..6 {
                let x = 250 + i * 96;
                cv.thick(x as f32, 118.0, x as f32 + 10.0, 176.0, 2.0, 2.0, [208, 176, 124]);
                cv.thick(x as f32 + 10.0, 176.0, x as f32 + 12.0, 184.0, 5.0, 3.0, [190, 150, 100]);
            }
            for (x, y) in [(250.0f32, 390.0f32), (700.0, 392.0)] {
                for r in 0..4 {
                    cv.ell(
                        x,
                        y - r as f32 * 2.0,
                        18.0 - r as f32 * 3.0,
                        6.0 - r as f32,
                        [196 - r as u8 * 12, 168, 118],
                    );
                }
                solids.push(R::new(x - 20.0, y - 10.0, x + 20.0, y + 6.0));
            }
        }
        Style::Mound => {
            // a stone cist in the middle of the chamber under a pale shroud, grave goods about it, a torch on each wall
            let slab = ramp6([150, 148, 154]);
            block(&mut cv, 410, 292, 140, 40, 22, &slab, s);
            for y in 296..322 {
                for x in 420..540 {
                    put(&mut cv, x, y, &ramp6([200, 190, 170]), 0.55 + (rnd(x / 3, y / 3, s) - 0.5) * 0.12);
                }
            }
            solids.push(R::new(406.0, 288.0, 556.0, 358.0));
            sprite(&mut cv, Kind::Amphora, 0, 300, FLOOR_TOP + 46);
            sprite(&mut cv, Kind::Amphora, 0, 660, FLOOR_TOP + 46);
            sprite(&mut cv, Kind::Amphora, 0, 340, 396);
            solids.push(R::new(280.0, FLOOR_TOP as f32 + 22.0, 320.0, FLOOR_TOP as f32 + 48.0));
            solids.push(R::new(640.0, FLOOR_TOP as f32 + 22.0, 680.0, FLOOR_TOP as f32 + 48.0));
            solids.push(R::new(324.0, 376.0, 358.0, 398.0));
            for x in [330, 630] {
                cv.rect(x - 2, 134, 5, 30, [90, 70, 56]);
                cv.ell(x as f32, 134.0, 6.0, 3.0, [64, 54, 56]);
                flames.push((x as f32, 134.0, 0.8));
                fires.push((x as f32, 150.0, 120.0));
            }
        }
        Style::Atrium => {
            // a house round an open atrium: a rain pool in the floor between four columns, couches on three sides, a hearth
            // shrine at the back with its flame, and a loom beside the wall
            let col = ramp6(wallc);
            let water = ramp6([70, 150, 176]);
            cv.rect(400, 270, 160, 70, col[4]);
            cv.rect(406, 276, 148, 58, col[2]);
            for y in 278..332 {
                for x in 408..552 {
                    let l = 0.52 + ((x as f32 * 0.35 + y as f32 * 0.2).sin()) * 0.08;
                    put(&mut cv, x, y, &water, l);
                }
            }
            cv.line(408, 278, 551, 278, water[5]);
            solids.push(R::new(398.0, 266.0, 562.0, 344.0));
            for x in [BX0 + 90, BX1 - 90] {
                post(&mut cv, x - 9, FLOOR_TOP - 30, FLOOR_TOP + 128, 18, &col);
                cv.rect(x - 12, FLOOR_TOP + 124, 24, 6, col[4]);
                solids.push(R::new(
                    x as f32 - 12.0,
                    FLOOR_TOP as f32 + 100.0,
                    x as f32 + 12.0,
                    FLOOR_TOP as f32 + 132.0,
                ));
            }
            let c = ramp6(cloth);
            for (x, y) in [(300, 290), (300, 330), (600, 290), (600, 330)] {
                block(&mut cv, x, y, 70, 22, 14, &beam, s + x as u32);
                cv.rect(x + 4, y - 6, 62, 8, c[3]);
                cv.rect(x + 4, y - 6, 62, 2, c[5]);
                solids.push(R::new(x as f32 - 4.0, y as f32 - 8.0, x as f32 + 74.0, y as f32 + 34.0));
            }
            block(&mut cv, 450, FLOOR_TOP + 4, 60, 22, 12, &col, s);
            cv.rect(472, FLOOR_TOP - 6, 16, 10, [60, 50, 50]);
            cv.ell(480.0, FLOOR_TOP as f32 - 8.0, 8.0, 3.0, [200, 70, 30]);
            flames.push((480.0, FLOOR_TOP as f32 - 8.0, 0.9));
            fires.push((480.0, FLOOR_TOP as f32 - 8.0, 120.0));
            solids.push(R::new(446.0, FLOOR_TOP as f32, 514.0, FLOOR_TOP as f32 + 34.0));
            sprite(&mut cv, Kind::Amphora, 0, 700, FLOOR_TOP + 46);
        }
        Style::Baths => {
            // a long bathing pool sunk in the floor, with steps and a rim, columns along the walls and braziers that warm it
            let col = ramp6(wallc);
            let water = ramp6([76, 168, 190]);
            cv.rect(300, 262, 360, 96, col[5]);
            cv.rect(306, 268, 348, 84, col[3]);
            for y in 270..350 {
                for x in 308..652 {
                    let l = 0.5 + (y - 270) as f32 / 80.0 * 0.06 + ((x as f32 * 0.22 + y as f32 * 0.3).sin()) * 0.08;
                    put(&mut cv, x, y, &water, l);
                }
            }
            for k in 0..4 {
                cv.line(308, 270 + k * 3, 652, 270 + k * 3, col[4 - k.min(2) as usize]);
            }
            solids.push(R::new(298.0, 258.0, 662.0, 362.0));
            for x in [BX0 + 40, BX0 + 140, BX1 - 140, BX1 - 40] {
                post(&mut cv, x - 9, FLOOR_TOP - 30, FLOOR_TOP + 128, 18, &col);
                cv.rect(x - 12, FLOOR_TOP + 124, 24, 6, col[4]);
                solids.push(R::new(
                    x as f32 - 12.0,
                    FLOOR_TOP as f32 + 100.0,
                    x as f32 + 12.0,
                    FLOOR_TOP as f32 + 132.0,
                ));
            }
            for x in [360, 600] {
                cv.rect(x - 3, 126, 6, 22, [90, 80, 80]);
                cv.ell(x as f32, 124.0, 11.0, 4.0, [64, 54, 56]);
                cv.ell(x as f32, 122.0, 8.0, 3.0, [200, 70, 30]);
                flames.push((x as f32, 122.0, 0.8));
                fires.push((x as f32, 124.0, 110.0));
            }
            let c = ramp6(cloth);
            for x in [BX0 + 20, BX1 - 60] {
                block(&mut cv, x, 344, 40, 18, 12, &beam, s + x as u32);
                cv.rect(x + 4, 338, 32, 6, c[3]);
                solids.push(R::new(x as f32 - 4.0, 334.0, x as f32 + 44.0, 366.0));
            }
        }
        Style::Shop => {
            // a counter across the room with a till, shelves of jars and cloth behind it, an oven with its flame and sacks
            let c = ramp6(cloth);
            block(&mut cv, 330, 318, 300, 22, 16, &beam, s);
            cv.rect(336, 310, 288, 8, beam[4]);
            cv.rect(336, 310, 288, 2, beam[5]);
            solids.push(R::new(326.0, 304.0, 634.0, 346.0));
            for i in 0..6 {
                let x = 340 + i * 46;
                cv.rect(x, 292, 20, 18, [196, 120, 70]);
                cv.rect(x + 3, 288, 14, 5, [150, 84, 52]);
            }
            for row in 0..2 {
                cv.rect(BX0 + 40, 128 + row * 36, 360, 4, beam[3]);
                cv.rect(BX1 - 400, 128 + row * 36, 360, 4, beam[3]);
                for i in 0..9 {
                    let k = (i + row * 3) as usize % 4;
                    let col: Rgb = [[196, 120, 70], [150, 150, 120], [176, 60, 48], [220, 190, 120]][k];
                    cv.rect(BX0 + 50 + i * 38, 112 + row * 36, 22, 16, col);
                    cv.rect(BX1 - 390 + i * 38, 112 + row * 36, 22, 16, col);
                }
            }
            block(&mut cv, 640, FLOOR_TOP + 4, 90, 30, 16, &ramp6([150, 120, 100]), s);
            cv.ell(685.0, FLOOR_TOP as f32 + 14.0, 22.0, 8.0, [24, 16, 16]);
            cv.ell(685.0, FLOOR_TOP as f32 + 14.0, 14.0, 5.0, [240, 130, 40]);
            flames.push((685.0, FLOOR_TOP as f32 + 14.0, 1.1));
            fires.push((685.0, FLOOR_TOP as f32 + 18.0, 150.0));
            solids.push(R::new(636.0, FLOOR_TOP as f32, 734.0, FLOOR_TOP as f32 + 40.0));
            for (x, y) in [(250, 296), (268, 306), (254, 322)] {
                cv.ell(x as f32, y as f32, 12.0, 9.0, c[3]);
                cv.ell(x as f32 - 2.0, y as f32 - 3.0, 8.0, 5.0, c[4]);
            }
            solids.push(R::new(230.0, 284.0, 286.0, 336.0));
            sprite(&mut cv, Kind::Amphora, 0, 700, 340);
        }
        Style::Cella => {
            // the cella of a temple or the apse of a hall: a god on a plinth at the back with an altar flame before him,
            // columns down both sides and braziers by the door
            let col = ramp6(wallc);
            for y in WALL_TOP + 12..FLOOR_TOP {
                for x in 410..550 {
                    let hw = 70.0 - ((y - WALL_TOP) as f32 * 0.1);
                    if ((x as f32) - 480.0).abs() > hw {
                        continue;
                    }
                    put(&mut cv, x, y, &col, 0.34 + (y - WALL_TOP) as f32 * 0.0006);
                }
            }
            cv.ell(480.0, FLOOR_TOP as f32 - 28.0, 12.0, 14.0, col[4]);
            cv.rect(466, FLOOR_TOP - 20, 28, 40, col[4]);
            cv.rect(466, FLOOR_TOP - 20, 8, 40, col[5]);
            block(&mut cv, 440, FLOOR_TOP + 14, 80, 22, 12, &col, s);
            solids.push(R::new(436.0, FLOOR_TOP as f32 + 10.0, 524.0, FLOOR_TOP as f32 + 44.0));
            block(&mut cv, 458, FLOOR_TOP + 74, 44, 18, 12, &beam, s + 3);
            cv.ell(480.0, FLOOR_TOP as f32 + 66.0, 10.0, 4.0, [64, 54, 56]);
            cv.ell(480.0, FLOOR_TOP as f32 + 64.0, 7.0, 3.0, [200, 70, 30]);
            flames.push((480.0, FLOOR_TOP as f32 + 64.0, 1.0));
            fires.push((480.0, FLOOR_TOP as f32 + 64.0, 130.0));
            solids.push(R::new(454.0, FLOOR_TOP as f32 + 60.0, 506.0, FLOOR_TOP as f32 + 94.0));
            for x in [BX0 + 50, BX0 + 150, BX1 - 150, BX1 - 50] {
                post(&mut cv, x - 9, FLOOR_TOP - 30, FLOOR_TOP + 128, 18, &col);
                cv.rect(x - 12, FLOOR_TOP + 124, 24, 6, col[4]);
                solids.push(R::new(
                    x as f32 - 12.0,
                    FLOOR_TOP as f32 + 100.0,
                    x as f32 + 12.0,
                    FLOOR_TOP as f32 + 132.0,
                ));
            }
            for x in [380, 580] {
                cv.rect(x - 3, 300, 6, 26, [90, 80, 80]);
                cv.ell(x as f32, 298.0, 12.0, 5.0, [64, 54, 56]);
                cv.ell(x as f32, 296.0, 9.0, 4.0, [200, 70, 30]);
                flames.push((x as f32, 296.0, 0.8));
                fires.push((x as f32, 296.0, 100.0));
                solids.push(R::new(x as f32 - 12.0, 292.0, x as f32 + 12.0, 328.0));
            }
        }
        Style::Grand => {
            // a runner of cloth from the door to a low altar at the back, columns, braziers and banners
            let c = ramp6(cloth);
            for y in (FLOOR_TOP + 40)..(FRONT - 34) {
                for x in 446..514 {
                    let edge = (x - 446) < 5 || (x - 446) > 62;
                    put(
                        &mut cv,
                        x,
                        y,
                        &c,
                        0.5 + if edge { 0.14 } else { 0.0 } + if (y / 14) % 2 == 0 { 0.04 } else { 0.0 },
                    );
                }
            }
            block(&mut cv, 430, FLOOR_TOP + 6, 100, 26, 16, &beam, s);
            solids.push(R::new(426.0, FLOOR_TOP as f32 + 2.0, 534.0, FLOOR_TOP as f32 + 52.0));
            cv.ell(480.0, FLOOR_TOP as f32 + 12.0, 8.0, 4.0, [226, 196, 96]);
            cv.rect(472, FLOOR_TOP + 2, 16, 8, [226, 196, 96]);
            for x in [BX0 + 40, BX0 + 120, BX1 - 120, BX1 - 40].iter() {
                let col = ramp6(wallc);
                post(&mut cv, *x - 9, FLOOR_TOP - 30, FLOOR_TOP + 128, 18, &col);
                cv.rect(*x - 12, FLOOR_TOP + 124, 24, 6, col[4]);
                solids.push(R::new(
                    *x as f32 - 12.0,
                    FLOOR_TOP as f32 + 100.0,
                    *x as f32 + 12.0,
                    FLOOR_TOP as f32 + 132.0,
                ));
            }
            for x in [380, 580] {
                cv.rect(x - 3, 300, 6, 26, [90, 80, 80]);
                cv.ell(x as f32, 298.0, 12.0, 5.0, [64, 54, 56]);
                cv.ell(x as f32, 296.0, 9.0, 4.0, [200, 70, 30]);
                flames.push((x as f32, 296.0, 0.8));
                fires.push((x as f32, 296.0, 100.0));
                solids.push(R::new(x as f32 - 12.0, 292.0, x as f32 + 12.0, 328.0));
            }
            for x in [330, 630] {
                let cc = ramp6(cloth);
                for y in 116..176 {
                    for xx in 0..30 {
                        put(&mut cv, x + xx, y, &cc, 0.5 + if (y / 8) % 2 == 0 { 0.1 } else { -0.06 });
                    }
                }
            }
            sprite(&mut cv, Kind::Amphora, 0, 260, FLOOR_TOP + 46);
            sprite(&mut cv, Kind::Amphora, 0, 700, FLOOR_TOP + 46);
        }
    }

    light(&mut cv, &fires);
    let art = cv.graded();
    let door = R::new(430.0, (FRONT - 44) as f32, 530.0, FRONT as f32);
    let room = Room {
        id: usize::MAX,
        name: "INSIDE",
        theme,
        seed,
        exits: Vec::new(),
        props: Vec::new(),
        solids,
        soft: Vec::new(),
        water: Vec::new(),
        wade: 0.0,
        decks: Vec::new(),
        paths: Vec::new(),
        path_w: 0.0,
        plazas: Vec::new(),
        extra: Vec::new(),
        docks: Vec::new(),
        marks: Vec::new(),
        ambient: Vec::new(),
        critters: Vec::new(),
        npcs: Vec::new(),
        folk: Vec::new(),
    };
    Inside { room, art, door, flames }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_interior_builds_and_the_hero_starts_in_the_clear() {
        let kinds = [
            Kind::Roundhouse,
            Kind::Longhouse,
            Kind::Smithy,
            Kind::Naust,
            Kind::Barrow,
            Kind::ShipMound,
            Kind::MudHut,
            Kind::Villa,
            Kind::Bathhouse,
            Kind::Tipi,
            Kind::Wigwam,
            Kind::CliffHouse,
            Kind::Igloo,
            Kind::ForumTemple,
            Kind::Basilica,
            Kind::Taberna,
            Kind::WaysideTomb,
            Kind::Gompa,
            Kind::WheelHouse,
            Kind::Mausoleum,
            Kind::Gopura,
            Kind::Vimana,
            Kind::NileHouse,
            Kind::Hypostyle,
            Kind::RockTomb,
            Kind::ImperialHall,
            Kind::TierPagoda,
            Kind::TeaPavilion,
            Kind::ShrineHall,
            Kind::Tenshu,
            Kind::Minka,
            Kind::FivePagoda,
            Kind::RockShelter,
            Kind::BarkHut,
            Kind::TempleHall,
            Kind::Caracol,
            Kind::MayaHouse,
            Kind::Wharenui,
            Kind::Fale,
            Kind::Badgir,
            Kind::Apadana,
            Kind::Pavilion,
            Kind::Wigwam,
            Kind::BarkLonghouse,
            Kind::Pueblo,
            Kind::CliffDwelling,
        ];
        for k in kinds {
            assert!(enterable(k));
            for v in 0..3 {
                let i = build(k, v, Theme::Viking, 202);
                let start = start() / 2.0;
                assert!(!i.room.blocked(start), "{k:?} {v}: the hero starts inside furniture");
            }
        }
    }

    /// `BN_INTERIORS=/tmp/in cargo test --release dump_interiors` writes `/tmp/in_<kind>.ppm` for a look at each style.
    #[test]
    fn dump_interiors() {
        let Ok(prefix) = std::env::var("BN_INTERIORS") else { return };
        for (name, k, th) in [
            ("hall", Kind::Longhouse, Theme::Viking),
            ("hut", Kind::Roundhouse, Theme::Forest),
            ("forge", Kind::Smithy, Theme::Viking),
            ("naust", Kind::Naust, Theme::Viking),
            ("grand", Kind::Villa, Theme::Marble),
            ("baths", Kind::Bathhouse, Theme::Marble),
            ("shop", Kind::Taberna, Theme::Marble),
            ("cella", Kind::ForumTemple, Theme::Marble),
            ("tomb", Kind::WaysideTomb, Theme::Marble),
            ("mound", Kind::Barrow, Theme::Downs),
        ] {
            let i = build(k, 0, th, 202);
            let mut out = format!("P6\n{} {}\n255\n", i.art.w, i.art.h).into_bytes();
            for p in &i.art.px {
                out.extend_from_slice(&p[..3]);
            }
            std::fs::write(format!("{prefix}_{name}.ppm"), out).unwrap();
        }
    }
}
