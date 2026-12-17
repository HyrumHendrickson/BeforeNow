//! The priest's task: cleanse the two tombs of raiders, then follow the robbers' three trails, win back a treasure from each
//! band and return all three to the Valley of the Sleepers.

use crate::characters::{PRIEST, RAIDER};
use crate::folk::{self, Folk};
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
        self.ex.tomb_on && self.ex.tombs == 3
    }

    pub(crate) fn priest_talk(&mut self, i: usize) {
        let ch = PRIEST;
        let d = self.ex.delivered;
        if self.ex.religion && self.arms < 2 {
            self.say_as(ch, "YOU MUST CLAIM YOUR INHERITANCE ON THE ISLE OF THE GIANTS.");
        } else if self.ex.religion {
            self.say_as(ch, "THE GODS WALK WITH YOU, KING. GO IN PEACE.");
        } else if d == 7 {
            self.ex.religion = true;
            let mut lines = vec![
                "YOU HAVE GIVEN THE DEAD BACK THEIR TREASURE, AND ASKED NOTHING FOR IT. THE GODS SEE THIS.",
                "YOU WILL RETURN YOUR PEOPLE TO SAVE THEM.",
                "THIS IS IN SIMILITUDE OF THE GOD WHO WILL SAVE ALL MEN.",
            ];
            if self.arms < 2 {
                lines.push("YOU MUST CLAIM YOUR INHERITANCE ON THE ISLE OF THE GIANTS.");
            }
            self.say_all(ch, &lines);
        } else if self.hunting_trails() {
            self.say_as(
                ch,
                "THE ROBBERS SPLIT THREE WAYS WITH THE TREASURE: TO THE DELTA, THE GREAT RIVER, AND THE PILLARS. BRING EACH BACK TO THE VALLEY OF THE SLEEPERS.",
            );
        } else if self.ex.tomb_on {
            self.say_as(
                ch,
                "THE ROBBERS STILL DEFILE THE TOMBS. CLEANSE THE GREAT PEAKS AND THE VALLEY OF THE SLEEPERS.",
            );
        } else {
            self.say_as(
                ch,
                "ROBBERS HAVE BROKEN INTO THE TOMBS OF THE DEAD. THE GODS WILL NOT SPEAK THROUGH ME WHILE THEIR HOUSES ARE DEFILED. WILL YOU CLEANSE THEM?",
            );
            self.ask = Some((i, 0));
        }
    }

    pub(crate) fn priest_yes(&mut self) {
        self.ex.tomb_on = true;
        self.say_all(
            PRIEST,
            &[
                "GO TO THE GREAT PEAKS AND THE VALLEY OF THE SLEEPERS, AND DRIVE OUT EVERY ROBBER.",
                "WHEN BOTH TOMBS ARE CLEAN, THE ROBBERS' TRAILS WILL SHOW. COME BACK TO ME ANY TIME.",
            ],
        );
    }

    /// Spawn robbers as the hero enters a room, and notice when a band has been beaten.
    pub(crate) fn tomb_step(&mut self, room: &Room) {
        if !self.ex.tomb_on {
            return;
        }
        let tomb = TOMBS.iter().position(|&r| r == self.room);
        let loot = LOOT.iter().position(|&(r, _)| r == self.room);
        if self.tomb_in != Some(self.room) {
            self.tomb_in = Some(self.room);
            let n = match (tomb, loot) {
                (Some(t), _) if self.ex.tombs & (1 << t) == 0 => 3,
                (_, Some(l)) if self.ex.tombs == 3 && self.ex.freed & (1 << l) == 0 => 2,
                _ => 0,
            };
            self.tomb_hostile = n > 0;
            for k in 0..n {
                let want = vec2(220.0 + k as f32 * 250.0, 190.0 + (k % 2) as f32 * 170.0);
                let mut r = Folk::new(RAIDER, folk::free_near(room, want));
                r.challenge();
                self.folk.push(r);
            }
            // treasures already home stand on their plinths again (the slots are cleared on load)
            if self.room == rooms::VALLEY_OF_SLEEPERS {
                for l in 0..3 {
                    if self.ex.delivered & (1 << l) != 0 {
                        self.loot[l] = Some((self.room, plinth(room, l)));
                    }
                }
            }
            // a freed treasure that is not carried lies where its band dropped it
            if let Some(l) = loot {
                if self.ex.freed & (1 << l) != 0 && self.ex.delivered & (1 << l) == 0 && self.held_loot != Some(l) {
                    self.loot[l].get_or_insert((self.room, folk::free_near(room, LOOT[l].1)));
                }
            }
        }
        self.folk.retain(|f| !(f.ch == RAIDER && f.gone()));
        if !self.tomb_hostile || self.folk.iter().any(|f| f.ch == RAIDER && !f.beaten) {
            return;
        }
        self.tomb_hostile = false;
        if let Some(t) = tomb {
            self.ex.tombs |= 1 << t;
            if self.ex.tombs == 3 {
                self.say("BOTH TOMBS ARE CLEAN. THE ROBBERS' TRAILS NOW LEAD AWAY");
            } else {
                self.say("THE TOMB IS CLEANSED. THERE IS ANOTHER");
            }
        } else if let Some(l) = loot {
            self.ex.freed |= 1 << l;
            self.loot[l] = Some((self.room, folk::free_near(room, LOOT[l].1)));
            self.say("THE BAND IS BROKEN. TAKE THE TREASURE BACK TO THE VALLEY OF THE SLEEPERS");
        }
    }

    /// Grab key: lift a treasure, set it down, or lay it on its plinth.
    pub(crate) fn tomb_tap(&mut self, room: &Room, hero: Vec2) -> bool {
        if !self.ex.tomb_on {
            return false;
        }
        if let Some(l) = self.held_loot {
            if self.room == rooms::VALLEY_OF_SLEEPERS {
                self.ex.delivered |= 1 << l;
                self.loot[l] = Some((self.room, plinth(room, l)));
                self.held_loot = None;
                self.player.treasure = false;
                if self.ex.delivered == 7 {
                    self.say("ALL THREE TREASURES ARE HOME. TELL THE PRIEST");
                } else {
                    self.say(&format!("TREASURE RETURNED: {} OF 3", self.ex.delivered.count_ones()));
                }
            } else {
                self.loot[l] = Some((self.room, hero));
                self.held_loot = None;
                self.player.treasure = false;
            }
            return true;
        }
        let near = (0..3).find(|&l| {
            self.ex.delivered & (1 << l) == 0
                && self.loot[l].is_some_and(|(r, p)| r == self.room && (p - hero).length() < REACH)
        });
        if let Some(l) = near {
            self.held_loot = Some(l);
            self.loot[l] = None;
            self.player.treasure = true;
            return true;
        }
        false
    }
}
