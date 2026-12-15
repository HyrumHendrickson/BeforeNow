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
/// Soldiers in the king's guard, and how long the king's guard fights before he comes himself.
const GUARD: u32 = 9;

/// The revolt in the Plaza of Steps: waves of soldiers, then the king.
pub struct Revolt {
    spawn: f32,
    sent: u32,
    king: bool,
}

impl Revolt {
    pub fn new() -> Revolt {
        Revolt { spawn: 1.5, sent: 0, king: false }
    }
}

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
    pub(crate) fn say_script(&mut self, lines: &[(usize, &str)]) {
        self.talk_q = lines.iter().rev().map(|(c, l)| (*c, (*l).to_owned())).collect();
        if let Some((ch, l)) = self.talk_q.pop() {
            self.say_as(ch, &l);
        }
    }

    /// Everything for the later quests in one frame of the open world.
    pub(crate) fn trials_step(&mut self, room: &Room, hero: Vec2, dt: f32) {
        self.merlin_step(room, hero, dt);
        self.horse_step(room, hero, dt);
        if std::mem::take(&mut self.wolves_due) {
            self.spawn_wolves(room);
        }
        // the crown is worn from the moment it settles on his head
        self.player.crowned = self.ex.crowned || self.crowning.as_ref().is_some_and(|c| c.phase >= 3);
        self.dragon_step(hero, dt);
        self.sea_step(room, hero, dt);
        self.keep_step(room);
        self.flower_step(dt);
        self.tomb_step(room);
        self.training_step(hero, dt);
        self.wolf_count();
        self.revolt_step(room, hero, dt);
        self.autosave();
    }

    // ----- the horse ------------------------------------------------------------------------------------------

    /// Riding, getting on and getting off. The horse stays where it was left and goes wherever the hero rides it.
    fn horse_step(&mut self, room: &Room, hero: Vec2, dt: f32) {
        self.player.mounted = false;
        let Some((hr, hx, hy, riding)) = self.ex.horse else { return };
        let horse = self
            .horse_crit
            .get_or_insert_with(|| Critter::new(&Spawn { species: Species::Horse, x: hx, y: hy, range: 0.0 }, 3));
        let free = self.talk.is_none() && self.fade.is_none() && self.voyage.is_none() && self.inside.is_none();
        if riding {
            let moving = self.player.vel.length() > 20.0;
            horse.mount_pose(hero, if moving { self.player.vel.x } else { 0.0 }, moving, dt);
            self.ex.horse = Some((self.room, hero.x, hero.y, true));
            self.player.mounted = self.voyage.is_none() && self.inside.is_none();
            self.player.swing = None;
            self.player.forced = Some(ride_pose());
            if free && self.talk_hint.is_none() {
                self.talk_hint = Some(format!("{} GET DOWN", self.controls.hint(Action::Use)));
                if self.controls.pressed(Action::Use) && !self.talk_cancel {
                    let at = folk::free_near(room, hero + vec2(38.0, 6.0));
                    self.ex.horse = Some((self.room, at.x, at.y, false));
                    self.player.mounted = false;
                    self.player.forced = None;
                }
            }
        } else if hr == self.room {
            horse.mount_pose(vec2(hx, hy), 0.0, false, dt);
            let near = (vec2(hx, hy) - hero).length() < 40.0;
            if near && free && self.talk_hint.is_none() && !self.player.airborne && !self.player.carrying {
                self.talk_hint = Some(format!("{} MOUNT HORSE", self.controls.hint(Action::Use)));
                if self.controls.pressed(Action::Use) && !self.talk_cancel {
                    self.ex.horse = Some((self.room, hero.x, hero.y, true));
                }
            }
        }
    }

    /// The horse master gives the hero a horse of their own, which waits beside him.
    pub(crate) fn teach_riding(&mut self, i: usize) {
        self.ex.ride = true;
        let at = self.folk.get(i).map_or(vec2(300.0, 330.0), |f| f.pos + vec2(70.0, 26.0));
        self.ex.horse = Some((self.room, at.x, at.y, false));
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
    fn training_step(&mut self, hero: Vec2, dt: f32) {
        let _ = hero;
        // the Running Field: running, leaping and tumbling all count
        if self.room == rooms::RUNNING_FIELD && self.ex.train_on && !self.ex.wise && self.talk.is_none() {
            let p = &self.player;
            if p.vel.length() > 100.0 || p.airborne || p.roll.is_some() {
                self.train_f += dt;
                self.ex.train = self.train_f.min(60.0) as u8;
            }
            if self.train_f >= TASK_SECS {
                self.ex.wise = true;
                self.ex.raced = true;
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
        let wants = self.ex.still_on
            && c.down(Action::Crouch)
            && still
            && !self.player.airborne
            && !self.player.carrying
            && !self.player.mounted
            && self.talk.is_none()
            && self.fade.is_none()
            && self.voyage.is_none();
        if wants {
            self.med_t += dt;
        } else {
            self.med_t = 0.0;
        }
        if self.med_t > 0.0 {
            let k = (self.med_t / 0.9).min(1.0);
            self.player.fluting = true;
            self.player.forced = Some(crate::druid::sit_pose(crate::druid::base(), k));
            if self.med_t > 1.2 && self.room == rooms::STAIR_GHATS && !self.ex.destiny {
                self.still_f += dt;
                self.ex.still = self.still_f.min(60.0) as u8;
                if self.still_f >= TASK_SECS {
                    self.ex.destiny = true;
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
        if !self.ex.flower_on || self.ex.planted {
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
        if room.id == rooms::GIANTS_RING && (flower::PLANT - hero).length() < flower::REACH + 14.0 {
            self.planting = Some(0.0);
            let to = flower::PLANT - hero;
            self.player.facing = to.y.atan2(to.x);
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
            self.ex.planted = true;
            self.player.puff(8, 60.0);
            self.say("PLANTED. NOW TELL THE SENSEI");
        } else {
            self.planting = Some(t);
        }
    }

    /// Put the wolves of Leif's hunt in the room (as many as are still alive).
    pub(crate) fn spawn_wolves(&mut self, room: &Room) {
        let left = 3u8.saturating_sub(self.ex.wolves);
        for k in 0..left {
            let want = vec2(660.0 + k as f32 * 90.0, 170.0 + k as f32 * 120.0);
            let at = folk::free_near(room, want);
            self.critters
                .push(Critter::new(&Spawn { species: Species::Wolf, x: at.x, y: at.y, range: 60.0 }, 40 + k as u32));
        }
    }

    /// Count the wolves the hero kills for the hunt.
    fn wolf_count(&mut self) {
        let mut fell = 0;
        for c in self.critters.iter_mut().filter(|c| c.species == Species::Wolf && c.dead() && !c.counted) {
            c.counted = true;
            fell += 1;
        }
        if fell > 0 && self.ex.wolf_on {
            self.ex.wolves = (self.ex.wolves + fell).min(3);
            if self.ex.wolves >= 3 {
                self.say("THE LAST WOLF IS DEAD. TELL LEIF");
            } else {
                self.say(&format!("WOLF SLAIN: {} OF 3", self.ex.wolves));
            }
        }
    }

    /// Progress of the tasks that count seconds, drawn over the world.
    pub(crate) fn trials_hud(&self) {
        let bar = |label: &str, secs: u8| {
            let w = 260.0;
            let x = (VW - w) / 2.0;
            rect(x - 2.0, 46.0, w + 4.0, 22.0, Color::new(0.0, 0.0, 0.0, 0.6));
            rect(x, 48.0, w * secs as f32 / 60.0, 18.0, rgb(214, 170, 66));
            text_center(&format!("{label} {secs} OF 60"), 50.0, 2.0, rgb(250, 248, 236));
        };
        if self.room == rooms::RUNNING_FIELD && self.ex.train_on && !self.ex.wise {
            bar("EXERCISE", self.ex.train);
        }
        if self.room == rooms::STAIR_GHATS && self.ex.still_on && !self.ex.destiny {
            bar("STILLNESS", self.ex.still);
        }
    }

    // ----- the Maya revolt --------------------------------------------------------------------------------------

    /// The young Maya runs to rouse the people, and the king's guard attacks.
    pub(crate) fn start_revolt(&mut self, i: usize) {
        self.revolt = Some(Revolt::new());
        if let Some(f) = self.folk.get_mut(i) {
            f.goto = Some(vec2(-40.0, 330.0));
            f.leaving = true;
        }
        self.say_as(
            YOUTH,
            "THEN HOLD THE PLAZA! I WILL RUN TO RAISE THE PEOPLE. HIS GUARD WILL COME THE MOMENT HE HEARS.",
        );
    }

    fn revolt_step(&mut self, room: &Room, hero: Vec2, dt: f32) {
        // fallen soldiers lie a moment and are gone
        self.folk.retain(|f| !(f.mortal() && f.ch != crate::characters::RAIDER && f.gone()));
        let Some(mut r) = self.revolt.take() else { return };
        if self.room != rooms::PLAZA_OF_STEPS {
            return;
        }
        if self.talk.is_none() {
            r.spawn -= dt;
        }
        let active = self.folk.iter().filter(|f| f.ch == SOLDIER && f.fight).count();
        let allowed = match r.sent {
            0..=2 => 1,
            3..=5 => 2,
            _ => 3,
        };
        if r.sent < GUARD && active < allowed && r.spawn <= 0.0 && self.talk.is_none() {
            r.spawn = 3.0;
            r.sent += 1;
            let side = if canvas::rnd(r.sent as i32, 5, 71) < 0.5 { 60.0 } else { 900.0 };
            let y = 140.0 + canvas::rnd(r.sent as i32, 6, 71) * 320.0;
            let mut s = Folk::new(SOLDIER, folk::free_near(room, vec2(side, y)));
            s.challenge();
            self.folk.push(s);
        }
        if r.sent >= GUARD && active == 0 && !r.king && self.talk.is_none() {
            r.king = true;
            let mut k = Folk::new(TYRANT, folk::free_near(room, vec2(480.0, 140.0)));
            k.challenge();
            self.folk.push(k);
            self.say("THE TYRANT KING COMES OUT TO FIGHT");
        }
        let king_down = r.king && self.folk.iter().any(|f| f.ch == TYRANT && f.beaten);
        if king_down {
            // the tyrant has fallen: the guard throws down its spears and the young Maya comes back to the hero
            self.folk.retain(|f| f.ch != SOLDIER);
            self.ex.free = true;
            self.thanks_due = true;
            let mut y = Folk::new(YOUTH, vec2(920.0, 330.0));
            let beside = hero + vec2(34.0, 6.0);
            y.goto = Some(if room.blocked(beside) { hero + vec2(-34.0, 6.0) } else { beside });
            self.folk.push(y);
            return;
        }
        self.revolt = Some(r);
    }

    /// The young Maya thanks the hero, who will take nothing for it.
    pub(crate) fn thank_hero(&mut self) {
        self.thanks_due = false;
        self.met |= 1 << ARTHUR;
        self.say_script(&[
            (YOUTH, "THE TYRANT IS DEAD, AND MY PEOPLE ARE FREE. WE OWE YOU EVERYTHING."),
            (YOUTH, "I WISH I COULD REPAY YOU. TAKE WHATEVER WE HAVE: OUR GOLD, OUR JADE, OUR FEATHERS."),
            (
                ARTHUR,
                "NO. I CANNOT ACCEPT PAYMENT FROM YOU. I AM THANKFUL THAT YOU HAVE GIVEN ME THIS CHANCE TO SERVE YOUR PEOPLE.",
            ),
        ]);
    }

    // ----- Merlin and the crowning ------------------------------------------------------------------------------------

    /// Has the hero learned from everyone, and drawn the sword?
    fn ready_for_merlin(&self) -> bool {
        let e = &self.ex;
        !e.crowned
            && self.arms == 2
            && self.flute
            && self.sail_known
            && self.fire_known
            && self.knife
            && e.promise
            && (e.ride && e.wise && e.law && e.fight && e.destiny && e.religion && e.dance)
    }

    /// Merlin waits where the hero first woke, once they are ready.
    fn merlin_step(&mut self, room: &Room, hero: Vec2, dt: f32) {
        let _ = hero;
        if self.room == rooms::FOREST && self.ready_for_merlin() && !self.folk.iter().any(|f| f.ch == MERLIN) {
            let mut m = Folk::new(MERLIN, folk::free_near(room, vec2(560.0, 300.0)));
            m.face = std::f32::consts::PI;
            self.folk.push(m);
            self.say("A STRANGER WAITS IN THE CLEARING");
        }
        let Some(mut c) = self.crowning.take() else { return };
        c.t += dt;
        let Some(mi) = self.folk.iter().position(|f| f.ch == MERLIN) else { return };
        let mpos = self.folk[mi].pos;
        let toward = mpos - hero;
        let p = &mut self.player;
        p.vel = Vec2::ZERO;
        p.swing = None;
        p.facing = toward.y.atan2(toward.x);
        self.folk[mi].face = (-toward).y.atan2((-toward).x);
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
                if self.talk.is_none() && self.talk_q.is_empty() {
                    c.phase = 2;
                    c.t = 0.0;
                }
            }
            2 => {
                p.forced = Some(crate::dance::kneel(1.0));
                self.folk[mi].lesson = Some((c.t / 1.2).min(1.0));
                if c.t >= 3.6 {
                    c.phase = 3;
                    c.t = 0.0;
                    self.folk[mi].lesson = None;
                }
            }
            _ => {
                p.forced = Some(crate::dance::kneel(1.0 - c.t / 1.4));
                if c.t >= 1.5 {
                    self.ex.crowned = true;
                    self.player.forced = None;
                    let f = &mut self.folk[mi];
                    f.leaving = true;
                    f.goto = Some(vec2(1020.0, f.pos.y));
                    return;
                }
            }
        }
        self.crowning = Some(c);
    }

    /// Merlin has been spoken to: the hero kneels and the crowning begins.
    pub(crate) fn begin_coronation(&mut self, i: usize) {
        let _ = i;
        self.crowning = Some(Crowning { phase: 0, t: 0.0 });
        self.talk = None;
    }

    /// Where the crown is, in render pixels, while it is being lifted and set on the hero's head.
    pub(crate) fn crown_at(&self, hands: Vec2) -> Option<Vec2> {
        let c = self.crowning.as_ref().filter(|c| c.phase == 2)?;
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
        (self.flute, self.sail_known, self.arms, self.knife, self.fire_known, self.met, self.room).hash(&mut h);
        (
            self.ex.ride,
            self.ex.wise,
            self.ex.raced,
            self.ex.free,
            self.ex.law,
            self.ex.fight,
            self.ex.destiny,
            self.ex.religion,
            self.ex.dance,
            self.ex.crowned,
        )
            .hash(&mut h);
        (
            self.ex.flower_on,
            self.ex.planted,
            self.ex.tomb_on,
            self.ex.tombs,
            self.ex.freed,
            self.ex.delivered,
            self.ex.dragon_on,
            self.ex.dragon_done,
            self.ex.keep_on,
            self.ex.keep,
            self.ex.shark_on,
            self.ex.sharks,
        )
            .hash(&mut h);
        (self.ex.promise, self.ex.wolf_on, self.ex.wolves, self.ex.train_on, self.ex.still_on, self.meat).hash(&mut h);
        if let Some((r, x, y, riding)) = self.ex.horse {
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
