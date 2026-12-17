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

mod furnish;
use furnish::{Fit, light, post};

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
            | OliveTemple
            | Gompa
            | WheelHouse
            | Mausoleum
            | GoldenHouse
            | TempleHall
            | StarTower
            | VineHouse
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
        Roundhouse | MudHut | GoldenHouse | Minka | BarkHut | VineHouse | Fale | Badgir | Wigwam | Pueblo | Tipi
        | Igloo => "HOME",
        CliffHouse => "STONE ROOMS",
        Barrow | ShipMound => "BURIAL MOUND",
        Bathhouse => "BATHS",
        Taberna => "SHOP",
        WaysideTomb => "TOMB",
        Basilica => "BASILICA",
        ForumTemple => "SHRINE",
        Villa => "VILLA",
        OliveTemple | RoundTemple => "SHRINE",
        Treasury => "TREASURY",
        Gompa => "MONASTERY",
        WheelHouse | Gopura | Vimana | Hypostyle => "SHRINE",
        ImperialHall => "HALL",
        ShrineHall | FivePagoda => "SHRINE",
        Tenshu => "CASTLE",
        TeaPavilion => "TEA HOUSE",
        RockTomb => "TOMB",
        TempleHall | StarTower => "TEMPLE",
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
        Roundhouse | MudHut | GoldenHouse | Minka | BarkHut | VineHouse | Fale | Badgir | Wigwam | Pueblo
        | CliffDwelling | CliffHouse | Tipi | Igloo => Style::Hut,
        Barrow | ShipMound | WaysideTomb | RockTomb | RockShelter => Style::Mound,
        Villa => Style::Atrium,
        Bathhouse => Style::Baths,
        Taberna => Style::Shop,
        ForumTemple | Basilica | OliveTemple | RoundTemple | Treasury | WheelHouse | Mausoleum | Gopura | Vimana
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
        Theme::Rime => ([112, 82, 60], [128, 96, 68], [82, 58, 44], [150, 56, 48]),
        Theme::Forest | Theme::Downs | Theme::Prairie => ([188, 168, 126], [140, 108, 76], [98, 72, 52], [58, 98, 150]),
        Theme::Marble | Theme::Olive => ([214, 200, 176], [196, 188, 176], [150, 120, 96], [150, 40, 48]),
        Theme::Golden | Theme::TwinRivers => ([212, 178, 124], [190, 156, 108], [150, 108, 70], [46, 110, 150]),
        Theme::Celestial | Theme::Sunrise => ([204, 176, 136], [160, 124, 88], [120, 52, 44], [176, 48, 44]),
        Theme::Arctic => ([176, 196, 214], [160, 170, 180], [98, 84, 80], [60, 100, 150]),
        Theme::Heights | Theme::Lotus => ([196, 150, 104], [150, 110, 80], [120, 60, 50], [176, 60, 56]),
        Theme::Vine | Theme::LongCloud => ([176, 160, 128], [150, 128, 96], [96, 76, 56], [60, 130, 96]),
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
    let fires: Vec<(f32, f32, f32)> = Vec::new();
    let flames: Vec<(f32, f32, f32)> = Vec::new();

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
    let mut f = Fit { cv, solids, fires, flames, wall, beam, cloth, s };
    match st {
        Style::Hall => furnish::hall(&mut f),
        Style::Hut => furnish::hut(&mut f),
        Style::Workshop => furnish::workshop(&mut f),
        Style::Boatshed => furnish::boatshed(&mut f),
        Style::Mound => furnish::mound(&mut f),
        Style::Atrium => furnish::atrium(&mut f),
        Style::Baths => furnish::baths(&mut f),
        Style::Shop => furnish::shop(&mut f),
        Style::Cella => furnish::cella(&mut f),
        Style::Grand => furnish::grand(&mut f),
    }
    let Fit { mut cv, solids, fires, flames, .. } = f;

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
            Kind::GoldenHouse,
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
            Kind::StarTower,
            Kind::VineHouse,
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
                let i = build(k, v, Theme::Rime, 202);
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
            ("hall", Kind::Longhouse, Theme::Rime),
            ("hut", Kind::Roundhouse, Theme::Forest),
            ("forge", Kind::Smithy, Theme::Rime),
            ("naust", Kind::Naust, Theme::Rime),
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
