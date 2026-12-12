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
    ramp6([190, 98, 64])
}

/// Bronze with a green patina.
pub(super) fn bronze() -> Pal {
    ramp6([150, 108, 58])
}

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

/// Timber of doors, shutters and balconies.
pub(super) fn wood() -> Pal {
    ramp6([132, 92, 60])
}

/// Painted plaster: 0 ochre, 1 cream, 2 Pompeian red.
pub(super) fn plaster(i: u32) -> Pal {
    ramp6([[216, 172, 104], [228, 212, 176], [188, 90, 68]][(i % 3) as usize])
}

/// The cloth of the cluster: door mats, awnings and hangings in one red, one ochre and one blue.
pub(super) const CLOTH: [Rgb; 3] = [[158, 44, 50], [204, 156, 62], [58, 86, 142]];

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
