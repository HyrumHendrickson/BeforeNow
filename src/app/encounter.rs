//! Fights set in a room. A task describes one with a `Plan` (who comes, standing ready or in waves from the edges, a
//! leader who comes last, and how it is won); every fight then runs the same way here, and the task hears back through
//! `App::encounter_event` when foes fall and when it is won.

use crate::creatures::{Critter, Spawn, Species};
use crate::folk::{self, Folk};
use crate::*;

/// Who comes to fight.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Foe {
    /// A person from the roster (`characters::CHARS`).
    Person(usize),
    /// An animal: a bear, wolves, sharks.
    Animal(Species),
}

pub enum Entry {
    /// Standing at these places (art pixels) when the fight begins.
    At(Vec<Vec2>),
    /// `total` foes come in from the west and east edges, between the heights `ys`, one every `every` seconds, with no
    /// more than `alive[sent]` standing at once (the last entry holds for the rest).
    Waves { total: u32, every: f32, alive: &'static [usize], ys: (f32, f32) },
}

pub enum Goal {
    /// Every foe, and the leader, beaten.
    Beat,
    /// Still standing after so many seconds (the foes then flee); the words show over the world with the time left.
    Hold(f32, &'static str),
}

/// What a fight is for; the task that set it is told how it goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Task {
    Wolves,
    Sharks,
    Tomb(usize),
    Trail(usize),
    Keep(usize),
    Raid,
    Revolt,
}

pub struct Plan {
    pub task: Task,
    pub foe: Foe,
    pub entry: Entry,
    /// A person who comes once all the others are beaten, where, and what is said when he does.
    pub leader: Option<(usize, Vec2, &'static str)>,
    pub goal: Goal,
}

pub enum Event {
    /// So many foes fell this frame.
    Fell(usize),
    Won,
}

pub struct Encounter {
    plan: Plan,
    /// Seconds the fight has run (it runs while nobody is speaking).
    t: f32,
    spawn: f32,
    sent: u32,
    placed: bool,
    standing: usize,
    leader_out: bool,
}

impl Encounter {
    pub fn new(plan: Plan) -> Encounter {
        Encounter { plan, t: 0.0, spawn: 1.5, sent: 0, placed: false, standing: 0, leader_out: false }
    }

    /// The words and the seconds left of a fight that must be held.
    pub fn hold_left(&self) -> Option<(&'static str, f32)> {
        match self.plan.goal {
            Goal::Hold(secs, words) => Some((words, (secs - self.t).max(0.0))),
            Goal::Beat => None,
        }
    }
}

impl App {
    /// Put foe `foe` in the fight near `at`.
    fn spawn_foe(&mut self, room: &Room, foe: Foe, at: Vec2, n: u32) {
        match foe {
            Foe::Person(ch) => {
                let mut f = Folk::new(ch, folk::free_near(room, at));
                f.challenge();
                f.band = true;
                self.here.folk.push(f);
            }
            Foe::Animal(species) => {
                let at = if creatures::swims(species) { at } else { folk::free_near(room, at) };
                let mut c = Critter::new(&Spawn { species, x: at.x, y: at.y, range: 60.0 }, 40 + n);
                c.band = true;
                self.here.critters.push(c);
            }
        }
    }

    /// Foes of the fight still standing.
    fn standing(&self, foe: Foe) -> usize {
        match foe {
            Foe::Person(_) => self.here.folk.iter().filter(|f| f.band && !f.beaten).count(),
            Foe::Animal(_) => self.here.critters.iter().filter(|c| c.band && !c.dead()).count(),
        }
    }

    /// One frame of the fight in this room, if there is one.
    pub(crate) fn encounter_step(&mut self, room: &Room, hero: Vec2, dt: f32) {
        // the fallen lie a moment and are gone
        self.here.folk.retain(|f| !f.gone());
        self.here.critters.retain(|c| !c.gone());
        if std::mem::take(&mut self.here.encounter_due) && self.here.encounter.is_none() {
            self.here.encounter = self.plan_here(room).map(Encounter::new);
        }
        let Some(mut e) = self.here.encounter.take() else { return };
        let calm = self.talk.line.is_none();
        if !e.placed {
            e.placed = true;
            if let Entry::At(spots) = &e.plan.entry {
                for (n, &at) in spots.clone().iter().enumerate() {
                    self.spawn_foe(room, e.plan.foe, at, n as u32);
                }
            }
            e.standing = self.standing(e.plan.foe);
        }
        if calm {
            e.t += dt;
            e.spawn -= dt;
        }
        let mut events = Vec::new();
        let now = self.standing(e.plan.foe);
        if now < e.standing {
            events.push(Event::Fell(e.standing - now));
        }
        e.standing = now;
        let mut waves_done = true;
        if let Entry::Waves { total, every, alive, ys } = e.plan.entry {
            waves_done = e.sent >= total;
            let open = match e.plan.goal {
                Goal::Hold(secs, _) => e.t < secs - 4.0,
                Goal::Beat => true,
            };
            let cap = alive[(e.sent as usize).min(alive.len() - 1)];
            if calm && open && !waves_done && now < cap && e.spawn <= 0.0 {
                e.sent += 1;
                e.spawn = every;
                let side = if canvas::rnd(e.sent as i32, 5, 91) < 0.5 { 60.0 } else { 900.0 };
                let y = ys.0 + canvas::rnd(e.sent as i32, 6, 91) * (ys.1 - ys.0);
                self.spawn_foe(room, e.plan.foe, vec2(side, y), e.sent);
                e.standing += 1;
            }
        }
        if let Some((ch, at, words)) = e.plan.leader {
            if !e.leader_out && waves_done && e.standing == 0 && calm {
                e.leader_out = true;
                self.spawn_foe(room, Foe::Person(ch), at, 0);
                e.standing += 1;
                self.say(words);
            }
        }
        let won = match e.plan.goal {
            Goal::Hold(secs, _) => e.t >= secs,
            Goal::Beat => waves_done && e.standing == 0 && (e.plan.leader.is_none() || e.leader_out),
        };
        let task = e.plan.task;
        if won {
            // those still standing run off
            self.here.folk.retain(|f| !(f.band && !f.beaten));
            events.push(Event::Won);
        } else {
            self.here.encounter = Some(e);
        }
        for ev in events {
            self.encounter_event(room, hero, task, ev);
        }
    }

    /// The fight a task sets in this room as the hero comes in (or takes the task up here), if any.
    fn plan_here(&self, room: &Room) -> Option<Plan> {
        self.wolf_plan().or_else(|| self.shark_plan(room)).or_else(|| self.tomb_plan()).or_else(|| self.keep_plan())
    }

    /// Tell the task how its fight goes.
    fn encounter_event(&mut self, room: &Room, hero: Vec2, task: Task, ev: Event) {
        match (task, ev) {
            (Task::Wolves, Event::Fell(n)) => self.wolves_fell(n),
            (Task::Sharks, Event::Fell(n)) => self.sharks_fell(n),
            (Task::Tomb(t), Event::Won) => self.tomb_won(t),
            (Task::Trail(l), Event::Won) => self.trail_won(room, l),
            (Task::Keep(n), Event::Won) => self.keep_won(n),
            (Task::Raid, Event::Won) => self.raid_held(room, hero),
            (Task::Revolt, Event::Won) => self.revolt_won(room, hero),
            _ => {}
        }
    }

    /// Person `ch` walks in from `from` and comes to stand beside the hero (to thank or to teach them).
    pub(crate) fn come_to_hero(&mut self, room: &Room, hero: Vec2, ch: usize, from: Vec2) {
        let mut f = Folk::new(ch, from);
        let beside = hero + vec2(34.0, 6.0);
        f.goto = Some(if room.blocked(beside) { hero + vec2(-34.0, 6.0) } else { beside });
        self.here.folk.push(f);
    }
}
