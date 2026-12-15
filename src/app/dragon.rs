//! The sage's trial: survive the ancient dragon's fire in its lair, touch it, and escape alive.

use crate::dragon::{self, Mood};
use crate::*;

/// Where the dragon lies (its chin, art pixels), the five lanes its fire runs down, and each lane's half width.
pub const AT: Vec2 = vec2(480.0, 150.0);
const LANES: [f32; 5] = [190.0, 335.0, 480.0, 625.0, 770.0];
const HALF: f32 = 36.0;
/// One breath: quiet, the warning glow, then the fire; the cycle is shorter once the dragon has been touched.
const QUIET: f32 = 1.7;
const WARN: f32 = 1.1;
const BURN: f32 = 1.0;

/// The pictures of the dragon.
pub struct Gfx {
    tex: Vec<(Mood, Texture2D)>,
}

impl Gfx {
    pub fn bake() -> Gfx {
        let tex = [Mood::Asleep, Mood::Awake, Mood::Roar]
            .iter()
            .map(|&m| {
                let cv = dragon::dragon(m).padded(1).graded();
                let t = Texture2D::from_rgba8(cv.w as u16, cv.h as u16, &cv.rgba_bytes());
                t.set_filter(FilterMode::Nearest);
                (m, t)
            })
            .collect();
        Gfx { tex }
    }

    pub fn draw(&self, mood: Mood) {
        let Some((_, t)) = self.tex.iter().find(|(m, _)| *m == mood) else { return };
        let (x, y) = ((AT.x - dragon::FOOT.0 as f32 - 1.0) * 2.0, (AT.y - dragon::FOOT.1 as f32 - 1.0) * 2.0);
        draw_texture_ex(
            t,
            x,
            y,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(t.width(), t.height()) * 2.0), ..Default::default() },
        );
        let (sx, sy) = (AT.x * 2.0, AT.y * 2.0 + 4.0);
        rect(sx - 70.0, sy, 140.0, 8.0, Color::new(0.0, 0.0, 0.0, 0.25));
    }
}

/// Which lanes burn in breath number `n`: two of the five, never beside each other; three once the dragon is touched.
fn lanes(n: u32, angry: bool) -> Vec<usize> {
    let a = (canvas::rnd(n as i32, 3, 61) * 5.0) as usize % 5;
    let b = (a + 2 + (canvas::rnd(n as i32, 4, 61) * 2.0) as usize) % 5;
    let mut v = vec![a, b];
    if angry {
        // the third lane is one that touches neither
        if let Some(c) = (0..5).find(|c| !v.contains(c) && v.iter().all(|x| (*x as i32 - *c as i32).abs() > 1)) {
            v.push(c);
        } else if let Some(c) = (0..5).find(|c| !v.contains(c)) {
            v.push(c);
        }
    }
    v
}

impl App {
    fn in_lair(&self) -> bool {
        self.room == rooms::DRAGON_LAIR
    }

    /// The dragon is stirring: the sage has set the trial and it is not done.
    fn trial_on(&self) -> bool {
        self.ex.dragon_on && !self.ex.dragon_done
    }

    /// Seconds into the current breath, and its number.
    fn breath(&self) -> (u32, f32) {
        let period = if self.dragon_touched { 3.2 } else { QUIET + WARN + BURN + 0.8 };
        ((self.dragon_clock / period) as u32, self.dragon_clock % period)
    }

    pub(crate) fn dragon_mood(&self) -> Mood {
        if !self.trial_on() {
            return Mood::Asleep;
        }
        let (_, k) = self.breath();
        if k >= QUIET + WARN { Mood::Roar } else { Mood::Awake }
    }

    /// The lanes burning right now (their x), if the dragon is breathing.
    pub(crate) fn fire_lanes(&self) -> Vec<f32> {
        if !self.in_lair() || !self.trial_on() {
            return Vec::new();
        }
        let (n, k) = self.breath();
        if k < QUIET {
            return Vec::new();
        }
        lanes(n, self.dragon_touched).into_iter().map(|i| LANES[i]).collect()
    }

    fn fire_now(&self) -> bool {
        self.breath().1 >= QUIET + WARN
    }

    pub(crate) fn dragon_step(&mut self, hero: Vec2, dt: f32) {
        if !self.in_lair() {
            // leaving the lair with the dragon touched is the escape
            if self.dragon_touched && self.trial_on() {
                self.ex.dragon_done = true;
                self.say("YOU ESCAPED THE DRAGON. THE SAGE AWAITS YOU AT THE RIVER");
            }
            self.dragon_touched = false;
            self.dragon_clock = 0.0;
            return;
        }
        if !self.trial_on() {
            return;
        }
        if self.talk.is_none() && self.fade.is_none() {
            self.dragon_clock += dt;
        }
        if !self.dragon_touched && (hero.x - AT.x).abs() < 40.0 && hero.y < AT.y + 18.0 {
            self.dragon_touched = true;
            self.say("YOU TOUCH THE DRAGON. NOW ESCAPE, BEFORE IT SWALLOWS YOU");
        }
        if self.fire_now() {
            let safe = self.invuln > 0.0 || self.hp <= 0 || self.player.roll.is_some() || self.player.z >= 14.0;
            let hit = self.fire_lanes().iter().any(|x| (hero.x - x).abs() < HALF && hero.y > AT.y + 8.0);
            if hit && !safe {
                self.hp -= 1;
                self.invuln = 1.0;
                self.player.vel = vec2(0.0, 300.0);
                self.player.swing = None;
                self.regen = 0.0;
            }
        }
        // dying in the lair starts the trial again
        if self.hp <= 0 {
            self.dragon_touched = false;
        }
    }

    /// The breath of fire, drawn over the world: a red glow on the ground as a warning, then columns of flame.
    pub(crate) fn draw_fire(&self) {
        let (_, k) = self.breath();
        let burning = self.fire_now();
        for x in self.fire_lanes() {
            let (x0, y0, y1) = (x * 2.0, (AT.y + 8.0) * 2.0, 1000.0);
            if !burning {
                let a = 0.16 + 0.12 * ((k - QUIET) * 14.0).sin().abs();
                rect(x0 - HALF * 2.0, y0, HALF * 4.0, y1 - y0, Color::new(1.0, 0.25, 0.1, a));
                continue;
            }
            let mut y = y0;
            let mut row = 0;
            while y < y1 {
                let w = HALF * 2.0 * (0.8 + 0.2 * ((row as f32) * 0.9 - self.t * 14.0).sin());
                let wob = ((row as f32) * 0.7 + self.t * 11.0 + x).sin() * 6.0;
                rect(x0 - w + wob, y, w * 2.0, 10.0, Color::new(0.82, 0.18, 0.08, 0.85));
                rect(x0 - w * 0.72 + wob, y, w * 1.44, 10.0, Color::new(0.98, 0.52, 0.12, 0.92));
                rect(x0 - w * 0.4 + wob, y, w * 0.8, 10.0, Color::new(1.0, 0.86, 0.38, 0.95));
                y += 10.0;
                row += 1;
            }
        }
    }
}
