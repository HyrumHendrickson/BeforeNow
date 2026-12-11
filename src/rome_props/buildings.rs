use super::*;

/// The Roman house. `v % 4`: 0 a single-storey atrium house under a hipped tile roof, 1 a house with a porch of four
/// Tuscan columns, 2 a two-storey tenement with a timber balcony and shuttered windows, 3 a country villa with a
/// loggia and a tower. `v / 4 % 4` picks the wall colour and `v / 16` the pots and benches in front. Every one has the
/// end wall and the thickness of its roof showing, a travertine footing and a door the hero can enter.
pub fn villa(v: u32) -> Sprite {
    let m = v % 4;
    let tint = (v / 4) % 4;
    let extra = (v / 16) % 2;
    let seed = v * 7 + 13;
    let mut cv = Cv::new(200, 150);
    let wall = ramp6(match tint {
        0 => [214, 176, 112],
        1 => [176, 84, 68],
        2 => [228, 214, 184],
        _ => [166, 178, 142],
    });
    let stone = travertine();
    let roof = ramp6([190, 96, 62]);
    let (wx0, wx1) = (16, 132);
    let wy1 = 126;
    let wy0 = match m {
        2 => 62,
        3 => 80,
        _ => 90,
    };
    let depth = 26;
    // the end wall first, so the front stands over its corner
    end_face(&mut cv, wx1, wy0, wy1, depth, &wall, 14, 8, seed);
    // the front wall and its footing
    stucco(&mut cv, wx0, wy0, wx1, wy1 - 5, &wall, m != 2, seed);
    ashlar(&mut cv, wx0 - 1, wy1 - 6, wx1 + 1, wy1, &stone, 12, 6, seed, 0.5);
    // the corner pilaster of the front, lit on its left edge
    cv.rect(wx1 - 2, wy0, 2, wy1 - wy0, wall[1]);
    cv.rect(wx0, wy0, 1, wy1 - wy0 - 5, wall[5]);
    // the roof
    let (ridge, eave) = match m {
        2 => (30, wy0 - 2),
        3 => (46, wy0 - 2),
        _ => (50, wy0 - 2),
    };
    let ov = 7.0;
    let (rl, rr) = (wx0 as f32 - ov, wx1 as f32 + ov);
    let inset = if m == 2 { 6.0 } else { 26.0 };
    tiles(
        &mut cv,
        &[(rl + inset, ridge as f32), (rr - inset, ridge as f32), (rr, eave as f32), (rl, eave as f32)],
        &roof,
        seed + 1,
        0.52,
        4,
    );
    // the hip on the right, in shade, and the lip of the roof's thickness along the eave
    tiles(
        &mut cv,
        &[
            (rr - inset, ridge as f32),
            (rr, eave as f32),
            (rr + depth as f32 - 2.0, eave as f32 - depth as f32 / 2.0 + 1.0),
            (rr - inset + depth as f32 * 0.58, ridge as f32 - depth as f32 * 0.29),
        ],
        &roof,
        seed + 2,
        0.28,
        4,
    );
    cv.rect(rl as i32, eave, (rr - rl) as i32 + 1, 3, roof[1]);
    cv.rect(rl as i32, eave, (rr - rl) as i32 + 1, 1, roof[4]);
    for x in (rl as i32..rr as i32).step_by(6) {
        // antefixes: a little palmette at the end of every cover tile
        cv.rect(x, eave + 3, 3, 3, [226, 206, 168]);
        cv.set(x + 1, eave + 3, [244, 232, 196]);
        cv.set(x + 1, eave + 5, [170, 140, 112]);
    }
    cv.line(rr as i32, eave + 2, rr as i32 + depth - 2, eave + 2 - depth / 2 + 1, roof[0]);
    cv.line(
        (rr - inset) as i32,
        ridge,
        (rr - inset) as i32 + (depth as f32 * 0.58) as i32,
        ridge - (depth as f32 * 0.29) as i32,
        roof[5],
    );
    eave_shadow(&mut cv, wx0, wx1, eave + 6, 9, 0.55);
    // ridge cap
    cv.rect((rl + inset) as i32, ridge - 1, (rr - rl - 2.0 * inset) as i32, 2, roof[5]);
    // a chimney or a skylight on the roof, so no two roofs have the same outline
    if m == 0 || m == 1 {
        let cx = wx0 + 24 + (rnd(1, 4, seed) * 50.0) as i32;
        cv.rect(cx, ridge - 12, 10, 14, stone[3]);
        cv.rect(cx, ridge - 12, 10, 2, stone[5]);
        cv.rect(cx + 9, ridge - 12, 1, 14, stone[1]);
        cv.rect(cx + 2, ridge - 11, 6, 1, [40, 34, 40]);
    }
    // the doorway and its neighbours
    let dx = 62 + (rnd(2, 5, seed) * 26.0) as i32;
    match m {
        0 => {
            doorway(&mut cv, dx, wy1 - 6, 15, 30, &stone, true);
            barred_window(&mut cv, wx0 + 12, wy0 + 14, 11, 9, &stone);
            barred_window(&mut cv, wx1 - 26, wy0 + 14, 11, 9, &stone);
        }
        1 => {
            // a porch: four Tuscan columns carrying a lean-to roof over the door
            let px0 = dx - 20;
            for k in 0..4 {
                let cx = px0 + 4 + k * 13;
                column(&mut cv, cx, wy1 + 3, 40, 7, &stone, 0, seed.wrapping_add(k as u32));
            }
            cv.rect(px0 - 4, wy1 - 40, 58, 4, stone[4]);
            cv.rect(px0 - 4, wy1 - 40, 58, 1, stone[5]);
            cv.rect(px0 - 2, wy1 - 36, 54, 1, stone[0]);
            tiles(
                &mut cv,
                &[
                    (px0 as f32 - 6.0, (wy1 - 40) as f32),
                    ((px0 + 56) as f32, (wy1 - 40) as f32),
                    ((px0 + 56) as f32 + 14.0, (wy1 - 48) as f32),
                    (px0 as f32 + 8.0, (wy1 - 48) as f32),
                ],
                &roof,
                seed + 8,
                0.3,
                4,
            );
            doorway(&mut cv, px0 + 18, wy1 - 6, 14, 28, &stone, false);
            barred_window(&mut cv, wx0 + 8, wy0 + 14, 10, 9, &stone);
            barred_window(&mut cv, wx1 - 22, wy0 + 14, 10, 9, &stone);
        }
        2 => {
            // two floors: a shop-front door below, a timber balcony and shuttered windows above
            doorway(&mut cv, dx, wy1 - 6, 14, 28, &stone, true);
            let wood = ramp6([128, 90, 60]);
            let by = wy0 + 34;
            cv.rect(wx0 + 6, by, 104, 3, wood[4]);
            cv.rect(wx0 + 6, by, 104, 1, wood[5]);
            for x in (wx0 + 8..wx0 + 108).step_by(6) {
                cv.line(x, by + 3, x, by + 10, wood[3]);
            }
            cv.rect(wx0 + 6, by + 10, 104, 2, wood[2]);
            for (k, wxp) in [wx0 + 14, wx0 + 44, wx0 + 76].iter().enumerate() {
                cv.rect(*wxp, wy0 + 8, 14, 22, [30, 24, 30]);
                cv.rect(*wxp - 1, wy0 + 7, 16, 1, stone[4]);
                // a shutter hung open on one side
                cv.rect(*wxp - 5 + (k as i32 % 2) * 18, wy0 + 8, 5, 22, wood[3]);
                cv.rect(*wxp - 5 + (k as i32 % 2) * 18, wy0 + 8, 1, 22, wood[5]);
                cv.rect(*wxp, wy0 + 28, 14, 2, wood[1]);
            }
            barred_window(&mut cv, wx0 + 12, wy0 + 50, 10, 8, &stone);
        }
        _ => {
            // a loggia of arches on the upper floor, a tower rising behind
            doorway(&mut cv, dx, wy1 - 6, 15, 28, &stone, true);
            for k in 0..4 {
                arch_opening(&mut cv, wx0 + 10 + k * 26, wy0 + 26, 16, 22, &stone, [34, 28, 36], true);
            }
            barred_window(&mut cv, wx0 + 6, wy0 + 40, 9, 8, &stone);
            let (tx0, tx1) = (wx1 - 38, wx1 - 6);
            end_face(&mut cv, tx1, 24, wy0 - 2, 14, &wall, 14, 8, seed + 3);
            stucco(&mut cv, tx0, 24, tx1, wy0 - 2, &wall, false, seed + 3);
            for k in 0..2 {
                arch_opening(&mut cv, tx0 + 4 + k * 14, 50, 11, 18, &stone, [34, 28, 36], true);
            }
            tiles(
                &mut cv,
                &[(tx0 as f32 - 3.0, 24.0), (tx1 as f32 + 3.0, 24.0), ((tx1 + 8) as f32, 8.0), ((tx0 + 8) as f32, 8.0)],
                &roof,
                seed + 4,
                0.5,
                4,
            );
            cv.rect(tx0 - 3, 24, tx1 - tx0 + 6, 2, roof[1]);
        }
    }
    if extra == 0 {
        laurel(&mut cv, dx - 14, wy1 + 4, seed);
        laurel(&mut cv, dx + 32, wy1 + 4, seed + 5);
    } else {
        // a stone bench under the window with a jar on it
        cv.rect(wx0 + 8, wy1 - 14, 34, 3, stone[4]);
        cv.rect(wx0 + 8, wy1 - 14, 34, 1, stone[5]);
        cv.rect(wx0 + 10, wy1 - 11, 4, 11, stone[2]);
        cv.rect(wx0 + 36, wy1 - 11, 4, 11, stone[2]);
        let pot = terracotta();
        cv.ell((wx0 + 20) as f32, (wy1 - 20) as f32, 3.6, 5.2, pot[3]);
        cv.ell((wx0 + 19) as f32, (wy1 - 21) as f32, 1.6, 3.0, pot[5]);
    }
    finish(cv, 74, 128)
}

/// A shop (taberna): a masonry front with a wide arched opening, a counter with big jars set into it, a striped awning on
/// poles, a sign and a lean-to tile roof. `v % 4` is the trade: bread, wine, cloth or pottery.
pub fn taberna(v: u32) -> Sprite {
    let m = v % 4;
    let seed = v * 9 + 5;
    let mut cv = Cv::new(120, 110);
    let stone = travertine();
    let brick = brick();
    let roof = ramp6([188, 98, 64]);
    let (x0, x1, y0, y1) = (14, 82, 48, 100);
    end_face(&mut cv, x1, y0, y1, 18, &brick, 10, 6, seed);
    // a brick-faced front with stone quoins at the corners
    for y in y0..y1 {
        for x in x0..x1 {
            let row = (y - y0) / 3;
            let off = if row % 2 == 0 { 0 } else { 4 };
            let id = rnd((x - x0 + off) / 8, row, seed);
            let mut l = 0.5 + (id - 0.5) * 0.18 + (flat((x - x0) as f32, (y - y0) as f32, 68.0, 52.0) - 0.54) * 0.6;
            if (y - y0) % 3 == 2 {
                l -= 0.12;
            }
            put(&mut cv, x, y, &brick, l);
        }
    }
    for k in 0..(y1 - y0) / 7 {
        let y = y0 + k * 7;
        cv.rect(x0, y, 5, 6, stone[if k % 2 == 0 { 3 } else { 4 }]);
        cv.rect(x1 - 5, y, 5, 6, stone[if k % 2 == 0 { 2 } else { 3 }]);
    }
    // the great opening, a counter and the dark shop behind
    arch_opening(&mut cv, x0 + 14, y1 - 2, 40, 38, &stone, [32, 24, 30], true);
    let c = [[240, 214, 150], [150, 60, 56], [90, 120, 150], [190, 106, 70]][m as usize];
    cv.rect(x0 + 12, y1 - 20, 44, 18, stone[3]);
    cv.rect(x0 + 12, y1 - 20, 44, 2, stone[5]);
    cv.rect(x0 + 55, y1 - 20, 1, 18, stone[1]);
    match m {
        0 => {
            // loaves on the counter and the round dome of the oven beside the door
            for k in 0..4 {
                cv.ell((x0 + 20 + k * 9) as f32, (y1 - 23) as f32, 3.6, 2.4, [196, 140, 70]);
                cv.set(x0 + 19 + k * 9, y1 - 24, [236, 190, 110]);
            }
            let ov = ramp6([196, 150, 110]);
            lump(&mut cv, (x1 + 10) as f32, (y1 - 14) as f32, 13.0, 13.0, &ov, seed, 0.06, 0.0, 0.1);
            cv.rect(x1 + 3, y1 - 14, 8, 8, [30, 20, 22]);
            cv.rect(x1 + 4, y1 - 9, 6, 2, [226, 120, 50]);
        }
        1 => {
            // wine: dolia set in the counter, and amphorae stacked against the wall
            for k in 0..3 {
                let jx = x0 + 22 + k * 13;
                cv.ell(jx as f32, (y1 - 22) as f32, 5.0, 4.0, [170, 92, 60]);
                cv.ell(jx as f32 - 1.0, (y1 - 23) as f32, 2.4, 2.0, [220, 150, 110]);
                cv.rect(jx - 3, y1 - 26, 6, 2, [96, 40, 40]);
            }
            for k in 0..3 {
                cv.thick(
                    (x1 - 4 + k * 4) as f32,
                    (y1 - 10) as f32,
                    (x1 - 7 + k * 4) as f32,
                    (y1 - 28) as f32,
                    4.0,
                    3.0,
                    [176, 96, 62],
                );
                cv.set(x1 - 6 + k * 4, y1 - 28, [226, 156, 110]);
            }
        }
        2 => {
            // cloth: bolts of dyed wool hung over a rail, a folded stack on the counter
            cv.line(x0 + 16, y1 - 36, x0 + 52, y1 - 36, [110, 80, 54]);
            for (k, col) in
                [[188, 52, 50], [60, 100, 160], [230, 196, 70], [96, 140, 80], [150, 72, 148]].iter().enumerate()
            {
                cv.rect(x0 + 17 + k as i32 * 7, y1 - 35, 6, 14 + (k as i32 % 2) * 3, *col);
                cv.rect(x0 + 17 + k as i32 * 7, y1 - 35, 1, 14, shade(*col, 1.25));
                cv.rect(x0 + 22 + k as i32 * 7, y1 - 35, 1, 14, shade(*col, 0.72));
            }
        }
        _ => {
            // pottery: shelves of pots, plates and lamps
            for (k, yy) in [y1 - 42, y1 - 32].iter().enumerate() {
                cv.rect(x0 + 16, *yy, 36, 2, [112, 80, 56]);
                for j in 0..5 {
                    cv.ell((x0 + 21 + j * 7) as f32, (*yy - 3) as f32, 2.6, 3.0, [186 + k as u8 * 10, 100, 64]);
                    cv.set(x0 + 20 + j * 7, *yy - 4, [236, 164, 118]);
                }
            }
        }
    }
    // the awning: a canvas skirt in two colours on two poles, sagging between them
    let (a, b) = (x0 + 8, x0 + 62);
    for x in a..b {
        let sag = ((x - a) as f32 / (b - a) as f32 * PI).sin() * 2.0;
        for yy in 0..9 {
            let stripe = ((x - a) / 5) % 2 == 0;
            let mut col = if stripe { c } else { [236, 230, 214] };
            if yy > 6 {
                col = shade(col, 0.74);
            }
            cv.set(x, y1 - 48 + yy + sag as i32, col);
        }
    }
    cv.line(a, y1 - 48, a, y1 - 4, [112, 80, 56]);
    cv.line(b, y1 - 48, b, y1 - 4, [112, 80, 56]);
    // lean-to roof falling to the front, its thickness a lip along the eave
    tiles(
        &mut cv,
        &[
            (x0 as f32 - 6.0, y0 as f32),
            ((x1 + 5) as f32, y0 as f32),
            ((x1 + 5) as f32 + 18.0, (y0 - 9) as f32),
            ((x0 + 12) as f32, (y0 - 22) as f32),
        ],
        &roof,
        seed + 1,
        0.46,
        4,
    );
    tiles(
        &mut cv,
        &[
            ((x0 + 12) as f32, (y0 - 22) as f32),
            ((x1 + 5) as f32 + 18.0, (y0 - 9) as f32),
            ((x1 + 5) as f32 + 18.0, (y0 - 12) as f32),
            ((x0 + 18) as f32, (y0 - 24) as f32),
        ],
        &roof,
        seed + 2,
        0.28,
        4,
    );
    cv.rect(x0 - 6, y0 - 1, x1 - x0 + 11, 3, roof[1]);
    cv.rect(x0 - 6, y0 - 1, x1 - x0 + 11, 1, roof[4]);
    eave_shadow(&mut cv, x0, x1, y0 + 2, 6, 0.5);
    finish(cv, 48, 102)
}

// ---------------------------------------------------------------------------------------------------------------
// temples and the basilica
// ---------------------------------------------------------------------------------------------------------------

/// A Roman temple of the Republic and Empire, standing on a high podium reached by a flight of steps at the front only,
/// with a deep porch of free-standing columns and a closed cella behind. `v % 3`: 0 six Corinthian columns in white
/// marble, 1 four Ionic columns in warm travertine with a bronze door, 2 the round temple (a tholos, after Vesta's),
/// a ring of columns under a conical tile roof. `v / 3 % 2` chooses the marble or the stone.
pub fn rome_temple(v: u32) -> Sprite {
    let m = v % 3;
    let seed = v * 11 + 2;
    let mut cv = Cv::new(260, 200);
    let pal = if (v / 3) % 2 == 0 { marble() } else { travertine() };
    let roof = ramp6([190, 96, 62]);
    let gy = 190;
    if m == 2 {
        // the round temple: podium disc, cella drum, ring of columns, cone roof
        let cx = 120.0f32;
        // podium: a stepped ellipse
        for (k, (rx, ry)) in [(96.0, 22.0), (88.0, 19.0), (80.0, 16.0)].iter().enumerate() {
            for y in (gy as f32 - 20.0 + k as f32 * 4.0 - ry) as i32..=(gy as f32 - 20.0 + k as f32 * 4.0 + ry) as i32 {
                for x in (cx - rx) as i32..=(cx + rx) as i32 {
                    let (dx, dy) = ((x as f32 - cx) / rx, (y as f32 - (gy as f32 - 20.0 + k as f32 * 4.0)) / ry);
                    if dx * dx + dy * dy <= 1.0 {
                        let lower = dy > 0.2;
                        let l = if lower { 0.34 + dx * -0.06 } else { 0.62 - dx * 0.1 - dy * 0.1 };
                        put(&mut cv, x, y, &pal, l);
                    }
                }
            }
        }
        // cella drum
        let (cy0, cy1) = (92, gy - 28);
        for x in 66..174 {
            let u = (x as f32 + 0.5 - cx) / 54.0;
            let nz = (1.0 - u * u).max(0.0).sqrt();
            for y in cy0..cy1 {
                let mut l = 0.46 + facing(u * 0.9, 0.0, nz) * 0.4;
                if (y - cy0) % 7 == 6 {
                    l -= 0.1;
                }
                put(&mut cv, x, y, &pal, l);
            }
        }
        doorway(&mut cv, 111, cy1, 18, 30, &pal, false);
        // the columns of the front half of the ring, the far ones first so that the near ones overlap them
        let n = 14;
        let mut cols: Vec<f32> = (0..=n).map(|i| i as f32 / n as f32 * PI).collect();
        cols.sort_by(|a, b| a.sin().partial_cmp(&b.sin()).unwrap());
        for a in cols {
            let x = cx - a.cos() * 74.0;
            let fy = gy as f32 - 16.0 + a.sin() * 16.0;
            column(&mut cv, x as i32, fy as i32, 70, 8, &pal, 2, seed.wrapping_add((a * 10.0) as u32));
        }
        // the ring architrave: it runs on the capitals all the way round, so it dips towards the viewer in the middle
        // and rises at the sides, and closes the gap between the columns and the roof
        for x in (cx as i32 - 76)..=(cx as i32 + 76) {
            let u = ((x as f32 + 0.5 - cx) / 74.0).clamp(-1.0, 1.0);
            let nz = (1.0 - u * u).max(0.0).sqrt();
            let top = (gy as f32 - 16.0 + nz * 16.0 - 71.0) as i32;
            for y in 96..=top {
                let k = top - y;
                let mut l = 0.52 + facing(u * 0.9, 0.0, nz) * 0.36;
                if k < 2 {
                    l = 0.3 + (1 - k) as f32 * 0.08;
                } else if k < 5 {
                    l += 0.1;
                } else if k == 5 {
                    l -= 0.14;
                }
                put(&mut cv, x, y, &pal, l);
            }
        }
        // the ring entablature and the cone roof
        entablature(&mut cv, 42, 198, 76, &pal, true, seed);
        tiles(&mut cv, &[(38.0, 76.0), (202.0, 76.0), (126.0, 18.0), (114.0, 18.0)], &roof, seed + 4, 0.5, 4);
        tiles(&mut cv, &[(202.0, 76.0), (126.0, 18.0), (138.0, 22.0), (214.0, 70.0)], &roof, seed + 5, 0.28, 4);
        cv.rect(36, 74, 168, 3, roof[1]);
        cv.rect(36, 74, 168, 1, roof[4]);
        cv.rect(117, 12, 6, 7, pal[4]);
        cv.set(120, 10, pal[5]);
        return finish(cv, 120, gy - 6);
    }
    let (px0, px1) = (36, 196);
    let top_pod = gy - 34;
    // podium end, front, mouldings
    end_face(&mut cv, px1, top_pod, gy, 30, &pal, 14, 7, seed);
    ashlar(&mut cv, px0, top_pod, px1, gy, &pal, 15, 7, seed, 0.52);
    cv.rect(px0 - 3, top_pod - 3, px1 - px0 + 6, 4, pal[4]);
    cv.rect(px0 - 3, top_pod - 3, px1 - px0 + 6, 1, pal[5]);
    cv.rect(px0 - 3, top_pod + 1, px1 - px0 + 6, 1, pal[1]);
    cv.rect(px0 - 2, gy - 3, px1 - px0 + 4, 3, pal[3]);
    cv.rect(px0 - 2, gy - 3, px1 - px0 + 4, 1, pal[4]);
    // the top of the podium: the porch floor, seen from above and a little in perspective
    for y in top_pod - 3..top_pod {
        for x in px0 - 3..px1 + 3 {
            put(&mut cv, x, y, &pal, 0.7);
        }
    }
    // and its right side: the same floor running back along the flank, under the columns
    let (fx0, ft) = (px1 as f32 + 3.0, top_pod as f32 - 3.0);
    cv.poly(&[(fx0, ft), (fx0 + 28.0, ft - 14.0), (fx0 + 28.0, ft - 26.0), (fx0 - 3.0, ft - 10.0)], pal[4]);
    cv.poly(&[(fx0, ft), (fx0 + 28.0, ft - 14.0), (fx0 + 28.0, ft - 12.0), (fx0, ft + 2.0)], pal[3]);
    // the cella: a plain wall behind the porch, with the door in the middle
    let (cx0, cx1) = (70, 160);
    let cy1 = top_pod - 3;
    let cy0 = cy1 - 72;
    end_face(&mut cv, cx1 + 14, cy0 + 7, cy1, 34, &pal, 14, 7, seed + 4);
    ashlar(&mut cv, cx0, cy0, cx1 + 14, cy1, &pal, 15, 7, seed + 2, 0.48);
    let dx = (cx0 + cx1 + 14) / 2 - 8;
    doorway(&mut cv, dx, cy1, 16, 34, &pal, false);
    if m == 1 {
        // the bronze door standing a little open
        cv.rect(dx + 1, cy1 - 33, 7, 33, bronze()[3]);
        cv.rect(dx + 1, cy1 - 33, 1, 33, bronze()[5]);
        for k in 0..4 {
            cv.rect(dx + 2, cy1 - 30 + k * 7, 5, 5, bronze()[2]);
        }
    }
    // the columns of the porch cast their shadow on the wall behind them
    let (cols, order): (usize, u32) = if m == 0 { (6, 2) } else { (4, 1) };
    let span = 118.0f32;
    let first = 56.0f32;
    let col_h = 70;
    let xs: Vec<i32> = (0..cols).map(|i| (first + span * i as f32 / (cols - 1) as f32 + 2.0) as i32).collect();
    for &x in &xs {
        for y in cy0..cy1 {
            for xx in x + 5..x + 14 {
                if let Some(c) = cv.get(xx, y) {
                    cv.set(xx, y, shade(c, 0.74));
                }
            }
        }
    }
    // the columns along the right flank, receding up the oblique and smaller in the light
    for k in 1..=4 {
        let fx = px1 - 6 + k * 8;
        let fy = top_pod - 3 - k * 4;
        column(&mut cv, fx, fy, col_h, 8, &pal, order, seed.wrapping_add((k as u32).wrapping_mul(9)));
        for y in fy - col_h..fy {
            cv.set(fx + 4, y, pal[0]);
        }
    }
    for (k, &x) in xs.iter().enumerate() {
        column(&mut cv, x + 4, top_pod - 3, col_h, 10, &pal, order, seed.wrapping_add(k as u32));
    }
    // entablature, pediment, roof
    let e_top = top_pod - 3 - col_h - 20;
    entablature(&mut cv, xs[0] - 8, xs[cols - 1] + 16, e_top, &pal, true, seed);
    pediment_deep(&mut cv, xs[0] - 12, xs[cols - 1] + 20, e_top, 34, &pal, seed, &roof, 34);
    flank_band(&mut cv, xs[cols - 1] + 16, e_top, 19, 38, &pal, seed);
    // the flights of steps rising to the porch, with a low wall each side
    stairs(&mut cv, (xs[cols / 2 - 1] + xs[cols / 2]) / 2 + 4, top_pod - 3, gy + 6, 56, 70, &pal, 6);
    for s in [-1i32, 1] {
        let x = (xs[cols / 2 - 1] + xs[cols / 2]) / 2 + 4 + s * 36;
        cv.rect(x - 3, top_pod - 8, 6, gy + 8 - top_pod + 8, pal[3]);
        cv.rect(x - 3, top_pod - 8, 6, 2, pal[5]);
        cv.rect(x + 2, top_pod - 8, 1, gy - top_pod + 14, pal[1]);
    }
    finish(cv, 116, gy + 4)
}

/// The basilica of a forum: a long hall seen end-on to its side, two storeys of arches above a footing, a great porch of
/// columns before the door, a low tile roof with a clerestory, and an apse behind at the end. `v % 3`: 0 brick faced
/// with travertine, 1 all travertine under grey lead, 2 a ruin with fallen bays and ivy.
pub fn basilica(v: u32) -> Sprite {
    let m = v % 3;
    let seed = v * 13 + 7;
    let mut cv = Cv::new(300, 190);
    let wall = if m == 0 { brick() } else { travertine() };
    let stone = travertine();
    let roof = if m == 1 { ramp6([128, 134, 142]) } else { ramp6([190, 96, 62]) };
    let (x0, x1) = (16, 252);
    let (y0, y1) = (70, 170);
    let depth = 30;
    // end wall with the apse showing as a curved bay at the back
    end_face(&mut cv, x1, y0, y1, depth, &wall, 14, 7, seed);
    for k in 0..2 {
        arch_opening(&mut cv, x1 + 8 + k * 11, y0 + 50 - k * 5, 8, 22, &stone, [34, 28, 36], false);
    }
    // the front: lower arcade, upper arcade
    for y in y0..y1 {
        for x in x0..x1 {
            let row = (y - y0) / 3;
            let off = if row % 2 == 0 { 0 } else { 4 };
            let id = rnd((x - x0 + off) / 8, row, seed);
            let mut l = 0.5 + (id - 0.5) * 0.18 + (flat((x - x0) as f32, (y - y0) as f32, 236.0, 100.0) - 0.54) * 0.6;
            if m == 0 {
                if (y - y0) % 3 == 2 {
                    l -= 0.12;
                }
                put(&mut cv, x, y, &wall, l);
            } else {
                let bh = 7;
                let row = (y - y0) / bh;
                let off = if row % 2 == 0 { 0 } else { 8 };
                let mut l2 = l;
                if (y - y0) % bh == bh - 1 || (x - x0 + off) % 16 == 15 {
                    l2 -= 0.2;
                } else if (y - y0) % bh == 0 {
                    l2 += 0.08;
                }
                put(&mut cv, x, y, &wall, l2);
            }
        }
    }
    let bays = 8;
    let bw = (x1 - x0) / bays;
    for b in 0..bays {
        let bx = x0 + b * bw;
        // a stone pier between bays, lit on its left
        cv.rect(bx, y0 + 40, 4, y1 - y0 - 40, stone[4]);
        cv.rect(bx + 3, y0 + 40, 1, y1 - y0 - 40, stone[1]);
        if m == 2 && (b == 3 || b == 4) {
            // the fallen bays: broken edges, rubble in front
            continue;
        }
        arch_opening(&mut cv, bx + 6, y1 - 4, bw - 8, 44, &stone, [30, 24, 34], true);
        arch_opening(&mut cv, bx + 9, y0 + 36, bw - 14, 26, &stone, [26, 22, 32], true);
    }
    // cornice between the storeys and under the roof
    cv.rect(x0 - 2, y0 + 40, x1 - x0 + 4, 3, stone[4]);
    cv.rect(x0 - 2, y0 + 40, x1 - x0 + 4, 1, stone[5]);
    cv.rect(x0 - 2, y0 + 43, x1 - x0 + 4, 1, stone[0]);
    // the roof: a long low slope, its ridge higher than the clerestory
    let (ridge, eave) = (22, y0 - 4);
    tiles(
        &mut cv,
        &[
            (x0 as f32 + 20.0, ridge as f32),
            (x1 as f32 - 20.0, ridge as f32),
            ((x1 + 6) as f32, eave as f32),
            ((x0 - 6) as f32, eave as f32),
        ],
        &roof,
        seed + 1,
        0.5,
        4,
    );
    tiles(
        &mut cv,
        &[
            ((x1 - 20) as f32, ridge as f32),
            ((x1 + 6) as f32, eave as f32),
            ((x1 + 6 + depth - 2) as f32, eave as f32 - depth as f32 / 2.0 + 1.0),
            ((x1 - 20 + 17) as f32, ridge as f32 - 9.0),
        ],
        &roof,
        seed + 2,
        0.28,
        4,
    );
    cv.rect(x0 - 6, eave, x1 - x0 + 12, 3, roof[1]);
    cv.rect(x0 - 6, eave, x1 - x0 + 12, 1, roof[4]);
    eave_shadow(&mut cv, x0, x1, eave + 3, 8, 0.5);
    // the great porch: six columns carrying a pediment, in front of the middle bays
    let (pa, pb) = (x0 + 3 * bw - 6, x0 + 5 * bw + 6);
    if m != 2 {
        let col_h = 72;
        let n = 5;
        for k in 0..n {
            let x = pa + 8 + k * (pb - pa - 16) / (n - 1);
            column(&mut cv, x, y1 + 6, col_h, 10, &stone, 2, seed.wrapping_add(k as u32));
        }
        entablature(&mut cv, pa, pb, y1 + 6 - col_h - 20, &stone, true, seed);
        pediment(&mut cv, pa - 4, pb + 4, y1 + 6 - col_h - 20, 26, &stone, seed, &roof);
        stairs(&mut cv, (pa + pb) / 2, y1 + 3, y1 + 14, pb - pa - 14, pb - pa + 6, &stone, 3);
        doorway(&mut cv, (pa + pb) / 2 - 10, y1 + 3, 20, 36, &stone, false);
    } else {
        // ruin: broken columns and tumbled drums where the porch was, and ivy on the wall
        for k in 0..4 {
            let x = pa + 10 + k * 22;
            let h = [60, 24, 46, 10][k as usize];
            column(&mut cv, x, y1 + 6, h.max(24), 10, &stone, 0, seed.wrapping_add(k as u32));
        }
        doorway(&mut cv, (pa + pb) / 2 - 10, y1 + 3, 20, 36, &stone, false);
        let ivy = ramp6([62, 112, 66]);
        for k in 0..16 {
            let (ix, iy) = (x0 + 6 + (rnd(k, 1, seed) * 220.0) as i32, y0 + 6 + (rnd(k, 2, seed) * 60.0) as i32);
            lump(&mut cv, ix as f32, iy as f32, 5.0, 4.0, &ivy, seed.wrapping_add(k as u32), 0.2, 0.0, 0.3);
        }
        for k in 0..3 {
            let (dx, dy) = (x0 + 3 * bw + 12 + k * 30, y1 + 8);
            cv.ell(dx as f32, dy as f32, 8.0, 3.0, stone[4]);
            cv.ell(dx as f32 - 1.0, dy as f32 - 1.0, 4.0, 1.5, stone[5]);
        }
    }
    finish(cv, 130, y1 + 14)
}

// ---------------------------------------------------------------------------------------------------------------
// the arch, the colonnade, fountains, the lighthouse and tombs
// ---------------------------------------------------------------------------------------------------------------

/// The lighthouse of Ostia, after the Pharos of Alexandria: three tiers (a square tower, an eight-sided one and a round
/// one) each smaller than the last, with a fire basket at the top. `v % 3`: 0 white marble, 1 brick banded with
/// travertine, 2 warm limestone with a bronze Triton on the summit.
pub fn pharos(v: u32) -> Sprite {
    let m = v % 3;
    let seed = v * 29 + 8;
    let mut cv = Cv::new(110, 210);
    let pal = match m {
        0 => marble(),
        1 => brick(),
        _ => travertine(),
    };
    let band = travertine();
    let cx = 46;
    let gy = 200;
    // tier 1: the square tower with a shaded side
    let (t1_w, t1_h) = (44, 76);
    let (a0, a1) = (cx - t1_w / 2, cx + t1_w / 2);
    end_face(&mut cv, a1, gy - t1_h, gy, 14, &pal, 12, 6, seed);
    ashlar(&mut cv, a0, gy - t1_h, a1, gy, &pal, 12, 6, seed, 0.5);
    if m == 1 {
        for k in 0..6 {
            cv.rect(a0, gy - t1_h + k * 13, t1_w, 2, band[4]);
        }
    }
    doorway(&mut cv, cx - 6, gy - 2, 12, 22, &band, true);
    for (k, wy) in [gy - 56, gy - 36].iter().enumerate() {
        let _ = k;
        cv.rect(cx - 2, *wy, 4, 10, [28, 24, 34]);
        cv.rect(cx - 3, *wy - 1, 6, 1, band[5]);
    }
    cv.rect(a0 - 3, gy - 6, t1_w + 6, 6, pal[4]);
    cv.rect(a0 - 3, gy - 6, t1_w + 6, 1, pal[5]);
    // cornice and a walkway on top of the first tier
    let y1 = gy - t1_h;
    cv.rect(a0 - 4, y1 - 4, t1_w + 8, 4, pal[4]);
    cv.rect(a0 - 4, y1 - 4, t1_w + 8, 1, pal[5]);
    cv.rect(a0 - 3, y1 - 1, t1_w + 6, 1, pal[0]);
    // the cornice runs back along the side of the tower, and its top is the walkway the second tier stands on
    let (fa, fy) = ((a1 + 4) as f32, y1 as f32);
    cv.poly(
        &[(a0 as f32 - 4.0, fy - 4.0), (fa, fy - 4.0), (fa + 14.0, fy - 11.0), (a0 as f32 + 10.0, fy - 11.0)],
        pal[4],
    );
    cv.poly(&[(fa, fy - 4.0), (fa + 14.0, fy - 11.0), (fa + 14.0, fy - 7.0), (fa, fy)], pal[2]);
    // tier 2: eight-sided, three faces showing, the left lit and the right shaded
    let (t2_w, t2_h) = (30, 56);
    let (b0, b1) = (cx - t2_w / 2, cx + t2_w / 2);
    let y2 = y1 - 4 - t2_h;
    for x in b0..b1 {
        let u = (x as f32 + 0.5 - cx as f32) / (t2_w as f32 / 2.0);
        let face = ((u + 1.0) * 1.5).floor().clamp(0.0, 2.0);
        let l = [0.62, 0.5, 0.32][face as usize];
        for y in y2..y1 - 4 {
            let mut ll = l + (rnd(x, y / 6, seed) - 0.5) * 0.08;
            if (y - y2) % 6 == 5 {
                ll -= 0.12;
            }
            put(&mut cv, x, y, &pal, ll);
        }
        if ((u + 1.0) * 1.5).fract() < 0.06 {
            cv.rect(x, y2, 1, t2_h, pal[1]);
        }
    }
    for wy in [y2 + 14, y2 + 34] {
        cv.rect(cx - 1, wy, 3, 8, [28, 24, 34]);
    }
    cv.rect(b0 - 3, y2 - 3, t2_w + 6, 3, pal[4]);
    cv.rect(b0 - 3, y2 - 3, t2_w + 6, 1, pal[5]);
    let (fb, fy2) = ((b1 + 3) as f32, y2 as f32);
    cv.poly(
        &[(b0 as f32 - 3.0, fy2 - 3.0), (fb, fy2 - 3.0), (fb + 6.0, fy2 - 6.0), (b0 as f32 + 3.0, fy2 - 6.0)],
        pal[4],
    );
    cv.poly(&[(fb, fy2 - 3.0), (fb + 6.0, fy2 - 6.0), (fb + 6.0, fy2 - 3.0), (fb, fy2)], pal[2]);
    // tier 3: a round tower
    let (t3_w, t3_h) = (20, 36);
    let y3 = y2 - 3 - t3_h;
    shaft(&mut cv, cx, y3, y2 - 3, t3_w, &pal, false, seed);
    for k in 0..4 {
        cv.set(cx - 7 + k * 5, y3 + 10, pal[0]);
        cv.rect(cx - 7 + k * 5, y3 + 10, 1, 4, pal[0]);
    }
    cv.rect(cx - 12, y3 - 3, 24, 3, pal[4]);
    cv.rect(cx - 12, y3 - 3, 24, 1, pal[5]);
    let fy3 = y3 as f32;
    cv.poly(
        &[
            (cx as f32 - 12.0, fy3 - 3.0),
            (cx as f32 + 12.0, fy3 - 3.0),
            (cx as f32 + 16.0, fy3 - 5.0),
            (cx as f32 - 8.0, fy3 - 5.0),
        ],
        pal[4],
    );
    cv.poly(
        &[
            (cx as f32 + 12.0, fy3 - 3.0),
            (cx as f32 + 16.0, fy3 - 5.0),
            (cx as f32 + 16.0, fy3 - 2.0),
            (cx as f32 + 12.0, fy3),
        ],
        pal[2],
    );
    // the lantern: eight small columns round a fire basket under a domed roof of bronze
    let g = bronze();
    cv.rect(cx - 8, y3 - 15, 16, 12, [250, 214, 120]);
    for k in 0..5 {
        cv.rect(cx - 8 + k * 4, y3 - 15, 1, 12, pal[2]);
    }
    cv.rect(cx - 9, y3 - 4, 18, 2, pal[4]);
    cv.ell(cx as f32, (y3 - 16) as f32, 10.0, 5.0, g[3]);
    cv.ell(cx as f32 - 2.0, (y3 - 17) as f32, 6.0, 3.0, g[5]);
    if m == 2 {
        // a bronze Triton blowing a conch, on a ball
        cv.rect(cx - 1, y3 - 28, 3, 8, g[3]);
        cv.ell(cx as f32 + 0.5, (y3 - 29) as f32, 2.0, 2.2, g[4]);
        cv.thick(cx as f32 + 1.0, y3 as f32 - 25.0, cx as f32 + 7.0, y3 as f32 - 29.0, 2.0, 1.6, g[4]);
        cv.set(cx + 8, y3 - 30, g[5]);
    } else {
        cv.rect(cx - 1, y3 - 26, 3, 6, g[4]);
        cv.set(cx, y3 - 27, g[5]);
    }
    finish(cv, cx, gy)
}

/// A tomb beside the road. `v % 2`: 0 a round mausoleum on a square base, with a frieze of ox skulls and garlands and a
/// battlemented top (Caecilia Metella's), 1 a small temple front over a podium. Each has
/// a low door the hero can go through.
pub fn roman_tomb(v: u32) -> Sprite {
    let m = v % 2;
    let seed = v * 31 + 9;
    let mut cv = Cv::new(160, 140);
    let gy = 130;
    let cx = 70;
    let pal = travertine();
    let roof = ramp6([190, 96, 62]);
    match m {
        0 => {
            // square base, with the door
            let (bx0, bx1) = (cx - 42, cx + 42);
            end_face(&mut cv, bx1, gy - 32, gy, 18, &pal, 14, 7, seed);
            ashlar(&mut cv, bx0, gy - 32, bx1, gy, &pal, 14, 7, seed, 0.5);
            cv.rect(bx0 - 3, gy - 35, bx1 - bx0 + 6, 4, pal[4]);
            cv.rect(bx0 - 3, gy - 35, bx1 - bx0 + 6, 1, pal[5]);
            // the top of the base, seen from above, behind the drum
            let t = (gy - 35) as f32;
            cv.poly(
                &[
                    (bx0 as f32 - 3.0, t),
                    (bx1 as f32 + 3.0, t),
                    (bx1 as f32 + 21.0, t - 9.0),
                    (bx0 as f32 + 15.0, t - 9.0),
                ],
                pal[4],
            );
            doorway(&mut cv, cx - 7, gy - 2, 14, 24, &pal, false);
            // the drum
            let (dx0, dx1) = (cx - 36, cx + 36);
            let (dy0, dy1) = (gy - 80, gy - 35);
            for x in dx0..dx1 {
                let u = (x as f32 + 0.5 - cx as f32) / 36.0;
                let nz = (1.0 - u * u).max(0.0).sqrt();
                for y in dy0..dy1 {
                    let mut l = 0.46 + facing(u * 0.9, 0.0, nz) * 0.4;
                    if (y - dy0) % 7 == 6 {
                        l -= 0.1;
                    }
                    if ((x as f32 * 0.7 + (y / 7) as f32 * 4.0) as i32) % 9 == 0 && (y - dy0) % 7 != 6 {
                        l -= 0.04;
                    }
                    put(&mut cv, x, y, &pal, l);
                }
            }
            // the frieze: ox skulls joined by garlands
            for k in 0..7 {
                let u = -0.88 + k as f32 * 0.29;
                let x = cx as f32 + u * 34.0;
                let w = (1.0 - u * u).max(0.0).sqrt();
                if w < 0.25 {
                    continue;
                }
                cv.rect(x as i32 - 1, dy0 + 6, 3, 4, [236, 230, 214]);
                cv.rect(x as i32 - 2, dy0 + 5, 1, 1, [236, 230, 214]);
                cv.rect(x as i32 + 2, dy0 + 5, 1, 1, [236, 230, 214]);
                cv.set(x as i32, dy0 + 7, [30, 26, 30]);
                let nx = cx as f32 + (u + 0.29) * 34.0;
                for s in 0..(nx - x) as i32 {
                    let sag = ((s as f32 / (nx - x)) * PI).sin() * 3.0;
                    cv.set(x as i32 + 2 + s, dy0 + 6 + sag as i32, [88, 130, 80]);
                    cv.set(x as i32 + 2 + s, dy0 + 7 + sag as i32, [60, 100, 64]);
                }
            }
            cv.rect(dx0 - 2, dy0 - 3, 76, 4, pal[4]);
            cv.rect(dx0 - 2, dy0 - 3, 76, 1, pal[5]);
            // battlements, added in the middle ages: a row of square merlons
            for k in 0..8 {
                let x = dx0 + 2 + k * 9;
                cv.rect(x, dy0 - 10, 6, 8, pal[3]);
                cv.rect(x, dy0 - 10, 6, 1, pal[5]);
                cv.rect(x, dy0 - 10, 1, 8, pal[4]);
                cv.rect(x + 5, dy0 - 10, 1, 8, pal[1]);
            }
            cv.rect(dx0, dy0 - 3, 72, 1, pal[1]);
        }
        _ => {
            // a podium with a short flight of steps, two columns, a pediment and a door
            let (bx0, bx1) = (cx - 36, cx + 36);
            let top = gy - 24;
            end_face(&mut cv, bx1, top, gy, 18, &pal, 14, 7, seed);
            ashlar(&mut cv, bx0, top, bx1, gy, &pal, 14, 7, seed, 0.5);
            cv.rect(bx0 - 3, top - 3, bx1 - bx0 + 6, 4, pal[4]);
            cv.rect(bx0 - 3, top - 3, bx1 - bx0 + 6, 1, pal[5]);
            // the top of the podium and the cella wall with its shaded end
            let t = (top - 3) as f32;
            cv.poly(
                &[
                    (bx0 as f32 - 3.0, t),
                    (bx1 as f32 + 3.0, t),
                    (bx1 as f32 + 21.0, t - 9.0),
                    (bx0 as f32 + 15.0, t - 9.0),
                ],
                pal[4],
            );
            end_face(&mut cv, bx1 - 4, top - 45, top - 3, 12, &pal, 14, 7, seed + 2);
            ashlar(&mut cv, bx0 + 4, top - 52, bx1 - 4, top - 3, &pal, 14, 7, seed + 1, 0.5);
            doorway(&mut cv, cx - 7, top - 3, 14, 30, &pal, false);
            for s in [-1i32, 1] {
                column(&mut cv, cx + s * 26, top - 3, 54, 8, &pal, 1, seed.wrapping_add_signed(s) + 3);
            }
            entablature(&mut cv, bx0 - 2, bx1 + 2, top - 3 - 54 - 20, &pal, false, seed);
            pediment_deep(&mut cv, bx0 - 6, bx1 + 6, top - 3 - 54 - 20, 22, &pal, seed, &roof, 24);
            flank_band(&mut cv, bx1 + 2, top - 3 - 54 - 20, 19, 22, &pal, seed);
            stairs(&mut cv, cx, top - 3, gy + 4, 28, 36, &pal, 4);
        }
    }
    finish(cv, cx, gy + 2)
}

// ---------------------------------------------------------------------------------------------------------------
// the arena, the baths and the galley
// ---------------------------------------------------------------------------------------------------------------

/// The thermae, the great public baths: a vaulted hall with a three-part window under a gable, a round domed hot room, a
/// chimney for the furnaces and a porch of two columns before the door. `v % 3`: 0 brick with travertine trim and a lead
/// dome, 1 marble faced under red tile, 2 a ruin, its vault open to the sky and ivy on the walls. The door can be entered.
pub fn bathhouse(v: u32) -> Sprite {
    let m = v % 3;
    let seed = v * 43 + 2;
    let mut cv = Cv::new(230, 190);
    let wall = if m == 1 { marble() } else { brick() };
    let stone = travertine();
    let roof = ramp6([190, 96, 62]);
    let lead = ramp6([128, 142, 150]);
    let (x0, x1) = (44, 176);
    let gy = 178;
    let depth = 26;
    // the round hot room behind and to the left: a brick drum under a lead dome
    let (rx0, rx1) = (6, 66);
    let (ry0, ry1) = (92, gy - 4);
    for x in rx0..rx1 {
        let u = (x as f32 + 0.5 - 36.0) / 30.0;
        let nz = (1.0 - u * u).max(0.0).sqrt();
        for y in ry0..ry1 {
            let row = (y - ry0) / 3;
            let mut l =
                0.48 + facing(u * 0.9, 0.0, nz) * 0.4 + (rnd(((x as f32 * 0.6) as i32) / 3, row, seed) - 0.5) * 0.12;
            if (y - ry0) % 3 == 2 {
                l -= 0.1;
            }
            put(&mut cv, x, y, &wall, l);
        }
    }
    for k in 0..3 {
        let wx = 14 + k * 17;
        let w = 9 - ((k - 1i32).abs() * 2);
        arch_opening(&mut cv, wx, ry0 + 46, w, 24, &stone, [34, 40, 66], true);
    }
    cv.rect(rx0 - 2, ry0 - 3, 64, 4, stone[4]);
    cv.rect(rx0 - 2, ry0 - 3, 64, 1, stone[5]);
    if m != 2 {
        let pal = if m == 0 { &lead } else { &roof };
        for y in 40..ry0 - 3 {
            for x in rx0 - 2..rx1 + 2 {
                let (dx, dy) = ((x as f32 + 0.5 - 36.0) / 33.0, (y as f32 + 0.5 - (ry0 as f32 - 3.0)) / 52.0);
                if dx * dx + dy * dy <= 1.0 {
                    let nz = (1.0 - dx * dx - dy * dy).max(0.0).sqrt();
                    let mut l = 0.46 + facing(dx * 0.9, dy * 0.9, nz) * 0.44;
                    if (y + (x / 2) % 3) % 4 == 0 {
                        l -= 0.08;
                    }
                    put(&mut cv, x, y, pal, l);
                }
            }
        }
        cv.ell(36.0, 42.0, 7.0, 3.0, stone[4]); // the oculus
        cv.ell(36.0, 42.0, 5.0, 2.0, [30, 36, 60]);
    } else {
        // the dome has fallen in: a ragged ring of brick
        for x in rx0..rx1 {
            let jag = (vnoise(x as f32 * 0.3, 2.0, seed) * 14.0) as i32;
            for y in ry0 - 14 + jag..ry0 - 3 {
                if cv.get(x, y).is_none() {
                    put(&mut cv, x, y, &wall, 0.44 + (rnd(x, y / 3, seed) - 0.5) * 0.14);
                }
            }
        }
    }
    // the main hall
    let hy0 = 80;
    end_face(&mut cv, x1, hy0, gy, depth, &wall, 14, 7, seed + 1);
    for y in hy0..gy {
        for x in x0..x1 {
            let row = (y - hy0) / 3;
            let off = if row % 2 == 0 { 0 } else { 4 };
            let id = rnd((x - x0 + off) / 8, row, seed);
            let mut l = 0.5 + (id - 0.5) * 0.18 + (flat((x - x0) as f32, (y - hy0) as f32, 132.0, 98.0) - 0.54) * 0.6;
            if (y - hy0) % 3 == 2 {
                l -= 0.12;
            }
            put(&mut cv, x, y, &wall, l);
        }
    }
    cv.rect(x0 - 3, gy - 6, x1 - x0 + 6, 6, stone[3]);
    cv.rect(x0 - 3, gy - 6, x1 - x0 + 6, 1, stone[5]);
    cv.rect(x0 - 3, hy0 - 4, x1 - x0 + 6, 4, stone[4]);
    cv.rect(x0 - 3, hy0 - 4, x1 - x0 + 6, 1, stone[5]);
    // the great three-part window of the hall, as in every Roman bath
    let wx = (x0 + x1) / 2 - 26;
    arch_opening(&mut cv, wx, hy0 + 44, 52, 42, &stone, [34, 42, 72], true);
    for k in [wx + 17, wx + 34] {
        cv.rect(k, hy0 + 2, 2, 42, stone[3]);
        cv.rect(k, hy0 + 2, 1, 42, stone[5]);
    }
    // side windows
    for sx in [x0 + 10, x1 - 22] {
        arch_opening(&mut cv, sx, hy0 + 40, 12, 24, &stone, [34, 42, 72], true);
    }
    // the porch: two columns and a flat roof, a dark door between
    let (px0, px1) = (wx - 8, wx + 60);
    doorway(&mut cv, wx + 17, gy - 6, 18, 34, &stone, false);
    for s in [px0 + 6, px1 - 6] {
        column(&mut cv, s, gy, 52, 8, &marble(), 2, seed.wrapping_add_signed(s));
    }
    entablature(&mut cv, px0 - 2, px1 + 2, gy - 52 - 22, &marble(), false, seed);
    stairs(&mut cv, (px0 + px1) / 2, gy - 6, gy + 5, 40, 54, &stone, 3);
    // the roofs: a gabled roof over the hall and a low pitched roof over the wings
    if m != 2 {
        tiles(
            &mut cv,
            &[
                (x0 as f32 + 14.0, 52.0),
                (x1 as f32 - 14.0, 52.0),
                ((x1 + 5) as f32, (hy0 - 4) as f32),
                ((x0 - 5) as f32, (hy0 - 4) as f32),
            ],
            &roof,
            seed + 4,
            0.5,
            4,
        );
        tiles(
            &mut cv,
            &[
                ((x1 - 14) as f32, 52.0),
                ((x1 + 5) as f32, (hy0 - 4) as f32),
                ((x1 + depth - 1) as f32, (hy0 - 4) as f32 - depth as f32 / 2.0 + 1.0),
                ((x1 - 14 + 14) as f32, 45.0),
            ],
            &roof,
            seed + 5,
            0.28,
            4,
        );
        cv.rect(x0 - 5, hy0 - 5, x1 - x0 + 10, 3, roof[1]);
        cv.rect(x0 - 5, hy0 - 5, x1 - x0 + 10, 1, roof[4]);
        eave_shadow(&mut cv, x0, x1, hy0 - 2, 6, 0.4);
    } else {
        for x in x0..x1 {
            let jag = (vnoise(x as f32 * 0.22, 5.0, seed) * 22.0) as i32;
            for y in hy0 - 24 + jag..hy0 - 4 {
                if cv.get(x, y).is_none() {
                    put(&mut cv, x, y, &wall, 0.46 + (rnd(x, y / 3, seed) - 0.5) * 0.14);
                }
            }
        }
        let ivy = ramp6([62, 112, 66]);
        for k in 0..14 {
            lump(
                &mut cv,
                (x0 + 4 + (rnd(k, 1, seed) * 126.0) as i32) as f32,
                (hy0 + 4 + (rnd(k, 2, seed) * 40.0) as i32) as f32,
                5.0,
                4.0,
                &ivy,
                seed.wrapping_add(k as u32),
                0.2,
                0.0,
                0.3,
            );
        }
    }
    // the chimney of the furnaces, a tall brick stack at the right, rising behind the hall
    let (kx0, kx1) = (x1 - 6, x1 + 8);
    for y in 26..hy0 {
        for x in kx0..kx1 {
            let row = y / 3;
            let mut l = 0.5 + (rnd(x / 3, row, seed + 7) - 0.5) * 0.16 - (x - kx0) as f32 * 0.025;
            if y % 3 == 2 {
                l -= 0.1;
            }
            if cv.get(x, y).is_none() {
                put(&mut cv, x, y, &wall, l);
            }
        }
    }
    cv.rect(kx0 - 2, 22, kx1 - kx0 + 4, 4, stone[4]);
    cv.rect(kx0 - 2, 22, kx1 - kx0 + 4, 1, stone[5]);
    cv.rect(kx0 + 2, 22, kx1 - kx0 - 4, 2, [30, 24, 30]);
    finish(cv, 115, gy + 4)
}

/// Where the steam rises on a bathhouse, relative to its anchor: the chimney and the oculus of the dome.
pub fn bath_steam() -> [(f32, f32); 2] {
    [(62.0, -158.0), (-79.0, -138.0)]
}
