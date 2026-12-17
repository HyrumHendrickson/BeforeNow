//! Bennelong's trial: the sharks in the shallows of Shell Beach, and wading into the water to meet them.

use super::encounter::{Entry, Foe, Goal, Plan, Task};
use crate::characters::ELDER;
use crate::creatures::Species;
use crate::*;

/// Sharks to kill.
pub(crate) const NEED: u16 = 4;
/// How the hero's speed falls while wading.
pub const WADE_SLOW: f32 = 0.62;

impl App {
    pub(crate) fn elder_yes(&mut self) {
        self.pr.set(Flag::SharkOn);
        self.here.encounter_due = true;
        self.say_all(
            ELDER,
            &[
                "FOUR OF THEM. WADE INTO THE SHALLOW WATER ON THE SHORE, WHERE YOU CAN STILL FEEL THE SAND. THE DEEP WATER WILL TAKE YOU.",
                "STRIKE THEM WHEN THEY COME CLOSE. COME BACK TO ME WHEN IT IS DONE, AND I WILL TEACH YOU TO SAIL.",
            ],
        );
    }

    /// The hero wades where the water is over his feet (the sharks hunt him there, in `creatures`).
    pub(crate) fn wade_step(&mut self, room: &Room, hero: Vec2) {
        self.player.wading = room.depth(hero.x, hero.y) > 1.0;
    }

    /// The sharks still to kill, out in the deep water of Shell Beach.
    pub(crate) fn shark_plan(&self, room: &Room) -> Option<Plan> {
        if self.room != rooms::SHELL_BEACH || !self.pr.has(Flag::SharkOn) || self.pr.get(Count::Sharks) >= NEED {
            return None;
        }
        let spots = (0..(NEED - self.pr.get(Count::Sharks)) as i32)
            .filter_map(|k| {
                (0..40).find_map(|tries| {
                    let r = |s: i32| canvas::rnd(k * 41 + tries, s, 57);
                    let p = vec2(790.0 + r(1) * 140.0, 120.0 + r(2) * 320.0);
                    (room.depth(p.x, p.y) > 8.0).then_some(p)
                })
            })
            .collect();
        Some(Plan {
            task: Task::Sharks,
            foe: Foe::Animal(Species::Shark),
            entry: Entry::At(spots),
            leader: None,
            goal: Goal::Beat,
        })
    }

    pub(crate) fn sharks_fell(&mut self, n: usize) {
        self.pr.put(Count::Sharks, self.pr.get(Count::Sharks) + n as u16);
        if self.pr.get(Count::Sharks) >= NEED {
            self.say("THE SHALLOWS ARE CLEAR. TELL BENNELONG");
        } else {
            self.say(&format!("SHARK SLAIN: {} OF {NEED}", self.pr.get(Count::Sharks)));
        }
    }
}
