//! A dead animal, painted for itself: a body flattened on the ground, the neck and head laid out along it, the legs
//! stretched limp on the grass, an X for an eye and the tongue out. One painter with a spec for each species.

use crate::canvas::{Cv, Rgb};
use crate::creatures::{H, Species, W};
use crate::paint::{lump, ramp6};

struct Spec {
    /// Half length and half height of the body lying down.
    body: (f32, f32),
    fur: [Rgb; 6],
    belly: Rgb,
    leg: Rgb,
    hoof: Rgb,
    /// Head half length and half height, and how far the muzzle reaches out.
    head: (f32, f32),
    legs: f32,
}

fn spec(s: Species) -> Spec {
    let ramp = |c: Rgb| ramp6(c);
    match s {
        Species::Sheep => Spec {
            body: (10.5, 6.2),
            fur: ramp([238, 232, 214]),
            belly: [214, 206, 188],
            leg: [70, 58, 54],
            hoof: [36, 30, 30],
            head: (3.8, 3.0),
            legs: 7.0,
        },
        Species::Deer => Spec {
            body: (11.0, 5.4),
            fur: ramp([178, 122, 72]),
            belly: [222, 192, 150],
            leg: [128, 86, 54],
            hoof: [48, 36, 32],
            head: (4.6, 2.8),
            legs: 10.0,
        },
        Species::Hare | Species::Shark | Species::Wild(_) => Spec {
            body: (6.4, 3.6),
            fur: ramp([156, 120, 84]),
            belly: [226, 212, 190],
            leg: [132, 100, 70],
            hoof: [70, 54, 44],
            head: (3.0, 2.4),
            legs: 5.0,
        },
        Species::Bison => Spec {
            body: (14.0, 8.6),
            fur: ramp([100, 70, 50]),
            belly: [96, 68, 50],
            leg: [74, 52, 40],
            hoof: [30, 24, 22],
            head: (5.6, 4.6),
            legs: 9.0,
        },
        Species::Horse => Spec {
            body: (12.0, 6.2),
            fur: ramp([204, 170, 118]),
            belly: [226, 204, 160],
            leg: [150, 120, 84],
            hoof: [44, 38, 40],
            head: (6.0, 3.0),
            legs: 11.0,
        },
        Species::Goat => Spec {
            body: (9.0, 5.2),
            fur: ramp([226, 220, 204]),
            belly: [204, 198, 182],
            leg: [86, 74, 68],
            hoof: [38, 32, 30],
            head: (3.8, 2.8),
            legs: 7.5,
        },
        Species::Wolf => Spec {
            body: (10.0, 5.2),
            fur: ramp([132, 130, 136]),
            belly: [208, 202, 192],
            leg: [96, 94, 102],
            hoof: [30, 28, 32],
            head: (5.2, 3.2),
            legs: 8.5,
        },
        Species::Bear => Spec {
            body: (12.5, 7.4),
            fur: ramp([116, 80, 54]),
            belly: [108, 76, 52],
            leg: [76, 54, 40],
            hoof: [40, 30, 26],
            head: (5.0, 4.0),
            legs: 8.0,
        },
    }
}

/// Half sizes of the body and the head lying down, for the bones that are left of it.
pub fn sizes(s: Species) -> ((f32, f32), (f32, f32)) {
    let sp = spec(s);
    (sp.body, sp.head)
}

fn cross(cv: &mut Cv, x: i32, y: i32) {
    for (dx, dy) in [(-1, -1), (1, -1), (0, 0), (-1, 1), (1, 1)] {
        cv.set(x + dx, y + dy, [24, 18, 20]);
    }
}

/// The dead animal facing right, resting on its side with the ground at the bottom of the picture.
pub fn carcass(s: Species) -> Cv {
    let sp = spec(s);
    let mut cv = Cv::new(W, H);
    let ground = 41.0f32;
    let (rx, ry) = sp.body;
    let (cx, cy) = (26.0f32, ground - ry * 0.85);
    let fur = &sp.fur;
    // the far legs: just their tips show behind the belly, resting on the grass
    for (x, dx) in [(cx + rx * 0.5, 4.0f32), (cx - rx * 0.55, -4.0)] {
        cv.thick(x, cy + ry * 0.4, x + dx, ground - 0.5, 2.0, 1.6, [sp.leg[0] / 2, sp.leg[1] / 2, sp.leg[2] / 2]);
    }
    // the tail lies behind the haunch
    match s {
        Species::Horse => {
            cv.thick(cx - rx + 1.0, cy, cx - rx - 5.0, ground - 0.5, 2.6, 1.6, [44, 38, 40]);
        }
        Species::Hare => lump(&mut cv, cx - rx - 0.5, cy - 0.5, 1.8, 1.8, &ramp6([240, 236, 228]), 3, 0.05, 0.1, 0.0),
        _ => cv.thick(cx - rx + 1.0, cy - 0.5, cx - rx - 3.0, cy + 2.0, 1.8, 1.0, fur[2]),
    }
    // neck, then the head laid along the ground
    let (hrx, hry) = sp.head;
    let hx = cx + rx + hrx * 0.7;
    let hy = ground - hry - 0.5;
    cv.thick(cx + rx * 0.5, cy, hx - hrx * 0.3, hy, ry * 1.5, hry * 1.7, fur[3]);
    // the body: a flat lump with a lighter belly edge and a darker back
    lump(&mut cv, cx, cy, rx, ry, fur, 5, 0.06, 0.0, 0.14);
    cv.ell(cx + 1.0, cy + ry * 0.62, rx * 0.8, ry * 0.3, sp.belly);
    lump(&mut cv, cx - rx * 0.45, cy - ry * 0.1, rx * 0.5, ry * 0.8, fur, 9, 0.08, -0.05, 0.12);
    // the near legs stretched out limp on the grass: the forelegs forward, the hind legs back, one knee bent
    for (x0, dx, bend) in [
        (cx + rx * 0.6, 1.0f32, 0.0f32),
        (cx + rx * 0.2, 0.7, 2.0),
        (cx - rx * 0.5, -1.0, 0.0),
        (cx - rx * 0.8, -0.7, 2.0),
    ] {
        let root = (x0, cy + ry * 0.55);
        let knee = (x0 + dx * sp.legs * 0.5, ground - 3.0 + bend);
        let foot = (x0 + dx * sp.legs, ground - 0.8);
        cv.thick(root.0, root.1, knee.0, knee.1, 2.4, 2.0, sp.leg);
        cv.thick(knee.0, knee.1, foot.0, foot.1, 2.0, 1.5, sp.leg);
        cv.rect(foot.0 as i32 - 1, foot.1 as i32 - 1, 3, 2, sp.hoof);
    }
    // head, muzzle, ear and the X eye with the tongue out
    lump(&mut cv, hx, hy, hrx, hry, fur, 6, 0.04, 0.0, 0.05);
    let muzzle = match s {
        Species::Sheep | Species::Goat => ramp6([66, 54, 50]),
        Species::Bear => ramp6([178, 142, 106]),
        _ => ramp6([sp.belly[0], sp.belly[1], sp.belly[2]]),
    };
    lump(&mut cv, hx + hrx * 0.85, hy + hry * 0.25, hrx * 0.62, hry * 0.7, &muzzle, 3, 0.04, 0.0, 0.0);
    cv.rect((hx + hrx * 1.35) as i32, (hy + hry * 0.1) as i32, 2, 2, [34, 26, 28]);
    lump(&mut cv, hx - hrx * 0.45, hy - hry * 0.9, 1.9, 1.3, fur, 2, 0.0, -0.1, 0.0);
    cross(&mut cv, (hx + hrx * 0.2) as i32, (hy - hry * 0.2) as i32);
    let tongue = ((hx + hrx * 1.1) as i32, (hy + hry * 0.9) as i32);
    cv.rect(tongue.0, tongue.1, 3, 2, [214, 100, 112]);
    // species marks
    match s {
        Species::Deer => {
            for i in 0..9 {
                let (x, y) = (
                    cx - rx * 0.7 + crate::canvas::rnd(i, 3, 4) * rx * 1.4,
                    cy - ry * 0.8 + crate::canvas::rnd(i, 5, 4) * ry,
                );
                cv.set(x as i32, y as i32, [236, 212, 176]);
            }
            // the antlers lie along the ground beside the head
            for k in 0..2 {
                let x = hx - 1.0 + k as f32 * 2.0;
                cv.thick(x, hy - hry, x + 6.0, hy - hry - 3.0 + k as f32 * 2.0, 1.0, 0.8, [226, 214, 176]);
                cv.thick(x + 3.0, hy - hry - 1.5, x + 4.0, hy - hry - 4.5, 0.8, 0.6, [226, 214, 176]);
            }
        }
        Species::Bison => {
            lump(&mut cv, cx + rx * 0.4, cy - ry * 0.7, rx * 0.5, ry * 0.65, &ramp6([118, 84, 54]), 8, 0.1, 0.0, 0.2);
            cv.thick(hx - 1.0, hy - hry, hx + 2.0, hy - hry - 4.0, 1.6, 1.0, [226, 214, 178]);
        }
        Species::Horse => {
            cv.thick(cx + rx * 0.2, cy - ry * 0.9, hx - 2.0, hy - hry * 0.8, 2.4, 1.6, [52, 44, 46]);
        }
        Species::Goat => {
            cv.thick(hx - 1.0, hy - hry, hx - 6.0, hy - hry - 2.0, 1.6, 0.8, [196, 176, 130]);
            cv.thick(hx + hrx * 0.7, hy + hry * 0.6, hx + hrx * 0.7, hy + hry + 2.0, 1.4, 0.8, sp.fur[4]);
        }
        Species::Hare => {
            cv.thick(hx - 1.0, hy - hry, hx - 8.0, hy - hry + 1.0, 1.8, 1.0, fur[2]);
        }
        _ => {}
    }
    cv
}
