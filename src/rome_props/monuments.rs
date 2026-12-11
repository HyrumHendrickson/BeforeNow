use super::*;

/// A triumphal arch. `v % 3`: 0 a single arch carrying an attic with an inscription and a four-horse chariot, 1 a triple
/// arch with two lower side passages (Septimius Severus's), 2 a weathered arch with its attic broken and its columns
/// lost (a ruin in the style of Titus's). The passage is open so the hero can walk through it.
pub fn arch(v: u32) -> Sprite {
    let m = v % 3;
    let seed = v * 17 + 4;
    let mut cv = Cv::new(220, 212);
    let pal = if m == 1 { marble() } else { travertine() };
    let (x0, x1) = (40, 168);
    let gy = 202;
    let depth = 24;
    let pass_w = if m == 1 { 40 } else { 36 };
    let pass_h = 74;
    let cx = (x0 + x1) / 2;
    let (p0, p1) = (cx - pass_w / 2, cx + pass_w / 2);
    let top_pass = gy - pass_h;
    let att_top = top_pass - 62;
    // the end of the arch, in shade
    end_face(&mut cv, x1, att_top, gy, depth, &pal, 14, 7, seed);
    // the flat top of the attic, seen from above
    cv.poly(
        &[
            (x0 as f32 - 3.0, att_top as f32),
            (x1 as f32 + 3.0, att_top as f32),
            (x1 as f32 + 3.0 + depth as f32, att_top as f32 - depth as f32 / 2.0),
            (x0 as f32 - 3.0 + depth as f32, att_top as f32 - depth as f32 / 2.0),
        ],
        pal[4],
    );
    // the body: piers and the wall over the passage
    ashlar(&mut cv, x0, att_top, x1, gy, &pal, 15, 7, seed, 0.52);
    // a plinth course under the piers, and the cornice above the passage
    cv.rect(x0 - 3, gy - 6, x1 - x0 + 6, 6, pal[4]);
    cv.rect(x0 - 3, gy - 6, x1 - x0 + 6, 1, pal[5]);
    cv.rect(x0 - 3, gy - 1, x1 - x0 + 6, 1, pal[1]);
    // the open passage: cleared to the ground behind, with a round-headed vault
    let r = pass_w as f32 / 2.0;
    let spring = top_pass as f32 + r;
    for y in (top_pass - 2)..(gy - 6) {
        for x in p0..p1 {
            let inside = if (y as f32) < spring {
                let (dx, dy) = (x as f32 + 0.5 - cx as f32, y as f32 + 0.5 - spring);
                dx * dx + dy * dy <= r * r
            } else {
                true
            };
            if inside {
                cv.clear(x, y);
            }
        }
    }
    // The passage runs back `depth` pixels, receding up and to the right like every end face. What shows through it is
    // only the part of the front opening that is also inside the back opening; the rest of the opening is the inside
    // of the arch: the left wall, the vault overhead and the paved floor.
    let inside = |x: i32, y: i32| -> bool {
        if x < p0 || x >= p1 || y < top_pass - 2 || y >= gy - 6 {
            return false;
        }
        if (y as f32) < spring {
            let (dx, dy) = (x as f32 + 0.5 - cx as f32, y as f32 + 0.5 - spring);
            dx * dx + dy * dy <= r * r
        } else {
            true
        }
    };
    for y in (top_pass - 2)..(gy - 6) {
        for x in p0..p1 {
            if !inside(x, y) {
                continue;
            }
            let (qx, qy) = (x - depth, y + depth / 2);
            if inside(qx, qy) {
                continue; // the far end is open: the ground shows through
            }
            let l = if qx < p0 && qy <= gy - 7 {
                // the left wall of the passage, in shade, in courses
                let mut l = 0.27 + (rnd(x, y / 6, seed) - 0.5) * 0.08;
                if y % 7 == 6 || (x + (y / 7) * 5) % 12 == 11 {
                    l -= 0.07;
                }
                l
            } else if qy > gy - 7 {
                // the floor, paved and lit through the far end
                0.5 + (rnd(x / 3, y, seed + 2) - 0.5) * 0.1 - if (x / 5 + y / 4) % 2 == 0 { 0.05 } else { 0.0 }
            } else {
                // the vault overhead, darkest
                0.18 + (rnd(x, y / 4, seed + 1) - 0.5) * 0.05
            };
            put(&mut cv, x, y, &pal, l);
        }
    }
    // the inner face of the vault: a ring of voussoirs, lit on the left, and a keystone with a carved head
    for i in 0..=26 {
        let a = PI + i as f32 / 26.0 * PI;
        for rr in [r + 1.0, r + 2.0, r + 3.0, r + 4.0] {
            let (px, py) = (cx as f32 + a.cos() * rr, spring + a.sin() * rr);
            let l = 0.5 + if i % 2 == 0 { 0.1 } else { -0.08 } - (a - PI * 1.5) * 0.06;
            put(&mut cv, px as i32, py as i32, &pal, l);
        }
    }
    cv.rect(cx - 2, top_pass - 4, 5, 6, pal[5]);
    cv.rect(cx - 2, top_pass - 4, 5, 1, pal[4]);
    // the vault's far end and its lit floor, as a thin soffit under the ring
    for x in p0 + 2..p1 - 1 {
        cv.set(x, gy - 7, [150, 124, 84]);
    }
    // the spandrels either side of the arch carry flying Victories in low relief
    for s in [-1i32, 1] {
        let sx = cx + s * (pass_w / 2 + 9);
        let sy = top_pass - 6;
        cv.ell(sx as f32, sy as f32, 4.0, 4.0, pal[2]);
        cv.ell(sx as f32 - 1.0, sy as f32 - 1.0, 2.0, 2.0, pal[4]);
        cv.thick(
            sx as f32 - 3.0 * s as f32,
            sy as f32 - 2.0,
            sx as f32 + 3.0 * s as f32,
            sy as f32 + 2.0,
            1.5,
            1.0,
            pal[5],
        );
    }
    // engaged columns on high pedestals, flanking the passage and standing proud of the piers
    let col_xs: Vec<i32> =
        if m == 1 { vec![x0 + 8, p0 - 7, p1 + 7, x1 - 8] } else { vec![x0 + 9, p0 - 8, p1 + 8, x1 - 9] };
    if m != 2 {
        for (k, &x) in col_xs.iter().enumerate() {
            cv.rect(x - 7, gy - 22, 14, 16, pal[3]);
            cv.rect(x - 7, gy - 22, 14, 2, pal[5]);
            cv.rect(x + 6, gy - 22, 1, 16, pal[1]);
            column(&mut cv, x, gy - 20, 60, 9, &pal, 2, seed.wrapping_add(k as u32));
        }
    } else {
        for &x in &[x0 + 9, x1 - 9] {
            cv.rect(x - 7, gy - 22, 14, 16, pal[3]);
            column(&mut cv, x, gy - 20, 28, 9, &pal, 2, seed.wrapping_add(x as u32));
        }
    }
    // the side passages of the triple arch
    if m == 1 {
        for s in [-1i32, 1] {
            let px = cx + s * 36 - 8;
            arch_opening(&mut cv, px, gy - 7, 16, 40, &pal, [28, 24, 34], true);
        }
    }
    // entablature breaking forward over the columns, then the attic
    let e_top = att_top + 6;
    entablature(&mut cv, x0, x1, e_top, &pal, true, seed);
    if m != 2 {
        inscription(&mut cv, cx - 40, att_top - 20 + 6, cx + 40, att_top + 4, &pal, seed);
        for s in [-1i32, 1] {
            // attic piers over the columns, with a relief panel each
            let px = cx + s * 54 - 12;
            cv.rect(px, att_top - 16, 24, 20, pal[3]);
            cv.rect(px, att_top - 16, 24, 1, pal[5]);
            cv.rect(px, att_top - 16, 1, 20, pal[4]);
            cv.rect(px + 23, att_top - 16, 1, 20, pal[1]);
            for k in 0..3 {
                cv.rect(px + 4 + k * 6, att_top - 11, 3, 9 - (k % 2) * 2, pal[5]);
            }
        }
        cv.rect(x0 - 4, att_top - 26, x1 - x0 + 8, 5, pal[4]);
        cv.rect(x0 - 4, att_top - 26, x1 - x0 + 8, 1, pal[5]);
        cv.rect(x0 - 3, att_top - 21, x1 - x0 + 6, 1, pal[0]);
        // the crown: a bronze chariot with four horses (1), or a Victory at each corner (0, 2)
        let g = bronze();
        if m == 1 {
            for k in 0..4 {
                let hx = cx - 18 + k * 12;
                cv.ell(hx as f32, (att_top - 36) as f32, 4.4, 3.4, g[3]);
                cv.thick(
                    hx as f32 + 2.0,
                    att_top as f32 - 38.0,
                    hx as f32 + 5.0,
                    att_top as f32 - 48.0,
                    3.0,
                    2.4,
                    g[3],
                );
                cv.ell(hx as f32 + 6.0, att_top as f32 - 48.0, 2.4, 1.6, g[3]);
                cv.set(hx + 6, att_top - 49, g[5]);
                cv.line(hx - 2, att_top - 33, hx - 2, att_top - 27, g[2]);
                cv.line(hx + 2, att_top - 33, hx + 2, att_top - 27, g[2]);
            }
            cv.rect(cx + 28, att_top - 40, 14, 12, g[3]);
            cv.rect(cx + 28, att_top - 40, 14, 1, g[5]);
            cv.rect(cx + 33, att_top - 54, 4, 14, g[4]);
            cv.ell(cx as f32 + 35.0, (att_top - 56) as f32, 2.2, 2.4, g[4]);
        } else {
            for s in [-1i32, 1] {
                let sx = cx + s * 56;
                cv.rect(sx - 3, att_top - 46, 6, 20, pal[4]);
                cv.rect(sx - 3, att_top - 46, 1, 20, pal[5]);
                cv.ell(sx as f32, (att_top - 49) as f32, 3.0, 3.2, pal[5]);
                cv.thick(
                    sx as f32,
                    att_top as f32 - 40.0,
                    sx as f32 + s as f32 * 9.0,
                    att_top as f32 - 52.0,
                    3.0,
                    1.2,
                    pal[4],
                );
            }
        }
    } else {
        // the broken attic: a stump of wall with a jagged top and fallen blocks at its foot
        for x in x0 - 2..x1 + 2 {
            let jag = (vnoise(x as f32 * 0.25, 4.0, seed) * 20.0) as i32;
            for y in att_top - 20 + jag..att_top + 6 {
                if cv.get(x, y).is_none() {
                    let l = 0.5 + (rnd(x, y / 7, seed) - 0.5) * 0.2 - if (y - att_top) % 7 == 6 { 0.2 } else { 0.0 };
                    put(&mut cv, x, y, &pal, l);
                }
            }
        }
        for (dx, dy) in [(-30, 3), (10, 5), (42, 2)] {
            cv.rect(cx + dx, gy - 5 + dy - 6, 14, 6, pal[3]);
            cv.rect(cx + dx, gy - 5 + dy - 6, 14, 1, pal[5]);
        }
        let ivy = ramp6([64, 112, 66]);
        for k in 0..9 {
            lump(
                &mut cv,
                (x0 + 6 + k * 14) as f32,
                (att_top + 18 + (k % 3) * 10) as f32,
                6.0,
                4.0,
                &ivy,
                seed.wrapping_add(k as u32),
                0.2,
                0.0,
                0.3,
            );
        }
    }
    finish(cv, cx, gy)
}

/// An avenue of columns carrying an entablature, as lined the streets of a forum. `v % 3`: 0 stout Tuscan columns of
/// stone, 1 slender Corinthian columns of marble with a carved frieze, 2 the same ruined, with gaps and fallen drums.
pub fn colonnade(v: u32) -> Sprite {
    let m = v % 3;
    let seed = v * 19 + 6;
    let mut cv = Cv::new(220, 140);
    let pal = if m == 0 { tufa() } else { marble() };
    let gy = 130;
    let n = 6;
    let step = 30;
    let x0 = 25;
    let (h, w, order) = if m == 0 { (62, 12, 0) } else { (86, 10, 2) };
    let heights: [i32; 6] = if m == 2 { [h, h, 26, h, 0, 48] } else { [h; 6] };
    // a stylobate runs under the whole row, lit on top
    cv.rect(x0 - 12, gy - 3, step * (n - 1) + 24, 4, pal[3]);
    cv.rect(x0 - 12, gy - 3, step * (n - 1) + 24, 1, pal[5]);
    cv.rect(x0 - 12, gy + 1, step * (n - 1) + 24, 1, pal[1]);
    // the back wall of the portico in shade, set behind the columns, and the floor running back to it
    let (wl, wr) = (x0 - 6, x0 + step * (n - 1) + 6);
    cv.poly(
        &[
            (wl as f32, gy as f32 - 3.0),
            (wr as f32, gy as f32 - 3.0),
            (wr as f32 + 14.0, gy as f32 - 10.0),
            (wl as f32 + 14.0, gy as f32 - 10.0),
        ],
        pal[3],
    );
    ashlar(&mut cv, wl + 14, gy - h - 12, wr + 14, gy - 10, &pal, 14, 7, seed + 11, 0.3);
    if m != 2 {
        for k in 0..n - 1 {
            cv.rect(x0 + k * step + 8 + 14, gy - 48, 9, 30, [30, 26, 36]);
        }
    }
    // the entablature first: the columns stand in front of its end return
    for k in 0..n - 1 {
        let (a, b) = (k as usize, k as usize + 1);
        let full = heights[a] == h && heights[b] == h;
        if m == 2 && !full {
            continue;
        }
        let ex = x0 + k * step - 6;
        entablature(&mut cv, ex, ex + step + 12, gy - h - 20, &pal, m != 0, seed.wrapping_add(k as u32));
    }
    // the return of the entablature at the right-hand end, in shade, running back up and to the right
    if m != 2 || heights[n as usize - 1] == h {
        let ex = x0 + step * (n - 1) + 6;
        for px in 0..16 {
            for y in (gy - h - 20 - px / 2)..(gy - h - px / 2) {
                put(&mut cv, ex + px, y, &pal, 0.3 - ((y + px / 2 - (gy - h - 20)) as f32 / 20.0) * 0.04);
            }
        }
    }
    for k in 0..n {
        let hh = heights[k as usize];
        if hh == 0 {
            continue;
        }
        let x = x0 + k * step;
        if hh < h {
            // a broken shaft: a jagged stump over its base
            column_base(&mut cv, x, gy - 3, w, &pal);
            shaft(&mut cv, x, gy - hh, gy - 7, w, &pal, order != 0, seed.wrapping_add(k as u32));
            for xx in x - w / 2..x + w / 2 {
                let jag = (rnd(xx, 5, seed) * 4.0) as i32;
                cv.rect(xx, gy - hh - 1 + jag, 1, 3 - jag.min(2), pal[4]);
            }
        } else {
            column(&mut cv, x, gy - 3, h, w, &pal, order, seed.wrapping_add(k as u32));
        }
        // the shadow each column throws on the one behind it
        for y in gy - hh..gy - 3 {
            cv.set(x + w / 2 + 2, y, shade(cv.get(x + w / 2 + 2, y).unwrap_or(pal[1]), 0.8));
        }
    }
    if m == 2 {
        // fallen drums on the floor and ivy up one shaft
        for (dx, dy, ww) in
            [(x0 + 2 * step + 14, gy + 4, 14), (x0 + 4 * step - 18, gy + 5, 12), (x0 + 4 * step + 6, gy + 3, 11)]
        {
            cv.rect(dx, dy - 7, ww, 7, pal[3]);
            cv.rect(dx, dy - 7, ww, 2, pal[5]);
            cv.ell((dx + ww) as f32, (dy - 3) as f32, 1.6, 3.4, pal[2]);
        }
        let ivy = ramp6([64, 112, 66]);
        for k in 0..8 {
            lump(
                &mut cv,
                (x0 + 2) as f32 + (rnd(k, 1, seed) - 0.5) * 8.0,
                (gy - 12 - k * 7) as f32,
                4.0,
                3.4,
                &ivy,
                seed.wrapping_add(k as u32),
                0.2,
                0.0,
                0.3,
            );
        }
    }
    finish(cv, 100, gy)
}

/// One curved wall of an amphitheatre: tiers of arches round an ellipse, seen from outside and from the front. Bays
/// narrow and darken as the wall turns away on the right, and the top edge rises with it, which is what makes it read as
/// a round building. `cut` (a function of x) lowers the top where the wall has fallen.
pub(super) fn amphitheatre_wall(
    cv: &mut Cv,
    cx: f32,
    a: f32,
    gy: i32,
    tiers: i32,
    attic: bool,
    pal: &Pal,
    seed: u32,
    lift: f32,
    cut: &dyn Fn(i32) -> i32,
) {
    let tier_h = 38;
    let top = gy - tiers * tier_h - if attic { 34 } else { 0 };
    let dphi = 0.205f32;
    let phi0 = -1.25f32;
    for x in (cx - a * 1.0) as i32..(cx + a * 0.985) as i32 {
        let s = ((x as f32 + 0.5 - cx) / a).clamp(-0.999, 0.999);
        let phi = s.asin();
        let cs = phi.cos();
        // the wall is drawn flat here and bent into the oval afterwards (see `bend_oval`)
        let yoff = 0;
        let k = ((phi - phi0) / dphi).floor();
        let t = (phi - phi0) / dphi - k;
        // light across the curved face: facing the upper left it is bright, turned away it is dark
        let lit = 0.50 + facing(s * 0.95, 0.0, cs) * 0.40 + lift;
        let ytop_cut = cut(x);
        let wpx = (a * ((phi + dphi * 0.6).sin() - phi.sin()).abs()).max(2.0);
        for y in (top + yoff).max(ytop_cut)..gy {
            let ry = y - (top + yoff);
            let mut l = lit
                + (rnd(x / 3, y / 5, seed) - 0.5) * 0.08
                + (vnoise(x as f32 * 0.3, y as f32 * 0.3, seed) - 0.5) * 0.08;
            if ry % 6 == 5 {
                l -= 0.12;
            }
            if ((x as f32 * 0.9) as i32 + (ry / 6) * 5) % 13 == 0 {
                l -= 0.06;
            }
            put(cv, x, y, pal, l);
        }
        for tier in 0..tiers {
            let tb = gy - tier * tier_h; // the floor line of this tier, at the front
            // the pier between two bays reads as a half column: lighter, with a capital at its head
            let pier = !(0.17..=0.83).contains(&t);
            if pier {
                let edge = if t < 0.17 { t / 0.17 } else { (1.0 - t) / 0.17 };
                for y in tb - tier_h + 7..tb - 2 {
                    if y >= ytop_cut && y >= top + yoff {
                        put(cv, x, y, pal, lit + 0.10 + edge * 0.1 - if t > 0.83 { 0.08 } else { 0.0 });
                    }
                }
                for y in tb - tier_h + 5..tb - tier_h + 8 {
                    if y >= ytop_cut && y >= top + yoff {
                        put(cv, x, y, pal, lit + 0.22 - (y - (tb - tier_h + 5)) as f32 * 0.1);
                    }
                }
            } else {
                // the arch: a rectangle with a rounded head, dark inside and a lit lower lip
                let u = (t - 0.17) / 0.66;
                let rmax = (wpx * 0.5).min(11.0);
                let rise = (1.0 - (u * 2.0 - 1.0).powi(2)).max(0.0).sqrt() * rmax;
                let y_bot = tb - 3;
                let y_spring = y_bot - 21;
                let y_top = y_spring - rise as i32;
                for y in y_top.max(top + yoff + 6)..y_bot {
                    if y >= ytop_cut {
                        let deep = ((y - y_top) as f32 / 26.0).clamp(0.0, 1.0);
                        let c = mix([20, 16, 28], [64, 52, 58], deep * 0.55 * (1.0 - u * 0.4));
                        cv.set(x, y, if u > 0.92 { shade(pal[3], 0.62) } else { c });
                    }
                }
                if y_top > ytop_cut && y_top > top + yoff {
                    cv.set(x, y_top - 1, pal[1]);
                    cv.set(x, y_top - 2, pal[5]);
                }
                if y_bot >= ytop_cut {
                    cv.set(x, y_bot, pal[5]);
                }
            }
            // the cornice that divides the tiers, with the shadow it throws
            let yy = tb - tier_h + 1;
            if (tier > 0 || tiers > 1) && yy >= ytop_cut && yy >= top + yoff {
                {
                    cv.set(x, yy - 1, pal[5]);
                    cv.set(x, yy, pal[4]);
                    cv.set(x, yy + 1, pal[3]);
                    cv.set(x, yy + 2, pal[0]);
                    cv.set(x, yy + 3, pal[1]);
                }
            }
        }
        // the attic: a plain wall with small square windows, under a heavy cornice
        if attic {
            let ay0 = top + yoff;
            if t > 0.30 && t < 0.66 && ay0 + 20 >= ytop_cut {
                for y in ay0 + 11..ay0 + 21 {
                    cv.set(x, y, [24, 20, 32]);
                }
                cv.set(x, ay0 + 10, pal[5]);
            }
            if ay0 + 33 >= ytop_cut {
                cv.set(x, ay0 + 30, pal[4]);
                cv.set(x, ay0 + 31, pal[5]);
                cv.set(x, ay0 + 32, pal[0]);
                cv.set(x, ay0 + 33, pal[1]);
            }
            if ay0 >= ytop_cut {
                cv.set(x, ay0, pal[5]);
                cv.set(x, ay0 + 1, pal[4]);
                cv.set(x, ay0 + 2, pal[1]);
            }
        }
    }
}

/// Bend a front elevation of a round building into the oval it stands on. The near wall of an oval seen from the south
/// is lowest in the middle and rises towards both ends, so its base, its tiers and its rim all curve together: every
/// column of the picture is lifted by how far that point of the oval is from the viewer. (An oval is about 0.15 as deep
/// as it is wide here, as the ground's circles are ellipses.)
fn bend_oval(cv: &mut Cv, cx: f32, a: f32) {
    let src = cv.clone();
    cv.px.iter_mut().for_each(|p| *p = [0; 4]);
    let depth = a * 0.15;
    for x in 0..src.w {
        let s = ((x as f32 + 0.5 - cx) / a).clamp(-1.0, 1.0);
        let lift = ((1.0 - (1.0 - s * s).sqrt()) * depth).round() as i32;
        for y in 0..src.h {
            let p = src.px[(y * src.w + x) as usize];
            let ny = y - lift;
            if p[3] > 0 && ny >= 0 {
                cv.px[(ny * src.w + x) as usize] = p;
            }
        }
    }
}

/// The Colosseum, seen from the outside. `v % 3`: 0 three tiers of arches and an attic, whole; 1 the famous ruin, with
/// the outer wall gone at the right so that the lower inner ring shows behind it; 2 a smaller amphitheatre of two tiers,
/// as stood in a provincial town. Footing, steps, and the staircases of the ancient crowd at the foot.
pub fn arena(v: u32) -> Sprite {
    let m = v % 3;
    let seed = v * 37 + 5;
    let mut cv = Cv::new(380, 200);
    let pal = travertine();
    let (cx, a) = (190.0, 172.0);
    let gy = 184;
    match m {
        0 => amphitheatre_wall(&mut cv, cx, a, gy, 3, true, &pal, seed, 0.0, &|_| 0),
        1 => {
            // the inner ring, lower, in brick, shows behind the broken outer wall
            let inner = brick();
            amphitheatre_wall(&mut cv, cx - 16.0, a * 0.82, gy - 2, 2, false, &inner, seed + 7, -0.04, &|_| 0);
            let cut = |x: i32| -> i32 {
                if x < 258 {
                    0
                } else {
                    let t = (x - 258) as f32;
                    let step = ((t / 8.0).floor() * 8.0 * 0.95) as i32;
                    gy - 150 + step
                }
            };
            amphitheatre_wall(&mut cv, cx, a, gy, 3, true, &pal, seed, 0.0, &cut);
        }
        _ => amphitheatre_wall(&mut cv, cx, a * 0.84, gy, 2, true, &pal, seed + 3, 0.0, &|_| 0),
    }
    // a stepped footing under the whole front, lit on its upper lip
    let a = if m == 2 { a * 0.84 } else { a };
    for x in (cx - a) as i32..(cx + a * 0.985) as i32 {
        let s = ((x as f32 + 0.5 - cx) / a).clamp(-0.999, 0.999);
        let l = 0.52 + facing(s * 0.95, 0.0, (1.0 - s * s).max(0.0).sqrt()) * 0.4;
        cv.rect(x, gy - 3, 1, 5, pal[tone(l + 0.06, x, gy, 0.3)]);
        cv.set(x, gy - 3, pal[5]);
        cv.set(x, gy + 1, pal[0]);
    }
    bend_oval(&mut cv, cx, a);
    finish(cv, 190, gy + 2)
}

/// A Roman galley: a long, low hull with a bronze ram at the bow and a curving stern with a fan-shaped ornament, a bank
/// of oars, a square sail on a stout mast and cargo of amphorae stowed in the waist, with the inside of the hull
/// showing over the near gunwale.
pub fn galley(_v: u32) -> Sprite {
    let mut cv = Cv::new(200, 110);
    let wood = ramp6([132, 92, 62]);
    let tar = ramp6([66, 50, 48]);
    let cream = ramp6([232, 220, 190]);
    let red = ramp6([186, 60, 52]);
    let gold = ramp6([212, 170, 84]);
    // the far side of the hull, seen over the near rail: the inside planking and the benches
    cv.poly_with(&[(30.0, 56.0), (172.0, 50.0), (180.0, 60.0), (170.0, 66.0), (40.0, 70.0), (24.0, 64.0)], |x, y| {
        let l = 0.34 + (rnd(x / 4, y / 2, 3) - 0.5) * 0.1 - if y % 3 == 2 { 0.08 } else { 0.0 };
        wood[tone(l, x, y, 0.3)]
    });
    for k in 0..9 {
        let x = 42 + k * 14;
        cv.rect(x, 60, 8, 3, wood[3]);
        cv.rect(x, 60, 8, 1, wood[5]);
    }
    // amphorae stowed in the waist
    for k in 0..7 {
        let ax = 70 + k * 9;
        let h = 10 + (k % 2) * 3;
        cv.thick(ax as f32, 50.0 - h as f32 * 0.4, ax as f32 - 1.0, 62.0, 5.0, 4.0, [176, 96, 62]);
        cv.set(ax - 1, 50 - h / 3, [226, 160, 116]);
        cv.rect(ax - 1, 50 - h / 2 - 2, 3, 2, [140, 70, 52]);
    }
    // the near side of the hull: a long curve, lit planks over a tarred waterline
    let hull = [
        (10.0, 70.0),
        (26.0, 82.0),
        (60.0, 92.0),
        (110.0, 94.0),
        (150.0, 88.0),
        (176.0, 74.0),
        (182.0, 60.0),
        (168.0, 68.0),
        (110.0, 74.0),
        (50.0, 74.0),
        (26.0, 70.0),
    ];
    cv.poly_with(&hull, |x, y| {
        let t = (y as f32 - 70.0) / 24.0;
        let plank = (y / 3) % 2 == 0;
        let u = (x as f32 - 10.0) / 172.0;
        let mut l = 0.54 - t * 0.2 - u * 0.06 + (rnd(x / 6, y / 3, 5) - 0.5) * 0.08 + if plank { 0.04 } else { -0.04 };
        if y % 3 == 2 {
            l -= 0.1;
        }
        let pal = if t > 0.7 { &tar } else { &wood };
        pal[tone(l, x, y, 0.35)]
    });
    // a painted strake in red and cream just under the rail, as on every ship of the fleet
    for x in 30..170 {
        let y = 72 + ((x as f32 - 30.0) * 0.0) as i32;
        let c = if ((x - 30) / 6) % 2 == 0 { red[3] } else { cream[3] };
        cv.set(x, y + 1, c);
        cv.set(x, y + 2, shade(c, 0.8));
    }
    cv.rect(24, 70, 154, 2, gold[3]);
    cv.rect(24, 70, 154, 1, gold[5]);
    // the ram at the bow: a bronze beak at the waterline with three blades
    let g = bronze();
    cv.thick(12.0, 80.0, 0.0, 84.0, 4.0, 3.0, g[3]);
    cv.thick(12.0, 78.0, 1.0, 80.0, 1.6, 1.0, g[5]);
    cv.thick(12.0, 83.0, 2.0, 87.0, 1.6, 1.0, g[2]);
    // the stern: a post curling up and forward, ending in the fan of the aplustre
    cv.thick(178.0, 62.0, 188.0, 40.0, 4.0, 3.0, wood[3]);
    cv.thick(188.0, 40.0, 178.0, 26.0, 3.0, 2.0, wood[3]);
    for k in 0..6 {
        let a = -2.0 + k as f32 * 0.42;
        cv.thick(
            178.0,
            26.0,
            178.0 + a.cos() * 10.0,
            26.0 - a.sin() * 8.0 - 2.0,
            2.0,
            1.4,
            if k % 2 == 0 { gold[4] } else { red[3] },
        );
    }
    // the bank of oars: blades in the water, loops on the rail
    for k in 0..9 {
        let x = 44 + k * 14;
        cv.thick(x as f32, 71.0, x as f32 - 12.0, 98.0, 1.8, 1.4, wood[2]);
        cv.line(x, 71, x - 12, 98, wood[4]);
        cv.rect(x - 15, 97, 6, 2, wood[3]);
        cv.set(x, 70, tar[2]);
    }
    // the mast and its yard, with a square sail furled loosely on it, stays to bow and stern
    cv.thick(96.0, 14.0, 96.0, 70.0, 3.6, 3.0, wood[2]);
    cv.line(95, 14, 95, 70, wood[4]);
    cv.rect(66, 18, 62, 3, wood[1]);
    cv.rect(66, 18, 62, 1, wood[4]);
    for y in 21..44 {
        let sag = ((y - 21) as f32 / 23.0 * PI).sin() * 3.0;
        for x in 68..126 {
            let sx = x as f32 + sag * ((x as f32 - 97.0) / 29.0);
            let stripe = ((x - 68) / 8) % 2 == 0;
            let u = (x - 68) as f32 / 58.0;
            let mut l =
                0.52 - u * 0.14 + if stripe { 0.04 } else { -0.03 } - ((y - 21) as f32 / 23.0 - 0.5).abs() * 0.06;
            if (x - 68) % 8 == 7 {
                l -= 0.1;
            }
            let pal = if stripe { &cream } else { &red };
            put(&mut cv, sx as i32, y, pal, l);
        }
    }
    cv.line(96, 14, 22, 72, tar[2]);
    cv.line(96, 14, 172, 62, tar[2]);
    cv.rect(94, 10, 5, 5, gold[3]);
    finish(cv, 96, 82)
}
