use super::encounter::{Encounter, Entry, Foe, Goal, Plan, Task};
use super::talk::{Cue, Line};
use crate::characters::{RAIDER, SHAMAN};
use crate::*;

// Branches, fire-making, and the medicine man's raid on the graveyard.

/// Seconds the hero must hold the graveyard.
const RAID_SECS: f32 = 60.0;

impl App {
    /// The tree whose foot is within reach, if any.
    pub(crate) fn tree_near(&self, room: &Room, hero: Vec2) -> bool {
        room.props.iter().any(|p| props::has_canopy(p.kind) && (vec2(p.x, p.y) - hero).length() < sticks::REACH)
    }

    /// Put the held branch on the ground just ahead of the hero.
    pub(crate) fn drop_stick(&mut self, room: &Room, hero: Vec2) {
        let ahead = hero + dir_vec(self.player.facing) * 16.0;
        self.here.sticks.push(if room.blocked(ahead) { hero } else { ahead });
        self.stick = false;
    }

    /// Pulling a branch and working the fire drill, for one frame of the open world.
    pub(crate) fn camp_step(&mut self, hero: Vec2, dt: f32) {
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
            let near = self.here.sticks.get(j).is_some_and(|s| (*s - hero).length() < sticks::REACH);
            if !self.controls.down(Action::Grab) || !near || self.invuln > 0.0 {
                self.lighting = None;
            } else {
                let t = t + dt;
                let spot = self.here.sticks[j];
                let to = spot - hero;
                let p = &mut self.player;
                p.vel = Vec2::ZERO;
                p.move_local = Vec2::ZERO;
                p.swing = None;
                p.facing = to.y.atan2(to.x);
                p.animate(dt);
                p.forced = Some(sticks::drill_pose(t));
                if t >= sticks::LIGHT_SECS {
                    self.here.sticks.remove(j);
                    self.here.fires.push(spot);
                    self.lighting = None;
                    self.player.puff(6, 80.0);
                } else {
                    self.lighting = Some((j, t));
                }
            }
        }
    }

    /// The minute is up: the raiders flee and the medicine man comes back to the hero.
    pub(crate) fn raid_held(&mut self, room: &Room, hero: Vec2) {
        self.tasks.raid_won = true;
        self.come_to_hero(room, hero, SHAMAN, vec2(920.0, 300.0));
    }

    /// The lesson, once the medicine man has walked back to the hero.
    pub(crate) fn teach_fire(&mut self) {
        self.pr.set(Flag::Fire);
        self.say_lines(vec![
            Line::new(SHAMAN, "YOU STOOD LIKE AN OAK WHEN THE STORM CAME. THE GRAVES OF MY PEOPLE ARE SAFE, AND I KEEP MY WORD."),
            Line::new(SHAMAN, "TAKE A DRY BRANCH FROM A TREE AND LAY IT ON THE GROUND. KNEEL BESIDE IT, HOLD R, AND WORK THE DRILL UNTIL THE SMOKE RISES."),
            Line::new(SHAMAN, "BE PATIENT. FIRE IS A SLEEPING SPIRIT, AND IT WAKES ONLY FOR THOSE WHO ARE NOT IN A HURRY. WATCH.")
                .cue(Cue::ShowFire),
        ]);
    }

    /// Begin the raid: the medicine man walks away and the raiders come.
    pub(crate) fn start_raid(&mut self) {
        self.here.encounter = Some(Encounter::new(Plan {
            task: Task::Raid,
            foe: Foe::Person(RAIDER),
            entry: Entry::Waves { total: u32::MAX, every: 3.5, alive: &[1, 1, 1, 1, 1, 2], ys: (150.0, 450.0) },
            leader: None,
            goal: Goal::Hold(RAID_SECS, "HOLD THE GRAVES"),
        }));
        if let Some(f) = self.folk_of(SHAMAN) {
            f.goto = Some(vec2(-40.0, 170.0));
            f.leaving = true;
        }
        self.say_as(SHAMAN, "THEN HOLD THE GRAVES. I WILL WATCH FROM THE HILLS, AND I WILL COME BACK WHEN IT IS OVER.");
    }
}
