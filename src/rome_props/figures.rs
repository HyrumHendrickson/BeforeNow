use super::*;

/// The stone pine of the Roman campagna: a tall, bare, red-brown trunk that leans a little, rising to a flat, broad
/// umbrella of dark needles built from pads of foliage, each lit on top and shadowed underneath, with the thin branches
/// that carry them showing in the gaps. `v` gives the height, the breadth, the lean and the tint.
pub fn stone_pine(v: u32) -> Sprite {
    let (w, h) = (150, 150);
    let mut cv = Cv::new(w, h);
    let tint = [[58, 108, 68], [70, 114, 64], [52, 100, 78]][(v % 3) as usize];
    let pal = ramp6(tint);
    let bark = ramp6([156, 98, 70]);
    let tall = 74.0 + ((v / 3) % 3) as f32 * 8.0;
    let wide = 38.0 + ((v / 9) % 3) as f32 * 8.0;
    let lean = ((v / 27) % 3) as f32 * 4.0 - 4.0;
    let (cx, base) = (75.0f32, 144.0f32);
    let top = (cx + lean, base - tall);
    // the trunk: bark in plates, lit as a cylinder, with a gentle S curve and a flared foot
    for y in (top.1 as i32)..base as i32 {
        let t = (base - y as f32) / tall;
        let bend = (t * PI * 1.4).sin() * 2.4 * (lean.signum().max(0.5));
        let mx = cx + lean * t * t + bend;
        let hw = 3.6 - t * 1.4 + (1.0 - t).powi(6) * 3.0;
        for x in (mx - hw).floor() as i32..=(mx + hw).ceil() as i32 {
            let u = (x as f32 + 0.5 - mx) / hw;
            if u.abs() > 1.0 {
                continue;
            }
            let plate = vnoise(x as f32 * 0.5, y as f32 * 0.22, v + 3);
            let mut l = 0.44 + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.4 + (plate - 0.5) * 0.3;
            if (y + (x * 3) / 2) % 6 == 0 {
                l -= 0.16; // the fissures between plates
            }
            put(&mut cv, x, y, &bark, l);
        }
    }
    // branches that fan out from the top of the trunk to the pads
    let pads: Vec<(f32, f32, f32, f32)> = (0..9)
        .map(|i| {
            let a = (i as f32 / 8.0) * PI - PI;
            let r = wide * (0.35 + 0.65 * (i as f32 / 8.0 * PI).sin());
            let px = top.0 + a.cos() * r * 1.1;
            let py =
                top.1 - 4.0 + a.sin().abs() * 6.0 * (0.5 + rnd(i, 1, v)) - (1.0 - (i as f32 / 4.0 - 1.0).abs()) * 10.0;
            (
                px,
                py + 6.0,
                13.0 + rnd(i, 2, v) * 7.0 + (1.0 - (i as f32 - 4.0).abs() / 4.0) * 7.0,
                6.0 + rnd(i, 3, v) * 3.0,
            )
        })
        .collect();
    for &(px, py, _, _) in &pads {
        cv.thick(top.0, top.1 + 2.0, px, py + 4.0, 2.6, 1.6, bark[2]);
    }
    // pads, back to front: the ones behind are darker and higher
    let mut order: Vec<usize> = (0..pads.len()).collect();
    order.sort_by(|a, b| pads[*a].1.partial_cmp(&pads[*b].1).unwrap());
    for (n, &i) in order.iter().enumerate() {
        let (px, py, rx, ry) = pads[i];
        let lift = -0.12 + n as f32 * 0.02;
        lump(&mut cv, px, py, rx, ry, &pal, v * 5 + i as u32, 0.2, lift, 0.35);
        lump(
            &mut cv,
            px - rx * 0.1,
            py - ry * 0.35,
            rx * 0.7,
            ry * 0.55,
            &pal,
            v * 7 + i as u32,
            0.18,
            lift + 0.12,
            0.3,
        );
    }
    // a second tier on top, smaller, and the needles' tufts along the upper rim
    lump(&mut cv, top.0 - 4.0, top.1 - 8.0, wide * 0.5, 7.0, &pal, v + 99, 0.2, 0.06, 0.35);
    specks(
        &mut cv,
        (top.0 - wide * 1.1) as i32,
        (top.1 - 14.0) as i32,
        (top.0 + wide * 1.1) as i32,
        (top.1 + 6.0) as i32,
        &pal,
        46,
        v,
    );
    finish(cv, 75, 144)
}

// ---------------------------------------------------------------------------------------------------------------
// small monuments
// ---------------------------------------------------------------------------------------------------------------

/// A forum column standing alone. `v % 4`: 0 a Corinthian column on a base with a bronze figure on top, 1 an Ionic one
/// with a fragment of entablature, 2 a broken shaft on a tumble of drums, 3 a tall column with a spiral band of carving
/// round it and a statue on top, after Trajan's.
pub fn forum_column(v: u32) -> Sprite {
    let m = v % 4;
    let mut cv = Cv::new(60, 160);
    let pal = marble();
    let seed = v * 3 + 17;
    let cx = 30;
    match m {
        0 => {
            let top = column(&mut cv, cx, 150, 100, 11, &pal, 2, seed);
            cv.rect(cx - 9, top - 2, 18, 3, pal[3]);
            // a gilded bronze figure of a goddess, arm raised
            let g = ramp6([206, 170, 74]);
            cv.rect(cx - 2, top - 18, 5, 16, g[3]);
            cv.rect(cx - 2, top - 18, 1, 16, g[5]);
            cv.ell(cx as f32 + 0.5, (top - 21) as f32, 2.2, 2.4, g[4]);
            cv.thick(cx as f32 + 2.0, top as f32 - 14.0, cx as f32 + 6.0, top as f32 - 24.0, 1.6, 1.2, g[4]);
            cv.set(cx + 6, top - 25, g[5]);
        }
        1 => {
            let top = column(&mut cv, cx, 150, 84, 10, &pal, 1, seed);
            entablature(&mut cv, cx - 14, cx + 14, top - 20, &pal, true, seed);
        }
        2 => {
            // a plinth, the stump and a few fallen drums
            cv.rect(cx - 12, 142, 24, 8, pal[3]);
            cv.rect(cx - 12, 142, 24, 2, pal[5]);
            cv.rect(cx + 11, 142, 1, 8, pal[1]);
            column_base(&mut cv, cx, 142, 12, &pal);
            shaft(&mut cv, cx, 112, 138, 12, &pal, true, seed);
            // the jagged break
            for x in cx - 6..cx + 7 {
                let jag = (rnd(x, 3, seed) * 4.0) as i32;
                cv.rect(x, 108 + jag, 1, 5 - jag.min(4), pal[4]);
            }
            for (dx, dy, dw) in [(16, 146, 12), (-26, 148, 14), (-6, 152, 11)] {
                shaft(&mut cv, cx + dx, dy - 8, dy, dw / 2 + 4, &pal, true, seed.wrapping_add(dx as u32));
                cv.ell((cx + dx) as f32, (dy - 8) as f32, dw as f32 / 4.0 + 2.0, 1.8, pal[5]);
            }
        }
        _ => {
            // Trajan's column: a podium with a door, a tall shaft wound with a band of carving, a statue on top
            cv.rect(cx - 13, 128, 26, 24, pal[3]);
            ashlar(&mut cv, cx - 13, 128, cx + 13, 152, &pal, 8, 6, seed, 0.54);
            cv.rect(cx - 3, 138, 6, 14, [30, 26, 36]);
            cv.rect(cx - 13, 126, 26, 3, pal[5]);
            cv.rect(cx + 12, 128, 1, 24, pal[1]);
            shaft(&mut cv, cx, 20, 126, 16, &pal, false, seed);
            // the spiral frieze: a darker band that winds round the shaft
            for y in 22..124 {
                let hw = 8.0 * (0.9 + 0.1 * ((y - 20) as f32 / 106.0));
                for x in (cx as f32 - hw) as i32..=(cx as f32 + hw) as i32 {
                    let u = (x as f32 + 0.5 - cx as f32) / hw;
                    if u.abs() > 1.0 {
                        continue;
                    }
                    let ph = (y as f32 * 0.19 - u.asin() * 1.3).rem_euclid(TAU);
                    if ph < 1.7 {
                        let nz = (1.0 - u * u).max(0.0).sqrt();
                        let mut l = 0.4 + facing(u * 0.9, 0.0, nz) * 0.36;
                        if rnd(x, y / 2, seed) < 0.35 {
                            l += 0.14;
                        }
                        if !(0.25..=1.5).contains(&ph) {
                            l -= 0.12;
                        }
                        put(&mut cv, x, y, &pal, l);
                    }
                }
            }
            cv.rect(cx - 11, 14, 22, 8, pal[4]);
            cv.rect(cx - 11, 14, 22, 2, pal[5]);
            cv.rect(cx - 10, 22, 20, 2, pal[1]);
            let g = bronze();
            cv.rect(cx - 2, 2, 5, 12, g[3]);
            cv.rect(cx - 2, 2, 1, 12, g[5]);
            cv.ell(cx as f32 + 0.5, 1.5, 2.0, 2.2, g[4]);
        }
    }
    finish(cv, cx, 150)
}

/// A ball lit as a sphere: the basic form every figure is built from, so limbs, heads and folds all take the light.
pub(super) fn ball(cv: &mut Cv, cx: f32, cy: f32, rx: f32, ry: f32, pal: &Pal, lift: f32) {
    for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
        for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
            let (nx, ny) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
            let d = nx * nx + ny * ny;
            if d <= 1.0 {
                put(cv, x, y, pal, 0.5 + lift + facing(nx, ny, (1.0 - d).sqrt()) * 0.4);
            }
        }
    }
}

/// A tapering limb or neck: a string of balls from (x0, y0) to (x1, y1), radius `r0` to `r1`.
pub(super) fn limb(cv: &mut Cv, x0: f32, y0: f32, x1: f32, y1: f32, r0: f32, r1: f32, pal: &Pal, lift: f32) {
    let n = ((x1 - x0).hypot(y1 - y0) * 1.5).ceil().max(1.0) as i32;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let r = r0 + (r1 - r0) * t;
        ball(cv, x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, r, r, pal, lift);
    }
}

/// A length of hanging cloth between two heights, round like a column and creased by folds that fall from the shoulder.
pub(super) fn robe(cv: &mut Cv, cx: f32, y0: i32, y1: i32, w0: f32, w1: f32, pal: &Pal, seed: u32) {
    for y in y0..y1 {
        let t = (y - y0) as f32 / (y1 - y0) as f32;
        let hw = w0 + (w1 - w0) * t + (vnoise(y as f32 * 0.3, 1.0, seed) - 0.5) * 1.2;
        for x in (cx - hw).floor() as i32..=(cx + hw).ceil() as i32 {
            let u = ((x as f32 + 0.5 - cx) / hw).clamp(-1.0, 1.0);
            let fold = ((x as f32 * 0.85 + y as f32 * 0.3 + seed as f32).sin() * 0.5 + 0.5).powi(2);
            let l = 0.5 + facing(u, 0.0, (1.0 - u * u).sqrt()) * 0.38 - fold * 0.2 * (0.4 + t);
            put(cv, x, y, pal, l);
        }
    }
}

/// A crease drawn only where the figure already has pixels: the edge of a toga, a fold of a cloak, a belt.
pub(super) fn crease(cv: &mut Cv, x0: i32, y0: i32, x1: i32, y1: i32, c: Rgb) {
    let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
    for i in 0..=n {
        let (x, y) = (x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n);
        if cv.opaque(x, y) {
            cv.set(x, y, c);
        }
    }
}

/// The features of a portrait head centred at (cx, cy): brow, eyes, nose and a firm mouth.
pub(super) fn face(cv: &mut Cv, cx: i32, cy: i32, pal: &Pal) {
    cv.rect(cx - 3, cy - 2, 2, 1, pal[1]);
    cv.rect(cx + 1, cy - 2, 2, 1, pal[1]);
    cv.set(cx - 2, cy - 1, pal[0]);
    cv.set(cx + 1, cy - 1, pal[0]);
    cv.rect(cx, cy, 1, 2, pal[2]);
    cv.rect(cx - 1, cy + 3, 3, 1, pal[1]);
}

/// The base every statue stands on: two steps and a die with a carved panel and a cornice. Returns the y of its top.
pub(super) fn statue_plinth(cv: &mut Cv, cx: i32, pal: &Pal, seed: u32) -> i32 {
    for (hw, y, h) in [(28, 113, 5), (23, 108, 5)] {
        cv.rect(cx - hw, y, hw * 2, h, pal[3]);
        cv.rect(cx - hw, y, hw * 2, 1, pal[5]);
        cv.rect(cx + hw - 3, y + 1, 3, h - 1, pal[1]);
    }
    ashlar(cv, cx - 18, 84, cx + 18, 108, pal, 12, 6, seed, 0.54);
    cv.rect(cx + 15, 85, 3, 23, pal[1]);
    cv.rect(cx - 12, 90, 24, 12, pal[2]);
    cv.rect(cx - 12, 90, 24, 1, pal[1]);
    cv.rect(cx - 12, 102, 24, 1, pal[5]);
    inscription(cv, cx - 9, 94, cx + 9, 99, pal, seed);
    cv.rect(cx - 21, 79, 42, 5, pal[4]);
    cv.rect(cx - 21, 79, 42, 1, pal[5]);
    cv.rect(cx - 21, 83, 42, 1, pal[1]);
    79
}

/// A statue on a plinth, about 100 pixels tall with its base. `v % 4`: 0 a togate senator holding a scroll, 1 a bronze
/// rider on a rearing-footed horse (after Marcus Aurelius), 2 the bronze she-wolf over the twins, 3 a winged Victory
/// holding a wreath above her head on a globe. Every form is built from lit balls, so the figures are round and their
/// drapery has folds.
pub fn rome_statue(v: u32) -> Sprite {
    let m = v % 5;
    let mut cv = Cv::new(84, 124);
    let pal = marble();
    let seed = v * 5 + 3;
    let cx = 42;
    let top = statue_plinth(&mut cv, cx, &pal, seed);
    let c = cx as f32;
    match m {
        0 => {
            // sandalled feet, a long toga that falls from the left shoulder across the body, a bent arm with a scroll
            for s in [-1.0f32, 1.0] {
                ball(&mut cv, c + s * 4.5, top as f32 - 2.0, 3.6, 2.2, &pal, -0.05);
            }
            robe(&mut cv, c, 30, top - 2, 7.5, 11.5, &pal, seed);
            // the shoulders, the sash of the toga laid across the chest and the arm that holds it
            limb(&mut cv, c - 9.0, 31.0, c + 9.0, 31.0, 4.2, 4.2, &pal, 0.02);
            limb(&mut cv, c - 8.0, 34.0, c + 8.0, 58.0, 2.4, 3.2, &pal, 0.12);
            limb(&mut cv, c - 9.0, 33.0, c - 13.0, 46.0, 3.0, 2.4, &pal, 0.0);
            limb(&mut cv, c - 13.0, 46.0, c - 6.0, 52.0, 2.4, 2.4, &pal, 0.05);
            limb(&mut cv, c + 9.0, 33.0, c + 11.0, 52.0, 3.0, 2.6, &pal, -0.1);
            ball(&mut cv, c + 11.0, 54.0, 2.6, 2.8, &pal, 0.0);
            // the scroll in the raised hand
            limb(&mut cv, c - 8.0, 49.0, c - 3.0, 55.0, 1.8, 1.8, &pal, 0.18);
            limb(&mut cv, c, 24.0, c, 30.0, 2.8, 3.2, &pal, 0.0);
            ball(&mut cv, c, 17.0, 5.0, 6.0, &pal, 0.04);
            // hair in a cap of curls and a stern brow
            let hair = ramp6([150, 140, 126]);
            for k in 0..7 {
                ball(&mut cv, c - 4.5 + k as f32 * 1.6, 12.5 + (k % 2) as f32 * 0.8, 1.9, 1.9, &hair, 0.0);
            }
            face(&mut cv, c as i32, 18, &pal);
            // the curved edge of the toga across the chest and down to the hem, the tunic's border and the scroll case at
            // his feet
            for k in 0..22 {
                let t = k as f32 / 21.0;
                crease(
                    &mut cv,
                    (c - 9.0 + t * 18.0) as i32,
                    (31.0 + (t * PI).sin() * 7.0 + t * 24.0) as i32,
                    (c - 9.0 + t * 18.0) as i32 + 1,
                    (32.0 + (t * PI).sin() * 7.0 + t * 24.0) as i32,
                    pal[1],
                );
            }
            for k in 0..5 {
                crease(&mut cv, c as i32 - 9 + k * 4, top - 22, c as i32 - 10 + k * 4, top - 2, pal[1]);
            }
            crease(&mut cv, c as i32 - 12, top - 3, c as i32 + 12, top - 3, pal[1]);
            limb(&mut cv, c + 14.0, top as f32 - 3.0, c + 14.0, top as f32 - 11.0, 2.6, 2.6, &pal, -0.05);
            cv.rect(c as i32 + 12, top - 12, 5, 1, pal[5]);
        }
        1 => {
            let b = bronze();
            // the horse: barrel, chest, arched neck and head, legs with one foreleg raised, a swept tail
            for (lx, ly) in [(-12.0, 66.0), (-6.0, 68.0)] {
                limb(&mut cv, c + lx, ly, c + lx - 2.0, top as f32, 3.0, 2.0, &b, -0.12);
            }
            ball(&mut cv, c, 56.0, 17.0, 9.0, &b, 0.0);
            ball(&mut cv, c + 12.0, 54.0, 9.0, 9.0, &b, 0.05);
            ball(&mut cv, c - 12.0, 55.0, 8.0, 8.5, &b, -0.04);
            for (lx, ly) in [(6.0, 63.0), (13.0, 62.0)] {
                limb(&mut cv, c + lx, ly, c + lx, top as f32, 3.0, 2.0, &b, 0.02);
            }
            limb(&mut cv, c + 14.0, 60.0, c + 22.0, 62.0, 3.0, 2.2, &b, 0.1);
            limb(&mut cv, c + 22.0, 62.0, c + 23.0, 70.0, 2.2, 1.8, &b, 0.1);
            limb(&mut cv, c + 15.0, 48.0, c + 22.0, 34.0, 6.0, 4.0, &b, 0.08);
            ball(&mut cv, c + 27.0, 32.0, 6.0, 3.8, &b, 0.1);
            ball(&mut cv, c + 31.0, 34.0, 3.0, 2.6, &b, 0.0);
            cv.rect(c as i32 + 22, 27, 2, 3, b[2]);
            limb(&mut cv, c - 18.0, 52.0, c - 25.0, 62.0, 3.0, 1.2, &b, -0.1);
            // the rider: body, cloak behind, bare head crowned with laurel, one arm stretched out in greeting
            limb(&mut cv, c - 2.0, 46.0, c, 33.0, 5.0, 4.0, &b, 0.04);
            ball(&mut cv, c - 6.0, 40.0, 4.0, 9.0, &b, -0.14);
            limb(&mut cv, c + 1.0, 36.0, c + 13.0, 31.0, 2.6, 2.0, &b, 0.12);
            ball(&mut cv, c + 15.0, 30.0, 2.0, 2.0, &b, 0.12);
            limb(&mut cv, c - 1.0, 48.0, c + 6.0, 60.0, 3.2, 2.6, &b, 0.0);
            ball(&mut cv, c + 1.0, 27.0, 4.2, 4.8, &b, 0.1);
            // a plinth lip under the hooves
            cv.rect(cx - 22, top - 1, 44, 2, pal[3]);
        }
        2 => {
            let b = bronze();
            // the she-wolf: lean body with ribs, long legs, head turned back toward the twins
            for lx in [-12.0f32, -7.0, 7.0, 12.0] {
                limb(
                    &mut cv,
                    c + lx,
                    62.0,
                    c + lx + (lx.signum() * 0.5),
                    top as f32,
                    3.0,
                    1.8,
                    &b,
                    if lx > 0.0 { 0.0 } else { -0.1 },
                );
            }
            ball(&mut cv, c, 58.0, 17.0, 8.0, &b, 0.0);
            ball(&mut cv, c + 11.0, 56.0, 8.0, 8.0, &b, 0.06);
            for k in 0..5 {
                cv.rect(c as i32 - 9 + k * 3, 56, 1, 6, b[1]);
            }
            limb(&mut cv, c + 16.0, 52.0, c + 24.0, 45.0, 5.0, 3.6, &b, 0.08);
            ball(&mut cv, c + 28.0, 45.0, 5.0, 3.4, &b, 0.1);
            ball(&mut cv, c + 32.0, 47.0, 2.4, 1.8, &b, 0.0);
            cv.rect(c as i32 + 25, 40, 2, 4, b[3]);
            cv.rect(c as i32 + 28, 40, 2, 3, b[2]);
            limb(&mut cv, c - 15.0, 56.0, c - 23.0, 64.0, 3.0, 1.0, &b, -0.1);
            for tx in [-4.0f32, 3.0] {
                ball(&mut cv, c + tx, top as f32 - 4.5, 3.6, 3.4, &pal, 0.0);
                ball(&mut cv, c + tx - 1.0, top as f32 - 9.0, 2.4, 2.4, &pal, 0.08);
            }
        }
        4 => {
            // a cuirassed emperor in the pose of the Prima Porta Augustus: bare feet, a breastplate with relief, a skirt of
            // leather straps, a cloak over the left arm and the right arm raised in address
            for s in [-1.0f32, 1.0] {
                limb(
                    &mut cv,
                    c + s * 4.0,
                    top as f32 - 24.0,
                    c + s * 4.5,
                    top as f32 - 2.0,
                    3.2,
                    2.4,
                    &pal,
                    if s < 0.0 { 0.0 } else { -0.08 },
                );
                ball(&mut cv, c + s * 5.0, top as f32 - 1.5, 3.2, 1.8, &pal, 0.0);
            }
            ball(&mut cv, c + 11.0, top as f32 - 6.0, 3.0, 4.0, &pal, -0.05);
            let leather = ramp6([196, 168, 130]);
            for k in 0..9 {
                limb(
                    &mut cv,
                    c - 9.0 + k as f32 * 2.3,
                    top as f32 - 38.0,
                    c - 10.0 + k as f32 * 2.5,
                    top as f32 - 27.0,
                    1.5,
                    1.4,
                    &leather,
                    if k % 2 == 0 { 0.08 } else { -0.06 },
                );
            }
            limb(&mut cv, c, 40.0, c, top as f32 - 36.0, 7.5, 6.5, &pal, 0.0);
            limb(&mut cv, c - 9.0, 29.0, c + 9.0, 29.0, 4.4, 4.4, &pal, 0.04);
            ball(&mut cv, c, 40.0, 8.0, 9.0, &pal, 0.08);
            crease(&mut cv, c as i32 - 7, 36, c as i32 + 7, 36, pal[1]);
            for k in 0..3 {
                crease(&mut cv, c as i32 - 5 + k * 5, 40, c as i32 - 5 + k * 5, 48, pal[1]);
            }
            ball(&mut cv, c, 45.0, 2.2, 2.2, &pal, 0.18);
            limb(&mut cv, c + 9.0, 31.0, c + 15.0, 20.0, 3.0, 2.4, &pal, 0.1);
            ball(&mut cv, c + 16.0, 17.0, 2.6, 2.8, &pal, 0.1);
            limb(&mut cv, c - 9.0, 31.0, c - 12.0, 44.0, 3.0, 2.6, &pal, -0.1);
            robe(&mut cv, c - 12.0, 40, top - 8, 3.6, 4.4, &pal, seed + 2);
            limb(&mut cv, c, 24.0, c, 29.0, 2.8, 3.2, &pal, 0.0);
            ball(&mut cv, c, 17.0, 5.0, 6.0, &pal, 0.04);
            let hair = ramp6([150, 140, 126]);
            for k in 0..7 {
                ball(&mut cv, c - 4.5 + k as f32 * 1.6, 12.5 + (k % 2) as f32 * 0.8, 1.9, 1.9, &hair, 0.0);
            }
            face(&mut cv, c as i32, 18, &pal);
        }
        _ => {
            // Victory: two broad wings behind, a long chiton blown against the legs, the wreath held high
            for s in [-1.0f32, 1.0] {
                for k in 0..5 {
                    let kf = k as f32;
                    limb(
                        &mut cv,
                        c + s * 4.0,
                        36.0 - kf * 1.5,
                        c + s * (22.0 - kf * 1.5),
                        14.0 + kf * 5.5,
                        2.6,
                        1.6,
                        &pal,
                        if s < 0.0 { -0.1 } else { -0.2 } + kf * 0.02,
                    );
                }
            }
            let gold = ramp6([200, 168, 100]);
            ball(&mut cv, c, top as f32 - 6.0, 9.0, 8.0, &gold, 0.0);
            robe(&mut cv, c, 28, top - 12, 5.5, 8.5, &pal, seed);
            limb(&mut cv, c - 4.0, 32.0, c + 4.0, 32.0, 3.4, 3.4, &pal, 0.04);
            limb(&mut cv, c + 4.0, 32.0, c + 10.0, 18.0, 2.4, 2.0, &pal, 0.1);
            limb(&mut cv, c - 4.0, 32.0, c - 8.0, 42.0, 2.4, 2.0, &pal, -0.1);
            limb(&mut cv, c, 26.0, c, 29.0, 2.2, 2.6, &pal, 0.0);
            ball(&mut cv, c, 21.0, 4.2, 4.8, &pal, 0.05);
            // the wreath: a ring of laurel leaves
            for k in 0..14 {
                let a = k as f32 / 14.0 * TAU;
                let leaf = ramp6([88, 150, 76]);
                ball(&mut cv, c + 12.0 + a.cos() * 5.0, 12.0 + a.sin() * 5.0, 1.6, 1.6, &leaf, 0.0);
            }
        }
    }
    finish(cv, cx, 118)
}

/// A milestone, the *miliarium* of a Roman road: a cylinder of stone on a square foot with the number of the mile cut
/// into it, and a rounded top.
pub fn milestone(v: u32) -> Sprite {
    let mut cv = Cv::new(30, 54);
    let pal = if v % 2 == 0 { travertine() } else { tufa() };
    let cx = 15;
    cv.rect(cx - 8, 46, 16, 5, pal[3]);
    cv.rect(cx - 8, 46, 16, 1, pal[5]);
    cv.rect(cx + 7, 46, 1, 5, pal[1]);
    shaft(&mut cv, cx, 8, 46, 11, &pal, false, v + 2);
    cv.ell(cx as f32, 8.0, 5.5, 3.0, pal[4]);
    cv.ell(cx as f32 - 1.0, 7.0, 3.0, 1.6, pal[5]);
    // the carved lines of the inscription
    for (k, y) in [16, 20, 24, 28, 33].iter().enumerate() {
        let w = [6, 8, 7, 8, 5][k];
        for x in (cx - w / 2)..(cx + w / 2) {
            if rnd(x, *y, v + 7) < 0.8 {
                cv.set(x, *y, pal[1]);
            }
        }
    }
    finish(cv, cx, 50)
}

// ---------------------------------------------------------------------------------------------------------------
// houses and shops
// ---------------------------------------------------------------------------------------------------------------

/// A bowl seen from above and a little in front: a stone rim with thickness, a lit lip and water inside with a
/// highlight, so every tier of a fountain reads as a vessel of water and not a flat disc.
pub(super) fn bowl(cv: &mut Cv, cx: f32, cy: f32, rx: f32, ry: f32, thick: f32, pal: &Pal, water: &Pal) {
    cv.ell(cx, cy + thick, rx, ry, pal[1]);
    for k in 0..thick as i32 {
        cv.ell(cx, cy + thick - k as f32, rx, ry, pal[2 + (k as usize * 2 / thick.max(1.0) as usize).min(1)]);
    }
    cv.ell(cx, cy, rx, ry, pal[5]);
    cv.ell(cx, cy + 0.6, rx - 1.6, ry - 1.0, pal[3]);
    cv.ell(cx, cy + 1.2, rx - 3.0, ry - 1.8, water[2]);
    cv.ell(cx - rx * 0.12, cy + 1.2, rx - 5.0, ry - 2.8, water[3]);
    cv.ell(cx - rx * 0.28, cy + 0.6, rx * 0.34, ry * 0.3, water[5]);
}

/// Water falling in a sheet: pale streaks over the stone, lighter at the lip.
pub(super) fn water_fall(cv: &mut Cv, x0: i32, x1: i32, y0: i32, y1: i32, seed: u32) {
    for x in x0..x1 {
        for y in y0..y1 {
            let streak = rnd(x, y / 5, seed) > 0.35;
            let c: Rgb = if streak { [196, 232, 244] } else { [120, 190, 214] };
            cv.set(x, y, shade(c, 0.86 + (y - y0) as f32 / (y1 - y0) as f32 * 0.2));
        }
    }
}

/// A Roman fountain of a type that stood in Roman places. `v % 4`: 0 a great round basin on steps with a fluted stem
/// carrying a bronze pine cone, as the Pigna of the Campus Martius (the jet at its top is drawn moving by `ambient`) and
/// lion-mask spouts; 1 a street fountain of Pompeii, a trough of cut blocks beside a pillar with a carved mask;
/// 2 a mosaic nymphaeum like the one in Pompeii's House of the Large Fountain, an apse of blue and gold tesserae between
/// two columns under a gable, with a stair of water running into a basin; 3 a garden pool of a peristyle with a bronze
/// figure on a pedestal. `v / 4 % 2` chooses marble or travertine.
pub fn rome_fountain(v: u32) -> Sprite {
    let m = v % 4;
    let seed = v * 23 + 1;
    let mut cv = Cv::new(150, 140);
    let pal = if v / 4 % 2 == 0 { marble() } else { travertine() };
    let water = ramp6([86, 170, 196]);
    let brz = bronze();
    let cx = 75;
    let gy = 128;
    match m {
        0 => {
            for (rx, y) in [(56.0f32, gy - 2), (50.0, gy - 7)] {
                cv.ell(cx as f32, y as f32, rx, rx * 0.3, pal[2]);
                cv.ell(cx as f32, y as f32 - 2.0, rx, rx * 0.3, pal[4]);
            }
            bowl(&mut cv, cx as f32, gy as f32 - 16.0, 46.0, 14.0, 7.0, &pal, &water);
            // lion masks on the rim front, each with a small arc of water into the basin
            for k in 0..5 {
                let a = 0.35 + k as f32 * 0.6;
                let (mx, my) = (cx as f32 + a.cos() * 44.0, gy as f32 - 16.0 + a.sin() * 13.0 + 6.0);
                ball(&mut cv, mx, my, 2.8, 2.6, &brz, 0.1);
                cv.set(mx as i32, my as i32 + 3, water[5]);
                cv.set(mx as i32, my as i32 + 4, water[4]);
            }
            // the fluted stem on a round foot, a collar and the bronze cone
            ball(&mut cv, cx as f32, gy as f32 - 22.0, 11.0, 5.0, &pal, 0.0);
            for k in 0..9 {
                let x = cx - 7 + k * 2 - k / 3;
                let u = (k as f32 - 4.0) / 4.0;
                cv.rect(
                    x,
                    gy - 74,
                    2,
                    52,
                    pal[if u < -0.2 {
                        5
                    } else if u < 0.5 {
                        3
                    } else {
                        2
                    }],
                );
            }
            for y in [gy - 74, gy - 62, gy - 34] {
                cv.rect(cx - 9, y, 18, 2, pal[4]);
                cv.rect(cx - 9, y, 18, 1, pal[5]);
            }
            let (ccx, ccy, crx, cry) = (cx as f32, gy as f32 - 86.0, 13.0f32, 17.0f32);
            ball(&mut cv, ccx, ccy, crx, cry, &brz, 0.1);
            // overlapping scales of the cone
            for row in 0..9 {
                let y = ccy - cry + 4.0 + row as f32 * 3.6;
                let dy = (y - ccy) / cry;
                let hw = crx * (1.0 - dy * dy).max(0.0).sqrt();
                let mut x = ccx - hw + if row % 2 == 0 { 0.0 } else { 2.5 };
                while x < ccx + hw - 1.0 {
                    cv.set(x as i32, y as i32 + 2, shade(brz[1], 0.9));
                    cv.set(x as i32 + 1, y as i32 + 3, shade(brz[1], 0.9));
                    cv.set(x as i32 + 1, y as i32 - 1, brz[4]);
                    x += 5.0;
                }
            }
            ball(&mut cv, ccx, ccy - cry, 2.2, 2.2, &brz, 0.1);
        }
        1 => {
            // a Pompeian street fountain: a trough of cut blocks, a water-filled top and a pillar with a mask spout
            let (tx0, tx1, ty) = (14, 108, gy - 26);
            end_face(&mut cv, tx1, ty, gy - 2, 12, &pal, 12, 6, seed);
            ashlar(&mut cv, tx0, ty, tx1, gy - 2, &pal, 14, 7, seed, 0.52);
            cv.rect(tx0 - 2, ty - 3, tx1 - tx0 + 4, 4, pal[4]);
            cv.rect(tx0 - 2, ty - 3, tx1 - tx0 + 4, 1, pal[5]);
            cv.poly(
                &[
                    (tx0 as f32 - 2.0, ty as f32 - 3.0),
                    (tx1 as f32 + 2.0, ty as f32 - 3.0),
                    (tx1 as f32 + 14.0, ty as f32 - 9.0),
                    (tx0 as f32 + 10.0, ty as f32 - 9.0),
                ],
                pal[4],
            );
            cv.poly(
                &[
                    (tx0 as f32 + 3.0, ty as f32 - 4.0),
                    (tx1 as f32 - 2.0, ty as f32 - 4.0),
                    (tx1 as f32 + 9.0, ty as f32 - 8.0),
                    (tx0 as f32 + 10.0, ty as f32 - 8.0),
                ],
                water[3],
            );
            cv.line(tx0 + 8, ty - 6, tx1 + 4, ty - 6, water[5]);
            let (px0, px1, pt) = (tx1 - 20, tx1 - 2, gy - 70);
            end_face(&mut cv, px1, pt, gy - 2, 8, &pal, 10, 6, seed + 3);
            ashlar(&mut cv, px0, pt, px1, gy - 2, &pal, 9, 6, seed + 3, 0.54);
            cv.rect(px0 - 2, pt - 4, px1 - px0 + 4, 5, pal[4]);
            cv.rect(px0 - 2, pt - 4, px1 - px0 + 4, 1, pal[5]);
            cv.rect(px0 + 3, pt + 8, 12, 20, pal[2]);
            cv.rect(px0 + 3, pt + 8, 12, 1, pal[1]);
            ball(&mut cv, (px0 + 9) as f32, (pt + 18) as f32, 4.6, 4.6, &brz, 0.1);
            cv.rect(px0 + 8, pt + 19, 2, 2, [24, 20, 24]);
            water_fall(&mut cv, px0 + 8, px0 + 10, pt + 22, ty - 4, seed);
            cv.rect(tx0 + 6, gy - 2, 40, 3, pal[3]);
            cv.rect(tx0 + 6, gy - 2, 40, 1, pal[5]);
        }
        2 => {
            // a mosaic nymphaeum: a Pompeian-red wall, an apse of blue and gold tesserae between two columns under a
            // gable, a stair of water running down into a marble basin
            let red = ramp6([170, 88, 66]);
            let (wx0, wx1, wt, wb) = (28, 122, 34, 108);
            end_face(&mut cv, wx1, wt, wb, 14, &red, 12, 6, seed);
            for y in wt..wb {
                for x in wx0..wx1 {
                    put(&mut cv, x, y, &red, 0.5 + (rnd(x / 2, y / 2, seed) - 0.5) * 0.08 + 0.0);
                }
            }
            for x in wx0..wx1 {
                put(&mut cv, x, wb - 1, &red, 0.3);
            }
            cv.rect(wx0 - 3, wt - 5, wx1 - wx0 + 6, 5, pal[4]);
            cv.rect(wx0 - 3, wt - 5, wx1 - wx0 + 6, 1, pal[5]);
            cv.poly(
                &[
                    (wx0 as f32 - 3.0, wt as f32 - 5.0),
                    (cx as f32, wt as f32 - 22.0),
                    (wx1 as f32 + 3.0, wt as f32 - 5.0),
                ],
                pal[3],
            );
            cv.poly(
                &[
                    (wx0 as f32 + 6.0, wt as f32 - 6.0),
                    (cx as f32, wt as f32 - 18.0),
                    (wx1 as f32 - 6.0, wt as f32 - 6.0),
                ],
                pal[4],
            );
            // the apse
            let (hw, arc_y) = (17.0f32, 58.0f32);
            let tess: [Rgb; 4] = [[34, 82, 168], [84, 152, 206], [214, 176, 70], [232, 226, 206]];
            for y in 40..wb - 4 {
                for x in cx - 18..=cx + 18 {
                    let (dx, dy) = (x as f32 - cx as f32, y as f32 - arc_y);
                    let inside = if dy < 0.0 { dx * dx + dy * dy <= hw * hw } else { dx.abs() <= hw };
                    if !inside {
                        continue;
                    }
                    let id = rnd(x / 2, y / 2, seed + 7);
                    let k = if dy < 0.0 {
                        // the half dome is a scallop shell: fan ribs of two blues, a gold rim
                        let r = (dx * dx + dy * dy).sqrt();
                        let rib = ((dy.atan2(dx) + std::f32::consts::PI) * 7.0 / std::f32::consts::PI) as i32;
                        if r > hw - 2.5 {
                            2
                        } else if rib % 2 == 0 {
                            1
                        } else {
                            0
                        }
                    } else {
                        // below, a field of blue with a few pale and gold tesserae in lozenges
                        let lz = ((dx.abs() as i32 + y / 2) % 7 == 0) && id > 0.3;
                        if lz {
                            2
                        } else if id > 0.93 {
                            3
                        } else if (y / 3) % 2 == 0 {
                            0
                        } else {
                            1
                        }
                    };
                    let edge = (1.0 - (dx.abs() / hw).powi(3)).clamp(0.55, 1.0);
                    cv.set(x, y, shade(tess[k], edge * (0.9 + id * 0.15)));
                }
            }
            // a marble frame round the apse
            for y in 38..wb - 3 {
                for x in cx - 21..=cx + 21 {
                    let (dx, dy) = (x as f32 - cx as f32, y as f32 - arc_y);
                    let d = if dy < 0.0 { (dx * dx + dy * dy).sqrt() } else { dx.abs() };
                    if d > hw && d <= hw + 3.0 {
                        cv.set(x, y, pal[if dx < 0.0 { 5 } else { 3 }]);
                    }
                }
            }
            for px in [cx - 25, cx + 25] {
                column(&mut cv, px, wb - 2, 62, 6, &pal, 2, seed.wrapping_add(px as u32));
            }
            // the basin in front, then the water stair over its rear rim
            bowl(&mut cv, cx as f32, gy as f32 - 8.0, 50.0, 11.0, 5.0, &pal, &water);
            for k in 0..4 {
                let y = wb - 4 + k * 4;
                let w = 11 + k * 3;
                cv.rect(cx - w, y, w * 2, 4, pal[4 - (k as usize).min(1)]);
                cv.rect(cx - w, y, w * 2, 1, pal[5]);
                cv.rect(cx - w + 2, y + 1, w * 2 - 4, 2, water[3]);
                cv.rect(cx - w + 4, y + 1, w * 2 - 8, 1, water[5]);
            }
        }
        _ => {
            // a garden pool of a peristyle with a bronze figure on a pedestal in the middle
            let (tx0, tx1, ty) = (16, 112, gy - 20);
            end_face(&mut cv, tx1, ty, gy - 2, 12, &pal, 40, 6, seed);
            for y in ty..gy - 2 {
                for x in tx0..tx1 {
                    put(&mut cv, x, y, &pal, 0.52 + (rnd(x / 3, y / 3, seed) - 0.5) * 0.08);
                }
            }
            cv.rect(tx0 - 2, ty - 3, tx1 - tx0 + 4, 4, pal[4]);
            cv.rect(tx0 - 2, ty - 3, tx1 - tx0 + 4, 1, pal[5]);
            let top = [
                (tx0 as f32 - 2.0, ty as f32 - 3.0),
                (tx1 as f32 + 2.0, ty as f32 - 3.0),
                (tx1 as f32 + 14.0, ty as f32 - 11.0),
                (tx0 as f32 + 10.0, ty as f32 - 11.0),
            ];
            cv.poly(&top, pal[4]);
            cv.poly(
                &[
                    (tx0 as f32 + 3.0, ty as f32 - 4.0),
                    (tx1 as f32 - 2.0, ty as f32 - 4.0),
                    (tx1 as f32 + 9.0, ty as f32 - 10.0),
                    (tx0 as f32 + 10.0, ty as f32 - 10.0),
                ],
                water[3],
            );
            cv.line(tx0 + 12, ty - 7, tx1 + 4, ty - 7, water[5]);
            // pedestal rising out of the water and the bronze figure
            let px = (tx0 + tx1) / 2 + 6;
            cv.rect(px - 10, ty - 36, 20, 30, pal[3]);
            cv.rect(px - 10, ty - 36, 4, 30, pal[5]);
            cv.rect(px + 6, ty - 36, 4, 30, pal[2]);
            cv.rect(px - 12, ty - 40, 24, 5, pal[4]);
            cv.rect(px - 12, ty - 40, 24, 1, pal[5]);
            // a marble krater: a bell-bodied vase on a stem with a flared rim, two scroll handles and a jet of water
            let (kx, ky) = (px as f32, (ty - 40) as f32);
            ball(&mut cv, kx, ky - 4.0, 8.0, 3.0, &pal, 0.0);
            cv.rect(px - 2, ty - 58, 5, 16, pal[3]);
            cv.rect(px - 2, ty - 58, 2, 16, pal[5]);
            ball(&mut cv, kx, ky - 26.0, 13.0, 11.0, &pal, 0.05);
            cv.ell(kx, ky - 36.0, 15.0, 4.0, pal[4]);
            cv.ell(kx, ky - 36.0, 12.0, 2.6, water[2]);
            cv.ell(kx - 2.0, ky - 36.5, 7.0, 1.4, water[4]);
            for side in [-1.0f32, 1.0] {
                for t in 0..8 {
                    let a = t as f32 / 7.0 * std::f32::consts::PI;
                    cv.set(
                        (kx + side * (13.0 + a.sin() * 5.0)) as i32,
                        (ky - 34.0 + -a.cos() * 8.0 + 8.0) as i32,
                        pal[2],
                    );
                }
            }
            for k in 0..10 {
                let h = k as f32;
                cv.set(px, ty - 76 - k, water[5]);
                cv.set(px - 1 - k / 3, ty - 74 - k + 3 * (k / 6), water[4]);
                cv.set(px + 1 + k / 3, ty - 74 - k + 3 * (k / 6), water[4]);
                let _ = h;
            }
            for dx in [-30, 30] {
                for k in 0..5 {
                    let h = k as f32 * (4.0 - k as f32) * 0.9;
                    cv.set(px + dx + k * if dx < 0 { 1 } else { -1 }, ty - 8 - h as i32, water[5]);
                }
            }
        }
    }
    finish(cv, cx, gy)
}
