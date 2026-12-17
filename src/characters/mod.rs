//! The figures of the world: Arthur, the one playable hero, and the four other kits that now stand in the world as
//! folk (see `Room::folk`). Names, weapons, palettes and the textures they are rendered into.
//!
//! A hero is a set of parts on a skeleton (see `heroes.rs` and `rig`). Every frame the current pose is
//! rendered into a small canvas, coloured with the hero's palette and drawn as a texture.

use crate::art::*;
use crate::combat::Weapon;
use crate::heroes;
use crate::rig::{self, Pose, Prim};
use macroquad::prelude::*;
use std::cell::RefCell;

mod colours;
use colours::{palette, pixel_color};

pub const CHAR_COUNT: usize = 26;
/// Leif the Viking of the Gale Harbor, who teaches the hunt and gives the knife.
pub const LEIF: usize = 0;
/// The temple priest of Egypt, who teaches religion.
pub const PRIEST: usize = 19;
/// The Maori elder who teaches dancing.
pub const DANCER: usize = 20;
/// Merlin, who crowns Arthur once he has learned from all the others.
pub const MERLIN: usize = 21;
/// The Roman senator who teaches law.
pub const SENATOR: usize = 16;
/// The teacher of fighting in the Sunrise Isles.
pub const SENSEI: usize = 17;
/// The monk who teaches the hero his destiny.
pub const MONK: usize = 18;
/// The horse master of the Twin Rivers, who teaches riding.
pub const RIDER: usize = 11;
/// The philosopher of the Oracle Cliff.
pub const THINKER: usize = 12;
/// A young Maya who asks for help against the tyrant king.
pub const YOUTH: usize = 13;
/// A jaguar warrior of the tyrant king's troops.
pub const SOLDIER: usize = 14;
/// The tyrant king.
pub const TYRANT: usize = 15;
/// Arthur drawn with the crown (sword, club), once Merlin has crowned him.
pub const ARTHUR_CROWNED: usize = 24;
pub const ARTHUR_CLUB_CROWNED: usize = 25;
/// A palace guard and the warlord of the tyrant's keep in the Twin Rivers.
pub const GUARD: usize = 22;
pub const WARLORD: usize = 23;
/// Arthur holding the oak club (the figure he is drawn as until he has a sword).
pub const ARTHUR_CLUB: usize = 9;
/// The sage of the Misty River, who teaches the flute.
pub const SAGE: usize = 10;
/// The elder of Shell Beach, who teaches sailing.
pub const ELDER: usize = 8;
/// The medicine man of the Spirit Field and the raiders of the rival tribe.
pub const SHAMAN: usize = 6;
pub const RAIDER: usize = 7;
/// The one hero the player plays (the other figures are the folk of the map).
pub const ARTHUR: usize = 5;
/// The figures a player may choose from.
pub const PLAYABLE: [usize; 1] = [ARTHUR];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kit {
    Seafarer,
    Legionary,
    Pharaoh,
    Druid,
    Hoplite,
    /// A king in a blue tabard over mail, with a crown and a red cloak.
    King,
    /// A Plains medicine man in buckskin with a bone breastplate, long braids and feathers.
    Shaman,
    /// A raider of another tribe: bare chested, in war paint, with a roach and a feather.
    Raider,
    /// An elder of the Southern Reach: white ochre on dark skin, a kangaroo-skin cloak and a grey beard.
    Elder,
    /// A sage of the river country: jade robes with wide sleeves, a topknot and a long white beard.
    Sage,
    /// A horse master of the Twin Rivers: a fringed tunic, a tall cap and a curled black beard.
    Horseman,
    /// A philosopher: a bald head, a grey beard and a cream cloak draped over a short tunic.
    Thinker,
    /// A young Maya: a cotton mantle, a red loincloth, jade at the ears and neck.
    Youth,
    /// A jaguar warrior of the king's guard.
    Jaguar,
    /// The tyrant king: a plumed headdress, a gold collar and a red cape.
    Tyrant,
    /// A Roman senator: a white toga with a purple stripe over a tunic, short grey hair.
    Senator,
    /// A master of fighting: an indigo jacket, wide grey trousers, a topknot and a grey moustache.
    Sensei,
    /// A monk: a saffron robe over one shoulder, a shaved head and prayer beads.
    Monk,
    /// An Egyptian priest: a shaved head, a white linen kilt, a leopard skin and a broad gold collar.
    Priest,
    /// A Maori elder: a carved-face moko, a flax skirt, a feather cloak and a greenstone pendant.
    Chief,
    /// Merlin: a deep blue robe, a pointed hat, a long white beard.
    Wizard,
    /// Arthur after the crowning: the king's kit with the crown.
    Crowned,
    /// A palace guard of the Twin Rivers: a crimson robe and a dark felt cap.
    Guard,
    /// The warlord of the keep: a purple robe, a gold cap and a collar.
    Warlord,
}

pub struct CharDef {
    pub name: &'static str,
    pub weapon: Weapon,
    kit: Kit,
}

pub const CHARS: [CharDef; CHAR_COUNT] = [
    CharDef { name: "LEIF", weapon: Weapon::Axe, kit: Kit::Seafarer },
    CharDef { name: "GAIUS", weapon: Weapon::Gladius, kit: Kit::Legionary },
    CharDef { name: "THUTMOSE", weapon: Weapon::Khopesh, kit: Kit::Pharaoh },
    CharDef { name: "VERCINGETORIX", weapon: Weapon::Staff, kit: Kit::Druid },
    CharDef { name: "ALEXANDER", weapon: Weapon::Spear, kit: Kit::Hoplite },
    CharDef { name: "ARTHUR", weapon: Weapon::Longsword, kit: Kit::King },
    CharDef { name: "BLACK ELK", weapon: Weapon::Bow, kit: Kit::Shaman },
    CharDef { name: "RAIDER", weapon: Weapon::Spear, kit: Kit::Raider },
    CharDef { name: "BENNELONG", weapon: Weapon::Staff, kit: Kit::Elder },
    CharDef { name: "ARTHUR", weapon: Weapon::Club, kit: Kit::King },
    CharDef { name: "LIANG", weapon: Weapon::Staff, kit: Kit::Sage },
    CharDef { name: "NABUSHAR", weapon: Weapon::Staff, kit: Kit::Horseman },
    CharDef { name: "SOPHRON", weapon: Weapon::Staff, kit: Kit::Thinker },
    CharDef { name: "IXCHEL", weapon: Weapon::Staff, kit: Kit::Youth },
    CharDef { name: "SOLDIER", weapon: Weapon::Spear, kit: Kit::Jaguar },
    CharDef { name: "AHAU CHAN", weapon: Weapon::Axe, kit: Kit::Tyrant },
    CharDef { name: "CATULLUS", weapon: Weapon::Staff, kit: Kit::Senator },
    CharDef { name: "MUSASHI-SAN", weapon: Weapon::Staff, kit: Kit::Sensei },
    CharDef { name: "SWAMI ANANDA", weapon: Weapon::Staff, kit: Kit::Monk },
    CharDef { name: "HOTEP-RE", weapon: Weapon::Staff, kit: Kit::Priest },
    CharDef { name: "TE ARIKI", weapon: Weapon::Spear, kit: Kit::Chief },
    CharDef { name: "MERLIN", weapon: Weapon::Staff, kit: Kit::Wizard },
    CharDef { name: "GUARD", weapon: Weapon::Spear, kit: Kit::Guard },
    CharDef { name: "SHAMASH-DAN", weapon: Weapon::Axe, kit: Kit::Warlord },
    CharDef { name: "ARTHUR", weapon: Weapon::Longsword, kit: Kit::Crowned },
    CharDef { name: "ARTHUR", weapon: Weapon::Club, kit: Kit::Crowned },
];

// ---------------------------------------------------------------------------
// Rendering
// ---------------------------------------------------------------------------

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub fn render_for_test(ch: usize, pose: &Pose, yaw: f32, scale: f32, w: i32, h: i32, ox: f32, oy: f32) -> Vec<u8> {
    let parts = heroes::hero_parts(CHARS[ch].kit);
    canvas_rgba(&palette(CHARS[ch].kit), &rig::render(&parts, pose, yaw, scale, w, h, ox, oy))
}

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
    /// The same heroes without their weapons.
    bare: Vec<Vec<Prim>>,
    pal: Vec<Vec<[Color; 4]>>,
    world: RefCell<Target>,
    live: RefCell<Target>,
    /// Several figures may stand in one room, and a texture drawn from is rewritten for the next figure, so each of the
    /// figures drawn in a frame has its own; the pool grows to the most ever drawn in one frame.
    npc: RefCell<Vec<RefCell<Target>>>,
    npc_next: std::cell::Cell<usize>,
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
        let bare: Vec<Vec<Prim>> = CHARS.iter().map(|d| heroes::hero_parts(d.kit)).collect();
        let pal: Vec<Vec<[Color; 4]>> = CHARS.iter().map(|d| palette(d.kit)).collect();
        let mut h = Heroes {
            parts,
            bare,
            pal,
            world: RefCell::new(Target::new(WORLD.0, WORLD.1, WORLD.2, WORLD.3)),
            live: RefCell::new(Target::new(MENU.0, MENU.1, MENU.2, MENU.3)),
            npc: RefCell::new(Vec::new()),
            npc_next: std::cell::Cell::new(0),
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
        let parts = if pose.bare { &self.bare[ch] } else { &self.parts[ch] };
        let c = rig::render(parts, pose, yaw, scale, t.w, t.h, t.ox, t.oy);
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
        self.draw_in_ex(&self.world, ch, pose, facing, feet, z, 0.0, WHITE)
    }

    /// Draw a standing person who is not the hero (its own texture, so it never mixes with the hero's in a batch).
    /// `tilt` lays him over about his feet (radians), `tint` colours the picture (a hit flashes it).
    pub fn draw_npc(&self, ch: usize, pose: &Pose, facing: f32, feet: Vec2, tilt: f32, tint: Color) {
        let i = self.npc_next.get();
        self.npc_next.set(i + 1);
        if self.npc.borrow().len() <= i {
            self.npc.borrow_mut().push(RefCell::new(Target::new(WORLD.0, WORLD.1, WORLD.2, WORLD.3)));
        }
        self.draw_in_ex(&self.npc.borrow()[i], ch, pose, facing, feet, 0.0, tilt, tint);
    }

    /// A new frame: the figures' textures may be used again.
    pub fn begin_frame(&self) {
        self.npc_next.set(0);
    }

    /// Where the two hands are, as offsets from the feet in native pixels, for a figure drawn like `draw_npc`.
    pub fn hands(&self, pose: &Pose, facing: f32) -> (Vec2, Vec2) {
        let yaw = snap_yaw(std::f32::consts::FRAC_PI_2 - facing);
        let skel = rig::skeleton(pose, yaw);
        let at = |b: rig::Bone| rig::project(skel[b as usize].point(vec3(0.0, -2.0, 0.0)), WORLD_K * HERO_SIZE) * PIXEL;
        (at(rig::Bone::HandL), at(rig::Bone::HandR))
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_in_ex(
        &self,
        cell: &RefCell<Target>,
        ch: usize,
        pose: &Pose,
        facing: f32,
        feet: Vec2,
        z: f32,
        tilt: f32,
        tint: Color,
    ) -> Anchors {
        let mut t = cell.borrow_mut();
        let yaw = snap_yaw(std::f32::consts::FRAC_PI_2 - facing);
        let a = self.render(ch, pose, yaw, WORLD_K, &mut t);
        // snap to the 2x2 pixel grid so the hero never shimmers between pixel phases
        let (x, y) = (((feet.x / PIXEL).round() - t.ox) * PIXEL, ((feet.y - z) / PIXEL).round() * PIXEL - t.oy * PIXEL);
        let size = vec2(t.w as f32 * PIXEL, t.h as f32 * PIXEL);
        let params = DrawTextureParams {
            dest_size: Some(size),
            rotation: tilt,
            pivot: Some(vec2(feet.x.round(), feet.y.round())),
            ..Default::default()
        };
        draw_texture_ex(&t.tex, x, y, tint, params);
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

    /// The old druid's poses from the front and the side: `BN_POSES=/tmp/p.ppm cargo test --release dump_druid_poses`.
    #[test]
    fn dump_druid_poses() {
        let Ok(path) = std::env::var("BN_POSES") else { return };
        let ch = crate::druid::DRUID;
        let base = crate::druid::base();
        let mut cast = base;
        cast.arm[1] = rig::Arm { fwd: 2.7, out: 0.35, twist: 0.0, elbow: 1.05, grip: 0.0 };
        cast.arm[0] = rig::Arm { fwd: 1.3, out: 0.25, twist: 0.0, elbow: 0.2, grip: 0.0 };
        let mut give = base;
        give.arm[1] = rig::Arm { fwd: 1.35, out: 0.2, twist: 0.0, elbow: 0.35, grip: 0.0 };
        let flute = crate::druid::flute_pose(base, true, 0.0);
        let sit = crate::druid::sit_pose(base, 1.0);
        let sitflute = crate::druid::flute_pose(sit, true, 0.0);
        let poses = [base, cast, give, flute, sit, sitflute].map(anim::ground);
        let mut cells = Vec::new();
        for yaw in [0.0f32, 1.0, 1.57] {
            for p in &poses {
                let parts = heroes::hero_parts(CHARS[ch].kit);
                let c = rig::render(&parts, p, yaw, 0.5 * HERO_SIZE * 2.0, 200, 260, 100.0, 220.0);
                cells.push(canvas_rgba(&palette(CHARS[ch].kit), &c));
            }
        }
        write_sheet(&path, &cells, 6, 200, 260);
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

    /// The medicine man and the raider from four sides: `BN_KITS=/tmp/k.ppm cargo test --release dump_kits`.
    #[test]
    fn dump_kits() {
        let Ok(path) = std::env::var("BN_KITS") else { return };
        let k: f32 = 0.9 * HERO_SIZE;
        let (cw, chh, ox, oy) = (150, 200, 75.0, 170.0);
        let mut cells = Vec::new();
        for ch in [PRIEST, DANCER, MERLIN] {
            let mut pose = crate::druid::base();
            pose.bare = false;
            for yaw in [0.0f32, 0.8, 1.6, std::f32::consts::PI] {
                cells.push(cell(ch, &anim::ground(pose), yaw, k, cw, chh, ox, oy));
            }
        }
        for yaw in [1.57f32, 0.0] {
            for p in [0.1f32, 0.4, 0.7, 0.9] {
                cells.push(cell(SHAMAN, &anim::swing_pose(Weapon::Bow, p), yaw, k, cw, chh, ox, oy));
            }
        }
        write_sheet(&path, &cells, 4, cw, chh);
    }

    /// Arthur rolling (left, then right) and butchering: `BN_POSES=/tmp/p.ppm cargo test --release dump_poses`.
    #[test]
    fn dump_poses() {
        let Ok(path) = std::env::var("BN_POSES") else { return };
        let ch = ARTHUR;
        let k: f32 = 0.5 * HERO_SIZE;
        let (cw, chh, ox, oy) = (150, 200, 75.0, 170.0);
        let mut cells = Vec::new();
        for side in [1.0f32, -1.0] {
            for i in 0..8 {
                let pose = crate::roll_pose((i as f32 + 0.5) / 8.0, side);
                cells.push(cell(ch, &pose, 0.6, k, cw, chh, ox, oy));
            }
        }
        for i in 0..8 {
            cells.push(cell(ch, &crate::butcher::pose(i as f32 * 0.04), 0.6, k, cw, chh, ox, oy));
        }
        write_sheet(&path, &cells, 8, cw, chh);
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
