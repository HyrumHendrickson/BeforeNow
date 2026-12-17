//! The five heroes and their weapons, described as solid parts on the skeleton (see `rig`).
//!
//! The heroes belong to five fictional realms, each loosely drawing on a different ancient look:
//! a horned northern raider, a legionary, a sun-priest warrior, a forest druid and a hoplite.

use crate::art::Part;
use crate::characters::Kit;
use crate::combat::Weapon;
use crate::rig::{Bone, Prim, v3};
use std::f32::consts::PI;

mod teachers;
use teachers::*;

mod folk;
use folk::*;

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

/// Build the same parts for the left (+1) and right (-1) sides.
fn sym(v: &mut Vec<Prim>, f: impl Fn(f32) -> Vec<Prim>) {
    v.extend(f(1.0));
    v.extend(f(-1.0));
}

/// Materials for the parts every hero shares.
struct Look {
    torso: Part,
    pelvis: Part,
    sleeve: Part,
    fore: Part,
    thigh: Part,
    shin: Part,
    boot: Part,
}

/// Pelvis, torso, head, arms and legs.
fn body(v: &mut Vec<Prim>, l: &Look) {
    use Bone::*;
    v.push(ell(Pelvis, (0.0, 0.5, 0.0), (9.4, 6.2, 6.4), l.pelvis));
    v.push(ell(Torso, (0.0, 9.5, 0.0), (11.2, 10.8, 6.8), l.torso));
    v.push(cone(Torso, (0.0, 18.0, 0.0), (0.0, 24.0, 0.0), 3.4, 3.1, Part::Skin));

    // head: skull, jaw, nose, ears, eyes, mouth
    v.push(ell(Head, (0.0, 7.0, 0.3), (5.9, 7.0, 6.3), Part::Skin));
    v.push(ell(Head, (0.0, 3.4, 1.3), (4.7, 3.6, 4.8), Part::Skin));
    v.push(ell(Head, (0.0, 6.0, 6.3), (1.0, 1.6, 1.5), Part::Skin));
    v.push(ell(Head, (0.0, 3.6, 5.5), (1.9, 0.6, 0.8), Part::Lip));
    for s in [1.0, -1.0] {
        v.push(ell(Head, (5.8 * s, 6.5, 0.0), (1.0, 2.0, 1.4), Part::Skin));
        v.push(ell(Head, (2.5 * s, 7.4, 5.3), (1.5, 1.5, 1.0), Part::Eye).flat(0));
    }

    sym(v, |s| {
        let ua = Bone::pick(s, UArmL, UArmR);
        let fa = Bone::pick(s, FArmL, FArmR);
        let ha = Bone::pick(s, HandL, HandR);
        let th = Bone::pick(s, ThighL, ThighR);
        let sh = Bone::pick(s, ShinL, ShinR);
        let ft = Bone::pick(s, FootL, FootR);
        vec![
            ell(ua, (0.0, 0.0, 0.0), (4.7, 4.7, 4.7), l.sleeve),
            cone(ua, (0.0, 0.0, 0.0), (0.0, -14.0, 0.0), 3.9, 3.3, l.sleeve),
            ell(fa, (0.0, 0.0, 0.0), (3.3, 3.3, 3.3), l.sleeve),
            cone(fa, (0.0, 0.0, 0.0), (0.0, -12.5, 0.0), 3.3, 2.7, l.fore),
            ell(ha, (0.0, -1.6, 0.3), (2.8, 3.3, 2.7), Part::Skin),
            ell(th, (0.0, 0.0, 0.0), (5.6, 5.6, 5.6), l.thigh),
            cone(th, (0.0, 0.0, 0.0), (0.0, -19.0, 0.0), 5.4, 4.4, l.thigh),
            ell(sh, (0.0, 0.0, 0.0), (4.5, 4.5, 4.5), l.thigh),
            cone(sh, (0.0, 0.0, 0.0), (0.0, -16.5, 0.0), 4.4, 3.3, l.shin),
            cone(sh, (0.0, -8.0, 0.0), (0.0, -16.5, 0.0), 4.2, 3.8, l.boot),
            blk(ft, (0.0, -2.6, 2.4), (3.3, 2.7, 6.2), 1.6, l.boot),
        ]
    });
}

/// Hair that covers the top and back of the head but leaves the face clear.
fn hair_cap(part: Part, grow: f32) -> Prim {
    ell(Bone::Head, (0.0, 8.0, -0.8), (6.3 + grow, 6.9 + grow, 6.6 + grow), part)
        .clip(v3(0.0, 10.4, 2.0), v3(0.0, -0.6, 0.8))
}

pub fn hero_parts(kit: Kit) -> Vec<Prim> {
    let mut v = Vec::new();
    match kit {
        Kit::Seafarer => seafarer(&mut v),
        Kit::Legionary => legionary(&mut v),
        Kit::Pharaoh => pharaoh(&mut v),
        Kit::Druid => druid(&mut v),
        Kit::Hoplite => hoplite(&mut v),
        Kit::King => king(&mut v, false),
        Kit::Crowned => king(&mut v, true),
        Kit::Shaman => shaman(&mut v),
        Kit::Raider => raider(&mut v),
        Kit::Elder => elder(&mut v),
        Kit::Sage => sage(&mut v),
        Kit::Horseman => horseman(&mut v),
        Kit::Thinker => thinker(&mut v),
        Kit::Youth => youth(&mut v),
        Kit::Jaguar => jaguar(&mut v, false),
        Kit::Tyrant => jaguar(&mut v, true),
        Kit::Senator => senator(&mut v),
        Kit::Sensei => sensei(&mut v),
        Kit::Monk => monk(&mut v),
        Kit::Priest => priest(&mut v),
        Kit::Chief => chief(&mut v),
        Kit::Wizard => wizard(&mut v),
        Kit::Guard => horseman(&mut v),
        Kit::Warlord => {
            horseman(&mut v);
            // a broad gold collar, and spikes on the cap
            v.push(ell(Bone::Torso, (0.0, 15.5, 5.0), (7.6, 1.6, 2.4), Part::Gold));
            for k in 0..5 {
                let x = -3.2 + k as f32 * 1.6;
                v.push(cone(Bone::Head, (x, 17.6, 0.0), (x, 20.0, 0.0), 0.8, 0.3, Part::Gold));
            }
        }
    }
    // Pixel-art proportions: a larger head and hands read better at this size.
    for p in &mut v {
        match p.bone {
            Bone::Head => *p = p.scaled(1.42),
            Bone::ThighL | Bone::ThighR | Bone::ShinL | Bone::ShinR => *p = p.squash_y(crate::rig::LEG_K),
            Bone::HandL | Bone::HandR if p.part == Part::Skin => *p = p.scaled(1.25),
            _ => {}
        }
    }
    v
}

/// Parts of a weapon in the right hand's space: the grip is at the origin and the weapon extends along -y.
pub fn weapon_parts(w: Weapon) -> Vec<Prim> {
    use Bone::Weapon as H;
    let mut v = Vec::new();
    match w {
        Weapon::Axe => {
            v.push(cone(H, (0.0, 8.0, 0.0), (0.0, -34.0, 0.0), 1.8, 1.7, Part::Wood));
            v.push(ell(H, (0.0, 8.6, 0.0), (1.9, 1.9, 1.9), Part::Metal));
            v.push(cone(H, (0.0, -29.0, 0.0), (0.0, -36.0, 0.0), 1.9, 1.9, Part::Metal));
            // broad bearded blade, edge towards +x
            v.push(ell(H, (4.6, -31.8, 0.0), (5.6, 6.4, 0.9), Part::Metal));
            v.push(ell(H, (6.4, -36.0, 0.0), (3.4, 3.2, 0.8), Part::Metal));
            v.push(cone(H, (0.0, -31.0, 0.0), (-4.4, -31.0, 0.0), 1.5, 0.7, Part::Metal));
            v.push(ell(H, (0.0, -14.0, 0.0), (1.6, 0.8, 1.6), Part::Leather));
        }
        Weapon::Gladius => {
            v.push(cone(H, (0.0, 3.0, 0.0), (0.0, -3.5, 0.0), 1.3, 1.3, Part::Leather));
            v.push(ell(H, (0.0, 4.4, 0.0), (1.9, 1.9, 1.9), Part::Gold));
            v.push(blk(H, (0.0, -5.0, 0.0), (4.4, 0.9, 1.4), 0.5, Part::Gold));
            v.push(ell(H, (0.0, -19.0, 0.0), (3.4, 14.5, 1.2), Part::Metal));
            v.push(cone(H, (0.0, -26.0, 0.0), (0.0, -33.0, 0.0), 1.6, 0.5, Part::Metal));
        }
        Weapon::Longsword => {
            // a long straight blade with a gold cross-guard, a leather grip and a round pommel
            v.push(cone(H, (0.0, 3.4, 0.0), (0.0, -3.5, 0.0), 1.3, 1.3, Part::Leather));
            v.push(ell(H, (0.0, 4.8, 0.0), (2.0, 2.0, 2.0), Part::Gold));
            v.push(blk(H, (0.0, -4.6, 0.0), (5.4, 0.9, 1.5), 0.5, Part::Gold));
            v.push(ell(H, (0.0, -22.0, 0.0), (2.6, 17.0, 1.0), Part::Metal));
            v.push(cone(H, (0.0, -34.0, 0.0), (0.0, -42.0, 0.0), 2.3, 0.5, Part::Metal));
        }
        Weapon::Khopesh => {
            v.push(cone(H, (0.0, 3.0, 0.0), (0.0, -3.5, 0.0), 1.3, 1.3, Part::Leather));
            v.push(ell(H, (0.0, 4.4, 0.0), (1.9, 1.9, 1.9), Part::Gold));
            v.push(blk(H, (0.0, -5.0, 0.0), (3.6, 0.8, 1.3), 0.5, Part::Gold));
            let pts =
                [(0.0, -5.5), (0.0, -16.0), (0.8, -24.0), (3.4, -30.0), (8.0, -33.2), (13.0, -32.6), (16.6, -28.4)];
            for (i, w) in pts.windows(2).enumerate() {
                let t = 2.3 - i as f32 * 0.2;
                v.push(cone(H, (w[0].0, w[0].1, 0.0), (w[1].0, w[1].1, 0.0), t, t - 0.2, Part::Metal));
            }
        }
        Weapon::Staff => {
            // gripped about 3/8 of the way down from the head, so the long butt trails behind the hand
            let s = 30.0;
            v.push(cone(H, (0.0, 40.0 + s, 0.0), (0.0, -64.0 + s, 0.0), 1.9, 1.8, Part::Wood));
            v.push(ell(H, (0.0, 0.0, 0.0), (2.0, 4.0, 2.0), Part::Leather));
            // crescent that cups a green orb
            let n = 7;
            for i in 0..n {
                let a0 = PI * i as f32 / n as f32;
                let a1 = PI * (i + 1) as f32 / n as f32;
                let p = |a: f32| (7.0 * a.cos(), -65.0 + s - 7.0 * a.sin() * 0.9, 0.0);
                v.push(cone(H, p(a0), p(a1), 1.9, 1.9, Part::Wood));
            }
            v.push(ell(H, (0.0, -68.5 + s, 0.0), (3.0, 3.0, 3.0), Part::Leaf));
            v.push(ell(H, (-0.8, -69.4 + s, 1.8), (0.9, 0.9, 0.9), Part::White).flat(3));
            v.push(ell(H, (0.0, -64.0 + s, 0.0), (2.0, 1.5, 2.0), Part::Gold));
        }
        Weapon::Club => {
            // a knotted length of oak: a wrapped grip, a shaft that thickens to a heavy head with knots and stubs
            v.push(cone(H, (0.0, 8.0, 0.0), (0.0, -14.0, 0.0), 1.7, 1.9, Part::Wood));
            v.push(cone(H, (0.0, -12.0, 0.0), (0.0, -33.0, 0.0), 1.8, 4.6, Part::Wood));
            v.push(ell(H, (0.0, -34.0, 0.0), (5.0, 4.6, 5.0), Part::Wood));
            v.push(ell(H, (2.6, -28.0, 1.8), (1.5, 1.4, 1.4), Part::Wood));
            v.push(ell(H, (-2.4, -31.0, -1.6), (1.4, 1.3, 1.3), Part::Wood));
            v.push(ell(H, (0.4, -24.0, 2.6), (1.2, 1.2, 1.2), Part::Wood));
            // a worn leather grip and a thong at the pommel
            v.push(ell(H, (0.0, -2.0, 0.0), (2.1, 4.2, 2.1), Part::Leather));
            v.push(ell(H, (0.0, 8.6, 0.0), (2.0, 1.2, 2.0), Part::Leather));
            // iron studs in the head
            v.push(ell(H, (3.3, -34.0, 0.6), (0.8, 0.8, 0.8), Part::Metal));
            v.push(ell(H, (-1.0, -36.6, 2.4), (0.8, 0.8, 0.8), Part::Metal));
        }
        Weapon::Bow => {
            // a self bow of ash: two limbs curving away from the grip, a string and a wrapped handle; the grip is the
            // origin, the limbs run along the weapon's axis and bulge along z
            let n = 8;
            let pt = |i: i32, side: f32| {
                let a = i as f32 / n as f32;
                (0.0, side * 27.0 * a, 7.0 * (1.0 - a * a) * 0.0 + 6.0 * a * a)
            };
            for side in [1.0f32, -1.0] {
                for i in 0..n {
                    let (p, q) = (pt(i, side), pt(i + 1, side));
                    let t = 2.0 - 1.1 * (i as f32 / n as f32);
                    v.push(cone(H, (p.0, -p.1, p.2), (q.0, -q.1, q.2), t, t - 0.15, Part::Wood));
                }
                let e = pt(n, side);
                v.push(ell(H, (e.0, -e.1, e.2), (1.0, 1.0, 1.0), Part::Bone));
            }
            // the string, drawn from tip to tip
            let (a, b) = (pt(n, 1.0), pt(n, -1.0));
            v.push(cone(H, (a.0, -a.1, a.2), (b.0, -b.1, b.2), 0.35, 0.35, Part::White));
            v.push(ell(H, (0.0, 0.0, 0.0), (2.1, 4.2, 2.1), Part::Leather));
        }
        Weapon::Spear => {
            // gripped halfway between the middle of the shaft and the point's half way mark, near the balance point
            let s = 46.0;
            v.push(cone(H, (0.0, 40.0 + s, 0.0), (0.0, -78.0 + s, 0.0), 1.8, 1.7, Part::Wood));
            v.push(cone(H, (0.0, 42.0 + s, 0.0), (0.0, 39.0 + s, 0.0), 1.9, 2.2, Part::Metal));
            v.push(ell(H, (0.0, 0.0, 0.0), (2.0, 4.0, 2.0), Part::Leather));
            v.push(cone(H, (0.0, -76.0 + s, 0.0), (0.0, -80.0 + s, 0.0), 2.0, 1.7, Part::Gold));
            v.push(ell(H, (0.0, -88.0 + s, 0.0), (3.6, 9.4, 1.2), Part::Metal));
            v.push(cone(H, (0.0, -94.0 + s, 0.0), (0.0, -98.0 + s, 0.0), 1.6, 0.4, Part::Metal));
            v.push(ell(H, (0.0, -72.0 + s, 0.0), (2.0, 2.8, 2.0), Part::Red));
        }
    }
    v
}
