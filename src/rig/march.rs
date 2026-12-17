//! Ray-marching the posed parts into a pixel canvas.

use super::*;

/// Distance to a tapered capsule (after Inigo Quilez).
pub(super) fn round_cone(p: Vec3, a: Vec3, b: Vec3, r1: f32, r2: f32) -> f32 {
    let ba = b - a;
    let l2 = ba.dot(ba);
    if l2 < 1e-8 {
        return (p - a).length() - r1.max(r2);
    }
    let rr = r1 - r2;
    let a2 = l2 - rr * rr;
    let il2 = 1.0 / l2;
    let pa = p - a;
    let y = pa.dot(ba);
    let z = y - l2;
    let q = pa * l2 - ba * y;
    let x2 = q.dot(q);
    let y2 = y * y * l2;
    let z2 = z * z * l2;
    let k = rr.signum() * rr * rr * x2;
    if z.signum() * a2 * z2 > k {
        (x2 + z2).sqrt() * il2 - r2
    } else if y.signum() * a2 * y2 < k {
        (x2 + y2).sqrt() * il2 - r1
    } else {
        ((x2 * a2 * il2).sqrt() + y * rr) * il2 - r1
    }
}

pub(super) const MAX_STEPS: usize = 40;

pub(super) const HIT: f32 = 0.08;

/// Where the camera puts a model point, in canvas pixels (y down) relative to the hero's feet.
pub fn project(p: Vec3, scale: f32) -> Vec2 {
    let (s, c) = PITCH.sin_cos();
    vec2(p.x * scale, -(p.y * c - p.z * s) * scale)
}

pub(super) struct Compiled {
    prim: usize,
    centre: Vec3,
    radius: f32,
    rt: Mat3,
    origin: Vec3,
}

/// Render `prims` in `pose` into a canvas of `w` x `h` pixels with the hero's feet at pixel
/// (`ox`, `oy`). `yaw` turns the hero about the vertical axis; `scale` is pixels per model unit.
#[allow(clippy::too_many_arguments)]
pub fn render(prims: &[Prim], pose: &Pose, yaw: f32, scale: f32, w: i32, h: i32, ox: f32, oy: f32) -> Canvas {
    let skel = skeleton(pose, yaw);
    let (sp, cp) = PITCH.sin_cos();
    // Camera axes in model space: screen right, screen up and the direction towards the viewer.
    let ex = vec3(1.0, 0.0, 0.0);
    let ey = vec3(0.0, cp, -sp);
    let ew = vec3(0.0, sp, cp);

    let compiled: Vec<Compiled> = prims
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let xf = skel[p.bone as usize];
            let (c, r) = p.bounds();
            Compiled { prim: i, centre: xf.point(c), radius: r + 0.5, rt: xf.r.transpose(), origin: xf.t }
        })
        .collect();

    let n = (w * h) as usize;
    let mut depth = vec![f32::NEG_INFINITY; n];
    let mut hit_prim = vec![u32::MAX; n];

    let (mut bx0, mut by0, mut bx1, mut by1) = (w, h, -1, -1);
    for cp_ in &compiled {
        let prim = &prims[cp_.prim];
        let c2 = vec2(cp_.centre.dot(ex), cp_.centre.dot(ey));
        let cd = cp_.centre.dot(ew);
        let rad_px = cp_.radius * scale;
        let x0 = ((ox + c2.x * scale - rad_px).floor() as i32).max(0);
        let x1 = ((ox + c2.x * scale + rad_px).ceil() as i32).min(w - 1);
        let y0 = ((oy - c2.y * scale - rad_px).floor() as i32).max(0);
        let y1 = ((oy - c2.y * scale + rad_px).ceil() as i32).min(h - 1);
        if x0 <= x1 && y0 <= y1 {
            bx0 = bx0.min(x0);
            by0 = by0.min(y0);
            bx1 = bx1.max(x1);
            by1 = by1.max(y1);
        }
        for py in y0..=y1 {
            for px in x0..=x1 {
                let sx = (px as f32 + 0.5 - ox) / scale;
                let su = (oy - (py as f32 + 0.5)) / scale;
                let d2 = (sx - c2.x).powi(2) + (su - c2.y).powi(2);
                let r2 = cp_.radius * cp_.radius;
                if d2 >= r2 {
                    continue;
                }
                let half = (r2 - d2).sqrt();
                let start_depth = cd + half;
                let idx = (py * w + px) as usize;
                if start_depth < depth[idx] {
                    continue;
                }
                let start = ex * sx + ey * su + ew * start_depth;
                let mut s = 0.0f32;
                let max_s = 2.0 * half;
                let mut found = false;
                for _ in 0..MAX_STEPS {
                    let pw = start - ew * s;
                    let d = prim.dist(cp_.rt * (pw - cp_.origin));
                    if d < HIT {
                        found = true;
                        break;
                    }
                    s += d * 0.9;
                    if s > max_s {
                        break;
                    }
                }
                if found {
                    let dep = start_depth - s;
                    if dep > depth[idx] {
                        depth[idx] = dep;
                        hit_prim[idx] = cp_.prim as u32;
                    }
                }
            }
        }
    }

    // Flat 2D shading: no lighting at all. Every region of one material is a flat colour with a lit
    // upper-left rim and a shadowed lower-right rim, the way pixel artists bevel flat shapes. Wide
    // regions get a two-pixel shadow; shiny materials get a glint in the lit corner.
    let mut canvas = Canvas::sized(w, h);
    let region = |x: i32, y: i32| -> Option<(u8, Part)> {
        if x < 0 || y < 0 || x >= w || y >= h {
            return None;
        }
        let pi = hit_prim[(y * w + x) as usize];
        if pi == u32::MAX {
            return None;
        }
        let pr = &prims[pi as usize];
        Some((pr.bone.group(), pr.part))
    };
    for py in by0..=by1 {
        for px in bx0..=bx1 {
            let pi = hit_prim[(py * w + px) as usize];
            if pi == u32::MAX {
                continue;
            }
            let prim = &prims[pi as usize];
            let me = region(px, py);
            let tone = match prim.flat {
                Some(t) => t,
                None => {
                    let out = |dx: i32, dy: i32| region(px + dx, py + dy) != me;
                    let lit = out(-1, 0) || out(0, -1);
                    let dark = out(1, 0) || out(0, 1) || out(2, 0) || out(0, 2);
                    let corner = out(-1, 0) && out(0, -1);
                    let shiny = matches!(prim.part, Part::Metal | Part::Gold | Part::Bone);
                    if lit && !dark {
                        if shiny && corner { 3 } else { 2 }
                    } else if dark && !lit {
                        0
                    } else {
                        1
                    }
                }
            };
            canvas.put(px, py, prim.part, tone);
        }
    }

    // Clean up lone pixels so each tone forms solid clusters.
    let mut fixes = Vec::new();
    for py in by0..=by1 {
        for px in bx0..=bx1 {
            let Some(me) = canvas.get(px, py) else { continue };
            if prims[hit_prim[(py * w + px) as usize] as usize].flat.is_some() {
                continue;
            }
            let mut tones = [0u8; 4];
            let mut same = 0;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if let Some(n) = canvas.get(px + dx, py + dy) {
                    if n.part == me.part {
                        tones[n.tone as usize] += 1;
                        same += 1;
                    }
                }
            }
            if same >= 3 && tones[me.tone as usize] == 0 {
                if let Some(best) = (0..4).find(|&t| tones[t] >= 3) {
                    fixes.push((px, py, me.part, best as u8));
                }
            }
        }
    }
    for (x, y, part, tone) in fixes {
        canvas.put(x, y, part, tone);
    }

    // Dark lines where one part passes in front of another.
    let mut lines = Vec::new();
    for py in by0..=by1 {
        for px in bx0..=bx1 {
            let idx = (py * w + px) as usize;
            let pi = hit_prim[idx];
            if pi == u32::MAX {
                continue;
            }
            let me = &prims[pi as usize];
            if matches!(me.part, Part::Eye | Part::White) {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (px + dx, py + dy);
                if nx < 0 || ny < 0 || nx >= w || ny >= h {
                    continue;
                }
                let ni = (ny * w + nx) as usize;
                let np = hit_prim[ni];
                if np == u32::MAX {
                    continue;
                }
                let other = &prims[np as usize];
                let differs = other.bone.group() != me.bone.group() || other.part != me.part;
                if differs && depth[ni] > depth[idx] + 1.8 {
                    lines.push((px, py, me.part));
                    break;
                }
            }
        }
    }
    for (x, y, part) in lines {
        if let Some(mut px) = canvas.get(x, y) {
            px.src = part;
            px.part = Part::Outline;
            px.tone = 0;
            canvas.put_px(x, y, px);
        }
    }
    canvas.outline_in(bx0 - 1, by0 - 1, bx1 + 1, by1 + 1);
    canvas
}
