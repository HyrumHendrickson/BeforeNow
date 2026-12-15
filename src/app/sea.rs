//! Bennelong's trial: the sharks in the shallows of Shell Beach, and wading into the water to meet them.

use crate::characters::ELDER;
use crate::sharks::Shark;
use crate::*;

/// Sharks to kill.
const NEED: u8 = 4;
/// How the hero's speed falls while wading.
pub const WADE_SLOW: f32 = 0.62;

impl App {
    pub(crate) fn elder_talk(&mut self, i: usize) {
        let ch = ELDER;
        if self.sail_known {
            self.say_as(ch, "THE SEA REMEMBERS YOU. GO WELL, SAILOR.");
        } else if self.ex.sharks >= NEED {
            self.sail_known = true;
            self.say_all(
                ch,
                &[
                    "THE SHALLOWS ARE SAFE AGAIN, AND THE CHILDREN MAY GATHER SHELLS. YOU HAVE EARNED THE SEA.",
                    "WATCH THE WATER, NOT THE SHORE. THE SEA ALWAYS TELLS YOU WHERE IT WANTS TO GO.",
                    "STAND AT THE END OF A PIER BESIDE A BOAT AND PRESS E. CHOOSE YOUR SHORE, AND THE WIND WILL DO THE REST.",
                    "YOU ARE A SAILOR NOW. GO WELL.",
                ],
            );
        } else if self.ex.shark_on {
            let left = NEED - self.ex.sharks;
            self.say_as(ch, &format!("THE SHARKS STILL HUNT THE SHALLOWS. {left} MORE. WADE IN, BUT WATCH YOUR LEGS."));
        } else {
            self.say_as(
                ch,
                "I READ THE WIND AND THE TIDE FOR MY PEOPLE, BUT SHARKS HAVE COME INTO THE SHALLOWS AND NO CHILD CAN GATHER SHELLS. WILL YOU DRIVE THEM OUT?",
            );
            self.ask = Some((i, 0));
        }
    }

    pub(crate) fn elder_yes(&mut self) {
        self.ex.shark_on = true;
        self.sharks_due = true;
        self.say_all(
            ELDER,
            &[
                "FOUR OF THEM. WADE INTO THE SHALLOW WATER ON THE SHORE, WHERE YOU CAN STILL FEEL THE SAND. THE DEEP WATER WILL TAKE YOU.",
                "STRIKE THEM WHEN THEY COME CLOSE. COME BACK TO ME WHEN IT IS DONE, AND I WILL TEACH YOU TO SAIL.",
            ],
        );
    }

    /// The deepest water under the hero's feet (art pixels; negative on land).
    fn depth_under(room: &Room, hero: Vec2) -> f32 {
        room.water.iter().map(|w| w.depth(hero.x, hero.y, room.seed)).fold(f32::MIN, f32::max)
    }

    pub(crate) fn sea_step(&mut self, room: &Room, hero: Vec2, dt: f32) {
        self.player.wading = Self::depth_under(room, hero) > 1.0;
        if self.room != rooms::SHELL_BEACH {
            self.sharks.clear();
            return;
        }
        if std::mem::take(&mut self.sharks_due) && self.ex.shark_on && self.ex.sharks < NEED {
            self.sharks.clear();
            for k in 0..(NEED - self.ex.sharks) {
                for tries in 0..40 {
                    let r = |s: u32| canvas::rnd(k as i32 * 41 + tries, s as i32, 57);
                    let p = vec2(790.0 + r(1) * 140.0, 120.0 + r(2) * 320.0);
                    if room.in_water(p.x, p.y) && Self::depth_under(room, p) > 8.0 {
                        self.sharks.push(Shark::new(p, k as i32 * 7 + 3));
                        break;
                    }
                }
            }
        }
        // the hero is in reach of a shark when standing in the water or at its edge
        let reach = self.player.wading || Self::depth_under(room, hero) > -10.0;
        let safe = self.invuln > 0.0 || self.hp <= 0 || self.player.roll.is_some() || self.player.z >= 14.0;
        let mut bitten: Option<Vec2> = None;
        for s in self.sharks.iter_mut() {
            if s.update(room, hero, reach, dt) && !safe {
                bitten = Some(s.pos);
            }
        }
        if let Some(from) = bitten {
            self.hp -= 1;
            self.invuln = 1.0;
            self.player.vel = (hero - from).normalize_or_zero() * 360.0;
            self.player.swing = None;
            self.regen = 0.0;
        }
        let mut fell = false;
        for s in self.sharks.iter_mut().filter(|s| s.dead() && !s.counted) {
            s.counted = true;
            fell |= self.ex.shark_on;
        }
        if fell {
            self.ex.sharks = (self.ex.sharks + 1).min(NEED);
            if self.ex.sharks >= NEED {
                self.say("THE SHALLOWS ARE CLEAR. TELL BENNELONG");
            } else {
                self.say(&format!("SHARK SLAIN: {} OF {NEED}", self.ex.sharks));
            }
        }
        self.sharks.retain(|s| !s.gone());
    }
}
