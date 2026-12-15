//! A small skeletal renderer for the heroes.
//!
//! Each hero is a set of solid parts (ellipsoids, tapered capsules and rounded boxes) attached to the
//! bones of a skeleton. Every frame the skeleton is posed, the parts are ray-marched from a fixed camera
//! at any facing angle, and the result is quantised to a handful of shaded tones per material so it still
//! reads as pixel art. Because the body is real geometry, limbs bend, the weapon stays in the hand and
//! the hero can face any direction without redrawing anything.
//!
//! Model space: units are pixels at scale 1, +y is up, +z is the direction the hero faces and +x is the
//! hero's left. The camera looks down at `PITCH`; light comes from the upper left.

use crate::art::{Canvas, Part};
use macroquad::prelude::*;

/// Camera tilt above the horizon, in radians.
pub const PITCH: f32 = 0.0;

/// Height of the pelvis above the ground when standing.
/// Legs are drawn shorter than the model's natural length for a short, sturdy body.
pub const LEG_K: f32 = 0.7;
pub const THIGH: f32 = 19.0 * LEG_K;
pub const SHIN: f32 = 16.5 * LEG_K;
pub const HIP_Y: f32 = 43.4 - 35.5 + THIGH + SHIN;

// ---------------------------------------------------------------------------
// Skeleton and pose
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bone {
    Pelvis,
    Torso,
    Head,
    UArmL,
    FArmL,
    HandL,
    UArmR,
    FArmR,
    HandR,
    ThighL,
    ShinL,
    FootL,
    ThighR,
    ShinR,
    FootR,
    /// The weapon: follows the right hand but is turned towards the screen so it keeps its length.
    Weapon,
}

pub const NB: usize = 16;

impl Bone {
    /// Pick the left (`s > 0`) or right bone of a mirrored pair.
    pub fn pick(s: f32, left: Bone, right: Bone) -> Bone {
        if s > 0.0 { left } else { right }
    }

    /// Parts of different groups get a dark line where one overlaps the other.
    fn group(self) -> u8 {
        use Bone::*;
        match self {
            Pelvis => 0,
            Torso => 1,
            Head => 2,
            UArmL | FArmL | HandL => 3,
            UArmR | FArmR | HandR => 4,
            ThighL | ShinL | FootL => 5,
            ThighR | ShinR | FootR => 6,
            Weapon => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Arm {
    /// Raise forwards (radians; pi/2 is horizontal, pi is straight up).
    pub fwd: f32,
    /// Raise sideways, away from the body.
    pub out: f32,
    /// Roll about the arm's own axis.
    pub twist: f32,
    /// Elbow bend; the forearm comes forwards.
    pub elbow: f32,
    /// Roll of the held weapon in the hand, across the forearm (the right arm only): the fist closes round a shaft that
    /// stands up while the forearm points forwards.
    pub grip: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Leg {
    /// Swing the thigh forwards.
    pub fwd: f32,
    /// Swing the thigh sideways, away from the body.
    pub out: f32,
    /// Knee bend; the shin goes backwards.
    pub knee: f32,
    /// Toes up.
    pub ankle: f32,
}

/// Every joint angle of a hero. Index 0 of `arm` and `leg` is the left side, 1 is the right.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    /// Pelvis offset from the standing position (x sideways, y up, z forwards).
    pub hip: Vec3,
    /// Euler angles (x leans forwards, y turns towards the left, z rolls towards the left).
    pub pelvis: Vec3,
    pub torso: Vec3,
    pub head: Vec3,
    pub arm: [Arm; 2],
    pub leg: [Leg; 2],
    /// Leave the weapon out of the picture (a hero playing the flute, an old druid without his staff).
    pub bare: bool,
}

impl Arm {
    pub fn lerp(&self, o: &Arm, t: f32) -> Arm {
        let l = |a: f32, b: f32| a + (b - a) * t;
        Arm {
            fwd: l(self.fwd, o.fwd),
            out: l(self.out, o.out),
            twist: l(self.twist, o.twist),
            elbow: l(self.elbow, o.elbow),
            grip: l(self.grip, o.grip),
        }
    }
}

impl Leg {
    pub fn lerp(&self, o: &Leg, t: f32) -> Leg {
        let l = |a: f32, b: f32| a + (b - a) * t;
        Leg {
            fwd: l(self.fwd, o.fwd),
            out: l(self.out, o.out),
            knee: l(self.knee, o.knee),
            ankle: l(self.ankle, o.ankle),
        }
    }
}

impl Pose {
    pub fn lerp(&self, o: &Pose, t: f32) -> Pose {
        Pose {
            hip: self.hip.lerp(o.hip, t),
            pelvis: self.pelvis.lerp(o.pelvis, t),
            torso: self.torso.lerp(o.torso, t),
            head: self.head.lerp(o.head, t),
            arm: [self.arm[0].lerp(&o.arm[0], t), self.arm[1].lerp(&o.arm[1], t)],
            leg: [self.leg[0].lerp(&o.leg[0], t), self.leg[1].lerp(&o.leg[1], t)],
            bare: o.bare,
        }
    }
}

/// A rigid transform from a bone's space to the world.
#[derive(Clone, Copy)]
pub struct Xf {
    pub r: Mat3,
    pub t: Vec3,
}

impl Xf {
    const ID: Xf = Xf { r: Mat3::IDENTITY, t: Vec3::ZERO };

    fn then(&self, local: &Xf) -> Xf {
        Xf { r: self.r * local.r, t: self.r * local.t + self.t }
    }

    pub fn point(&self, p: Vec3) -> Vec3 {
        self.r * p + self.t
    }
}

fn euler(v: Vec3) -> Mat3 {
    Mat3::from_rotation_y(v.y) * Mat3::from_rotation_x(v.x) * Mat3::from_rotation_z(v.z)
}

/// Rotation of a limb that hangs along -y: swing forwards by `fwd`, sideways by `out` (already signed for
/// the side), then roll.
fn limb(fwd: f32, out: f32, twist: f32) -> Mat3 {
    Mat3::from_rotation_z(out) * Mat3::from_rotation_x(-fwd) * Mat3::from_rotation_y(twist)
}

/// World transforms of every bone for a pose; `yaw` turns the whole hero about the vertical axis.
pub fn skeleton(p: &Pose, yaw: f32) -> [Xf; NB] {
    use Bone::*;
    let mut x = [Xf::ID; NB];
    let root = Xf { r: Mat3::from_rotation_y(yaw), t: Vec3::ZERO };
    let loc = |r: Mat3, t: Vec3| Xf { r, t };

    x[Pelvis as usize] = root.then(&loc(euler(p.pelvis), vec3(0.0, HIP_Y, 0.0) + p.hip));
    x[Torso as usize] = x[Pelvis as usize].then(&loc(euler(p.torso), vec3(0.0, 3.0, 0.0)));
    x[Head as usize] = x[Torso as usize].then(&loc(euler(p.head), vec3(0.0, 21.0, 0.0)));

    for (i, (s, ua, fa, ha, th, sh, ft)) in
        [(1.0f32, UArmL, FArmL, HandL, ThighL, ShinL, FootL), (-1.0, UArmR, FArmR, HandR, ThighR, ShinR, FootR)]
            .into_iter()
            .enumerate()
    {
        let a = p.arm[i];
        x[ua as usize] = x[Torso as usize].then(&loc(limb(a.fwd, a.out * s, a.twist), vec3(12.2 * s, 17.0, 0.0)));
        x[fa as usize] = x[ua as usize].then(&loc(Mat3::from_rotation_x(-a.elbow), vec3(0.0, -14.0, 0.0)));
        x[ha as usize] = x[fa as usize].then(&loc(Mat3::IDENTITY, vec3(0.0, -12.5, 0.0)));
        let l = p.leg[i];
        x[th as usize] = x[Pelvis as usize].then(&loc(limb(l.fwd, l.out * s, 0.0), vec3(5.8 * s, -2.5, 0.0)));
        x[sh as usize] = x[th as usize].then(&loc(Mat3::from_rotation_x(l.knee), vec3(0.0, -THIGH, 0.0)));
        // the foot stays flat on the ground unless `ankle` bends it
        let flat = l.knee - l.fwd + p.pelvis.x + l.ankle;
        x[ft as usize] = x[sh as usize].then(&loc(Mat3::from_rotation_x(-flat), vec3(0.0, -SHIN, 0.0)));
    }
    x[Weapon as usize] = weapon_xf(&x[HandR as usize], p.arm[1].grip);
    x
}

/// The weapon sits in the hand but is swung round the vertical axis until it lies mostly across the
/// screen, so it is never drawn shortened by pointing at the viewer.
fn weapon_xf(hand: &Xf, grip: f32) -> Xf {
    let hand = &Xf { r: hand.r * Mat3::from_rotation_x(grip), t: hand.t };
    let axis = hand.r * vec3(0.0, -1.0, 0.0);
    let actual = axis.z.atan2(axis.x);
    let a0 = if axis.x + 0.15 >= 0.0 { 0.0 } else { std::f32::consts::PI };
    let mut rel = actual - a0;
    while rel > std::f32::consts::PI {
        rel -= std::f32::consts::TAU;
    }
    while rel < -std::f32::consts::PI {
        rel += std::f32::consts::TAU;
    }
    // a shaft pointing nearly straight up has no side to turn towards, so the turn fades out as it stands up
    let side = (axis.x * axis.x + axis.z * axis.z).sqrt();
    let delta = rel * 0.7 * (side / 0.35).min(1.0);
    Xf { r: Mat3::from_rotation_y(delta) * hand.r, t: hand.t }
}

// ---------------------------------------------------------------------------
// Parts
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
enum Shape {
    Ell { c: Vec3, r: Vec3, inv: Mat3 },
    Cone { a: Vec3, b: Vec3, ra: f32, rb: f32 },
    Box { c: Vec3, h: Vec3, round: f32, inv: Mat3 },
}

/// One solid part of a hero, in the space of its bone.
#[derive(Clone, Copy, Debug)]
pub struct Prim {
    pub bone: Bone,
    shape: Shape,
    pub part: Part,
    flat: Option<u8>,
    /// Points on the far side of this plane (point, normal) are cut away.
    clip: Option<(Vec3, Vec3)>,
}

pub fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    vec3(x, y, z)
}

impl Prim {
    pub fn ell(bone: Bone, c: Vec3, r: Vec3, part: Part) -> Prim {
        Prim { bone, shape: Shape::Ell { c, r, inv: Mat3::IDENTITY }, part, flat: None, clip: None }
    }

    /// Tapered capsule from `a` to `b` with end radii `ra` and `rb`.
    pub fn cone(bone: Bone, a: Vec3, b: Vec3, ra: f32, rb: f32, part: Part) -> Prim {
        Prim { bone, shape: Shape::Cone { a, b, ra, rb }, part, flat: None, clip: None }
    }

    /// Box with half sizes `h` and rounded edges.
    pub fn block(bone: Bone, c: Vec3, h: Vec3, round: f32, part: Part) -> Prim {
        Prim { bone, shape: Shape::Box { c, h, round, inv: Mat3::IDENTITY }, part, flat: None, clip: None }
    }

    /// Rotate an ellipsoid or box about its centre (Euler angles, as for poses).
    pub fn rot(mut self, e: Vec3) -> Prim {
        let inv = euler(e).transpose();
        match &mut self.shape {
            Shape::Ell { inv: i, .. } | Shape::Box { inv: i, .. } => *i = inv,
            Shape::Cone { .. } => {}
        }
        self
    }

    /// Scale the whole part about the bone's origin.
    pub fn scaled(mut self, k: f32) -> Prim {
        match &mut self.shape {
            Shape::Ell { c, r, .. } => {
                *c *= k;
                *r *= k;
            }
            Shape::Cone { a, b, ra, rb } => {
                *a *= k;
                *b *= k;
                *ra *= k;
                *rb *= k;
            }
            Shape::Box { c, h, round, .. } => {
                *c *= k;
                *h *= k;
                *round *= k;
            }
        }
        if let Some((pt, _)) = &mut self.clip {
            *pt *= k;
        }
        self
    }

    /// Shorten the part along the bone's length (the y axis), keeping its thickness.
    pub fn squash_y(mut self, k: f32) -> Prim {
        match &mut self.shape {
            Shape::Ell { c, r, .. } => {
                c.y *= k;
                r.y *= k;
            }
            Shape::Cone { a, b, .. } => {
                a.y *= k;
                b.y *= k;
            }
            Shape::Box { c, h, .. } => {
                c.y *= k;
                h.y *= k;
            }
        }
        if let Some((pt, _)) = &mut self.clip {
            pt.y *= k;
        }
        self
    }

    /// Paint with a fixed tone instead of shading.
    pub fn flat(mut self, tone: u8) -> Prim {
        self.flat = Some(tone);
        self
    }

    /// Cut away everything beyond the plane through `point` with normal `n` (bone space).
    pub fn clip(mut self, point: Vec3, n: Vec3) -> Prim {
        self.clip = Some((point, n.normalize()));
        self
    }

    /// Signed distance from `p` (bone space) to the surface.
    fn dist(&self, p: Vec3) -> f32 {
        let d = match self.shape {
            Shape::Ell { c, r, inv } => {
                let q = inv * (p - c);
                let k0 = (q / r).length();
                let k1 = (q / (r * r)).length();
                if k1 < 1e-6 { -r.min_element() } else { k0 * (k0 - 1.0) / k1 }
            }
            Shape::Cone { a, b, ra, rb } => round_cone(p, a, b, ra, rb),
            Shape::Box { c, h, round, inv } => {
                let q = (inv * (p - c)).abs() - (h - Vec3::splat(round));
                q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - round
            }
        };
        match self.clip {
            Some((pt, n)) => d.max((p - pt).dot(n)),
            None => d,
        }
    }

    /// Bounding sphere (centre, radius) in bone space.
    fn bounds(&self) -> (Vec3, f32) {
        match self.shape {
            Shape::Ell { c, r, .. } => (c, r.max_element()),
            Shape::Cone { a, b, ra, rb } => ((a + b) * 0.5, (b - a).length() * 0.5 + ra.max(rb)),
            Shape::Box { c, h, round, .. } => (c, h.length() + round * 0.2),
        }
    }
}

/// Distance to a tapered capsule (after Inigo Quilez).
fn round_cone(p: Vec3, a: Vec3, b: Vec3, r1: f32, r2: f32) -> f32 {
    let ba = b - a;
    let l2 = ba.dot(ba);
    if l2 < 1e-8 {
        return (p - a).length() - r1.max(r2);
    }
    let rr = r1 - r2;
    let a2 = l2 - rr * rr;
    let il2 = 1.0 / l2;
    let pa = p - a;
    let y = pa.dot(ba);
    let z = y - l2;
    let q = pa * l2 - ba * y;
    let x2 = q.dot(q);
    let y2 = y * y * l2;
    let z2 = z * z * l2;
    let k = rr.signum() * rr * rr * x2;
    if z.signum() * a2 * z2 > k {
        (x2 + z2).sqrt() * il2 - r2
    } else if y.signum() * a2 * y2 < k {
        (x2 + y2).sqrt() * il2 - r1
    } else {
        ((x2 * a2 * il2).sqrt() + y * rr) * il2 - r1
    }
}

// ---------------------------------------------------------------------------
// Rendering
// ---------------------------------------------------------------------------

const MAX_STEPS: usize = 40;
const HIT: f32 = 0.08;

/// Where the camera puts a model point, in canvas pixels (y down) relative to the hero's feet.
pub fn project(p: Vec3, scale: f32) -> Vec2 {
    let (s, c) = PITCH.sin_cos();
    vec2(p.x * scale, -(p.y * c - p.z * s) * scale)
}

struct Compiled {
    prim: usize,
    centre: Vec3,
    radius: f32,
    rt: Mat3,
    origin: Vec3,
}

/// Render `prims` in `pose` into a canvas of `w` x `h` pixels with the hero's feet at pixel
/// (`ox`, `oy`). `yaw` turns the hero about the vertical axis; `scale` is pixels per model unit.
#[allow(clippy::too_many_arguments)]
pub fn render(prims: &[Prim], pose: &Pose, yaw: f32, scale: f32, w: i32, h: i32, ox: f32, oy: f32) -> Canvas {
    let skel = skeleton(pose, yaw);
    let (sp, cp) = PITCH.sin_cos();
    // Camera axes in model space: screen right, screen up and the direction towards the viewer.
    let ex = vec3(1.0, 0.0, 0.0);
    let ey = vec3(0.0, cp, -sp);
    let ew = vec3(0.0, sp, cp);

    let compiled: Vec<Compiled> = prims
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let xf = skel[p.bone as usize];
            let (c, r) = p.bounds();
            Compiled { prim: i, centre: xf.point(c), radius: r + 0.5, rt: xf.r.transpose(), origin: xf.t }
        })
        .collect();

    let n = (w * h) as usize;
    let mut depth = vec![f32::NEG_INFINITY; n];
    let mut hit_prim = vec![u32::MAX; n];

    let (mut bx0, mut by0, mut bx1, mut by1) = (w, h, -1, -1);
    for cp_ in &compiled {
        let prim = &prims[cp_.prim];
        let c2 = vec2(cp_.centre.dot(ex), cp_.centre.dot(ey));
        let cd = cp_.centre.dot(ew);
        let rad_px = cp_.radius * scale;
        let x0 = ((ox + c2.x * scale - rad_px).floor() as i32).max(0);
        let x1 = ((ox + c2.x * scale + rad_px).ceil() as i32).min(w - 1);
        let y0 = ((oy - c2.y * scale - rad_px).floor() as i32).max(0);
        let y1 = ((oy - c2.y * scale + rad_px).ceil() as i32).min(h - 1);
        if x0 <= x1 && y0 <= y1 {
            bx0 = bx0.min(x0);
            by0 = by0.min(y0);
            bx1 = bx1.max(x1);
            by1 = by1.max(y1);
        }
        for py in y0..=y1 {
            for px in x0..=x1 {
                let sx = (px as f32 + 0.5 - ox) / scale;
                let su = (oy - (py as f32 + 0.5)) / scale;
                let d2 = (sx - c2.x).powi(2) + (su - c2.y).powi(2);
                let r2 = cp_.radius * cp_.radius;
                if d2 >= r2 {
                    continue;
                }
                let half = (r2 - d2).sqrt();
                let start_depth = cd + half;
                let idx = (py * w + px) as usize;
                if start_depth < depth[idx] {
                    continue;
                }
                let start = ex * sx + ey * su + ew * start_depth;
                let mut s = 0.0f32;
                let max_s = 2.0 * half;
                let mut found = false;
                for _ in 0..MAX_STEPS {
                    let pw = start - ew * s;
                    let d = prim.dist(cp_.rt * (pw - cp_.origin));
                    if d < HIT {
                        found = true;
                        break;
                    }
                    s += d * 0.9;
                    if s > max_s {
                        break;
                    }
                }
                if found {
                    let dep = start_depth - s;
                    if dep > depth[idx] {
                        depth[idx] = dep;
                        hit_prim[idx] = cp_.prim as u32;
                    }
                }
            }
        }
    }

    // Flat 2D shading: no lighting at all. Every region of one material is a flat colour with a lit
    // upper-left rim and a shadowed lower-right rim, the way pixel artists bevel flat shapes. Wide
    // regions get a two-pixel shadow; shiny materials get a glint in the lit corner.
    let mut canvas = Canvas::sized(w, h);
    let region = |x: i32, y: i32| -> Option<(u8, Part)> {
        if x < 0 || y < 0 || x >= w || y >= h {
            return None;
        }
        let pi = hit_prim[(y * w + x) as usize];
        if pi == u32::MAX {
            return None;
        }
        let pr = &prims[pi as usize];
        Some((pr.bone.group(), pr.part))
    };
    for py in by0..=by1 {
        for px in bx0..=bx1 {
            let pi = hit_prim[(py * w + px) as usize];
            if pi == u32::MAX {
                continue;
            }
            let prim = &prims[pi as usize];
            let me = region(px, py);
            let tone = match prim.flat {
                Some(t) => t,
                None => {
                    let out = |dx: i32, dy: i32| region(px + dx, py + dy) != me;
                    let lit = out(-1, 0) || out(0, -1);
                    let dark = out(1, 0) || out(0, 1) || out(2, 0) || out(0, 2);
                    let corner = out(-1, 0) && out(0, -1);
                    let shiny = matches!(prim.part, Part::Metal | Part::Gold | Part::Bone);
                    if lit && !dark {
                        if shiny && corner { 3 } else { 2 }
                    } else if dark && !lit {
                        0
                    } else {
                        1
                    }
                }
            };
            canvas.put(px, py, prim.part, tone);
        }
    }

    // Clean up lone pixels so each tone forms solid clusters.
    let mut fixes = Vec::new();
    for py in by0..=by1 {
        for px in bx0..=bx1 {
            let Some(me) = canvas.get(px, py) else { continue };
            if prims[hit_prim[(py * w + px) as usize] as usize].flat.is_some() {
                continue;
            }
            let mut tones = [0u8; 4];
            let mut same = 0;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if let Some(n) = canvas.get(px + dx, py + dy) {
                    if n.part == me.part {
                        tones[n.tone as usize] += 1;
                        same += 1;
                    }
                }
            }
            if same >= 3 && tones[me.tone as usize] == 0 {
                if let Some(best) = (0..4).find(|&t| tones[t] >= 3) {
                    fixes.push((px, py, me.part, best as u8));
                }
            }
        }
    }
    for (x, y, part, tone) in fixes {
        canvas.put(x, y, part, tone);
    }

    // Dark lines where one part passes in front of another.
    let mut lines = Vec::new();
    for py in by0..=by1 {
        for px in bx0..=bx1 {
            let idx = (py * w + px) as usize;
            let pi = hit_prim[idx];
            if pi == u32::MAX {
                continue;
            }
            let me = &prims[pi as usize];
            if matches!(me.part, Part::Eye | Part::White) {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (px + dx, py + dy);
                if nx < 0 || ny < 0 || nx >= w || ny >= h {
                    continue;
                }
                let ni = (ny * w + nx) as usize;
                let np = hit_prim[ni];
                if np == u32::MAX {
                    continue;
                }
                let other = &prims[np as usize];
                let differs = other.bone.group() != me.bone.group() || other.part != me.part;
                if differs && depth[ni] > depth[idx] + 1.8 {
                    lines.push((px, py, me.part));
                    break;
                }
            }
        }
    }
    for (x, y, part) in lines {
        if let Some(mut px) = canvas.get(x, y) {
            px.src = part;
            px.part = Part::Outline;
            px.tone = 0;
            canvas.put_px(x, y, px);
        }
    }
    canvas.outline_in(bx0 - 1, by0 - 1, bx1 + 1, by1 + 1);
    canvas
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(c: &Canvas) -> usize {
        (0..c.h).flat_map(|y| (0..c.w).map(move |x| (x, y))).filter(|&(x, y)| c.get(x, y).is_some()).count()
    }

    #[test]
    fn a_sphere_draws_a_disc_of_the_right_size() {
        let prims = [Prim::ell(Bone::Pelvis, v3(0.0, 0.0, 0.0), v3(10.0, 10.0, 10.0), Part::Skin)];
        let pose = Pose { hip: v3(0.0, -HIP_Y + 20.0, 0.0), ..Default::default() };
        let c = render(&prims, &pose, 0.0, 1.0, 64, 64, 32.0, 52.0);
        let n = count(&c);
        // a disc of radius 10 plus a one pixel outline
        assert!((300..450).contains(&n), "{n}");
    }

    #[test]
    fn nearer_parts_hide_farther_ones() {
        let prims = [
            Prim::ell(Bone::Pelvis, v3(0.0, 0.0, -6.0), v3(8.0, 8.0, 3.0), Part::Red),
            Prim::ell(Bone::Pelvis, v3(0.0, 0.0, 6.0), v3(8.0, 8.0, 3.0), Part::Blue),
        ];
        let pose = Pose { hip: v3(0.0, -HIP_Y + 20.0, 0.0), ..Default::default() };
        let c = render(&prims, &pose, 0.0, 1.0, 64, 64, 32.0, 52.0);
        let mid = c.get(32, 36).unwrap();
        assert_eq!(mid.part, Part::Blue);
        // turned half way round the red one is the nearer
        let c = render(&prims, &pose, std::f32::consts::PI, 1.0, 64, 64, 32.0, 52.0);
        assert_eq!(c.get(32, 36).unwrap().part, Part::Red);
    }

    #[test]
    fn rendering_is_stable_when_turned_all_the_way_round() {
        let prims = crate::heroes::hero_parts(crate::characters::Kit::Greek);
        let pose = Pose::default();
        let sizes: Vec<usize> = (0..16)
            .map(|k| {
                count(&render(&prims, &pose, k as f32 * std::f32::consts::TAU / 16.0, 1.0, 200, 160, 100.0, 120.0))
            })
            .collect();
        let (lo, hi) = (*sizes.iter().min().unwrap(), *sizes.iter().max().unwrap());
        assert!(lo > 500 && hi < lo * 2, "{sizes:?}");
    }
}
