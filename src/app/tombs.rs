//! The priest's task: cleanse the two tombs of raiders, then follow the robbers' three trails, win back a treasure from each
//! band and return all three to the Valley of the Sleepers.

use super::encounter::{Entry, Foe, Goal, Plan, Task};
use crate::characters::{PRIEST, RAIDER};
use crate::folk;
use crate::*;

/// The tombs to cleanse (bits 0 and 1 of `ex.tombs`), and where each robber band took its treasure (bit n of `freed`
/// and `delivered`).
const TOMBS: [usize; 2] = [rooms::GREAT_PEAKS, rooms::VALLEY_OF_SLEEPERS];
const LOOT: [(usize, Vec2); 3] = [
    (rooms::REED_LANDING, vec2(600.0, 390.0)),
    (rooms::GREAT_RIVER, vec2(620.0, 330.0)),
    (rooms::HALL_OF_PILLARS, vec2(600.0, 420.0)),
];
/// Where the treasures go: the middle of the Valley of the Sleepers, three plinths side by side.
const HOME: Vec2 = vec2(480.0, 400.0);
const REACH: f32 = 28.0;

fn plinth(room: &Room, i: usize) -> Vec2 {
    folk::free_near(room, HOME + vec2((i as f32 - 1.0) * 44.0, 0.0))
}

impl App {
    /// Both tombs are clean: the robbers' trails begin.
    fn hunting_trails(&self) -> bool {
        self.pr.has(Flag::TombOn) && self.pr.get(Count::Tombs) == 3
    }

    pub(crate) fn priest_yes(&mut self) {
        self.pr.set(Flag::TombOn);
        self.say_all(
            PRIEST,
            &[
                "GO TO THE GREAT PEAKS AND THE VALLEY OF THE SLEEPERS, AND DRIVE OUT EVERY ROBBER.",
                "WHEN BOTH TOMBS ARE CLEAN, THE ROBBERS' TRAILS WILL SHOW. COME BACK TO ME ANY TIME.",
            ],
        );
    }

    /// Robbers in a tomb not yet cleansed, or a band on a trail not yet broken.
    pub(crate) fn tomb_plan(&self) -> Option<Plan> {
        if !self.pr.has(Flag::TombOn) {
            return None;
        }
        let tomb = TOMBS.iter().position(|&r| r == self.room).filter(|&t| !self.pr.bit(Count::Tombs, t));
        let trail = LOOT
            .iter()
            .position(|&(r, _)| r == self.room)
            .filter(|&l| self.hunting_trails() && !self.pr.bit(Count::Freed, l));
        let (task, n) = match (tomb, trail) {
            (Some(t), _) => (Task::Tomb(t), 3),
            (_, Some(l)) => (Task::Trail(l), 2),
            _ => return None,
        };
        let spots = (0..n).map(|k| vec2(220.0 + k as f32 * 250.0, 190.0 + (k % 2) as f32 * 170.0)).collect();
        Some(Plan { task, foe: Foe::Person(RAIDER), entry: Entry::At(spots), leader: None, goal: Goal::Beat })
    }

    pub(crate) fn tomb_won(&mut self, t: usize) {
        self.pr.set_bit(Count::Tombs, t);
        self.say(if self.pr.get(Count::Tombs) == 3 {
            "BOTH TOMBS ARE CLEAN. THE ROBBERS' TRAILS NOW LEAD AWAY"
        } else {
            "THE TOMB IS CLEANSED. THERE IS ANOTHER"
        });
    }

    pub(crate) fn trail_won(&mut self, room: &Room, l: usize) {
        self.pr.set_bit(Count::Freed, l);
        self.tasks.loot[l] = Some((self.room, folk::free_near(room, LOOT[l].1)));
        self.say("THE BAND IS BROKEN. TAKE THE TREASURE BACK TO THE VALLEY OF THE SLEEPERS");
    }

    /// As the hero comes into a room: treasures already home stand on their plinths, and a freed one that is not
    /// carried lies where its band dropped it (the places are cleared on load).
    pub(crate) fn tomb_step(&mut self, room: &Room) {
        if !self.pr.has(Flag::TombOn) || self.tasks.tomb_in == Some(self.room) {
            return;
        }
        self.tasks.tomb_in = Some(self.room);
        if self.room == rooms::VALLEY_OF_SLEEPERS {
            for l in 0..3 {
                if self.pr.bit(Count::Delivered, l) {
                    self.tasks.loot[l] = Some((self.room, plinth(room, l)));
                }
            }
        }
        if let Some(l) = LOOT.iter().position(|&(r, _)| r == self.room) {
            if self.pr.bit(Count::Freed, l) && !self.pr.bit(Count::Delivered, l) && self.tasks.held_loot != Some(l) {
                self.tasks.loot[l].get_or_insert((self.room, folk::free_near(room, LOOT[l].1)));
            }
        }
    }

    /// Grab key: lift a treasure, set it down, or lay it on its plinth.
    pub(crate) fn tomb_tap(&mut self, room: &Room, hero: Vec2) -> bool {
        if !self.pr.has(Flag::TombOn) {
            return false;
        }
        if let Some(l) = self.tasks.held_loot {
            if self.room == rooms::VALLEY_OF_SLEEPERS {
                self.pr.set_bit(Count::Delivered, l);
                self.tasks.loot[l] = Some((self.room, plinth(room, l)));
                self.tasks.held_loot = None;
                self.player.treasure = false;
                if self.pr.get(Count::Delivered) == 7 {
                    self.say("ALL THREE TREASURES ARE HOME. TELL THE PRIEST");
                } else {
                    self.say(&format!("TREASURE RETURNED: {} OF 3", self.pr.get(Count::Delivered).count_ones()));
                }
            } else {
                self.tasks.loot[l] = Some((self.room, hero));
                self.tasks.held_loot = None;
                self.player.treasure = false;
            }
            return true;
        }
        let near = (0..3).find(|&l| {
            !self.pr.bit(Count::Delivered, l)
                && self.tasks.loot[l].is_some_and(|(r, p)| r == self.room && (p - hero).length() < REACH)
        });
        if let Some(l) = near {
            self.tasks.held_loot = Some(l);
            self.tasks.loot[l] = None;
            self.player.treasure = true;
            return true;
        }
        false
    }
}
