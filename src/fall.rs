//! The hero falling and getting up, as real poses of the rig: lying on the back, propping up on the hands, rolling onto
//! the feet in a squat and straightening. `rise_pose(u)` runs from 0 (lying) to 1 (standing); play it backwards to fall.

use crate::anim::ground;
use crate::druid;
use crate::rig::{Arm, HIP_Y, Leg, Pose};

fn arm(fwd: f32, out: f32, elbow: f32) -> Arm {
    Arm { fwd, out, twist: 0.0, elbow, grip: 0.0 }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Flat on the back, arms a little out, one knee up.
fn lying() -> Pose {
    let mut p = druid::base();
    p.pelvis.x = -1.5;
    p.hip.y = 5.5 - HIP_Y;
    p.head.x = -0.15;
    p.arm = [arm(0.1, 0.55, 0.15), arm(0.1, 0.55, 0.15)];
    p.leg = [Leg { fwd: 0.0, out: 0.1, knee: 0.0, ankle: 0.0 }, Leg { fwd: 0.35, out: 0.08, knee: 0.7, ankle: 0.0 }];
    p
}

/// Sitting up with the legs out in front, leaning on the hands.
fn sitting() -> Pose {
    let mut p = lying();
    p.torso.x = 1.3;
    p.head.x = 0.12;
    p.arm = [arm(-0.45, 0.35, 0.1), arm(-0.45, 0.35, 0.1)];
    p.leg = [Leg { fwd: 0.0, out: 0.15, knee: 0.1, ankle: 0.0 }, Leg { fwd: 0.0, out: 0.15, knee: 0.1, ankle: 0.0 }];
    p
}

/// Up on the feet in a deep squat, leaning forward with the hands reaching down.
fn squat() -> Pose {
    let mut p = druid::base();
    p.pelvis.x = 0.15;
    p.torso.x = 0.75;
    p.head.x = -0.35;
    p.arm = [arm(0.7, 0.2, 0.3), arm(0.7, 0.2, 0.3)];
    let l = Leg { fwd: 1.45, out: 0.12, knee: 2.5, ankle: 0.0 };
    p.leg = [l, l];
    ground(p)
}

/// Hit hard: rocked back on the heels, arms flung out.
fn staggered() -> Pose {
    let mut p = druid::base();
    p.torso.x = -0.22;
    p.head.x = -0.25;
    p.arm = [arm(0.35, 0.8, 0.3), arm(0.2, 0.9, 0.3)];
    let l = Leg { fwd: 0.3, out: 0.08, knee: 0.55, ankle: 0.0 };
    p.leg = [l, Leg { fwd: -0.1, knee: 0.3, ..l }];
    ground(p)
}

/// The knees give way: down on both knees, the head and chest dropping, the arms hanging.
fn kneeling() -> Pose {
    let mut p = druid::base();
    p.torso.x = 0.45;
    p.head.x = 0.45;
    p.arm = [arm(0.45, 0.25, 0.4), arm(0.3, 0.3, 0.4)];
    let l = Leg { fwd: 0.05, out: 0.1, knee: 1.55, ankle: 0.0 };
    p.leg = [l, l];
    ground(p)
}

/// Toppling over backwards from the knees, the arms thrown wide.
fn toppling() -> Pose {
    let k = kneeling();
    let mut p = k;
    p.pelvis.x = -0.75;
    p.torso.x = 0.05;
    p.head.x = -0.3;
    p.arm = [arm(0.2, 1.0, 0.2), arm(0.1, 1.1, 0.2)];
    let l = Leg { fwd: 0.55, out: 0.12, knee: 1.7, ankle: 0.0 };
    p.leg = [l, l];
    p.hip.y = k.hip.y + (lying().hip.y - k.hip.y) * 0.55;
    p
}

/// The pose a fraction `u` of the way from standing (0) to lying (1) as the hero is struck down: a stagger, the knees
/// buckling, a topple backwards, and a bounce as the shoulders hit the ground.
pub fn fall_pose(u: f32) -> Pose {
    let (stand, stag, kneel, top, lie) = (druid::base(), staggered(), kneeling(), toppling(), lying());
    let u = u.clamp(0.0, 1.0);
    let seg = |a: &Pose, b: &Pose, from: f32, to: f32| a.lerp(b, smooth((u - from) / (to - from)));
    if u < 0.18 {
        seg(&stand, &stag, 0.0, 0.18)
    } else if u < 0.45 {
        seg(&stag, &kneel, 0.18, 0.45)
    } else if u < 0.75 {
        seg(&kneel, &top, 0.45, 0.75)
    } else if u < 0.93 {
        seg(&top, &lie, 0.75, 0.93)
    } else {
        // a small settle: the chest rises a little as the body comes to rest
        let mut p = lie;
        p.hip.y += 1.2 * (std::f32::consts::PI * (u - 0.93) / 0.07).sin();
        p
    }
}

/// The pose a fraction `u` of the way from lying (0) to standing (1).
pub fn rise_pose(u: f32) -> Pose {
    let (lie, sit, sq, stand) = (lying(), sitting(), squat(), druid::base());
    let u = u.clamp(0.0, 1.0);
    if u < 0.12 {
        lie
    } else if u < 0.42 {
        lie.lerp(&sit, smooth((u - 0.12) / 0.3))
    } else if u < 0.72 {
        // the pelvis swings up over the feet: the hips follow the feet to the ground as they go
        let k = smooth((u - 0.42) / 0.3);
        let mut p = sit.lerp(&sq, k);
        p.hip.y = sit.hip.y + (sq.hip.y - sit.hip.y) * k - 8.0 * (std::f32::consts::PI * k).sin();
        p
    } else {
        sq.lerp(&stand, smooth((u - 0.72) / 0.28))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `BN_RISE=/tmp/r.ppm cargo test --release dump_rise` writes the get-up sequence, from the side and the front.
    #[test]
    fn dump_rise() {
        let Ok(path) = std::env::var("BN_RISE") else { return };
        let n = 10;
        let (w, h) = (200, 150);
        let mut out = vec![[88u8, 140, 86]; (w * h * n * 2) as usize];
        for (row, yaw) in [0.0f32, 1.4].iter().enumerate() {
            for i in 0..n {
                let p = fall_pose(i as f32 / (n - 1) as f32);
                let rgba = crate::characters::render_for_test(0, &p, *yaw, 0.9, w, h, 100.0, 120.0);
                for y in 0..h {
                    for x in 0..w {
                        let k = ((y * w + x) * 4) as usize;
                        if rgba[k + 3] > 0 {
                            out[((row as i32 * h + y) * w * n + i * w + x) as usize] =
                                [rgba[k], rgba[k + 1], rgba[k + 2]];
                        }
                    }
                }
            }
        }
        let mut bytes = format!("P6\n{} {}\n255\n", w * n, h * 2).into_bytes();
        for p in out {
            bytes.extend_from_slice(&p);
        }
        std::fs::write(path, bytes).unwrap();
    }
}
