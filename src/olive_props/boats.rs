use super::*;

/// A ship moored with her bow to the left, seen from the side; her anchor is the waterline at mid-ship. `v % 3`: 0 a
/// war trireme, long and low, a black hull with a bronze ram, a painted eye, two ranks of oars and a furled sail; 1 a
/// round merchantman, deep-bellied, with a great square sail striped in blue and cream and a steering oar; 2 a cargo ship
/// with a single lateen sail of ochre cloth and a high curved stern.
pub fn penteconter(v: u32) -> Sprite {
    let seed = v * 3 + 41;
    let (tar, wood, cream, bz) = (ramp6([60, 52, 66]), ramp6([150, 104, 64]), ramp6([238, 228, 200]), bronze());
    let (red, bl, ochre) = (red(), blue(), ramp6([212, 164, 70]));
    let mut cv = Cv::new(250, 150);
    let (w0, w1, wl) = (16.0f32, 214.0f32, 106.0f32);
    let round = v % 3 == 1;
    let hull = if v % 3 == 0 { &tar } else { &wood };
    let sheer = |x: f32| -> f32 {
        let t = (x - w0) / (w1 - w0);
        wl - if round { 20.0 } else { 15.0 }
            - 5.0 * (t - 0.5).powi(2) * 4.0
            - t * t * t * if v % 3 == 2 { 32.0 } else { 20.0 }
    };
    let keel = |x: f32| -> f32 {
        let t = (x - w0) / (w1 - w0);
        wl + if round { 9.0 } else { 5.0 } - 6.0 * ((t * 2.0 - 1.0).abs().powi(3)) + if t < 0.06 { -4.0 } else { 0.0 }
    };
    // oars first for the war ship: they are behind the hull on the far side
    if v % 3 == 0 {
        for k in 0..14 {
            let x = 38.0 + k as f32 * 12.5;
            let top = sheer(x);
            cv.thick(x + 5.0, top + 8.0, x - 8.0, wl + 17.0, 1.4, 1.2, wood[1]);
        }
    }
    for x in (w0 as i32 + 6)..(w1 as i32 - 6) {
        cv.rect(x, sheer(x as f32) as i32 - 5, 1, 5, wood[1]);
    }
    for x in (w0 as i32)..=(w1 as i32) {
        let (t, b) = (sheer(x as f32), keel(x as f32));
        for y in t as i32..=b as i32 {
            let k = (y as f32 - t) / (b - t).max(1.0);
            let strake = ((y as f32 - t) / 4.0).floor();
            let mut l = 0.52 - k * 0.24 + (rnd(x / 5, strake as i32, seed) - 0.5) * 0.08;
            if (y as f32 - t) % 4.0 < 1.0 {
                l -= 0.12;
            }
            let pal = if k > 0.78 { &tar } else { hull };
            cv.set(x, y, pal[tone(l, x, y, 0.35)]);
        }
    }
    // a painted band under the rail: meander squares in red and cream
    for x in (w0 as i32 + 8)..(w1 as i32 - 4) {
        let t = sheer(x as f32) as i32;
        let c = if (x / 4) % 2 == 0 { red[3] } else { cream[3] };
        cv.rect(x, t + 1, 1, 3, c);
    }
    for x in (w0 as i32 + 2)..=(w1 as i32) {
        let t = sheer(x as f32) as i32;
        cv.set(x, t - 1, bz[5]);
        cv.set(x, t, bz[3]);
    }
    // the bow: a bronze ram at the waterline (war ship), a cutwater (others), and the great eye
    if v % 3 == 0 {
        cv.thick(w0 + 1.0, wl - 2.0, w0 - 14.0, wl + 3.0, 4.6, 3.0, bz[3]);
        cv.thick(w0 + 1.0, wl - 4.0, w0 - 13.0, wl + 1.0, 1.4, 1.0, bz[5]);
        cv.thick(w0 + 2.0, wl + 2.0, w0 - 12.0, wl + 5.0, 1.4, 1.0, bz[1]);
    } else {
        cv.thick(w0 + 1.0, wl - 6.0, w0 - 6.0, wl - 14.0, 3.6, 2.0, wood[3]);
    }
    let (ex, ey) = (w0 + 16.0, sheer(w0 + 16.0) + 9.0);
    cv.ell(ex, ey, 4.4, 3.4, cream[4]);
    cv.ell(ex, ey, 1.8, 1.8, [24, 36, 84]);
    // the stern: a curved post ending in a curl (aphlaston) or a high horn
    let top = sheer(w1);
    cv.thick(w1 - 2.0, top + 3.0, w1 + 8.0, top - 22.0, 4.0, 3.0, hull[3]);
    cv.thick(w1 + 8.0, top - 22.0, w1 - 2.0, top - 36.0, 3.0, 2.0, hull[3]);
    for k in 0..5 {
        let a = -2.2 + k as f32 * 0.4;
        cv.thick(
            w1 - 2.0,
            top - 36.0,
            w1 - 2.0 + a.cos() * 9.0,
            top - 36.0 - a.sin().abs() * 8.0,
            1.8,
            1.0,
            if k % 2 == 0 { bz[4] } else { red[3] },
        );
    }
    match v % 3 {
        0 => {
            // two ranks of oars against the near hull, the blades dipping, and a furled sail on its yard
            for k in 0..14 {
                let x = 36.0 + k as f32 * 12.5;
                let t = sheer(x);
                cv.thick(x, t + 5.0, x - 12.0, wl + 17.0, 1.8, 1.4, wood[2]);
                cv.rect(x as i32 - 17, wl as i32 + 16, 7, 2, wood[3]);
                cv.set(x as i32, t as i32 + 5, tar[1]);
            }
            let mx = 118.0;
            cv.thick(mx, 14.0, mx, sheer(mx) + 2.0, 3.6, 3.0, wood[2]);
            cv.rect(mx as i32 - 40, 20, 82, 3, wood[1]);
            cv.rect(mx as i32 - 40, 20, 82, 1, wood[4]);
            cv.rect(mx as i32 - 38, 23, 78, 5, cream[2]);
            cv.rect(mx as i32 - 38, 23, 78, 1, cream[4]);
            cv.line(mx as i32, 14, w0 as i32 + 8, sheer(w0 + 8.0) as i32, tar[2]);
            cv.line(mx as i32, 14, w1 as i32 - 8, sheer(w1 - 8.0) as i32, tar[2]);
        }
        1 => {
            // a mast stepped amidships, a great square sail, striped, swelling with the wind
            let mx = 112.0;
            cv.thick(mx, 6.0, mx, sheer(mx) + 2.0, 4.2, 3.4, wood[2]);
            cv.rect(mx as i32 - 44, 12, 90, 3, wood[1]);
            cv.rect(mx as i32 - 44, 12, 90, 1, wood[4]);
            for y in 15..64 {
                let bulge = ((y - 15) as f32 / 49.0 * PI).sin() * 6.0;
                for x in (mx as i32 - 42)..(mx as i32 + 44) {
                    let sx = x as f32 + bulge * ((x as f32 - mx) / 43.0);
                    let stripe = ((x - mx as i32 + 42) / 10) % 3;
                    let pal = if stripe == 1 { &bl } else { &cream };
                    let u = (x as f32 - mx + 42.0) / 86.0;
                    let l = 0.56 - u * 0.15 - ((y - 15) as f32 / 49.0 - 0.5).abs() * 0.08;
                    cv.set(sx as i32, y, pal[tone(l, x, y, 0.3)]);
                }
            }
            // a steering oar over the quarter
            cv.thick(w1 - 10.0, top + 2.0, w1 - 4.0, wl + 20.0, 2.0, 1.4, wood[3]);
            cv.rect(w1 as i32 - 8, wl as i32 + 14, 5, 8, wood[3]);
        }
        _ => {
            // a lateen sail: a long yard slung diagonally from a short mast, a triangle of ochre cloth beneath it
            let mx = 104.0;
            cv.thick(mx, 28.0, mx, sheer(mx) + 2.0, 3.6, 3.0, wood[2]);
            let (a, b) = ((mx - 62.0, sheer(mx - 62.0) - 10.0), (mx + 60.0, 4.0));
            cv.thick(a.0, a.1, b.0, b.1, 2.4, 2.0, wood[3]);
            let pts = [(a.0, a.1), (b.0, b.1), (mx + 8.0, sheer(mx + 8.0) - 8.0)];
            cv.poly_with(&pts, |x, y| {
                let u = (x as f32 - a.0) / 120.0;
                ochre[tone(0.56 - u * 0.16 + if (x + y) % 9 == 0 { -0.06 } else { 0.0 }, x, y, 0.3)]
            });
            cv.line(a.0 as i32, a.1 as i32 + 1, (mx + 8.0) as i32, sheer(mx + 8.0) as i32 - 8, ochre[5]);
        }
    }
    finish(cv, 108, 106)
}

/// A fishing caique drawn up on a beach: a small wooden boat on its keel, a high stem with an eye, a bright painted strake
/// and nets heaped in the bottom. `v % 3`: 0 white hull with a blue strake, 1 red hull with a cream strake, 2 hauled up
/// and turned over, her keel to the sky, with oars laid along her.
pub fn caique(v: u32) -> Sprite {
    let seed = v * 7 + 53;
    let (hull, strake) = match v % 3 {
        0 => (lime(), ramp6([52, 104, 176])),
        1 => (red(), ramp6([238, 226, 190])),
        _ => (ramp6([168, 120, 76]), ramp6([52, 104, 176])),
    };
    let mut cv = Cv::new(96, 54);
    let (x0, x1, base) = (8.0f32, 86.0f32, 44.0f32);
    let sheer = |x: f32| {
        let t = (x - x0) / (x1 - x0);
        base - 15.0 - 5.0 * (t - 0.5).powi(2) * 4.0 - if t < 0.2 { (0.2 - t) * 44.0 } else { 0.0 } - t * t * 6.0
    };
    let keel = |x: f32| {
        let t = (x - x0) / (x1 - x0);
        base - 2.0 - 4.0 * ((t * 2.0 - 1.0).abs().powi(3)).min(1.0)
    };
    let upside = v % 3 == 2;
    for x in x0 as i32..=x1 as i32 {
        let (t, b) = if upside {
            (base - 18.0 + ((x as f32 - 47.0) / 40.0).powi(2) * 10.0, base)
        } else {
            (sheer(x as f32), keel(x as f32))
        };
        for y in t as i32..=b as i32 {
            let k = (y as f32 - t) / (b - t).max(1.0);
            let mut l = 0.60 - k * 0.22 + (rnd(x / 4, (y as f32 / 3.0) as i32, seed) - 0.5) * 0.08;
            if ((y as f32 - t) as i32) % 4 == 0 {
                l -= 0.1;
            }
            let band = (y as f32 - t) > 3.0 && (y as f32 - t) < 6.0;
            let pal = if band { &strake } else { &hull };
            cv.set(x, y, pal[tone(l, x, y, 0.3)]);
        }
    }
    if upside {
        // the keel as a dark plank along the top, and two oars laid alongside
        for x in 10..84 {
            cv.set(x, (base - 18.0 + ((x as f32 - 47.0) / 40.0).powi(2) * 10.0) as i32, [70, 52, 44]);
        }
        cv.thick(14.0, base - 4.0, 82.0, base - 2.0, 1.4, 1.4, [196, 168, 120]);
    } else {
        // the eye at the bow and a heap of nets in the well
        cv.ell(x0 + 12.0, sheer(x0 + 12.0) + 7.0, 3.2, 2.6, [244, 240, 226]);
        cv.ell(x0 + 12.0, sheer(x0 + 12.0) + 7.0, 1.3, 1.3, [24, 36, 84]);
        lump(&mut cv, 50.0, sheer(50.0) - 1.0, 14.0, 4.0, &ramp6([108, 128, 118]), seed, 0.2, 0.0, 0.3);
        cv.rect(x0 as i32 + 18, sheer(x0 + 18.0) as i32 - 1, 60, 1, [236, 226, 196]);
    }
    finish(cv, 48, 44)
}
