//! What is left of a butchered animal: a dark stain on the grass, the spine with a fan of ribs, the skull and a few long
//! bones, all lit from the upper left like everything else. One painter, scaled by the species' size.

use crate::canvas::{Cv, Rgb};
use crate::creatures::{H, Species, W};
use crate::paint::{lump, ramp6};

/// A rib: a thin arch standing up from the spine and bulging forwards, lit on its left edge.
fn rib(cv: &mut Cv, x: f32, y: f32, h: f32, bulge: f32, bone: &[Rgb; 6]) {
    let pt = |a: f32| (x + bulge * a.cos() * 1.0, y - h * (0.5 - 0.5 * a.sin()));
    let mut last = pt(-std::f32::consts::FRAC_PI_2);
    for i in 1..=10 {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 / 10.0 * std::f32::consts::PI;
        let p = pt(a);
        cv.thick(last.0 + 0.4, last.1, p.0 + 0.4, p.1, 1.2, 1.2, bone[1]);
        cv.thick(last.0, last.1, p.0, p.1, 1.0, 1.0, bone[4]);
        last = p;
    }
}

/// A long bone lying on the ground with a knob at each end.
fn long_bone(cv: &mut Cv, x0: f32, y0: f32, x1: f32, y1: f32, bone: &[Rgb; 6]) {
    cv.thick(x0, y0 + 0.6, x1, y1 + 0.6, 1.8, 1.8, bone[1]);
    cv.thick(x0, y0, x1, y1, 1.6, 1.6, bone[3]);
    cv.thick(x0 + 0.3, y0 - 0.5, x1 - 0.3, y1 - 0.5, 0.8, 0.8, bone[5]);
    for (x, y) in [(x0, y0), (x1, y1)] {
        lump(cv, x, y - 0.3, 1.5, 1.4, bone, 2, 0.05, 0.05, 0.0);
    }
}

pub fn bones(s: Species) -> Cv {
    let ((rx, ry), (hrx, hry)) = crate::carcass::sizes(s);
    let mut cv = Cv::new(W, H);
    let bone = ramp6([234, 224, 200]);
    let ground = 41.0f32;
    let (cx, spine) = (26.0f32, ground - 2.5);
    // the stain where it lay, drying dark red-brown on the grass
    cv.ell(cx + 1.0, ground - 1.5, rx * 1.05, ry * 0.42 + 1.2, [88, 40, 38]);
    cv.ell(cx + 0.0, ground - 1.8, rx * 0.85, ry * 0.3 + 0.8, [112, 50, 44]);
    // the far ribs, darker, behind the spine
    let n = ((rx * 0.4).round() as i32).clamp(3, 5);
    let span = rx * 1.3;
    for i in 0..n {
        let x = cx - rx * 0.5 + span * i as f32 / n as f32;
        let k = 1.0 - ((i as f32 / (n - 1) as f32) - 0.45).abs();
        rib(
            &mut cv,
            x - 2.0,
            spine - 0.5,
            ry * (0.9 + 0.5 * k),
            2.0,
            &bone.map(|c| [c[0] / 2, c[1] / 2 + 6, c[2] / 2 + 10]),
        );
    }
    // the spine: a row of knuckles
    cv.thick(cx - rx - 1.0, spine, cx + rx * 0.7, spine, 1.8, 1.8, bone[3]);
    let mut x = cx - rx - 1.0;
    while x < cx + rx * 0.7 {
        lump(&mut cv, x, spine - 0.4, 1.1, 1.0, &bone, x as u32, 0.05, 0.02, 0.0);
        x += 2.2;
    }
    // the near ribs, in front
    for i in 0..n {
        let x = cx - rx * 0.5 + span * i as f32 / n as f32;
        let k = 1.0 - ((i as f32 / (n - 1) as f32) - 0.45).abs();
        rib(&mut cv, x, spine, ry * (1.0 + 0.7 * k), 2.6, &bone);
    }
    // the pelvis at the tail end
    lump(&mut cv, cx - rx - 1.5, spine - 1.2, 2.4, 2.0, &bone, 5, 0.1, -0.02, 0.0);
    // a few long bones scattered beside it
    let l = (rx * 0.55).max(3.5);
    long_bone(&mut cv, cx - rx * 0.6, ground - 0.6, cx - rx * 0.6 + l, ground - 1.4, &bone);
    long_bone(&mut cv, cx + rx * 0.2, ground + 0.8, cx + rx * 0.2 + l * 0.9, ground + 0.2, &bone);
    // the skull a little way off, with its horns and the dark eye socket
    let (hx, hy) = (cx + rx + hrx + 1.5, ground - hry * 0.9);
    match s {
        Species::Deer => {
            for d in [-1.0f32, 1.0] {
                cv.thick(hx - 1.0, hy - hry * 0.7, hx - 1.0 + d * 1.5, hy - hry - 4.5, 1.2, 0.8, bone[3]);
                cv.thick(hx - 1.0 + d * 1.5, hy - hry - 3.0, hx + 1.5 + d * 2.5, hy - hry - 5.5, 1.0, 0.7, bone[4]);
            }
        }
        Species::Goat | Species::Bison => {
            cv.thick(hx - 2.0, hy - hry * 0.7, hx - 5.0, hy - hry - 2.5, 1.8, 0.8, bone[2]);
            cv.thick(hx + 1.0, hy - hry * 0.7, hx + 3.5, hy - hry - 2.5, 1.8, 0.8, bone[3]);
        }
        _ => {}
    }
    lump(&mut cv, hx, hy, hrx * 0.85, hry * 0.95, &bone, 9, 0.05, 0.0, 0.0);
    // the long muzzle and the jaw
    cv.thick(hx + hrx * 0.4, hy + 0.5, hx + hrx * 1.2, hy + hry * 0.5, hry * 0.9, hry * 0.6, bone[3]);
    cv.thick(hx - 0.5, hy + hry * 0.8, hx + hrx * 1.1, hy + hry * 0.9, 0.9, 0.9, bone[1]);
    cv.rect((hx - hrx * 0.1) as i32, (hy - hry * 0.3) as i32, 2, 2, [38, 28, 30]);
    cv.rect((hx + hrx * 1.0) as i32, (hy + hry * 0.1) as i32, 1, 1, [58, 42, 40]);
    cv.outline(0.5);
    cv
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `BN_BONES=/tmp/bones.ppm cargo test --release dump_bones`: every species' bones, enlarged, on grass.
    #[test]
    fn dump_bones() {
        let Ok(path) = std::env::var("BN_BONES") else { return };
        let all = [
            Species::Sheep,
            Species::Deer,
            Species::Hare,
            Species::Bison,
            Species::Horse,
            Species::Goat,
            Species::Bear,
        ];
        let (k, w, h) = (6usize, W as usize, H as usize);
        let mut out = vec![[96u8, 140, 70]; all.len() * w * h * k * k];
        for (n, s) in all.iter().enumerate() {
            let cv = bones(*s).graded();
            for y in 0..h * k {
                for x in 0..w * k {
                    if let Some(c) = cv.get((x / k) as i32, (y / k) as i32) {
                        if cv.opaque((x / k) as i32, (y / k) as i32) {
                            out[y * all.len() * w * k + n * w * k + x] = c;
                        }
                    }
                }
            }
        }
        let mut b = format!("P6\n{} {}\n255\n", all.len() * w * k, h * k).into_bytes();
        for c in out {
            b.extend_from_slice(&c);
        }
        std::fs::write(path, b).unwrap();
    }
}
