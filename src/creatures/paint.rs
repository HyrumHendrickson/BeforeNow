//! The animals' pictures: each species painted in code, one pose facing right.

#![allow(clippy::too_many_arguments)]

use super::*;
use crate::canvas::Rgb;
use crate::paint::{lump, ramp6};

pub(crate) const W: i32 = 60;
pub(crate) const H: i32 = 48;
pub(crate) const FEET: i32 = 40;

fn leg(cv: &mut Cv, x: f32, hip: f32, step: i32, lift: bool, col: Rgb, hoof: Rgb) {
    let foot_y = FEET as f32 - if lift { 2.0 } else { 0.0 };
    cv.thick(x, hip, x + step as f32, foot_y, 1.8, 1.4, col);
    cv.set((x + step as f32) as i32, foot_y as i32, hoof);
}

/// The leg offsets of the four legs at one step of a walk.
pub(crate) fn swing(k: u8, i: usize) -> (i32, bool) {
    let ph = (k as usize + [0usize, 2, 2, 0][i]) % 4;
    ([-2, 0, 2, 0][ph], ph == 1)
}

fn sheep(pose: Pose) -> Cv {
    let mut cv = Cv::new(W, H);
    let wool = ramp6([238, 232, 214]);
    let dark = ramp6([62, 52, 48]);
    let (cx, resting) = (28.0f32, pose == Pose::Rest);
    let by = if resting { 33.0 } else { 29.0 };
    if !resting {
        for (i, lx) in [cx + 6.0, cx + 3.5, cx - 3.5, cx - 6.0].iter().enumerate() {
            let (st, up) = if let Pose::Walk(k) = pose { swing(k, i) } else { (0, false) };
            leg(&mut cv, *lx, by + 3.0, st, up, dark[2], dark[0]);
        }
    }
    lump(&mut cv, cx, by, 10.0, 7.4, &wool, 4, 0.16, 0.0, 0.22);
    lump(&mut cv, cx - 4.0, by - 3.0, 6.0, 4.6, &wool, 9, 0.18, 0.08, 0.2);
    let (hx, hy) = if pose == Pose::Graze { (cx + 11.0, by + 6.0) } else { (cx + 11.0, by - 3.0) };
    cv.thick(cx + 7.0, by - 1.0, hx - 1.0, hy, 2.6, 2.4, wool[3]);
    lump(&mut cv, hx, hy, 3.6, 3.2, &dark, 3, 0.04, 0.0, 0.0);
    cv.set(hx as i32 + 1, hy as i32 - 1, [236, 226, 200]);
    cv.rect(hx as i32 - 3, hy as i32 - 4, 3, 2, dark[1]);
    cv
}

fn deer(pose: Pose) -> Cv {
    let mut cv = Cv::new(W, H);
    let fur = ramp6([178, 122, 72]);
    let belly = ramp6([222, 192, 150]);
    let dark = ramp6([70, 48, 36]);
    let (cx, resting) = (26.0f32, pose == Pose::Rest);
    let by = if resting { 34.0 } else { 24.0 };
    if !resting {
        for (i, lx) in [cx + 7.0, cx + 5.0, cx - 6.0, cx - 8.0].iter().enumerate() {
            let (st, up) = if let Pose::Walk(k) = pose { swing(k, i) } else { (0, false) };
            leg(&mut cv, *lx, by + 3.0, st, up, fur[if i % 2 == 0 { 2 } else { 1 }], dark[0]);
        }
    }
    lump(&mut cv, cx, by, 11.0, 5.8, &fur, 5, 0.04, 0.0, 0.1);
    cv.ell(cx + 1.0, by + 3.4, 8.0, 1.8, belly[3]);
    // white rump patch and a stub of a tail
    lump(&mut cv, cx - 11.0, by - 1.0, 2.6, 3.2, &belly, 2, 0.05, 0.05, 0.0);
    let (hx, hy) = if pose == Pose::Graze { (cx + 15.0, by + 9.0) } else { (cx + 14.0, by - 7.0) };
    cv.thick(cx + 8.0, by - 1.0, hx - 1.0, hy + 1.0, 3.6, 2.6, fur[3]);
    lump(&mut cv, hx, hy, 3.4, 2.6, &fur, 6, 0.04, 0.0, 0.0);
    cv.rect(hx as i32 + 2, hy as i32, 2, 1, dark[1]);
    cv.set(hx as i32 + 1, hy as i32 - 1, [20, 16, 18]);
    cv.rect(hx as i32 - 2, hy as i32 - 4, 1, 2, fur[2]);
    if pose != Pose::Graze {
        // antlers
        for (dx, tip) in [(0.0f32, (-1.0f32, -9.0f32)), (2.0, (3.0, -8.0))] {
            cv.thick(hx + dx, hy - 2.0, hx + dx + tip.0, hy + tip.1, 1.0, 0.8, [226, 214, 176]);
            cv.thick(
                hx + dx + tip.0 * 0.5,
                hy + tip.1 * 0.5,
                hx + dx + tip.0 * 0.5 + 3.0,
                hy + tip.1 * 0.7,
                0.8,
                0.6,
                [226, 214, 176],
            );
        }
    }
    // pale spots along the back
    for i in 0..9 {
        let (x, y) = (cx - 8.0 + rnd(i, 1, 4) * 16.0, by - 4.0 + rnd(i, 2, 4) * 4.0);
        cv.set(x as i32, y as i32, belly[4]);
    }
    cv
}

fn hare(pose: Pose) -> Cv {
    let mut cv = Cv::new(W, H);
    let fur = ramp6([156, 120, 84]);
    let pale = ramp6([232, 220, 200]);
    let (cx, base) = (30.0f32, FEET as f32);
    // the four parts of a hop: crouch, rise, stretched in the air, land
    let (stretch, height) = match pose {
        Pose::Walk(0) => (0.0f32, 0.0f32),
        Pose::Walk(1) => (0.5, 1.0),
        Pose::Walk(2) => (1.0, 2.0),
        Pose::Walk(_) => (0.3, 0.0),
        Pose::Graze => (-0.2, 0.0),
        Pose::Rest | Pose::Rear | Pose::Dead | Pose::Held | Pose::Bones => (-0.4, 0.0),
    };
    let by = base - 5.0 - height;
    // hind leg and haunch
    lump(&mut cv, cx - 3.0 - stretch * 2.0, by + 1.0, 4.6, 4.2, &fur, 3, 0.05, -0.04, 0.1);
    cv.thick(cx - 3.0 - stretch * 2.0, by + 2.0, cx - 6.0 - stretch * 5.0, base - height * 0.5, 1.6, 1.2, fur[1]);
    lump(&mut cv, cx + 1.0 + stretch, by, 6.0 + stretch, 3.8, &fur, 5, 0.04, 0.0, 0.1);
    lump(&mut cv, cx - 8.0 - stretch * 2.0, by - 1.0, 2.2, 2.0, &pale, 3, 0.1, 0.1, 0.0);
    let (hx, hy) =
        if pose == Pose::Graze { (cx + 8.0, by + 3.0) } else { (cx + 7.0 + stretch * 2.0, by - 3.0 - stretch) };
    cv.thick(cx + 4.0, by, hx, hy, 3.0, 2.6, fur[3]);
    lump(&mut cv, hx + 1.0, hy, 3.0, 2.6, &fur, 6, 0.04, 0.0, 0.0);
    cv.set(hx as i32 + 2, hy as i32 - 1, [20, 16, 18]);
    cv.set(hx as i32 + 4, hy as i32, [220, 150, 150]);
    // long ears, laid back in the air
    let (ex, ey) = if stretch > 0.4 { (-6.0, -4.0) } else { (-2.0, -7.0) };
    cv.thick(hx - 1.0, hy - 1.0, hx - 1.0 + ex, hy - 1.0 + ey, 1.6, 1.0, fur[2]);
    cv.thick(hx + 0.5, hy - 1.0, hx + 0.5 + ex, hy - 1.0 + ey, 1.4, 0.8, fur[4]);
    // forepaws
    cv.thick(cx + 5.0, by + 2.0, cx + 5.0 + stretch * 3.0, base - height * 0.4, 1.2, 1.0, fur[1]);
    cv
}

fn bison(pose: Pose) -> Cv {
    let mut cv = Cv::new(W, H);
    let fur = ramp6([84, 58, 42]);
    let mane = ramp6([118, 84, 54]);
    let horn = ramp6([226, 214, 178]);
    let (cx, resting) = (28.0f32, pose == Pose::Rest);
    let by = if resting { 33.0 } else { 27.0 };
    if !resting {
        for (i, lx) in [cx + 11.0, cx + 8.0, cx - 10.0, cx - 13.0].iter().enumerate() {
            let (st, up) = if let Pose::Walk(k) = pose { swing(k, i) } else { (0, false) };
            let shag = if i < 2 { mane[2] } else { fur[1] };
            cv.thick(*lx, by + 4.0, *lx + st as f32, FEET as f32 - if up { 2.0 } else { 0.0 }, 3.4, 2.8, shag);
            cv.rect(*lx as i32 + st - 1, FEET - 1, 3, 1, [36, 28, 24]);
        }
    }
    // the haunch, the barrel of the body and the great hump over the shoulders
    lump(&mut cv, cx - 7.0, by + 1.0, 11.0, 8.0, &fur, 4, 0.04, -0.04, 0.12);
    lump(&mut cv, cx + 4.0, by - 1.0, 13.0, 10.0, &mane, 8, 0.1, 0.0, 0.2);
    lump(&mut cv, cx + 7.0, by - 8.0, 9.0, 7.0, &mane, 12, 0.12, 0.04, 0.2);
    let (hx, hy) = if pose == Pose::Graze { (cx + 17.0, by + 9.0) } else { (cx + 18.0, by + 2.0) };
    lump(&mut cv, hx, hy, 5.6, 5.4, &fur, 6, 0.06, -0.02, 0.1);
    lump(&mut cv, hx - 1.0, hy - 3.0, 5.0, 4.0, &mane, 9, 0.12, 0.0, 0.2);
    cv.set(hx as i32 + 2, hy as i32 - 1, [236, 226, 200]);
    cv.thick(hx - 2.0, hy - 5.0, hx - 4.0, hy - 9.0, 1.6, 1.0, horn[3]);
    cv.thick(hx + 2.0, hy - 5.0, hx + 3.0, hy - 9.0, 1.6, 1.0, horn[2]);
    cv.thick(cx - 17.0, by - 2.0, cx - 18.0, by + 7.0, 1.4, 1.0, fur[1]);
    cv.rect(cx as i32 - 19, by as i32 + 6, 3, 3, mane[1]);
    cv
}

fn horse(pose: Pose) -> Cv {
    let mut cv = Cv::new(W, H);
    let fur = ramp6([204, 170, 118]);
    let mane = ramp6([52, 44, 46]);
    let (cx, resting) = (28.0f32, pose == Pose::Rest);
    let by = if resting { 34.0 } else { 26.0 };
    if !resting {
        for (i, lx) in [cx + 9.0, cx + 6.5, cx - 8.0, cx - 10.5].iter().enumerate() {
            let (st, up) = if let Pose::Walk(k) = pose { swing(k, i) } else { (0, false) };
            leg(&mut cv, *lx, by + 3.0, st, up, if i % 2 == 0 { fur[2] } else { fur[1] }, mane[0]);
        }
    }
    // the tail, falling from the croup
    cv.thick(cx - 12.0, by - 2.0, cx - 15.0, by + 9.0, 3.0, 1.6, mane[2]);
    lump(&mut cv, cx - 1.0, by, 12.0, 6.6, &fur, 7, 0.05, 0.0, 0.1);
    cv.ell(cx, by + 3.6, 9.0, 1.8, fur[4]);
    // the dark dorsal stripe
    cv.thick(cx - 11.0, by - 5.0, cx + 8.0, by - 5.5, 1.2, 1.2, mane[2]);
    let (hx, hy) = if pose == Pose::Graze { (cx + 17.0, by + 9.0) } else { (cx + 16.0, by - 10.0) };
    cv.thick(cx + 8.0, by - 3.0, hx - 2.0, hy + 2.0, 5.0, 3.6, fur[3]);
    // the mane stands up along the crest
    cv.thick(cx + 8.0, by - 6.0, hx - 4.0, hy - 1.0, 2.4, 1.6, mane[2]);
    lump(&mut cv, hx + 1.0, hy, 4.4, 3.0, &fur, 8, 0.04, 0.0, 0.0);
    cv.rect(hx as i32 + 4, hy as i32, 2, 2, mane[1]);
    cv.set(hx as i32 + 1, hy as i32 - 1, [20, 16, 18]);
    cv.rect(hx as i32 - 2, hy as i32 - 4, 2, 2, mane[2]);
    cv
}

fn goat(pose: Pose) -> Cv {
    let mut cv = Cv::new(W, H);
    let fur = ramp6([226, 220, 204]);
    let dark = ramp6([70, 60, 56]);
    let horn = ramp6([196, 176, 130]);
    let (cx, resting) = (28.0f32, pose == Pose::Rest);
    let by = if resting { 34.0 } else { 30.0 };
    if !resting {
        for (i, lx) in [cx + 6.0, cx + 4.0, cx - 5.0, cx - 7.0].iter().enumerate() {
            let (st, up) = if let Pose::Walk(k) = pose { swing(k, i) } else { (0, false) };
            leg(&mut cv, *lx, by + 3.0, st, up, dark[3], dark[0]);
        }
    }
    lump(&mut cv, cx, by, 9.0, 5.4, &fur, 5, 0.1, 0.0, 0.2);
    cv.thick(cx - 9.0, by - 3.0, cx - 11.0, by - 6.0, 1.6, 1.0, fur[3]);
    let (hx, hy) = if pose == Pose::Graze { (cx + 11.0, by + 6.0) } else { (cx + 11.0, by - 5.0) };
    cv.thick(cx + 6.0, by - 1.0, hx - 1.0, hy + 1.0, 3.0, 2.4, fur[3]);
    lump(&mut cv, hx, hy, 3.4, 2.8, &fur, 6, 0.05, 0.0, 0.0);
    cv.rect(hx as i32 + 2, hy as i32 + 1, 2, 1, dark[1]);
    cv.set(hx as i32 + 1, hy as i32 - 1, [20, 16, 18]);
    // beard and horns swept back
    cv.thick(hx + 1.0, hy + 3.0, hx, hy + 6.0, 1.6, 0.8, fur[4]);
    cv.thick(hx - 1.0, hy - 3.0, hx - 6.0, hy - 6.0, 1.6, 0.8, horn[3]);
    cv.set(hx as i32 - 6, hy as i32 - 7, horn[5]);
    cv.rect(hx as i32 - 1, hy as i32 - 4, 2, 2, dark[2]);
    cv
}

/// A grey wolf: lean, with a ruff at the shoulders, a bushy dark-tipped tail, pricked ears and a yellow eye.
fn wolf(pose: Pose) -> Cv {
    let mut cv = Cv::new(W, H);
    let fur = ramp6([132, 130, 136]);
    let dark = ramp6([58, 56, 64]);
    let pale = ramp6([208, 202, 192]);
    let (cx, resting) = (28.0f32, pose == Pose::Rest);
    let by = if resting { 34.0 } else { 28.0 };
    if !resting {
        for (i, lx) in [cx + 7.0, cx + 4.5, cx - 5.5, cx - 8.0].iter().enumerate() {
            let (st, up) = if let Pose::Walk(k) = pose { swing(k, i) } else { (0, false) };
            leg(&mut cv, *lx, by + 3.0, st, up, fur[if i % 2 == 0 { 2 } else { 1 }], dark[0]);
        }
    }
    // the tail hangs back from the rump, dark at the tip
    lump(&mut cv, cx - 14.0, by + 3.0, 3.4, 5.4, &fur, 4, 0.1, 0.0, 0.1);
    lump(&mut cv, cx - 15.0, by + 7.0, 2.2, 3.0, &dark, 3, 0.05, 0.0, 0.0);
    lump(&mut cv, cx - 1.0, by, 11.0, 6.2, &fur, 5, 0.1, 0.0, 0.15);
    lump(&mut cv, cx + 5.0, by - 2.0, 6.0, 5.4, &fur, 8, 0.12, 0.0, 0.15);
    cv.ell(cx + 1.0, by + 3.0, 7.0, 1.5, pale[3]);
    // a dark saddle along the back
    cv.thick(cx - 8.0, by - 4.0, cx + 6.0, by - 5.0, 1.4, 1.2, dark[3]);
    let (hx, hy) = if pose == Pose::Graze { (cx + 14.0, by + 6.0) } else { (cx + 13.0, by - 4.0) };
    cv.thick(cx + 7.0, by - 1.0, hx - 1.0, hy + 1.0, 3.6, 2.8, fur[3]);
    lump(&mut cv, hx, hy, 3.6, 2.8, &fur, 6, 0.05, 0.0, 0.0);
    // the long pale muzzle with a black nose, the yellow eye, the pricked ears
    cv.thick(hx + 2.0, hy + 1.0, hx + 6.0, hy + 2.0, 2.2, 1.4, pale[3]);
    cv.set(hx as i32 + 7, hy as i32 + 2, [20, 16, 18]);
    cv.set(hx as i32 + 1, hy as i32 - 1, [240, 204, 70]);
    cv.thick(hx - 1.0, hy - 2.0, hx - 2.0, hy - 6.0, 1.8, 0.6, fur[2]);
    cv.thick(hx + 1.0, hy - 2.0, hx + 1.0, hy - 5.0, 1.6, 0.6, fur[4]);
    cv
}

/// One pose of an animal facing right, on a canvas whose horizontal centre is the animal's middle.
pub fn animal(s: Species, pose: Pose) -> Cv {
    match s {
        Species::Sheep => sheep(pose),
        Species::Deer => deer(pose),
        Species::Hare => hare(pose),
        Species::Bison => bison(pose),
        Species::Horse => horse(pose),
        Species::Goat => goat(pose),
        Species::Bear => crate::bears::bear(pose),
        Species::Wolf => wolf(pose),
        // painted by `shark.rs` and drawn live by `wild.rs`
        Species::Shark => shark::picture(pose),
        Species::Wild(_) => Cv::new(W, H),
    }
}

const ALL: [Species; 8] = [
    Species::Sheep,
    Species::Deer,
    Species::Hare,
    Species::Bison,
    Species::Horse,
    Species::Goat,
    Species::Bear,
    Species::Wolf,
];

/// The picture of an animal in a pose: the dead and held ones have pictures of their own.
fn picture(s: Species, pose: Pose) -> Cv {
    if s == Species::Shark {
        return shark::picture(pose);
    }
    match pose {
        Pose::Dead => crate::bears::dead(s),
        Pose::Held => crate::bears::held(s),
        Pose::Bones => crate::bones::bones(s),
        _ => animal(s, pose),
    }
}

fn texture(cv: Cv) -> Texture2D {
    let cv = cv.padded(1).graded();
    let t = Texture2D::from_rgba8(cv.w as u16, cv.h as u16, &cv.rgba_bytes());
    t.set_filter(FilterMode::Nearest);
    t
}

/// The animals' textures.
pub struct Gfx {
    tex: HashMap<(Species, Pose), Texture2D>,
}

impl Gfx {
    pub fn bake() -> Gfx {
        let mut tex = HashMap::new();
        for s in ALL {
            for pose in [
                Pose::Walk(0),
                Pose::Walk(1),
                Pose::Walk(2),
                Pose::Walk(3),
                Pose::Graze,
                Pose::Rest,
                Pose::Rear,
                Pose::Dead,
                Pose::Held,
                Pose::Bones,
            ] {
                if pose == Pose::Rear && s != Species::Bear {
                    continue;
                }
                tex.insert((s, pose), texture(picture(s, pose)));
            }
        }
        for pose in shark::POSES {
            tex.insert((Species::Shark, pose), texture(picture(Species::Shark, pose)));
        }
        Gfx { tex }
    }

    /// Draw one animal; its feet are at `c.pos` (art pixels). A struck one flinches, flashes and shows sparks; a fallen one
    /// tumbles onto its side with a hop and a bounce.
    pub fn draw(&self, c: &Critter) {
        if let Species::Wild(w) = c.species {
            wild::draw(w, c);
            return;
        }
        if c.species == Species::Shark {
            if let Some(tex) = self.tex.get(&(Species::Shark, shark::baked(c.pose()))) {
                shark::draw(tex, c);
            }
            return;
        }
        if !c.dead() {
            let hurt = c.life.hurt;
            let k = (1.0 - hurt / 0.28).clamp(0.0, 1.0);
            let shake = if k > 0.0 { (hurt * 90.0).sin() * 3.0 * k } else { 0.0 };
            let squash = vec2(1.0 + 0.2 * k, 1.0 - 0.15 * k);
            self.blit(c, c.pose(), c.pos, 0.0, 0.0, squash, c.life.tint(), shake, true);
            let top = vec2(c.pos.x * 2.0, (c.pos.y - FEET as f32 - 3.0) * 2.0 + 12.0);
            c.life.draw(vec2(c.pos.x * 2.0, (c.pos.y - 10.0) * 2.0), top, 30.0, false);
            return;
        }
        if c.bones {
            self.blit(c, Pose::Bones, c.pos, 0.0, 0.0, Vec2::ONE, Color::new(0.94, 0.92, 0.95, 1.0), 0.0, true);
            return;
        }
        // the fall: the animal flinches over for a moment, then hops onto its back with a small bounce
        let t = c.down_for;
        let tint = Color::new(0.94, 0.92, 0.95, 1.0);
        if t < 0.16 {
            self.blit(c, Pose::Walk(1), c.pos, 0.0, -c.dir * 2.6 * t, Vec2::ONE, tint, 0.0, true);
        } else {
            let k = ((t - 0.16) / 0.34).min(1.0);
            let hop = 9.0 * (std::f32::consts::PI * k).sin()
                + if t > 0.5 && t < 0.75 { 2.5 * ((t - 0.5) / 0.25 * std::f32::consts::PI).sin() } else { 0.0 };
            self.blit(c, Pose::Dead, c.pos, hop, 0.0, Vec2::ONE, tint, 0.0, true);
        }
        hit_sparks(vec2(c.pos.x * 2.0, (c.pos.y - 10.0) * 2.0), c.life.hurt);
    }

    /// How far below the shoulders the middle of the body hangs in the held picture (art pixels).
    fn sling(_: Species) -> f32 {
        14.0
    }

    /// The hero lifting a carcass or setting it down: `k` runs from 0 (on the ground at `from`) to 1 (on the shoulders).
    pub fn draw_lifting(&self, c: &Critter, from: Vec2, hero: Vec2, toward: f32, k: f32, lift: f32) {
        let e = k * k * (3.0 - 2.0 * k);
        let mut c = c.clone();
        c.dir = if k > 0.5 { toward } else { c.dir };
        let at = from + (hero - from) * e;
        let height = (lift - Self::sling(c.species)) * e + 7.0 * (std::f32::consts::PI * k).sin();
        let pose = if k > 0.5 { Pose::Held } else { Pose::Dead };
        self.blit(&c, pose, at, height, 0.0, Vec2::ONE, Color::new(0.94, 0.92, 0.95, 1.0), 0.0, k < 0.5);
    }

    /// Draw a carcass slung across the shoulders of a hero whose feet are at `hero`; `lift` is the height of their
    /// shoulders (art pixels) and `step` swings it as they walk.
    pub fn draw_carried(&self, c: &Critter, hero: Vec2, toward: f32, lift: f32, step: f32) {
        let mut c = c.clone();
        c.dir = toward;
        let tint = Color::new(0.94, 0.92, 0.95, 1.0);
        let bob = step.cos().abs() * 0.8;
        self.blit(
            &c,
            Pose::Held,
            hero,
            lift - Self::sling(c.species) + bob,
            toward * 0.18 + step.sin() * 0.05,
            Vec2::ONE,
            tint,
            0.0,
            false,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn blit(
        &self,
        c: &Critter,
        pose: Pose,
        pos: Vec2,
        lift: f32,
        rot: f32,
        squash: Vec2,
        tint: Color,
        shake: f32,
        shadow: bool,
    ) {
        let Some(t) = self.tex.get(&(c.species, pose)) else { return };
        let (w, h) = (t.width(), t.height());
        let sink = if rot != 0.0 && shadow { 12.0 * (rot.abs() / 1.45).min(1.0) } else { 0.0 };
        let (x, y) = (
            (pos.x.round() - w / 2.0) * 2.0 + shake,
            (pos.y.round() - (FEET + 1) as f32 - c.lift() - lift) * 2.0 + sink,
        );
        let rx = match c.species {
            Species::Bison => 28.0,
            Species::Deer => 20.0,
            Species::Sheep => 17.0,
            Species::Hare | Species::Shark | Species::Wild(_) => 10.0,
            Species::Horse => 24.0,
            Species::Goat => 15.0,
            Species::Bear => 26.0,
            Species::Wolf => 19.0,
        };
        if shadow {
            let lifted = (lift / 14.0).clamp(0.0, 1.0);
            for (k, a) in [(1.0, 0.07), (0.8, 0.07), (0.6, 0.08)] {
                draw_ellipse(
                    pos.x * 2.0 + rx * 0.2,
                    pos.y * 2.0 - 2.0,
                    rx * k * (1.0 - 0.3 * lifted),
                    rx * 0.26 * k,
                    0.0,
                    Color::new(0.02, 0.05, 0.1, a * (1.0 - 0.5 * lifted)),
                );
            }
        }
        // a squashed body stays planted on its feet
        let (dw, dh) = (w * 2.0 * squash.x, h * 2.0 * squash.y);
        let (dx, dy) = (x - (dw - w * 2.0) / 2.0, y - (dh - h * 2.0));
        draw_texture_ex(
            t,
            dx,
            dy,
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(dw, dh)),
                flip_x: c.dir < 0.0,
                // a fallen animal pivots about the middle of its body
                rotation: rot,
                pivot: if rot != 0.0 { Some(vec2(x + w, y + (FEET - 8) as f32 * 2.0)) } else { None },
                ..Default::default()
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `BN_CRITTERS=/tmp/c.ppm cargo test dump_critters` writes every pose of every animal on a green sheet.
    #[test]
    fn dump_critters() {
        let Ok(path) = std::env::var("BN_CRITTERS") else { return };
        let mut sheet = Cv::filled(W * 9, H * ALL.len() as i32, [88, 140, 86]);
        for (r, s) in ALL.iter().enumerate() {
            for (c, pose) in [
                Pose::Walk(0),
                Pose::Walk(1),
                Pose::Walk(2),
                Pose::Walk(3),
                Pose::Graze,
                Pose::Rest,
                Pose::Rear,
                Pose::Dead,
                Pose::Held,
            ]
            .iter()
            .enumerate()
            {
                if *pose == Pose::Rear && *s != Species::Bear {
                    continue;
                }
                sheet.blit(&picture(*s, *pose), c as i32 * W, r as i32 * H);
            }
        }
        let mut out = format!("P6\n{} {}\n255\n", sheet.w, sheet.h).into_bytes();
        for p in &sheet.px {
            out.extend_from_slice(&p[..3]);
        }
        std::fs::write(path, out).unwrap();
    }
}
