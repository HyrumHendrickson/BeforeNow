//! Combat: weapons and the shape of each swing, what every foe shares (`foe`), and missiles (`missile`).
//!
//! The weapon art lives in `heroes.rs` (it is part of the rig, held in the right hand) and the swing is
//! animated by `anim.rs`. The hero's side (hearts, blows taken, the swing that lands) is `app/fight.rs`.

pub mod foe;
pub mod missile;

pub use foe::{Foe, Vitals};
pub use missile::Missile;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weapon {
    Axe,
    Gladius,
    Khopesh,
    Staff,
    Spear,
    Longsword,
    /// A knotted oak club: Arthur's first weapon.
    Club,
    /// Drawn and loosed: the swing is the draw and release of an arrow (the arrow is a `Missile`).
    Bow,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motion {
    Slash,
    Thrust,
}

impl Weapon {
    /// Seconds a full swing takes.
    pub fn duration(self) -> f32 {
        match self {
            Weapon::Axe => 0.62,
            Weapon::Gladius => 0.46,
            Weapon::Khopesh => 0.54,
            Weapon::Staff => 0.60,
            Weapon::Spear => 0.64,
            Weapon::Longsword => 0.5,
            Weapon::Club => 0.56,
            Weapon::Bow => 1.3,
        }
    }

    pub fn motion(self) -> Motion {
        match self {
            Weapon::Axe | Weapon::Khopesh | Weapon::Staff | Weapon::Longsword | Weapon::Club => Motion::Slash,
            Weapon::Gladius | Weapon::Spear | Weapon::Bow => Motion::Thrust,
        }
    }

    /// Distance from the grip to the tip, in model units.
    pub fn length(self) -> f32 {
        match self {
            Weapon::Axe => 40.0,
            Weapon::Gladius => 33.0,
            Weapon::Khopesh => 36.0,
            Weapon::Staff => 46.0,
            Weapon::Spear => 52.0,
            Weapon::Longsword => 42.0,
            Weapon::Club => 36.0,
            Weapon::Bow => 30.0,
        }
    }

    /// Where along the weapon (0 = grip, 1 = tip) the motion trail starts.
    pub fn trail_start(self) -> f32 {
        match self.motion() {
            Motion::Slash => 0.45,
            Motion::Thrust => 0.78,
        }
    }
}
