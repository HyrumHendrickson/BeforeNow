//! Everyone else's outfits: Viking, Roman, Egyptian, raider, young Maya, jaguar warrior and king, Arthur as king, and the Greek.

use super::*;

pub(super) fn seafarer(v: &mut Vec<Prim>) {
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

pub(super) fn legionary(v: &mut Vec<Prim>) {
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

pub(super) fn pharaoh(v: &mut Vec<Prim>) {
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

/// A raider of the rival tribe: bare chested in white and red paint, hide leggings, a breechcloth, a roach of dyed hair
/// along the crown with one eagle feather, and bone and brass at the throat and arms.
pub(super) fn raider(v: &mut Vec<Prim>) {
    use Bone::*;
    body(
        v,
        &Look {
            torso: Part::Skin,
            pelvis: Part::Bottom,
            sleeve: Part::Skin,
            fore: Part::Skin,
            thigh: Part::Bottom,
            shin: Part::Bottom,
            boot: Part::Boot,
        },
    );
    // breechcloth front and back, with a belt
    v.push(blk(Pelvis, (0.0, -5.0, 7.0), (4.4, 7.6, 0.7), 0.5, Part::Top));
    v.push(blk(Pelvis, (0.0, -5.0, -6.8), (4.4, 7.6, 0.7), 0.5, Part::Top));
    v.push(ell(Pelvis, (0.0, 2.6, 0.0), (10.0, 1.6, 7.0), Part::Leather));
    v.push(blk(Pelvis, (0.0, -9.6, 7.0), (4.4, 0.7, 0.8), 0.3, Part::Accent));
    // war paint: white bands across the chest and a red hand on the belly
    for (y, p) in [(14.0f32, Part::White), (10.6, Part::Red), (7.2, Part::White)] {
        v.push(blk(Torso, (0.0, y, 6.6), (6.4, 0.8, 0.5), 0.3, p));
    }
    v.push(ell(Torso, (-4.4, 11.0, 6.8), (2.0, 2.4, 0.6), Part::Red));
    // bone choker, brass armbands and hide wraps below the knee
    v.push(ell(Torso, (0.0, 17.6, 1.0), (4.6, 1.2, 4.6), Part::Bone));
    sym(v, |s| {
        let ua = Bone::pick(s, UArmL, UArmR);
        let th = Bone::pick(s, ThighL, ThighR);
        vec![
            ell(ua, (0.0, -9.0, 0.0), (4.2, 1.1, 4.2), Part::Accent),
            ell(th, (0.0, -17.0, 0.0), (4.9, 1.0, 4.9), Part::Top),
        ]
    });
    // black hair loose behind, a face striped red across the eyes and white below
    v.push(hair_cap(Part::Hair, 0.3));
    v.push(ell(Head, (0.0, -1.0, -4.8), (6.0, 9.0, 2.8), Part::Hair));
    v.push(blk(Head, (0.0, 8.2, 5.9), (5.4, 0.9, 0.8), 0.3, Part::Red));
    v.push(blk(Head, (0.0, 4.6, 5.6), (4.8, 0.6, 0.7), 0.3, Part::White));
    // the roach: a crest of dyed hair along the crown, front to back
    for k in 0..7 {
        let z = 4.6 - k as f32 * 1.7;
        let h = 3.0 - ((k as f32 - 3.0).abs() * 0.4);
        v.push(cone(Head, (0.0, 13.4, z), (0.0, 13.4 + h + 1.0, z - 0.6), 1.4, 0.8, Part::Red));
    }
    // one eagle feather standing from the back of the crest
    v.push(cone(Head, (0.0, 14.0, -4.0), (1.4, 22.0, -6.4), 1.5, 0.5, Part::White));
    v.push(cone(Head, (1.4, 22.0, -6.4), (1.8, 23.4, -6.8), 1.0, 0.3, Part::Hair));
}

/// A young Maya: a white cotton mantle over one shoulder, a red loincloth with a long front panel, jade collar and ear
/// flares, a headband and a black tail of hair.
pub(super) fn youth(v: &mut Vec<Prim>) {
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
            boot: Part::Boot,
        },
    );
    v.push(blk(Pelvis, (0.0, -6.0, 7.0), (3.4, 10.0, 0.8), 0.5, Part::Bottom));
    v.push(blk(Pelvis, (0.0, -9.0, 7.2), (3.4, 1.2, 0.6), 0.3, Part::Accent));
    v.push(ell(Pelvis, (0.0, 2.6, 0.0), (10.0, 1.6, 7.2), Part::Bottom));
    v.push(ell(Torso, (5.0, 14.0, 0.4), (6.4, 5.0, 7.2), Part::Top));
    v.push(ell(Torso, (0.0, 4.0, -4.6), (9.0, 8.0, 3.0), Part::Top));
    // the jade necklace and ear flares, the headband
    for k in 0..5 {
        v.push(ell(
            Torso,
            (-4.0 + k as f32 * 2.0, 15.8 - (k as f32 - 2.0).abs() * 0.6, 6.4),
            (1.2, 1.2, 1.2),
            Part::Leaf,
        ));
    }
    v.push(ell(Head, (-6.4, 1.0, 0.4), (1.2, 1.6, 1.2), Part::Leaf));
    v.push(ell(Head, (6.4, 1.0, 0.4), (1.2, 1.6, 1.2), Part::Leaf));
    v.push(hair_cap(Part::Hair, 0.4));
    v.push(ell(Head, (0.0, 9.0, 0.0), (6.8, 0.8, 7.0), Part::Accent));
    v.push(cone(Head, (0.0, 2.0, -5.0), (0.0, -14.0, -6.0), 2.6, 1.4, Part::Hair));
}

/// A jaguar warrior of the king's guard (`king`: the tyrant himself, with the plumed headdress, a gold collar and a red
/// cape): bare chest painted over, a jaguar pelt across the shoulders, a spotted headpiece, jade at the ears.
pub(super) fn jaguar(v: &mut Vec<Prim>, king: bool) {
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
            boot: Part::Boot,
        },
    );
    v.push(ell(Pelvis, (0.0, 2.6, 0.0), (10.0, 1.6, 7.2), Part::Over));
    v.push(blk(Pelvis, (0.0, -6.0, 7.0), (3.6, 9.0, 0.8), 0.5, Part::Bottom));
    // the pelt: a spotted mantle over both shoulders
    v.push(ell(Torso, (0.0, 14.6, 0.0), (11.6, 4.2, 7.6), Part::Fur));
    for (x, y, z) in
        [(-6.0, 15.0, 6.8), (-1.5, 16.0, 7.4), (3.0, 15.0, 7.2), (6.4, 14.0, 6.0), (-8.0, 14.0, 3.0), (9.0, 14.0, 2.0)]
    {
        v.push(ell(Torso, (x, y, z), (1.1, 1.1, 0.7), Part::Over));
    }
    // jaguar headpiece: a pelt cap with round ears, spots and teeth over the brow
    v.push(hair_cap(Part::Fur, 0.9));
    v.push(ell(Head, (-4.2, 11.6, 0.0), (1.8, 1.8, 1.4), Part::Fur));
    v.push(ell(Head, (4.2, 11.6, 0.0), (1.8, 1.8, 1.4), Part::Fur));
    v.push(ell(Head, (-2.0, 10.0, 5.6), (1.0, 1.0, 0.8), Part::Over));
    v.push(ell(Head, (2.4, 9.6, 5.4), (1.0, 1.0, 0.8), Part::Over));
    v.push(ell(Head, (-6.4, 1.0, 0.4), (1.2, 1.6, 1.2), Part::Accent));
    v.push(ell(Head, (6.4, 1.0, 0.4), (1.2, 1.6, 1.2), Part::Accent));
    if king {
        // a tall fan of green quetzal plumes, a gold collar, a red cape and gold arm bands
        for k in 0..7 {
            let a = (k as f32 - 3.0) * 0.34;
            v.push(cone(Head, (0.0, 11.0, -1.0), (a.sin() * 16.0, 11.0 + a.cos() * 17.0, -2.0), 1.8, 0.4, Part::Leaf));
        }
        v.push(ell(Head, (0.0, 11.0, 0.0), (6.4, 1.4, 6.6), Part::Gold));
        v.push(ell(Torso, (0.0, 15.4, 0.4), (10.0, 2.2, 7.0), Part::Gold));
        v.push(ell(Torso, (0.0, 6.0, -6.4), (10.6, 12.0, 2.4), Part::Cape));
        sym(v, |s| {
            let ua = Bone::pick(s, UArmL, UArmR);
            vec![cone(ua, (0.0, -3.0, 0.0), (0.0, -7.0, 0.0), 3.8, 3.8, Part::Gold)]
        });
    }
}

/// Arthur: a blue tabard with a gold dragon over a mail shirt, a red cloak, a plain gold crown and a short brown beard.
pub(super) fn king(v: &mut Vec<Prim>, crowned: bool) {
    use Bone::*;
    body(
        v,
        &Look {
            torso: Part::Top,
            pelvis: Part::Top,
            sleeve: Part::Metal,
            fore: Part::Leather,
            thigh: Part::Bottom,
            shin: Part::Bottom,
            boot: Part::Boot,
        },
    );
    // the cloak, hung from two gold clasps with a fur edge at the shoulders
    v.push(blk(Torso, (0.0, 6.0, -7.6), (10.8, 15.0, 0.9), 0.8, Part::Cape).rot(v3(-0.10, 0.0, 0.0)));
    v.push(ell(Torso, (0.0, 18.6, -1.0), (10.4, 2.6, 7.4), Part::Fur));
    // mail collar and shoulders
    v.push(ell(Torso, (0.0, 18.0, 0.0), (8.4, 2.6, 6.2), Part::Metal));
    // the tabard over the skirt of the pelvis, hemmed in gold, with a belt and a dragon on the chest
    v.push(ell(Pelvis, (0.0, -6.0, 0.2), (10.6, 9.4, 7.3), Part::Top));
    v.push(ell(Pelvis, (0.0, -14.0, 0.2), (10.7, 0.9, 7.4), Part::Accent));
    v.push(ell(Torso, (0.0, 1.8, 0.0), (11.5, 2.0, 7.1), Part::Leather));
    v.push(blk(Torso, (0.0, 1.8, 7.0), (2.0, 1.6, 0.8), 0.4, Part::Gold));
    v.push(ell(Torso, (0.0, 11.6, 6.9), (3.2, 3.6, 0.8), Part::Gold));
    v.push(ell(Torso, (0.0, 8.0, 6.9), (1.2, 2.2, 0.7), Part::Gold));
    sym(v, |s| {
        let sh = Bone::pick(s, ShinL, ShinR);
        let fa = Bone::pick(s, FArmL, FArmR);
        vec![
            ell(Torso, (11.4 * s, 16.8, 0.0), (4.8, 2.6, 5.6), Part::Metal),
            ell(Torso, (8.2 * s, 17.4, 2.8), (1.5, 1.5, 1.5), Part::Gold),
            cone(fa, (0.0, -5.0, 0.0), (0.0, -12.2, 0.0), 3.5, 3.1, Part::Leather),
            ell(sh, (0.0, -8.4, 0.0), (4.7, 1.8, 4.7), Part::Leather),
        ]
    });
    // brown hair to the shoulders, a short beard and moustache, a gold crown (once crowned)
    v.push(hair_cap(Part::Hair, 0.4));
    v.push(ell(Head, (0.0, -1.5, -4.6), (5.8, 7.6, 2.6), Part::Hair));
    v.push(ell(Head, (0.0, 2.2, 3.6), (4.6, 3.8, 3.4), Part::Hair));
    v.push(ell(Head, (0.0, 4.6, 5.9), (3.4, 0.9, 1.1), Part::Hair));
    if !crowned {
        return;
    }
    // the crown: a band of gold plates round the brow, with a ring of points (tall ones tipped with a pearl, short ones
    // between) and a red stone at the front and a blue one on each side
    for k in 0..16 {
        let a = k as f32 / 16.0 * 2.0 * PI;
        v.push(
            blk(Head, (7.0 * a.sin(), 10.0, 7.2 * a.cos() - 0.6), (1.9, 1.5, 0.7), 0.4, Part::Gold)
                .rot(v3(0.0, a, 0.0)),
        );
    }
    v.push(ell(Head, (0.0, 11.7, 6.6), (6.2, 0.45, 6.4), Part::Gold));
    for k in 0..8 {
        let a = k as f32 / 8.0 * 2.0 * PI;
        let (x, z) = (7.0 * a.sin(), 7.2 * a.cos() - 0.6);
        let tall = k % 2 == 0;
        let top = if tall { 16.2 } else { 13.8 };
        v.push(cone(Head, (x, 11.2, z), (x, top, z), 1.5, 0.45, Part::Gold));
        if tall {
            v.push(ell(Head, (x, top + 0.5, z), (0.95, 0.95, 0.95), Part::White));
        }
    }
    v.push(ell(Head, (0.0, 10.0, 7.5), (1.2, 1.2, 0.8), Part::Red));
    for s in [1.0, -1.0] {
        v.push(ell(Head, (7.3 * s, 10.0, -0.6), (0.8, 1.1, 1.1), Part::Blue));
    }
}

pub(super) fn hoplite(v: &mut Vec<Prim>) {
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
