//! Weapons: which hero carries what, and the shape of each swing.
//!
//! The weapon art lives in `heroes.rs` (it is part of the rig, held in the right hand) and the swing is
//! animated by `anim.rs`; this module only holds the facts both need.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weapon {
    Axe,
    Gladius,
    Khopesh,
    Staff,
    Spear,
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
        }
    }

    pub fn motion(self) -> Motion {
        match self {
            Weapon::Axe | Weapon::Khopesh | Weapon::Staff => Motion::Slash,
            Weapon::Gladius | Weapon::Spear => Motion::Thrust,
        }
    }

    /// Distance from the grip to the tip, in model units.
    pub fn length(self) -> f32 {
        match self {
            Weapon::Axe => 40.0,
            Weapon::Gladius => 33.0,
            Weapon::Khopesh => 36.0,
            Weapon::Staff => 76.0,
            Weapon::Spear => 98.0,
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
