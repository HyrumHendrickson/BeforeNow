//! The teachers' outfits: druid, medicine man, priest, haka elder, wizard, senator, sensei, monk, horse master, philosopher, sage and sea elder.

use super::*;

pub(super) fn druid(v: &mut Vec<Prim>) {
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

/// The medicine man: a fringed buckskin tunic and leggings, a breastplate of bone hairpipes, a turquoise stone, long
/// braids wrapped in red, and a band with three eagle feathers.
pub(super) fn shaman(v: &mut Vec<Prim>) {
    use Bone::*;
    body(
        v,
        &Look {
            torso: Part::Top,
            pelvis: Part::Bottom,
            sleeve: Part::Skin,
            fore: Part::Skin,
            thigh: Part::Bottom,
            shin: Part::Bottom,
            boot: Part::Boot,
        },
    );
    // the tunic hangs to the thighs with a fringed hem, and a red sash ties it
    v.push(ell(Pelvis, (0.0, -3.0, 0.0), (10.2, 7.0, 7.2), Part::Top));
    v.push(ell(Pelvis, (0.0, 2.4, 0.0), (10.0, 1.6, 7.0), Part::Accent));
    for k in 0..9 {
        let a = k as f32 / 9.0 * 2.0 * PI;
        let (x, z) = (9.6 * a.sin(), 6.8 * a.cos());
        v.push(cone(Pelvis, (x, -8.0, z), (x * 1.04, -12.0 - (k % 3) as f32 * 0.8, z * 1.04), 1.0, 0.3, Part::Over));
    }
    // fringe along the leggings and the arms
    sym(v, |s| {
        let ua = Bone::pick(s, UArmL, UArmR);
        let th = Bone::pick(s, ThighL, ThighR);
        vec![
            cone(ua, (0.0, -1.0, 4.6), (0.0, -9.0, 5.0), 1.0, 0.4, Part::Over),
            cone(th, (5.2, -2.0, 0.0), (5.8, -16.0, 0.0), 1.0, 0.4, Part::Over),
            ell(th, (0.0, -18.0, 0.0), (5.0, 1.2, 5.0), Part::Leather),
        ]
    });
    // bone hairpipe breastplate, a turquoise stone and a claw necklace
    for i in -3i32..=3 {
        let x = i as f32 * 2.3;
        let h = 4.6 - (i.abs() as f32) * 0.5;
        v.push(blk(Torso, (x, 11.4 - i.abs() as f32 * 0.35, 6.6), (0.75, h, 0.5), 0.3, Part::Bone));
    }
    v.push(blk(Torso, (0.0, 16.4, 6.4), (7.2, 0.6, 0.5), 0.3, Part::Leather));
    v.push(blk(Torso, (0.0, 6.4, 6.6), (7.0, 0.6, 0.5), 0.3, Part::Leather));
    v.push(ell(Torso, (0.0, 14.2, 7.1), (1.5, 1.7, 0.8), Part::Blue));
    for k in -2i32..=2 {
        v.push(cone(
            Torso,
            (k as f32 * 2.2, 17.6 - (k * k) as f32 * 0.3, 6.0),
            (k as f32 * 2.4, 15.6 - (k * k) as f32 * 0.3, 6.6),
            0.8,
            0.3,
            Part::Bone,
        ));
    }
    // a medicine pouch at the belt
    v.push(ell(Pelvis, (-9.4, 0.0, 3.0), (2.4, 3.0, 2.2), Part::Leather));
    v.push(ell(Pelvis, (-9.4, 2.6, 3.0), (1.4, 0.8, 1.4), Part::Accent));
    // long black hair, parted, with a braid down each shoulder wrapped in red
    v.push(hair_cap(Part::Hair, 0.4));
    v.push(ell(Head, (0.0, -2.0, -4.8), (6.2, 10.0, 2.8), Part::Hair));
    for s in [1.0, -1.0] {
        v.push(cone(Head, (5.8 * s, 4.0, 1.5), (6.4 * s, -10.0, 3.6), 1.9, 1.5, Part::Hair));
        for y in [-1.0, -5.0, -9.0] {
            v.push(cone(Head, (6.0 * s, y, 2.6), (6.1 * s, y - 1.2, 2.8), 2.1, 2.1, Part::Accent));
        }
        v.push(cone(Head, (6.4 * s, -10.0, 3.6), (6.6 * s, -13.0, 3.8), 1.5, 0.4, Part::Fur));
    }
    // a red band and three eagle feathers swept back
    v.push(ell(Head, (0.0, 9.0, 0.0), (7.0, 1.0, 7.2), Part::Accent));
    for (dx, tip) in [(-3.4f32, -9.0f32), (0.0, -11.0), (3.4, -9.0)].iter() {
        v.push(cone(Head, (*dx, 10.0, -3.0), (dx * 1.8, 18.0, *tip), 1.6, 0.5, Part::White));
        v.push(cone(Head, (dx * 1.8, 18.0, *tip), (dx * 2.0, 19.6, tip - 1.0), 1.1, 0.3, Part::Hair));
    }
}

/// An Egyptian priest: a shaved head, a white pleated kilt, a leopard skin over one shoulder and a broad gold collar.
pub(super) fn priest(v: &mut Vec<Prim>) {
    use Bone::*;
    body(
        v,
        &Look {
            torso: Part::Skin,
            pelvis: Part::Top,
            sleeve: Part::Skin,
            fore: Part::Skin,
            thigh: Part::Skin,
            shin: Part::Skin,
            boot: Part::Boot,
        },
    );
    sym(v, |s| {
        let th = Bone::pick(s, ThighL, ThighR);
        vec![cone(th, (0.0, 0.0, 0.0), (0.0, -9.0, 0.0), 6.8, 7.2, Part::Top)]
    });
    v.push(ell(Pelvis, (0.0, -1.0, 0.0), (10.4, 6.6, 7.4), Part::Top));
    v.push(blk(Pelvis, (0.0, -3.0, 7.4), (1.4, 8.0, 0.6), 0.3, Part::Over));
    v.push(ell(Pelvis, (0.0, 2.8, 0.0), (10.2, 1.2, 7.3), Part::Gold));
    // the leopard skin: over the left shoulder, spotted
    v.push(ell(Torso, (6.0, 13.0, 0.4), (6.2, 6.0, 7.2), Part::Fur));
    for (x, y) in [(6.0, 15.0), (4.0, 12.0), (7.0, 11.0), (5.0, 9.0)] {
        v.push(ell(Torso, (x, y, 7.2), (1.0, 1.0, 0.6), Part::Leather));
    }
    // the broad collar of gold and blue
    v.push(ell(Torso, (0.0, 15.6, 0.4), (9.6, 2.6, 7.0), Part::Gold));
    v.push(ell(Torso, (0.0, 14.4, 0.6), (7.6, 1.2, 7.1), Part::Accent));
    v.push(hair_cap(Part::Skin, 0.2));
    v.push(ell(Head, (0.0, 9.0, 0.0), (6.8, 0.8, 7.0), Part::Gold));
}

/// A Maori elder: bare chest and arms, a flax skirt, a feather cloak across the back, a greenstone pendant, a hair knot
/// with a white feather and the dark swirls of a moko on the face.
pub(super) fn chief(v: &mut Vec<Prim>) {
    use Bone::*;
    body(
        v,
        &Look {
            torso: Part::Skin,
            pelvis: Part::Bottom,
            sleeve: Part::Skin,
            fore: Part::Skin,
            thigh: Part::Skin,
            shin: Part::Skin,
            boot: Part::Skin,
        },
    );
    // the flax skirt: strips hanging from the waist
    for k in 0..9 {
        let a = k as f32 / 9.0 * 2.0 * PI;
        v.push(cone(
            Pelvis,
            (7.4 * a.sin(), 1.6, 7.0 * a.cos()),
            (7.8 * a.sin(), -9.0 - (k % 3) as f32, 7.4 * a.cos()),
            1.5,
            1.0,
            Part::Top,
        ));
    }
    v.push(ell(Pelvis, (0.0, 2.8, 0.0), (10.0, 1.4, 7.2), Part::Over));
    v.push(ell(Torso, (0.0, 7.0, -6.4), (11.0, 11.0, 2.6), Part::Cape));
    v.push(ell(Torso, (0.0, 15.6, -3.6), (10.0, 2.6, 4.4), Part::Fur));
    v.push(ell(Torso, (0.0, 11.4, 6.8), (1.4, 2.0, 0.9), Part::Leaf));
    v.push(ell(Head, (0.0, 1.2, 6.0), (4.0, 3.2, 0.8), Part::Accent));
    v.push(blk(Head, (0.0, -2.0, 6.3), (3.2, 0.5, 0.4), 0.3, Part::Accent));
    v.push(hair_cap(Part::Hair, 0.3));
    v.push(ell(Head, (0.0, 11.0, -0.6), (2.6, 2.6, 2.6), Part::Hair));
    v.push(cone(Head, (1.0, 12.0, -0.6), (3.0, 20.0, -0.6), 0.9, 0.2, Part::Fur));
    v.push(ell(Head, (0.0, 0.0, -4.8), (5.2, 4.8, 2.4), Part::Hair));
}

/// Merlin: a deep blue robe with star-gold trim, a tall pointed hat with a broad brim, a long white beard and hair.
pub(super) fn wizard(v: &mut Vec<Prim>) {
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
    sym(v, |s| {
        let th = Bone::pick(s, ThighL, ThighR);
        let sh = Bone::pick(s, ShinL, ShinR);
        let fa = Bone::pick(s, FArmL, FArmR);
        vec![
            cone(th, (0.0, 0.0, 0.0), (0.0, -19.0, 0.0), 7.0, 7.5, Part::Bottom),
            cone(sh, (0.0, 0.0, 0.0), (0.0, -14.0, 0.0), 7.5, 8.0, Part::Bottom),
            cone(sh, (0.0, -11.5, 0.0), (0.0, -14.0, 0.0), 8.0, 8.2, Part::Over),
            cone(fa, (0.0, -1.0, 0.0), (0.0, -11.0, 0.0), 4.0, 6.0, Part::Top),
            cone(fa, (0.0, -9.6, 0.0), (0.0, -11.4, 0.0), 6.0, 6.0, Part::Over),
        ]
    });
    v.push(ell(Pelvis, (0.0, 2.6, 0.0), (10.0, 1.6, 7.2), Part::Over));
    v.push(ell(Torso, (0.0, 7.0, -6.4), (11.0, 11.0, 2.6), Part::Cape));
    v.push(blk(Torso, (0.0, 8.0, 6.8), (1.0, 11.0, 0.5), 0.3, Part::Over));
    for (x, y, z) in [(-4.0, 11.0, 6.9), (4.0, 7.0, 6.9), (-3.0, 3.0, 6.9), (3.0, -2.0, 7.3)] {
        v.push(ell(Torso, (x, y, z), (0.9, 0.9, 0.5), Part::Over));
    }
    // hat: a wide brim and a tall crooked cone
    v.push(ell(Head, (0.0, 9.0, 0.0), (9.4, 1.0, 9.4), Part::Cape));
    v.push(cone(Head, (0.0, 9.0, 0.0), (1.0, 22.0, -2.0), 6.0, 0.6, Part::Cape));
    v.push(ell(Head, (0.0, 9.6, 0.0), (6.6, 1.0, 6.8), Part::Over));
    // white hair to the shoulders and a long white beard
    v.push(ell(Head, (0.0, -3.0, -4.8), (6.2, 10.0, 3.0), Part::Hair));
    v.push(ell(Head, (0.0, 0.6, 4.0), (5.4, 6.2, 3.8), Part::Hair));
    v.push(cone(Head, (0.0, -1.0, 4.6), (0.0, -14.0, 5.6), 4.2, 1.0, Part::Hair));
}

/// The senator: a white toga draped over the left shoulder and round the body, a purple stripe, short grey hair, sandals.
pub(super) fn senator(v: &mut Vec<Prim>) {
    use Bone::*;
    body(
        v,
        &Look {
            torso: Part::Top,
            pelvis: Part::Top,
            sleeve: Part::Skin,
            fore: Part::Skin,
            thigh: Part::Top,
            shin: Part::Skin,
            boot: Part::Boot,
        },
    );
    sym(v, |s| {
        let th = Bone::pick(s, ThighL, ThighR);
        let sh = Bone::pick(s, ShinL, ShinR);
        vec![
            cone(th, (0.0, 0.0, 0.0), (0.0, -13.0, 0.0), 6.8, 7.2, Part::Cape),
            cone(sh, (0.0, -1.0, 0.0), (0.0, -6.0, 0.0), 6.2, 6.6, Part::Cape),
        ]
    });
    v.push(ell(Torso, (6.4, 14.4, 0.4), (6.6, 5.8, 7.2), Part::Cape));
    v.push(ell(Torso, (0.0, 7.0, 1.0), (12.0, 5.0, 7.8), Part::Cape));
    v.push(ell(Pelvis, (0.0, -1.0, 0.4), (11.0, 6.0, 7.8), Part::Cape));
    v.push(blk(Torso, (-3.4, 9.0, 7.8), (1.2, 8.0, 0.6), 0.3, Part::Accent));
    v.push(blk(Pelvis, (-3.4, -5.0, 7.8), (1.2, 8.0, 0.6), 0.3, Part::Accent));
    v.push(blk(Pelvis, (3.0, -9.0, 7.6), (2.0, 5.0, 0.6), 0.4, Part::Over));
    v.push(ell(Pelvis, (0.0, 2.8, 0.0), (10.0, 1.0, 7.2), Part::Leather));
    v.push(hair_cap(Part::Hair, 0.5));
    v.push(ell(Head, (0.0, 0.0, -4.8), (5.6, 5.6, 2.4), Part::Hair));
    v.push(ell(Head, (0.0, 9.0, 0.0), (6.4, 0.7, 6.8), Part::Gold));
}

/// The master of fighting: an indigo jacket with a white collar, a red sash, wide grey hakama, a topknot and a moustache.
pub(super) fn sensei(v: &mut Vec<Prim>) {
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
    sym(v, |s| {
        let th = Bone::pick(s, ThighL, ThighR);
        let sh = Bone::pick(s, ShinL, ShinR);
        let fa = Bone::pick(s, FArmL, FArmR);
        vec![
            cone(th, (0.0, 0.0, 0.0), (0.0, -19.0, 0.0), 7.4, 8.0, Part::Bottom),
            cone(sh, (0.0, 0.0, 0.0), (0.0, -13.0, 0.0), 8.0, 8.4, Part::Bottom),
            cone(fa, (0.0, -1.0, 0.0), (0.0, -10.0, 0.0), 4.0, 5.0, Part::Top),
            cone(fa, (0.0, -9.0, 0.0), (0.0, -11.0, 0.0), 4.6, 4.6, Part::Over),
        ]
    });
    // the crossed white collar, the red sash and the pleated front of the hakama
    v.push(blk(Torso, (-2.4, 14.0, 7.0), (1.2, 5.0, 0.6), 0.3, Part::Over));
    v.push(blk(Torso, (2.4, 14.0, 7.0), (1.2, 5.0, 0.6), 0.3, Part::Over));
    v.push(ell(Pelvis, (0.0, 2.6, 0.0), (10.4, 2.2, 7.4), Part::Accent));
    v.push(blk(Pelvis, (0.0, -5.0, 7.4), (0.5, 8.0, 0.5), 0.3, Part::Boot));
    // hair pulled up into a topknot, a grey moustache and a stern brow
    v.push(hair_cap(Part::Hair, 0.4));
    v.push(ell(Head, (0.0, 11.6, -0.4), (2.4, 2.4, 2.4), Part::Hair));
    v.push(ell(Head, (0.0, -1.0, -4.6), (5.4, 7.0, 2.4), Part::Hair));
    v.push(blk(Head, (0.0, -2.2, 6.4), (3.8, 0.9, 0.6), 0.3, Part::Fur));
    v.push(ell(Head, (0.0, 9.0, 0.0), (6.9, 0.8, 7.1), Part::Over));
}

/// A monk: a saffron robe wrapped over the left shoulder and round the waist, the right shoulder bare, a shaved head,
/// a string of prayer beads and bare feet.
pub(super) fn monk(v: &mut Vec<Prim>) {
    use Bone::*;
    body(
        v,
        &Look {
            torso: Part::Skin,
            pelvis: Part::Top,
            sleeve: Part::Skin,
            fore: Part::Skin,
            thigh: Part::Top,
            shin: Part::Skin,
            boot: Part::Skin,
        },
    );
    sym(v, |s| {
        let th = Bone::pick(s, ThighL, ThighR);
        let sh = Bone::pick(s, ShinL, ShinR);
        vec![
            cone(th, (0.0, 0.0, 0.0), (0.0, -19.0, 0.0), 6.9, 7.3, Part::Top),
            cone(sh, (0.0, 0.0, 0.0), (0.0, -8.0, 0.0), 7.3, 7.4, Part::Top),
        ]
    });
    v.push(ell(Torso, (5.0, 13.4, 0.4), (7.0, 6.4, 7.2), Part::Top));
    v.push(ell(Torso, (-1.0, 8.0, 1.0), (11.6, 4.6, 7.6), Part::Over));
    v.push(ell(Pelvis, (0.0, 0.0, 0.4), (10.8, 6.0, 7.6), Part::Top));
    v.push(ell(Pelvis, (0.0, 2.6, 0.0), (10.2, 1.2, 7.3), Part::Accent));
    // prayer beads: a string of brown beads round the neck, hanging to the chest
    for k in 0..7 {
        let a = (k as f32 - 3.0) * 0.4;
        v.push(ell(Torso, (a * 4.4, 15.6 - a.abs() * 2.0 - 0.8, 6.6), (0.9, 0.9, 0.9), Part::Accent));
    }
    // a shaved head with only a trace of dark stubble
    v.push(hair_cap(Part::Hair, 0.0));
    v.push(ell(Head, (0.0, 3.0, -4.6), (5.2, 3.6, 1.6), Part::Skin));
}

/// The horse master: a long terracotta tunic with a fringed hem and a blue sash, a tall felt cap and a curled beard.
pub(super) fn horseman(v: &mut Vec<Prim>) {
    use Bone::*;
    body(
        v,
        &Look {
            torso: Part::Top,
            pelvis: Part::Bottom,
            sleeve: Part::Top,
            fore: Part::Skin,
            thigh: Part::Bottom,
            shin: Part::Bottom,
            boot: Part::Boot,
        },
    );
    sym(v, |s| {
        let th = Bone::pick(s, ThighL, ThighR);
        let sh = Bone::pick(s, ShinL, ShinR);
        let mut o = vec![
            cone(th, (0.0, 0.0, 0.0), (0.0, -19.0, 0.0), 6.8, 7.2, Part::Bottom),
            cone(sh, (0.0, 0.0, 0.0), (0.0, -9.0, 0.0), 7.2, 7.4, Part::Bottom),
            cone(sh, (0.0, -7.0, 0.0), (0.0, -9.5, 0.0), 7.4, 7.5, Part::Over),
        ];
        // a fringe of tassels along the hem
        for k in 0..8 {
            let a = k as f32 / 8.0 * 2.0 * PI + s * 0.2;
            let (x, z) = (7.5 * a.sin(), 7.5 * a.cos());
            o.push(cone(sh, (x, -9.0, z), (x, -12.5, z), 0.9, 0.5, Part::Accent));
        }
        o
    });
    v.push(blk(Pelvis, (0.0, -3.0, 7.1), (2.2, 8.0, 0.6), 0.4, Part::Over));
    v.push(ell(Pelvis, (0.0, 2.4, 0.0), (10.0, 2.2, 7.2), Part::Accent));
    v.push(ell(Torso, (0.0, 15.0, 6.5), (7.0, 1.0, 1.0), Part::Over));
    // a tall flat-topped felt cap and a full curled black beard
    v.push(cone(Head, (0.0, 8.8, 0.0), (0.0, 17.0, 0.0), 5.6, 4.8, Part::Over));
    v.push(ell(Head, (0.0, 17.2, 0.0), (4.9, 0.7, 4.9), Part::Over));
    v.push(ell(Head, (0.0, 9.2, 0.0), (6.4, 0.9, 6.6), Part::Accent));
    v.push(ell(Head, (0.0, -2.0, -4.4), (5.6, 7.0, 2.6), Part::Hair));
    v.push(ell(Head, (0.0, 1.0, 4.0), (5.2, 5.6, 3.8), Part::Hair));
    for k in 0..3 {
        v.push(ell(Head, (-3.0 + k as f32 * 3.0, -3.4 - (k % 2) as f32 * 1.2, 4.6), (1.8, 1.8, 1.8), Part::Hair));
    }
}

/// The philosopher: a short cream tunic, a himation draped over one shoulder and across the body, a bald head with white
/// hair at the sides, a long beard and sandals.
pub(super) fn thinker(v: &mut Vec<Prim>) {
    use Bone::*;
    body(
        v,
        &Look {
            torso: Part::Top,
            pelvis: Part::Top,
            sleeve: Part::Skin,
            fore: Part::Skin,
            thigh: Part::Top,
            shin: Part::Skin,
            boot: Part::Boot,
        },
    );
    sym(v, |s| {
        let th = Bone::pick(s, ThighL, ThighR);
        vec![cone(th, (0.0, 0.0, 0.0), (0.0, -12.0, 0.0), 6.8, 7.0, Part::Top)]
    });
    // the cloak: over the left shoulder, across the chest and round the hips
    v.push(ell(Torso, (6.2, 14.0, 0.4), (6.0, 5.6, 7.0), Part::Cape));
    v.push(ell(Torso, (0.0, 7.0, 1.0), (11.8, 4.6, 7.6), Part::Cape));
    v.push(ell(Pelvis, (0.0, -1.0, 0.4), (10.8, 5.8, 7.6), Part::Cape));
    v.push(blk(Pelvis, (-3.0, -7.0, 7.0), (2.0, 7.0, 0.7), 0.4, Part::Over));
    v.push(blk(Pelvis, (3.0, -7.0, 7.0), (2.0, 6.0, 0.7), 0.4, Part::Over));
    v.push(ell(Pelvis, (0.0, 2.8, 0.0), (10.0, 1.2, 7.2), Part::Accent));
    // bald, white hair at the back and sides, a long beard
    v.push(ell(Head, (0.0, 0.0, -4.8), (5.8, 5.4, 2.4), Part::Hair));
    v.push(ell(Head, (-6.0, 3.0, -1.0), (1.4, 2.4, 2.4), Part::Hair));
    v.push(ell(Head, (6.0, 3.0, -1.0), (1.4, 2.4, 2.4), Part::Hair));
    v.push(ell(Head, (0.0, 1.0, 4.2), (5.2, 5.4, 3.6), Part::Fur));
    v.push(cone(Head, (0.0, 0.0, 4.8), (0.0, -10.0, 5.6), 3.8, 0.8, Part::Fur));
    // a thin band of leather at the brow for the thinking
    v.push(ell(Head, (0.0, 9.0, 0.0), (6.8, 0.6, 7.0), Part::Accent));
}

/// The sage: a long jade robe closed at the neck, wide cream-edged sleeves, a red sash, a topknot with a black pin and a
/// long white beard.
pub(super) fn sage(v: &mut Vec<Prim>) {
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
    sym(v, |s| {
        let th = Bone::pick(s, ThighL, ThighR);
        let sh = Bone::pick(s, ShinL, ShinR);
        let fa = Bone::pick(s, FArmL, FArmR);
        vec![
            cone(th, (0.0, 0.0, 0.0), (0.0, -19.0, 0.0), 6.8, 7.2, Part::Bottom),
            cone(sh, (0.0, 0.0, 0.0), (0.0, -14.0, 0.0), 7.2, 7.6, Part::Bottom),
            cone(sh, (0.0, -11.5, 0.0), (0.0, -14.0, 0.0), 7.6, 7.8, Part::Over),
            // wide sleeves with a cream cuff
            cone(fa, (0.0, -1.0, 0.0), (0.0, -11.0, 0.0), 3.8, 5.6, Part::Top),
            cone(fa, (0.0, -9.6, 0.0), (0.0, -11.4, 0.0), 5.6, 5.6, Part::Over),
        ]
    });
    // the front of the robe: a cream band down the middle, a red sash and a knot
    v.push(blk(Pelvis, (0.0, -4.0, 7.0), (2.4, 10.0, 0.7), 0.4, Part::Over));
    v.push(blk(Torso, (0.0, 9.0, 6.8), (2.0, 10.0, 0.6), 0.3, Part::Over));
    v.push(ell(Pelvis, (0.0, 2.4, 0.0), (10.0, 2.0, 7.2), Part::Accent));
    v.push(ell(Pelvis, (3.0, 1.6, 7.0), (1.8, 2.4, 1.0), Part::Accent));
    v.push(cone(Pelvis, (3.0, 0.6, 7.2), (4.0, -7.0, 7.2), 1.0, 0.6, Part::Accent));
    // a high collar
    v.push(ell(Torso, (0.0, 18.0, 0.2), (7.4, 2.2, 5.6), Part::Over));
    // white hair in a topknot held by a dark pin, a long forked beard and long brows
    v.push(hair_cap(Part::Hair, 0.4));
    v.push(ell(Head, (0.0, -1.0, -4.6), (5.6, 8.0, 2.6), Part::Hair));
    v.push(ell(Head, (0.0, 10.8, -0.6), (2.8, 3.0, 2.8), Part::Hair));
    v.push(cone(Head, (-3.4, 10.8, -0.6), (3.4, 10.8, -0.6), 0.55, 0.55, Part::Boot));
    v.push(ell(Head, (0.0, 1.2, 4.2), (4.8, 5.0, 3.4), Part::Fur));
    v.push(cone(Head, (-1.8, 0.0, 4.6), (-2.0, -13.0, 5.2), 3.2, 0.5, Part::Fur));
    v.push(cone(Head, (1.8, 0.0, 4.6), (2.0, -13.0, 5.2), 3.2, 0.5, Part::Fur));
}

/// The sailing elder: dark skin painted with white ochre dots and stripes, a possum-skin cloak over one shoulder, a
/// woven belt and string band at the brow, a long grey beard.
pub(super) fn elder(v: &mut Vec<Prim>) {
    use Bone::*;
    body(
        v,
        &Look {
            torso: Part::Skin,
            pelvis: Part::Bottom,
            sleeve: Part::Skin,
            fore: Part::Skin,
            thigh: Part::Skin,
            shin: Part::Skin,
            boot: Part::Skin,
        },
    );
    // a skin kilt on a belt of woven string
    v.push(ell(Pelvis, (0.0, -2.6, 0.0), (10.2, 6.4, 7.2), Part::Top));
    v.push(ell(Pelvis, (0.0, 2.8, 0.0), (10.0, 1.4, 7.0), Part::Accent));
    // white ochre: stripes down the chest, dots on the arms and legs
    for x in [-5.0f32, -2.5, 0.0, 2.5, 5.0] {
        v.push(blk(Torso, (x, 11.0, 6.7), (0.55, 5.6, 0.45), 0.3, Part::White));
    }
    v.push(blk(Torso, (0.0, 15.6, 6.6), (6.4, 0.6, 0.45), 0.3, Part::White));
    sym(v, |s| {
        let ua = Bone::pick(s, UArmL, UArmR);
        let fa = Bone::pick(s, FArmL, FArmR);
        let th = Bone::pick(s, ThighL, ThighR);
        let sh = Bone::pick(s, ShinL, ShinR);
        let mut o = vec![];
        for k in 0..4 {
            let y = -3.0 - k as f32 * 3.0;
            o.push(ell(ua, (0.0, y, 3.9), (0.9, 0.9, 0.6), Part::White));
            o.push(ell(fa, (0.0, -2.0 - k as f32 * 2.6, 3.0), (0.8, 0.8, 0.6), Part::White));
            o.push(ell(th, (0.0, -3.0 - k as f32 * 4.4, 5.0), (0.9, 0.9, 0.6), Part::White));
            o.push(ell(sh, (0.0, -3.0 - k as f32 * 3.4, 4.0), (0.8, 0.8, 0.6), Part::White));
        }
        o
    });
    // the cloak: a fur sweep over the left shoulder and down the back
    v.push(ell(Torso, (7.0, 15.8, 0.0), (6.0, 3.6, 7.2), Part::Fur));
    v.push(ell(Torso, (0.0, 8.0, -6.0), (10.6, 11.0, 2.6), Part::Cape));
    v.push(ell(Torso, (0.0, 17.0, -4.0), (9.0, 2.6, 4.0), Part::Fur));
    // grey hair, a long grey beard and a band of string
    v.push(hair_cap(Part::Hair, 0.4));
    v.push(ell(Head, (0.0, -1.0, -4.6), (5.8, 8.0, 2.6), Part::Hair));
    v.push(ell(Head, (0.0, 1.0, 4.2), (5.0, 5.4, 3.6), Part::Fur));
    v.push(cone(Head, (0.0, 0.0, 4.8), (0.0, -9.0, 5.6), 3.6, 0.8, Part::Fur));
    v.push(ell(Head, (0.0, 9.2, 0.0), (6.9, 0.9, 7.1), Part::Accent));
    v.push(blk(Head, (0.0, 7.4, 6.0), (4.8, 0.55, 0.5), 0.3, Part::White));
}
