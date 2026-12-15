//! The dance of the Long Cloud Isles (a haka): a wide stance, stamping feet, slapping hands and a hard stare. Also the
//! kneeling of the crowning, since both are poses held for a while rather than a walk.

use crate::druid;
use crate::rig::{Arm, Pose};

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The dance at time `t` seconds: two beats a second; on each the dancer stamps one foot and slaps a thigh, then the
/// chest, and the head snaps up.
pub fn pose(t: f32) -> Pose {
    let mut p = druid::base();
    let beat = t * 2.4;
    let phase = beat.fract();
    let step = (beat as i32) % 2 == 0;
    let hit = (-(phase * 6.0)).exp();
    // a deep wide stance, bobbing with the beat, one knee driving up on each stamp
    for (i, l) in p.leg.iter_mut().enumerate() {
        let lead = (i == 0) == step;
        l.out = 0.38;
        l.knee = 0.8 + if lead { 0.7 * (1.0 - phase) } else { 0.0 };
        l.fwd = if lead { 0.35 * (1.0 - phase) } else { -0.1 };
    }
    let slap = (beat as i32) % 4 < 2;
    // the arms: hands slapping the thighs on the first two beats, the chest on the next two
    let (fwd, out, elbow) = if slap { (0.35, 0.5, 0.5) } else { (0.9, 0.3, 1.9) };
    p.arm[0] = Arm { fwd: fwd + 0.5 * hit, out, twist: 0.0, elbow: elbow + 0.4 * hit, grip: 0.0 };
    p.arm[1] = Arm { fwd: fwd + 0.5 * hit, out, twist: 0.0, elbow: elbow + 0.4 * hit, grip: 0.0 };
    p.torso.x = 0.18 - 0.1 * hit;
    p.head.x = -0.2 * (1.0 - hit);
    p.hip.y -= 3.0 + 2.0 * (1.0 - hit);
    p.bare = true;
    crate::anim::ground(p)
}

/// Kneeling on one knee with the head bowed, `k` from 0 (standing) to 1 (kneeling).
pub fn kneel(k: f32) -> Pose {
    let k = smooth(k);
    let mut p = druid::base();
    p.leg[0].fwd = 1.15 * k;
    p.leg[0].knee = 1.25 * k;
    p.leg[1].fwd = -0.35 * k;
    p.leg[1].knee = 2.4 * k;
    p.leg[0].out = 0.06;
    p.torso.x = 0.1 * k;
    p.head.x = 0.5 * k;
    p.arm[0] = Arm { fwd: 0.1 + 0.8 * k, out: 0.16, twist: 0.0, elbow: 0.35 + 0.5 * k, grip: 0.0 };
    p.arm[1] = Arm { fwd: 0.1 + 0.6 * k, out: 0.16, twist: 0.0, elbow: 0.35 + 0.6 * k, grip: 0.0 };
    p.bare = true;
    crate::anim::ground(p)
}

/// Merlin lifting the crown in both hands, `k` from 0 (hands down) to 1 (raised above his head).
pub fn raise(k: f32) -> Pose {
    let k = smooth(k);
    let mut p = druid::base();
    p.arm[0] = Arm { fwd: 0.12 + 1.5 * k, out: 0.16 + 0.1 * k, twist: 0.0, elbow: 0.35 + 0.6 * k, grip: 0.0 };
    p.arm[1] = Arm { fwd: 0.12 + 1.5 * k, out: 0.16 + 0.1 * k, twist: 0.0, elbow: 0.35 + 0.6 * k, grip: 0.0 };
    p.torso.x = -0.06 * k;
    p.bare = true;
    crate::anim::ground(p)
}
