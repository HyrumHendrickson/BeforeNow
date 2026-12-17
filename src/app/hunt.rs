use crate::butcher;
use crate::*;

/// Seconds the knife takes to change hands.
const GIVE_SECS: f32 = 3.0;

// The folk (Leif's knife, mercy for the fallen, who may be talked to) and butchering a carcass.
impl App {
    /// The folk: the knife for whoever beats Leif, mercy for the fallen, and talk.
    pub(crate) fn folk_step(&mut self, hero: Vec2, dt: f32) {
        // those who walked out of the room are gone (first, so the indices below stay valid)
        self.here.folk.retain(|f| !(f.leaving && f.goto.is_none()));
        if let Some(t) = self.talk.give.as_mut() {
            *t += dt;
            let t = *t;
            if t >= GIVE_SECS {
                self.talk.give = None;
            }
            let on = self.talk.give.map(|_| t);
            for f in self.here.folk.iter_mut().filter(|f| f.ch == crate::characters::LEIF) {
                f.gift = on;
            }
        }
        let mut talk_to = None;
        let mut arrived = None;
        for f in self.here.folk.iter_mut() {
            f.mercy = self.pr.has(Flag::Wise);
            if f.at_mercy() && (f.pos - hero).length() < 46.0 && self.talk.hint.is_none() && self.talk.line.is_none() {
                // a fallen enemy at the hero's mercy: E spares them, and another blow kills them
                self.talk.hint = Some(format!("{} SPARE   (ATTACK: KILL)", self.controls.hint(Action::Use)));
                if self.controls.pressed(Action::Use) && !self.talk.cancel {
                    f.spare();
                }
            }
            if f.mortal() {
                continue;
            }
            if std::mem::take(&mut f.arrived) {
                arrived = Some(f.ch);
            }
            if f.goto.is_none()
                && !f.fight
                && (f.pos - hero).length() < 40.0
                && self.talk.hint.is_none()
                && self.talk.line.is_none()
                && self.talk.give.is_none()
                && self.fade.is_none()
            {
                self.talk.hint = Some(format!("{} TALK", self.controls.hint(Action::Use)));
                if self.controls.pressed(Action::Use) && !self.talk.cancel {
                    talk_to = Some(f.ch);
                }
            }
        }
        if let Some(ch) = arrived {
            self.arrive(ch);
        } else if let Some(ch) = talk_to {
            self.talk_to(ch);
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
            && self.talk.line.is_none()
            && self.talk.give.is_none()
            && self.pull.is_none();
        let nearest = |pts: Vec<(usize, Vec2)>, reach: f32| {
            pts.into_iter()
                .filter(|(_, p)| (*p - hero).length() < reach)
                .min_by(|a, b| (a.1 - hero).length().total_cmp(&(b.1 - hero).length()))
        };
        let carcass = if self.pr.has(Flag::Knife) {
            let pts = self.here.critters.iter().enumerate().filter(|(_, c)| c.butcherable()).map(|(i, c)| (i, c.pos));
            nearest(pts.collect(), butcher::REACH)
        } else {
            None
        };
        let stick = if self.pr.has(Flag::Fire) {
            nearest(self.here.sticks.iter().copied().enumerate().collect(), sticks::REACH)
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
            && self
                .here
                .critters
                .get(i)
                .is_some_and(|c| c.butcherable() && (c.pos - hero).length() < butcher::REACH + 6.0);
        if !ok {
            self.butcher = None;
            return;
        }
        let t = t + dt;
        let to = self.here.critters[i].pos - hero;
        let p = &mut self.player;
        p.vel = Vec2::ZERO;
        p.move_local = Vec2::ZERO;
        p.swing = None;
        p.crouching = false;
        p.facing = to.y.atan2(to.x);
        p.animate(dt);
        p.forced = Some(butcher::pose(t));
        if t >= butcher::WORK_SECS {
            let m = butcher::yield_of(self.here.critters[i].species);
            self.here.critters[i].bones = true;
            self.pr.put(Count::Meat, self.pr.get(Count::Meat).saturating_add(m));
            self.butcher = None;
            self.player.puff(8, 90.0);
        } else {
            self.butcher = Some((i, t));
        }
    }
}
