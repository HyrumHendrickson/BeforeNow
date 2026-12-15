use crate::butcher;
use crate::*;

/// Seconds the knife takes to change hands.
const GIVE_SECS: f32 = 3.0;

/// Where the two answer buttons of a question stand.
pub(crate) fn ask_rects() -> [(f32, f32, f32, f32); 2] {
    [(VW / 2.0 - 140.0, VH - 92.0, 130.0, 32.0), (VW / 2.0 + 10.0, VH - 92.0, 130.0, 32.0)]
}

// Names, the folk who talk, Leif's duel and knife, and butchering a carcass.
/// The question the druid asks is not asked by one of the folk: this stands for him in `App::ask`.
pub(crate) const DRUID_ASK: usize = usize::MAX;

impl App {
    /// The figure `ch` says `text`. A name is only heard once: the first time, they begin with "I AM <NAME>.", and
    /// until then the box says STRANGER.
    pub(crate) fn say_as(&mut self, ch: usize, text: &str) {
        let known = self.met & (1 << ch) != 0;
        let full = if known { text.to_owned() } else { format!("I AM {}. {}", CHARS[ch].name, text) };
        self.met |= 1 << ch;
        self.talk_who = known.then_some(ch);
        let secs = (2.5 + full.len() as f32 * 0.06).min(9.0);
        self.talk = Some((full.trim().to_owned(), secs));
    }

    /// Several lines one after the other.
    pub(crate) fn say_all(&mut self, ch: usize, lines: &[&str]) {
        self.talk_q = lines.iter().rev().map(|l| (ch, (*l).to_owned())).collect();
        if let Some((ch, l)) = self.talk_q.pop() {
            self.say_as(ch, &l);
        }
    }

    /// The next queued line, once the last one has been read.
    pub(crate) fn next_line(&mut self) {
        if self.talk.is_none() {
            if let Some((ch, l)) = self.talk_q.pop() {
                if l.starts_with("WILL YOU PROMISE") {
                    self.ask = Some((DRUID_ASK, 0));
                }
                if l.contains("OAK CLUB") {
                    self.give = Some(0.0);
                    self.arms = self.arms.max(1);
                }
                if l.contains("HUNTING KNIFE") {
                    self.give = Some(0.0);
                }
                if l.ends_with("WATCH.") {
                    // he strikes a fire for the hero to see
                    if let Some(f) = self.folk.iter().find(|f| f.ch == crate::characters::SHAMAN) {
                        self.fires.push(f.pos + vec2(-16.0, 14.0));
                    }
                }
                self.say_as(ch, &l);
            }
        }
    }

    /// The use key ends the talk (or skips to the next line; on a question it answers no). Spent for this frame.
    pub(crate) fn talk_cancel_step(&mut self) {
        self.talk_cancel = false;
        if self.talk.is_some() && self.fade.is_none() && self.controls.pressed(Action::Use) {
            self.talk_cancel = true;
            self.talk = None;
            if let Some((i, _)) = self.ask.take() {
                self.decline(i);
            }
        }
    }

    /// The answer to a question was no.
    fn decline(&mut self, i: usize) {
        if i == DRUID_ASK {
            self.say_as(
                crate::druid::DRUID,
                "THE ROAD WILL STILL BE THERE. ASK ME AGAIN WHEN YOU ARE READY TO GIVE YOUR WORD.",
            );
            return;
        }
        let ch = self.folk.get(i).map_or(0, |f| f.ch);
        if ch == crate::characters::PRIEST {
            self.say_as(ch, "THE GODS ARE PATIENT. COME BACK WHEN YOU WISH TO LISTEN.");
        } else if ch == crate::characters::DANCER {
            self.say_as(ch, "THE EARTH WILL WAIT FOR YOUR FEET.");
        } else if ch == crate::characters::SENATOR {
            self.say_as(ch, "THE LAW WILL STILL BE HERE WHEN YOU ARE READY, CITIZEN.");
        } else if ch == crate::characters::SENSEI {
            self.say_as(ch, "THE PATH OF THE SWORD IS LONG. COME BACK WHEN YOU ARE READY TO WALK IT.");
        } else if ch == crate::characters::MONK {
            self.say_as(ch, "STILLNESS IS PATIENT. IT WILL FIND YOU AGAIN.");
        } else if ch == crate::characters::RIDER {
            self.say_as(ch, "THE KEEP WILL STILL STAND WHEN YOU ARE READY. THE HORSES ARE PATIENT.");
        } else if ch == crate::characters::THINKER {
            self.say_as(ch, "THE FIELD WILL STILL BE HERE WHEN YOU ARE READY.");
        } else if ch == crate::characters::YOUTH {
            self.say_as(ch, "I UNDERSTAND. THE KING STILL RULES, AND MY PEOPLE STILL WAIT.");
        } else if ch == crate::characters::SAGE {
            self.say_as(ch, "THE FLUTE WILL WAIT. THE RIVER IS PATIENT.");
        } else if ch == crate::characters::ELDER {
            self.say_as(ch, "THE SHARKS WILL WAIT FOR YOU. ASK AGAIN WHEN YOU ARE READY.");
        } else if ch == crate::characters::SHAMAN {
            self.say_as(ch, "THE GRAVES WILL WAIT. COME BACK WHEN YOUR HEART IS READY.");
        } else {
            self.say_as(ch, "THE SHEEP WILL KEEP DYING, STRANGER. COME BACK WHEN YOU ARE READY TO HUNT.");
        }
    }

    /// Answering Leif or the medicine man: mouse, Y and N, or the arrows and Enter.
    pub(crate) fn ask_step(&mut self, mouse: Vec2, click: bool) {
        let Some((i, mut sel)) = self.ask else { return };
        if let Some(t) = self.talk.as_mut() {
            t.1 = 99.0;
        }
        let rects = ask_rects();
        for (n, r) in rects.iter().enumerate() {
            if in_rect(mouse, r.0, r.1, r.2, r.3) {
                sel = n;
            }
        }
        let k = |c| is_key_pressed(c);
        if k(KeyCode::Left) || k(KeyCode::Right) || k(KeyCode::Up) || k(KeyCode::Down) {
            sel = 1 - sel;
        }
        let hover = rects.iter().any(|r| in_rect(mouse, r.0, r.1, r.2, r.3));
        let answer = if k(KeyCode::Y) {
            Some(0)
        } else if k(KeyCode::N) {
            Some(1)
        } else if k(KeyCode::Enter) || k(KeyCode::Space) || (click && hover) {
            Some(sel)
        } else {
            None
        };
        self.ask = Some((i, sel));
        match answer {
            Some(0) => {
                self.ask = None;
                self.talk = None;
                let who = self.folk.get(i).map(|f| f.ch);
                if i == DRUID_ASK {
                    self.ex.promise = true;
                    self.say_as(
                        crate::druid::DRUID,
                        "THEN GO. YOU HAVE GIVEN YOUR WORD, AND THE OAK WILL REMEMBER IT.",
                    );
                    return;
                }
                if who == Some(crate::characters::PRIEST) {
                    self.priest_yes();
                } else if who == Some(crate::characters::DANCER) {
                    if let Some(f) = self.folk.get_mut(i) {
                        f.lesson = Some(0.0);
                    }
                } else if who == Some(crate::characters::SENSEI) {
                    self.ex.flower_on = true;
                    self.say_all(
                        crate::characters::SENSEI,
                        &[
                            "A FIST WITHOUT GENTLENESS IS ONLY NOISE. TAKE A FLOWER FROM THE PATCH BESIDE ME.",
                            "CARRY IT TO THE ISLAND OF YOUR FOREFATHERS, THE RING OF GIANTS, AND PLANT IT THERE. IT IS DELICATE: ONE BLOW AND IT DIES, AND YOU BEGIN AGAIN.",
                            "PRESS THE GRAB KEY AT THE PATCH TO PICK IT, AND AT THE RING TO PLANT IT.",
                        ],
                    );
                } else if who == Some(crate::characters::MONK) {
                    self.ex.still_on = true;
                    let key = self.controls.hint(Action::Crouch);
                    let line = format!(
                        "SIT BESIDE THESE STEPS AND HOLD {key}. LET YOUR BREATH SLOW AND YOUR BODY FALL QUIET."
                    );
                    self.say_all(
                        crate::characters::MONK,
                        &[
                            &line,
                            "WHEN YOU HAVE BEEN STILL FOR A WHOLE MINUTE, COME BACK TO THESE STEPS, AND I WILL SPEAK.",
                        ],
                    );
                } else if who == Some(crate::characters::RIDER) {
                    self.rider_yes();
                } else if who == Some(crate::characters::THINKER) {
                    self.ex.train_on = true;
                    self.say_as(
                        crate::characters::THINKER,
                        "GOOD. RUN THE TRACK, LEAP AND TUMBLE ON MY FIELD, AND I WILL KEEP COUNT. DO NOT STOP FOR LONG.",
                    );
                } else if who == Some(crate::characters::YOUTH) {
                    self.start_revolt(i);
                } else if who == Some(crate::characters::SAGE) {
                    self.ex.dragon_on = true;
                    self.say_all(
                        crate::characters::SAGE,
                        &[
                            "MUSIC IS THE TAMING OF FIRE AND BREATH. THE ANCIENT DRAGON KNOWS THE OLDEST SONG, AND IT SLEEPS TO THE NORTH OF THE LONG WALL.",
                            "GO TO ITS LAIR. THE DRAGON WILL BREATHE FIRE DOWN THE LANES, SO WATCH THE GLOW ON THE GROUND AND MOVE. LEAP OR ROLL TO PASS THROUGH FLAME.",
                            "TOUCH THE DRAGON, THEN ESCAPE ALIVE. COME BACK TO ME, AND I WILL TEACH YOU.",
                        ],
                    );
                } else if who == Some(crate::characters::ELDER) {
                    self.elder_yes();
                } else if who == Some(crate::characters::SHAMAN) {
                    self.start_raid(i);
                } else if who == Some(0) {
                    self.ex.wolf_on = true;
                    self.wolves_due = true;
                    self.say_as(0, "GOOD. THEY COME DOWN FROM THE HILLS AT DUSK, AND IT IS NEARLY DUSK. WATCH YOURSELF: THEY BITE.");
                } else if let Some(f) = self.folk.get_mut(i) {
                    f.challenge();
                }
            }
            Some(_) => {
                self.ask = None;
                self.decline(i);
            }
            None => {}
        }
    }

    /// The folk: their blows in a duel, the knife for whoever beats Leif, and talk.
    pub(crate) fn folk_step(&mut self, room: &Room, hero: Vec2, dt: f32) {
        if let Some(t) = self.give.as_mut() {
            *t += dt;
            let t = *t;
            if t >= GIVE_SECS {
                self.give = None;
            }
            let on = self.give.map(|_| t);
            for f in self.folk.iter_mut().filter(|f| f.ch == 0) {
                f.gift = on;
            }
        }
        // arrows fly on, and hit the hero or stop at something solid
        let mut loosed = Vec::new();
        for f in self.folk.iter_mut() {
            if let Some((p, d)) = f.take_shot() {
                loosed.push((p, d, 0.0));
            }
        }
        self.arrows.extend(loosed);
        let mut struck = false;
        let hero_safe = self.invuln > 0.0 || self.hp <= 0 || self.player.roll.is_some() || self.player.z >= 14.0;
        for a in self.arrows.iter_mut() {
            a.0 += a.1 * 230.0 * dt;
            a.2 += dt;
            if !hero_safe && !struck && (a.0 - hero).length() < 8.0 {
                struck = true;
                a.2 = 99.0;
                self.hp -= 1;
                self.invuln = 0.9;
                self.player.vel = a.1 * 300.0;
                self.player.swing = None;
                self.regen = 0.0;
            }
        }
        self.arrows.retain(|a| a.2 < 1.6 && !room.blocked(a.0));
        let mut talk_to = None;
        let mut teach = false;
        let mut thank = false;
        for (i, f) in self.folk.iter_mut().enumerate() {
            if f.take_blow() && self.invuln <= 0.0 && self.hp > 0 && self.player.roll.is_none() && self.player.z < 14.0
            {
                self.hp -= 1;
                self.invuln = 0.9;
                self.player.vel = (hero - f.pos).normalize_or_zero() * 380.0;
                self.player.swing = None;
                self.regen = 0.0;
            }
            f.mercy = self.ex.wise;
            if f.at_mercy() && (f.pos - hero).length() < 46.0 && self.talk_hint.is_none() && self.talk.is_none() {
                // a fallen enemy at the hero's mercy: E spares them, and another blow kills them
                self.talk_hint = Some(format!("{} SPARE   (ATTACK: KILL)", self.controls.hint(Action::Use)));
                if self.controls.pressed(Action::Use) && !self.talk_cancel {
                    f.spare();
                }
            }
            if f.mortal() {
                continue;
            }
            if f.arrived {
                f.arrived = false;
                if f.ch == crate::characters::YOUTH && self.thanks_due {
                    thank = true;
                }
                if f.ch == crate::characters::SHAMAN && self.raid_won && !self.fire_known {
                    teach = true;
                }
            }
            if f.goto.is_none()
                && !f.fight
                && (f.pos - hero).length() < 40.0
                && self.talk_hint.is_none()
                && self.talk.is_none()
                && self.give.is_none()
                && self.fade.is_none()
            {
                self.talk_hint = Some(format!("{} TALK", self.controls.hint(Action::Use)));
                if self.controls.pressed(Action::Use) && !self.talk_cancel {
                    talk_to = Some(i);
                }
            }
        }
        self.folk.retain(|f| !(f.leaving && f.goto.is_none()));
        if teach {
            self.teach_fire();
            return;
        }
        if thank {
            self.thank_hero();
            return;
        }
        let Some(i) = talk_to else { return };
        let ch = self.folk[i].ch;
        if ch == crate::characters::SHAMAN {
            if self.fire_known {
                self.say_as(ch, "THE FIRE IS YOURS NOW. FEED IT, AND IT WILL KEEP YOU.");
            } else if self.raid_won {
                self.teach_fire();
            } else if self.met & (1 << ch) == 0 {
                self.say_as(
                    ch,
                    "I KEEP THE SACRED GRAVES OF MY PEOPLE. A RIVAL TRIBE HAS BEEN RAIDING MY STORES, AND NOW THEY EYE THE GRAVES. PROTECT THE GRAVEYARD FROM THEM FOR A MINUTE AND I WILL TEACH YOU THE SECRET OF FIRE. WILL YOU?",
                );
                self.ask = Some((i, 0));
            } else {
                self.say_as(ch, "WILL YOU PROTECT THE GRAVES FOR A MINUTE, AND LEARN THE SECRET OF FIRE?");
                self.ask = Some((i, 0));
            }
        } else if ch == crate::characters::RIDER {
            self.rider_talk(i);
        } else if ch == crate::characters::THINKER {
            if self.ex.wise {
                self.say_as(ch, "STRIVE TO AVOID KILLING, IF YOU CAN. MEN ARE GIVEN LIFE BY GOD.");
            } else if self.ex.train_on {
                let left = 60 - self.ex.train.min(60);
                self.say_as(ch, &format!("KEEP MOVING. RUN, LEAP AND TUMBLE ON MY FIELD: {left} MORE SECONDS."));
            } else {
                self.say_as(
                    ch,
                    "A HEALTHY MIND NEEDS A HEALTHY BODY. EXERCISE ON MY FIELD FOR A FULL MINUTE, THE WAY THE GREAT GAMES DEMAND, AND I WILL TELL YOU WHAT I KNOW. WILL YOU EXERCISE?",
                );
                self.ask = Some((i, 0));
            }
        } else if ch == crate::characters::YOUTH {
            if self.ex.free {
                self.say_as(
                    ch,
                    "WE ARE FREE, AND WE WILL NOT FORGET WHO MADE US SO. YOU ARE WELCOME IN OUR PLAZA ALWAYS.",
                );
            } else {
                self.say_as(
                    ch,
                    "THE KING TAKES OUR HARVEST AND OUR SONS FOR HIS WARS, AND NO ONE DARES SPEAK. WILL YOU HELP US OVERTHROW HIM?",
                );
                self.ask = Some((i, 0));
            }
        } else if ch == crate::characters::PRIEST {
            self.priest_talk(i);
        } else if ch == crate::characters::DANCER {
            if self.ex.dance {
                self.say_as(ch, "THE EARTH HEARS YOUR FEET, WARRIOR.");
            } else {
                self.say_as(
                    ch,
                    "OUR PEOPLE DANCE TO WELCOME FRIENDS AND TO FRIGHTEN ENEMIES. WOULD YOU LEARN TO DANCE?",
                );
                self.ask = Some((i, 0));
            }
        } else if ch == crate::characters::MERLIN {
            if self.ex.crowned {
                self.say_as(ch, "GO, KING ARTHUR. YOUR PEOPLE ARE WAITING.");
            } else {
                self.begin_coronation(i);
            }
        } else if ch == crate::characters::SENATOR {
            let need = super::trials::FEED_NEED;
            if self.ex.law {
                self.say_as(ch, "REMEMBER: RIGHTS AND RESPONSIBILITIES GO TOGETHER, CITIZEN.");
            } else if self.meat >= need {
                self.meat -= need;
                self.ex.law = true;
                self.say_all(
                    ch,
                    &[
                        "THIS WILL FEED A HUNDRED FAMILIES TONIGHT. YOU HAVE DONE WHAT THE SENATE TALKED OF AND NEVER DID.",
                        "THE RIGHTS OF THE CITIZEN COME FROM GOD, NOT MAN.",
                        "THOSE WHO LEAD MUST REMEMBER THAT THEIR PURPOSE IS TO DEFEND THE RIGHTS OF MAN.",
                        "EACH CITIZEN HAS NOT ONLY RIGHTS, BUT RESPONSIBILITIES TO HIS FELLOWS.",
                    ],
                );
            } else {
                let have = self.meat;
                let knife = if self.knife { "" } else { " YOU WILL NEED A KNIFE: THE VIKING IN THE NORTH HAS ONE." };
                self.say_as(
                    ch,
                    &format!(
                        "THE POOR OF ROME GO HUNGRY, AND A CITY THAT LETS ITS PEOPLE STARVE IS NOT A REPUBLIC. BRING ME {need} PORTIONS OF MEAT: HUNT BEASTS AND BUTCHER THEM.{knife} YOU CARRY {have}."
                    ),
                );
            }
        } else if ch == crate::characters::SENSEI {
            if self.ex.fight {
                self.say_as(ch, "YOUR ARM IS TRAINED. NOW LET YOUR HEART BE TRAINED AS WELL.");
            } else if self.ex.planted {
                self.ex.fight = true;
                self.say_all(
                    ch,
                    &[
                        "YOU CARRIED SOMETHING DELICATE ACROSS THE WORLD WITHOUT BREAKING IT. THAT IS STRENGTH.",
                        "STAND LOW. LET THE WEIGHT FALL INTO YOUR HEELS, AND STRIKE FROM THE HIPS, NOT FROM THE ARM.",
                        "WATCH YOUR ENEMY'S SHOULDERS, NOT HIS BLADE. THE BODY ANNOUNCES THE BLOW BEFORE THE WEAPON DOES.",
                        "YOUR BLOWS NOW FALL HARDER. A TRUE BLADE WILL ADD TO THEM AGAIN.",
                    ],
                );
            } else if self.ex.flower_on {
                self.say_as(ch, "TAKE A FLOWER FROM THE PATCH, AND PLANT IT IN THE RING OF GIANTS. KEEP IT FROM HARM.");
            } else {
                self.say_as(
                    ch,
                    "A BLOW IS WON BEFORE IT IS STRUCK, BY THE FEET AND THE BREATH. BUT FIRST, WILL YOU DO ME A SERVICE OF GENTLENESS?",
                );
                self.ask = Some((i, 0));
            }
        } else if ch == crate::characters::MONK {
            if self.ex.destiny {
                self.say_as(ch, "BE YE THEREFORE PERFECT. WALK ON, PILGRIM.");
            } else if self.ex.still_on {
                let key = self.controls.hint(Action::Crouch);
                let left = 60 - self.ex.still.min(60);
                self.say_as(ch, &format!("SIT STILL BESIDE THESE STEPS AND HOLD {key}: {left} MORE SECONDS."));
            } else {
                self.say_as(ch, "TO KNOW YOUR DESTINY YOU MUST FIRST LEARN TO BE STILL. WILL YOU LEARN?");
                self.ask = Some((i, 0));
            }
        } else if ch == crate::characters::SAGE {
            if self.flute {
                self.say_as(ch, "THE WIND IS IN YOUR FLUTE NOW. PLAY IT WELL, TRAVELLER.");
            } else if self.ex.dragon_done {
                // the lesson itself is run by `lesson_step`
                if let Some(f) = self.folk.get_mut(i) {
                    f.lesson = Some(0.0);
                }
            } else if self.ex.dragon_on {
                self.say_as(
                    ch,
                    "THE DRAGON SLEEPS NORTH OF THE LONG WALL. TOUCH IT AND ESCAPE ALIVE, AND I WILL TEACH YOU.",
                );
            } else {
                self.say_as(ch, "THE FLUTE IS MORE THAN WOOD AND BREATH, AND ITS SONG MUST BE WON FROM THE DRAGON. WILL YOU SEEK IT?");
                self.ask = Some((i, 0));
            }
        } else if ch == crate::characters::ELDER {
            self.elder_talk(i);
        } else if ch != 0 {
            self.say_as(ch, "");
        } else if self.knife {
            let m = self.meat;
            let text = if m == 0 {
                "YOU CARRY NO MEAT. HUNT, THEN HOLD R BESIDE THE FALLEN BEAST.".to_owned()
            } else {
                format!("YOU CARRY {m} {}.", if m == 1 { "PIECE OF MEAT" } else { "PIECES OF MEAT" })
            };
            self.say_as(0, &text);
        } else if self.ex.wolves >= 3 {
            self.knife = true;
            self.ask = None;
            self.say_all(
                0,
                &[
                    "THE SHEEP WILL SLEEP SOUNDLY TONIGHT. YOU HAVE A STRONG ARM AND A QUICK EYE.",
                    "TAKE MY HUNTING KNIFE. IT HAS SKINNED A HUNDRED BEASTS.",
                    "WHEN A BEAST LIES FALLEN, STAND BESIDE IT AND HOLD R. A TAP STILL LIFTS IT ONTO YOUR SHOULDERS.",
                    "THE KNIFE TAKES THE MEAT AND LEAVES THE BONES. ASK ME AND I WILL TELL YOU HOW MUCH YOU CARRY.",
                ],
            );
        } else if self.ex.wolf_on {
            let left = 3 - self.ex.wolves;
            self.say_as(0, &format!("THE WOLVES STILL PROWL THESE HILLS. {left} MORE TO KILL."));
        } else {
            self.say_as(
                0,
                "WOLVES HAVE BEEN EATING OUR SHEEP, AND WE ARE TIRED OF IT. KILL THE THREE THAT HAUNT THIS HILL, AND MY HUNTING KNIFE IS YOURS. WILL YOU HUNT THEM?",
            );
            self.ask = Some((i, 0));
        }
    }

    /// The grab key. A carcass (with the knife) or a stick on the ground (once fire is known) is worked by holding the key;
    /// a tap does the ordinary thing. Returns true when the key was tapped (or, with nothing to hold, pressed).
    pub(crate) fn grab_key(&mut self, hero: Vec2, dt: f32) -> bool {
        let c = &self.controls;
        let (pressed, down, released) = (c.pressed(Action::Grab), c.down(Action::Grab), c.released(Action::Grab));
        let free = self.player.swing.is_none()
            && !self.player.airborne
            && self.lift_anim.is_none()
            && self.talk.is_none()
            && self.give.is_none()
            && self.pull.is_none();
        let nearest = |pts: Vec<(usize, Vec2)>, reach: f32| {
            pts.into_iter()
                .filter(|(_, p)| (*p - hero).length() < reach)
                .min_by(|a, b| (a.1 - hero).length().total_cmp(&(b.1 - hero).length()))
        };
        let carcass = if self.knife {
            let pts = self.critters.iter().enumerate().filter(|(_, c)| c.butcherable()).map(|(i, c)| (i, c.pos));
            nearest(pts.collect(), butcher::REACH)
        } else {
            None
        };
        let stick = if self.fire_known {
            nearest(self.ground_sticks.iter().copied().enumerate().collect(), sticks::REACH)
        } else {
            None
        };
        // what holding the key would work on: whichever is nearer
        let target = match (carcass, stick) {
            (Some(c), Some(s)) if (s.1 - hero).length() < (c.1 - hero).length() => Some((false, s.0)),
            (Some(c), _) => Some((true, c.0)),
            (None, Some(s)) => Some((false, s.0)),
            (None, None) => None,
        };
        if target.is_none()
            || self.carried.is_some()
            || self.stick
            || self.player.flower
            || self.player.treasure
            || !free
        {
            self.grab_hold = 0.0;
            return pressed && free;
        }
        if pressed {
            self.grab_hold = 0.001;
        }
        if self.grab_hold > 0.0 {
            if down {
                self.grab_hold += dt;
                if self.grab_hold >= butcher::HOLD_SECS {
                    self.grab_hold = 0.0;
                    match target {
                        Some((true, i)) => self.butcher = Some((i, 0.0)),
                        Some((false, j)) => self.lighting = Some((j, 0.0)),
                        None => {}
                    }
                }
            } else if released {
                self.grab_hold = 0.0;
                return true;
            }
        }
        false
    }

    /// The butchering in progress: the hero kneels over the carcass and works until it is done or they let go.
    pub(crate) fn butcher_step(&mut self, hero: Vec2, dt: f32) {
        let Some((i, t)) = self.butcher else { return };
        let ok = self.controls.down(Action::Grab)
            && self.invuln <= 0.0
            && self.critters.get(i).is_some_and(|c| c.butcherable() && (c.pos - hero).length() < butcher::REACH + 6.0);
        if !ok {
            self.butcher = None;
            return;
        }
        let t = t + dt;
        let to = self.critters[i].pos - hero;
        let p = &mut self.player;
        p.vel = Vec2::ZERO;
        p.move_local = Vec2::ZERO;
        p.swing = None;
        p.crouching = false;
        p.facing = to.y.atan2(to.x);
        p.animate(dt);
        p.forced = Some(butcher::pose(t));
        if t >= butcher::WORK_SECS {
            let m = butcher::yield_of(self.critters[i].species);
            self.critters[i].bones = true;
            self.meat = self.meat.saturating_add(m);
            self.butcher = None;
            self.player.puff(8, 90.0);
        } else {
            self.butcher = Some((i, t));
        }
    }
}
