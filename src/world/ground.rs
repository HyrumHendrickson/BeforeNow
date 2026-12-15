use super::*;

pub(super) fn paint_base(room: &Room) -> Cv {
    let mut cv = Cv::filled(AW, AH, [0, 0, 0]);
    let sd = room.seed;
    // the slow base noise is shared by each 2x2 block of pixels
    let mut row = vec![0.0f32; AW as usize / 2 + 1];
    for y in 0..AH {
        if y % 2 == 0 {
            for (i, v) in row.iter_mut().enumerate() {
                *v = fbm((i as i32 * 2 + 1) as f32, (y + 1) as f32, 64.0, sd);
            }
        }
        for x in 0..AW {
            let n = row[x as usize / 2];
            cv.set(x, y, hollows::terrain(room.theme, x, y, sd, n));
        }
    }

    // plazas first so paths run over them
    for (r, round) in &room.plazas {
        let (cx, cy) = ((r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0);
        for y in r.y0 as i32..=r.y1 as i32 {
            for x in r.x0 as i32..=r.x1 as i32 {
                let (dx, dy) = ((x as f32 - cx) / ((r.x1 - r.x0) / 2.0), (y as f32 - cy) / ((r.y1 - r.y0) / 2.0));
                let inside = if *round { dx * dx + dy * dy <= 1.0 } else { true };
                if !inside {
                    continue;
                }
                let edge = if *round {
                    dx * dx + dy * dy > 0.88
                } else {
                    (x as f32 - r.x0) < 2.0
                        || (r.x1 - x as f32) < 2.0
                        || (y as f32 - r.y0) < 2.0
                        || (r.y1 - y as f32) < 2.0
                };
                cv.set(
                    x,
                    y,
                    match look::of(room.theme) {
                        Some(l) => (l.plaza)(x, y, edge, sd),
                        None => hollows::plaza_pixel(x, y, edge, sd),
                    },
                );
            }
        }
    }

    // paths: first the distance to the nearest part of the path, found segment by segment so that each
    // pixel is only compared with the pieces near it
    // the fields are merged with a smooth minimum so that roads fuse into one surface at a junction instead of
    // being painted one over the other
    let reach = room.path_w / 2.0 + 4.0;
    let field_of = |path: &Vec<(f32, f32)>| {
        let pts = smooth_path(path);
        let mut dist = vec![f32::MAX; (AW * AH) as usize];
        for w in pts.windows(2) {
            let (x0, x1) = (w[0].0.min(w[1].0) - reach, w[0].0.max(w[1].0) + reach);
            let (y0, y1) = (w[0].1.min(w[1].1) - reach, w[0].1.max(w[1].1) + reach);
            for y in (y0.max(0.0) as i32)..(y1.min(AH as f32 - 1.0) as i32) {
                for x in (x0.max(0.0) as i32)..(x1.min(AW as f32 - 1.0) as i32) {
                    let d = dist_to_segment((x as f32, y as f32), w[0], w[1]);
                    let k = (y * AW + x) as usize;
                    if d < dist[k] {
                        dist[k] = d;
                    }
                }
            }
        }
        dist
    };
    let mut fields: Vec<Vec<f32>> = Vec::new();
    for path in &room.paths {
        let f = field_of(path);
        match fields.last_mut() {
            Some(all) => {
                for (a, b) in all.iter_mut().zip(f) {
                    *a = if *a == f32::MAX {
                        b
                    } else if b == f32::MAX {
                        *a
                    } else {
                        let h = (12.0 - (*a - b).abs()).max(0.0) / 12.0;
                        a.min(b) - h * h * 3.0
                    };
                }
            }
            _ => fields.push(f),
        }
    }
    for dist in &fields {
        for y in 0..AH {
            for x in 0..AW {
                let d = dist[(y * AW + x) as usize];
                if d > reach {
                    continue;
                }
                let wob = (vnoise(x as f32 / 10.0, y as f32 / 10.0, sd + 21) - 0.5) * 7.0;
                let half = room.path_w / 2.0 + wob;
                if d < half {
                    let at = |xx: i32, yy: i32| {
                        let v = dist[(yy.clamp(0, AH - 1) * AW + xx.clamp(0, AW - 1)) as usize];
                        if v == f32::MAX { d + 1.5 } else { v }
                    };
                    let (gx, gy) = (at(x + 1, y) - at(x - 1, y), at(x, y + 1) - at(x, y - 1));
                    let len = (gx * gx + gy * gy).sqrt().max(0.001);
                    cv.set(x, y, hollows::path_pixel(room.theme, d / half.max(1.0), (gx / len, gy / len), x, y, sd));
                }
            }
        }
    }

    cv
}

/// Everything after the ground, plazas and paths: water (the only part that changes from frame to frame), decks,
/// mountains, scattered detail, marks and the shaded border.
pub(super) fn paint_rest(room: &Room, mut cv: Cv, phase: u32) -> Cv {
    let sd = room.seed;
    // water
    for w in &room.water {
        for y in 0..AH {
            for x in 0..AW {
                let d = w.depth(x as f32, y as f32, sd);
                if d > 0.0 {
                    let frames = frames_for(room) as u32;
                    cv.set(
                        x,
                        y,
                        match look::of(room.theme) {
                            Some(l) => (l.water)(d, x, y, phase, frames, sd),
                            None => hollows::water(d, x, y, phase, frames, sd),
                        },
                    );
                } else if d > -7.0 {
                    let under = cv.get(x, y).unwrap_or([60, 120, 60]);
                    cv.set(
                        x,
                        y,
                        match look::of(room.theme) {
                            Some(l) => (l.beach)(d, x, y, sd, under),
                            None => hollows::beach(d, x, y, sd, under),
                        },
                    );
                }
            }
        }
    }

    // decks and bridges
    let wet = |x: i32, y: i32| room.in_water(x as f32, y as f32);
    for d in &room.decks {
        match look::of(room.theme) {
            Some(l) => (l.deck)(&mut cv, (d.x0, d.y0, d.x1, d.y1), sd, &wet),
            None => hollows::deck(&mut cv, (d.x0, d.y0, d.x1, d.y1), sd, &wet),
        }
    }

    if room.marks.iter().any(|m| matches!(m, Mark::Mountains)) {
        match look::of(room.theme).and_then(|l| l.range) {
            Some(range) => range(&mut cv, sd),
            None => paint_mountains(&mut cv, sd),
        }
    }

    // a paved court stands on a platform: give the paving its front face
    if let Some(front) = look::of(room.theme).and_then(|l| l.plaza_front) {
        for (r, round) in &room.plazas {
            if !*round {
                front(&mut cv, (r.x0, r.y0, r.x1, r.y1), sd);
            }
        }
    }

    // worn ground round the big props, then scattered ground detail
    match look::of(room.theme) {
        Some(l) => (l.skirts)(&mut cv, &room.props, sd),
        None => hollows::skirts(&mut cv, &room.props, sd),
    }
    decorate(room, &mut cv);
    paint_marks(room, &mut cv);
    crate::shadows::cast(&mut cv, &room.props, sd);

    // the sides of a pier or bridge cast a little shadow on the water
    // the forest and the like fall into shadow towards the border
    let dark = match room.theme {
        Theme::Forest => 0.5,
        Theme::Maya => 0.38,
        Theme::Himalaya | Theme::Arctic => 0.2,
        Theme::Downs | Theme::Prairie => 0.25,
        Theme::Lotus => 0.22,
        Theme::China => 0.3,
        Theme::Outback | Theme::Canyon | Theme::Cay | Theme::Lagoon | Theme::Pacific => 0.28,
        Theme::Egypt | Theme::Mesopotamia | Theme::Greece => 0.18,
        _ => 0.3,
    };
    for y in 0..AH {
        for x in 0..AW {
            let dx = ((BAND_W + 26.0 - x as f32).max(0.0)).max((x as f32 - (AW as f32 - BAND_E - 26.0)).max(0.0));
            let dy = ((BAND_N + 26.0 - y as f32).max(0.0)).max((y as f32 - (AH as f32 - BAND_S - 26.0)).max(0.0));
            let d = dx.max(dy) / 26.0;
            if d > 0.0 {
                if let Some(c) = cv.get(x, y) {
                    let k = 1.0 - (d * dark).min(0.6) * (0.75 + 0.25 * dither(x, y) * 2.0);
                    cv.set(
                        x,
                        y,
                        [(c[0] as f32 * k) as u8, (c[1] as f32 * k) as u8, (c[2] as f32 * k * 1.03).min(255.0) as u8],
                    );
                }
            }
        }
    }
    cv
}

/// A snow-capped range along the top of the Himalayan room, with dark forest at its foot.
pub(super) fn paint_mountains(cv: &mut Cv, seed: u32) {
    let ridge = |x: f32| {
        let k = (x / 150.0 + 0.6).sin().abs().powf(0.8) * 0.5
            + (x / 87.0 + 2.0).sin().abs().powf(1.2) * 0.35
            + vnoise(x / 30.0, 3.0, seed) * 0.3;
        86.0 - k * 74.0
    };
    for x in 0..AW {
        let top = ridge(x as f32);
        let slope = ridge(x as f32 + 7.0) - ridge(x as f32 - 7.0);
        for y in 0..100 {
            let fy = y as f32;
            if fy < top {
                let t = fy / 60.0;
                cv.set(x, y, mix([96, 150, 222], [176, 210, 244], t));
            } else {
                let depth = fy - top;
                let snow_line = 14.0 + vnoise(x as f32 / 14.0, fy / 9.0, seed + 2) * 18.0;
                // light comes from the upper left: slopes that rise to the right face it
                let lit = slope > 1.5;
                let dim = slope < -1.5;
                let c = if depth < snow_line {
                    if lit {
                        [250, 252, 255]
                    } else if dim {
                        [176, 194, 226]
                    } else {
                        [222, 232, 248]
                    }
                } else if fy > 82.0 + vnoise(x as f32 / 8.0, 1.0, seed) * 8.0 {
                    [30, 62, 56]
                } else if lit {
                    [136, 128, 140]
                } else if dim {
                    [74, 70, 96]
                } else {
                    [104, 98, 120]
                };
                let c = if rnd(x / 2, y / 2, seed) < 0.1 { shade(c, 0.93) } else { c };
                cv.set(x, y, c);
            }
        }
    }
}

pub(super) fn paint_marks(room: &Room, cv: &mut Cv) {
    for m in &room.marks {
        match *m {
            Mark::Rampart { cx, cy, rx, ry, gap } => {
                hollows::rampart(cv, cx, cy, rx, ry, gap, &|x, y| !cv_is_ground_light(room, x, y));
            }
            Mark::Seats { cx, cy, rx, ry } => olive::cavea(cv, cx, cy, rx, ry, room.seed),
            Mark::Chasm { x0 } => olive::gorge(cv, x0, room.seed),
            Mark::Cliff { x0, x1, y, h, polygonal, stair } => {
                let paint = look::of(room.theme).map_or(olive::cliff as look::CliffFn, |l| l.cliff);
                paint(cv, x0, x1, y, h, polygonal, stair, room.seed)
            }
            Mark::Mountains => {}
            Mark::Pool { cx, cy, rx, ry } => {
                for y in (cy - ry - 10.0) as i32..(cy + ry + 10.0) as i32 {
                    for x in (cx - rx - 10.0) as i32..(cx + rx + 10.0) as i32 {
                        let (fx, fy) = (x as f32, y as f32);
                        let wob = (vnoise(fx / 7.0, fy / 7.0, room.seed + 61) - 0.5) * 0.18;
                        let d = (((fx - cx) / rx).powi(2) + ((fy - cy) / ry).powi(2)).sqrt() + wob;
                        if d < 0.78 {
                            // milky turquoise, paler towards the middle, with a few bright bubbles
                            let k = d / 0.78;
                            let mut c = mix([170, 244, 232], [64, 178, 190], k);
                            if rnd(x / 2, y / 2, room.seed + 62) < 0.04 {
                                c = [240, 255, 250];
                            }
                            cv.set(x, y, c);
                        } else if d < 1.0 {
                            // the crust: cream and rust-orange bands
                            let band = ((d - 0.78) / 0.22 * 3.0) as i32;
                            let c: Rgb = match band {
                                0 => [238, 222, 176],
                                1 => [226, 164, 88],
                                _ => [246, 236, 206],
                            };
                            cv.set(x, y, if rnd(x, y, room.seed + 63) < 0.15 { shade(c, 0.9) } else { c });
                        } else if d < 1.12 {
                            cv.set(x, y, [112, 92, 74]);
                        }
                    }
                }
            }
            Mark::Reef => {
                let coral: [Rgb; 5] =
                    [[212, 128, 140], [222, 164, 104], [150, 128, 176], [172, 186, 116], [108, 152, 202]];
                for y in 0..AH {
                    for x in 0..AW {
                        let (fx, fy) = (x as f32, y as f32);
                        let d = room.water.iter().map(|w| w.depth(fx, fy, room.seed)).fold(f32::MIN, f32::max);
                        if !(6.0..150.0).contains(&d)
                            || room
                                .decks
                                .iter()
                                .any(|r| fx >= r.x0 - 4.0 && fx <= r.x1 + 4.0 && fy >= r.y0 - 4.0 && fy <= r.y1 + 4.0)
                        {
                            continue;
                        }
                        let Some(water) = cv.get(x, y) else { continue };
                        let patch = vnoise(fx / 15.0, fy / 15.0, room.seed + 51);
                        let fade = (d / 150.0).clamp(0.0, 1.0) * 0.32;
                        if patch > 0.57 + fade {
                            // a colony: each cell of nine pixels is one species, with a darker rim and light tips
                            let id = ((vnoise(fx / 80.0, fy / 80.0, room.seed + 7) * 5.0) as usize).min(4);
                            let c = coral[id];
                            let tip = rnd(x, y, room.seed + 3) < 0.22;
                            let c =
                                if patch > 0.66 + fade { if tip { shade(c, 1.18) } else { c } } else { shade(c, 0.72) };
                            cv.set(x, y, mix(water, c, 0.42));
                        } else if patch > 0.46 + fade * 0.5 && rnd(x / 2, y / 2, room.seed + 5) < 0.5 {
                            cv.set(x, y, mix(water, [34, 120, 84], 0.5));
                        }
                    }
                }
            }
            Mark::Pit { x0, y0, x1, y1 } => {
                for y in (y0 - 8.0) as i32..(y1 + 8.0) as i32 {
                    for x in (x0 - 8.0) as i32..(x1 + 8.0) as i32 {
                        let (fx, fy) = (x as f32, y as f32);
                        let inside = fx >= x0 && fx <= x1 && fy >= y0 && fy <= y1;
                        let c: Rgb = if inside {
                            // trenches: raised earth walls between the lanes the soldiers stand in
                            let lane = ((fx - x0) / 52.0).fract();
                            let n = rnd(x / 2, y / 2, room.seed);
                            if lane < 0.1 {
                                [150, 110, 76]
                            } else if n < 0.2 {
                                [176, 134, 96]
                            } else {
                                [190, 150, 108]
                            }
                        } else if fy < y0 || fx < x0 {
                            [226, 196, 150]
                        } else {
                            [120, 90, 64]
                        };
                        cv.set(x, y, c);
                    }
                }
            }
            Mark::ChalkHorse { x, y, s } => hollows::chalk_horse(cv, x, y, s),
        }
    }
}

pub(super) fn decorate(room: &Room, cv: &mut Cv) {
    let sd = room.seed;
    let ok = |room: &Room, x: i32, y: i32| {
        !room.in_water(x as f32, y as f32)
            && !(room.marks.iter().any(|m| matches!(m, Mark::Mountains)) && y < 100)
            && cv_is_ground(room, x, y)
    };
    hollows::decorate(room.theme, sd, cv, &|x, y| ok(room, x, y));
}
