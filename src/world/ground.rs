use super::*;

/// The ground colour at a pixel, given the room's base noise `n` there (it varies slowly, so it can be shared by
/// neighbouring pixels).
pub(super) fn terrain_with(theme: Theme, x: i32, y: i32, seed: u32, n: f32) -> Rgb {
    if hollows::redone(theme) {
        return hollows::terrain(theme, x, y, seed, n);
    }
    let (fx, fy) = (x as f32, y as f32);
    match theme {
        Theme::Forest => {
            let v = n * 1.3 - 0.2;
            let mut c = band(&[[22, 54, 36], [28, 66, 40], [35, 78, 45], [44, 92, 50]], v, x, y);
            // leaf litter and moss in drifts
            let m = vnoise(fx / 26.0, fy / 26.0, seed + 7);
            if m > 0.68 && rnd(x / 2, y / 2, seed) < 0.5 {
                c = [58, 104, 52];
            } else if m < 0.22 && rnd(x / 2, y / 2, seed + 1) < 0.35 {
                c = [74, 56, 36];
            }
            c
        }
        Theme::Pacific => {
            let v = n * 1.25 - 0.1;
            band(&[[56, 124, 74], [68, 140, 82], [82, 156, 92], [98, 170, 104]], v, x, y)
        }
        Theme::Cay => {
            let v = n * 1.2 - 0.1;
            band(&[[222, 204, 152], [232, 214, 164], [240, 224, 178], [246, 232, 192]], v, x, y)
        }
        Theme::Outback => {
            let v = n * 1.3 - 0.15;
            let mut c = band(&[[168, 92, 56], [182, 104, 64], [196, 118, 74], [208, 134, 88]], v, x, y);
            // drifts of dry grass on the red earth
            let m = vnoise(fx / 30.0, fy / 30.0, seed + 9);
            if m > 0.66 && rnd(x / 2, y / 2, seed) < 0.45 {
                c = [196, 170, 96];
            }
            c
        }
        Theme::China => {
            let v = n * 1.25 - 0.1;
            band(&[[84, 130, 76], [98, 146, 84], [114, 160, 92], [132, 172, 104]], v, x, y)
        }
        Theme::Lotus => {
            let v = n * 1.25 - 0.1;
            band(&[[78, 146, 84], [92, 162, 90], [108, 176, 98], [128, 188, 110]], v, x, y)
        }
        Theme::Downs => {
            let v = n * 1.25 - 0.1;
            band(&[[92, 142, 66], [106, 158, 72], [122, 172, 80], [140, 184, 92]], v, x, y)
        }
        Theme::Viking => {
            let v = n * 1.25 - 0.1;
            band(&[[66, 104, 72], [78, 118, 80], [90, 132, 88], [104, 146, 96]], v, x, y)
        }
        Theme::Egypt => {
            let v = n * 1.2 - 0.05;
            let mut c = band(&[[206, 172, 112], [218, 186, 124], [228, 200, 140], [238, 214, 158]], v, x, y);
            // long dune ripples
            let r = ((fx * 0.06 + fy * 0.045 + n * 9.0).sin() * 0.5 + 0.5) * 6.0;
            if (r % 1.0) > 0.86 && vnoise(fx / 40.0, fy / 40.0, seed + 3) > 0.35 {
                c = shade(c, 0.9);
            }
            c
        }
        Theme::Rome => {
            let v = n * 1.25 - 0.1;
            band(&[[96, 124, 60], [108, 138, 66], [122, 152, 72], [136, 164, 82]], v, x, y)
        }
        Theme::Greece => {
            let v = n * 1.25 - 0.1;
            band(&[[140, 144, 84], [154, 156, 92], [168, 168, 104], [184, 182, 120]], v, x, y)
        }
        Theme::Japan => {
            let v = n * 1.25 - 0.1;
            band(&[[70, 130, 84], [82, 146, 92], [96, 160, 102], [112, 172, 114]], v, x, y)
        }
        Theme::Arctic => {
            let v = n * 1.2 - 0.1;
            let mut c = band(&[[206, 222, 238], [220, 232, 246], [232, 242, 252], [244, 250, 255]], v, x, y);
            // wind-scoured drifts, a little bluer in the hollows
            let r = ((fx * 0.05 - fy * 0.035 + n * 8.0).sin() * 0.5 + 0.5) * 5.0;
            if (r % 1.0) > 0.84 && vnoise(fx / 36.0, fy / 36.0, seed + 4) > 0.3 {
                c = shade(c, 0.93);
            }
            c
        }
        Theme::Himalaya => {
            let v = n * 1.3 - 0.15;
            let mut c = band(&[[96, 112, 64], [112, 126, 72], [128, 140, 82], [146, 152, 96]], v, x, y);
            let m = vnoise(fx / 34.0, fy / 34.0, seed + 5);
            if m < 0.3 {
                c = band(&[[116, 100, 84], [132, 114, 94]], rnd(x / 2, y / 2, seed), x, y);
            }
            // snow drifts, more of it towards the mountains
            let snow = vnoise(fx / 22.0, fy / 22.0, seed + 9) + (1.0 - fy / 300.0).max(0.0) * 0.5;
            if snow > 0.98 {
                c = if snow > 1.08 { [238, 244, 252] } else { [214, 226, 242] };
            }
            c
        }
        Theme::Maya => {
            let v = n * 1.25 - 0.1;
            let mut c = band(&[[36, 90, 44], [46, 106, 52], [58, 122, 58], [72, 138, 66]], v, x, y);
            let m = vnoise(fx / 30.0, fy / 30.0, seed + 11);
            if m < 0.25 && rnd(x / 2, y / 2, seed) < 0.5 {
                c = [112, 78, 50];
            }
            c
        }
    }
}

/// The painted ground of a room. `phase` flips the sparkle on moving water.
/// The ground, plazas and paths: the same in every frame of the water loop.
pub(super) fn paint_base(room: &Room) -> Cv {
    let mut cv = Cv::filled(AW, AH, [0, 0, 0]);
    let sd = room.seed;
    let grassy = matches!(
        room.theme,
        Theme::Downs
            | Theme::Rome
            | Theme::Greece
            | Theme::China
            | Theme::Japan
            | Theme::Lotus
            | Theme::Viking
            | Theme::Pacific
    );
    let grassy = grassy && !hollows::redone(room.theme);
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
            let mut c = terrain_with(room.theme, x, y, sd, n);
            if grassy {
                // lush and dry patches at a middle scale, and fine light blades, so open meadows are not flat
                let (fx, fy) = (x as f32, y as f32);
                let m = vnoise(fx / 46.0, fy / 40.0, sd + 77);
                if m > 0.64 {
                    c = mix(c, [54, 132, 66], 0.2);
                } else if m < 0.3 {
                    c = mix(c, [200, 188, 100], 0.18);
                }
                if rnd(x / 2, y, sd + 79) < 0.05 {
                    c = shade(c, 1.12);
                } else if rnd(x, y / 2, sd + 80) < 0.04 {
                    c = shade(c, 0.9);
                }
            }
            cv.set(x, y, c);
        }
    }
    let pc = path_colors(room.theme);
    let qc = plaza_colors(room.theme);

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
                if hollows::redone(room.theme) {
                    cv.set(
                        x,
                        y,
                        match room.theme {
                            Theme::Viking => rimelands::plaza_pixel(x, y, edge, sd),
                            Theme::Rome => rome::plaza_pixel(x, y, edge, sd),
                            _ => hollows::plaza_pixel(x, y, edge, sd),
                        },
                    );
                    continue;
                }
                if room.theme == Theme::Japan {
                    // raked gravel: soft ripples that swirl a little, inside a dark stone kerb
                    let wave = ((y as f32) * 0.8 + ((x as f32) / 11.0).sin() * 1.6).sin();
                    let mut c = if wave > 0.55 {
                        qc[1]
                    } else if rnd(x, y, sd) < 0.1 {
                        qc[3]
                    } else {
                        qc[2]
                    };
                    if edge {
                        c = [96, 94, 92];
                    }
                    cv.set(x, y, c);
                    continue;
                }
                let (tw, th) = (14, 10);
                let row = y.div_euclid(th);
                let off = if row % 2 == 0 { 0 } else { tw / 2 };
                let joint = (y.rem_euclid(th)) == th - 1 || (x + off).rem_euclid(tw) == tw - 1;
                let id = hash((x + off).div_euclid(tw), row, sd);
                let mut c = qc[if id % 5 == 0 {
                    3
                } else if id % 5 == 1 {
                    1
                } else {
                    2
                }];
                if joint {
                    c = qc[0];
                }
                if edge {
                    c = qc[0];
                }
                cv.set(x, y, c);
            }
        }
    }

    // paths: first the distance to the nearest part of the path, found segment by segment so that each
    // pixel is only compared with the pieces near it
    // each path's distance field; in the redone rooms the fields are merged with a smooth minimum so that roads
    // fuse into one surface at a junction instead of being painted one over the other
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
            Some(all) if hollows::redone(room.theme) => {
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
                    if hollows::redone(room.theme) {
                        let at = |xx: i32, yy: i32| {
                            let v = dist[(yy.clamp(0, AH - 1) * AW + xx.clamp(0, AW - 1)) as usize];
                            if v == f32::MAX { d + 1.5 } else { v }
                        };
                        let (gx, gy) = (at(x + 1, y) - at(x - 1, y), at(x, y + 1) - at(x, y - 1));
                        let len = (gx * gx + gy * gy).sqrt().max(0.001);
                        cv.set(
                            x,
                            y,
                            hollows::path_pixel(room.theme, d / half.max(1.0), (gx / len, gy / len), x, y, sd),
                        );
                        continue;
                    }
                    let edge = d > half - 2.0;
                    let n = rnd(x, y, sd + 4);
                    let c = if edge {
                        pc[0]
                    } else if d > half - 4.0 {
                        pc[1]
                    } else if n < 0.1 {
                        pc[3]
                    } else if n < 0.2 {
                        pc[1]
                    } else {
                        pc[2]
                    };
                    cv.set(x, y, c);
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
                let (fx, fy) = (x as f32, y as f32);
                if d > 0.0 {
                    if hollows::redone(room.theme) {
                        let frames = frames_for(room) as u32;
                        cv.set(
                            x,
                            y,
                            match room.theme {
                                Theme::Viking => rimelands::water(d, x, y, phase, frames, sd),
                                Theme::Rome => rome::water(d, x, y, phase, frames, sd),
                                _ => hollows::water(d, x, y, phase, frames, sd),
                            },
                        );
                        continue;
                    }
                    let deep = (d / if matches!(room.theme, Theme::Outback | Theme::Cay | Theme::Pacific) {
                        130.0
                    } else {
                        60.0
                    })
                    .clamp(0.0, 1.0);
                    let (shallow, dark): (Rgb, Rgb) = match room.theme {
                        Theme::Viking | Theme::Greece => ([72, 150, 186], [22, 64, 124]),
                        Theme::Japan => ([88, 160, 168], [38, 96, 120]),
                        Theme::Maya => ([60, 156, 150], [20, 80, 96]),
                        Theme::Arctic => ([150, 204, 226], [34, 86, 134]),
                        Theme::Outback | Theme::Cay | Theme::Pacific => ([96, 218, 206], [14, 90, 152]),
                        _ => ([80, 170, 196], [36, 104, 148]),
                    };
                    let mut c = band(
                        &[
                            mix(shallow, dark, deep),
                            mix(shallow, dark, deep * 0.8 + 0.1),
                            mix(shallow, dark, deep * 0.5),
                        ],
                        0.45 + deep * 0.5,
                        x,
                        y,
                    );
                    c = mix(c, shade(c, 0.85), vnoise(fx / 18.0, fy / 12.0, sd + 31));
                    // wave streaks that shift with the phase
                    let ph = phase as f32 * std::f32::consts::TAU / frames_for(room) as f32;
                    let wv = ((fx * 0.35 + fy * 0.12 + ph).sin() + (fy * 0.5 - fx * 0.11 - ph).sin()) * 0.5;
                    if wv > 0.93 {
                        c = mix(c, [226, 244, 255], 0.6);
                    }
                    // foam along the shore
                    if d < 5.0 {
                        let f = rnd((x + phase as i32 * 2) / 3, y / 2, sd);
                        if d < 2.0 || f < 0.4 {
                            c = [232, 244, 250];
                        } else {
                            c = mix(c, [200, 232, 244], 0.5);
                        }
                    }
                    cv.set(x, y, c);
                } else if d > -7.0 {
                    if hollows::redone(room.theme) {
                        let under = cv.get(x, y).unwrap_or([60, 120, 60]);
                        cv.set(
                            x,
                            y,
                            match room.theme {
                                Theme::Viking => rimelands::beach(d, x, y, sd, under),
                                Theme::Rome => rome::beach(d, x, y, sd, under),
                                _ => hollows::beach(d, x, y, sd, under),
                            },
                        );
                        continue;
                    }
                    // a wet beach or rim of stones around the water
                    let sand: [Rgb; 3] = match room.theme {
                        Theme::Viking => [[150, 140, 122], [170, 158, 136], [188, 176, 150]],
                        Theme::Maya => [[150, 146, 126], [168, 164, 142], [184, 180, 156]],
                        Theme::Arctic => [[190, 206, 222], [212, 226, 238], [232, 242, 250]],
                        Theme::Outback | Theme::Cay => [[214, 192, 146], [230, 212, 166], [242, 228, 188]],
                        Theme::Pacific => [[70, 68, 70], [92, 88, 88], [116, 112, 108]],
                        _ => [[158, 140, 100], [182, 164, 118], [200, 182, 134]],
                    };
                    let c = if d > -2.0 {
                        sand[0]
                    } else if d > -4.5 {
                        sand[1]
                    } else {
                        sand[2]
                    };
                    cv.set(x, y, mix(c, terrain(room.theme, x, y, sd), (rnd(x, y, sd + 2) * 0.3).max(0.0)));
                }
            }
        }
    }

    // decks and bridges
    let wet = |x: i32, y: i32| room.in_water(x as f32, y as f32);
    for d in &room.decks {
        if hollows::redone(room.theme) {
            match room.theme {
                Theme::Viking => rimelands::deck(&mut cv, (d.x0, d.y0, d.x1, d.y1), sd, &wet),
                Theme::Rome => rome::deck(&mut cv, (d.x0, d.y0, d.x1, d.y1), sd, &wet),
                _ => hollows::deck(&mut cv, (d.x0, d.y0, d.x1, d.y1), sd, &wet),
            }
            continue;
        }
        let vertical = d.y1 - d.y0 > d.x1 - d.x0;
        let wood = if room.theme == Theme::Japan { ramp([176, 50, 40]) } else { ramp([138, 98, 62]) };
        for y in d.y0 as i32..d.y1 as i32 {
            for x in d.x0 as i32..d.x1 as i32 {
                let u = if vertical { y - d.y0 as i32 } else { x - d.x0 as i32 };
                let plank = u / 5;
                let side = if vertical {
                    (x as f32 - d.x0).min(d.x1 - x as f32)
                } else {
                    (y as f32 - d.y0).min(d.y1 - y as f32)
                };
                let c = if side < 2.0 {
                    wood[0]
                } else if u % 5 == 4 {
                    wood[1]
                } else if hash(plank, if vertical { 0 } else { 1 }, sd) % 3 == 0 {
                    wood[3]
                } else {
                    wood[2]
                };
                cv.set(x, y, c);
            }
        }
    }

    if room.marks.iter().any(|m| matches!(m, Mark::Mountains)) {
        paint_mountains(&mut cv, sd);
    }

    // a forum stands on a platform of stone blocks: give the paving its front face
    if room.theme == Theme::Rome {
        for (r, round) in &room.plazas {
            if !*round {
                rome::plaza_front(&mut cv, r.x0, r.y0, r.x1, r.y1, sd);
            }
        }
    }

    // worn ground round the big props, then scattered ground detail
    if hollows::redone(room.theme) {
        match room.theme {
            Theme::Viking => rimelands::skirts(&mut cv, &room.props, sd),
            Theme::Rome => {
                rome::skirts(&mut cv, &room.props, sd);
            }
            _ => hollows::skirts(&mut cv, &room.props, sd),
        }
    }
    decorate(room, &mut cv);
    paint_marks(room, &mut cv);
    if hollows::redone(room.theme) {
        crate::shadows::cast(&mut cv, &room.props, sd);
    }

    // the sides of a pier or bridge cast a little shadow on the water
    // the forest and the like fall into shadow towards the border
    let dark = match room.theme {
        Theme::Forest => 0.5,
        Theme::Maya => 0.38,
        Theme::Himalaya | Theme::Arctic => 0.2,
        Theme::Downs => 0.25,
        Theme::Lotus => 0.22,
        Theme::China => 0.3,
        Theme::Outback | Theme::Cay | Theme::Pacific => 0.28,
        Theme::Egypt | Theme::Greece => 0.18,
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
            Mark::Sand { cx, cy, rx, ry } => {
                for y in 0..AH {
                    for x in 0..AW {
                        let d = (((x as f32 - cx) / rx).powi(2) + ((y as f32 - cy) / ry).powi(2)).sqrt();
                        let t = (d - 1.0) * rx.min(ry);
                        if t > 5.0 {
                            continue;
                        }
                        let c = if t > 0.0 {
                            [150, 140, 126]
                        } else if t > -3.0 {
                            [212, 206, 190]
                        } else {
                            let rake = (x as f32 * 0.5 + y as f32 * 0.25).sin() > 0.7;
                            let n = rnd(x / 2, y / 2, room.seed);
                            let base: Rgb = if n < 0.2 { [214, 184, 124] } else { [226, 200, 142] };
                            if rake { shade(base, 0.92) } else { base }
                        };
                        cv.set(x, y, c);
                    }
                }
            }
            Mark::Seats { cx, cy, rx, ry } => {
                for y in 0..AH {
                    for x in 0..AW {
                        let (fx, fy) = (x as f32, y as f32);
                        if fy > cy {
                            continue;
                        }
                        let d = (((fx - cx) / rx).powi(2) + ((fy - cy) / ry).powi(2)).sqrt();
                        if d > 1.0 {
                            continue;
                        }
                        if d < 0.3 {
                            let c: Rgb =
                                if rnd(x / 3, y / 3, room.seed) < 0.3 { [210, 196, 170] } else { [222, 210, 184] };
                            cv.set(x, y, c);
                        } else {
                            let k = (d - 0.3) / 0.7 * 11.0;
                            let step = k as i32;
                            let f = k.fract();
                            let dark = (step * 2) as u8;
                            let base: Rgb = [226 - dark, 222 - dark, 208 - dark];
                            let c = if f < 0.18 {
                                shade(base, 0.78)
                            } else if f > 0.88 {
                                shade(base, 1.06)
                            } else {
                                base
                            };
                            cv.set(x, y, c);
                        }
                    }
                }
                for k in [-0.55f32, 0.0, 0.55] {
                    for i in 0..(ry as i32) {
                        let u = i as f32 / ry;
                        if u < 0.3 {
                            continue;
                        }
                        let (px, py) = (cx + k * u * rx * 0.9, cy - u * ry * 0.98);
                        cv.rect(px as i32 - 1, py as i32, 3, 1, [196, 184, 158]);
                    }
                }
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
                    [[236, 108, 140], [244, 152, 72], [160, 104, 196], [196, 206, 92], [96, 150, 226]];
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
                            cv.set(x, y, mix(water, c, 0.82));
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
            Mark::Chasm { x0 } => {
                for y in 0..AH {
                    let rim =
                        x0 + (vnoise(y as f32 / 14.0, 3.0, room.seed) - 0.5) * 22.0 + (y as f32 / 37.0).sin() * 6.0;
                    for x in (rim - 8.0).max(0.0) as i32..AW {
                        let t = x as f32 - rim;
                        let c = if t < -4.0 {
                            [138, 128, 108]
                        } else if t < 0.0 {
                            [96, 88, 76]
                        } else {
                            let deep = (t / 120.0).clamp(0.0, 1.0);
                            let haze = vnoise(x as f32 / 30.0, y as f32 / 20.0, room.seed + 3);
                            mix(mix([40, 50, 84], [18, 22, 48], deep), [150, 170, 200], haze * 0.35 * (1.0 - deep))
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
    if hollows::redone(room.theme) {
        hollows::decorate(room.theme, sd, cv, &|x, y| ok(room, x, y));
        return;
    }
    let n = |k: u32| (hash(k as i32, 7, sd) % 10_000) as f32 / 10_000.0;
    let count = |c: u32| c;
    if matches!(room.theme, Theme::Downs | Theme::Rome | Theme::Greece | Theme::Lotus | Theme::Viking) {
        // drifts of wild flowers: a dozen small clusters in two or three colours each
        let palette: [Rgb; 5] = [[250, 250, 240], [250, 214, 70], [236, 120, 156], [150, 150, 240], [240, 150, 70]];
        for k in 0..12u32 {
            let (cx, cy) = (70.0 + n(900 + k) * 820.0, 70.0 + n(950 + k) * 400.0);
            let (c1, c2) = (palette[(k % 5) as usize], palette[((k + 2) % 5) as usize]);
            for j in 0..9u32 {
                let a = n(1000 + k * 13 + j) * std::f32::consts::TAU;
                let r = n(1300 + k * 13 + j).sqrt() * 20.0;
                let (x, y) = ((cx + a.cos() * r) as i32, (cy + a.sin() * r * 0.6) as i32);
                if ok(room, x, y) {
                    stamp_flower(cv, x, y, if j % 3 == 0 { c2 } else { c1 });
                }
            }
        }
    }
    match room.theme {
        Theme::Forest => {
            for i in 0..count(900) {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [60, 118, 62], [26, 62, 38]);
                }
            }
            for i in 0..45 {
                let (x, y) = (60 + (n(i * 7 + 400) * 840.0) as i32, 60 + (n(i * 7 + 401) * 420.0) as i32);
                if ok(room, x, y) {
                    let petals: [Rgb; 3] = [[226, 226, 236], [214, 150, 220], [240, 210, 90]];
                    stamp_flower(cv, x, y, petals[(i % 3) as usize]);
                }
            }
            // mushrooms
            for i in 0..14 {
                let (x, y) = (60 + (n(i * 5 + 900) * 840.0) as i32, 60 + (n(i * 5 + 901) * 420.0) as i32);
                if ok(room, x, y) {
                    cv.rect(x, y, 2, 3, [226, 220, 200]);
                    cv.rect(x - 2, y - 2, 6, 2, [176, 48, 44]);
                    cv.set(x, y - 2, [240, 236, 226]);
                }
            }
        }
        Theme::Pacific => {
            for i in 0..700 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [110, 184, 100], [40, 100, 56]);
                }
            }
            for i in 0..36 {
                let (x, y) = (60 + (n(i * 7 + 400) * 840.0) as i32, 60 + (n(i * 7 + 401) * 420.0) as i32);
                if ok(room, x, y) {
                    stamp_flower(cv, x, y, if i % 3 == 0 { [236, 60, 56] } else { [250, 250, 240] });
                }
            }
            for i in 0..60 {
                let (x, y) = ((n(i * 5 + 3) * AW as f32) as i32, (n(i * 5 + 4) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_pebble(cv, x, y, [96, 92, 90]);
                }
            }
        }
        Theme::Cay => {
            for i in 0..260 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [150, 180, 92], [84, 124, 62]);
                }
            }
            for i in 0..90 {
                let (x, y) = ((n(i * 5 + 3) * AW as f32) as i32, (n(i * 5 + 4) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_pebble(cv, x, y, if i % 3 == 0 { [244, 190, 190] } else { [244, 236, 224] });
                }
            }
        }
        Theme::Outback => {
            for i in 0..520 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [206, 184, 104], [150, 120, 64]);
                }
            }
            for i in 0..30 {
                let (x, y) = (60 + (n(i * 7 + 400) * 840.0) as i32, 60 + (n(i * 7 + 401) * 420.0) as i32);
                if ok(room, x, y) {
                    let petals: [Rgb; 3] = [[250, 214, 60], [236, 236, 226], [210, 90, 150]];
                    stamp_flower(cv, x, y, petals[(i % 3) as usize]);
                }
            }
            for i in 0..70 {
                let (x, y) = ((n(i * 5 + 3) * AW as f32) as i32, (n(i * 5 + 4) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_pebble(cv, x, y, [150, 74, 46]);
                }
            }
        }
        Theme::China => {
            for i in 0..800 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [124, 176, 96], [54, 100, 62]);
                }
            }
            for i in 0..40 {
                let (x, y) = (60 + (n(i * 7 + 400) * 840.0) as i32, 60 + (n(i * 7 + 401) * 420.0) as i32);
                if ok(room, x, y) {
                    let petals: [Rgb; 3] = [[250, 250, 240], [240, 130, 160], [250, 210, 70]];
                    stamp_flower(cv, x, y, petals[(i % 3) as usize]);
                }
            }
            for i in 0..40 {
                let (x, y) = ((n(i * 5 + 3) * AW as f32) as i32, (n(i * 5 + 4) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_pebble(cv, x, y, [150, 150, 142]);
                }
            }
        }
        Theme::Lotus => {
            for i in 0..800 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [128, 196, 104], [52, 112, 64]);
                }
            }
            for i in 0..70 {
                let (x, y) = (60 + (n(i * 7 + 400) * 840.0) as i32, 60 + (n(i * 7 + 401) * 420.0) as i32);
                if ok(room, x, y) {
                    let petals: [Rgb; 4] = [[250, 150, 40], [250, 206, 60], [236, 110, 170], [250, 250, 244]];
                    stamp_flower(cv, x, y, petals[(i % 4) as usize]);
                }
            }
        }
        Theme::Downs => {
            for i in 0..800 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [138, 190, 96], [64, 112, 56]);
                }
            }
            for i in 0..50 {
                let (x, y) = (60 + (n(i * 7 + 400) * 840.0) as i32, 60 + (n(i * 7 + 401) * 420.0) as i32);
                if ok(room, x, y) {
                    let petals: [Rgb; 3] = [[250, 250, 240], [250, 224, 90], [196, 150, 230]];
                    stamp_flower(cv, x, y, petals[(i % 3) as usize]);
                }
            }
            for i in 0..30 {
                let (x, y) = ((n(i * 5 + 3) * AW as f32) as i32, (n(i * 5 + 4) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_pebble(cv, x, y, [214, 212, 200]);
                }
            }
        }
        Theme::Viking => {
            for i in 0..700 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [124, 164, 108], [58, 92, 66]);
                }
            }
            for i in 0..60 {
                let (x, y) = ((n(i * 5 + 3) * AW as f32) as i32, (n(i * 5 + 4) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_pebble(cv, x, y, [140, 140, 146]);
                }
            }
            for i in 0..30 {
                let (x, y) = (260 + (n(i * 9) * 640.0) as i32, 60 + (n(i * 9 + 1) * 420.0) as i32);
                if ok(room, x, y) {
                    stamp_flower(cv, x, y, if i % 2 == 0 { [250, 250, 244] } else { [190, 150, 230] });
                }
            }
        }
        Theme::Egypt => {
            for i in 0..90 {
                let (x, y) = ((n(i * 5) * AW as f32) as i32, (n(i * 5 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_pebble(cv, x, y, [176, 140, 96]);
                }
            }
            for i in 0..50 {
                let (x, y) = ((n(i * 5 + 700) * AW as f32) as i32, (n(i * 5 + 701) * AH as f32) as i32);
                if ok(room, x, y) {
                    cv.set(x, y, [120, 130, 70]);
                    cv.set(x + 1, y - 1, [120, 130, 70]);
                    cv.set(x - 1, y - 1, [120, 130, 70]);
                }
            }
        }
        Theme::Rome => {
            for i in 0..800 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y)
                    && !room
                        .plazas
                        .iter()
                        .any(|(r, _)| x as f32 > r.x0 && (x as f32) < r.x1 && y as f32 > r.y0 && (y as f32) < r.y1)
                {
                    stamp_tuft(cv, x, y, [150, 184, 92], [70, 100, 50]);
                }
            }
            for i in 0..50 {
                let (x, y) = (60 + (n(i * 7 + 400) * 840.0) as i32, 140 + (n(i * 7 + 401) * 360.0) as i32);
                if ok(room, x, y) {
                    stamp_flower(cv, x, y, if i % 2 == 0 { [236, 90, 80] } else { [250, 240, 200] });
                }
            }
        }
        Theme::Greece => {
            for i in 0..600 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [196, 196, 124], [112, 118, 72]);
                }
            }
            for i in 0..90 {
                let (x, y) = (50 + (n(i * 7 + 400) * 860.0) as i32, 80 + (n(i * 7 + 401) * 420.0) as i32);
                if ok(room, x, y) {
                    let c: [Rgb; 3] = [[250, 250, 250], [176, 120, 226], [236, 96, 90]];
                    stamp_flower(cv, x, y, c[(i % 3) as usize]);
                }
            }
        }
        Theme::Japan => {
            for i in 0..700 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [130, 188, 120], [54, 112, 70]);
                }
            }
            // fallen petals drift everywhere
            for i in 0..900 {
                let (x, y) = ((n(i * 3 + 5000) * AW as f32) as i32, (n(i * 3 + 5001) * AH as f32) as i32);
                if ok(room, x, y) {
                    let c = if i % 3 == 0 { [252, 214, 226] } else { [240, 150, 184] };
                    cv.set(x, y, c);
                    cv.set(x + 1, y, c);
                    if i % 2 == 0 {
                        cv.set(x, y + 1, shade(c, 0.9));
                    }
                }
            }
        }
        Theme::Himalaya => {
            for i in 0..500 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [176, 176, 104], [92, 104, 60]);
                }
            }
            for i in 0..70 {
                let (x, y) = ((n(i * 5 + 3) * AW as f32) as i32, 100 + (n(i * 5 + 4) * 420.0) as i32);
                if ok(room, x, y) {
                    stamp_pebble(cv, x, y, [124, 118, 118]);
                }
            }
            for i in 0..40 {
                let (x, y) = (50 + (n(i * 9) * 860.0) as i32, 120 + (n(i * 9 + 1) * 380.0) as i32);
                if ok(room, x, y) {
                    stamp_flower(cv, x, y, if i % 2 == 0 { [214, 96, 150] } else { [250, 244, 120] });
                }
            }
        }
        Theme::Maya => {
            for i in 0..900 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_tuft(cv, x, y, [96, 168, 76], [32, 80, 44]);
                }
            }
            for i in 0..40 {
                let (x, y) = (50 + (n(i * 9) * 860.0) as i32, 60 + (n(i * 9 + 1) * 420.0) as i32);
                if ok(room, x, y) {
                    stamp_flower(cv, x, y, if i % 2 == 0 { [250, 120, 60] } else { [240, 240, 110] });
                }
            }
        }
        Theme::Arctic => {
            for i in 0..260 {
                let (x, y) = ((n(i * 3) * AW as f32) as i32, (n(i * 3 + 1) * AH as f32) as i32);
                if ok(room, x, y) {
                    stamp_pebble(cv, x, y, [196, 212, 230]);
                }
            }
        }
    }
    // the Japanese raked-gravel garden is painted with its plaza; nothing else to add here
    let _ = cv;
}
