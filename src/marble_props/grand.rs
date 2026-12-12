use super::*;

/// A tall lighthouse on a mole: a round tower that narrows as it rises, a gallery with a railing, and a glazed lamp room
/// under a cap. `v % 3`: 0 a white tower with a red top, 1 a tower in red and white bands, 2 a stone tower on a brick
/// foot with a bronze cap. The lamp burns about 145 pixels above the foot.
pub fn pharos(v: u32) -> Sprite {
    let seed = v * 13 + 21;
    let (tr, br, bz) = (travertine(), brick(), bronze());
    let (white, red) = (ramp6([240, 236, 226]), ramp6([196, 62, 50]));
    let mut s = Sc::new(150, 230, 75, 214);
    // the foot: a low slab base the tower stands on
    s.block((-32.0, 32.0), (-4.0, 44.0), (0.0, 6.0), &tr, Skin::Slabs(14.0, 5.0), seed);
    let (xs, ys) = (20.0f32, -10.0f32);
    let (h, r0, r1) = (118.0f32, 20.0f32, 12.0f32);
    let band = |z: f32| -> &Pal {
        match v % 3 {
            0 => {
                if z > h * 0.74 {
                    &red
                } else {
                    &white
                }
            }
            1 => {
                if (z / 24.0) as i32 % 2 == 0 {
                    &red
                } else {
                    &white
                }
            }
            _ => {
                if z < 26.0 {
                    &br
                } else {
                    &tr
                }
            }
        }
    };
    // the shaft, a stack of thin drums each a little narrower than the last, so that it tapers smoothly
    let mut z = 0.0f32;
    while z < h {
        let r = r0 + (r1 - r0) * z / h;
        let sk = if v % 3 == 2 && z >= 26.0 {
            Skin::Ashlar(12.0, 6.0)
        } else if v % 3 == 2 {
            Skin::Brick
        } else {
            Skin::Plaster
        };
        s.drum_c(xs, ys - 6.0 - z, r, r * FLAT, 0.0, 4.0, band(z), sk, seed + z as u32, (-1.0, 1.0));
        z += 3.0;
    }
    let (cx, cy) = (s.ox + xs, s.oy + ys);
    // the door, at the foot of the south side, and slit windows above it
    let fy = cy - 6.0 + r0 * FLAT;
    s.cv.rect(cx as i32 - 7, fy as i32 - 30, 14, 31, tr[5]);
    s.cv.rect(cx as i32 - 6, fy as i32 - 29, 12, 30, [34, 26, 40]);
    for (x, y) in [(-6, -30), (5, -30), (-6, -29), (5, -29)] {
        s.cv.clear(cx as i32 + x, fy as i32 + y);
    }
    for zz in [52.0f32, 84.0] {
        let r = r0 + (r1 - r0) * zz / h;
        let wy = cy - 6.0 - zz + r * FLAT;
        s.cv.rect(cx as i32 - 2, wy as i32 - 5, 4, 9, [30, 24, 44]);
        s.cv.rect(cx as i32 - 2, wy as i32 - 5, 4, 1, [96, 90, 110]);
    }
    // the gallery: a deep ring under a platform with a railing round its edge
    let zg = 6.0 + h;
    let rg = r1 + 5.0;
    s.drum_c(xs, ys - zg, rg, rg * FLAT, 0.0, 3.0, &tr, Skin::Polished, seed, (-1.0, 1.0));
    let gy = cy - zg - 3.0;
    for py in (gy - rg * FLAT).floor() as i32..=(gy + rg * FLAT).ceil() as i32 {
        for px in (cx - rg).floor() as i32..=(cx + rg).ceil() as i32 {
            let (u, w) = ((px as f32 + 0.5 - cx) / rg, (py as f32 + 0.5 - gy) / (rg * FLAT));
            let q = u * u + w * w;
            if q <= 1.0 {
                s.cv.set(px, py, if q > 0.8 { tr[5] } else { tr[4] });
            }
        }
    }
    let rail = [58, 52, 66];
    for k in 0..=10 {
        let a = std::f32::consts::PI * k as f32 / 10.0;
        let (px, py) = (cx + (rg - 1.0) * a.cos(), gy + (rg - 1.0) * FLAT * a.sin());
        s.cv.rect(px as i32, py as i32 - 5, 1, 6, rail);
        s.cv.rect(px as i32, py as i32 - 6, 1, 1, tr[5]);
    }
    // the lamp room: glass between thin posts, then a cap with a ball on top
    let zl = zg + 3.0;
    let glass = ramp6([246, 222, 140]);
    s.drum_c(xs, ys - zl, 8.0, 8.0 * FLAT, 0.0, 15.0, &glass, Skin::Plaster, seed, (-1.0, 1.0));
    for u in [-1.0f32, -0.5, 0.0, 0.5, 1.0] {
        let x = cx + u * 7.6;
        let ytop = cy - zl - 15.0 + 8.0 * FLAT * (1.0 - u * u).sqrt();
        let ybot = cy - zl + 8.0 * FLAT * (1.0 - u * u).sqrt();
        s.cv.rect(x as i32, ytop as i32, 1, (ybot - ytop) as i32 + 1, rail);
    }
    let cap = if v % 3 == 2 { bz } else { red };
    s.cv.rect(cx as i32 - 10, (cy - zl - 17.0) as i32, 21, 3, cap[4]);
    s.cv.rect(cx as i32 - 10, (cy - zl - 17.0) as i32, 21, 1, cap[5]);
    lump(&mut s.cv, cx, cy - zl - 18.0, 10.0, 8.0, &cap, seed + 7, 0.04, 0.0, 0.0);
    s.cv.rect(cx as i32, (cy - zl - 30.0) as i32, 1, 5, rail);
    s.cv.rect(cx as i32 - 1, (cy - zl - 32.0) as i32, 3, 3, bz[5]);
    s.finish()
}

/// A Roman warship moored with her bow to the left, seen from the side. Her anchor is the waterline at mid-ship.
pub fn galley(v: u32) -> Sprite {
    let seed = v * 3 + 17;
    let (wood, tar, cream, bz) = (ramp6([138, 98, 64]), ramp6([62, 48, 52]), ramp6([236, 224, 192]), bronze());
    let red = ramp6(CLOTH[(v % 3) as usize]);
    let mut cv = Cv::new(230, 130);
    let (w0, w1, wl) = (14.0f32, 200.0f32, 92.0f32);
    // the sheer line (top of the hull) and the keel line, as functions of x
    let sheer = |x: f32| -> f32 {
        let t = (x - w0) / (w1 - w0);
        wl - 18.0 - 6.0 * (t - 0.5).powi(2) * 4.0 - (t * t * t) * 20.0
    };
    let keel = |x: f32| -> f32 {
        let t = (x - w0) / (w1 - w0);
        wl + 5.0 - 5.0 * ((t * 2.0 - 1.0).abs().powi(3)) + if t < 0.06 { -4.0 } else { 0.0 }
    };
    // the far side: rail, benches and rowers' loops show above the near rail
    for x in (w0 as i32 + 6)..(w1 as i32 - 6) {
        let top = sheer(x as f32) - 5.0;
        cv.rect(x, top as i32, 1, 5, wood[1]);
    }
    // shields hung on the near rail, alternately red and cream
    // the near hull: lit planking lowering to tarred wale under the waterline
    for x in (w0 as i32)..=(w1 as i32) {
        let (t, b) = (sheer(x as f32), keel(x as f32));
        for y in t as i32..=b as i32 {
            let k = (y as f32 - t) / (b - t).max(1.0);
            let strake = ((y as f32 - t) / 4.0).floor();
            let mut l = 0.58 - k * 0.30 + (rnd(x / 5, strake as i32, seed) - 0.5) * 0.08;
            if (y as f32 - t) % 4.0 < 1.0 {
                l -= 0.12;
            }
            let pal = if k > 0.74 { &tar } else { &wood };
            cv.set(x, y, pal[tone(l, x, y, 0.35)]);
        }
    }
    // a painted band under the rail, red and cream squares
    for x in (w0 as i32 + 8)..(w1 as i32 - 4) {
        let t = sheer(x as f32);
        let c = if (x / 5) % 2 == 0 { red[3] } else { cream[3] };
        cv.rect(x, t as i32 + 1, 1, 3, c);
        cv.set(x, t as i32 + 1, if (x / 5) % 2 == 0 { red[4] } else { cream[5] });
    }
    // the rail itself, gilt
    for x in (w0 as i32 + 2)..=(w1 as i32) {
        let t = sheer(x as f32) as i32;
        cv.set(x, t - 1, bz[5]);
        cv.set(x, t, bz[3]);
    }
    // the ram: a bronze beak at the waterline with three blades, and the painted eye above it
    cv.thick(w0 + 1.0, wl - 3.0, w0 - 12.0, wl + 2.0, 4.6, 3.0, bz[3]);
    cv.thick(w0 + 1.0, wl - 5.0, w0 - 11.0, wl, 1.4, 1.0, bz[5]);
    cv.thick(w0 + 2.0, wl + 1.0, w0 - 10.0, wl + 4.0, 1.4, 1.0, bz[1]);
    cv.ell(w0 + 14.0, sheer(w0 + 14.0) + 8.0, 4.0, 3.0, cream[4]);
    cv.ell(w0 + 14.0, sheer(w0 + 14.0) + 8.0, 1.6, 1.6, [30, 40, 90]);
    // the stern post curling up and over, ending in a fan of feathers
    cv.thick(w1 - 2.0, sheer(w1) + 3.0, w1 + 8.0, sheer(w1) - 20.0, 4.0, 3.0, wood[3]);
    cv.thick(w1 + 8.0, sheer(w1) - 20.0, w1, sheer(w1) - 34.0, 3.0, 2.0, wood[3]);
    for k in 0..6 {
        let a = -2.4 + k as f32 * 0.42;
        cv.thick(
            w1,
            sheer(w1) - 34.0,
            w1 + a.cos() * 11.0,
            sheer(w1) - 34.0 - a.sin().abs() * 9.0,
            2.0,
            1.2,
            if k % 2 == 0 { bz[4] } else { red[3] },
        );
    }
    // oars: two ranks, the loops on the rail and the blades dipping in the water
    for k in 0..11 {
        let x = 40.0 + k as f32 * 13.5;
        let top = sheer(x);
        cv.thick(x, top + 5.0, x - 13.0, wl + 14.0, 1.8, 1.4, wood[2]);
        cv.line(x as i32, top as i32 + 5, x as i32 - 13, wl as i32 + 14, wood[4]);
        cv.rect(x as i32 - 17, wl as i32 + 13, 7, 2, wood[3]);
        cv.set(x as i32, top as i32 + 5, tar[1]);
        if k % 2 == 0 {
            cv.thick(x + 3.0, top + 10.0, x - 9.0, wl + 14.0, 1.4, 1.2, wood[1]);
        }
    }
    // mast and yard with a striped square sail
    let mx = 108.0;
    cv.thick(mx, 10.0, mx, sheer(mx) + 2.0, 3.8, 3.0, wood[2]);
    cv.line(mx as i32 - 1, 10, mx as i32 - 1, sheer(mx) as i32, wood[4]);
    cv.rect(mx as i32 - 36, 14, 74, 3, wood[1]);
    cv.rect(mx as i32 - 36, 14, 74, 1, wood[4]);
    for y in 17..50 {
        let bulge = ((y - 17) as f32 / 33.0 * PI).sin() * 4.0;
        for x in (mx as i32 - 34)..(mx as i32 + 36) {
            let sx = x as f32 + bulge * ((x as f32 - mx) / 35.0);
            let stripe = ((x - mx as i32 + 34) / 9) % 2 == 0;
            let pal = if stripe { &cream } else { &red };
            let u = (x as f32 - mx + 34.0) / 70.0;
            let mut l = 0.55 - u * 0.14 - ((y - 17) as f32 / 33.0 - 0.5).abs() * 0.08;
            if (x - mx as i32 + 34) % 9 == 8 {
                l -= 0.1;
            }
            cv.set(sx as i32, y, pal[tone(l, x, y, 0.3)]);
        }
    }
    cv.line(mx as i32, 10, w0 as i32 + 6, sheer(w0 + 6.0) as i32, tar[2]);
    cv.line(mx as i32, 10, w1 as i32 - 6, sheer(w1 - 6.0) as i32, tar[2]);
    cv.rect(mx as i32 - 3, 5, 7, 6, bz[3]);
    cv.rect(mx as i32 - 3, 5, 7, 1, bz[5]);
    // a bronze lantern on the stern
    let _ = v;
    finish(cv, 100, 96)
}

/// Where the lamp of a lighthouse burns, relative to its anchor: (right, up).
pub fn beacon_at(_v: u32) -> (f32, f32) {
    (20.0, 145.0)
}
