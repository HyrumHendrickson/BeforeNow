//! Nabushar's task: the tyrant's keep. Fight through the gate and the barracks hall to the throne hall and beat the
//! warlord Shamash-Dan.

use crate::characters::{GUARD, RIDER, WARLORD};
use crate::folk::{self, Folk};
use crate::*;

/// The three rooms of the keep, in order; bit n of `ex.keep` is set once room n is won.
const KEEP: [usize; 3] = [rooms::KEEP_GATE, rooms::BARRACKS_HALL, rooms::THRONE_HALL];

impl App {
    pub(crate) fn rider_talk(&mut self, i: usize) {
        let ch = RIDER;
        if self.ex.ride {
            self.say_as(ch, "TREAT HER WELL, AND SHE WILL CARRY YOU TO THE EDGE OF THE WORLD.");
        } else if self.ex.keep == 7 {
            self.teach_riding(i);
        } else if self.ex.keep_on {
            self.say_as(
                ch,
                "THE WARLORD SHAMASH-DAN STILL SITS IN HIS KEEP, SOUTH OF THE BULL PALACE. FIGHT YOUR WAY THROUGH THE GATE AND THE BARRACKS TO HIS THRONE HALL.",
            );
        } else {
            self.say_as(
                ch,
                "I BREED THE FASTEST HORSES BETWEEN THE TWO RIVERS, BUT THE WARLORD SHAMASH-DAN TAKES THEM, AND TAXES MY PEOPLE TO RUIN. WILL YOU BREAK HIS KEEP?",
            );
            self.ask = Some((i, 0));
        }
    }

    pub(crate) fn rider_yes(&mut self) {
        self.ex.keep_on = true;
        self.say_all(
            RIDER,
            &[
                "HE HAS BUILT A GREAT KEEP SOUTH OF THE BULL PALACE, AND FILLED IT WITH GUARDS.",
                "FIGHT THROUGH THE GATE, THE BARRACKS HALL AND INTO HIS THRONE HALL, AND BEAT HIM. THEN COME BACK, AND I WILL TEACH YOU TO RIDE, AND GIVE YOU A MARE.",
            ],
        );
    }

    /// Fill a room of the keep with its guards as the hero comes in, and notice when it has been won.
    pub(crate) fn keep_step(&mut self, room: &Room) {
        if !self.ex.keep_on {
            return;
        }
        let Some(n) = KEEP.iter().position(|&r| r == self.room) else {
            self.keep_in = None;
            return;
        };
        if self.keep_in != Some(self.room) {
            self.keep_in = Some(self.room);
            self.keep_hostile = self.ex.keep & (1 << n) == 0;
            if self.keep_hostile {
                let guards = [3, 4, 2][n];
                for k in 0..guards {
                    let want =
                        vec2(400.0 + (k % 3) as f32 * 80.0, 150.0 + (k / 3) as f32 * 110.0 + (k % 2) as f32 * 40.0);
                    let mut g = Folk::new(GUARD, folk::free_near(room, want));
                    g.challenge();
                    self.folk.push(g);
                }
                if n == 2 {
                    let mut w = Folk::new(WARLORD, folk::free_near(room, vec2(480.0, 250.0)));
                    w.challenge();
                    self.folk.push(w);
                    self.say("THE WARLORD RISES FROM HIS THRONE");
                }
            }
        }
        self.folk.retain(|f| !(matches!(f.ch, GUARD | WARLORD) && f.gone()));
        if !self.keep_hostile || self.folk.iter().any(|f| matches!(f.ch, GUARD | WARLORD) && !f.beaten) {
            return;
        }
        self.keep_hostile = false;
        self.ex.keep |= 1 << n;
        self.say(match n {
            0 => "THE GATE IS TAKEN. THE BARRACKS LIE SOUTH",
            1 => "THE BARRACKS ARE CLEARED. THE THRONE HALL LIES SOUTH",
            _ => "THE WARLORD IS DEFEATED. TELL NABUSHAR",
        });
    }
}
