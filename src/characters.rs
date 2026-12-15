//! The figures of the world: Arthur, the one playable hero, and the four other kits that now stand in the world as
//! folk (see `Room::folk`). Names, weapons, palettes and the textures they are rendered into.
//!
//! A hero is a set of parts on a skeleton (see `heroes.rs` and `rig.rs`). Every frame the current pose is
//! rendered into a small canvas, coloured with the hero's palette and drawn as a texture.

use crate::art::*;
use crate::combat::Weapon;
use crate::heroes;
use crate::rig::{self, Pose, Prim};
use macroquad::prelude::*;
use std::cell::RefCell;

pub const CHAR_COUNT: usize = 26;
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
    Viking,
    Roman,
    Egyptian,
    Druid,
    Greek,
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
    Maori,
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
    CharDef { name: "LEIF", weapon: Weapon::Axe, kit: Kit::Viking },
    CharDef { name: "GAIUS", weapon: Weapon::Gladius, kit: Kit::Roman },
    CharDef { name: "THUTMOSE", weapon: Weapon::Khopesh, kit: Kit::Egyptian },
    CharDef { name: "VERCINGETORIX", weapon: Weapon::Staff, kit: Kit::Druid },
    CharDef { name: "ALEXANDER", weapon: Weapon::Spear, kit: Kit::Greek },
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
    CharDef { name: "TE ARIKI", weapon: Weapon::Spear, kit: Kit::Maori },
    CharDef { name: "MERLIN", weapon: Weapon::Staff, kit: Kit::Wizard },
    CharDef { name: "GUARD", weapon: Weapon::Spear, kit: Kit::Guard },
    CharDef { name: "SHAMASH-DAN", weapon: Weapon::Axe, kit: Kit::Warlord },
    CharDef { name: "ARTHUR", weapon: Weapon::Longsword, kit: Kit::Crowned },
    CharDef { name: "ARTHUR", weapon: Weapon::Club, kit: Kit::Crowned },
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
        if !matches!(
            (kit, part),
            (Kit::Egyptian, Blue)
                | (Kit::Greek, Blue)
                | (Kit::Roman, Red)
                | (Kit::Shaman, Blue)
                | (Kit::Shaman, Red)
                | (Kit::Raider, Red)
                | (Kit::Elder, Red)
                | (Kit::Sage, Red)
                | (Kit::Sage, Blue)
        ) {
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
        Kit::Sage => match part {
            Skin => (232, 190, 150),
            Lip => (192, 112, 100),
            Hair => (234, 234, 238),
            Top => (58, 130, 118),
            Over => (232, 214, 170),
            Bottom => (46, 104, 100),
            Boot => (44, 40, 52),
            Accent => (190, 60, 48),
            Metal => (190, 196, 206),
            Gold => (226, 184, 80),
            Wood => (132, 92, 54),
            Cape => (40, 92, 98),
            Fur => (236, 236, 240),
            Leather => (88, 62, 44),
            Red => (190, 60, 48),
            Blue => (60, 96, 150),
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
        Kit::King | Kit::Crowned => match part {
            Skin => (224, 176, 136),
            Lip => (184, 100, 90),
            Hair => (112, 78, 48),
            Top => (40, 78, 156),
            Over => (40, 78, 156),
            Bottom => (88, 66, 52),
            Boot => (74, 50, 36),
            Accent => (232, 188, 70),
            Metal => (176, 184, 198),
            Gold => (236, 192, 72),
            Wood => (132, 92, 54),
            Cape => (160, 28, 40),
            Fur => (226, 224, 216),
            Leather => (112, 74, 46),
            Red => (200, 36, 52),
            _ => (200, 200, 200),
        },
        Kit::Shaman => match part {
            Skin => (168, 112, 78),
            Lip => (140, 82, 66),
            Hair => (26, 22, 28),
            Top => (206, 160, 104),
            Over => (150, 104, 64),
            Bottom => (190, 146, 94),
            Boot => (142, 98, 62),
            Accent => (184, 46, 36),
            Metal => (176, 182, 194),
            Gold => (216, 176, 80),
            Wood => (124, 88, 52),
            Cape => (70, 92, 140),
            Fur => (214, 206, 190),
            Leather => (118, 80, 50),
            Blue => (44, 150, 168),
            Red => (190, 40, 34),
            _ => (200, 200, 200),
        },
        Kit::Raider => match part {
            Skin => (156, 100, 68),
            Lip => (130, 76, 62),
            Hair => (20, 18, 24),
            Top => (156, 64, 42),
            Over => (120, 78, 50),
            Bottom => (106, 72, 48),
            Boot => (88, 60, 42),
            Accent => (214, 170, 66),
            Metal => (176, 170, 160),
            Gold => (196, 160, 70),
            Wood => (118, 82, 48),
            Cape => (60, 54, 70),
            Fur => (190, 176, 150),
            Leather => (104, 70, 46),
            Red => (200, 40, 32),
            _ => (200, 200, 200),
        },
        Kit::Priest => match part {
            Skin => (190, 130, 90),
            Lip => (156, 92, 74),
            Hair => (30, 26, 28),
            Top => (244, 240, 226),
            Over => (232, 228, 210),
            Bottom => (244, 240, 226),
            Boot => (150, 108, 64),
            Accent => (44, 100, 170),
            Metal => (190, 196, 206),
            Gold => (232, 190, 74),
            Wood => (126, 88, 52),
            Cape => (214, 160, 70),
            Fur => (214, 164, 72),
            Leather => (96, 66, 44),
            _ => (200, 200, 200),
        },
        Kit::Maori => match part {
            Skin => (176, 120, 84),
            Lip => (140, 86, 68),
            Hair => (20, 18, 22),
            Top => (190, 150, 90),
            Over => (60, 50, 44),
            Bottom => (176, 140, 84),
            Boot => (140, 96, 60),
            Accent => (30, 24, 28),
            Metal => (190, 196, 206),
            Gold => (226, 184, 80),
            Wood => (124, 88, 52),
            Cape => (84, 72, 56),
            Fur => (230, 226, 214),
            Leather => (96, 66, 44),
            _ => (200, 200, 200),
        },
        Kit::Guard => match part {
            Skin => (196, 142, 104),
            Lip => (160, 92, 78),
            Hair => (30, 24, 26),
            Top => (156, 50, 44),
            Over => (58, 48, 46),
            Bottom => (126, 44, 38),
            Boot => (70, 50, 38),
            Accent => (206, 164, 66),
            Metal => (176, 182, 190),
            Gold => (214, 172, 70),
            Wood => (126, 88, 52),
            Cape => (90, 36, 34),
            Fur => (210, 200, 180),
            Leather => (96, 66, 44),
            _ => (200, 200, 200),
        },
        Kit::Warlord => match part {
            Skin => (176, 118, 84),
            Lip => (146, 84, 70),
            Hair => (18, 14, 20),
            Top => (76, 40, 118),
            Over => (238, 198, 84),
            Bottom => (62, 34, 100),
            Boot => (60, 44, 36),
            Accent => (236, 194, 72),
            Metal => (190, 196, 206),
            Gold => (240, 200, 80),
            Wood => (126, 88, 52),
            Cape => (120, 26, 42),
            Fur => (210, 200, 180),
            Leather => (96, 66, 44),
            _ => (200, 200, 200),
        },
        Kit::Wizard => match part {
            Skin => (226, 180, 142),
            Lip => (186, 106, 94),
            Hair => (232, 234, 240),
            Top => (52, 62, 140),
            Over => (226, 196, 90),
            Bottom => (44, 52, 120),
            Boot => (70, 50, 40),
            Accent => (226, 196, 90),
            Metal => (190, 196, 206),
            Gold => (232, 196, 90),
            Wood => (120, 84, 50),
            Cape => (40, 48, 110),
            Fur => (236, 238, 244),
            Leather => (96, 66, 44),
            _ => (200, 200, 200),
        },
        Kit::Senator => match part {
            Skin => (224, 174, 136),
            Lip => (184, 102, 92),
            Hair => (200, 200, 206),
            Top => (240, 236, 224),
            Over => (230, 224, 206),
            Bottom => (238, 232, 216),
            Boot => (118, 82, 52),
            Accent => (122, 40, 96),
            Metal => (190, 196, 206),
            Gold => (226, 184, 80),
            Wood => (126, 88, 52),
            Cape => (238, 232, 218),
            Fur => (200, 200, 206),
            Leather => (110, 76, 48),
            _ => (200, 200, 200),
        },
        Kit::Sensei => match part {
            Skin => (232, 190, 150),
            Lip => (190, 110, 98),
            Hair => (60, 58, 66),
            Top => (40, 56, 108),
            Over => (236, 232, 222),
            Bottom => (84, 88, 104),
            Boot => (60, 44, 36),
            Accent => (184, 52, 44),
            Metal => (190, 196, 206),
            Gold => (226, 184, 80),
            Wood => (136, 96, 58),
            Cape => (40, 56, 108),
            Fur => (170, 170, 176),
            Leather => (80, 56, 40),
            _ => (200, 200, 200),
        },
        Kit::Monk => match part {
            Skin => (176, 120, 82),
            Lip => (146, 88, 70),
            Hair => (30, 26, 28),
            Top => (230, 130, 30),
            Over => (214, 110, 26),
            Bottom => (230, 130, 30),
            Boot => (140, 96, 60),
            Accent => (122, 62, 40),
            Metal => (190, 196, 206),
            Gold => (226, 184, 80),
            Wood => (124, 88, 52),
            Cape => (214, 110, 26),
            Fur => (220, 214, 200),
            Leather => (96, 66, 44),
            _ => (200, 200, 200),
        },
        Kit::Horseman => match part {
            Skin => (206, 152, 110),
            Lip => (170, 98, 84),
            Hair => (36, 28, 30),
            Top => (168, 84, 44),
            Over => (230, 196, 118),
            Bottom => (140, 66, 40),
            Boot => (80, 54, 38),
            Accent => (44, 82, 160),
            Metal => (190, 196, 206),
            Gold => (226, 184, 80),
            Wood => (126, 88, 52),
            Cape => (120, 50, 40),
            Fur => (210, 200, 180),
            Leather => (96, 66, 44),
            _ => (200, 200, 200),
        },
        Kit::Thinker => match part {
            Skin => (226, 178, 140),
            Lip => (186, 104, 92),
            Hair => (222, 222, 226),
            Top => (238, 230, 208),
            Over => (226, 216, 190),
            Bottom => (238, 230, 208),
            Boot => (122, 86, 54),
            Accent => (60, 92, 156),
            Metal => (190, 196, 206),
            Gold => (226, 184, 80),
            Wood => (128, 90, 54),
            Cape => (226, 216, 190),
            Fur => (232, 232, 236),
            Leather => (110, 76, 48),
            _ => (200, 200, 200),
        },
        Kit::Youth => match part {
            Skin => (170, 112, 76),
            Lip => (140, 82, 66),
            Hair => (18, 16, 22),
            Top => (240, 236, 224),
            Over => (232, 226, 210),
            Bottom => (196, 52, 44),
            Boot => (122, 86, 54),
            Accent => (44, 140, 120),
            Metal => (176, 170, 160),
            Gold => (214, 170, 66),
            Wood => (124, 88, 52),
            Cape => (232, 226, 210),
            Fur => (200, 190, 170),
            Leather => (104, 70, 46),
            _ => (200, 200, 200),
        },
        Kit::Jaguar => match part {
            Skin => (160, 104, 70),
            Lip => (132, 78, 62),
            Hair => (20, 18, 24),
            Top => (214, 158, 66),
            Over => (58, 40, 28),
            Bottom => (214, 158, 66),
            Boot => (74, 52, 36),
            Accent => (44, 140, 120),
            Metal => (176, 170, 160),
            Gold => (214, 170, 66),
            Wood => (118, 82, 48),
            Cape => (58, 40, 28),
            Fur => (222, 170, 76),
            Leather => (96, 64, 42),
            _ => (200, 200, 200),
        },
        Kit::Tyrant => match part {
            Skin => (166, 108, 72),
            Lip => (136, 80, 64),
            Hair => (20, 18, 24),
            Top => (176, 40, 40),
            Over => (230, 190, 70),
            Bottom => (176, 40, 40),
            Boot => (74, 52, 36),
            Accent => (44, 150, 128),
            Metal => (176, 170, 160),
            Gold => (236, 192, 70),
            Wood => (118, 82, 48),
            Cape => (160, 30, 40),
            Fur => (222, 170, 76),
            Leather => (96, 64, 42),
            _ => (200, 200, 200),
        },
        Kit::Elder => match part {
            Skin => (112, 74, 52),
            Lip => (96, 58, 46),
            Hair => (214, 212, 208),
            Top => (146, 98, 62),
            Over => (126, 84, 54),
            Bottom => (146, 98, 62),
            Boot => (112, 74, 52),
            Accent => (176, 70, 36),
            Metal => (176, 170, 160),
            Gold => (214, 160, 70),
            Wood => (124, 88, 52),
            Cape => (120, 78, 50),
            Fur => (218, 214, 206),
            Leather => (110, 74, 48),
            Red => (176, 70, 36),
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
    /// figures drawn in a frame has its own.
    npc: Vec<RefCell<Target>>,
    npc_next: std::cell::Cell<usize>,
    still: Vec<Texture2D>,
}

/// Heroes are rendered at half resolution and drawn at twice the size, so every art pixel is a 2x2 block.
/// Heroes are drawn at this fraction of the model's size: a short, stocky body with a big head.
const HERO_SIZE: f32 = 0.9;

/// How many figures other than the hero can be drawn in one frame.
const NPC_TARGETS: usize = 8;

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
            npc: (0..NPC_TARGETS).map(|_| RefCell::new(Target::new(WORLD.0, WORLD.1, WORLD.2, WORLD.3))).collect(),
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
        self.npc_next.set((i + 1) % NPC_TARGETS);
        self.draw_in_ex(&self.npc[i], ch, pose, facing, feet, 0.0, tilt, tint);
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

    #[test]
    fn facings_snap_to_thirty_two_directions() {
        let step = std::f32::consts::TAU / FACINGS;
        assert_eq!(snap_yaw(0.2 * step), 0.0);
        assert!((snap_yaw(0.6 * step) - step).abs() < 1e-6);
        let distinct: std::collections::BTreeSet<i32> =
            (0..3600).map(|d| (snap_yaw(d as f32 * 0.1_f32.to_radians()) / step).round() as i32 % 32).collect();
        assert_eq!(distinct.len() as f32, FACINGS);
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
