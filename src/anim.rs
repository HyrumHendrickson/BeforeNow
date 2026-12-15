//! Procedural animation: turns what the hero is doing into joint angles.
//!
//! Locomotion, jumping and landing are blended from continuous parameters and eased towards the target
//! pose every frame, so nothing snaps. Weapon swings are keyframed poses (anticipation, strike, follow
//! through) layered on top. Feet are kept on the ground by lowering the pelvis to match the legs.

use crate::characters::CHARS;
use crate::combat::{Motion, Weapon};
use crate::rig::{Arm, Leg, Pose, v3};
use macroquad::prelude::*;

/// What the hero is doing this frame.
#[derive(Clone, Copy, Default)]
pub struct AnimInput {
    /// Movement relative to the facing: x forwards, y towards the left (each -1..1, zero when still).
    pub moving: Vec2,
    pub crouch: bool,
    pub airborne: bool,
    /// Vertical speed relative to the take-off speed (1 rising fast, -1 falling fast).
    pub vz: f32,
    /// Progress of the jump wind-up squat (0..1), if one is running.
    pub windup: Option<f32>,
    /// How much of the landing recovery is left (1 just landed, 0 recovered).
    pub landing: f32,
    /// Swing progress (0..1) and the weapon being swung.
    pub swing: Option<f32>,
    /// Turning left (+1) or right (-1).
    pub turn: f32,
}

// ---------------------------------------------------------------------------
// Poses
// ---------------------------------------------------------------------------

fn arm(fwd: f32, out: f32, twist: f32, elbow: f32) -> Arm {
    Arm { fwd, out, twist, elbow, grip: 0.0 }
}

fn leg(fwd: f32, out: f32, knee: f32) -> Leg {
    Leg { fwd, out, knee, ankle: 0.0 }
}

/// Standing relaxed with the weapon held up in the right hand.
pub fn ready(w: Weapon) -> Pose {
    // the weapon is held up beside the body, clear of the face
    let right = match w {
        Weapon::Axe | Weapon::Gladius | Weapon::Khopesh | Weapon::Longsword | Weapon::Club => arm(0.25, 0.5, 0.0, 1.5),
        Weapon::Staff | Weapon::Spear | Weapon::Bow => Arm { grip: -0.1, ..arm(0.9, 0.3, 0.0, 1.35) },
    };

    Pose {
        arm: [arm(0.12, 0.16, 0.0, 0.35), right],
        leg: [leg(0.0, 0.04, 0.0), leg(0.0, 0.04, 0.0)],
        ..Default::default()
    }
}

pub fn idle(ch: usize) -> Pose {
    ground(ready(CHARS[ch].weapon))
}

/// Lower the pelvis so the lowest foot rests on the ground.
pub fn ground(mut p: Pose) -> Pose {
    let reach = |l: &Leg| {
        let a1 = l.fwd - p.pelvis.x;
        let a2 = a1 - l.knee;
        (crate::rig::THIGH * a1.cos() + crate::rig::SHIN * a2.cos()) * l.out.cos()
    };
    let lowest = reach(&p.leg[0]).max(reach(&p.leg[1]));
    p.hip.y = lowest - (crate::rig::THIGH + crate::rig::SHIN);
    p
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Walking, running in place or standing, depending on `amp`.
fn locomotion(w: Weapon, phase: f32, amp: f32, dir: Vec2, crouch: f32, time: f32) -> Pose {
    let mut p = ready(w);

    // Resting: a slow breath (the knees give a little, the chest and shoulders rise, the head follows
    // late) plus a very slow shift of weight from foot to foot. Fades out as the hero starts to move.
    let rest = (1.0 - amp).clamp(0.0, 1.0);
    let b = (time * 1.9).sin() * 0.5 + 0.5; // 0 breathed out .. 1 breathed in
    let sway = (time * 0.55).sin();
    for l in &mut p.leg {
        l.knee += rest * 0.26 * (1.0 - b);
        l.fwd += rest * 0.13 * (1.0 - b);
    }
    p.torso.x += rest * (-0.07 * b + 0.03);
    p.head.x += rest * (0.06 * b - 0.03);
    p.arm[0].out += rest * (0.12 * b + 0.04 * sway);
    p.arm[0].fwd += rest * 0.03 * sway;
    p.arm[0].elbow += rest * 0.05 * (1.0 - b);
    p.arm[1].out += rest * 0.09 * b;
    p.arm[1].fwd += rest * 0.02 * sway;
    p.hip.x += rest * 0.9 * sway;
    p.pelvis.z += rest * 0.025 * sway;
    p.torso.z -= rest * 0.03 * sway;
    p.head.y += rest * 0.05 * (time * 0.37).sin();

    let ph0 = phase;
    for i in 0..2 {
        let ph = ph0 + if i == 0 { 0.0 } else { std::f32::consts::PI };
        let (s, c) = ph.sin_cos();
        let stride = dir.x;
        let lateral = dir.y;
        // The leg is swinging forwards while `c` is positive. It is lifted and bent during that swing, then
        // reaches out for the heel strike; behind the body it rolls onto the toe and pushes off.
        let swing = c.max(0.0);
        let reach = (s * stride).max(0.0);
        let push = (-s * stride).max(0.0);
        p.leg[i].fwd = lerp(p.leg[i].fwd, 0.8 * s * stride, amp);
        let lift = swing * stride.abs() + swing * lateral.abs() * 0.7;
        let flex = 0.28 * (1.0 - s.abs()) * stride.abs(); // the stance knee gives as the body passes over it
        p.leg[i].knee = lerp(p.leg[i].knee, 0.1 + 1.25 * lift * lift.sqrt() + flex, amp);
        p.leg[i].ankle += amp * (0.35 * reach - 0.75 * push * (1.0 - swing));
        p.leg[i].out += amp * (0.34 * lateral * s + 0.1 * lateral.abs());
        // arms swing against the legs; the weapon arm only bobs
        let sw = -0.7 * stride * s;
        if i == 0 {
            p.arm[0].fwd += amp * sw;
            p.arm[0].elbow += amp * (0.3 + 0.55 * (-s * stride).max(0.0));
        } else {
            p.arm[1].fwd += amp * sw * 0.25;
            p.arm[1].elbow += amp * 0.1 * c;
        }
    }
    let s = phase.sin();
    p.hip.x += amp * (0.9 * s + 1.4 * dir.y.signum() * dir.y.abs() * s);
    p.pelvis.y = amp * 0.22 * dir.x * s;
    p.pelvis.z += amp * (0.05 * s + 0.05 * dir.y * s);
    p.torso.y = -amp * 0.3 * dir.x * s;
    p.torso.z -= amp * (0.06 * s + 0.1 * dir.y);
    p.torso.x += amp * (0.07 + 0.08 * dir.x.max(0.0));
    p.head.y = amp * 0.14 * dir.x * s;
    p.head.x -= amp * 0.05;

    // crouching: knees and hips fold, the torso leans, the arms come in
    if crouch > 0.0 {
        for l in &mut p.leg {
            l.fwd += 0.95 * crouch;
            l.knee += 1.75 * crouch;
        }
        p.torso.x += 0.3 * crouch;
        p.head.x -= 0.15 * crouch;
        p.arm[0].fwd += 0.4 * crouch;
        p.arm[0].elbow += 0.5 * crouch;
    }
    let mut p = ground(p);
    p.hip.y += amp * (-2.6 * s * s + 0.4);
    p
}

/// The wind-up squat before a jump; `k` is 0 when it starts and 1 at take-off.
fn windup_pose(w: Weapon, k: f32) -> Pose {
    let k = smooth(k);
    let mut p = ready(w);
    for l in &mut p.leg {
        l.fwd = 1.05 * k;
        l.knee = 2.0 * k;
    }
    p.torso.x = 0.5 * k;
    p.head.x = -0.2 * k;
    p.arm[0] = arm(-0.9 * k + 0.1, 0.3, 0.0, 0.3);
    p.arm[1].fwd = lerp(p.arm[1].fwd, p.arm[1].fwd * 0.6, k);
    ground(p)
}

/// In the air: `v` is 1 just after take-off, 0 at the top and -1 coming down fast.
fn air_pose(w: Weapon, v: f32) -> Pose {
    let base = ready(w);
    let mut rise = base;
    rise.torso.x = 0.18;
    rise.head.x = -0.15;
    rise.leg =
        [Leg { fwd: 0.55, out: 0.05, knee: 0.9, ankle: 0.3 }, Leg { fwd: -0.5, out: 0.05, knee: 0.55, ankle: 0.2 }];
    rise.arm = [arm(2.3, 0.5, 0.0, 0.3), arm(1.9, 0.5, 0.0, 0.6)];

    let mut top = base;
    top.torso.x = 0.3;
    top.head.x = -0.05;
    top.leg =
        [Leg { fwd: 1.15, out: 0.12, knee: 1.55, ankle: 0.0 }, Leg { fwd: 0.8, out: 0.12, knee: 1.65, ankle: 0.0 }];
    top.arm = [arm(1.25, 1.0, 0.0, 0.5), arm(1.0, 0.9, 0.0, 1.0)];

    let mut fall = base;
    fall.torso.x = 0.04;
    fall.head.x = 0.05;
    fall.leg =
        [Leg { fwd: 0.4, out: 0.18, knee: 0.3, ankle: -0.3 }, Leg { fwd: 0.05, out: 0.14, knee: 0.15, ankle: -0.3 }];
    fall.arm = [arm(0.6, 1.25, 0.0, 0.35), arm(0.7, 1.15, 0.0, 0.9)];

    let t = smooth(v.abs());
    if v >= 0.0 { top.lerp(&rise, t) } else { top.lerp(&fall, t) }
}

/// Absorbing the landing: deepest just after touchdown (`r` = 1), easing out to standing.
fn landing_pose(w: Weapon, r: f32) -> Pose {
    let k = smooth(r);
    let mut p = ready(w);
    for l in &mut p.leg {
        l.fwd = 0.95 * k;
        l.knee = 1.85 * k;
    }
    p.torso.x = 0.42 * k;
    p.head.x = -0.2 * k;
    p.arm[0] = arm(0.1 + 0.7 * k, 0.2 + 0.4 * k, 0.0, 0.35 + 0.3 * k);
    p.arm[1].fwd = lerp(p.arm[1].fwd, 0.55, k);
    ground(p)
}

// ---------------------------------------------------------------------------
// Swings
// ---------------------------------------------------------------------------

/// Key poses of a swing, each with the time it is reached and the easing of the segment leading to it.
struct Key {
    t: f32,
    pose: Pose,
    ease: fn(f32) -> f32,
}

fn ease_io(t: f32) -> f32 {
    smooth(t)
}

fn ease_in(t: f32) -> f32 {
    t * t
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t)
}

fn sample(keys: &[Key], p: f32) -> Pose {
    for pair in keys.windows(2) {
        if p <= pair[1].t {
            let u = ((p - pair[0].t) / (pair[1].t - pair[0].t).max(1e-4)).clamp(0.0, 1.0);
            return pair[0].pose.lerp(&pair[1].pose, (pair[1].ease)(u));
        }
    }
    keys[keys.len() - 1].pose
}

/// Drawing a bow: the bow arm reaches out, the other hand draws the string back to the cheek, holds, and looses (at
/// about three quarters of the way), then both come down.
const BOW_GRIP: f32 = 1.57;

fn bow_pose(rd: Pose, p: f32) -> Pose {
    let up = smooth(p / 0.25) * (1.0 - smooth((p - 0.88) / 0.12));
    let draw = smooth((p - 0.2) / 0.5);
    let loose = smooth((p - 0.76) / 0.06);
    let mut o = rd;
    o.arm[1] = Arm {
        fwd: lerp(rd.arm[1].fwd, 1.5, up),
        out: lerp(rd.arm[1].out, 0.12, up),
        twist: 0.0,
        elbow: lerp(rd.arm[1].elbow, 0.12, up),
        grip: lerp(rd.arm[1].grip, BOW_GRIP, up),
    };
    // the string hand reaches to the bow, then comes back to the cheek, and flies back when the string is loosed
    let back = (draw * (1.0 - loose * 0.4)) * up;
    o.arm[0] = Arm {
        fwd: lerp(rd.arm[0].fwd, 1.45 - 0.2 * back, up),
        out: lerp(rd.arm[0].out, 0.35 + 0.65 * back, up),
        twist: 0.0,
        elbow: lerp(rd.arm[0].elbow, 0.3 + 1.8 * back, up),
        grip: 0.0,
    };
    o.torso.x = -0.06 * up;
    o.torso.y = -0.3 * up;
    o.head.y = 0.25 * up;
    for l in &mut o.leg {
        l.fwd = 0.12 * up;
        l.out = 0.08 + 0.12 * up;
    }
    ground(o)
}

/// Pose of a swing at progress `p` in 0..1.
pub fn swing_pose(w: Weapon, p: f32) -> Pose {
    let rd = ready(w);
    if w == Weapon::Bow {
        return bow_pose(rd, p);
    }
    let keys = match w.motion() {
        Motion::Slash => {
            // overhead wind-up to the right, chop down across the body, follow through, recover
            let mut wind = rd;
            wind.torso = v3(-0.14, -0.75, -0.05);
            wind.pelvis = v3(0.0, -0.28, 0.0);
            wind.head = v3(0.0, 0.55, 0.0);
            wind.hip = v3(0.0, 0.0, -2.0);
            wind.arm = [arm(0.8, 0.95, 0.0, 0.8), arm(2.55, 0.5, 0.0, 1.15)];
            wind.leg = [leg(0.32, 0.12, 0.42), leg(-0.42, 0.1, 0.3)];
            let mut hit = rd;
            hit.torso = v3(0.46, 0.62, 0.05);
            hit.pelvis = v3(0.0, 0.34, 0.0);
            hit.head = v3(0.1, -0.3, 0.0);
            hit.hip = v3(0.0, 0.0, 6.0);
            hit.arm = [arm(-0.5, 0.7, 0.0, 0.45), arm(1.0, -0.12, 0.0, 0.38)];
            hit.leg = [leg(0.78, 0.1, 0.85), leg(-0.55, 0.1, 0.22)];
            let mut follow = hit;
            follow.torso = v3(0.5, 0.82, 0.08);
            follow.pelvis = v3(0.0, 0.4, 0.0);
            follow.arm = [arm(-0.6, 0.8, 0.0, 0.5), arm(0.7, -0.35, 0.0, 0.3)];
            follow.hip = v3(0.0, 0.0, 6.5);
            vec![
                Key { t: 0.0, pose: rd, ease: ease_io },
                Key { t: 0.34, pose: wind, ease: ease_io },
                Key { t: 0.52, pose: hit, ease: ease_in },
                Key { t: 0.68, pose: follow, ease: ease_out },
                Key { t: 1.0, pose: rd, ease: ease_io },
            ]
        }
        Motion::Thrust => {
            // coil back, drive the weapon straight ahead from a lunge, hold, recover
            let mut wind = rd;
            wind.torso = v3(-0.1, -0.6, -0.04);
            wind.pelvis = v3(0.0, -0.25, 0.0);
            wind.head = v3(0.0, 0.45, 0.0);
            wind.hip = v3(0.0, 0.0, -3.0);
            wind.arm = [arm(1.0, 0.35, 0.0, 0.7), arm(-0.15, 0.3, 0.0, 1.85)];
            wind.leg = [leg(0.25, 0.12, 0.5), leg(-0.5, 0.1, 0.55)];
            let mut hit = rd;
            hit.torso = v3(0.34, 0.5, 0.03);
            hit.pelvis = v3(0.0, 0.3, 0.0);
            hit.head = v3(0.06, -0.38, 0.0);
            hit.hip = v3(0.0, 0.0, 8.0);
            hit.arm = [arm(-0.4, 0.65, 0.0, 0.5), arm(1.42, 0.02, 0.0, 0.14)];
            hit.leg = [leg(0.88, 0.12, 0.98), leg(-0.6, 0.1, 0.1)];
            let mut hold = hit;
            hold.hip = v3(0.0, 0.0, 9.0);
            hold.torso = v3(0.36, 0.55, 0.03);
            vec![
                Key { t: 0.0, pose: rd, ease: ease_io },
                Key { t: 0.34, pose: wind, ease: ease_io },
                Key { t: 0.52, pose: hit, ease: ease_in },
                Key { t: 0.74, pose: hold, ease: ease_out },
                Key { t: 1.0, pose: rd, ease: ease_io },
            ]
        }
    };
    ground(sample(&keys, p))
}

// ---------------------------------------------------------------------------
// Held frames
// ---------------------------------------------------------------------------

/// Frames per second of the drawn animation. The skeleton is eased every frame, but only this many
/// poses a second reach the screen, each held until the next, like frames of a sprite sheet.
pub const ANIM_FPS: f32 = 12.0;

/// Holds a pose for a fixed frame time.
pub struct Stepper {
    shown: Pose,
    clock: f32,
}

impl Stepper {
    pub fn new(pose: Pose) -> Self {
        Stepper { shown: pose, clock: 0.0 }
    }

    /// Feed the live pose; returns the pose to draw. `force` shows the live pose at once (for the
    /// start of an action, so presses never wait for the next frame).
    pub fn hold(&mut self, dt: f32, live: &Pose, force: bool) -> Pose {
        self.clock += dt;
        if force || self.clock >= 1.0 / ANIM_FPS {
            self.clock = 0.0;
            self.shown = *live;
        }
        self.shown
    }
}

// ---------------------------------------------------------------------------
// Animator
// ---------------------------------------------------------------------------

/// Keeps the smoothed pose and the walk cycle between frames.
pub struct Animator {
    pose: Pose,
    phase: f32,
    amp: f32,
    crouch: f32,
    dir: Vec2,
    turn: f32,
    time: f32,
}

impl Animator {
    pub fn new(ch: usize) -> Self {
        Animator { pose: idle(ch), phase: 0.0, amp: 0.0, crouch: 0.0, dir: vec2(1.0, 0.0), turn: 0.0, time: 0.0 }
    }

    #[cfg(test)]
    pub fn pose_for_test(&self) -> Pose {
        self.pose
    }

    pub fn update(&mut self, ch: usize, dt: f32, inp: &AnimInput) -> Pose {
        let w = CHARS[ch].weapon;
        let ease = |rate: f32| 1.0 - (-rate * dt).exp();

        self.time += dt;
        // `inp.moving` is already eased by the game: its length is the fraction of full speed.
        let speed = inp.moving.length().min(1.2);
        let moving = speed > 0.04;
        self.amp += (speed.min(1.0) - self.amp) * ease(18.0);
        if moving {
            self.dir += (inp.moving / speed - self.dir) * ease(16.0);
            // the legs turn in step with the ground speed, so the feet do not skate
            let rate = if inp.crouch { 8.0 } else { 13.5 };
            self.phase += dt * rate * speed;
        } else {
            // finish the step: settle the phase to the nearest standing position
            let target = (self.phase / std::f32::consts::PI).round() * std::f32::consts::PI;
            self.phase += (target - self.phase) * ease(10.0);
        }
        self.crouch += ((inp.crouch as i32 as f32) - self.crouch) * ease(16.0);
        self.turn += (inp.turn - self.turn) * ease(9.0);

        let (mut target, rate) = if inp.airborne {
            (air_pose(w, inp.vz), 20.0)
        } else if let Some(k) = inp.windup {
            (windup_pose(w, k), 28.0)
        } else if inp.landing > 0.0 {
            (landing_pose(w, inp.landing), 22.0)
        } else {
            (locomotion(w, self.phase, self.amp, self.dir, self.crouch, self.time), 24.0)
        };
        // turning: the body trails the head a little
        target.torso.y -= 0.2 * self.turn;
        target.head.y += 0.3 * self.turn;
        target.torso.z += 0.05 * self.turn;

        self.pose = self.pose.lerp(&target, ease(rate));

        match inp.swing {
            Some(p) => {
                let fade = smooth(p / 0.12).min(smooth((1.0 - p) / 0.15));
                self.pose.lerp(&swing_pose(w, p), fade)
            }
            None => self.pose,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rig;

    fn lowest_foot(p: &Pose) -> f32 {
        let sk = rig::skeleton(p, 0.0);
        [rig::Bone::FootL, rig::Bone::FootR]
            .iter()
            .map(|b| sk[*b as usize].point(v3(0.0, -2.6 - 2.7, 2.4)).y)
            .fold(f32::MAX, f32::min)
    }

    #[test]
    fn feet_rest_on_the_ground_in_every_stance() {
        for (ch, def) in CHARS.iter().enumerate() {
            let w = def.weapon;
            for p in [
                idle(ch),
                swing_pose(w, 0.0),
                swing_pose(w, 0.5),
                swing_pose(w, 0.7),
                windup_pose(w, 1.0),
                landing_pose(w, 1.0),
            ] {
                assert!(lowest_foot(&p).abs() < 1.6, "{}: {}", def.name, lowest_foot(&p));
            }
        }
    }

    #[test]
    fn swings_start_and_end_at_rest() {
        for def in CHARS.iter() {
            let w = def.weapon;
            let (a, b, r) = (swing_pose(w, 0.0), swing_pose(w, 1.0), ground(ready(w)));
            assert!((a.arm[1].fwd - r.arm[1].fwd).abs() < 1e-4 && (b.arm[1].elbow - r.arm[1].elbow).abs() < 1e-4);
        }
    }

    #[test]
    fn the_weapon_arm_travels_during_a_swing() {
        for def in CHARS.iter() {
            let w = def.weapon;
            if w == Weapon::Bow {
                // an archer's arms draw and hold; the bow itself stays up
                continue;
            }
            let reach = |p: f32| {
                let sk = rig::skeleton(&swing_pose(w, p), 0.0);
                sk[rig::Bone::Weapon as usize].point(v3(0.0, -w.length(), 0.0))
            };
            assert!(reach(0.34).distance(reach(0.52)) > 25.0, "{} barely moves", def.name);
        }
    }

    #[test]
    fn animator_eases_between_poses_instead_of_snapping() {
        let mut a = Animator::new(0);
        let walk = AnimInput { moving: vec2(1.0, 0.0), ..Default::default() };
        let mut last = a.update(0, 0.016, &walk);
        for _ in 0..60 {
            let p = a.update(0, 0.016, &walk);
            assert!((p.leg[0].fwd - last.leg[0].fwd).abs() < 0.2, "legs jump between frames");
            last = p;
        }
        let jump = AnimInput { airborne: true, vz: 1.0, ..Default::default() };
        let p = a.update(0, 0.016, &jump);
        assert!((p.leg[0].knee - last.leg[0].knee).abs() < 0.5, "take-off pose snaps in");
    }
}

#[cfg(test)]
mod stepper_tests {
    use super::*;

    #[test]
    fn frames_are_held_until_the_next_tick() {
        let mut st = Stepper::new(Pose::default());
        let mut moving = Pose::default();
        moving.torso.x = 1.0;
        let tick = 1.0 / ANIM_FPS;
        assert_eq!(st.hold(tick * 0.4, &moving, false).torso.x, 0.0);
        assert_eq!(st.hold(tick * 0.4, &moving, false).torso.x, 0.0);
        assert_eq!(st.hold(tick * 0.4, &moving, false).torso.x, 1.0);
        moving.torso.x = 2.0;
        assert_eq!(st.hold(0.001, &moving, false).torso.x, 1.0);
        assert_eq!(st.hold(0.001, &moving, true).torso.x, 2.0);
    }
}
