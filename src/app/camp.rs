use crate::characters::{RAIDER, SHAMAN};
use crate::folk::Folk;
use crate::*;

// Branches, fire-making, and the medicine man's raid on the graveyard.

/// Seconds the hero must hold the graveyard.
pub const RAID_SECS: f32 = 60.0;

pub struct Raid {
    /// Seconds into the raid (it runs while nobody is speaking).
    pub t: f32,
    spawn: f32,
    sent: u32,
}

impl Raid {
    pub fn new() -> Raid {
        Raid { t: 0.0, spawn: 1.5, sent: 0 }
    }
}

impl App {
    /// The tree whose foot is within reach, if any.
    pub(crate) fn tree_near(&self, room: &Room, hero: Vec2) -> bool {
        room.props.iter().any(|p| props::has_canopy(p.kind) && (vec2(p.x, p.y) - hero).length() < sticks::REACH)
    }

    /// Put the held branch on the ground just ahead of the hero.
    pub(crate) fn drop_stick(&mut self, room: &Room, hero: Vec2) {
        let ahead = hero + dir_vec(self.player.facing) * 16.0;
        self.ground_sticks.push(if room.blocked(ahead) { hero } else { ahead });
        self.stick = false;
    }

    /// Pulling a branch, working the fire drill, and the raid, for one frame of the open world.
    pub(crate) fn camp_step(&mut self, room: &Room, hero: Vec2, dt: f32) {
        self.player.stick = self.stick;
        // pulling a branch off a tree
        if let Some(t) = self.pull {
            let t = t + dt;
            let p = &mut self.player;
            p.vel = Vec2::ZERO;
            p.move_local = Vec2::ZERO;
            p.swing = None;
            p.animate(dt);
            p.forced = Some(sticks::pull_pose(t / sticks::PULL_SECS));
            if t >= sticks::PULL_SECS {
                self.pull = None;
                self.stick = true;
                self.player.stick = true;
                self.player.puff(5, 70.0);
            } else {
                self.pull = Some(t);
            }
        }
        // the fire drill
        if let Some((j, t)) = self.lighting {
            let near = self.ground_sticks.get(j).is_some_and(|s| (*s - hero).length() < sticks::REACH);
            if !self.controls.down(Action::Grab) || !near || self.invuln > 0.0 {
                self.lighting = None;
            } else {
                let t = t + dt;
                let spot = self.ground_sticks[j];
                let to = spot - hero;
                let p = &mut self.player;
                p.vel = Vec2::ZERO;
                p.move_local = Vec2::ZERO;
                p.swing = None;
                p.facing = to.y.atan2(to.x);
                p.animate(dt);
                p.forced = Some(sticks::drill_pose(t));
                if t >= sticks::LIGHT_SECS {
                    self.ground_sticks.remove(j);
                    self.fires.push(spot);
                    self.lighting = None;
                    self.player.puff(6, 80.0);
                } else {
                    self.lighting = Some((j, t));
                }
            }
        }
        self.raid_step(room, hero, dt);
    }

    /// The raid: raiders come one or two at a time until the minute is up.
    fn raid_step(&mut self, room: &Room, hero: Vec2, dt: f32) {
        // fallen raiders lie a moment and are gone
        self.folk.retain(|f| !(f.ch == RAIDER && f.gone()));
        let Some(raid) = self.raid.as_mut() else { return };
        if self.room != rooms::SPIRIT_FIELD {
            self.raid = None;
            return;
        }
        if self.talk.is_none() {
            raid.t += dt;
            raid.spawn -= dt;
        }
        let active = self.folk.iter().filter(|f| f.ch == RAIDER && f.fight).count();
        let allowed = if raid.t < 20.0 { 1 } else { 2 };
        if raid.t < RAID_SECS - 4.0 && active < allowed && raid.spawn <= 0.0 && self.talk.is_none() {
            raid.spawn = 3.5;
            raid.sent += 1;
            // they come in from the east or the west edge of the field
            let side = if canvas::rnd(raid.sent as i32, 5, 91) < 0.5 { 60.0 } else { 900.0 };
            let y = 150.0 + canvas::rnd(raid.sent as i32, 6, 91) * 300.0;
            let mut r = Folk::new(RAIDER, folk::free_near(room, vec2(side, y)));
            r.challenge();
            self.folk.push(r);
        }
        if raid.t >= RAID_SECS {
            // the minute is up: the raiders flee and the medicine man comes back to the hero
            self.folk.retain(|f| f.ch != RAIDER);
            self.raid = None;
            self.raid_won = true;
            let mut m = Folk::new(SHAMAN, vec2(920.0, 300.0));
            let beside = hero + vec2(34.0, 6.0);
            m.goto = Some(if room.blocked(beside) { hero + vec2(-34.0, 6.0) } else { beside });
            self.folk.push(m);
        }
    }

    /// The lesson, once the medicine man has walked back to the hero.
    pub(crate) fn teach_fire(&mut self) {
        self.fire_known = true;
        self.say_all(
            SHAMAN,
            &[
                "YOU STOOD LIKE AN OAK WHEN THE STORM CAME. THE GRAVES OF MY PEOPLE ARE SAFE, AND I KEEP MY WORD.",
                "TAKE A DRY BRANCH FROM A TREE AND LAY IT ON THE GROUND. KNEEL BESIDE IT, HOLD R, AND WORK THE DRILL UNTIL THE SMOKE RISES.",
                "BE PATIENT. FIRE IS A SLEEPING SPIRIT, AND IT WAKES ONLY FOR THOSE WHO ARE NOT IN A HURRY. WATCH.",
            ],
        );
    }

    /// Begin the raid: the medicine man walks away and the raiders come.
    pub(crate) fn start_raid(&mut self, i: usize) {
        self.raid = Some(Raid::new());
        if let Some(f) = self.folk.get_mut(i) {
            f.goto = Some(vec2(-40.0, 170.0));
            f.leaving = true;
        }
        self.say_as(SHAMAN, "THEN HOLD THE GRAVES. I WILL WATCH FROM THE HILLS, AND I WILL COME BACK WHEN IT IS OVER.");
    }
}
