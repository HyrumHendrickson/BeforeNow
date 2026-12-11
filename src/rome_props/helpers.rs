use super::*;

/// Polished white marble with a faint warmth.
pub(super) fn marble() -> Pal {
    ramp6([214, 208, 196])
}

/// Travertine: the warm tan limestone of the Colosseum and the forum paving.
pub(super) fn travertine() -> Pal {
    ramp6([206, 184, 142])
}

/// Tufa: the grey-brown volcanic stone of foundations and old walls.
pub(super) fn tufa() -> Pal {
    ramp6([160, 146, 122])
}

/// Fired brick, the walls of basilicas, baths and lighthouses.
pub(super) fn brick() -> Pal {
    ramp6([176, 88, 64])
}

/// Terracotta roof tiles.
pub(super) fn terracotta() -> Pal {
    ramp6([200, 92, 56])
}

/// Bronze with a green patina.
pub(super) fn bronze() -> Pal {
    ramp6([150, 108, 58])
}

/// Light across a flat face: brighter to the upper left, so a whole building is lit as one object.
pub(super) fn flat(x: f32, y: f32, w: f32, h: f32) -> f32 {
    0.54 - (x / w - 0.5) * 0.14 - (y / h - 0.5) * 0.08
}

/// Darken what is already painted below an overhang: the shadow an eave or a cornice throws on the wall under it.
pub(super) fn eave_shadow(cv: &mut Cv, x0: i32, x1: i32, y0: i32, rows: i32, strength: f32) {
    for y in y0..y0 + rows {
        for x in x0..x1 {
            if let Some(c) = cv.get(x, y) {
                let k = 1.0 - strength * (1.0 - (y - y0) as f32 / rows as f32);
                cv.set(x, y, shade(mix(c, [24, 20, 54], 0.14), k));
            }
        }
    }
}

/// Courses of cut stone between `x0..x1` and `y0..y1`: running bond, a lit lip on every block and a dark joint under
/// it, with the grain of the stone and a little weathering. `base` is the lightness of the face (0.55 lit, 0.28 in shade).
pub(super) fn ashlar(
    cv: &mut Cv,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    pal: &Pal,
    bw: i32,
    bh: i32,
    seed: u32,
    base: f32,
) {
    for y in y0..y1 {
        let row = (y - y0) / bh;
        let off = if row % 2 == 0 { 0 } else { bw / 2 };
        for x in x0..x1 {
            let col = (x - x0 + off) / bw;
            let id = rnd(col, row, seed);
            let mut l = base
                + (id - 0.5) * 0.18
                + (vnoise(x as f32 * 0.35, y as f32 * 0.5, seed) - 0.5) * 0.1
                + (flat(x as f32, y as f32, 200.0, 140.0) - 0.54) * 0.6;
            if (y - y0) % bh == bh - 1 || (x - x0 + off) % bw == bw - 1 {
                l -= 0.2;
            } else if (y - y0) % bh == 0 {
                l += 0.09;
            }
            put(cv, x, y, pal, l);
        }
    }
}

/// The end of a building seen at an angle: it recedes up and to the right by `depth` pixels (half a pixel up for every
/// pixel across) and is always in shade.
pub(super) fn end_face(cv: &mut Cv, x1: i32, y0: i32, y1: i32, depth: i32, pal: &Pal, bw: i32, bh: i32, seed: u32) {
    for px in 0..depth {
        for y in (y0 - px / 2)..(y1 - px / 2) {
            let x = x1 + px;
            let ry = y + px / 2 - y0;
            let mut l = 0.27 + (vnoise(x as f32 * 0.5, y as f32 * 0.4, seed + 9) - 0.5) * 0.1;
            if ry % bh == bh - 1 || (px + (ry / bh) * (bw / 2)) % bw == bw - 1 {
                l -= 0.08;
            }
            put(cv, x, y, pal, l);
        }
    }
}

/// Pan-and-cover roof tiles inside a polygon: curved pans with a capping row of covers every few pixels, each course
/// shadowed under the one above it, a few weathered or mossy tiles, all lit from the upper left. `l0` is the lightness.
pub(super) fn tiles(cv: &mut Cv, pts: &[(f32, f32)], pal: &Pal, seed: u32, l0: f32, course: i32) {
    let marker = [250, 0, 251];
    let mut layer = Cv::new(cv.w, cv.h);
    layer.poly(pts, marker);
    for y in 0..cv.h {
        for x in 0..cv.w {
            if layer.get(x, y) != Some(marker) {
                continue;
            }
            let row = y.div_euclid(course);
            let off = if row % 2 == 0 { 0 } else { 3 };
            let u = (x + off).rem_euclid(6);
            let id = rnd((x + off).div_euclid(6), row, seed);
            let mut l = l0 + (id - 0.5) * 0.18 + (vnoise(x as f32 * 0.2, y as f32 * 0.2, seed + 4) - 0.5) * 0.12;
            // the cover tiles are narrow, lit on their left and shaded on their right
            if u == 0 {
                l += 0.14;
            } else if u == 1 {
                l += 0.04;
            } else if u == 5 {
                l -= 0.12;
            }
            // the lower edge of every course shades the one below
            let r = y.rem_euclid(course);
            if r == course - 1 {
                l -= 0.2;
            } else if r == 0 {
                l += 0.06;
            }
            if id > 0.93 {
                l += 0.16; // a pale, newer tile
            }
            let mut c = pal[tone(l, x, y, 0.35)];
            if id < 0.04 {
                c = mix(c, [96, 128, 84], 0.45); // moss in a damp corner
            }
            cv.set(x, y, c);
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// architecture: columns, entablatures, pediments, arches
// ---------------------------------------------------------------------------------------------------------------

/// A column shaft lit as a cylinder, a little thicker at the foot than at the top and fluted when wide enough.
pub(super) fn shaft(cv: &mut Cv, cx: i32, y0: i32, y1: i32, w: i32, pal: &Pal, fluted: bool, seed: u32) {
    for y in y0..y1 {
        let t = (y - y0) as f32 / (y1 - y0).max(1) as f32;
        let hw = w as f32 / 2.0 * (0.88 + 0.12 * (t * PI).sin().max(0.0) * 0.5 + 0.12 * t);
        for x in (cx as f32 - hw).floor() as i32..=(cx as f32 + hw).ceil() as i32 {
            let u = (x as f32 + 0.5 - cx as f32) / hw;
            if u.abs() > 1.0 {
                continue;
            }
            let nz = (1.0 - u * u).max(0.0).sqrt();
            let mut l =
                0.46 + facing(u * 0.9, 0.0, nz) * 0.42 + (vnoise(x as f32 * 0.9, y as f32 * 0.08, seed) - 0.5) * 0.08;
            if fluted && w >= 8 {
                let f = ((u * 2.6 + 9.0).fract() - 0.5).abs();
                if f < 0.14 {
                    l -= 0.12;
                }
            }
            put(cv, x, y, pal, l);
        }
    }
}

/// The foot of a column: a square plinth and two rounded rings.
pub(super) fn column_base(cv: &mut Cv, cx: i32, y: i32, w: i32, pal: &Pal) {
    let hw = w / 2;
    cv.rect(cx - hw - 2, y - 2, w + 4, 2, pal[3]);
    cv.rect(cx - hw - 2, y - 2, w + 4, 1, pal[4]);
    cv.rect(cx - hw - 1, y - 4, w + 2, 2, pal[2]);
    cv.rect(cx - hw - 1, y - 4, w + 2, 1, pal[4]);
    cv.rect(cx - hw - 2, y - 2, 1, 2, pal[5]);
    cv.rect(cx + hw + 1, y - 2, 1, 2, pal[1]);
}

/// The head of a column. 0 is Tuscan (a plain cushion), 1 Ionic (two volutes), 2 Corinthian (a bell of acanthus leaves).
pub(super) fn capital(cv: &mut Cv, cx: i32, y: i32, w: i32, pal: &Pal, order: u32) {
    let hw = w / 2;
    match order {
        0 => {
            cv.rect(cx - hw - 1, y - 3, w + 2, 3, pal[3]);
            cv.rect(cx - hw - 1, y - 3, w + 2, 1, pal[5]);
            cv.rect(cx - hw - 2, y - 5, w + 4, 2, pal[4]);
            cv.rect(cx + hw, y - 3, 1, 3, pal[1]);
        }
        1 => {
            cv.rect(cx - hw - 3, y - 6, w + 6, 2, pal[4]);
            cv.rect(cx - hw - 3, y - 6, w + 6, 1, pal[5]);
            cv.rect(cx - hw - 1, y - 4, w + 2, 4, pal[3]);
            for s in [-1i32, 1] {
                let vx = cx + s * (hw + 1);
                cv.ell(vx as f32, (y - 3) as f32, 2.4, 2.4, pal[3]);
                cv.set(vx, y - 3, pal[0]);
                cv.set(vx - s, y - 4, pal[5]);
            }
        }
        _ => {
            // abacus, then a bell that widens upwards with two rows of leaves under it
            cv.rect(cx - hw - 3, y - 11, w + 6, 2, pal[4]);
            cv.rect(cx - hw - 3, y - 11, w + 6, 1, pal[5]);
            cv.rect(cx - hw - 3, y - 9, w + 6, 1, pal[1]);
            for r in 0..8 {
                let k = r as f32 / 8.0;
                let h = hw as f32 + 1.0 + k * 1.6;
                for x in (cx as f32 - h) as i32..=(cx as f32 + h) as i32 {
                    let u = (x as f32 + 0.5 - cx as f32) / h;
                    let mut l = 0.46 + facing(u * 0.9, 0.0, (1.0 - u * u).max(0.0).sqrt()) * 0.38;
                    if r % 3 == 2 && (x - cx).rem_euclid(3) == 1 {
                        l -= 0.22; // the gap between two leaves
                    }
                    put(cv, x, y - 9 + r, pal, l);
                }
            }
            for s in [-1i32, 1] {
                cv.set(cx + s * (hw + 2), y - 9, pal[0]);
                cv.set(cx + s * (hw + 1), y - 10, pal[5]);
            }
        }
    }
}

/// A whole column on a square base: foot, shaft and capital. Returns the y of the top of the capital.
pub(super) fn column(cv: &mut Cv, cx: i32, y_foot: i32, h: i32, w: i32, pal: &Pal, order: u32, seed: u32) -> i32 {
    let cap_h = match order {
        0 => 5,
        1 => 6,
        _ => 11,
    };
    column_base(cv, cx, y_foot, w, pal);
    shaft(cv, cx, y_foot - h + cap_h, y_foot - 4, w, pal, order != 0, seed);
    capital(cv, cx, y_foot - h + cap_h, w, pal, order);
    y_foot - h
}

/// An entablature from `x0` to `x1` whose top edge is at `y`: the architrave in three steps, a frieze (plain, or carved
/// with a running vine) and a cornice on dentils, throwing a shadow under it. About 18 pixels tall.
pub(super) fn entablature(cv: &mut Cv, x0: i32, x1: i32, y: i32, pal: &Pal, carved: bool, seed: u32) {
    // cornice
    cv.rect(x0 - 3, y, x1 - x0 + 6, 3, pal[4]);
    cv.rect(x0 - 3, y, x1 - x0 + 6, 1, pal[5]);
    cv.rect(x0 - 2, y + 3, x1 - x0 + 4, 1, pal[1]);
    // dentils
    for x in (x0..x1).step_by(2) {
        cv.rect(x, y + 4, 1, 2, pal[3]);
        cv.set(x + 1, y + 4, pal[2]);
        cv.set(x + 1, y + 5, pal[2]);
    }
    // frieze
    for yy in y + 6..y + 13 {
        for x in x0..x1 {
            let mut l = 0.5 - (yy - y - 6) as f32 * 0.012 + (rnd(x, yy, seed) - 0.5) * 0.06;
            if carved {
                let w = ((x as f32 * 0.42).sin() * 2.0 + 3.0) as i32;
                if (yy - y - 6 - w).abs() <= 0 {
                    l += 0.22;
                } else if (yy - y - 6 - w - 1).abs() <= 0 {
                    l -= 0.18;
                }
            }
            put(cv, x, yy, pal, l);
        }
    }
    // architrave: three fasciae, each a little further out than the one under it
    for k in 0..3 {
        cv.rect(x0 - k, y + 13 + k * 2, x1 - x0 + 2 * k, 2, pal[3 - (k as usize).min(1)]);
        cv.rect(x0 - k, y + 13 + k * 2, x1 - x0 + 2 * k, 1, pal[4]);
    }
    cv.rect(x0 - 2, y + 19, x1 - x0 + 4, 1, pal[0]);
    eave_shadow(cv, x0, x1, y + 20, 5, 0.38);
}

/// A pediment over `x0..x1` standing on a line at `y_base`, `h` pixels tall: a darker tympanum with a few carved figures,
/// a raking cornice and, on the right, the flank of the roof seen at an angle.
pub(super) fn pediment(cv: &mut Cv, x0: i32, x1: i32, y_base: i32, h: i32, pal: &Pal, seed: u32, roof: &Pal) {
    pediment_deep(cv, x0, x1, y_base, h, pal, seed, roof, 22);
}

/// A pediment whose roof runs back `depth` pixels (the building's length), receding up and to the right.
pub(super) fn pediment_deep(
    cv: &mut Cv,
    x0: i32,
    x1: i32,
    y_base: i32,
    h: i32,
    pal: &Pal,
    seed: u32,
    roof: &Pal,
    depth: i32,
) {
    let mid = (x0 + x1) as f32 / 2.0;
    let apex = (mid, (y_base - h) as f32);
    let tri = [(x0 as f32, y_base as f32), apex, (x1 as f32, y_base as f32)];
    // the roof flank behind and to the right
    let depth = depth as f32;
    tiles(
        cv,
        &[
            apex,
            (x1 as f32 + 2.0, y_base as f32),
            (x1 as f32 + depth, y_base as f32 - depth / 2.0),
            (mid + depth, apex.1 - depth / 2.0),
        ],
        roof,
        seed + 5,
        0.30,
        4,
    );
    cv.poly_with(&tri, |x, y| {
        let t = (y_base - y) as f32 / h as f32;
        let l = 0.40 + (rnd(x, y, seed) - 0.5) * 0.06 - t * 0.04;
        pal[tone(l, x, y, 0.3)]
    });
    // figures standing in the tympanum: a god in the middle and a pair either side
    for (k, fx) in [-0.34f32, -0.17, 0.0, 0.17, 0.34].iter().enumerate() {
        let x = mid + fx * (x1 - x0) as f32;
        let ph = h as f32 * (1.0 - fx.abs() * 2.0) * 0.55;
        if ph < 3.0 {
            continue;
        }
        let top = y_base as f32 - 3.0 - ph + (k % 2) as f32;
        cv.line(x as i32, top as i32 + 2, x as i32, y_base - 3, pal[4]);
        cv.set(x as i32, top as i32, pal[5]);
        cv.set(x as i32 + 1, top as i32 + 2, pal[2]);
    }
    // raking cornice, lit on top, with its own shadow under it
    for s in 0..2 {
        let (a, b) = if s == 0 {
            ((x0 as f32 - 3.0, y_base as f32 + 1.0), apex)
        } else {
            (apex, (x1 as f32 + 3.0, y_base as f32 + 1.0))
        };
        cv.thick(a.0, a.1, b.0, b.1, 3.0, 3.0, pal[4]);
        cv.thick(a.0, a.1 - 1.0, b.0, b.1 - 1.0, 1.0, 1.0, pal[5]);
        cv.thick(a.0 + 1.0, a.1 + 2.5, b.0 + 1.0, b.1 + 2.5, 1.0, 1.0, pal[1]);
    }
    cv.rect(x0 - 3, y_base, x1 - x0 + 6, 2, pal[4]);
    // a decorated acroterion on the apex
    cv.rect(mid as i32 - 1, y_base - h - 4, 3, 4, pal[4]);
    cv.set(mid as i32, y_base - h - 5, pal[5]);
}

/// A round-headed opening cut into a wall: dark inside, with a lit lower-right jamb, an archivolt of voussoirs round the
/// head and a keystone. `(x, y)` is the lower left corner of the opening.
pub(super) fn arch_opening(cv: &mut Cv, x: i32, y: i32, w: i32, h: i32, pal: &Pal, depth_tone: Rgb, voussoirs: bool) {
    let r = w as f32 / 2.0;
    let cx = x as f32 + r;
    let spring = y as f32 - h as f32 + r;
    for yy in (y - h)..y {
        for xx in x..x + w {
            let inside = if (yy as f32) < spring {
                let (dx, dy) = (xx as f32 + 0.5 - cx, yy as f32 + 0.5 - spring);
                dx * dx + dy * dy <= r * r
            } else {
                true
            };
            if inside {
                // a hint of the far side: darker at the top, a little lit at the floor
                let k = ((yy - (y - h)) as f32 / h as f32).clamp(0.0, 1.0);
                cv.set(xx, yy, mix(depth_tone, shade(depth_tone, 1.5), k * 0.6));
            }
        }
    }
    if voussoirs {
        for i in 0..=14 {
            let a = PI + i as f32 / 14.0 * PI;
            for rr in [r + 1.0, r + 2.0, r + 3.0] {
                let (px, py) = (cx + a.cos() * rr, spring + a.sin() * rr);
                let l = 0.52 + (a - PI * 1.5).abs() * -0.05 + if i % 2 == 0 { 0.08 } else { -0.06 };
                put(cv, px as i32, py as i32, pal, l);
            }
        }
        cv.rect(cx as i32 - 1, (spring - r) as i32 - 4, 3, 3, pal[5]); // keystone
    }
    // the right jamb catches a little light on its inner edge
    cv.rect(x + w - 1, y - (h as f32 - r) as i32, 1, (h as f32 - r) as i32, shade(depth_tone, 1.9));
}

// ---------------------------------------------------------------------------------------------------------------
// trees
// ---------------------------------------------------------------------------------------------------------------

/// A doorway: a stone frame, a dark opening with the glow of a lamp at the foot of it and a worn threshold step. `arch`
/// gives it a round head. The door the hero uses, so it is always dark and plain enough to read at a glance.
pub(super) fn doorway(cv: &mut Cv, x: i32, y: i32, w: i32, h: i32, frame: &Pal, arch: bool) {
    let dark = [30, 22, 30];
    cv.rect(x - 2, y - h - 2, w + 4, h + 2, frame[3]);
    cv.rect(x - 2, y - h - 2, 1, h + 2, frame[5]);
    cv.rect(x + w + 1, y - h - 2, 1, h + 2, frame[1]);
    if arch {
        arch_opening(cv, x, y, w, h, frame, dark, true);
    } else {
        cv.rect(x, y - h, w, h, dark);
        cv.rect(x, y - h, w, 1, [18, 14, 20]);
        cv.rect(x - 3, y - h - 4, w + 6, 3, frame[4]);
        cv.rect(x - 3, y - h - 4, w + 6, 1, frame[5]);
        cv.rect(x - 2, y - h - 1, w + 4, 1, frame[1]);
    }
    // lamplight from inside, low down, and the floor beyond
    for i in 0..w {
        let k = 1.0 - (i as f32 / (w as f32 / 2.0) - 1.0).abs();
        cv.set(x + i, y - 1, mix(dark, [226, 150, 72], 0.55 * k));
        cv.set(x + i, y - 2, mix(dark, [226, 150, 72], 0.28 * k));
    }
    cv.rect(x - 3, y, w + 6, 2, frame[4]);
    cv.rect(x - 3, y, w + 6, 1, frame[5]);
    cv.rect(x - 3, y + 2, w + 6, 1, frame[1]);
}

/// A small window with bronze bars and a stone sill.
pub(super) fn barred_window(cv: &mut Cv, x: i32, y: i32, w: i32, h: i32, frame: &Pal) {
    cv.rect(x - 1, y - 1, w + 2, h + 2, frame[3]);
    cv.rect(x, y, w, h, [26, 22, 30]);
    for bx in (x + 2..x + w - 1).step_by(3) {
        cv.line(bx, y, bx, y + h - 1, [128, 110, 70]);
    }
    cv.rect(x - 2, y + h + 1, w + 4, 2, frame[4]);
    cv.rect(x - 2, y + h + 1, w + 4, 1, frame[5]);
}

/// A potted plant: a terracotta pot and a round head of dark-green leaves, laurel or myrtle.
pub(super) fn laurel(cv: &mut Cv, x: i32, y: i32, seed: u32) {
    let pot = terracotta();
    let leaf = ramp6([60, 112, 70]);
    cv.rect(x - 3, y - 6, 7, 6, pot[3]);
    cv.rect(x - 3, y - 6, 7, 1, pot[5]);
    cv.rect(x + 3, y - 6, 1, 6, pot[1]);
    cv.rect(x - 4, y - 8, 9, 2, pot[4]);
    lump(cv, x as f32, (y - 14) as f32, 6.0, 6.0, &leaf, seed, 0.2, 0.0, 0.3);
}

/// A painted stucco wall: an ochre, red, cream or sage ground with a darker dado, framed panels above it and a
/// fine crack or two.
pub(super) fn stucco(cv: &mut Cv, x0: i32, y0: i32, x1: i32, y1: i32, pal: &Pal, panels: bool, seed: u32) {
    for y in y0..y1 {
        for x in x0..x1 {
            let n = vnoise(x as f32 * 0.3, y as f32 * 0.3, seed) - 0.5;
            let mut l = flat((x - x0) as f32, (y - y0) as f32, (x1 - x0) as f32, (y1 - y0) as f32) + n * 0.2;
            if y > y1 - 11 {
                l -= 0.12; // the dado
            }
            put(cv, x, y, pal, l);
        }
    }
    if panels {
        let w = (x1 - x0).max(1);
        let n = (w / 28).max(1);
        for k in 0..n {
            let px = x0 + 4 + k * w / n;
            let pw = w / n - 8;
            let (ya, yb) = (y0 + 6, y1 - 14);
            if pw < 6 || yb - ya < 8 {
                continue;
            }
            cv.rect(px, ya, pw, 1, pal[4]);
            cv.rect(px, yb, pw, 1, pal[1]);
            cv.rect(px, ya, 1, yb - ya, pal[4]);
            cv.rect(px + pw - 1, ya, 1, yb - ya, pal[1]);
        }
    }
    cv.rect(x0, y1 - 11, x1 - x0, 1, pal[4]);
    cv.rect(x0, y1 - 12, x1 - x0, 1, pal[1]);
}

/// A small flight of steps up to a platform: each tread is lit on its front edge and each riser in shade.
pub(super) fn stairs(cv: &mut Cv, cx: i32, y_top: i32, y_bot: i32, w_top: i32, w_bot: i32, pal: &Pal, steps: i32) {
    for s in 0..steps {
        let t0 = s as f32 / steps as f32;
        let y = y_top + ((y_bot - y_top) as f32 * t0) as i32;
        let h = (y_bot - y_top) / steps;
        let w = w_top as f32 + (w_bot - w_top) as f32 * (s as f32 + 1.0) / steps as f32;
        let x0 = cx - (w / 2.0) as i32;
        cv.rect(x0, y, w as i32, h, pal[2]);
        cv.rect(x0, y, w as i32, 1, pal[5]);
        cv.rect(x0, y + 1, w as i32, 1, pal[4]);
        cv.rect(x0, y + h - 1, w as i32, 1, pal[1]);
        cv.rect(x0 + w as i32 - 1, y, 1, h, pal[1]);
    }
}

/// A band of carved lettering cut into stone: short dashes in rows, as an inscription reads at game scale.
pub(super) fn inscription(cv: &mut Cv, x0: i32, y0: i32, x1: i32, y1: i32, pal: &Pal, seed: u32) {
    cv.rect(x0, y0, x1 - x0, y1 - y0, pal[2]);
    cv.rect(x0, y0, x1 - x0, 1, pal[1]);
    cv.rect(x0, y0, 1, y1 - y0, pal[1]);
    cv.rect(x1 - 1, y0, 1, y1 - y0, pal[4]);
    cv.rect(x0, y1 - 1, x1 - x0, 1, pal[4]);
    let rows = ((y1 - y0 - 4) / 5).max(1);
    for r in 0..rows {
        let y = y0 + 3 + r * 5;
        let mut x = x0 + 4;
        while x < x1 - 4 {
            let w = 2 + (rnd(x, y, seed) * 3.0) as i32;
            for k in 0..w {
                if x + k < x1 - 4 {
                    cv.set(x + k, y, pal[0]);
                    cv.set(x + k, y + 1, pal[1]);
                }
            }
            x += w + 2 + (rnd(x, y + 1, seed) * 2.0) as i32;
        }
    }
}

/// The entablature seen along the flank of a building: a band `h` pixels tall that starts at (`x1`, `y_top`) and recedes
/// `depth` pixels up and to the right, in shade, with the dentils of the cornice, a plain frieze and the architrave. It
/// closes the gap between the roof's lower edge and the columns under it.
pub(super) fn flank_band(cv: &mut Cv, x1: i32, y_top: i32, h: i32, depth: i32, pal: &Pal, seed: u32) {
    for px in 0..depth {
        let x = x1 + px;
        let top = y_top - px / 2;
        for r in 0..h {
            let y = top + r;
            let mut l = 0.30 + (vnoise(x as f32 * 0.5, y as f32 * 0.4, seed + 13) - 0.5) * 0.08;
            if r < 3 {
                l += 0.1;
            } else if (4..6).contains(&r) && px % 3 != 0 {
                l -= 0.06;
            } else if r >= h - 5 {
                l += 0.05 * ((r - (h - 5)) % 2) as f32;
            }
            put(cv, x, y, pal, l);
        }
    }
}
