use super::*;

/// A chambered long barrow: a turf mound that melts into the meadow at its foot, a curved forecourt of dry-stone
/// walling and a lintelled passage into the dark. There is no outline; the edge breaks up into tufts and earth.
pub fn barrow() -> Sprite {
    use crate::paint::{Stone, faceted, lichen6};
    let (w, h) = (136, 80);
    let mut cv = Cv::new(w, h);
    let grass = ramp6([100, 158, 62]);
    let dry = ramp6([150, 160, 78]);
    let earth = ramp6([140, 110, 78]);
    let stone = ramp6([150, 152, 160]);
    let (cx, cy) = (68.0f32, 52.0f32);
    // the cast shadow on the meadow to the lower right, as a dither of darker turf
    for y in 40..78 {
        for x in 60..134 {
            let (dx, dy) = ((x as f32 - 92.0) / 40.0, (y as f32 - 64.0) / 10.0);
            if dx * dx + dy * dy < 1.0 && (x + y) % 2 == 0 {
                cv.set(x, y, [58, 112, 50]);
            }
        }
    }
    // the mound as a lit dome whose foot is dithered into the ground
    for y in 10..76 {
        for x in 6..130 {
            let dx = (x as f32 + 0.5 - cx) / 58.0;
            let top = cy - 36.0 * (1.0 - dx * dx).max(0.0).sqrt();
            let foot = cy + 15.0 * (1.0 - dx * dx).max(0.0).sqrt() + (vnoise(x as f32 * 0.2, 3.0, 5) - 0.5) * 4.0;
            let yf = y as f32 + 0.5;
            if dx.abs() >= 1.0 || yf < top || yf > foot {
                continue;
            }
            // distance from the foot fades the mound into the meadow
            let fade = (foot - yf) / 6.0;
            if fade < 1.0 && dither_pick(x, y) > fade {
                continue;
            }
            let dy = (yf - cy) / 36.0;
            let r2 = (dx * dx + dy * dy).min(1.0);
            let nz = (1.0 - r2).sqrt();
            let d = facing(dx * 0.9, dy * 0.9, nz);
            let n = vnoise(x as f32 * 0.14, yf * 0.18, 8);
            let mut l = 0.58 + d * 0.3 + (n - 0.5) * 0.22;
            // grazing paths, and drier turf on the crown
            let pal = if n > 0.64 && yf < cy - 10.0 { &dry } else { &grass };
            if vnoise(x as f32 * 0.35, yf * 0.08, 2) > 0.76 {
                l -= 0.1;
            }
            cv.set(x, y, pal[tone(l, x, y, 0.55)]);
        }
    }
    // blades and flowers over the face of the mound
    for i in 0..150 {
        let (x, y) = (14 + (rnd(i, 7, 4) * 108.0) as i32, 18 + (rnd(i, 8, 4) * 52.0) as i32);
        let Some(t) = cv.get(x, y).and_then(|c| grass.iter().position(|p| *p == c)) else { continue };
        let up = grass[(t + 1).min(5)];
        cv.set(x, y, up);
        cv.set(x, y - 1, up);
        cv.set(x + 1, y, grass[t.saturating_sub(1)]);
    }
    for i in 0..22 {
        let (x, y) = (24 + (rnd(i, 1, 6) * 86.0) as i32, 22 + (rnd(i, 2, 6) * 26.0) as i32);
        if cv.opaque(x, y) {
            cv.set(x, y, [[252, 246, 226], [252, 214, 70], [236, 130, 168]][i as usize % 3]);
        }
    }
    // a hawthorn on the crown
    let thorn = ramp6([70, 132, 60]);
    lump(&mut cv, 82.0, 21.0, 8.0, 6.0, &thorn, 4, 0.2, -0.02, 0.2);
    for i in 0..8 {
        cv.set(77 + (rnd(i, 1, 3) * 11.0) as i32, 18 + (rnd(i, 2, 3) * 6.0) as i32, [250, 240, 236]);
    }
    cv.rect(81, 26, 2, 3, [78, 56, 42]);
    // the forecourt: curved dry-stone walls running in to the entrance, in courses
    let wall = |pts: &[(f32, f32)], seed: u32, cv: &mut Cv| {
        let st = Stone { pal: &stone, round: 3.0, facets: 3, strata: 0.08, grain: 0.14, seed, lift: 0.0 };
        faceted(cv, pts, &st, None);
    };
    wall(&[(30.0, 66.0), (36.0, 52.0), (50.0, 44.0), (56.0, 44.0), (56.0, 66.0)], 3, &mut cv);
    wall(&[(82.0, 44.0), (88.0, 44.0), (102.0, 52.0), (108.0, 66.0), (82.0, 66.0)], 4, &mut cv);
    for (x0, x1, y0, y1) in [(30, 56, 44, 66), (82, 108, 44, 66)] {
        for y in (y0..y1).step_by(4) {
            for x in x0..x1 {
                if let Some(c) = cv.get(x, y) {
                    if stone.contains(&c) {
                        cv.set(x, y, stone[1]);
                    }
                }
            }
        }
        for y in (y0..y1).step_by(4) {
            for x in (x0..x1).step_by(7) {
                let xx = x + (y / 4 % 2) * 3;
                for k in 0..4 {
                    if let Some(c) = cv.get(xx, y + k) {
                        if stone.contains(&c) {
                            cv.set(xx, y + k, stone[1]);
                        }
                    }
                }
            }
        }
    }
    // the passage: dark, with two lit jambs and a great lintel across the top
    cv.rect(56, 48, 26, 18, [16, 12, 24]);
    cv.rect(56, 48, 26, 3, [30, 24, 40]);
    for k in 0..3 {
        cv.rect(60 + k * 4, 54 + k * 2, 18 - k * 8, 1, [38, 32, 52]);
    }
    let jamb = |x0: f32| [(x0, 67.0), (x0 + 0.4, 46.0), (x0 + 7.0, 46.0), (x0 + 7.4, 67.0)];
    let st = Stone { pal: &stone, round: 3.0, facets: 2, strata: 0.04, grain: 0.12, seed: 8, lift: 0.04 };
    faceted(&mut cv, &jamb(49.0), &st, None);
    faceted(&mut cv, &jamb(82.0), &st, None);
    let st = Stone { round: 4.0, facets: 4, seed: 9, lift: -0.02, ..st };
    faceted(&mut cv, &[(46.0, 47.0), (47.0, 36.0), (91.0, 36.0), (92.0, 47.0)], &st, None);
    lichen6(&mut cv, 3, 14, (44, 36, 94, 66));
    // kerb stones round the foot, and a trodden apron of earth in front of the door
    for i in 0..9 {
        let a = i as f32 / 8.0;
        let x = 14.0 + a * 108.0;
        let y = cy + 14.0 * (1.0 - ((x - cx) / 58.0).powi(2)).max(0.0).sqrt() + 1.0;
        if (x - cx).abs() < 22.0 {
            continue;
        }
        let r = 3.2 + rnd(i, 1, 7) * 1.6;
        lump(&mut cv, x, y, r * 1.3, r * 0.8, &stone, i as u32 + 5, 0.1, -0.04, 0.2);
    }
    for y in 66..76 {
        for x in 50..90 {
            let (dx, dy) = ((x as f32 - 70.0) / 20.0, (y as f32 - 66.0) / 9.0);
            if dx * dx + dy * dy < 1.0 && dither_pick(x, y) > (dx * dx + dy * dy) * 0.9 {
                cv.set(x, y, earth[tone(0.5 + (rnd(x, y, 2) - 0.5) * 0.3, x, y, 0.4)]);
            }
        }
    }
    finish(cv, 68, 68)
}

/// An ordered-dither threshold in 0..1 for fading a pixel in or out.
pub(super) fn dither_pick(x: i32, y: i32) -> f32 {
    const M: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    (M[(y & 3) as usize][(x & 3) as usize] as f32 + 0.5) / 16.0
}

// ---------------------------------------------------------------------------------------------------------------
// the druid's cauldron
// ---------------------------------------------------------------------------------------------------------------

/// A cauldron hung from a tripod of lashed poles over a ring of stones, with embers below and herbs drying above.
pub fn cauldron() -> Sprite {
    let (w, h) = (64, 64);
    let mut cv = Cv::new(w, h);
    let wood = ramp6([140, 98, 58]);
    let iron = ramp6([76, 86, 116]);
    let soot = ramp6([62, 50, 54]);
    let cx = 32.0f32;
    // the ring of stones and the bed of ash and embers
    cv.ell(cx, 54.0, 17.0, 6.6, soot[1]);
    cv.ell(cx, 54.0, 13.5, 4.8, [30, 22, 26]);
    for i in 0..9 {
        let a = i as f32 / 9.0 * std::f32::consts::TAU + 0.3;
        let (x, y) = (cx + a.cos() * 16.5, 54.0 + a.sin() * 6.2);
        if a.sin() < 0.0 {
            disc(&mut cv, x, y, 3.0, &soot, -0.06);
        }
    }
    // back leg of the tripod first
    pole(&mut cv, (cx, 9.0), (cx + 2.0, 47.0), 2.4, &wood);
    // the pot hangs on a chain from the lashing
    for k in 0..7 {
        cv.set(cx as i32 + (k % 2), 12 + k * 2, if k % 2 == 0 { iron[4] } else { iron[1] });
    }
    // flames licking up under the pot
    let flame = ramp6([255, 150, 40]);
    for (x, h) in [(-7.0f32, 7.0f32), (-3.0, 11.0), (1.0, 13.0), (5.0, 9.0), (8.0, 6.0)] {
        lump(&mut cv, cx + x, 50.0 - h * 0.5, 2.2, h * 0.55, &flame, (x * 9.0) as u32 + 40, 0.15, 0.1, 0.0);
    }
    for (x, y) in [(cx - 3.0, 52.0), (cx + 2.0, 51.0), (cx + 5.0, 53.0)] {
        cv.set(x as i32, y as i32, [255, 236, 130]);
    }
    // the pot: a squat iron sphere with a rolled rim and the brew glowing in the mouth
    lump(&mut cv, cx, 37.0, 13.0, 11.5, &iron, 5, 0.02, 0.0, 0.0);
    cv.rect(21, 31, 3, 2, iron[5]);
    cv.rect(24, 29, 3, 1, iron[5]);
    cv.ell(cx, 27.8, 12.6, 4.2, iron[2]);
    cv.ell(cx, 27.4, 11.8, 3.5, iron[0]);
    cv.ell(cx, 27.8, 10.2, 2.7, [86, 184, 80]);
    cv.ell(cx, 27.4, 7.6, 1.8, [176, 236, 96]);
    for i in 0..6 {
        cv.set(cx as i32 - 7 + i * 3, 26 + (i % 2), [252, 252, 190]);
    }
    // soot streaks and two little legs
    for x in [25, 32, 39] {
        cv.rect(x, 45, 2, 2, iron[0]);
    }
    // the two front legs, lashed together at the top with rope and crossed
    pole(&mut cv, (cx - 2.0, 8.0), (cx - 19.0, 54.0), 2.6, &wood);
    pole(&mut cv, (cx + 2.0, 8.0), (cx + 19.0, 54.0), 2.6, &wood);
    for k in 0..3 {
        cv.rect(cx as i32 - 3, 7 + k * 2, 7, 1, [214, 196, 140]);
    }
    cv.set(cx as i32 - 1, 5, wood[4]);
    cv.set(cx as i32 + 1, 5, wood[2]);
    // bundles of herbs hung from the legs, and a ladle leaning on the right
    for (x, y, c) in
        [(cx - 11.0, 28.0, [96, 150, 62]), (cx + 12.0, 32.0, [188, 170, 88]), (cx - 15.0, 40.0, [150, 90, 130])]
    {
        lump(&mut cv, x, y + 3.0, 2.0, 3.6, &ramp6(c), x as u32, 0.1, 0.0, 0.2);
        cv.line(x as i32, y as i32 - 1, x as i32, y as i32 + 1, wood[1]);
    }
    cv.thick(cx + 24.0, 42.0, cx + 21.0, 58.0, 1.4, 1.4, wood[4]);
    lump(&mut cv, cx + 25.0, 40.0, 2.6, 2.0, &iron, 2, 0.05, 0.0, 0.0);
    blades(&mut cv, cx, 60.0, 24.0, 18, &ramp6([84, 152, 58]), 7);
    finish(cv, 32, 58)
}

// ---------------------------------------------------------------------------------------------------------------
// standing stones and trilithons
// ---------------------------------------------------------------------------------------------------------------

/// A standing stone. The three shapes (`seed % 3`) are a tall blade, a broad wedge with a leaning top and a squat
/// pillar carved with a spiral; all sit in a skirt of packing stones and turf.
pub fn standing_stone(seed: u32) -> Sprite {
    use crate::paint::{Stone, faceted, lichen6};
    let mut cv = Cv::new(44, 76);
    let pal = ramp6([150, 148, 160]);
    let moss = ramp6([84, 154, 58]);
    let shape = seed % 3;
    let j = |i: i32| (rnd(i, 5, seed) - 0.5) * 2.0;
    let pts: Vec<(f32, f32)> = match shape {
        0 => vec![
            (13.0, 66.0),
            (14.0, 48.0),
            (14.5, 30.0),
            (16.0, 14.0),
            (20.0, 5.0),
            (24.0, 9.0),
            (27.0, 22.0),
            (28.5, 40.0),
            (29.0, 56.0),
            (30.0, 66.0),
        ],
        1 => vec![
            (7.0, 66.0),
            (9.0, 50.0),
            (11.0, 34.0),
            (16.0, 20.0),
            (24.0, 12.0),
            (33.0, 10.0),
            (36.0, 18.0),
            (35.0, 38.0),
            (37.0, 54.0),
            (38.0, 66.0),
        ],
        _ => vec![
            (10.0, 66.0),
            (10.5, 52.0),
            (11.0, 40.0),
            (13.0, 33.0),
            (19.0, 30.0),
            (27.0, 31.0),
            (32.0, 36.0),
            (33.0, 50.0),
            (34.0, 66.0),
        ],
    };
    let pts: Vec<(f32, f32)> = pts
        .iter()
        .enumerate()
        .map(|(i, p)| (p.0 + j(i as i32), p.1 + if p.1 < 64.0 { j(i as i32 + 9) } else { 0.0 }))
        .collect();
    // packing stones at the foot, behind the monolith
    for (x, y, r) in [(9.0f32, 66.0f32, 4.0f32), (34.0, 67.0, 4.6), (22.0, 69.0, 3.2)] {
        lump(&mut cv, x, y, r * 1.4, r, &pal, (x * 3.0) as u32, 0.12, -0.08, 0.2);
    }
    let st = Stone { pal: &pal, round: 6.0, facets: 6, strata: 0.06, grain: 0.14, seed, lift: 0.0 };
    let mf = |x: i32, y: i32| -> f32 {
        let low = ((y as f32 - 40.0) / 24.0).clamp(0.0, 1.0);
        low * 0.9 + (vnoise(x as f32 * 0.25, y as f32 * 0.25, seed + 4) - 0.55).max(0.0) * 1.2
    };
    faceted(&mut cv, &pts, &st, Some((&moss, &mf)));
    lichen6(&mut cv, seed, 22, (8, 6, 38, 62));
    if shape == 2 {
        // a spiral pecked into the face, its lower rim catching the light
        let (sx, sy) = (22.0f32, 46.0f32);
        let mut last = (sx, sy);
        for k in 1..46 {
            let t = k as f32 * 0.28;
            let r = 0.5 + t * 0.55;
            let p = (sx + t.cos() * r, sy + t.sin() * r * 0.9);
            cv.line(last.0.round() as i32, last.1.round() as i32, p.0.round() as i32, p.1.round() as i32, pal[1]);
            cv.set(p.0.round() as i32, p.1.round() as i32 + 1, pal[5]);
            last = p;
        }
    }
    blades(&mut cv, 22.0, 69.0, 18.0, 16, &moss, seed);
    finish(cv, 22, 67)
}

/// A pair of uprights capped by a lintel, seen a little from the side so that every block shows a lit top, a front
/// and a dark flank. `seed % 3` gives the whole trilithon, one with a leaning upright, or a ruin with the lintel down.
pub fn trilithon(seed: u32) -> Sprite {
    use crate::paint::{Stone, faceted, lichen6};
    let mut cv = Cv::new(84, 74);
    let pal = ramp6([148, 150, 162]);
    let moss = ramp6([84, 154, 58]);
    let kind = seed % 3;
    let j = |i: i32, s: u32| (rnd(i, 2, seed + s) - 0.5) * 1.6;
    let block = |cv: &mut Cv, front: &[(f32, f32)], top: &[(f32, f32)], side: &[(f32, f32)], s: u32| {
        let st = Stone { pal: &pal, round: 4.0, facets: 3, strata: 0.04, grain: 0.14, seed: seed + s, lift: 0.0 };
        let mf = |x: i32, y: i32| -> f32 {
            let low = ((y as f32 - 48.0) / 20.0).clamp(0.0, 1.0);
            low * 0.8 + (vnoise(x as f32 * 0.25, y as f32 * 0.25, seed + s) - 0.6).max(0.0)
        };
        faceted(cv, front, &st, Some((&moss, &mf)));
        faceted(cv, side, &Stone { lift: -0.3, round: 2.0, facets: 1, ..st }, None);
        faceted(cv, top, &Stone { lift: 0.26, round: 2.5, facets: 2, ..st }, None);
    };
    // an upright: front face, flank on its right, and the lit top; `lean` shifts the head sideways
    let upright = |cv: &mut Cv, x0: f32, top_y: f32, lean: f32, s: u32| {
        let wdt = 15.0;
        let front = [
            (x0, 66.0),
            (x0 + 0.6 + j(1, s), 46.0),
            (x0 + 1.0 + lean * 0.5, top_y + 8.0),
            (x0 + lean + 1.0, top_y + j(2, s)),
            (x0 + wdt - 1.5 + lean, top_y + 0.6),
            (x0 + wdt + lean * 0.7, top_y + 14.0),
            (x0 + wdt - 0.5, 48.0),
            (x0 + wdt, 66.0),
        ];
        let side = [
            (x0 + wdt, 66.0),
            (x0 + wdt - 0.5, 48.0),
            (x0 + wdt + lean * 0.7, top_y + 14.0),
            (x0 + wdt + 5.0 + lean, top_y + 10.0),
            (x0 + wdt + 5.0, 62.0),
        ];
        let top = [
            (x0 + lean + 1.0, top_y + j(2, s)),
            (x0 + wdt - 1.5 + lean, top_y + 0.6),
            (x0 + wdt + 5.0 + lean, top_y + 10.0),
            (x0 + wdt + lean * 0.7, top_y + 14.0),
        ];
        block(cv, &front, &top, &side, s);
    };
    let ground = |cv: &mut Cv, x: f32| {
        for (dx, r) in [(-3.0f32, 3.6f32), (8.0, 2.8), (19.0, 3.2)] {
            lump(cv, x + dx, 67.0, r * 1.4, r, &pal, (x + dx) as u32, 0.12, -0.08, 0.2);
        }
    };
    match kind {
        0 | 1 => {
            let lean = if kind == 1 { 4.0 } else { 0.0 };
            ground(&mut cv, 8.0);
            ground(&mut cv, 56.0);
            upright(&mut cv, 8.0, 22.0, 0.0, 1);
            upright(&mut cv, 56.0, 22.0 + lean * 0.5, lean, 2);
            // the lintel: front, flank and a lit top, seated on tenons
            let ly = 11.0 + lean * 0.25;
            let front = [
                (3.0, ly + 12.0),
                (2.0, ly + 2.0),
                (4.0, ly),
                (74.0 + lean, ly),
                (76.0 + lean, ly + 2.0),
                (75.0 + lean, ly + 12.0),
            ];
            let side =
                [(75.0 + lean, ly + 12.0), (76.0 + lean, ly + 2.0), (81.0 + lean, ly - 2.0), (80.0 + lean, ly + 9.0)];
            let top = [(4.0, ly), (74.0 + lean, ly), (81.0 + lean, ly - 4.0), (11.0, ly - 4.0)];
            block(&mut cv, &front, &top, &side, 3);
            // the lintel throws a shadow on the uprights under it
            for y in (ly as i32 + 12)..(ly as i32 + 17) {
                for x in 6..70 {
                    if let Some(c) = cv.get(x, y) {
                        if pal.contains(&c) || moss.contains(&c) {
                            cv.set(x, y, shade(c, 0.74 + (y - ly as i32 - 12) as f32 * 0.05));
                        }
                    }
                }
            }
        }
        _ => {
            // a ruin: one upright still stands, its lintel has slid to the ground beside it
            ground(&mut cv, 8.0);
            ground(&mut cv, 44.0);
            upright(&mut cv, 8.0, 20.0, 1.0, 1);
            upright(&mut cv, 58.0, 46.0, 0.0, 2);
            let front = [(34.0, 70.0), (33.0, 63.0), (35.0, 61.0), (70.0, 61.0), (72.0, 63.0), (71.0, 70.0)];
            let side = [(71.0, 70.0), (72.0, 63.0), (77.0, 59.0), (76.0, 66.0)];
            let top = [(35.0, 61.0), (70.0, 61.0), (77.0, 57.0), (42.0, 57.0)];
            block(&mut cv, &front, &top, &side, 3);
        }
    }
    lichen6(&mut cv, seed + 5, 30, (2, 6, 80, 66));
    blades(&mut cv, 24.0, 68.0, 22.0, 10, &moss, seed);
    blades(&mut cv, 66.0, 68.0, 18.0, 8, &moss, seed + 2);
    finish(cv, 42, 66)
}

// ---------------------------------------------------------------------------------------------------------------
// barrel, camp fire and the sacred oak
// ---------------------------------------------------------------------------------------------------------------

/// A bound oak cask with a companion: a wooden pail, a sack of grain or a second cask on its side (`v % 3`).
pub fn barrel(v: u32) -> Sprite {
    let mut cv = Cv::new(40, 34);
    let wood = ramp6([166, 110, 58]);
    let iron = ramp6([98, 108, 134]);
    let sack = ramp6([212, 190, 142]);
    // the companion goes behind the cask
    match v % 3 {
        0 => {
            // a stave pail with a rope handle
            for y in 16..29 {
                let half = 4.0 + (y - 16) as f32 * -0.1;
                for x in (28.0 - half) as i32..(28.0 + half) as i32 {
                    let u = (x as f32 + 0.5 - 28.0) / half;
                    let l = 0.44 + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.4
                        - ((x % 3 == 0) as i32 as f32) * 0.12;
                    cv.set(x, y, wood[tone(l, x, y, 0.5)]);
                }
            }
            cv.ell(28.0, 16.0, 4.2, 1.5, wood[1]);
            cv.ell(28.0, 16.0, 3.4, 1.0, [38, 62, 96]);
            cv.rect(24, 22, 9, 1, iron[3]);
            cv.line(24, 16, 28, 11, [200, 180, 130]);
            cv.line(32, 16, 28, 11, [160, 140, 100]);
        }
        1 => {
            lump(&mut cv, 29.0, 22.0, 6.4, 7.2, &sack, 4, 0.08, 0.0, 0.2);
            cv.line(26, 16, 31, 16, sack[1]);
            cv.set(28, 15, sack[4]);
            cv.set(29, 15, sack[4]);
        }
        _ => {
            // a second cask lying on its side, its end towards us
            for x in 20..38 {
                let t = (x as f32 - 20.0) / 18.0;
                let half = 4.6 + (t * std::f32::consts::PI).sin() * 1.3;
                for y in (24.0 - half) as i32..(24.0 + half) as i32 {
                    let u = (y as f32 + 0.5 - 24.0) / half;
                    let l = 0.46 + facing(0.0, u * 0.9, (1.0 - u * u).max(0.0).sqrt()) * 0.4
                        - ((x % 3 == 0) as i32 as f32) * 0.1;
                    cv.set(x, y, wood[tone(l, x, y, 0.5)]);
                }
            }
            for hx in [23, 34] {
                cv.rect(hx, 19, 1, 10, iron[3]);
            }
        }
    }
    // the upright cask: staves swelling at the belly, two iron hoops and a lid
    for y in 6..30 {
        let t = (y as f32 - 6.0) / 24.0;
        let half = 7.0 + (t * std::f32::consts::PI).sin() * 1.8;
        for x in (14.0 - half).round() as i32..(14.0 + half).round() as i32 {
            let u = (x as f32 + 0.5 - 14.0) / half;
            let nz = (1.0 - u * u).max(0.0).sqrt();
            let stave = (x + 30) % 4 == 0;
            let l = 0.44 + facing(u * 0.9, 0.0, nz) * 0.42 - if stave { 0.15 } else { 0.0 }
                + (rnd(x, y / 3, 3) - 0.5) * 0.08;
            cv.set(x, y, wood[tone(l, x, y, 0.5)]);
        }
    }
    for hy in [10, 25] {
        let t = (hy as f32 - 6.0) / 24.0;
        let half = 7.0 + (t * std::f32::consts::PI).sin() * 1.8;
        for x in (14.0 - half).round() as i32..(14.0 + half).round() as i32 {
            let u = (x as f32 + 0.5 - 14.0) / half;
            cv.set(
                x,
                hy,
                iron[if u < -0.2 {
                    4
                } else if u < 0.45 {
                    3
                } else {
                    1
                }],
            );
            cv.set(x, hy + 1, iron[if u < 0.3 { 2 } else { 0 }]);
        }
    }
    cv.ell(14.0, 7.0, 7.4, 2.8, wood[1]);
    cv.ell(14.0, 6.6, 6.6, 2.3, wood[4]);
    cv.line(9, 6, 19, 6, wood[3]);
    cv.line(10, 7, 18, 7, wood[2]);
    cv.rect(13, 5, 2, 2, wood[0]);
    finish(cv, 15, 29)
}

/// A camp fire: a ring of blackened stones round an ash bed, a tipi of charred logs, and two log seats. The flames
/// and smoke are drawn over it by `ambient`.
pub fn bonfire() -> Sprite {
    let mut cv = Cv::new(72, 48);
    let stone = ramp6([148, 144, 150]);
    let soot = ramp6([58, 46, 50]);
    let log = ramp6([132, 86, 46]);
    let char_ = ramp6([54, 40, 38]);
    // log seats either side
    for (x, y, flip) in [(10.0f32, 36.0f32, false), (60.0, 38.0, true)] {
        for k in 0..16 {
            let xx = x - 8.0 + k as f32;
            let half = 3.8;
            for yy in (y - half) as i32..(y + half) as i32 {
                let u = (yy as f32 + 0.5 - y) / half;
                let l = 0.46 + facing(0.0, u * 0.9, (1.0 - u * u).max(0.0).sqrt()) * 0.4 + (rnd(k, yy, 6) - 0.5) * 0.1;
                cv.set(xx as i32, yy, log[tone(l, xx as i32, yy, 0.5)]);
            }
        }
        let ex = if flip { x - 8.0 } else { x + 7.0 };
        cv.ell(ex, y, 1.8, 3.8, [226, 192, 138]);
        cv.ell(ex, y, 0.8, 2.0, [190, 150, 100]);
    }
    cv.ell(36.0, 35.0, 19.0, 8.0, soot[1]);
    cv.ell(36.0, 35.0, 15.0, 5.8, [24, 18, 22]);
    for i in 0..12 {
        let a = i as f32 / 12.0 * std::f32::consts::TAU + 0.2;
        let (x, y) = (36.0 + a.cos() * 18.0, 35.0 + a.sin() * 7.4);
        let pal = if a.sin() > 0.1 { &stone } else { &soot };
        lump(&mut cv, x, y, 4.6, 3.4, pal, i as u32 * 3 + 1, 0.12, if a.sin() < -0.2 { -0.1 } else { 0.0 }, 0.3);
    }
    // a tipi of seven logs leaning on one another, charred at the top
    for k in 0..7 {
        let a = k as f32 / 7.0 * std::f32::consts::TAU;
        let base = (36.0 + a.cos() * 9.0, 35.0 + a.sin() * 3.6);
        let tip = (36.0 + a.cos() * 1.6, 20.0 + a.sin() * 0.6);
        let front = a.sin() > 0.0;
        let lit = if a.cos() < 0.0 { 3 } else { 2 };
        cv.thick(base.0, base.1, tip.0, tip.1, 3.2, 2.2, log[if front { lit } else { 1 }]);
        cv.thick(base.0 - 0.8, base.1 - 0.4, tip.0 - 0.5, tip.1, 1.2, 1.0, log[if front { lit + 2 } else { 2 }]);
        cv.thick(
            tip.0 + (base.0 - tip.0) * 0.6,
            tip.1 + (base.1 - tip.1) * 0.6,
            tip.0,
            tip.1,
            2.6,
            2.0,
            char_[if front { 2 } else { 1 }],
        );
    }
    for (x, y) in [(31, 34), (36, 33), (41, 34), (34, 36), (39, 36)] {
        cv.set(x, y, [255, 150, 40]);
    }
    finish(cv, 36, 40)
}

/// The sacred oak: a vast gnarled trunk with a hollow, bare limbs reaching out, five separate masses of foliage with
/// gaps between, bunches of mistletoe and ribbons tied to a low bough.
pub fn ancient_oak(seed: u32) -> Sprite {
    let (w, h) = (128, 116);
    let mut cv = Cv::new(w, h);
    let bark = ramp6([100, 74, 52]);
    let mossy = ramp6([74, 142, 52]);
    let leaf = ramp6([36, 112, 58]);
    let mist = ramp6([140, 182, 62]);
    let cx = 64.0f32;
    // limbs first, so the foliage sits on them
    let limbs = [
        ((cx - 5.0, 74.0), (cx - 21.0, 48.0), 7.0),
        ((cx + 5.0, 74.0), (cx + 23.0, 50.0), 7.0),
        ((cx, 72.0), (cx - 2.0, 40.0), 6.0),
        ((cx - 8.0, 86.0), (cx - 24.0, 80.0), 2.6),
    ];
    for (a, b, wd) in limbs {
        pole(&mut cv, a, b, wd, &bark);
    }
    // the trunk: wide at the foot, fluted, with a hollow
    for y in 68..106 {
        let t = (y as f32 - 68.0) / 38.0;
        let half = 9.0 + t * t * 11.0 + (vnoise(0.0, y as f32 * 0.25, seed) - 0.5) * 3.0;
        for x in (cx - half).round() as i32..(cx + half).round() as i32 {
            let u = (x as f32 + 0.5 - cx) / half;
            let nz = (1.0 - u * u).max(0.0).sqrt();
            let flute = ((u * 4.2 + vnoise(x as f32 * 0.1, y as f32 * 0.12, seed) * 2.0).sin() * 0.5 + 0.5) * 0.2;
            let l = 0.42 + facing(u * 0.9, 0.0, nz) * 0.4 - flute
                + (vnoise(x as f32 * 0.7, y as f32 * 0.08, seed + 3) - 0.5) * 0.2;
            let mut c = bark[tone(l, x, y, 0.5)];
            if vnoise(x as f32 * 0.3, y as f32 * 0.3, seed + 9) + t * 0.45 - (u + 1.0) * 0.1 > 1.0 {
                c = mossy[tone(l, x, y, 0.5)];
            }
            cv.set(x, y, c);
        }
    }
    // buttress roots
    for (dir, len) in [(-1.0f32, 12.0f32), (1.0, 14.0), (-0.45, 7.0), (0.5, 8.0)] {
        pole(&mut cv, (cx + dir * 12.0, 100.0), (cx + dir * (12.0 + len), 107.0), 4.0, &bark);
    }
    // the hollow, with a few offerings left in it
    cv.ell(cx - 1.0, 92.0, 5.2, 7.6, bark[0]);
    cv.ell(cx - 1.0, 93.0, 3.8, 6.0, [16, 12, 18]);
    cv.rect(cx as i32 - 5, 86, 1, 6, bark[5]);
    cv.set(cx as i32 - 3, 98, [236, 196, 90]);
    cv.set(cx as i32 - 1, 98, [214, 70, 60]);
    // foliage masses, back ones darker, front ones lit
    let masses: [(f32, f32, f32, f32, f32); 6] = [
        (-38.0, 38.0, 24.0, 18.0, -0.2),
        (38.0, 42.0, 24.0, 17.0, -0.22),
        (-8.0, 20.0, 26.0, 19.0, -0.12),
        (18.0, 24.0, 24.0, 18.0, -0.1),
        (-20.0, 46.0, 22.0, 15.0, -0.06),
        (22.0, 50.0, 22.0, 14.0, -0.1),
    ];
    for (i, (dx, y, rx, ry, lift)) in masses.iter().enumerate() {
        let (x, y) = (cx + dx, *y);
        lump(&mut cv, x, y, *rx, *ry, &leaf, seed + i as u32 * 7, 0.08, *lift, 0.12);
        let n = 10;
        for k in 0..n {
            let a = k as f32 / n as f32 * std::f32::consts::TAU + rnd(k, i as i32, seed) * 0.5;
            let face = (a - 4.0).cos();
            let (px, py) = (x + a.cos() * rx * 0.78, y + a.sin() * ry * 0.78);
            lump(&mut cv, px, py, 5.6, 5.0, &leaf, seed + 90 + k as u32, 0.2, lift + face * 0.13, 0.1);
        }
    }
    specks(&mut cv, 8, 6, 120, 70, &leaf, 90, seed);
    // mistletoe: round bunches in the forks, pale berries and a hanging tuft
    for (i, (x, y)) in
        [(-30.0f32, 58.0f32), (-14.0, 44.0), (4.0, 50.0), (26.0, 48.0), (38.0, 60.0), (-2.0, 66.0)].iter().enumerate()
    {
        lump(&mut cv, cx + x, *y, 5.0, 4.2, &mist, seed + i as u32, 0.14, 0.04, 0.3);
        cv.set((cx + x) as i32 - 1, *y as i32 + 3, [250, 246, 232]);
        cv.set((cx + x) as i32 + 1, *y as i32 + 4, [250, 246, 232]);
    }
    // ribbons tied to a low bough
    for (k, c) in [[204, 58, 58], [236, 196, 70], [244, 244, 236]].iter().enumerate() {
        let x = cx as i32 - 26 + k as i32 * 2;
        cv.line(x, 81, x + (k as i32 - 1), 90 + k as i32, *c);
    }
    finish(cv, 64, 104)
}
