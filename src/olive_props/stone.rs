use super::*;

/// Pentelic marble, warm white with violet shadows.
pub(super) fn marble() -> Pal {
    ramp6([226, 216, 196])
}

/// Poros limestone, the golden stone of old temples and terrace walls.
pub(super) fn poros() -> Pal {
    ramp6([206, 178, 130])
}

/// Terracotta roof tiles.
pub(super) fn tiles() -> Pal {
    ramp6([192, 100, 64])
}

/// The painted tympanum and metope blue.
pub(super) fn blue() -> Pal {
    ramp6([60, 102, 164])
}

/// The red of regulae, mutules and triglyph borders.
pub(super) fn red() -> Pal {
    ramp6([176, 66, 54])
}

/// Whitewash, the island houses' lime: warm white with blue-violet shade.
pub(super) fn lime() -> Pal {
    ramp6([240, 234, 222])
}

/// Bronze.
pub(super) fn bronze() -> Pal {
    ramp6([158, 112, 60])
}

/// Slate, the grey stone of island lanes and steps.
pub(super) fn slate() -> Pal {
    ramp6([128, 134, 142])
}

/// A Doric column: no base, a fluted shaft that swells and then tapers, and a capital of a round echinus under a square
/// abacus. Its foot is at (`x`, `d`, `z0`) and its top (the underside of the architrave) at `z1`.
pub(super) fn doric(s: &mut Sc, x: f32, d: f32, z0: f32, z1: f32, w: i32, pal: &Pal, seed: u32) {
    let (sx, sy) = s.p(x, d, z0);
    let (cx, foot) = (sx.round() as i32, sy.round() as i32);
    let top = foot - (z1 - z0) as i32;
    let cap = 5;
    // shaft: widest a third of the way up (entasis), 20 flutes seen as 5 to 7 grooves
    for y in top + cap..foot {
        let t = (foot - y) as f32 / (foot - top - cap).max(1) as f32;
        let hw = w as f32 * 0.5 * (1.0 - 0.18 * t + 0.05 * (t * PI).sin());
        for px in (cx as f32 - hw).floor() as i32..=(cx as f32 + hw).ceil() as i32 {
            let u = (px as f32 + 0.5 - cx as f32) / hw;
            if u.abs() > 1.0 {
                continue;
            }
            let nz = (1.0 - u * u).max(0.0).sqrt();
            let mut l =
                0.46 + facing(u * 0.9, 0.0, nz) * 0.44 + (vnoise(px as f32 * 0.9, y as f32 * 0.06, seed) - 0.5) * 0.06;
            if w >= 7 && ((u * 3.1 + 9.0).fract() - 0.5).abs() < 0.12 {
                l -= 0.12;
            }
            put(&mut s.cv, px, y, pal, l);
        }
    }
    // capital: echinus and abacus, with a lit top and a shaded right end, and the ring of necking grooves under it
    let hw = w / 2;
    s.cv.rect(cx - hw, top + 2, w, 3, pal[3]);
    s.cv.rect(cx - hw - 1, top + 3, w + 2, 2, pal[3]);
    s.cv.rect(cx - hw - 1, top + 3, 1, 2, pal[5]);
    s.cv.rect(cx + hw, top + 3, 1, 2, pal[1]);
    s.cv.rect(cx - hw - 2, top, w + 4, 2, pal[4]);
    s.cv.rect(cx - hw - 2, top, w + 4, 1, pal[5]);
    s.cv.rect(cx + hw + 1, top, 1, 2, pal[1]);
    s.cv.rect(cx - hw, top + 5, w, 1, pal[1]);
}

/// An Ionic column: a moulded base on a plinth, a fluted slender shaft and a capital with two volutes.
pub(super) fn ionic(s: &mut Sc, x: f32, d: f32, z0: f32, z1: f32, w: i32, pal: &Pal, seed: u32) {
    let (sx, sy) = s.p(x, d, z0);
    let (cx, foot) = (sx.round() as i32, sy.round() as i32);
    let top = foot - (z1 - z0) as i32;
    let hw = w / 2;
    // base: plinth, torus, scotia, torus
    s.cv.rect(cx - hw - 2, foot - 2, w + 4, 2, pal[3]);
    s.cv.rect(cx - hw - 2, foot - 2, w + 4, 1, pal[4]);
    s.cv.rect(cx - hw - 1, foot - 4, w + 2, 2, pal[4]);
    s.cv.rect(cx - hw, foot - 5, w, 1, pal[1]);
    s.cv.rect(cx - hw - 1, foot - 6, w + 2, 1, pal[3]);
    s.cv.rect(cx + hw + 1, foot - 4, 1, 4, pal[1]);
    for y in top + 6..foot - 6 {
        let t = (foot - y) as f32 / (foot - top - 12).max(1) as f32;
        let h = w as f32 * 0.5 * (1.0 - 0.12 * t);
        for px in (cx as f32 - h).floor() as i32..=(cx as f32 + h).ceil() as i32 {
            let u = (px as f32 + 0.5 - cx as f32) / h;
            if u.abs() > 1.0 {
                continue;
            }
            let nz = (1.0 - u * u).max(0.0).sqrt();
            let mut l =
                0.46 + facing(u * 0.9, 0.0, nz) * 0.44 + (vnoise(px as f32 * 0.9, y as f32 * 0.06, seed) - 0.5) * 0.06;
            if w >= 6 && ((u * 2.7 + 9.0).fract() - 0.5).abs() < 0.12 {
                l -= 0.12;
            }
            put(&mut s.cv, px, y, pal, l);
        }
    }
    // capital: an echinus cushion, the volute band with its two scrolls hanging at the ends, a thin abacus
    s.cv.rect(cx - hw, top + 5, w, 1, pal[1]);
    s.cv.rect(cx - hw - 1, top + 3, w + 2, 2, pal[3]);
    for sd in [-1i32, 1] {
        let vx = cx + sd * (hw + 2);
        s.cv.ell(vx as f32, (top + 4) as f32, 2.6, 2.6, pal[3]);
        s.cv.ell(vx as f32 - 0.6, (top + 3) as f32, 1.6, 1.6, pal[5]);
        s.cv.set(vx, top + 4, pal[0]);
    }
    s.cv.rect(cx - hw - 2, top + 3, w + 4, 1, pal[4]);
    s.cv.rect(cx - hw - 3, top, w + 6, 2, pal[4]);
    s.cv.rect(cx - hw - 3, top, w + 6, 1, pal[5]);
    s.cv.rect(cx + hw + 3, top, 1, 2, pal[1]);
}

/// A caryatid: no, a plain square pier with a capital, for the walls of stoas and porches.
pub(super) fn pier(s: &mut Sc, x: f32, d: f32, z0: f32, z1: f32, w: f32, pal: &Pal, seed: u32) {
    s.block((x - w * 0.5, x + w * 0.5), (d, d + w), (z0, z1), pal, Skin::Ashlar(w, 6.0), seed);
}

/// The triglyphs and metopes of a Doric frieze along its front face at depth `d`, between `x0` and `x1` and heights
/// `z0`..`z1`: a triglyph (three bars, in shade) over each column and between them, blue metopes between, a regula
/// with guttae in red beneath.
pub(super) fn doric_frieze(s: &mut Sc, x0: f32, x1: f32, d: f32, z0: f32, z1: f32, step: f32, tri: &Pal, seed: u32) {
    let b = blue();
    let r = red();
    let mut x = x0 + step * 0.5;
    while x < x1 {
        let (a, bb) = (s.p(x - 3.0, d, z1), s.p(x + 3.0, d, z0));
        // metope: a blue field with a small pale relief
        let (m0, m1) = (s.p(x + 3.0, d, z1), s.p(x + step - 3.0, d, z0));
        if m1.0 > m0.0 + 2.0 {
            s.cv.rect(m0.0 as i32 + 1, m0.1 as i32, (m1.0 - m0.0) as i32 - 1, (bb.1 - a.1) as i32, b[3]);
            s.cv.rect(m0.0 as i32 + 1, m0.1 as i32, (m1.0 - m0.0) as i32 - 1, 1, b[4]);
            if rnd(x as i32, 4, seed) > 0.35 {
                let (cx, cy) = (((m0.0 + m1.0) * 0.5) as i32, ((a.1 + bb.1) * 0.5) as i32);
                s.cv.rect(cx - 1, cy - 1, 3, 3, tri[4]);
                s.cv.set(cx - 1, cy - 1, tri[5]);
            }
        }
        // triglyph: three bars of shade on a lit slab
        s.cv.rect(a.0 as i32, a.1 as i32, 6, (bb.1 - a.1) as i32, tri[4]);
        for k in [1, 3] {
            s.cv.rect(a.0 as i32 + k, a.1 as i32 + 1, 1, (bb.1 - a.1) as i32 - 2, tri[0]);
        }
        s.cv.rect(a.0 as i32 + 5, a.1 as i32, 1, (bb.1 - a.1) as i32, tri[1]);
        x += step;
    }
    // the regula: a red band with a row of little pegs under each triglyph
    let (l, rr) = (s.p(x0, d, z0 - 1.0), s.p(x1, d, z0 - 1.0));
    s.cv.line(l.0 as i32, l.1 as i32, rr.0 as i32, rr.1 as i32, r[3]);
}

/// A triangular pediment's blue ground and its figures: gods and beasts in warm white marble standing along the floor of
/// the field, tallest in the middle, with a recumbent figure in each corner.
pub(super) fn pediment_group(s: &mut Sc, d: f32, xm: f32, half: f32, z: f32, rise: f32, pal: &Pal, seed: u32) {
    let b = blue();
    let k = 3.0;
    s.front_poly(
        d,
        &[(xm - half + k * 2.2, z + 2.5), (xm + half - k * 2.2, z + 2.5), (xm, z + rise - k * 1.3)],
        &b,
        Skin::Plaster,
        0.5,
        seed,
    );
    // figures: centre tallest, shorter towards the corners, reclining at the very ends
    let n = 7;
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let x = xm - half * 0.62 + t * half * 1.24;
        let h = (rise * 0.52) * (1.0 - (t - 0.5).abs() * 1.5).max(0.3);
        let (px, py) = s.p(x, d, z + 3.0);
        let reclining = i == 0 || i == n - 1;
        if reclining {
            lump(&mut s.cv, px, py - 1.5, 3.4, 1.6, pal, seed + i as u32, 0.05, 0.05, 0.0);
            lump(&mut s.cv, px + if i == 0 { 2.5 } else { -2.5 }, py - 3.4, 1.3, 1.3, pal, seed + 9, 0.05, 0.08, 0.0);
        } else {
            // torso, head, and a spear or a horse's neck now and then
            lump(&mut s.cv, px, py - h * 0.45, 1.8, h * 0.45, pal, seed + i as u32, 0.05, 0.05, 0.0);
            lump(&mut s.cv, px, py - h - 0.4, 1.3, 1.3, pal, seed + i as u32 + 7, 0.05, 0.08, 0.0);
            if i % 3 == 1 {
                s.cv.line(px as i32 + 2, py as i32, px as i32 + 2, (py - h * 1.1) as i32, pal[2]);
            }
        }
    }
}

/// Dentils or mutules under a cornice on the front face: little blocks in a row.
pub(super) fn teeth(s: &mut Sc, x0: f32, x1: f32, d: f32, z: f32, step: f32, tall: i32, pal: &Pal) {
    let mut x = x0;
    while x < x1 {
        let (a, _) = s.p(x, d, z);
        let (_, y) = s.p(x, d, z);
        s.cv.rect(a as i32, y as i32, 2, tall, pal[4]);
        s.cv.rect(a as i32 + 2, y as i32, 1, tall, pal[1]);
        x += step;
    }
}

/// An acroterion: a palmette fan on a block, the ornament at the apex and corners of a roof.
pub(super) fn palmette(s: &mut Sc, x: f32, d: f32, z: f32, size: f32, pal: &Pal) {
    let (px, py) = s.p(x, d, z);
    s.cv.rect(px as i32 - 2, py as i32 - 2, 5, 2, pal[3]);
    for k in 0..5 {
        let a = -2.6 + k as f32 * 0.55;
        let (ex, ey) = (px + a.cos() * size * 0.7, py - 2.0 - a.sin().abs() * size);
        s.cv.thick(
            px,
            py - 2.0,
            ex,
            ey,
            1.2,
            0.8,
            if k < 2 {
                pal[5]
            } else if k > 2 {
                pal[2]
            } else {
                pal[4]
            },
        );
    }
}

/// A three-step crepidoma under a temple, each course a little smaller than the one below: `x`/`d` give the stylobate.
pub(super) fn crepidoma(s: &mut Sc, hx: f32, (d0, d1): (f32, f32), steps: i32, rise: f32, pal: &Pal, seed: u32) -> f32 {
    for k in 0..steps {
        let g = (steps - 1 - k) as f32 * 2.0;
        s.block(
            (-hx - g, hx + g),
            (d0 - g, d1 + g),
            (k as f32 * rise, (k + 1) as f32 * rise),
            pal,
            Skin::Ashlar(20.0, rise),
            seed + k as u32,
        );
    }
    steps as f32 * rise
}

/// The west slope of a gabled roof (ridge running north to south): lit by the sun from the upper left, so it is the
/// brightest part of the roof. Its eave is the line at `x = xe` from depth `d0` to `d1` at height `z0`, its ridge the line
/// at `x = xr` at height `z1`.
pub(super) fn west_slope(
    s: &mut Sc,
    (xe, xr): (f32, f32),
    (d0, d1): (f32, f32),
    (z0, z1): (f32, f32),
    pal: &Pal,
    seed: u32,
) {
    let pts = [s.p(xe, d0, z0), s.p(xe, d1, z0), s.p(xr, d1, z1), s.p(xr, d0, z1)];
    s.cv.poly_with(&pts, |px, py| {
        let course = ((py as f32 * 1.4) / 4.0).floor();
        let col = ((px as f32 + course * 3.0) / 6.0).floor();
        let (ry, rx) = (py as f32 * 1.4 - course * 4.0, px as f32 + course * 3.0 - col * 6.0);
        let mut l = 0.70 + (rnd(col as i32, course as i32, seed) - 0.5) * 0.12;
        if ry < 1.0 {
            l -= 0.14;
        }
        if rx < 1.0 {
            l += 0.08;
        }
        pal[tone(l, px, py, 0.25)]
    });
}

/// A temple roof with its ridge running north to south: both slopes (the west one in the light, the east one in shade), the
/// pediment and the raking cornice.
pub(super) fn roof_d(
    s: &mut Sc,
    (x0, x1): (f32, f32),
    (d0, d1): (f32, f32),
    z: f32,
    rise: f32,
    stone: &Pal,
    roof: &Pal,
    seed: u32,
) {
    west_slope(s, (x0, (x0 + x1) * 0.5), (d0, d1), (z, z + rise), roof, seed);
    s.gable_d((x0, x1), (d0, d1), z, rise, stone, roof, seed);
}
