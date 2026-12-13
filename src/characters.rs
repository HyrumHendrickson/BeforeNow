//! The five playable heroes: names, weapons, palettes and the textures they are rendered into.
//!
//! A hero is a set of parts on a skeleton (see `heroes.rs` and `rig.rs`). Every frame the current pose is
//! rendered into a small canvas, coloured with the hero's palette and drawn as a texture.

use crate::art::*;
use crate::combat::Weapon;
use crate::heroes;
use crate::rig::{self, Pose, Prim};
use macroquad::prelude::*;
use std::cell::RefCell;

pub const CHAR_COUNT: usize = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kit {
    Viking,
    Roman,
    Egyptian,
    Druid,
    Greek,
}

pub struct CharDef {
    pub name: &'static str,
    pub weapon: Weapon,
    kit: Kit,
}

pub const CHARS: [CharDef; CHAR_COUNT] = [
    CharDef { name: "LEIF", weapon: Weapon::Axe, kit: Kit::Viking },
    CharDef { name: "GAIUS", weapon: Weapon::Gladius, kit: Kit::Roman },
    CharDef { name: "THUTMOSE", weapon: Weapon::Khopesh, kit: Kit::Egyptian },
    CharDef { name: "VERCINGETORIX", weapon: Weapon::Staff, kit: Kit::Druid },
    CharDef { name: "ALEXANDER", weapon: Weapon::Spear, kit: Kit::Greek },
];

// ---------------------------------------------------------------------------
// Palettes
// ---------------------------------------------------------------------------

fn base(kit: Kit, part: Part) -> Rgb {
    use Part::*;
    // shared
    let common = match part {
        Eye => Some((34, 26, 40)),
        White => Some((244, 242, 234)),
        Outline => Some((24, 18, 30)),
        Leaf => Some((86, 142, 64)),
        Bone => Some((236, 226, 196)),
        Red => Some((176, 36, 34)),
        Blue => Some((38, 84, 170)),
        _ => None,
    };
    if let Some(c) = common {
        if !matches!((kit, part), (Kit::Egyptian, Blue) | (Kit::Greek, Blue) | (Kit::Roman, Red)) {
            return c;
        }
    }
    match kit {
        Kit::Viking => match part {
            Skin => (234, 186, 150),
            Lip => (190, 100, 88),
            Hair => (208, 140, 60),
            Top => (56, 92, 124),
            Over => (120, 84, 52),
            Bottom => (98, 78, 58),
            Boot => (70, 48, 34),
            Accent => (176, 48, 40),
            Metal => (152, 162, 176),
            Gold => (216, 172, 72),
            Wood => (142, 100, 58),
            Cape => (90, 60, 44),
            Fur => (160, 130, 96),
            Leather => (102, 68, 42),
            _ => (200, 200, 200),
        },
        Kit::Roman => match part {
            Skin => (216, 168, 128),
            Lip => (178, 100, 88),
            Hair => (56, 38, 30),
            Top => (178, 40, 40),
            Over => (178, 40, 40),
            Bottom => (216, 168, 128),
            Boot => (112, 72, 46),
            Accent => (222, 178, 66),
            Metal => (194, 200, 212),
            Gold => (226, 180, 66),
            Wood => (132, 92, 54),
            Cape => (152, 28, 34),
            Fur => (200, 200, 200),
            Leather => (116, 74, 46),
            Red => (196, 36, 36),
            _ => (200, 200, 200),
        },
        Kit::Egyptian => match part {
            Skin => (180, 122, 82),
            Lip => (146, 82, 66),
            Hair => (26, 24, 34),
            Top => (244, 240, 226),
            Over => (244, 240, 226),
            Bottom => (180, 122, 82),
            Boot => (158, 108, 62),
            Accent => (56, 170, 164),
            Metal => (180, 184, 196),
            Gold => (232, 184, 62),
            Wood => (140, 98, 56),
            Cape => (40, 90, 176),
            Fur => (200, 200, 200),
            Leather => (150, 104, 60),
            Blue => (36, 92, 184),
            Red => (190, 56, 40),
            _ => (200, 200, 200),
        },
        Kit::Druid => match part {
            Skin => (226, 180, 144),
            Lip => (190, 108, 96),
            Hair => (226, 228, 236),
            Top => (78, 88, 54),
            Over => (152, 120, 80),
            Bottom => (78, 88, 54),
            Boot => (92, 70, 48),
            Accent => (176, 52, 44),
            Metal => (190, 196, 206),
            Gold => (228, 186, 74),
            Wood => (124, 86, 50),
            Cape => (40, 74, 58),
            Fur => (200, 200, 200),
            Leather => (110, 76, 46),
            _ => (200, 200, 200),
        },
        Kit::Greek => match part {
            Skin => (222, 168, 122),
            Lip => (184, 100, 88),
            Hair => (80, 50, 32),
            Top => (246, 242, 232),
            Over => (246, 242, 232),
            Bottom => (222, 168, 122),
            Boot => (122, 80, 50),
            Accent => (176, 36, 36),
            Metal => (196, 130, 52),
            Gold => (240, 200, 90),
            Wood => (132, 92, 54),
            Cape => (36, 76, 164),
            Fur => (200, 200, 200),
            Leather => (118, 76, 48),
            Red => (186, 34, 34),
            Blue => (36, 76, 164),
            _ => (200, 200, 200),
        },
    }
}

fn palette(kit: Kit) -> Vec<[Color; 4]> {
    use Part::*;
    let all = [
        Skin, Hair, Top, Over, Bottom, Boot, Accent, Eye, White, Lip, Metal, Gold, Wood, Cape, Fur, Leather, Bone,
        Leaf, Blue, Red, Outline,
    ];
    all.iter()
        .map(|&p| {
            let mut t = tones(base(kit, p), p);
            if kit == Kit::Druid && p == Part::Hair {
                let c = |r, g, b| Color::from_rgba(r, g, b, 255);
                t = [c(112, 112, 112), c(156, 154, 146), c(188, 186, 176), c(220, 218, 206)];
            }
            t
        })
        .collect()
}

fn part_index(p: Part) -> usize {
    use Part::*;
    [
        Skin, Hair, Top, Over, Bottom, Boot, Accent, Eye, White, Lip, Metal, Gold, Wood, Cape, Fur, Leather, Bone,
        Leaf, Blue, Red, Outline,
    ]
    .iter()
    .position(|&x| x == p)
    .unwrap()
}

fn pixel_color(pal: &[[Color; 4]], px: Px) -> Color {
    if px.part == Part::Outline {
        let c = pal[part_index(px.src)][0];
        return Color::new(c.r * 0.34, c.g * 0.32, c.b * 0.42, 1.0);
    }
    pal[part_index(px.part)][px.tone.min(3) as usize]
}

// ---------------------------------------------------------------------------
// Rendering
// ---------------------------------------------------------------------------

fn canvas_rgba(pal: &[[Color; 4]], c: &Canvas) -> Vec<u8> {
    let mut out = vec![0u8; (c.w * c.h * 4) as usize];
    for y in 0..c.h {
        for x in 0..c.w {
            if let Some(px) = c.get(x, y) {
                let col = pixel_color(pal, px);
                let i = ((y * c.w + x) * 4) as usize;
                out[i] = (col.r * 255.0).round() as u8;
                out[i + 1] = (col.g * 255.0).round() as u8;
                out[i + 2] = (col.b * 255.0).round() as u8;
                out[i + 3] = 255;
            }
        }
    }
    out
}

/// A texture a hero is rendered into, with the pixel the feet stand on.
pub struct Target {
    tex: Texture2D,
    w: i32,
    h: i32,
    ox: f32,
    oy: f32,
}

impl Target {
    pub fn new(w: i32, h: i32, ox: f32, oy: f32) -> Self {
        let tex = Texture2D::from_rgba8(w as u16, h as u16, &vec![0u8; (w * h * 4) as usize]);
        tex.set_filter(FilterMode::Nearest);
        Target { tex, w, h, ox, oy }
    }
}

/// Where the weapon ended up in a render, as offsets from the feet in render pixels.
#[derive(Clone, Copy, Default)]
pub struct Anchors {
    pub tip: Vec2,
    pub mid: Vec2,
}

/// Every hero's parts, palette and the textures they are drawn through.
pub struct Heroes {
    parts: Vec<Vec<Prim>>,
    pal: Vec<Vec<[Color; 4]>>,
    world: RefCell<Target>,
    live: RefCell<Target>,
    npc: RefCell<Target>,
    still: Vec<Texture2D>,
}

/// Heroes are rendered at half resolution and drawn at twice the size, so every art pixel is a 2x2 block.
/// Heroes are drawn at this fraction of the model's size: a short, stocky body with a big head.
const HERO_SIZE: f32 = 0.9;

const PIXEL: f32 = 2.0;
/// Model units to render pixels in the world.
const WORLD_K: f32 = 0.5;
/// Size of the in-world render in art pixels and where the feet stand in it.
const WORLD: (i32, i32, f32, f32) = (180, 150, 90.0, 108.0);
/// Size of the menu render (art pixels) and where the feet stand in it.
const MENU: (i32, i32, f32, f32) = (180, 210, 90.0, 165.0);
/// Number of facings a hero is drawn in, like the directions of a sprite sheet.
pub const FACINGS: f32 = 32.0;

/// Snap a model yaw to the nearest of the drawn facings.
fn snap_yaw(yaw: f32) -> f32 {
    let step = std::f32::consts::TAU / FACINGS;
    (yaw / step).round() * step
}

/// Size of one model unit in the menu renders, in art pixels.
const MENU_K: f32 = 1.0;

impl Heroes {
    pub fn bake() -> Self {
        let parts: Vec<Vec<Prim>> = CHARS
            .iter()
            .map(|d| {
                let mut p = heroes::hero_parts(d.kit);
                p.extend(heroes::weapon_parts(d.weapon));
                p
            })
            .collect();
        let pal: Vec<Vec<[Color; 4]>> = CHARS.iter().map(|d| palette(d.kit)).collect();
        let mut h = Heroes {
            parts,
            pal,
            world: RefCell::new(Target::new(WORLD.0, WORLD.1, WORLD.2, WORLD.3)),
            live: RefCell::new(Target::new(MENU.0, MENU.1, MENU.2, MENU.3)),
            npc: RefCell::new(Target::new(WORLD.0, WORLD.1, WORLD.2, WORLD.3)),
            still: Vec::new(),
        };
        // One finished picture of every hero for menus that show several at once.
        for ch in 0..CHAR_COUNT {
            let mut t = Target::new(MENU.0, MENU.1, MENU.2, MENU.3);
            h.render(ch, &crate::anim::idle(ch), 0.0, MENU_K, &mut t);
            h.still.push(t.tex);
        }
        h
    }

    /// Render hero `ch` into `t` and return where the weapon is.
    fn render(&self, ch: usize, pose: &Pose, yaw: f32, scale: f32, t: &mut Target) -> Anchors {
        let scale = scale * HERO_SIZE;
        let c = rig::render(&self.parts[ch], pose, yaw, scale, t.w, t.h, t.ox, t.oy);
        let rgba = canvas_rgba(&self.pal[ch], &c);
        t.tex.update_from_bytes(t.w as u32, t.h as u32, &rgba);
        let skel = rig::skeleton(pose, yaw);
        let hand = skel[rig::Bone::Weapon as usize];
        let w = CHARS[ch].weapon;
        let at = |f: f32| rig::project(hand.point(vec3(0.0, -w.length() * f, 0.0)), scale);
        Anchors { tip: at(1.0), mid: at(w.trail_start()) }
    }

    /// Draw a hero in the world (native pixels) with the feet at `feet`, `z` pixels in the air.
    /// `facing` is an angle in radians (0 = east, pi/2 = towards the viewer).
    pub fn draw_world(&self, ch: usize, pose: &Pose, facing: f32, feet: Vec2, z: f32) -> Anchors {
        self.draw_in(&self.world, ch, pose, facing, feet, z)
    }

    /// Draw a standing person who is not the hero (its own texture, so it never mixes with the hero's in a batch).
    pub fn draw_npc(&self, ch: usize, facing: f32, feet: Vec2) {
        self.draw_in(&self.npc, ch, &crate::anim::idle(ch), facing, feet, 0.0);
    }

    fn draw_in(&self, cell: &RefCell<Target>, ch: usize, pose: &Pose, facing: f32, feet: Vec2, z: f32) -> Anchors {
        let mut t = cell.borrow_mut();
        let yaw = snap_yaw(std::f32::consts::FRAC_PI_2 - facing);
        let a = self.render(ch, pose, yaw, WORLD_K, &mut t);
        // snap to the 2x2 pixel grid so the hero never shimmers between pixel phases
        let (x, y) = (((feet.x / PIXEL).round() - t.ox) * PIXEL, ((feet.y - z) / PIXEL).round() * PIXEL - t.oy * PIXEL);
        let size = vec2(t.w as f32 * PIXEL, t.h as f32 * PIXEL);
        draw_texture_ex(&t.tex, x, y, WHITE, DrawTextureParams { dest_size: Some(size), ..Default::default() });
        Anchors { tip: a.tip * PIXEL, mid: a.mid * PIXEL }
    }

    fn draw_tex(tex: &Texture2D, feet: Vec2, unit: f32) {
        let (x, y) = (feet.x - MENU.2 * unit, feet.y - MENU.3 * unit);
        let size = vec2(MENU.0 as f32 * unit, MENU.1 as f32 * unit);
        draw_texture_ex(tex, x, y, WHITE, DrawTextureParams { dest_size: Some(size), ..Default::default() });
    }

    /// Draw the finished picture of a hero standing front on; `unit` is menu units per render pixel.
    pub fn draw_still(&self, ch: usize, feet: Vec2, unit: f32) {
        Self::draw_tex(&self.still[ch], feet, unit);
    }

    /// Draw one hero live at any angle and pose (only one per frame: they share a texture).
    pub fn draw_live(&self, ch: usize, pose: &Pose, yaw: f32, feet: Vec2, unit: f32) {
        let mut t = self.live.borrow_mut();
        self.render(ch, pose, snap_yaw(yaw), MENU_K, &mut t);
        Self::draw_tex(&t.tex, feet, unit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::{self, AnimInput, Animator};

    #[allow(clippy::too_many_arguments)]
    fn cell(ch: usize, pose: &Pose, yaw: f32, scale: f32, w: i32, h: i32, ox: f32, oy: f32) -> Vec<u8> {
        let mut parts = heroes::hero_parts(CHARS[ch].kit);
        parts.extend(heroes::weapon_parts(CHARS[ch].weapon));
        let c = rig::render(&parts, pose, yaw, scale, w, h, ox, oy);
        canvas_rgba(&palette(CHARS[ch].kit), &c)
    }

    fn write_sheet(path: &str, cells: &[Vec<u8>], cols: usize, w: i32, h: i32) {
        let rows = cells.len().div_ceil(cols);
        let (sw, sh) = (cols as i32 * w, rows as i32 * h);
        let mut out = format!("P6\n{sw} {sh}\n255\n").into_bytes();
        for y in 0..sh {
            for x in 0..sw {
                let (cx, cy) = ((x / w) as usize, (y / h) as usize);
                let (lx, ly) = (x % w, y % h);
                let (mut r, mut g, mut b) = (88u8, 140u8, 86u8);
                if let Some(c) = cells.get(cy * cols + cx) {
                    let i = ((ly * w + lx) * 4) as usize;
                    if c[i + 3] > 0 {
                        (r, g, b) = (c[i], c[i + 1], c[i + 2]);
                    }
                }
                out.extend_from_slice(&[r, g, b]);
            }
        }
        std::fs::write(path, out).unwrap();
    }

    #[test]
    fn facings_snap_to_thirty_two_directions() {
        let step = std::f32::consts::TAU / FACINGS;
        assert_eq!(snap_yaw(0.2 * step), 0.0);
        assert!((snap_yaw(0.6 * step) - step).abs() < 1e-6);
        let distinct: std::collections::BTreeSet<i32> =
            (0..3600).map(|d| (snap_yaw(d as f32 * 0.1_f32.to_radians()) / step).round() as i32 % 32).collect();
        assert_eq!(distinct.len() as f32, FACINGS);
    }

    /// Every hero from eight angles: `BN_SHEET=/tmp/sheet.ppm cargo test dump_heroes`.
    #[test]
    fn dump_heroes() {
        let Ok(path) = std::env::var("BN_SHEET") else { return };
        let mut cells = Vec::new();
        for ch in 0..CHAR_COUNT {
            for k in 0..8 {
                let yaw = k as f32 * std::f32::consts::FRAC_PI_4;
                let k: f32 = std::env::var("BN_SCALE").ok().and_then(|v| v.parse().ok()).unwrap_or(0.5);
                cells.push(cell(ch, &anim::idle(ch), yaw, k, 240, 330, 120.0, 270.0));
            }
        }
        write_sheet(&path, &cells, 8, 240, 330);
    }

    /// One hero through walking, jumping and swinging: `BN_ANIM=/tmp/anim.ppm BN_HERO=1 cargo test dump_anim`.
    #[test]
    fn dump_anim() {
        let Ok(path) = std::env::var("BN_ANIM") else { return };
        let ch: usize = std::env::var("BN_HERO").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
        let yaw = std::env::var("BN_YAW").ok().and_then(|s| s.parse().ok()).unwrap_or(0.6f32);
        let w = CHARS[ch].weapon;
        let k: f32 = std::env::var("BN_SCALE").ok().and_then(|v| v.parse().ok()).unwrap_or(0.5) * HERO_SIZE;
        let (cw, chh, ox, oy) = (150, 200, 75.0, 170.0);
        let mut cells = Vec::new();
        // walking (BN_MODE=walk|side|idle shows only that, sixteen frames over a full cycle)
        let mode = std::env::var("BN_MODE").unwrap_or_default();
        let dir = if mode == "side" { vec2(0.0, 1.0) } else { vec2(1.0, 0.0) };
        let moving = if mode == "idle" { Vec2::ZERO } else { dir };
        let mut a = Animator::new(ch);
        let walk = AnimInput { moving, ..Default::default() };
        for _ in 0..30 {
            a.update(ch, 0.016, &walk);
        }
        let (n, dt) = if mode.is_empty() { (8, 0.064) } else { (16, if mode == "idle" { 0.21 } else { 0.05 }) };
        for _ in 0..n {
            let mut p = a.pose_for_test();
            for _ in 0..((dt / 0.016) as usize).max(1) {
                p = a.update(ch, 0.016, &walk);
            }
            cells.push(cell(ch, &p, yaw, k, cw, chh, ox, oy));
        }
        if !mode.is_empty() {
            write_sheet(&path, &cells, 8, cw, chh);
            return;
        }
        // jump: wind-up, rising, top, falling, landing
        let mut a = Animator::new(ch);
        let still = AnimInput::default();
        for _ in 0..20 {
            a.update(ch, 0.016, &still);
        }
        let mut frames: Vec<(AnimInput, f32)> = Vec::new();
        for k in [0.3, 0.7, 1.0] {
            frames.push((AnimInput { windup: Some(k), ..still }, 0.0));
        }
        for (v, z) in [(0.95, 20.0), (0.5, 60.0), (0.0, 85.0), (-0.5, 60.0), (-0.9, 15.0)] {
            frames.push((AnimInput { airborne: true, vz: v, ..still }, z));
        }
        frames.push((AnimInput { landing: 1.0, ..still }, 0.0));
        for (inp, z) in &frames {
            let mut p = a.pose_for_test();
            for _ in 0..4 {
                p = a.update(ch, 0.016, inp);
            }
            cells.push(cell(ch, &p, yaw, k, cw, chh, ox, oy - z * k * 0.75));
        }
        // swing
        for i in 0..10 {
            let p = (i as f32 + 0.5) / 10.0;
            let pose = anim::swing_pose(w, p);
            cells.push(cell(ch, &pose, yaw, k, cw, chh, ox, oy));
        }
        write_sheet(&path, &cells, 8, cw, chh);
    }
}

#[cfg(test)]
mod timing {
    use super::*;

    /// `BN_TIME=1 cargo test --release time_render -- --nocapture`
    #[test]
    fn time_render() {
        if std::env::var("BN_TIME").is_err() {
            return;
        }
        for (ch, def) in CHARS.iter().enumerate() {
            let mut parts = heroes::hero_parts(def.kit);
            parts.extend(heroes::weapon_parts(def.weapon));
            let pose = crate::anim::swing_pose(def.weapon, 0.5);
            let t = std::time::Instant::now();
            for i in 0..100 {
                let c = rig::render(&parts, &pose, i as f32 * 0.1, 1.0, WORLD.0, WORLD.1, WORLD.2, WORLD.3);
                std::hint::black_box(canvas_rgba(&palette(def.kit), &c));
            }
            println!(
                "{}: {:.2} ms per frame ({} parts)",
                CHARS[ch].name,
                t.elapsed().as_secs_f64() * 10.0,
                parts.len()
            );
        }
        let mut parts = heroes::hero_parts(CHARS[4].kit);
        parts.extend(heroes::weapon_parts(CHARS[4].weapon));
        let pose = crate::anim::idle(4);
        let t = std::time::Instant::now();
        for _ in 0..10 {
            std::hint::black_box(rig::render(&parts, &pose, 0.3, MENU_K, MENU.0, MENU.1, MENU.2, MENU.3));
        }
        println!("menu render: {:.2} ms", t.elapsed().as_secs_f64() * 100.0);
    }
}
