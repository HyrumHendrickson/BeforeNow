//! The marble figures of the Marble Dominion's statues.
//!
//! A statue is built like a hero: solid parts (ellipsoids, tapered capsules, rounded boxes) on a skeleton, rendered by
//! `rig.rs` from the same light, so it has the same volume, carved face and fine forms. But it is its own body, not a
//! hero in white: idealised proportions with a smaller head, bare carved hair, a blank noble face, no weapon or kit, and
//! the costume of a statue: a toga, a cuirass with leather straps, a long robe with wings, a philosopher's cloak.

use super::*;
use crate::art::Part;
use crate::rig::{Arm, Bone, LEG_K, Leg, Pose, Prim, render, v3};

/// Model units to art pixels: a figure about 64 pixels tall.
const K: f32 = 0.82;

type V = (f32, f32, f32);

fn ell(b: Bone, c: V, r: V, p: Part) -> Prim {
    Prim::ell(b, v3(c.0, c.1, c.2), v3(r.0, r.1, r.2), p)
}

fn cone(b: Bone, a: V, e: V, ra: f32, rb: f32, p: Part) -> Prim {
    Prim::cone(b, v3(a.0, a.1, a.2), v3(e.0, e.1, e.2), ra, rb, p)
}

fn blk(b: Bone, c: V, h: V, round: f32, p: Part) -> Prim {
    Prim::block(b, v3(c.0, c.1, c.2), v3(h.0, h.1, h.2), round, p)
}

fn both(v: &mut Vec<Prim>, f: impl Fn(f32) -> Vec<Prim>) {
    v.extend(f(1.0));
    v.extend(f(-1.0));
}

/// What a statue wears and carries.
#[derive(Clone, Copy)]
pub enum Dress {
    /// A togate senator with a scroll.
    Toga,
    /// A cuirassed emperor in address.
    Cuirass,
    /// A winged Victory in a long chiton, holding up a wreath.
    Victory,
    /// A bearded orator in a himation.
    Himation,
}

/// The bare body: pelvis, torso, a calm face with carved hair, and arms and legs.
fn body(v: &mut Vec<Prim>, bearded: bool) {
    use Bone::*;
    v.push(ell(Pelvis, (0.0, 0.5, 0.0), (8.8, 6.0, 5.8), Part::Skin));
    v.push(ell(Torso, (0.0, 9.5, 0.0), (10.0, 10.4, 6.2), Part::Skin));
    v.push(ell(Torso, (0.0, 15.5, 0.0), (11.0, 3.6, 5.8), Part::Skin));
    v.push(cone(Torso, (0.0, 18.0, 0.0), (0.0, 24.0, 0.2), 3.2, 2.8, Part::Skin));
    // head: skull, jaw, brow, nose, lips, ears, and the carved pupils
    v.push(ell(Head, (0.0, 7.0, 0.3), (5.5, 6.6, 5.9), Part::Skin));
    v.push(ell(Head, (0.0, 3.4, 1.3), (4.3, 3.4, 4.4), Part::Skin));
    v.push(ell(Head, (0.0, 8.8, 4.6), (4.4, 0.9, 1.5), Part::Skin));
    v.push(ell(Head, (0.0, 6.0, 5.9), (0.9, 1.7, 1.4), Part::Skin));
    v.push(ell(Head, (0.0, 3.5, 5.0), (1.8, 0.5, 0.8), Part::Lip));
    for s in [1.0, -1.0] {
        v.push(ell(Head, (5.4 * s, 6.5, 0.0), (0.9, 1.9, 1.3), Part::Skin));
        v.push(ell(Head, (2.3 * s, 7.4, 4.9), (1.3, 1.0, 0.7), Part::Eye).flat(0));
    }
    // carved hair: a cap and a fringe of curls
    v.push(ell(Head, (0.0, 8.0, -0.8), (6.0, 6.7, 6.3), Part::Hair).clip(v3(0.0, 10.6, 1.8), v3(0.0, -0.6, 0.8)));
    for k in 0..9 {
        let a = k as f32 / 8.0 * std::f32::consts::PI;
        v.push(ell(
            Head,
            (a.cos() * 5.4, 11.6 - (k % 2) as f32 * 0.7, 3.2 + a.sin() * 1.6),
            (1.9, 1.7, 1.7),
            Part::Hair,
        ));
    }
    if bearded {
        v.push(ell(Head, (0.0, 1.0, 3.2), (4.2, 4.4, 3.6), Part::Hair).clip(v3(0.0, 4.2, 0.0), v3(0.0, 1.0, 0.2)));
        v.push(ell(Head, (0.0, 4.4, 5.2), (2.6, 0.9, 1.0), Part::Hair));
    }
    both(v, |s| {
        let (ua, fa, ha) = (Bone::pick(s, UArmL, UArmR), Bone::pick(s, FArmL, FArmR), Bone::pick(s, HandL, HandR));
        let (th, sh, ft) = (Bone::pick(s, ThighL, ThighR), Bone::pick(s, ShinL, ShinR), Bone::pick(s, FootL, FootR));
        vec![
            ell(ua, (0.0, 0.0, 0.0), (4.4, 4.4, 4.4), Part::Skin),
            cone(ua, (0.0, 0.0, 0.0), (0.0, -14.0, 0.0), 3.7, 3.0, Part::Skin),
            ell(fa, (0.0, 0.0, 0.0), (3.1, 3.1, 3.1), Part::Skin),
            cone(fa, (0.0, 0.0, 0.0), (0.0, -12.5, 0.0), 3.0, 2.3, Part::Skin),
            ell(ha, (0.0, -1.6, 0.3), (2.4, 3.2, 2.2), Part::Skin),
            ell(th, (0.0, 0.0, 0.0), (5.4, 5.4, 5.4), Part::Skin),
            cone(th, (0.0, 0.0, 0.0), (0.0, -19.0, 0.0), 5.2, 4.2, Part::Skin).squash_y(LEG_K),
            ell(sh, (0.0, 0.0, 0.0), (4.2, 4.2, 4.2), Part::Skin),
            cone(sh, (0.0, 0.0, 0.0), (0.0, -16.5, 0.0), 4.2, 2.9, Part::Skin).squash_y(LEG_K),
            blk(ft, (0.0, -2.6, 2.4), (3.0, 2.5, 6.0), 1.5, Part::Skin),
        ]
    });
}

/// The ridges of a hanging garment: narrow vertical rolls of cloth down the front of a skirt.
fn folds(v: &mut Vec<Prim>, y0: f32, y1: f32, half: f32, n: i32, radius: f32, p: Part) {
    for k in 0..n {
        let x = -half + 2.0 * half * (k as f32 + 0.5) / n as f32;
        // on the surface of the skirt, so each roll stands proud of it
        let z = (radius * radius - x * x).max(9.0).sqrt() * 0.92;
        let lean = (k % 3) as f32 - 1.0;
        v.push(cone(Bone::Pelvis, (x, y0, z), (x + lean * 0.8, y1, z + 0.7), 1.9, 2.4, p));
    }
}

fn parts(d: Dress) -> Vec<Prim> {
    use Bone::*;
    let mut v = Vec::new();
    body(&mut v, matches!(d, Dress::Himation));
    match d {
        Dress::Toga => {
            // the toga: a long skirt of folds, a wrapped torso, a sash across the chest and the left arm held in cloth
            v.push(cone(Pelvis, (0.0, 3.0, 0.0), (0.0, -23.0, 0.0), 10.6, 11.8, Part::Over));
            folds(&mut v, 0.0, -22.0, 9.0, 7, 11.4, Part::Cape);
            v.push(
                ell(Torso, (0.0, 8.5, 0.0), (11.4, 11.6, 7.4), Part::Over).clip(v3(0.0, 16.0, 0.0), v3(0.0, 1.0, 0.0)),
            );
            v.push(ell(Torso, (1.0, 10.0, 6.0), (3.4, 12.0, 2.6), Part::Cape).rot(v3(0.0, 0.0, 0.55)));
            v.push(ell(Torso, (9.4, 14.0, 1.0), (5.6, 3.6, 5.8), Part::Over));
            v.push(ell(UArmL, (0.0, -5.0, 0.0), (5.4, 8.4, 5.4), Part::Over));
            v.push(cone(UArmL, (0.0, 0.0, 0.0), (0.0, -13.0, 0.0), 5.2, 4.6, Part::Cape));
            v.push(cone(FArmL, (0.0, 0.0, 0.0), (0.0, -11.0, 0.0), 4.2, 3.6, Part::Over));
            // the scroll, held in the right hand
            v.push(cone(HandR, (-4.4, -2.0, 1.6), (4.4, -2.0, 1.6), 1.5, 1.5, Part::Bone));
        }
        Dress::Cuirass => {
            // the breastplate with its muscled relief, the shoulder straps, the skirt of leather strips and the greaves
            v.push(
                ell(Torso, (0.0, 10.4, 0.4), (11.3, 9.6, 6.9), Part::Metal).clip(v3(0.0, 1.0, 0.0), v3(0.0, -1.0, 0.0)),
            );
            for s in [1.0f32, -1.0] {
                v.push(ell(Torso, (4.3 * s, 13.4, 6.4), (4.1, 3.3, 2.0), Part::Metal));
                v.push(ell(Torso, (3.0 * s, 6.0, 6.8), (2.4, 2.6, 1.4), Part::Metal));
                v.push(ell(Torso, (10.4 * s, 16.4, 0.0), (5.0, 3.6, 5.2), Part::Metal));
            }
            v.push(ell(Torso, (0.0, 1.6, 0.0), (11.4, 1.6, 7.2), Part::Gold));
            v.push(ell(Pelvis, (0.0, -1.0, 0.0), (10.0, 5.0, 7.4), Part::Leather));
            for k in 0..11 {
                let a = (k as f32 / 10.0 - 0.5) * 2.5;
                let (x, z) = (a.sin() * 10.2, a.cos() * 7.4);
                v.push(cone(Pelvis, (x, 1.0, z), (x * 1.05, -8.0, z * 1.05), 1.8, 1.6, Part::Leather));
            }
            both(&mut v, |s| {
                let (ua, sh) = (Bone::pick(s, UArmL, UArmR), Bone::pick(s, ShinL, ShinR));
                let mut o = vec![cone(sh, (0.0, -1.0, 0.8), (0.0, -14.0, 0.8), 3.9, 3.0, Part::Metal)];
                for k in 0..4 {
                    o.push(cone(
                        ua,
                        (0.0, -1.0 - k as f32 * 2.6, 0.0),
                        (0.0, -3.0 - k as f32 * 2.6, 0.0),
                        5.0,
                        4.8,
                        Part::Leather,
                    ));
                }
                o
            });
            // the cloak: over the left shoulder and down behind, and a wreath of laurel
            v.push(ell(Torso, (0.0, 7.0, -6.8), (12.4, 15.0, 3.0), Part::Cape));
            v.push(ell(Torso, (11.0, 15.8, -0.5), (5.0, 4.2, 6.2), Part::Cape));
            v.push(cone(UArmL, (0.0, -1.0, -4.0), (0.0, -20.0, -4.6), 4.2, 5.8, Part::Cape));
            for k in 0..12 {
                let a = k as f32 / 12.0 * std::f32::consts::TAU;
                v.push(ell(Head, (a.cos() * 6.0, 10.0, a.sin() * 6.3 - 0.4), (1.7, 1.0, 1.7), Part::Leaf));
            }
        }
        Dress::Victory => {
            // a long chiton blown against the legs, gathered under the breast, and wings spread behind
            v.push(cone(Pelvis, (0.0, 4.0, 0.0), (0.0, -23.0, 0.0), 9.2, 12.4, Part::White));
            folds(&mut v, 0.0, -22.0, 8.5, 7, 11.0, Part::Over);
            v.push(
                ell(Torso, (0.0, 9.5, 0.0), (10.6, 10.6, 6.6), Part::White).clip(v3(0.0, 16.5, 0.0), v3(0.0, 1.0, 0.0)),
            );
            v.push(ell(Torso, (0.0, 12.4, 0.3), (10.8, 1.2, 7.0), Part::Gold));
            for s in [1.0f32, -1.0] {
                for k in 0..6 {
                    let kf = k as f32;
                    v.push(cone(
                        Torso,
                        (s * 4.0, 15.0 - kf * 0.8, -5.0),
                        (s * (22.0 - kf * 1.1), 33.0 - kf * 5.2, -9.0 - kf * 0.3),
                        2.9,
                        1.5,
                        Part::White,
                    ));
                }
            }
            // the wreath, held high in the right hand
            for k in 0..14 {
                let a = k as f32 / 14.0 * std::f32::consts::TAU;
                v.push(ell(HandR, (a.cos() * 5.4, -9.0 + a.sin() * 5.4, 0.0), (1.7, 1.7, 1.2), Part::Leaf));
            }
        }
        Dress::Himation => {
            // a long chiton under a himation drawn over the left shoulder, the right shoulder and arm bare
            v.push(cone(Pelvis, (0.0, 4.0, 0.0), (0.0, -23.0, 0.0), 9.6, 11.0, Part::Over));
            folds(&mut v, 0.0, -22.0, 8.5, 6, 10.0, Part::Cape);
            v.push(
                ell(Torso, (-2.0, 8.0, 0.4), (10.6, 10.0, 7.0), Part::Cape).clip(v3(-1.0, 0.0, 0.0), v3(1.0, 0.3, 0.2)),
            );
            v.push(ell(Torso, (4.0, 9.0, 6.0), (4.0, 12.0, 2.2), Part::Cape).rot(v3(0.0, 0.0, -0.5)));
            v.push(ell(Torso, (-10.4, 15.0, 0.0), (5.6, 4.4, 5.8), Part::Cape));
            v.push(cone(UArmL, (0.0, 0.0, 0.0), (0.0, -13.0, 0.0), 5.0, 4.4, Part::Cape));
            v.push(cone(FArmL, (0.0, 0.0, 0.0), (0.0, -11.5, 0.0), 4.0, 3.4, Part::Cape));
            // a scroll in the lowered hand
            v.push(cone(HandR, (-4.4, -2.0, 1.6), (4.4, -2.0, 1.6), 1.5, 1.5, Part::Bone));
        }
    }
    // pixel-art proportions: the head a little larger and the hands too
    for p in &mut v {
        match p.bone {
            Bone::Head => *p = p.scaled(1.18),
            Bone::HandL | Bone::HandR if p.part == Part::Skin => *p = p.scaled(1.15),
            _ => {}
        }
    }
    v
}

fn arm(fwd: f32, out: f32, elbow: f32) -> Arm {
    Arm { fwd, out, twist: 0.0, elbow }
}

fn pose(d: Dress) -> Pose {
    // weight on the right leg, the left knee relaxed, hips and shoulders tilted against each other
    let arms = match d {
        Dress::Toga => [arm(0.5, 0.0, 1.5), arm(1.15, 0.2, 1.0)],
        Dress::Cuirass => [arm(0.3, 0.3, 0.5), arm(2.3, 0.5, 0.4)],
        Dress::Victory => [arm(0.2, 0.5, 0.2), arm(2.5, 0.25, 0.1)],
        Dress::Himation => [arm(0.5, 0.0, 1.6), arm(0.7, 0.1, 0.5)],
    };
    let p = Pose {
        leg: [Leg { fwd: 0.14, out: 0.05, knee: 0.3, ankle: 0.0 }, Leg::default()],
        pelvis: v3(0.0, 0.0, 0.07),
        torso: v3(0.0, 0.0, -0.06),
        head: v3(0.0, 0.18, 0.0),
        arm: arms,
        ..Default::default()
    };
    crate::anim::ground(p)
}

/// Paint a statue of kind `d` into `cv`, its feet at (`cx`, `feet_y`), in the marble ramp `pal`.
pub fn marble_figure(cv: &mut Cv, cx: i32, feet_y: i32, d: Dress, yaw: f32, pal: &Pal) {
    let (w, h, ox, oy) = (96, 100, 48, 95);
    let canvas = render(&parts(d), &pose(d), yaw, K, w, h, ox as f32, oy as f32);
    for y in 0..h {
        for x in 0..w {
            let Some(px) = canvas.get(x, y) else { continue };
            let t = match px.tone {
                0 => 1,
                1 => 3,
                2 => 4,
                _ => 5,
            };
            let c = match px.part {
                Part::Outline => pal[1],
                Part::Eye => pal[1],
                Part::Lip => pal[2],
                Part::Hair | Part::Leaf | Part::Leather | Part::Wood | Part::Bone => pal[(t - 1).max(1)],
                _ => pal[t],
            };
            cv.set(cx - ox + x, feet_y - oy + y, c);
        }
    }
}
