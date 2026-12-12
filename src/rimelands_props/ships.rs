//! The ships of the Rimelands: the longship, the ship burial mound, the hull on its slip and the boat shed.

use super::*;

/// A clinker-built longship lying at her berth, seen from a little above so the benches and chests show. `v % 3` the hull
/// (tarred, oak or painted red strakes), `v / 3 % 3` the stem head (a serpent, a beast or a bare post) and the sail's stripes.
pub fn longship(v: u32) -> Sprite {
    let (w, h) = (164, 100);
    let mut cv = Cv::new(w, h);
    let hullc = [[78, 56, 46], [150, 112, 74], [150, 56, 48]][(v % 3) as usize];
    let hp = ramp6(hullc);
    let deck = ramp6([176, 140, 96]);
    let head = (v / 3) % 3;
    let sailc: [Rgb; 3] = [[188, 60, 50], [232, 222, 196], [58, 98, 150]];
    let (cx, wl) = (82.0f32, 76.0f32);
    let half = 70.0f32;
    // the sheer line of the near side, and the keel
    let near = |x: f32| -> f32 {
        let u = ((x - cx) / half).clamp(-1.0, 1.0);
        56.0 - 20.0 * u.abs().powf(2.6)
    };
    let keel = |x: f32| -> f32 {
        let u = ((x - cx) / half).clamp(-1.0, 1.0);
        wl + 1.0 - 22.0 * u.abs().powf(2.4)
    };
    let far = |x: f32| near(x) - 9.0 + ((x - cx) / half).abs().powf(2.0) * 4.0;
    // the far side's inner face and the floor between
    for x in 14..150 {
        let (fy, ny) = (far(x as f32) as i32, near(x as f32) as i32);
        for y in fy..=ny + 1 {
            let t = (y - fy) as f32 / (ny - fy).max(1) as f32;
            let g = vnoise(x as f32 * 0.9, y as f32 * 0.1, v) - 0.5;
            if t < 0.3 {
                put(&mut cv, x, y, &hp, 0.42 + g * 0.2 - 0.06);
            } else {
                put(&mut cv, x, y, &deck, 0.38 + t * 0.16 + g * 0.16);
            }
        }
        cv.set(x, fy - 1, hp[4]);
    }
    // benches, and chests, rolled sail and a mast thwart
    let mut bx = 26;
    while bx < 138 {
        let (fy, ny) = (far(bx as f32) as i32, near(bx as f32) as i32);
        cv.rect(bx, fy + 3, 4, ny - fy - 2, [196, 158, 108]);
        cv.line(bx, fy + 3, bx, ny, [226, 190, 140]);
        cv.line(bx + 3, fy + 4, bx + 3, ny, [120, 86, 60]);
        bx += 14 + ((bx as u32 + v) % 3) as i32;
    }
    for (k, chx) in [38.0f32, 110.0].iter().enumerate() {
        let ny = near(*chx);
        let c = [[130, 90, 58], [96, 76, 70]][(k + v as usize) % 2];
        cv.rect(*chx as i32, ny as i32 - 9, 12, 8, shade(c, 0.9));
        cv.rect(*chx as i32, ny as i32 - 9, 12, 2, shade(c, 1.3));
        cv.line(*chx as i32 + 6, ny as i32 - 9, *chx as i32 + 6, ny as i32 - 2, [60, 52, 52]);
    }
    // the mast, with its yard and a furled sail
    let mx = cx as i32 + 2;
    cv.thick(mx as f32, near(mx as f32) - 2.0, mx as f32, 6.0, 3.2, 2.6, [140, 100, 66]);
    cv.line(mx - 1, 8, mx - 1, near(mx as f32) as i32 - 3, [200, 160, 110]);
    cv.thick(cx - 40.0, 12.0, cx + 44.0, 13.0, 2.0, 2.0, [124, 88, 58]);
    let sail = sailc[((v / 9) % 3) as usize];
    // a furled sail bundle along the yard, striped, with ties
    cv.thick(cx - 36.0, 16.0, cx + 40.0, 16.5, 5.0, 5.0, sail);
    cv.thick(cx - 36.0, 14.5, cx + 40.0, 15.0, 1.4, 1.4, shade(sail, 1.3));
    cv.thick(cx - 36.0, 18.4, cx + 40.0, 18.9, 1.4, 1.4, shade(sail, 0.66));
    let mut tx = cx - 32.0;
    while tx < cx + 40.0 {
        cv.line(tx as i32, 13, tx as i32, 19, [236, 226, 196]);
        tx += 9.0;
    }
    // stays running to the stem and stern
    cv.line(mx, 8, 26, near(26.0) as i32 - 6, [82, 66, 54]);
    cv.line(mx, 8, 140, near(140.0) as i32 - 6, [82, 66, 54]);
    // the hull below the sheer: clinker strakes, lit on top, dark under the lap, and the waterline stain
    for x in 12..152 {
        let (ny, ky) = (near(x as f32), keel(x as f32));
        for y in (ny as i32)..=(ky as i32) {
            let t = (y as f32 - ny) / (ky - ny).max(1.0);
            let strake = (t * 5.2).floor();
            let into = t * 5.2 - strake;
            let mut l = 0.58 - t * 0.2 + (rnd(strake as i32, 2, v) - 0.5) * 0.12 - ((x as f32 - cx) / half) * 0.08;
            l += (vnoise(x as f32 * 0.35, y as f32 * 0.8, v) - 0.5) * 0.14;
            if into > 0.8 {
                l -= 0.22;
            } else if into < 0.14 {
                l += 0.12;
            }
            if t > 0.88 {
                l -= 0.14;
            }
            // the top strake: a pale stripe on the red hull, a dark one on the others
            if t < 0.17 {
                put(
                    &mut cv,
                    x,
                    y,
                    &ramp6(if v % 3 == 2 { [226, 196, 120] } else { [60, 46, 42] }),
                    0.55 + (rnd(x / 3, 1, v) - 0.5) * 0.1,
                );
            } else {
                put(&mut cv, x, y, &hp, l);
            }
        }
        cv.set(x, ny as i32 - 1, hp[5]);
    }
    // rivet heads along each lap
    for x in (14..150).step_by(5) {
        for s in 1..5 {
            let (ny, ky) = (near(x as f32), keel(x as f32));
            let y = ny + (ky - ny) * (s as f32 / 5.2) + 0.5;
            cv.set(x + (s % 2) * 2, y as i32, shade(hullc, 1.4));
        }
    }
    // oar ports along the top strake, one at every bench
    for k in 0..12 {
        let x = 28.0 + k as f32 * 8.6;
        let y = near(x) + 4.0;
        cv.rect(x as i32, y as i32, 3, 2, [24, 18, 20]);
        cv.line(x as i32, y as i32 - 1, x as i32 + 2, y as i32 - 1, hp[5]);
    }
    // the two stems: curving posts whose heads are carved
    for (side, ex) in [(-1.0f32, 12.0f32), (1.0, 152.0)] {
        let by = near(ex) + 4.0;
        let top = by - 24.0 - if side > 0.0 { 6.0 } else { 0.0 };
        let path = [
            (ex, keel(ex) - 2.0),
            (ex + side * 1.0, by - 8.0),
            (ex + side * 2.0, by - 17.0),
            (ex - side * 2.0, top + 3.0),
        ];
        stem(&mut cv, &path, 4.4, 3.0, &|_| hp, v + 3);
        let (hx, hy) = (ex - side * 2.5, top);
        if side > 0.0 {
            match head {
                0 => {
                    // a serpent with a curled neck and open jaw
                    cv.thick(hx, hy + 3.0, hx - 1.0, hy - 4.0, 2.6, 2.0, [204, 160, 80]);
                    cv.ell(hx + 1.0, hy - 6.0, 3.6, 2.4, [214, 170, 88]);
                    cv.line(hx as i32 + 2, hy as i32 - 5, hx as i32 + 6, hy as i32 - 4, [214, 170, 88]);
                    cv.set(hx as i32 + 1, hy as i32 - 7, [24, 20, 24]);
                    cv.set(hx as i32 + 5, hy as i32 - 6, [184, 56, 48]);
                }
                1 => {
                    cv.ell(hx, hy - 3.0, 4.0, 3.2, [186, 78, 56]);
                    cv.poly(&[(hx + 3.0, hy - 5.0), (hx + 8.0, hy - 3.0), (hx + 3.0, hy - 1.0)], [186, 78, 56]);
                    cv.set(hx as i32 + 1, hy as i32 - 4, [250, 240, 210]);
                    cv.line(hx as i32 - 2, hy as i32 - 7, hx as i32 - 1, hy as i32 - 10, [226, 184, 80]);
                }
                _ => {
                    cv.thick(hx, hy + 2.0, hx - 1.0, hy - 6.0, 2.8, 1.6, hp[4]);
                    cv.ell(hx - 1.0, hy - 8.0, 2.0, 2.0, [226, 184, 80]);
                }
            }
        } else {
            // the stern post ends in a curl, picked out in gold
            cv.thick(hx, hy + 2.0, hx - 1.0, hy - 4.0, 2.8, 1.8, hp[4]);
            for k in 0..9 {
                let a = k as f32 * 0.7;
                cv.set(
                    (hx - 1.0 + a.cos() * (1.0 + k as f32 * 0.22)) as i32,
                    (hy - 6.0 + a.sin() * (1.0 + k as f32 * 0.22)) as i32,
                    [220, 176, 84],
                );
            }
        }
    }
    // oars, one hung out of an oar-port every so often, resting on the gunwale
    for k in 0..4 {
        let x = 44.0 + k as f32 * 22.0;
        let y = near(x) + 5.0;
        cv.thick(x, y, x - 5.0, y + 18.0, 1.4, 1.4, [226, 190, 130]);
        cv.thick(x - 5.0, y + 18.0, x - 7.0, y + 24.0, 3.0, 2.0, [196, 156, 100]);
    }
    // a line of foam where the hull meets the water, and her shadow on it
    for x in 14..150 {
        let ky = keel(x as f32) as i32;
        if rnd(x, 7, v) > 0.35 {
            cv.set(x, ky + 1, [232, 242, 244]);
        }
    }
    finish(cv, 82, 76)
}

/// A ship burial: a turfed barrow with the kerb of stones round its foot, the excavated burial chamber in the front with
/// its door of split timbers, and the carved prow of the buried ship curling out of the top. `v % 3` the chamber,
/// the lit pyre torch or the heaped flowers.
pub fn ship_mound(v: u32) -> Sprite {
    let (w, h) = (148, 96);
    let mut cv = Cv::new(w, h);
    let turf = ramp6([92, 144, 72]);
    let kerb = ramp6([138, 138, 144]);
    let wood = ramp6([128, 92, 62]);
    let (cx, base) = (74.0f32, 86.0f32);
    // the dome, lit from the upper left
    lump(&mut cv, cx, base - 28.0, 60.0, 36.0, &turf, v + 3, 0.1, 0.0, 0.0);
    for i in 0..60 {
        let a = rnd(i, 1, v) * TAU;
        let r = rnd(i, 2, v).sqrt();
        let (x, y) = (cx + a.cos() * 52.0 * r, base - 28.0 + a.sin() * 28.0 * r);
        if y < base - 4.0 {
            cv.line(x as i32, y as i32, x as i32, y as i32 - 2, turf[3 + (i % 2) as usize]);
        }
    }
    // the kerb of boulders
    for i in 0..22 {
        let t = i as f32 / 21.0;
        let a = PI * (1.05 + t * 0.9);
        let (x, y) = (cx + a.cos() * 60.0, base - 6.0 - a.sin().abs() * 0.0 + (a.cos().abs() * 0.0));
        let y = y + (t * PI).sin() * 6.0 - 4.0;
        let r = 4.0 + rnd(i, 3, v) * 2.6;
        lump(&mut cv, x, y, r * 1.2, r, &kerb, v + i as u32 * 3, 0.14, -0.04, 0.2);
    }
    // the prow: a carved timber rising out of the turf, curled over at its head
    let (px, py) = (cx - 22.0, base - 52.0);
    let path = [
        (px - 14.0, base - 26.0),
        (px - 6.0, base - 40.0),
        (px, py - 4.0),
        (px + 6.0, py - 18.0),
        (px + 14.0, py - 22.0),
    ];
    stem(&mut cv, &path, 7.0, 4.0, &|_| wood, v + 5);
    for k in 0..14 {
        let a = k as f32 * 0.62;
        let r = 1.0 + k as f32 * 0.32;
        let (sx, sy) = (px + 17.0 + a.cos() * r * 0.6, py - 22.0 + a.sin() * r * 0.6);
        cv.thick(sx, sy, sx + 0.8, sy + 0.8, 2.0, 1.6, [212, 166, 82]);
    }
    cv.set(px as i32 + 8, py as i32 - 16, [250, 240, 210]);
    // carved bands on the prow
    for k in 0..6 {
        let y = base - 24.0 - k as f32 * 4.6;
        cv.line(
            (px - 14.0 + k as f32 * 1.8) as i32,
            y as i32,
            (px - 8.0 + k as f32 * 1.8) as i32,
            y as i32,
            [212, 166, 82],
        );
    }
    // the chamber door: two posts, a lintel and the planks across, with the dark behind
    let dx = cx + 16.0;
    cv.rect(dx as i32 - 2, base as i32 - 28, 22, 24, [30, 24, 26]);
    cv.rect(dx as i32, base as i32 - 26, 18, 22, [14, 10, 14]);
    for k in 0..4 {
        cv.rect(dx as i32 + 1, base as i32 - 24 + k * 5, 16, 3, wood[2 + (k % 2) as usize]);
    }
    cv.rect(dx as i32 - 3, base as i32 - 31, 24, 4, wood[4]);
    cv.line(dx as i32 - 3, base as i32 - 31, dx as i32 + 20, base as i32 - 31, wood[5]);
    for y in (base as i32 - 28)..(base as i32 - 4) {
        cv.set(dx as i32 - 3, y, wood[4]);
        cv.set(dx as i32 + 20, y, wood[1]);
    }
    // the stone steps down to it
    for k in 0..3 {
        cv.rect(dx as i32 - 6 + k * 2, base as i32 - 4 + k * 3, 30 - k * 4, 3, kerb[3 + (k % 2) as usize]);
    }
    match v % 3 {
        0 => {
            // flowers laid on the mound
            for i in 0..16 {
                let x = cx - 40.0 + rnd(i, 4, v) * 60.0;
                let y = base - 38.0 + rnd(i, 5, v) * 20.0;
                cv.set(x as i32, y as i32, [[236, 214, 80], [236, 236, 244], [214, 90, 120]][(i % 3) as usize]);
            }
        }
        1 => {
            // a pair of torches stuck in the turf
            for tx in [cx - 52.0, cx + 50.0] {
                cv.line(tx as i32, base as i32 - 6, tx as i32, base as i32 - 26, [110, 80, 56]);
                cv.ell(tx, base - 28.0, 2.2, 3.2, [236, 140, 44]);
                cv.ell(tx, base - 28.0, 1.0, 1.8, [255, 226, 120]);
            }
        }
        _ => {
            // standing stones: a ring of small ones at the front
            for i in 0..5 {
                let x = cx - 48.0 + i as f32 * 8.0;
                let s = 5.0 + rnd(i, 6, v) * 4.0;
                cv.rect(x as i32, (base - s) as i32 + 2, 3, s as i32, kerb[3]);
                cv.line(x as i32, (base - s) as i32 + 2, x as i32, base as i32 + 2, kerb[5]);
            }
        }
    }
    finish(cv, 74, 86)
}

/// A ship on the slip: the keel laid on blocks, stem and stern posts, frames standing up and strakes already hung. `v % 3`
/// is how far the planking has gone: bare frames, half planked, nearly done. Props, a ladder and chips lie about.
pub fn hull_on_slip(v: u32) -> Sprite {
    let (w, h) = (172, 100);
    let mut cv = Cv::new(w, h);
    let stage = v % 3;
    let wood = ramp6([186, 142, 92]);
    let dark = ramp6([100, 72, 54]);
    let (cx, wl) = (86.0f32, 82.0f32);
    let half = 72.0f32;
    let sheer = |x: f32| -> f32 {
        let u = ((x - cx) / half).clamp(-1.0, 1.0);
        40.0 + 14.0 * u.abs().powf(2.4) - 2.0
    };
    let keel = |x: f32| -> f32 {
        let u = ((x - cx) / half).clamp(-1.0, 1.0);
        wl - 20.0 * u.abs().powf(2.6)
    };
    // the blocks and the keel
    for k in 0..7 {
        let x = 22.0 + k as f32 * 21.0;
        cv.rect(x as i32 - 4, wl as i32 + 2, 9, 8, [120, 90, 66]);
        cv.line(x as i32 - 4, wl as i32 + 2, x as i32 + 4, wl as i32 + 2, [190, 150, 110]);
    }
    // frames: ribs from the keel to the sheer, then planks where the stage says
    for x in 16..156 {
        let (sy, ky) = (sheer(x as f32), keel(x as f32));
        let planked = ((156 - x) as f32 / 140.0 + 0.0).clamp(0.0, 1.0);
        let reach = match stage {
            0 => 0.0,
            1 => 0.5,
            _ => 0.86,
        };
        for y in (sy as i32)..=(ky as i32) {
            let t = (y as f32 - sy) / (ky - sy).max(1.0);
            let rib = (x - 16) % 9 < 2;
            let plank_here = t > 1.0 - reach - (planked - 0.5) * 0.1;
            if plank_here {
                let strake = (t * 6.0).floor();
                let into = t * 6.0 - strake;
                let mut l = 0.6 - t * 0.12
                    + (rnd(strake as i32, 3, v) - 0.5) * 0.14
                    + (vnoise(x as f32 * 0.4, y as f32 * 0.7, v) - 0.5) * 0.14;
                if into > 0.82 {
                    l -= 0.2;
                }
                put(&mut cv, x, y, &wood, l);
            } else if rib {
                put(&mut cv, x, y, &wood, 0.56 - (x - 16) as f32 * 0.001 + (rnd(x, y, v) - 0.5) * 0.1);
            } else if rnd(x, y, 5) > 0.0 && t > 0.0 {
                // the far side: a glimpse of the ribs behind, the dark under the hull
                let inner = (x - 16 + 4) % 9 < 2;
                if inner {
                    put(&mut cv, x, y, &dark, 0.34);
                }
            }
        }
        // the hull's lower edge
        cv.set(x, ky as i32, dark[1]);
    }
    cv.thick(cx - half + 4.0, keel(cx - half + 4.0), cx + half - 4.0, keel(cx + half - 4.0), 3.0, 3.0, dark[3]);
    // posts at the ends, curved
    for (side, ex) in [(-1.0f32, 14.0f32), (1.0, 158.0)] {
        let path = [
            (ex, keel(ex) + 1.0),
            (ex + side * 1.5, keel(ex) - 14.0),
            (ex + side * 0.5, sheer(ex) - 6.0),
            (ex - side * 3.0, sheer(ex) - 16.0),
        ];
        stem(&mut cv, &path, 4.4, 3.4, &|_| wood, v);
    }
    // the shipwright's staging: a pair of trestles and a plank walk along the near side
    for sx in [34.0, 130.0] {
        cv.line(sx as i32, 36, sx as i32 - 6, 90, [112, 82, 60]);
        cv.line(sx as i32 + 6, 36, sx as i32 + 12, 90, [112, 82, 60]);
    }
    cv.rect(26, 34, 112, 3, [156, 118, 80]);
    cv.line(26, 34, 137, 34, [210, 170, 120]);
    // props holding the hull upright
    for k in 0..4 {
        let x = 36.0 + k as f32 * 30.0;
        cv.line(x as i32, (keel(x) + 2.0) as i32, x as i32 + 10 * (k % 2 * 2 - 1), 94, [128, 96, 68]);
    }
    // curls of shavings and a few chips
    for i in 0..40 {
        let x = 10.0 + rnd(i, 1, v) * 150.0;
        let y = 90.0 + rnd(i, 2, v) * 8.0;
        cv.set(x as i32, y as i32, [226, 196, 140]);
        if i % 3 == 0 {
            cv.set(x as i32 + 1, y as i32 - 1, [240, 214, 160]);
        }
    }
    // an adze leaning on the ladder
    cv.line(150, 56, 156, 92, [124, 90, 64]);
    cv.line(146, 58, 152, 94, [124, 90, 64]);
    for k in 0..6 {
        cv.line(147 + k / 2, 62 + k * 5, 152 + k / 2, 63 + k * 5, [160, 120, 84]);
    }
    finish(cv, 86, 92)
}

/// A boat shed, seen from its gable end: the long low roof of turf or planks over a wide mouth open to the shore, a boat's
/// prow showing in the dark, and rollers laid out in front. `v % 3` roof; `v / 3 % 2` the shed's door shut or open.
pub fn naust(v: u32) -> Sprite {
    let mut cv = Cv::new(124, 92);
    let wood = ramp6([96, 70, 54]);
    let seed = v * 5 + 3;
    let open = (v / 3) % 2 == 0;
    let mat = v % 3;
    let pal = match mat {
        0 => ramp6([86, 140, 62]),
        1 => ramp6([108, 82, 62]),
        _ => ramp6([102, 132, 70]),
    };
    // the gable wall on a stone footing, and its tall doorway
    let (x0, x1, wy0, wy1) = (12, 88, 48, 84);
    boards(&mut cv, x0, wy0, x1, wy1, &wood, 4, seed);
    for x in (x0 - 1)..(x1 + 1) {
        for y in (wy1 - 4)..(wy1 + 1) {
            let mut l = 0.48 + (rnd((x + (y - wy1)) / 9, 4, seed) - 0.5) * 0.28;
            if (x + 4) % 9 == 0 || y == wy1 - 4 {
                l -= 0.2;
            }
            put(&mut cv, x, y, &ramp6([128, 126, 130]), l);
        }
    }
    let (dx0, dx1, dy0) = (32, 68, 54);
    if open {
        cv.rect(dx0, dy0, dx1 - dx0, wy1 - dy0, [16, 10, 16]);
        // the prow of the boat rising out of the dark: clinker strakes and a curved stem with a carved head
        for k in 0..6 {
            let y = wy1 - 4 - k * 5;
            cv.thick(
                36.0 + k as f32 * 1.2,
                y as f32,
                66.0 - k as f32 * 2.0,
                y as f32 - 1.0,
                2.4,
                2.4,
                wood[(1 + k % 3) as usize],
            );
            cv.line(37, y - 2, 64, y - 3, wood[5]);
        }
        cv.thick(50.0, wy1 as f32 - 2.0, 52.0, dy0 as f32 + 4.0, 5.0, 3.0, [100, 68, 50]);
        cv.line(48, wy1 - 4, 50, dy0 + 5, [160, 118, 84]);
        cv.ell(53.0, dy0 as f32 + 2.0, 3.0, 2.6, [214, 168, 88]);
        cv.set(54, dy0 + 1, [244, 234, 200]);
    } else {
        // great barn doors, shut, with iron straps
        boards(&mut cv, dx0, dy0, 50, wy1, &ramp6([120, 84, 58]), 4, seed + 1);
        boards(&mut cv, 50, dy0, dx1, wy1, &ramp6([112, 78, 54]), 4, seed + 2);
        cv.line(50, dy0, 50, wy1 - 1, [20, 14, 18]);
        for y in [dy0 + 8, wy1 - 12] {
            cv.rect(dx0, y, dx1 - dx0, 2, [56, 52, 60]);
        }
    }
    cv.rect(dx0 - 3, dy0 - 3, 3, wy1 - dy0 + 3, wood[4]);
    cv.rect(dx1, dy0 - 3, 3, wy1 - dy0 + 3, wood[2]);
    cv.rect(dx0 - 3, dy0 - 5, dx1 - dx0 + 6, 3, wood[5]);
    // the side wall, in shade, running back to the right and up
    let depth = 26i32;
    for px in 0..depth {
        for y in (wy0 - px / 2 + 1)..(wy1 - px / 2 + 1) {
            let x = x1 + px;
            let mut l = 0.27 + (vnoise(x as f32 * 0.9, y as f32 * 0.07, seed + 40) - 0.5) * 0.14;
            if px % 4 == 0 {
                l -= 0.08;
            }
            put(&mut cv, x, y, &wood, l);
        }
    }
    // the roof: the steep gable over the doorway, and the long slope running back beside it, darker
    let (apex, ay) = (50.0f32, 8.0f32);
    for y in (ay as i32)..=wy0 {
        let t = (y as f32 - ay) / (wy0 as f32 - ay);
        let hw = 3.0 + t * 42.0;
        for x in (apex - hw) as i32..=(apex + hw) as i32 {
            let row = (y - ay as i32) / 4;
            let mut l = 0.55 - ((x as f32 - apex) / 48.0) * 0.16
                + (rnd((x + row * 5) / 6, row, seed) - 0.5) * 0.24
                + (vnoise(x as f32 * 0.3, y as f32 * 0.4, seed) - 0.5) * 0.18;
            if (y - ay as i32) % 4 == 3 {
                l -= 0.14;
            }
            put(&mut cv, x, y, &pal, l);
        }
    }
    let side = [
        (apex + 2.0, ay),
        (x1 as f32 + 4.0, wy0 as f32 - 3.0),
        (x1 as f32 + 4.0 + depth as f32, wy0 as f32 - 3.0 - depth as f32 / 2.0),
        (apex + 2.0 + depth as f32, ay - depth as f32 / 2.0),
    ];
    cv.poly(&side, [250, 0, 250]);
    for y in 0..(wy0 + 2) {
        for x in 48..(x1 + 6 + depth) {
            if cv.get(x, y) == Some([250, 0, 250]) {
                let row = (y + (x - 50) / 2) / 4;
                let mut l = 0.38
                    + (rnd((x + row * 5) / 6, row, seed + 3) - 0.5) * 0.2
                    + (vnoise(x as f32 * 0.3, y as f32 * 0.4, seed) - 0.5) * 0.14;
                if (y + (x - 50) / 2) % 4 == 3 {
                    l -= 0.12;
                }
                put(&mut cv, x, y, &pal, l);
            }
        }
    }
    // bargeboards along the gable with a carved cross at the peak
    cv.thick(apex, ay, x0 as f32 - 4.0, wy0 as f32 + 1.0, 3.0, 3.0, wood[3]);
    cv.thick(apex, ay, x1 as f32 + 4.0, wy0 as f32 + 1.0, 3.0, 3.0, wood[2]);
    cv.line(apex as i32, ay as i32 - 2, x0 - 6, wy0 - 1, wood[5]);
    cv.thick(apex, ay, apex - 7.0, ay - 8.0, 2.0, 2.0, wood[3]);
    cv.thick(apex, ay, apex + 7.0, ay - 8.0, 2.0, 2.0, wood[2]);
    cv.line(x1 + 4, wy0 - 3, x1 + 4 + depth, wy0 - 3 - depth / 2, [30, 22, 26]);
    // rollers of logs laid on the shingle in front, a barrel, and oars leaning at the corner
    for k in 0..4 {
        let y = 86 + k;
        cv.rect(34 + k * 2, y, 32 - k * 4, 2, [140, 104, 72]);
        cv.line(34 + k * 2, y, 64 - k * 2, y, [200, 160, 110]);
    }
    cv.rect(2, 66, 8, 16, [124, 88, 58]);
    cv.rect(2, 71, 8, 1, [60, 56, 62]);
    cv.rect(2, 77, 8, 1, [60, 56, 62]);
    cv.line(106, 58, 108, 86, [206, 172, 120]);
    cv.line(109, 58, 111, 86, [206, 172, 120]);
    finish(cv, 50, 86)
}
