//! The boat journey between two docks: the hero walks aboard, the boat sails off, the room changes, the boat
//! glides into the far dock and the hero steps ashore. This module holds the timings and the state;
//! `main.rs` drives it each frame.

use macroquad::prelude::Vec2;

/// How far (art pixels) a boat travels out of sight and comes in from.
pub const SAIL_DIST: f32 = 560.0;
pub const SAIL_SECS: f32 = 2.4;
pub const ARRIVE_SECS: f32 = 2.4;
/// The screen goes dark for the last part of the sail and the first part of the arrival.
const DARK_SECS: f32 = 0.6;
/// Walking speed aboard and ashore, in render pixels per second.
pub const BOARD_SPEED: f32 = 150.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    /// Walking from the pier into the boat.
    Embark,
    /// The boat leaves.
    Sail,
    /// The boat comes into the far dock.
    Arrive,
    /// Walking from the boat onto the pier.
    Disembark,
}

#[derive(Clone, Debug)]
pub struct Voyage {
    pub stage: Stage,
    pub t: f32,
    /// The dock (in the room being shown) that the boat belongs to.
    pub dock: usize,
    /// Where it is going: (room, dock).
    pub to: (usize, usize),
    /// Where a save made right now should put the hero: (room, render position).
    pub save_at: (usize, Vec2),
}

impl Voyage {
    pub fn new(dock: usize, to: (usize, usize), save_at: (usize, Vec2)) -> Voyage {
        Voyage { stage: Stage::Embark, t: 0.0, dock, to, save_at }
    }

    /// How far the boat is from its berth, along its `out` direction (art pixels).
    pub fn offset(&self) -> f32 {
        match self.stage {
            Stage::Sail => {
                let s = (self.t / SAIL_SECS).clamp(0.0, 1.0);
                SAIL_DIST * s * s
            }
            Stage::Arrive => {
                let s = (self.t / ARRIVE_SECS).clamp(0.0, 1.0);
                SAIL_DIST * (1.0 - s) * (1.0 - s)
            }
            _ => 0.0,
        }
    }

    /// How black the screen is, 0..1.
    pub fn darkness(&self) -> f32 {
        match self.stage {
            Stage::Sail => ((self.t - (SAIL_SECS - DARK_SECS)) / DARK_SECS).clamp(0.0, 1.0),
            Stage::Arrive => (1.0 - self.t / DARK_SECS).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }
}

/// The gentle rocking of a boat, in art pixels, at time `t`.
pub fn bob(t: f32) -> f32 {
    (t * 2.3).sin() * 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(stage: Stage, t: f32) -> Voyage {
        Voyage { stage, t, dock: 0, to: (1, 0), save_at: (0, Vec2::ZERO) }
    }

    #[test]
    fn the_boat_leaves_and_arrives_smoothly() {
        assert_eq!(v(Stage::Sail, 0.0).offset(), 0.0);
        assert_eq!(v(Stage::Sail, SAIL_SECS).offset(), SAIL_DIST);
        assert_eq!(v(Stage::Arrive, 0.0).offset(), SAIL_DIST);
        assert_eq!(v(Stage::Arrive, ARRIVE_SECS).offset(), 0.0);
        // it speeds up leaving and slows down arriving
        let mut last = 0.0;
        for i in 1..=24 {
            let o = v(Stage::Sail, i as f32 * 0.1).offset();
            assert!(o > last);
            last = o;
        }
        let mut last = SAIL_DIST + 1.0;
        for i in 1..=24 {
            let o = v(Stage::Arrive, i as f32 * 0.1).offset();
            assert!(o < last);
            last = o;
        }
    }

    #[test]
    fn the_screen_is_dark_while_the_room_changes() {
        assert_eq!(v(Stage::Sail, 0.5).darkness(), 0.0);
        assert!((v(Stage::Sail, SAIL_SECS).darkness() - 1.0).abs() < 1e-5);
        assert!((v(Stage::Arrive, 0.0).darkness() - 1.0).abs() < 1e-5);
        assert_eq!(v(Stage::Arrive, 1.0).darkness(), 0.0);
        assert_eq!(v(Stage::Embark, 0.0).darkness(), 0.0);
    }
}
