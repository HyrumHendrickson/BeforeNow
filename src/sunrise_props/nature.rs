use super::*;

/// Draw a trunk from the ground at `cx` up to `top`, swaying by `sway` and leaning, with bark lit on the left.
fn trunk(cv: &mut Cv, cx: f32, ground: f32, top: f32, w: f32, sway: f32, bark: &Pal, seed: u32) {
    for y in top as i32..ground as i32 {
        let t = (ground - y as f32) / (ground - top);
        let x = cx + (t * 5.0 + seed as f32).sin() * sway * t;
        let hw = w * (1.0 - t * 0.4);
        for px in (x - hw).floor() as i32..=(x + hw).ceil() as i32 {
            let u = ((px as f32 + 0.5 - x) / hw).clamp(-1.0, 1.0);
            let l = 0.4 + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.4 + (rnd(px, y, seed) - 0.5) * 0.12;
            cv.set(px, y, bark[tone(l, px, y, 0.4)]);
        }
    }
}

/// A tree of the sunrise isles in blossom or flame. `v % 3`: 0 a cherry, a wide round crown of pale pink; 1 a weeping
/// cherry whose boughs fall in long strands of deeper pink; 2 a maple in autumn red and orange, crown of small lobes.
pub fn sakura(v: u32) -> Sprite {
    let seed = v * 17 + 3;
    let mut cv = Cv::new(170, 170);
    let bark = ramp6([92, 72, 62]);
    let (cx, ground) = (85.0f32, 160.0f32);
    trunk(&mut cv, cx, ground, 66.0, 5.0, 8.0, &bark, seed);
    let pal = match v % 3 {
        0 => ramp6([248, 200, 216]),
        1 => ramp6([240, 160, 196]),
        _ => ramp6([210, 70, 44]),
    };
    let crown: &[(f32, f32, f32, f32)] = &[
        (-30.0, 60.0, 26.0, 20.0),
        (28.0, 56.0, 28.0, 22.0),
        (0.0, 36.0, 32.0, 24.0),
        (-14.0, 80.0, 20.0, 14.0),
        (22.0, 80.0, 22.0, 14.0),
    ];
    for (i, &(dx, y, rx, ry)) in crown.iter().enumerate() {
        lump(&mut cv, cx + dx, y, rx, ry, &pal, seed + i as u32, 0.12, 0.06, 0.25);
    }
    if v % 3 == 1 {
        // the long weeping strands
        for i in 0..22 {
            let x = cx - 50.0 + rnd(i, 1, seed) * 100.0;
            let len = 20.0 + rnd(i, 2, seed) * 30.0;
            for k in 0..len as i32 {
                cv.set(
                    x as i32 + (k as f32 * 0.06 * (i as f32 % 3.0 - 1.0)) as i32,
                    78 + k,
                    pal[if k % 5 == 0 { 3 } else { 2 }],
                );
            }
        }
    }
    if v % 3 == 2 {
        // a few yellow lobes in the red
        for i in 0..40 {
            let (x, y) = (cx - 50.0 + rnd(i, 3, seed) * 100.0, 30.0 + rnd(i, 4, seed) * 60.0);
            if cv.opaque(x as i32, y as i32) {
                cv.rect(x as i32, y as i32, 2, 2, [238, 170, 60]);
            }
        }
    } else {
        for i in 0..16 {
            cv.set((cx - 45.0 + rnd(i, 5, seed) * 90.0) as i32, 100 + (rnd(i, 6, seed) * 56.0) as i32, pal[1]);
        }
    }
    cv.rect(cx as i32 - 10, ground as i32, 20, 1, bark[1]);
    finish(cv, cx as i32, ground as i32 + 1)
}

/// A black pine pruned into clouds. `v % 3`: 0 a twisting trunk carrying four flat pads of needles; 1 a tall straight pine
/// with pads high up; 2 a low leaning pine that spreads over water, its pads reaching out to the right.
pub fn black_pine(v: u32) -> Sprite {
    let seed = v * 11 + 5;
    let mut cv = Cv::new(170, 150);
    let bark = ramp6([86, 70, 60]);
    let leaf = ramp6([48, 98, 70]);
    let (cx, ground) = (80.0f32, 140.0f32);
    let (top, sway, w) = match v % 3 {
        0 => (46.0, 12.0, 4.5),
        1 => (28.0, 3.0, 4.0),
        _ => (80.0, 22.0, 5.0),
    };
    trunk(&mut cv, cx, ground, top, w, sway, &bark, seed);
    let tx = cx + (5.0f32 + seed as f32).sin() * sway;
    let pads: &[(f32, f32, f32, f32)] = match v % 3 {
        0 => &[(-26.0, 62.0, 30.0, 8.0), (22.0, 48.0, 32.0, 8.0), (-6.0, 34.0, 26.0, 7.0), (18.0, 76.0, 22.0, 6.0)],
        1 => &[(-18.0, 40.0, 26.0, 7.0), (18.0, 30.0, 28.0, 7.0), (0.0, 18.0, 22.0, 6.0), (-10.0, 58.0, 20.0, 6.0)],
        _ => &[(8.0, 72.0, 30.0, 7.0), (40.0, 80.0, 26.0, 6.0), (-12.0, 62.0, 22.0, 6.0)],
    };
    for (i, &(dx, y, rx, ry)) in pads.iter().enumerate() {
        lump(&mut cv, tx + dx, y, rx, ry, &leaf, seed + i as u32, 0.1, 0.0, 0.25);
        for k in 0..12 {
            cv.set(
                (tx + dx - rx * 0.7 + rnd(k, i as i32, seed) * rx * 1.4) as i32,
                (y + ry * 0.6) as i32 + (k % 3),
                leaf[0],
            );
        }
    }
    cv.rect(cx as i32 - 9, ground as i32, 18, 1, bark[1]);
    finish(cv, cx as i32, ground as i32 + 1)
}

/// The mountain. `v % 3`: 0 a clear snow-capped cone in blue haze; 1 the same wrapped half way up in a band of cloud; 2 at
/// dawn, the snow flushed pink and the sky side of the slopes warm. Its footing is a wide band of dark forest.
pub fn snow_peak(v: u32) -> Sprite {
    let seed = v * 7 + 1;
    let mut cv = Cv::new(400, 200);
    let (base_y, apex_y, hw) = (186.0f32, 8.0f32, 188.0f32);
    for y in apex_y as i32..base_y as i32 {
        let t = (y as f32 - apex_y) / (base_y - apex_y);
        // a concave profile: steep at the crown, flaring toward the foot
        let half = hw * (0.06 + 0.94 * t.powf(1.3));
        for px in (200.0 - half).floor() as i32..=(200.0 + half).ceil() as i32 {
            let u = ((px as f32 + 0.5 - 200.0) / half.max(1.0)).clamp(-1.0, 1.0);
            let streak = vnoise(px as f32 * 0.09, y as f32 * 0.35, seed) - 0.5;
            let lit = 0.5 + facing(u * 0.8, 0.0, 0.6) * 0.3 + streak * 0.14;
            let snow_line = 0.4 + (vnoise(px as f32 * 0.05, 1.0, seed + 2) - 0.5) * 0.18 + streak * 0.1;
            let c = if t < snow_line {
                let snow = ramp6(if v % 3 == 2 { [252, 222, 226] } else { [244, 248, 255] });
                snow[tone(lit + 0.12, px, y, 0.3)]
            } else {
                let rock = ramp6(if v % 3 == 2 { [132, 112, 138] } else { [104, 116, 146] });
                rock[tone(lit, px, y, 0.3)]
            };
            cv.set(px, y, if t > 0.86 { mix(c, [54, 104, 84], (t - 0.86) * 5.0) } else { c });
        }
    }
    if v % 3 == 1 {
        for y in 80..112 {
            let t = (y as f32 - 80.0) / 32.0;
            for x in 0..400 {
                if let Some(c) = cv.get(x, y) {
                    let a = (1.0 - (t - 0.5).abs() * 2.0).max(0.0) * 0.8;
                    if rnd(x, y, seed + 6) < a {
                        cv.set(x, y, mix(c, [246, 248, 250], 0.7));
                    }
                } else if rnd(x, y, seed + 6) < 0.0 {
                    cv.set(x, y, [246, 248, 250]);
                }
            }
        }
    }
    finish(cv, 200, 187)
}
