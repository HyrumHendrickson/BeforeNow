//! Nabushar's task: the tyrant's keep. Fight through the gate and the barracks hall to the throne hall and beat the
//! warlord Shamash-Dan.

use super::encounter::{Entry, Foe, Goal, Plan, Task};
use crate::characters::{GUARD, RIDER, WARLORD};
use crate::*;

/// The three rooms of the keep, in order; bit n of `ex.keep` is set once room n is won.
const KEEP: [usize; 3] = [rooms::KEEP_GATE, rooms::BARRACKS_HALL, rooms::THRONE_HALL];

impl App {
    pub(crate) fn rider_yes(&mut self) {
        self.pr.set(Flag::KeepOn);
        self.say_all(
            RIDER,
            &[
                "HE HAS BUILT A GREAT KEEP SOUTH OF THE BULL PALACE, AND FILLED IT WITH GUARDS.",
                "FIGHT THROUGH THE GATE, THE BARRACKS HALL AND INTO HIS THRONE HALL, AND BEAT HIM. THEN COME BACK, AND I WILL TEACH YOU TO RIDE, AND GIVE YOU A MARE.",
            ],
        );
    }

    /// The guards of a keep room not yet won, and the warlord in the last.
    pub(crate) fn keep_plan(&self) -> Option<Plan> {
        let n = KEEP.iter().position(|&r| r == self.room)?;
        if !self.pr.has(Flag::KeepOn) || self.pr.bit(Count::Keep, n) {
            return None;
        }
        let spots = (0..[3, 4, 2][n])
            .map(|k| vec2(400.0 + (k % 3) as f32 * 80.0, 150.0 + (k / 3) as f32 * 110.0 + (k % 2) as f32 * 40.0))
            .collect();
        Some(Plan {
            task: Task::Keep(n),
            foe: Foe::Person(GUARD),
            entry: Entry::At(spots),
            leader: (n == 2).then_some((WARLORD, vec2(480.0, 250.0), "THE WARLORD RISES FROM HIS THRONE")),
            goal: Goal::Beat,
        })
    }

    pub(crate) fn keep_won(&mut self, n: usize) {
        self.pr.set_bit(Count::Keep, n);
        self.say(match n {
            0 => "THE GATE IS TAKEN. THE BARRACKS LIE SOUTH",
            1 => "THE BARRACKS ARE CLEARED. THE THRONE HALL LIES SOUTH",
            _ => "THE WARLORD IS DEFEATED. TELL NABUSHAR",
        });
    }
}
