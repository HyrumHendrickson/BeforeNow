//! The sky over a room: clouds, mist and the northern lights.

use super::*;

/// Banks of mist sliding slowly across the room.
pub(super) fn mist(t: f32, seed: u32) {
    for i in 0..9 {
        let h = |k: i32| rnd(i, k, seed);
        let w = 200.0 + h(1) * 220.0;
        let x = (t * (4.0 + h(2) * 5.0) + h(3) * (AW as f32 + w)).rem_euclid(AW as f32 + w) - w;
        let y = 60.0 + h(4) * 420.0 + (t * 0.2 + h(5) * 6.0).sin() * 8.0;
        for k in 0..4 {
            let a = 0.07 - k as f32 * 0.014;
            dot(
                x + k as f32 * 14.0,
                y + k as f32 * 3.0,
                w - k as f32 * 28.0,
                22.0 - k as f32 * 4.0,
                rgba(236, 244, 250, a),
            );
        }
    }
}

/// How tall the sky of the northern-lights room is, in art pixels (the ridge that closes it stands at the bottom), and
/// how tall it stays over the pass where the north road leaves.
pub const SKY: f32 = 76.0;

pub(super) const PASS_SKY: f32 = 40.0;

/// The northern lights over the horizon: a strip of night sky along the top of the room, stars, the dark line of a far
/// ridge, and three soft curtains of light rising from behind it. Each curtain is a ribbon of vertical rays drawn as one
/// smooth gradient mesh (no blocks): it brightens quickly from the horizon, is greenest low down, turns teal and then
/// violet, and fades to nothing at its top, its ends and wherever a ray is dim. The ribbons fold slowly and sway.
/// A pass through the ridge is left where the room's north exit is (`gap`, the exit's span along the edge).
pub(super) fn aurora(t: f32, gap: (f32, f32)) {
    let w = AW as f32;
    // the skyline: the ridge stands at the bottom of the sky and sinks into a valley where the north road leaves
    let skyline = |x: f32| -> f32 {
        let to_pass = if x < gap.0 {
            gap.0 - x
        } else if x > gap.1 {
            x - gap.1
        } else {
            0.0
        };
        let k = (to_pass / 90.0).clamp(0.0, 1.0);
        PASS_SKY + (SKY - PASS_SKY) * k * k * (3.0 - 2.0 * k)
    };
    let in_pass = |x: f32| x >= gap.0 && x < gap.1;
    let vert = |x: f32, y: f32, c: Color| Vertex::new(x * 2.0, y * 2.0, 0.0, 0.0, 0.0, c);
    let col = |c: (u8, u8, u8), a: f32| Color::from_rgba(c.0, c.1, c.2, (a.clamp(0.0, 1.0) * 255.0) as u8);
    // the sky: one smooth gradient, deep blue overhead and paler at the horizon, faded out over the pass
    {
        let step = 8.0;
        let (mut vs, mut ix) = (Vec::new(), Vec::new());
        let mut x = 0.0;
        while x <= w + step {
            let d = skyline(x.min(w));
            let a = if in_pass(x.min(w)) { 0.0 } else { 0.97 };
            let top = col(mix_rgb([5, 9, 28], [8, 14, 40], 0.5), 0.97);
            let hor = col((52, 92, 118), a);
            let n = vs.len() as u16;
            vs.push(vert(x, 0.0, top));
            vs.push(vert(x, d, hor));
            if n >= 2 {
                ix.extend_from_slice(&[n - 2, n - 1, n, n - 1, n + 1, n]);
            }
            x += step;
        }
        draw_mesh(&Mesh { vertices: vs, indices: ix, texture: None });
    }
    for i in 0..90 {
        let (x, y) = (rnd(i, 1, 77) * w, rnd(i, 2, 77) * (SKY - 30.0));
        let tw = 0.45 + 0.4 * (t * (0.8 + rnd(i, 3, 77) * 1.6) + i as f32).sin();
        dot(x, y, 1.0, 1.0, rgba(236, 240, 255, tw));
    }
    // the curtains rise from the ridge: each is a grid of vertices, columns along the ridge and rows up the rays
    const ROWS: usize = 12;
    for (k, (lift, speed, strength)) in
        [(0.0f32, 1.0f32, 1.0f32), (7.0, 0.7, 0.8), (14.0, 1.3, 0.55)].iter().enumerate()
    {
        let kf = k as f32;
        let step = 3.0;
        let mut grid: Vec<Vec<Vertex>> = Vec::new();
        let mut x = 0.0;
        while x <= w {
            let fold =
                (x * 0.011 + t * 0.13 * speed + kf * 2.3).sin() * 6.0 + (x * 0.027 - t * 0.17 * speed).sin() * 3.0;
            let sway = (x * 0.015 + t * 0.2 * speed + kf).sin() * 3.0;
            let base = skyline(x) - 5.0 + lift * 0.3 + fold;
            let len = (skyline(x) * 0.85 + 12.0 * (x * 0.019 + t * 0.09 + kf).sin() + 6.0 * kf).max(10.0);
            let ray = 0.6 + 0.4 * (x * 0.29 + (x * 0.043 + t * 0.35).sin() * 3.0 + kf).sin();
            let swell = 0.6 + 0.4 * (t * 0.22 + x * 0.008 + kf * 1.9).sin();
            // the curtain thins to nothing towards its ends and over the pass, where there is little sky to hold it
            let edge = ((x / 60.0).min((w - x) / 60.0)).clamp(0.0, 1.0);
            let open = if in_pass(x) { 0.0 } else { 1.0 };
            let amp = 1.15 * strength * (0.4 + 0.6 * ray) * swell * edge * open;
            let mut column = Vec::with_capacity(ROWS + 1);
            for r in 0..=ROWS {
                let s = r as f32 / ROWS as f32;
                // quick rise from the horizon, long fade upwards
                let prof = (s / 0.1).min(1.0) * (1.0 - s).powf(1.1);
                let m = ((s - 0.1) / 0.7).clamp(0.0, 1.0);
                let c = (
                    (96.0 + (150.0 - 96.0) * m * m) as u8,
                    (236.0 + (110.0 - 236.0) * m) as u8,
                    (150.0 + (232.0 - 150.0) * m) as u8,
                );
                column.push(vert(x + sway * s, base - len * s, col(c, amp * prof)));
            }
            grid.push(column);
            x += step;
        }
        // macroquad batches at most 5000 indices per mesh, so the ribbon is drawn in runs of columns that share an edge
        for run in grid.windows(2).collect::<Vec<_>>().chunks(40) {
            let (mut vs, mut ix) = (Vec::new(), Vec::new());
            for (c, pair) in run.iter().enumerate() {
                if c == 0 {
                    vs.extend_from_slice(&pair[0]);
                }
                vs.extend_from_slice(&pair[1]);
                let n = ROWS as u16 + 1;
                for r in 0..ROWS as u16 {
                    let a = c as u16 * n + r;
                    ix.extend_from_slice(&[a, a + 1, a + n, a + 1, a + n + 1, a + n]);
                }
            }
            draw_mesh(&Mesh { vertices: vs, indices: ix, texture: None });
        }
    }
    // The horizon. Two ranges of hills stand in the distance, the far one pale and blue, the near one darker with a
    // fringe of spruce, and both rise and fall so that no straight line crosses the room. Below them the meadow is
    // veiled by a cold haze that fades out over some sixty pixels and takes a little of the lights' green, so the
    // sky, the hills and the grass meet softly. Over the pass there are no hills and the haze thins out.
    let hills = |x: f32, k: f32| -> f32 {
        // height of a range above the skyline at x (art pixels), k picks the range
        let a = (x * 0.0061 + k * 2.1).sin() * 5.0 + (x * 0.0147 + k * 0.7).sin() * 3.5 + (x * 0.041 + k).sin() * 1.4;
        (if k < 1.0 { 15.0 } else { 6.0 }) + a
    };
    let ranges: [(f32, (u8, u8, u8), f32); 2] = [(0.0, (30, 56, 84), 0.92), (1.0, (11, 20, 36), 0.97)];
    for (k, rgb, alpha) in ranges {
        let step = 6.0;
        let (mut vs, mut ix) = (Vec::new(), Vec::new());
        let mut x = 0.0;
        while x <= w + step {
            let xx = x.min(w);
            let d = skyline(xx);
            let open: f32 = if in_pass(xx) { 0.0 } else { 1.0 };
            let top = d - hills(xx, k) * open;
            let n = vs.len() as u16;
            // the range is lit faintly on its upper edge by the sky and darkens towards its foot
            vs.push(vert(x, top, col(mix_rgb([rgb.0, rgb.1, rgb.2], [90, 150, 150], 0.18 * (1.0 - k)), alpha * open)));
            vs.push(vert(x, d + 2.0, col(rgb, alpha * open)));
            if n >= 2 {
                ix.extend_from_slice(&[n - 2, n - 1, n, n - 1, n + 1, n]);
            }
            x += step;
        }
        draw_mesh(&Mesh { vertices: vs, indices: ix, texture: None });
    }
    // spruce along the near range
    let mut x = 0.0;
    while x < w {
        if !in_pass(x) {
            let top = skyline(x) - hills(x, 1.0);
            let u = (x / 5.0 + rnd((x / 5.0) as i32, 5, 91) * 0.6).fract();
            let tooth = 1.0 - (u - 0.5).abs() * 2.0;
            let h = 2.0 + 4.0 * rnd((x / 15.0) as i32, 6, 91) + 5.0 * tooth;
            dot(x, top - h, 3.0, h + 2.0, rgba(11, 20, 36, 0.97));
        }
        x += 3.0;
    }
    // the haze over the meadow
    {
        let glow = 0.55 + 0.45 * (t * 0.22).sin();
        let step = 8.0;
        let (mut vs, mut ix) = (Vec::new(), Vec::new());
        let mut x = 0.0;
        while x <= w + step {
            let xx = x.min(w);
            let d = skyline(xx);
            let k = if in_pass(xx) { 0.35 } else { 1.0 };
            let n = vs.len() as u16;
            vs.push(vert(x, d, col((11, 20, 36), 0.97 * k)));
            vs.push(vert(x, d + 10.0, col((14, 30, 46), 0.70 * k)));
            vs.push(vert(x, d + 26.0, col((22, 52, 66), 0.34 * k)));
            vs.push(vert(x, d + 44.0, col((40, 96, 96), 0.12 * k * glow)));
            vs.push(vert(x, d + 64.0, col((40, 96, 96), 0.0)));
            if n >= 5 {
                for r in 0..4u16 {
                    let a = n - 5 + r;
                    ix.extend_from_slice(&[a, a + 1, a + 5, a + 1, a + 6, a + 5]);
                }
            }
            x += step;
        }
        draw_mesh(&Mesh { vertices: vs, indices: ix, texture: None });
    }
}

pub(super) fn mix_rgb(a: [u8; 3], b: [u8; 3], k: f32) -> (u8, u8, u8) {
    let m = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * k) as u8;
    (m(0), m(1), m(2))
}

/// Cloud shadows sliding slowly across the ground: stacked ellipses make soft edges.
pub(super) fn clouds(t: f32, seed: u32) {
    // faint, wide shadows that drift slowly; they must never read as the whole screen flashing
    for i in 0..3 {
        let h = |k: i32| rnd(i, k, seed ^ 0x51);
        let w = 200.0 + h(1) * 160.0;
        let span = AW as f32 + w * 2.0;
        let x = (t * (2.5 + h(2) * 2.0) + h(3) * span).rem_euclid(span) - w;
        let y = 90.0 + h(4) * 360.0;
        for j in 0..10 {
            let k = 1.0 - j as f32 * 0.09;
            draw_ellipse(x * 2.0, y * 2.0, w * k, w * 0.3 * k, 0.0, Color::new(0.02, 0.05, 0.12, 0.0075));
            draw_ellipse(
                (x + w * 0.5) * 2.0,
                (y + 14.0) * 2.0,
                w * 0.7 * k,
                w * 0.22 * k,
                0.0,
                Color::new(0.02, 0.05, 0.12, 0.006),
            );
        }
    }
}
