//! The sharks of the shallows (Bennelong's trial): a grey reef shark with a tall fin, painted into canvases, and its
//! swimming, biting and dying. The hero may wade into the shallows of Shell Beach, where they hunt.

use crate::canvas::Cv;
use crate::paint::{lump, ramp6};
use crate::world::Room;
use macroquad::prelude::*;

pub const W: i32 = 64;
pub const H: i32 = 32;
/// The swim line of the picture: the water's surface cuts across it here.
const SURFACE: i32 = 17;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pic {
    Swim,
    Bite,
    Dead,
}

/// One shark, in art pixels.
#[derive(Clone, Debug)]
pub struct Shark {
    pub pos: Vec2,
    pub dir: f32,
    pub hp: i32,
    pub hurt: f32,
    pub cool: f32,
    pub bite: f32,
    pub dead_t: f32,
    pub counted: bool,
    seed: i32,
    target: Vec2,
}

impl Shark {
    pub fn new(pos: Vec2, seed: i32) -> Shark {
        Shark { pos, dir: -1.0, hp: 4, hurt: 9.0, cool: 1.5, bite: 0.0, dead_t: 0.0, counted: false, seed, target: pos }
    }

    pub fn dead(&self) -> bool {
        self.hp <= 0
    }

    /// Gone from the world: a body that has floated a while.
    pub fn gone(&self) -> bool {
        self.dead_t > 2.6
    }

    /// The hero's blow.
    pub fn strike(&mut self, hero: Vec2, dmg: i32) {
        if self.dead() {
            return;
        }
        self.hp -= dmg;
        self.hurt = 0.0;
        self.cool = self.cool.max(0.8);
        self.dir = if hero.x > self.pos.x { 1.0 } else { -1.0 };
    }

    /// Swim for a frame; true when it bit the hero this frame (the hero is at `hero`, wet or not).
    pub fn update(&mut self, room: &Room, hero: Vec2, hero_in_reach: bool, dt: f32) -> bool {
        self.hurt += dt;
        if self.dead() {
            self.dead_t += dt;
            return false;
        }
        self.cool -= dt;
        self.bite = (self.bite - dt).max(0.0);
        let to = hero - self.pos;
        let chase = hero_in_reach && to.length() < 170.0;
        if !chase && (self.pos - self.target).length() < 6.0 {
            // patrol: pick a new spot out in the water
            self.seed += 1;
            let r = |k: u32| crate::canvas::rnd(self.seed, k as i32, 83);
            let t = vec2(700.0 + r(1) * 230.0, 110.0 + r(2) * 330.0);
            if room.in_water(t.x, t.y) {
                self.target = t;
            }
        }
        let goal = if chase { hero } else { self.target };
        let speed = if chase { 78.0 } else { 30.0 };
        let d = (goal - self.pos).normalize_or_zero() * speed * dt;
        for cand in [d, vec2(d.x, 0.0), vec2(0.0, d.y)] {
            let p = self.pos + cand;
            if cand != Vec2::ZERO && room.water.iter().any(|w| w.depth(p.x, p.y, room.seed) > 3.0) {
                self.pos = p;
                if cand.x.abs() > 0.01 {
                    self.dir = cand.x.signum();
                }
                break;
            }
        }
        if chase && to.length() < 24.0 && self.cool <= 0.0 {
            self.cool = 1.7;
            self.bite = 0.35;
            return true;
        }
        false
    }

    pub fn pic(&self) -> Pic {
        if self.dead() {
            Pic::Dead
        } else if self.bite > 0.0 {
            Pic::Bite
        } else {
            Pic::Swim
        }
    }
}

pub fn shark(pic: Pic) -> Cv {
    let mut cv = Cv::new(W, H);
    let hide = ramp6([104, 124, 146]);
    let belly = ramp6([226, 232, 232]);
    let dark = ramp6([54, 66, 88]);
    let (cx, cy) = (30.0f32, 19.0f32);
    let flip = pic == Pic::Dead;
    let sy = if flip { -1.0 } else { 1.0 };
    let y = |v: f32| cy + (v - cy) * sy;
    // the tail: a tall fork, the upper lobe longer
    cv.thick(cx - 22.0, y(cy), cx - 30.0, y(cy - 10.0), 3.6, 1.0, hide[2]);
    cv.thick(cx - 22.0, y(cy), cx - 28.0, y(cy + 6.0), 3.0, 0.8, hide[1]);
    // the body, light below and dark above
    lump(&mut cv, cx - 4.0, y(cy), 22.0, 6.4, &hide, 5, 0.04, 0.0, 0.12);
    cv.ell(cx - 2.0, y(cy + 3.2), 17.0, 2.2, belly[3]);
    lump(&mut cv, cx + 14.0, y(cy + 0.5), 8.0, 4.2, &hide, 9, 0.04, 0.05, 0.1);
    // the tall dorsal fin, the small second one and the pectoral fin
    cv.poly(&[(cx - 6.0, y(cy - 5.0)), (cx - 1.0, y(cy - 16.0)), (cx + 5.0, y(cy - 5.0))], dark[3]);
    cv.poly(&[(cx - 4.0, y(cy - 5.0)), (cx - 1.0, y(cy - 13.0)), (cx + 1.0, y(cy - 5.0))], hide[3]);
    cv.poly(&[(cx - 14.0, y(cy - 5.0)), (cx - 12.0, y(cy - 9.0)), (cx - 9.0, y(cy - 5.0))], dark[3]);
    cv.poly(&[(cx + 4.0, y(cy + 4.0)), (cx - 2.0, y(cy + 11.0)), (cx + 1.0, y(cy + 4.0))], hide[1]);
    // the head: eye, gill slits, nostril, and a mouth that opens to bite
    cv.rect(cx as i32 + 16, y(cy - 2.0) as i32, 2, 2, [14, 12, 16]);
    if flip {
        cv.set((cx + 16.0) as i32, y(cy - 1.5) as i32, [20, 16, 18]);
        cv.set((cx + 18.0) as i32, y(cy - 1.5) as i32, [20, 16, 18]);
    }
    for k in 0..3 {
        let gx = (cx + 8.0 - k as f32 * 2.0) as i32;
        cv.line(gx, y(cy - 2.0) as i32, gx, y(cy + 2.0) as i32, dark[1]);
    }
    if pic == Pic::Bite {
        cv.poly(&[(cx + 14.0, y(cy + 2.0)), (cx + 26.0, y(cy + 3.0)), (cx + 20.0, y(cy + 9.0))], [150, 30, 40]);
        for k in 0..4 {
            cv.set((cx + 16.0 + k as f32 * 2.5) as i32, y(cy + 2.5) as i32, [250, 246, 232]);
        }
    } else {
        cv.thick(cx + 14.0, y(cy + 2.2), cx + 23.0, y(cy + 2.8), 0.9, 0.7, dark[0]);
    }
    cv.outline(0.7);
    cv
}

/// The shark textures.
pub struct Gfx {
    tex: Vec<(Pic, Texture2D)>,
}

impl Gfx {
    pub fn bake() -> Gfx {
        let tex = [Pic::Swim, Pic::Bite, Pic::Dead]
            .iter()
            .map(|&p| {
                let cv = shark(p).padded(1).graded();
                let t = Texture2D::from_rgba8(cv.w as u16, cv.h as u16, &cv.rgba_bytes());
                t.set_filter(FilterMode::Nearest);
                (p, t)
            })
            .collect();
        Gfx { tex }
    }

    /// Draw a shark: its picture, then the water over its lower half, with a ring of foam where the surface cuts it.
    pub fn draw(&self, s: &Shark, t: f32) {
        let Some((_, tex)) = self.tex.iter().find(|(p, _)| *p == s.pic()) else { return };
        let (w, h) = (tex.width(), tex.height());
        let bob = if s.dead() { (t * 2.0).sin() * 1.0 } else { 0.0 };
        let x = (s.pos.x.round() - w / 2.0) * 2.0;
        let y = (s.pos.y.round() - SURFACE as f32 - 1.0 + bob) * 2.0;
        let tint = if s.hurt < 0.15 { Color::new(1.0, 0.45, 0.4, 1.0) } else { WHITE };
        draw_texture_ex(
            tex,
            x,
            y,
            tint,
            DrawTextureParams { dest_size: Some(vec2(w, h) * 2.0), flip_x: s.dir < 0.0, ..Default::default() },
        );
        // the water over the submerged part
        let sy = y + (SURFACE as f32 + 2.0) * 2.0;
        let k = if s.dead() { 0.35 } else { 0.6 };
        crate::gfx::rect(
            x + 6.0,
            sy,
            w * 2.0 - 12.0,
            12.0 + (t * 3.0 + s.pos.x).sin() * 2.0,
            Color::new(0.2, 0.62, 0.7, k),
        );
        crate::gfx::rect(x + 4.0, sy - 2.0, w * 2.0 - 8.0, 3.0, Color::new(0.9, 0.98, 0.98, 0.7));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `BN_SHARK=/tmp/shark.ppm cargo test --release dump_shark`: the three pictures side by side.
    #[test]
    fn dump_shark() {
        let Ok(path) = std::env::var("BN_SHARK") else { return };
        let mut sheet = Cv::filled(W * 3, H, [40, 150, 170]);
        for (i, p) in [Pic::Swim, Pic::Bite, Pic::Dead].iter().enumerate() {
            sheet.blit(&shark(*p), i as i32 * W, 0);
        }
        let sheet = sheet.graded();
        let mut out = format!("P6\n{} {}\n255\n", sheet.w, sheet.h).into_bytes();
        for y in 0..sheet.h {
            for x in 0..sheet.w {
                out.extend_from_slice(&sheet.get(x, y).unwrap_or([0, 0, 0]));
            }
        }
        std::fs::write(path, out).unwrap();
    }
}
