use super::*;

/// A trunk from `(x, ground)` up to `(tx, top)` with half-width `w0` at the foot and `w1` at the top, shaded round.
fn trunk(cv: &mut Cv, x: f32, ground: f32, tx: f32, top: f32, w0: f32, w1: f32, pal: &Pal, seed: u32) {
    for y in top as i32..=ground as i32 {
        let t = (ground - y as f32) / (ground - top).max(1.0);
        let c = x + (tx - x) * t.powf(1.4);
        let hw = w0 + (w1 - w0) * t;
        for px in (c - hw).floor() as i32..=(c + hw).ceil() as i32 {
            let u = ((px as f32 + 0.5 - c) / hw.max(0.5)).clamp(-1.0, 1.0);
            let mut l =
                0.42 + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.4 + (rnd(px, y / 2, seed) - 0.5) * 0.08;
            if y % 5 == 0 {
                l -= 0.07;
            }
            cv.set(px, y, pal[tone(l, px, y, 0.4)]);
        }
    }
}

/// A frond: a rib from (`x`, `y`) arching out `len` at angle `a`, with leaflets down both sides.
fn frond(cv: &mut Cv, x: f32, y: f32, a: f32, len: f32, droop: f32, pal: &Pal) {
    let n = 12;
    let mut prev = (x, y);
    for k in 1..=n {
        let t = k as f32 / n as f32;
        let (px, py) = (x + a.cos() * len * t, y + a.sin() * len * t * 0.5 + droop * t * t * len * 0.5);
        cv.line(prev.0 as i32, prev.1 as i32, px as i32, py as i32, pal[if a.cos() < 0.0 { 4 } else { 2 }]);
        if k > 2 {
            let w = (1.0 - t) * len * 0.22 + 2.0;
            for sg in [-1.0f32, 1.0] {
                cv.line(
                    px as i32,
                    py as i32,
                    (px + sg * w * 0.4) as i32,
                    (py + w) as i32,
                    pal[if sg < 0.0 { 3 } else { 1 }],
                );
            }
        }
        prev = (px, py);
    }
}

/// A tree fern (ponga): a slender dark trunk with a crown of arching fronds. `v % 3`: 0 tall; 1 short and broad; 2 two
/// ferns together, one young.
pub fn tree_fern(v: u32) -> Sprite {
    let seed = v * 7 + 3;
    let (bark, leaf) = (ramp6([84, 66, 52]), ramp6([66, 150, 74]));
    let mut cv = Cv::new(150, 150);
    let one = |cv: &mut Cv, x: f32, ground: f32, h: f32, r: f32, seed: u32| {
        trunk(cv, x, ground, x + 1.0, ground - h, 3.5, 2.5, &bark, seed);
        let top = ground - h;
        for k in 0..11 {
            let a = -PI + k as f32 / 10.0 * PI;
            frond(cv, x, top, a, r, 0.9, &leaf);
        }
        for k in 0..3 {
            let a = -PI * 0.35 - k as f32 * 0.4;
            cv.line(x as i32, top as i32, (x + a.cos() * 7.0) as i32, (top + a.sin() * 12.0) as i32, [200, 220, 160]);
        }
    };
    match v % 3 {
        0 => one(&mut cv, 75.0, 140.0, 70.0, 44.0, seed),
        1 => one(&mut cv, 75.0, 140.0, 38.0, 48.0, seed),
        _ => {
            one(&mut cv, 54.0, 140.0, 60.0, 38.0, seed);
            one(&mut cv, 100.0, 142.0, 30.0, 32.0, seed + 1);
        }
    }
    cv.rect(44, 141, 62, 1, [50, 80, 50]);
    finish(cv, 75, 142)
}

/// A kauri: a vast, straight, grey trunk without branches for most of its height, and a dense, rounded crown high above.
/// `v % 3`: 0 tall; 1 with a buttressed foot and a wider crown; 2 younger, with a tall narrow crown.
pub fn kauri(v: u32) -> Sprite {
    let seed = v * 19 + 5;
    let (bark, leaf) = (ramp6([134, 128, 116]), ramp6([54, 118, 66]));
    let mut cv = Cv::new(200, 240);
    let (cx, ground) = (100.0f32, 228.0f32);
    let (h, w, rx) = match v % 3 {
        0 => (160.0, 11.0, 60.0),
        1 => (140.0, 14.0, 72.0),
        _ => (130.0, 8.0, 44.0),
    };
    trunk(&mut cv, cx, ground, cx, ground - h, w * 1.3, w * 0.8, &bark, seed);
    // mottled bark
    for i in 0..60 {
        let (px, py) = (cx - w + rnd(i, 1, seed) * w * 2.0, ground - 6.0 - rnd(i, 2, seed) * (h - 10.0));
        if cv.opaque(px as i32, py as i32) {
            cv.set(px as i32, py as i32, bark[1]);
        }
    }
    let top = ground - h;
    let pads: &[(f32, f32, f32, f32)] = if v % 3 == 2 {
        &[(0.0, 0.0, 0.7, 0.9), (0.0, 36.0, 0.8, 0.8), (-0.15, 66.0, 0.6, 0.6)]
    } else {
        &[
            (-0.5, 16.0, 0.6, 0.8),
            (0.5, 12.0, 0.6, 0.8),
            (0.0, -4.0, 0.8, 1.0),
            (-0.3, 36.0, 0.5, 0.6),
            (0.35, 34.0, 0.5, 0.6),
        ]
    };
    for (i, &(dx, dy, sx, sy)) in pads.iter().enumerate() {
        lump(&mut cv, cx + dx * rx, top + dy, sx * rx * 0.8, sy * rx * 0.5, &leaf, seed + i as u32, 0.16, 0.06, 0.3);
    }
    cv.rect(cx as i32 - 26, ground as i32, 52, 1, [50, 80, 50]);
    finish(cv, cx as i32, ground as i32 + 1)
}

/// A pohutukawa, the coast tree: a thick, gnarled, leaning trunk with aerial roots, and a wide dark crown crowded with
/// red flowers. `v % 3`: 0 leaning left; 1 leaning right; 2 a twin trunk.
pub fn pohutukawa(v: u32) -> Sprite {
    let seed = v * 13 + 7;
    let (bark, leaf) = (ramp6([110, 94, 80]), ramp6([48, 112, 66]));
    let mut cv = Cv::new(200, 160);
    let (cx, ground) = (100.0f32, 148.0f32);
    let lean = match v % 3 {
        0 => -24.0f32,
        1 => 24.0,
        _ => 0.0,
    };
    trunk(&mut cv, cx, ground, cx + lean, ground - 52.0, 9.0, 5.0, &bark, seed);
    if v % 3 == 2 {
        trunk(&mut cv, cx + 6.0, ground, cx + 26.0, ground - 44.0, 6.0, 4.0, &bark, seed + 1);
    }
    let top = ground - 58.0;
    let tx = cx + lean;
    let pads: &[(f32, f32, f32, f32)] = &[
        (-0.7, 8.0, 0.8, 0.7),
        (0.7, 8.0, 0.8, 0.7),
        (0.0, -10.0, 0.9, 0.9),
        (-0.3, 22.0, 0.6, 0.5),
        (0.4, 24.0, 0.6, 0.5),
    ];
    for (i, &(dx, dy, sx, sy)) in pads.iter().enumerate() {
        lump(&mut cv, tx + dx * 54.0, top + dy, sx * 48.0, sy * 28.0, &leaf, seed + 2 + i as u32, 0.16, 0.06, 0.3);
    }
    for i in 0..46 {
        let (px, py) = (tx - 70.0 + rnd(i, 1, seed) * 140.0, top - 34.0 + rnd(i, 2, seed) * 62.0);
        if cv.opaque(px as i32, py as i32) {
            cv.rect(px as i32, py as i32, 2, 2, if i % 3 == 0 { [236, 76, 64] } else { [204, 44, 48] });
        }
    }
    cv.rect(cx as i32 - 22, ground as i32, 44, 1, [50, 80, 50]);
    finish(cv, cx as i32, ground as i32 + 1)
}

/// A coconut palm: a long, curved, ringed trunk and a crown of arching fronds with a cluster of nuts. `v % 3`: 0 leaning
/// right; 1 leaning left; 2 two together.
pub fn coconut(v: u32) -> Sprite {
    let seed = v * 11 + 9;
    let (bark, leaf) = (ramp6([150, 128, 98]), ramp6([72, 148, 66]));
    let mut cv = Cv::new(170, 170);
    let one = |cv: &mut Cv, x: f32, ground: f32, h: f32, lean: f32, seed: u32| {
        trunk(cv, x, ground, x + lean, ground - h, 3.5, 2.5, &bark, seed);
        let (tx, ty) = (x + lean, ground - h);
        for k in 0..9 {
            let a = -PI + k as f32 / 8.0 * PI;
            frond(cv, tx, ty, a, 38.0, 1.3, &leaf);
        }
        for i in 0..3 {
            lump(cv, tx - 2.0 + i as f32 * 3.0, ty + 4.0, 2.4, 2.4, &ramp6([116, 90, 54]), seed + i, 0.04, 0.0, 0.0);
        }
    };
    match v % 3 {
        0 => one(&mut cv, 70.0, 158.0, 100.0, 24.0, seed),
        1 => one(&mut cv, 100.0, 158.0, 94.0, -26.0, seed),
        _ => {
            one(&mut cv, 60.0, 158.0, 96.0, -14.0, seed);
            one(&mut cv, 100.0, 160.0, 74.0, 22.0, seed + 1);
        }
    }
    cv.rect(46, 159, 80, 1, [50, 80, 50]);
    finish(cv, 85, 160)
}
