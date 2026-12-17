use super::encounter::{Encounter, Entry, Foe, Goal, Plan, Task};
use super::talk::Line;
use crate::characters::{ARTHUR, MERLIN, RIDER, SOLDIER, THINKER, TYRANT, YOUTH};
use crate::creatures::{Critter, Spawn, Species};
use crate::flower;
use crate::folk::{self, Folk};
use crate::rig::{Arm, Pose};
use crate::*;
use std::hash::{Hash, Hasher};

// The later quests: the horse and its rider, the footrace and the philosopher, the Maya revolt, and the autosave that
// keeps all of it across pauses and restarts.

/// How far above the ground the rider sits on the horse (render pixels).
pub const RIDE_LIFT: f32 = 24.0;
/// How much faster a horse is than walking.
pub const RIDE_SPEED: f32 = 1.9;
/// Seconds of exercise or stillness a task asks for.
const TASK_SECS: f32 = 60.0;
/// Pieces of meat the hungry of Rome need.
pub const FEED_NEED: u16 = 5;
/// Soldiers in the king's guard.
const GUARDS: u32 = 9;

/// The crowning: Arthur kneels, Merlin speaks, the crown is lifted and set on his head.
pub struct Crowning {
    /// 0 kneeling, 1 Merlin speaking, 2 the crown, 3 standing again.
    pub phase: u8,
    pub t: f32,
}

/// The crown in the air: a gold band with five points and a red stone, at `at` (render pixels, the middle of its base).
pub fn draw_crown(at: Vec2) {
    let gold = [
        Color::from_rgba(150, 104, 30, 255),
        Color::from_rgba(232, 188, 70, 255),
        Color::from_rgba(255, 232, 140, 255),
    ];
    rect(at.x - 14.0, at.y - 8.0, 28.0, 8.0, gold[0]);
    rect(at.x - 14.0, at.y - 8.0, 28.0, 5.0, gold[1]);
    for k in 0..5 {
        let x = at.x - 14.0 + k as f32 * 6.5;
        rect(x, at.y - 18.0, 4.0, 11.0, gold[1]);
        rect(x, at.y - 18.0, 2.0, 4.0, gold[2]);
        rect(x, at.y - 21.0, 4.0, 3.0, gold[2]);
    }
    rect(at.x - 2.0, at.y - 6.0, 4.0, 4.0, Color::from_rgba(200, 30, 40, 255));
}

/// The hero sitting astride a horse, holding the reins.
fn ride_pose() -> Pose {
    let mut p = crate::druid::base();
    for l in &mut p.leg {
        l.fwd = 1.15;
        l.knee = 1.0;
        l.out = 0.5;
    }
    p.arm[0] = Arm { fwd: 0.8, out: 0.2, twist: 0.0, elbow: 0.9, grip: 0.0 };
    p.arm[1] = Arm { fwd: 0.8, out: 0.2, twist: 0.0, elbow: 0.9, grip: 0.0 };
    p.torso.x = -0.05;
    p.bare = true;
    crate::anim::ground(p)
}

impl App {
    /// Several lines spoken by different people, one after the other.
    /// Everything for the later quests in one frame of the open world.
    pub(crate) fn trials_step(&mut self, room: &Room, hero: Vec2, dt: f32) {
        self.merlin_step(room, hero, dt);
        self.horse_step(room, hero, dt);
        // the crown is worn from the moment it settles on his head
        self.player.crowned = self.pr.has(Flag::Crowned) || self.tasks.crowning.as_ref().is_some_and(|c| c.phase >= 3);
        self.dragon_step(hero, dt);
        self.wade_step(room, hero);
        self.flower_step(dt);
        self.tomb_step(room);
        self.training_step(dt);
        self.encounter_step(room, hero, dt);
        self.autosave();
    }

    // ----- the horse ------------------------------------------------------------------------------------------

    /// Riding, getting on and getting off. The horse stays where it was left and goes wherever the hero rides it.
    fn horse_step(&mut self, room: &Room, hero: Vec2, dt: f32) {
        self.player.mounted = false;
        let Some((hr, hx, hy, riding)) = self.pr.horse else { return };
        let horse = self
            .horse_crit
            .get_or_insert_with(|| Critter::new(&Spawn { species: Species::Horse, x: hx, y: hy, range: 0.0 }, 3));
        let free = self.talk.line.is_none() && self.fade.is_none() && self.voyage.is_none() && self.inside.is_none();
        if riding {
            let moving = self.player.vel.length() > 20.0;
            horse.mount_pose(hero, if moving { self.player.vel.x } else { 0.0 }, moving, dt);
            self.pr.horse = Some((self.room, hero.x, hero.y, true));
            self.player.mounted = self.voyage.is_none() && self.inside.is_none();
            self.player.swing = None;
            self.player.forced = Some(ride_pose());
            if free && self.talk.hint.is_none() {
                self.talk.hint = Some(format!("{} GET DOWN", self.controls.hint(Action::Use)));
                if self.controls.pressed(Action::Use) && !self.talk.cancel {
                    let at = folk::free_near(room, hero + vec2(38.0, 6.0));
                    self.pr.horse = Some((self.room, at.x, at.y, false));
                    self.player.mounted = false;
                    self.player.forced = None;
                }
            }
        } else if hr == self.room {
            horse.mount_pose(vec2(hx, hy), 0.0, false, dt);
            let near = (vec2(hx, hy) - hero).length() < 40.0;
            if near && free && self.talk.hint.is_none() && !self.player.airborne && !self.player.carrying {
                self.talk.hint = Some(format!("{} MOUNT HORSE", self.controls.hint(Action::Use)));
                if self.controls.pressed(Action::Use) && !self.talk.cancel {
                    self.pr.horse = Some((self.room, hero.x, hero.y, true));
                }
            }
        }
    }

    /// The horse master gives the hero a horse of their own, which waits beside him.
    pub(crate) fn teach_riding(&mut self) {
        self.pr.set(Flag::Ride);
        let at = self.folk_of(RIDER).map_or(vec2(300.0, 330.0), |f| f.pos + vec2(70.0, 26.0));
        self.pr.horse = Some((self.room, at.x, at.y, false));
        self.horse_crit = None;
        self.say_all(
            RIDER,
            &[
                "A HORSE IS NOT A TOOL, IT IS A FRIEND WHO CARRIES YOU. SIT LIGHT, LET THE REINS REST, AND LEAN INTO THE TURN.",
                "THIS MARE IS YOURS. STAND BESIDE HER AND PRESS E TO MOUNT, AND PRESS E AGAIN TO GET DOWN. SHE WILL WAIT WHEREVER YOU LEAVE HER.",
                "YOU RIDE NOW. GO WELL, AND GO FAST.",
            ],
        );
    }

    // ----- exercise, wolves and stillness -----------------------------------------------------------------------------

    /// Exercise in the Running Field and stillness at the Lamp Temple add up second by second; at a minute each, the
    /// teacher tells the hero what they came to learn.
    fn training_step(&mut self, dt: f32) {
        // the Running Field: running, leaping and tumbling all count
        if self.room == rooms::RUNNING_FIELD
            && self.pr.has(Flag::TrainOn)
            && !self.pr.has(Flag::Wise)
            && self.talk.line.is_none()
        {
            let p = &self.player;
            if p.vel.length() > 100.0 || p.airborne || p.roll.is_some() {
                self.tasks.train_f += dt;
                self.pr.put(Count::Train, self.tasks.train_f.min(60.0) as u16);
            }
            if self.tasks.train_f >= TASK_SECS {
                self.pr.set(Flag::Wise);
                self.pr.set(Flag::Raced);
                self.say_all(
                    THINKER,
                    &[
                        "WELL DONE. A HEALTHY MIND NEEDS A HEALTHY BODY, AND NOW YOU HAVE EARNED THE LISTENING OF BOTH. HEAR ME.",
                        "STRIVE TO AVOID KILLING, IF YOU CAN.",
                        "MEN ARE GIVEN LIFE BY GOD, AND WE ARE SELDOM JUSTIFIED IN TAKING IT.",
                        "FROM NOW ON, WHEN AN ENEMY FALLS BEFORE YOU, YOU MAY SPARE THEM OR STRIKE AGAIN. CHOOSE WELL.",
                    ],
                );
            }
        }
        // meditation: hold the crouch key, standing still, and sit down; the minutes count only at the Lamp Temple
        let c = &self.controls;
        let still = self.player.vel.length() < 10.0
            && ![Action::Forward, Action::Backward, Action::StrafeLeft, Action::StrafeRight].iter().any(|a| c.down(*a));
        let wants = self.pr.has(Flag::StillOn)
            && c.down(Action::Crouch)
            && still
            && !self.player.airborne
            && !self.player.carrying
            && !self.player.mounted
            && self.talk.line.is_none()
            && self.fade.is_none()
            && self.voyage.is_none();
        if wants {
            self.tasks.med_t += dt;
        } else {
            self.tasks.med_t = 0.0;
        }
        if self.tasks.med_t > 0.0 {
            let k = (self.tasks.med_t / 0.9).min(1.0);
            self.player.fluting = true;
            self.player.forced = Some(crate::druid::sit_pose(crate::druid::base(), k));
            if self.tasks.med_t > 1.2 && self.room == rooms::STAIR_GHATS && !self.pr.has(Flag::Destiny) {
                self.tasks.still_f += dt;
                self.pr.put(Count::Still, self.tasks.still_f.min(60.0) as u16);
                if self.tasks.still_f >= TASK_SECS {
                    self.pr.set(Flag::Destiny);
                    self.say_all(
                        crate::characters::MONK,
                        &[
                            "YOU HAVE BEEN SENT TO THIS PLACE TO BECOME MORE THAN YOU ARE. YOU BEGAN THIS LIFE AS ONE WHOSE VERY NATURE WAS INSUFFICIENT.",
                            "YOU MUST STRIVE TO CHANGE YOUR NATURE, PERSONALITY, AND HABITS TO BECOME BETTER.",
                            "YOU ARE NOT GOOD ENOUGH, YET.",
                            "BE YE THEREFORE PERFECT.",
                        ],
                    );
                }
            }
        }
    }

    /// Taking up and planting the heron flower. Any blow the hero takes while carrying it kills it.
    pub(crate) fn flower_tap(&mut self, room: &Room, hero: Vec2) -> bool {
        if !self.pr.has(Flag::FlowerOn) || self.pr.has(Flag::Planted) {
            return false;
        }
        if !self.player.flower {
            if room.id == rooms::WHITE_HERON && (flower::PATCH - hero).length() < flower::REACH + 12.0 {
                self.player.flower = true;
                self.say("CAREFUL: THE FLOWER DIES AT THE FIRST BLOW. TAKE IT TO THE RING OF GIANTS");
                return true;
            }
            return false;
        }
        // Anywhere on the island counts: the flower then grows at its fixed spot.
        if room.id == rooms::GIANTS_RING {
            self.planting = Some(0.0);
            return true;
        }
        false
    }

    /// Watch the hero's hp for blows while the flower is carried, and run the kneel of planting.
    fn flower_step(&mut self, dt: f32) {
        let hp = self.hp;
        if self.player.flower && hp < self.last_hp {
            self.player.flower = false;
            self.planting = None;
            self.say("THE FLOWER IS CRUSHED. FETCH ANOTHER FROM THE WHITE HERON CASTLE");
        }
        self.last_hp = hp;
        let Some(t) = self.planting else { return };
        let t = t + dt;
        let p = &mut self.player;
        p.vel = Vec2::ZERO;
        p.move_local = Vec2::ZERO;
        p.swing = None;
        p.animate(dt);
        p.forced = Some(crate::dance::kneel((t / flower::PLANT_SECS).min(1.0)));
        if t >= flower::PLANT_SECS {
            self.planting = None;
            self.player.flower = false;
            self.pr.set(Flag::Planted);
            self.player.puff(8, 60.0);
            self.say("PLANTED. NOW TELL THE SENSEI");
        } else {
            self.planting = Some(t);
        }
    }

    /// The wolves of Leif's hunt still alive, in the room where he stands.
    pub(crate) fn wolf_plan(&self) -> Option<Plan> {
        if !self.pr.has(Flag::WolfOn) || self.pr.get(Count::Wolves) >= 3 || !self.here.folk.iter().any(|f| f.ch == 0) {
            return None;
        }
        let spots = (0..3 - self.pr.get(Count::Wolves))
            .map(|k| vec2(660.0 + k as f32 * 90.0, 170.0 + k as f32 * 120.0))
            .collect();
        Some(Plan {
            task: Task::Wolves,
            foe: Foe::Animal(Species::Wolf),
            entry: Entry::At(spots),
            leader: None,
            goal: Goal::Beat,
        })
    }

    pub(crate) fn wolves_fell(&mut self, n: usize) {
        self.pr.add(Count::Wolves, n as u16);
        if self.pr.get(Count::Wolves) >= 3 {
            self.say("THE LAST WOLF IS DEAD. TELL LEIF");
        } else {
            self.say(&format!("WOLF SLAIN: {} OF 3", self.pr.get(Count::Wolves)));
        }
    }

    /// Progress of the tasks that count seconds, drawn over the world.
    pub(crate) fn trials_hud(&self) {
        let bar = |label: &str, secs: u16| {
            let w = 260.0;
            let x = (VW - w) / 2.0;
            rect(x - 2.0, 46.0, w + 4.0, 22.0, Color::new(0.0, 0.0, 0.0, 0.6));
            rect(x, 48.0, w * secs as f32 / 60.0, 18.0, rgb(214, 170, 66));
            text_center(&format!("{label} {secs} OF 60"), 50.0, 2.0, rgb(250, 248, 236));
        };
        if self.room == rooms::RUNNING_FIELD && self.pr.has(Flag::TrainOn) && !self.pr.has(Flag::Wise) {
            bar("EXERCISE", self.pr.get(Count::Train));
        }
        if self.room == rooms::STAIR_GHATS && self.pr.has(Flag::StillOn) && !self.pr.has(Flag::Destiny) {
            bar("STILLNESS", self.pr.get(Count::Still));
        }
    }

    // ----- the Maya revolt --------------------------------------------------------------------------------------

    /// The young Maya runs to rouse the people, and the king's guard attacks.
    pub(crate) fn start_revolt(&mut self) {
        self.here.encounter = Some(Encounter::new(Plan {
            task: Task::Revolt,
            foe: Foe::Person(SOLDIER),
            entry: Entry::Waves { total: GUARDS, every: 3.0, alive: &[1, 1, 1, 2, 2, 2, 3], ys: (140.0, 460.0) },
            leader: Some((TYRANT, vec2(480.0, 140.0), "THE TYRANT KING COMES OUT TO FIGHT")),
            goal: Goal::Beat,
        }));
        if let Some(f) = self.folk_of(YOUTH) {
            f.goto = Some(vec2(-40.0, 330.0));
            f.leaving = true;
        }
        self.say_as(
            YOUTH,
            "THEN HOLD THE PLAZA! I WILL RUN TO RAISE THE PEOPLE. HIS GUARD WILL COME THE MOMENT HE HEARS.",
        );
    }

    /// The tyrant has fallen: the young Maya comes back to the hero.
    pub(crate) fn revolt_won(&mut self, room: &Room, hero: Vec2) {
        self.pr.set(Flag::Free);
        self.tasks.thanks_due = true;
        self.come_to_hero(room, hero, YOUTH, vec2(920.0, 330.0));
    }

    /// The young Maya thanks the hero, who will take nothing for it.
    pub(crate) fn thank_hero(&mut self) {
        self.tasks.thanks_due = false;
        self.pr.met.set(ARTHUR);
        self.say_lines(vec![
            Line::new(YOUTH, "THE TYRANT IS DEAD, AND MY PEOPLE ARE FREE. WE OWE YOU EVERYTHING."),
            Line::new(YOUTH, "I WISH I COULD REPAY YOU. TAKE WHATEVER WE HAVE: OUR GOLD, OUR JADE, OUR FEATHERS."),
            Line::new(
                ARTHUR,
                "NO. I CANNOT ACCEPT PAYMENT FROM YOU. I AM THANKFUL THAT YOU HAVE GIVEN ME THIS CHANCE TO SERVE YOUR PEOPLE.",
            ),
        ]);
    }

    // ----- Merlin and the crowning ------------------------------------------------------------------------------------

    /// Has the hero learned from everyone, and drawn the sword?
    fn ready_for_merlin(&self) -> bool {
        !self.pr.has(Flag::Crowned) && self.pr.get(Count::Arms) == 2 && Flag::LESSONS.iter().all(|&f| self.pr.has(f))
    }

    /// Merlin waits where the hero first woke, once they are ready.
    fn merlin_step(&mut self, room: &Room, hero: Vec2, dt: f32) {
        if self.room == rooms::FOREST && self.ready_for_merlin() && !self.here.folk.iter().any(|f| f.ch == MERLIN) {
            let mut m = Folk::new(MERLIN, folk::free_near(room, vec2(560.0, 300.0)));
            m.face = std::f32::consts::PI;
            self.here.folk.push(m);
            self.say("A STRANGER WAITS IN THE CLEARING");
        }
        let Some(mut c) = self.tasks.crowning.take() else { return };
        c.t += dt;
        let Some(mi) = self.here.folk.iter().position(|f| f.ch == MERLIN) else { return };
        let mpos = self.here.folk[mi].pos;
        let toward = mpos - hero;
        let p = &mut self.player;
        p.vel = Vec2::ZERO;
        p.swing = None;
        p.facing = toward.y.atan2(toward.x);
        self.here.folk[mi].face = (-toward).y.atan2((-toward).x);
        match c.phase {
            0 => {
                p.forced = Some(crate::dance::kneel(c.t / 1.4));
                if c.t >= 1.8 {
                    c.phase = 1;
                    c.t = 0.0;
                    self.say_all(
                        MERLIN,
                        &[
                            "YOU WERE A KING ONCE.",
                            "YOUR PEOPLE HAVE LOST THEMSELVES.",
                            "EACH MAN HAS BECOME A MAGICIAN.",
                            "THEY RIDE HORSES MADE OF METAL.",
                            "THEY SPEAK THROUGH LIGHTNING.",
                            "THEY FLY THROUGH THE AIR.",
                            "AND YET, WITH ALL THAT POWER...",
                            "THEY HAVE FORGOTTEN WHAT IT MEANS TO BE HUMAN.",
                            "RETURN, ARTHUR, FOR YOU WERE A KING ONCE.",
                            "BECOME A KING ONCE AGAIN.",
                        ],
                    );
                }
            }
            1 => {
                p.forced = Some(crate::dance::kneel(1.0));
                if self.talk.line.is_none() && self.talk.queue.is_empty() {
                    c.phase = 2;
                    c.t = 0.0;
                }
            }
            2 => {
                p.forced = Some(crate::dance::kneel(1.0));
                self.here.folk[mi].lesson = Some((c.t / 1.2).min(1.0));
                if c.t >= 3.6 {
                    c.phase = 3;
                    c.t = 0.0;
                    self.here.folk[mi].lesson = None;
                }
            }
            _ => {
                p.forced = Some(crate::dance::kneel(1.0 - c.t / 1.4));
                if c.t >= 1.5 {
                    self.pr.set(Flag::Crowned);
                    self.player.forced = None;
                    let f = &mut self.here.folk[mi];
                    f.leaving = true;
                    f.goto = Some(vec2(1020.0, f.pos.y));
                    return;
                }
            }
        }
        self.tasks.crowning = Some(c);
    }

    /// Merlin has been spoken to: the hero kneels and the crowning begins.
    pub(crate) fn begin_coronation(&mut self) {
        self.tasks.crowning = Some(Crowning { phase: 0, t: 0.0 });
        self.talk.line = None;
    }

    /// Where the crown is, in render pixels, while it is being lifted and set on the hero's head.
    pub(crate) fn crown_at(&self, hands: Vec2) -> Option<Vec2> {
        let c = self.tasks.crowning.as_ref().filter(|c| c.phase == 2)?;
        let head = self.player.pos + vec2(0.0, -62.0);
        let high = head + vec2(0.0, -34.0);
        let k = |a: f32, b: f32| ((c.t - a) / (b - a)).clamp(0.0, 1.0);
        let e = |x: f32| x * x * (3.0 - 2.0 * x);
        let up = hands + vec2(0.0, -26.0);
        Some(if c.t < 1.2 {
            hands.lerp(up, e(k(0.0, 1.2)))
        } else if c.t < 2.4 {
            up.lerp(high, e(k(1.2, 2.4)))
        } else {
            high.lerp(head, e(k(2.4, 3.4)))
        })
    }

    // ----- keeping it all -----------------------------------------------------------------------------------------

    /// What the game remembers, as one number: when it changes, the game is written to its slot.
    fn progress_mark(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (
            self.pr.has(Flag::Flute),
            self.pr.has(Flag::Sail),
            self.pr.get(Count::Arms),
            self.pr.has(Flag::Knife),
            self.pr.has(Flag::Fire),
            &self.pr.met,
            self.room,
        )
            .hash(&mut h);
        (
            self.pr.has(Flag::Ride),
            self.pr.has(Flag::Wise),
            self.pr.has(Flag::Raced),
            self.pr.has(Flag::Free),
            self.pr.has(Flag::Law),
            self.pr.has(Flag::Fight),
            self.pr.has(Flag::Destiny),
            self.pr.has(Flag::Religion),
            self.pr.has(Flag::Dance),
            self.pr.has(Flag::Crowned),
        )
            .hash(&mut h);
        (
            self.pr.has(Flag::FlowerOn),
            self.pr.has(Flag::Planted),
            self.pr.has(Flag::TombOn),
            self.pr.get(Count::Tombs),
            self.pr.get(Count::Freed),
            self.pr.get(Count::Delivered),
            self.pr.has(Flag::DragonOn),
            self.pr.has(Flag::DragonDone),
            self.pr.has(Flag::KeepOn),
            self.pr.get(Count::Keep),
            self.pr.has(Flag::SharkOn),
            self.pr.get(Count::Sharks),
        )
            .hash(&mut h);
        (
            self.pr.has(Flag::Promise),
            self.pr.has(Flag::WolfOn),
            self.pr.get(Count::Wolves),
            self.pr.has(Flag::TrainOn),
            self.pr.has(Flag::StillOn),
            self.pr.get(Count::Meat),
        )
            .hash(&mut h);
        if let Some((r, x, y, riding)) = self.pr.horse {
            (r, riding, if riding { 0 } else { (x / 8.0) as i32 }, if riding { 0 } else { (y / 8.0) as i32 })
                .hash(&mut h);
        }
        h.finish()
    }

    /// Whatever the hero learns, finds or does is written to the slot at once, so a pause, a quit or a crash loses nothing.
    fn autosave(&mut self) {
        let mark = self.progress_mark();
        match self.saved_mark {
            None => self.saved_mark = Some(mark),
            Some(m) if m != mark && self.fade.is_none() => {
                self.saved_mark = Some(mark);
                self.save_now();
            }
            _ => {}
        }
    }
}
