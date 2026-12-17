//! The folk: every person in the world who is not Arthur or the druid (teachers, raiders, guards, kings). They stand
//! where their people would, breathe, turn to watch Arthur, are sent on walks by the story, and fight back when struck:
//! melee fighters close in and swing, archers keep their distance and shoot (`combat::Foe`).

use crate::anim::{AnimInput, Animator};
use crate::characters::CHARS;
use crate::combat::missile::Kind;
use crate::combat::{Foe, Missile, Vitals};
use crate::druid;
use crate::rig::Pose;
use crate::world::Room;
use macroquad::prelude::*;

/// How close (art pixels) Arthur must be for them to turn and watch him.
pub const WATCH: f32 = 260.0;
/// Turning speed, radians a second.
const TURN: f32 = 4.0;

/// Blows a duellist takes before he yields.
const DUEL_HP: i32 = 6;
/// Walking speed of a duellist, art pixels a second.
const DUEL_SPEED: f32 = 62.0;
/// Walking speed when sent somewhere.
const WALK: f32 = 58.0;
/// How near a duellist must be to swing, and how far his axe reaches (art pixels).
const SWING_AT: f32 = 26.0;
/// Speed of an arrow, art pixels a second.
const ARROW_SPEED: f32 = 230.0;
pub const REACH: f32 = 32.0;

pub struct Folk {
    /// The figure in the roster (`characters::CHARS`).
    pub ch: usize,
    pub pos: Vec2,
    /// The way they face, an angle as for the hero (0 east, pi/2 towards the viewer).
    pub face: f32,
    clock: f32,
    /// A duel is on: he walks up to the hero and swings at them.
    pub fight: bool,
    pub life: Vitals,
    /// He has been beaten in a duel and stands down.
    pub beaten: bool,
    /// Seconds until he may swing again.
    cool: f32,
    swing: Option<f32>,
    landed: bool,
    moving: bool,
    anim: Option<Animator>,
    fpose: Option<Pose>,
    /// Seconds into holding out the hunting knife to the hero.
    pub gift: Option<f32>,
    /// Seconds into the flute lesson he is giving, if one is running.
    pub lesson: Option<f32>,
    /// Walking to a place (and, if `leaving`, out of the room for good); `arrived` is set once, on reaching it.
    pub goto: Option<Vec2>,
    pub leaving: bool,
    pub arrived: bool,
    /// Sent by a fight (`app::encounter`), and counted by it.
    pub band: bool,
    /// Once the hero knows mercy, a fallen enemy waits to be spared or killed: 0 undecided, 1 killed, 2 spared.
    pub fate: u8,
    pub mercy: bool,
    /// An arrow loosed this frame (reported once).
    shot: Option<Missile>,
}

/// The nearest standing place to `want` that is not solid.
pub fn free_near(room: &Room, want: Vec2) -> Vec2 {
    for r in (0..60).map(|i| i as f32 * 6.0) {
        for k in 0..12 {
            let a = k as f32 / 12.0 * std::f32::consts::TAU;
            let p = want + vec2(a.cos() * r, a.sin() * r * 0.7);
            if !room.blocked(p) && !room.blocked(p + vec2(10.0, 0.0)) && !room.blocked(p - vec2(10.0, 0.0)) {
                return p;
            }
        }
    }
    want
}

pub fn spawn_room(room: &Room) -> Vec<Folk> {
    room.folk.iter().map(|&(ch, x, y)| Folk::new(ch, free_near(room, vec2(x, y)))).collect()
}

impl Folk {
    pub fn new(ch: usize, pos: Vec2) -> Folk {
        Folk {
            ch,
            pos,
            face: std::f32::consts::FRAC_PI_2,
            clock: 0.0,
            fight: false,
            life: Vitals::new(DUEL_HP),
            beaten: false,
            cool: 0.0,
            swing: None,
            landed: false,
            moving: false,
            anim: None,
            fpose: None,
            gift: None,
            lesson: None,
            goto: None,
            leaving: false,
            arrived: false,
            band: false,
            fate: 0,
            mercy: false,
            shot: None,
        }
    }

    /// `hero` is Arthur's feet in art pixels.
    pub fn update(&mut self, room: &Room, hero: Vec2, dt: f32) {
        self.clock += dt;
        self.life.tick(room, &mut self.pos, dt);
        let to = hero - self.pos;
        self.moving = false;
        if let Some(target) = self.goto {
            let d = target - self.pos;
            if d.length() < 3.0 {
                self.goto = None;
                self.arrived = true;
            } else {
                self.pos += d.normalize_or_zero() * WALK * dt;
                self.face = d.y.atan2(d.x);
                self.moving = true;
            }
            self.animate(dt, None);
            return;
        }
        if self.fight {
            self.duel(room, to, dt);
            return;
        }
        if to.length() < WATCH {
            let want = to.y.atan2(to.x);
            let mut d = want - self.face;
            while d > std::f32::consts::PI {
                d -= std::f32::consts::TAU;
            }
            while d < -std::f32::consts::PI {
                d += std::f32::consts::TAU;
            }
            self.face += d.clamp(-TURN * dt, TURN * dt);
        }
    }

    /// One frame of the duel: face the hero, walk up, swing the axe and rest between swings.
    fn duel(&mut self, room: &Room, to: Vec2, dt: f32) {
        self.face = to.y.atan2(to.x);
        self.cool -= dt;
        let weapon = CHARS[self.ch].weapon;
        if weapon == crate::combat::Weapon::Bow {
            return self.archer(room, to, dt);
        }
        if let Some(t) = self.swing {
            let t = t + dt;
            // the blow lands halfway through the swing
            if t >= weapon.duration() * 0.5 && self.swing.is_some_and(|o| o < weapon.duration() * 0.5) {
                self.landed = to.length() < REACH;
            }
            self.swing = if t >= weapon.duration() { None } else { Some(t) };
        } else if to.length() > SWING_AT * 0.8 {
            let step = to.normalize_or_zero() * DUEL_SPEED * dt;
            if !room.blocked(self.pos + step) {
                self.pos += step;
                self.moving = true;
            }
        }
        if self.swing.is_none() && self.cool <= 0.0 && to.length() < SWING_AT {
            self.swing = Some(0.0);
            self.cool = weapon.duration() + 1.1;
        }
        self.animate(dt, self.swing.map(|t| t / weapon.duration()));
    }

    /// An archer's fight: keeps his distance, draws and looses an arrow, backs off when the hero comes close.
    fn archer(&mut self, room: &Room, to: Vec2, dt: f32) {
        let weapon = CHARS[self.ch].weapon;
        let d = to.length();
        let dir = to.normalize_or_zero();
        if let Some(t) = self.swing {
            let was = t / weapon.duration();
            let t = t + dt;
            if was < 0.78 && t / weapon.duration() >= 0.78 {
                self.shot = Some(Missile::new(Kind::Arrow, self.pos, dir * ARROW_SPEED));
            }
            self.swing = if t >= weapon.duration() { None } else { Some(t) };
        }
        // he walks while he is not drawing: away when the hero is near, closer when they are far
        let way = if d < 90.0 {
            -dir
        } else if d > 190.0 {
            dir
        } else {
            Vec2::ZERO
        };
        if self.swing.is_none() && way != Vec2::ZERO {
            let step = way * DUEL_SPEED * dt;
            if !room.blocked(self.pos + step) {
                self.pos += step;
                self.moving = true;
            }
        }
        if self.swing.is_none() && self.cool <= 0.0 && d < 280.0 {
            self.swing = Some(0.0);
            self.cool = weapon.duration() + 1.0;
        }
        self.animate(dt, self.swing.map(|t| t / weapon.duration()));
    }

    /// The arrow he loosed this frame, if any.
    pub fn take_shot(&mut self) -> Option<Missile> {
        self.shot.take()
    }

    /// Step the walking and swinging animation.
    fn animate(&mut self, dt: f32, swing: Option<f32>) {
        let input =
            AnimInput { moving: if self.moving { vec2(0.9, 0.0) } else { Vec2::ZERO }, swing, ..Default::default() };
        let ch = self.ch;
        self.fpose = Some(self.anim.get_or_insert_with(|| Animator::new(ch)).update(ch, dt, &input));
    }

    /// Raiders and the king's troops fall when beaten (the others only yield).
    pub fn mortal(&self) -> bool {
        use crate::characters::{GUARD, RAIDER, SOLDIER, TYRANT, WARLORD};
        matches!(self.ch, RAIDER | SOLDIER | TYRANT | GUARD | WARLORD)
    }

    /// Fallen for good: killed, or beaten before the hero knew mercy.
    pub fn down(&self) -> bool {
        self.mortal() && self.beaten && (self.fate == 1 || !self.mercy)
    }

    /// Fallen, and waiting for the hero to choose between mercy and the blade.
    pub fn at_mercy(&self) -> bool {
        self.mortal() && self.beaten && self.mercy && self.fate == 0
    }

    /// Gone from the world: a body that has lain a moment.
    pub fn gone(&self) -> bool {
        self.down() && self.life.hurt > 1.6
    }

    /// The hero spares them: they get up and leave.
    pub fn spare(&mut self) {
        self.fate = 2;
        self.leaving = true;
        self.goto = Some(vec2(if self.pos.x < 480.0 { -60.0 } else { 1020.0 }, self.pos.y));
    }

    /// Blows a fighter takes before he yields or falls.
    pub fn max_hp(&self) -> i32 {
        use crate::characters::{GUARD, RAIDER, SOLDIER, TYRANT, WARLORD};
        match self.ch {
            RAIDER | SOLDIER | GUARD => 3,
            TYRANT | WARLORD => 10,
            _ => DUEL_HP,
        }
    }

    /// Start a duel; he gives the hero a moment to get ready.
    pub fn challenge(&mut self) {
        self.fight = true;
        self.life = Vitals::new(self.max_hp());
        self.cool = 2.2;
        self.swing = None;
    }

    /// His blow landed this frame (reported once).
    pub fn take_blow(&mut self) -> bool {
        std::mem::take(&mut self.landed)
    }

    /// The tint he is drawn with: red for a moment after a blow.
    pub fn tint(&self) -> Color {
        if self.down() {
            // a beaten raider lies down and fades
            return Color::new(1.0, 0.7, 0.7, (1.0 - (self.life.hurt - 0.9) / 0.7).clamp(0.0, 1.0));
        }
        self.life.tint()
    }

    /// How far a beaten raider has toppled over (radians).
    pub fn tilt(&self) -> f32 {
        if self.down() { (self.life.hurt * 4.0).min(1.45) } else { 0.0 }
    }

    /// Standing easy, breathing slowly, hands loose.
    pub fn pose(&self) -> Pose {
        if let Some(t) = self.gift {
            // the knife comes out and is held out, hilt first, until it is taken
            let k = (t / 0.9).clamp(0.0, 1.0);
            let k = k * k * (3.0 - 2.0 * k);
            let mut p = druid::base();
            p.arm[1].fwd = 0.2 + 1.15 * k;
            p.arm[1].out = 0.1;
            p.arm[1].elbow = 1.2 - 0.9 * k;
            p.torso.x = 0.08 * k;
            p.bare = true;
            return crate::anim::ground(p);
        }
        if self.fight || self.goto.is_some() {
            if let Some(p) = self.fpose {
                return p;
            }
        }
        if let Some(t) = self.lesson {
            return match self.ch {
                crate::characters::DANCER => crate::dance::pose((t - 1.5).max(0.0)),
                crate::characters::MERLIN => crate::dance::raise(t),
                _ => crate::anim::ground(druid::teacher_pose(druid::base(), t, self.clock)),
            };
        }
        let mut p = druid::base();
        let b = (self.clock * 1.5 + self.pos.x).sin();
        p.torso.x += 0.02 * b;
        p.arm[0].out += 0.03 * b;
        p.arm[1].out += 0.03 * b;
        crate::anim::ground(p)
    }
}

impl Foe for Folk {
    fn at(&self) -> Vec2 {
        self.pos
    }

    /// Anyone standing can be struck, and so can a fallen enemy waiting at the hero's mercy.
    fn open(&self) -> bool {
        !self.down()
    }

    /// The hero's blow: he staggers back, and after enough of them he yields.
    fn strike(&mut self, _: &Room, hero: Vec2, dmg: i32) {
        if self.mortal() && self.beaten {
            // one who was left standing at the hero's mercy is killed by another blow
            if self.fate == 0 {
                self.fate = 1;
                self.life.hurt = 0.0;
            }
            return;
        }
        if !self.fight {
            // everyone fights back: a figure who was standing quietly (or had yielded) takes up their weapon
            self.fight = true;
            self.beaten = false;
            self.life = Vitals::new(self.max_hp());
            self.cool = 0.5;
            self.goto = None;
            self.leaving = false;
        }
        self.life.take(dmg, (self.pos - hero).normalize_or_zero() * 150.0);
        self.swing = None;
        self.cool = self.cool.max(0.7);
        if self.life.dead() {
            self.fight = false;
            self.beaten = true;
        }
    }
}
