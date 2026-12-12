//! The five heroes and their weapons, described as solid parts on the skeleton (see `rig.rs`).
//!
//! The heroes belong to five fictional realms, each loosely drawing on a different ancient look:
//! a horned northern raider, a legionary, a sun-priest warrior, a forest druid and a hoplite.

use crate::art::Part;
use crate::characters::Kit;
use crate::combat::Weapon;
use crate::rig::{Bone, Prim, v3};
use std::f32::consts::PI;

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
        Kit::Viking => viking(&mut v),
        Kit::Roman => roman(&mut v),
        Kit::Egyptian => egyptian(&mut v),
        Kit::Druid => druid(&mut v),
        Kit::Greek => greek(&mut v),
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

fn viking(v: &mut Vec<Prim>) {
    use Bone::*;
    body(
        v,
        &Look {
            torso: Part::Top,
            pelvis: Part::Bottom,
            sleeve: Part::Top,
            fore: Part::Top,
            thigh: Part::Bottom,
            shin: Part::Bottom,
            boot: Part::Boot,
        },
    );
    // leather vest, belt and buckle
    v.push(ell(Torso, (0.0, 11.0, 0.5), (11.6, 8.2, 7.1), Part::Over).clip(v3(0.0, 8.0, 0.0), v3(0.0, -1.0, 0.0)));
    v.push(ell(Torso, (0.0, 1.8, 0.0), (11.3, 2.2, 7.0), Part::Leather));
    v.push(blk(Torso, (0.0, 1.8, 6.9), (2.2, 1.7, 0.8), 0.4, Part::Gold));
    // fur mantle
    v.push(ell(Torso, (0.0, 18.2, 0.0), (9.4, 2.8, 7.0), Part::Fur));
    sym(v, |s| {
        let fa = Bone::pick(s, FArmL, FArmR);
        let sh = Bone::pick(s, ShinL, ShinR);
        vec![
            ell(Torso, (10.4 * s, 16.4, 0.0), (5.4, 3.4, 5.6), Part::Fur),
            cone(fa, (0.0, -5.0, 0.0), (0.0, -12.2, 0.0), 3.5, 3.1, Part::Leather),
            ell(sh, (0.0, -8.4, 0.0), (4.9, 1.9, 4.9), Part::Fur),
        ]
    });
    // hair, braided beard and horned helmet
    v.push(hair_cap(Part::Hair, 0.4));
    v.push(ell(Head, (0.0, -2.0, -4.6), (6.0, 8.0, 2.6), Part::Hair));
    v.push(ell(Head, (0.0, 2.2, 3.6), (4.9, 4.2, 3.6), Part::Hair));
    v.push(ell(Head, (0.0, 4.6, 5.9), (3.4, 0.9, 1.1), Part::Hair));
    for s in [1.0, -1.0] {
        v.push(cone(Head, (1.8 * s, 0.8, 5.0), (2.0 * s, -8.0, 5.4), 1.6, 1.1, Part::Hair));
        v.push(ell(Head, (2.0 * s, -8.6, 5.4), (1.3, 1.0, 1.3), Part::Accent));
    }
    v.push(ell(Head, (0.0, 9.2, 0.0), (6.9, 6.2, 7.1), Part::Metal).clip(v3(0.0, 8.8, 0.0), v3(0.0, -1.0, 0.0)));
    v.push(ell(Head, (0.0, 9.0, 0.0), (7.2, 1.3, 7.4), Part::Gold));
    v.push(blk(Head, (0.0, 6.0, 7.1), (0.7, 3.2, 0.5), 0.3, Part::Metal));
    for s in [1.0, -1.0] {
        v.push(cone(Head, (6.0 * s, 11.0, 0.0), (10.4 * s, 12.6, 0.4), 2.0, 1.7, Part::Bone));
        v.push(cone(Head, (10.4 * s, 12.6, 0.4), (12.4 * s, 19.0, 0.8), 1.7, 0.6, Part::Bone));
    }
}

fn roman(v: &mut Vec<Prim>) {
    use Bone::*;
    body(
        v,
        &Look {
            torso: Part::Top,
            pelvis: Part::Top,
            sleeve: Part::Top,
            fore: Part::Skin,
            thigh: Part::Bottom,
            shin: Part::Bottom,
            boot: Part::Leather,
        },
    );
    // cloak
    v.push(blk(Torso, (0.0, 6.0, -7.6), (10.6, 15.0, 0.9), 0.8, Part::Cape).rot(v3(-0.10, 0.0, 0.0)));
    // segmented cuirass
    v.push(ell(Torso, (0.0, 9.6, 0.3), (11.8, 10.8, 7.3), Part::Metal).clip(v3(0.0, 1.0, 0.0), v3(0.0, -1.0, 0.0)));
    for y in [4.0, 8.0, 12.0] {
        v.push(ell(Torso, (0.0, y, 0.3), (12.0, 0.9, 7.5), Part::Accent));
    }
    v.push(ell(Torso, (0.0, 18.3, 0.0), (9.6, 2.4, 6.6), Part::Metal));
    // pteruges skirt
    for k in 0..10 {
        let a = k as f32 / 10.0 * 2.0 * PI;
        v.push(
            blk(Pelvis, (10.6 * a.sin(), -3.4, 7.5 * a.cos()), (2.2, 4.6, 0.8), 0.5, Part::Leather)
                .rot(v3(0.0, a, 0.0)),
        );
    }
    v.push(ell(Pelvis, (0.0, 2.2, 0.0), (10.0, 1.6, 7.0), Part::Accent));
    sym(v, |s| {
        let sh = Bone::pick(s, ShinL, ShinR);
        let fa = Bone::pick(s, FArmL, FArmR);
        vec![
            cone(sh, (0.0, -1.0, 0.8), (0.0, -14.0, 0.8), 4.7, 3.6, Part::Metal),
            cone(fa, (0.0, -6.0, 0.0), (0.0, -12.2, 0.0), 3.4, 3.0, Part::Leather),
            ell(Torso, (11.6 * s, 17.2, 0.0), (4.6, 2.2, 5.6), Part::Metal),
        ]
    });
    // helmet: bowl, brim, cheek guards and a transverse crest
    v.push(hair_cap(Part::Hair, 0.0));
    v.push(ell(Head, (0.0, 9.0, -0.2), (6.9, 6.4, 7.2), Part::Metal).clip(v3(0.0, 8.6, 0.0), v3(0.0, -1.0, 0.0)));
    v.push(ell(Head, (0.0, 8.8, 0.0), (7.4, 1.0, 7.8), Part::Metal));
    v.push(blk(Head, (0.0, 8.6, -6.8), (6.4, 1.2, 0.8), 0.4, Part::Metal));
    for s in [1.0, -1.0] {
        v.push(blk(Head, (6.0 * s, 4.4, 1.0), (0.9, 3.8, 3.6), 0.5, Part::Metal));
    }
    v.push(blk(Head, (0.0, 17.4, 0.0), (1.4, 3.4, 8.0), 1.0, Part::Red));
    v.push(blk(Head, (0.0, 14.4, 0.0), (1.0, 1.2, 6.6), 0.5, Part::Gold));
}

fn egyptian(v: &mut Vec<Prim>) {
    use Bone::*;
    body(
        v,
        &Look {
            torso: Part::Skin,
            pelvis: Part::Top,
            sleeve: Part::Skin,
            fore: Part::Skin,
            thigh: Part::Bottom,
            shin: Part::Bottom,
            boot: Part::Boot,
        },
    );
    // white kilt with a gold belt and apron
    v.push(ell(Pelvis, (0.0, -3.6, 0.2), (10.6, 8.0, 7.6), Part::Top));
    v.push(ell(Pelvis, (0.0, 3.2, 0.0), (10.0, 1.6, 7.0), Part::Gold));
    v.push(blk(Pelvis, (0.0, -3.0, 7.0), (3.4, 7.6, 0.8), 0.5, Part::Gold));
    v.push(blk(Pelvis, (0.0, -3.0, 7.5), (1.4, 7.2, 0.5), 0.3, Part::Accent));
    // broad collar
    v.push(ell(Torso, (0.0, 16.2, 1.0), (10.8, 3.8, 7.6), Part::Gold));
    v.push(ell(Torso, (0.0, 14.0, 1.8), (9.0, 2.6, 6.8), Part::Blue));
    v.push(ell(Torso, (0.0, 12.0, 2.4), (7.2, 1.6, 5.8), Part::Accent));
    sym(v, |s| {
        let ua = Bone::pick(s, UArmL, UArmR);
        let fa = Bone::pick(s, FArmL, FArmR);
        let ft = Bone::pick(s, FootL, FootR);
        vec![
            ell(ua, (0.0, -6.5, 0.0), (4.4, 1.3, 4.4), Part::Gold),
            cone(fa, (0.0, -6.0, 0.0), (0.0, -12.2, 0.0), 3.3, 3.0, Part::Gold),
            blk(ft, (0.0, -5.0, 2.4), (3.6, 0.5, 6.4), 0.3, Part::Gold),
        ]
    });
    // striped nemes headdress with side lappets
    let cut = |p: Prim| p.clip(v3(0.0, 10.4, 2.0), v3(0.0, -0.6, 0.8));
    v.push(cut(ell(Head, (0.0, 7.6, -0.4), (7.0, 7.4, 7.0), Part::Blue)));
    for y in [9.4, 11.4, 13.2] {
        v.push(cut(ell(Head, (0.0, y, -0.4), (7.1, 0.7, 7.1), Part::Gold)));
    }
    v.push(ell(Head, (0.0, 3.0, -5.0), (4.6, 6.4, 3.0), Part::Blue));
    for s in [1.0, -1.0] {
        v.push(blk(Head, (6.8 * s, -2.0, 1.6), (1.9, 8.0, 2.4), 0.7, Part::Blue));
        v.push(blk(Head, (6.9 * s, -2.0, 1.8), (1.9, 0.7, 2.5), 0.3, Part::Gold));
        v.push(blk(Head, (6.9 * s, -5.0, 1.8), (1.9, 0.7, 2.5), 0.3, Part::Gold));
    }
    v.push(cone(Head, (0.0, 13.6, 5.6), (0.0, 16.6, 6.0), 1.2, 0.5, Part::Gold));
}

fn druid(v: &mut Vec<Prim>) {
    use Bone::*;
    body(
        v,
        &Look {
            torso: Part::Top,
            pelvis: Part::Top,
            sleeve: Part::Top,
            fore: Part::Top,
            thigh: Part::Top,
            shin: Part::Top,
            boot: Part::Boot,
        },
    );
    // robe that follows the legs, with a belt and trim
    sym(v, |s| {
        let th = Bone::pick(s, ThighL, ThighR);
        let sh = Bone::pick(s, ShinL, ShinR);
        let fa = Bone::pick(s, FArmL, FArmR);
        let mut o = vec![
            cone(th, (0.0, 0.0, 0.0), (0.0, -19.0, 0.0), 7.0, 7.4, Part::Top),
            cone(sh, (0.0, 0.0, 0.0), (0.0, -14.0, 0.0), 7.4, 7.8, Part::Top),
            // a muddy hem, and a rope tie round each ragged sleeve instead of a clean cuff
            cone(sh, (0.0, -11.0, 0.0), (0.0, -14.0, 0.0), 7.8, 8.0, Part::Boot),
            cone(fa, (0.0, -1.0, 0.0), (0.0, -11.5, 0.0), 3.8, 5.4, Part::Top),
            cone(fa, (0.0, -9.6, 0.0), (0.0, -10.6, 0.0), 5.2, 5.2, Part::Leather),
        ];
        // torn strips hanging unevenly from the hem and the sleeve ends
        for k in 0..7 {
            let a = k as f32 / 7.0 * 2.0 * PI + s * 0.4;
            let len = 2.0 + ((k * 37 + 3) % 5) as f32 * 1.5;
            let (x, z) = (7.6 * a.sin(), 7.6 * a.cos());
            let part = if k % 2 == 0 { Part::Top } else { Part::Boot };
            o.push(cone(sh, (x, -11.0, z), (x, -14.0 - len, z), 1.9, 0.4, part));
        }
        for k in 0..4 {
            let a = k as f32 / 4.0 * 2.0 * PI + 0.5;
            let len = 1.5 + ((k * 13 + 1) % 3) as f32 * 1.6;
            let (x, z) = (5.2 * a.sin(), 5.2 * a.cos());
            o.push(cone(fa, (x, -11.0, z), (x, -11.6 - len, z), 1.4, 0.3, Part::Top));
        }
        o
    });
    v.push(blk(Pelvis, (0.0, -4.0, 7.2), (6.4, 10.0, 0.8), 0.6, Part::Top));
    v.push(ell(Pelvis, (0.0, 2.6, 0.0), (10.0, 1.8, 7.2), Part::Leather));
    v.push(ell(Torso, (0.0, 18.2, 0.4), (8.6, 2.2, 6.4), Part::Leather));
    // patches sewn on with rough stitches, a frayed rope belt and trinkets of bone
    v.push(blk(Pelvis, (-3.4, -3.0, 7.5), (2.8, 3.0, 0.5), 0.3, Part::Over));
    v.push(blk(Torso, (4.0, 8.0, 6.6), (3.0, 3.4, 0.5), 0.3, Part::Over));
    v.push(blk(Torso, (-5.0, 3.0, 6.4), (2.2, 2.2, 0.5), 0.3, Part::Over));
    v.push(cone(Pelvis, (3.0, 2.0, 7.4), (4.2, -6.0, 7.6), 0.8, 0.5, Part::Leather));
    v.push(cone(Pelvis, (5.4, 2.0, 6.8), (7.0, -4.0, 7.0), 0.7, 0.4, Part::Leather));
    v.push(ell(Torso, (-2.0, 14.0, 6.9), (1.0, 1.6, 0.8), Part::Bone));
    // sickle on the belt
    v.push(cone(Pelvis, (9.6, 1.0, 2.0), (12.0, -2.0, 3.0), 0.9, 0.9, Part::Metal));
    v.push(cone(Pelvis, (12.0, -2.0, 3.0), (10.6, -5.0, 4.2), 0.9, 0.4, Part::Metal));
    // long white hair and beard, oak wreath
    v.push(hair_cap(Part::Hair, 0.5));
    v.push(ell(Head, (0.0, -3.0, -4.8), (6.4, 11.0, 3.0), Part::Hair));
    v.push(ell(Head, (0.0, 0.4, 4.0), (5.4, 6.4, 3.8), Part::Hair));
    v.push(cone(Head, (0.0, -1.0, 4.6), (0.0, -12.0, 5.6), 4.2, 1.2, Part::Hair));
    v.push(ell(Head, (0.0, 4.6, 6.0), (3.8, 1.0, 1.2), Part::Hair));
    for k in 0..11 {
        let a = k as f32 / 11.0 * 2.0 * PI;
        v.push(ell(Head, (6.9 * a.sin(), 11.6, 7.0 * a.cos()), (2.3, 1.1, 1.5), Part::Leaf).rot(v3(0.0, a, 0.5)));
    }
    for a in [0.5f32, 2.6, 4.0] {
        v.push(ell(Head, (7.4 * a.sin(), 12.6, 7.4 * a.cos()), (1.0, 1.0, 1.0), Part::Bone));
    }
    // wild, tangled hair sticking out, and a beard that hangs in uneven rat-tails
    for (k, a) in [0.3f32, 1.2, 2.0, 3.4, 4.2, 5.2].iter().enumerate() {
        let (sx, sz) = (7.0 * a.sin(), 7.0 * a.cos());
        v.push(cone(
            Head,
            (sx * 0.8, 10.0, sz * 0.8),
            (sx * 1.5, 12.0 + (k % 3) as f32 * 1.6, sz * 1.5),
            1.6,
            0.4,
            Part::Hair,
        ));
    }
    for (k, dx) in [-3.4f32, -1.6, 0.4, 2.2, 3.8].iter().enumerate() {
        v.push(cone(Head, (*dx, 1.0, 5.4), (*dx * 1.1, -8.0 - (k * 2 % 5) as f32 * 1.4, 5.8), 1.4, 0.3, Part::Hair));
    }
}

fn greek(v: &mut Vec<Prim>) {
    use Bone::*;
    body(
        v,
        &Look {
            torso: Part::Top,
            pelvis: Part::Top,
            sleeve: Part::Top,
            fore: Part::Skin,
            thigh: Part::Bottom,
            shin: Part::Bottom,
            boot: Part::Leather,
        },
    );
    // cloak
    v.push(blk(Torso, (0.0, 4.0, -7.6), (10.4, 16.0, 0.9), 0.8, Part::Cape).rot(v3(-0.10, 0.0, 0.0)));
    // bronze muscle cuirass
    v.push(ell(Torso, (0.0, 9.6, 0.4), (11.8, 10.8, 7.3), Part::Metal).clip(v3(0.0, 1.4, 0.0), v3(0.0, -1.0, 0.0)));
    for s in [1.0, -1.0] {
        v.push(ell(Torso, (4.6 * s, 13.4, 5.6), (4.6, 3.2, 2.6), Part::Metal));
    }
    v.push(ell(Torso, (0.0, 4.4, 5.6), (3.2, 3.6, 2.0), Part::Metal));
    v.push(ell(Torso, (0.0, 1.8, 0.0), (11.6, 1.2, 7.4), Part::Gold));
    // pteruges
    for k in 0..10 {
        let a = k as f32 / 10.0 * 2.0 * PI;
        let part = if k % 2 == 0 { Part::Top } else { Part::Leather };
        v.push(blk(Pelvis, (10.6 * a.sin(), -3.2, 7.5 * a.cos()), (2.2, 4.4, 0.8), 0.5, part).rot(v3(0.0, a, 0.0)));
    }
    v.push(ell(Pelvis, (0.0, 2.0, 0.0), (10.0, 1.8, 7.0), Part::Accent));
    sym(v, |s| {
        let sh = Bone::pick(s, ShinL, ShinR);
        let fa = Bone::pick(s, FArmL, FArmR);
        vec![
            cone(sh, (0.0, -1.0, 0.8), (0.0, -14.0, 0.8), 4.7, 3.6, Part::Metal),
            cone(fa, (0.0, -6.0, 0.0), (0.0, -12.2, 0.0), 3.4, 3.0, Part::Metal),
            ell(Torso, (11.6 * s, 17.4, 0.0), (4.4, 2.4, 5.4), Part::Metal),
        ]
    });
    // corinthian helmet with a horsehair crest
    v.push(ell(Head, (0.0, 8.4, -0.4), (6.9, 7.8, 7.2), Part::Metal).clip(v3(0.0, 9.2, 3.4), v3(0.0, -0.45, 0.9)));
    for s in [1.0, -1.0] {
        v.push(blk(Head, (6.0 * s, 4.0, 1.4), (0.9, 4.2, 4.4), 0.5, Part::Metal));
    }
    v.push(blk(Head, (0.0, 6.0, 7.0), (0.8, 3.6, 0.5), 0.3, Part::Metal));
    v.push(blk(Head, (0.0, 15.6, -0.6), (0.9, 1.2, 6.6), 0.4, Part::Gold));
    let arc = [(15.6, 5.0), (18.6, 2.4), (20.4, -1.4), (19.6, -5.2), (16.4, -8.6), (11.6, -10.4)];
    for w in arc.windows(2) {
        v.push(cone(Head, (0.0, w[0].0, w[0].1), (0.0, w[1].0, w[1].1), 2.0, 2.0, Part::Red));
    }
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
