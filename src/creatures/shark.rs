//! The grey reef shark of the shallows (the trial at Shell Beach): a tall fin, painted in three poses (swimming,
//! biting as it lunges, and floating belly up), drawn half under the water. Its hunting is the bears' and wolves'.

use super::*;
use crate::paint::{lump, ramp6};

/// The canvas of a shark picture, and the swim line where the water's surface cuts across it.
const SW: i32 = 64;
const SH: i32 = 32;
const SURFACE: i32 = 17;

/// The three pictures: swimming, biting (`Rear`, the lunge every hunter makes) and dead.
pub(super) const POSES: [Pose; 3] = [Pose::Walk(0), Pose::Rear, Pose::Dead];

/// The picture a shark shows in `pose`.
pub(super) fn baked(pose: Pose) -> Pose {
    match pose {
        Pose::Rear | Pose::Dead => pose,
        _ => Pose::Walk(0),
    }
}

/// One shark picture, facing right.
pub(super) fn picture(pose: Pose) -> Cv {
    let mut cv = Cv::new(SW, SH);
    let hide = ramp6([104, 124, 146]);
    let belly = ramp6([226, 232, 232]);
    let dark = ramp6([54, 66, 88]);
    let (cx, cy) = (30.0f32, 19.0f32);
    let flip = pose == Pose::Dead;
    let sy = if flip { -1.0 } else { 1.0 };
    let y = |v: f32| cy + (v - cy) * sy;
    // the tail: a tall fork, the upper lobe longer
    cv.thick(cx - 22.0, y(cy), cx - 30.0, y(cy - 10.0), 3.6, 1.0, hide[2]);
    cv.thick(cx - 22.0, y(cy), cx - 28.0, y(cy + 6.0), 3.0, 0.8, hide[1]);
    // the body, light below and dark above
    lump(&mut cv, cx - 4.0, y(cy), 22.0, 6.4, &hide, 5, 0.04, 0.0, 0.12);
    cv.ell(cx - 2.0, y(cy + 3.2), 17.0, 2.2, belly[3]);
    lump(&mut cv, cx + 14.0, y(cy + 0.5), 8.0, 4.2, &hide, 9, 0.04, 0.05, 0.1);
    // the tall dorsal fin, the small second one and the pectoral fin
    cv.poly(&[(cx - 6.0, y(cy - 5.0)), (cx - 1.0, y(cy - 16.0)), (cx + 5.0, y(cy - 5.0))], dark[3]);
    cv.poly(&[(cx - 4.0, y(cy - 5.0)), (cx - 1.0, y(cy - 13.0)), (cx + 1.0, y(cy - 5.0))], hide[3]);
    cv.poly(&[(cx - 14.0, y(cy - 5.0)), (cx - 12.0, y(cy - 9.0)), (cx - 9.0, y(cy - 5.0))], dark[3]);
    cv.poly(&[(cx + 4.0, y(cy + 4.0)), (cx - 2.0, y(cy + 11.0)), (cx + 1.0, y(cy + 4.0))], hide[1]);
    // the head: eye, gill slits, nostril, and a mouth that opens to bite
    cv.rect(cx as i32 + 16, y(cy - 2.0) as i32, 2, 2, [14, 12, 16]);
    if flip {
        cv.set((cx + 16.0) as i32, y(cy - 1.5) as i32, [20, 16, 18]);
        cv.set((cx + 18.0) as i32, y(cy - 1.5) as i32, [20, 16, 18]);
    }
    for k in 0..3 {
        let gx = (cx + 8.0 - k as f32 * 2.0) as i32;
        cv.line(gx, y(cy - 2.0) as i32, gx, y(cy + 2.0) as i32, dark[1]);
    }
    if pose == Pose::Rear {
        cv.poly(&[(cx + 14.0, y(cy + 2.0)), (cx + 26.0, y(cy + 3.0)), (cx + 20.0, y(cy + 9.0))], [150, 30, 40]);
        for k in 0..4 {
            cv.set((cx + 16.0 + k as f32 * 2.5) as i32, y(cy + 2.5) as i32, [250, 246, 232]);
        }
    } else {
        cv.thick(cx + 14.0, y(cy + 2.2), cx + 23.0, y(cy + 2.8), 0.9, 0.7, dark[0]);
    }
    cv.outline(0.7);
    cv
}

/// Draw a shark: its picture, then the water over its lower half, with a ring of foam where the surface cuts it.
pub(super) fn draw(tex: &Texture2D, c: &Critter) {
    let (w, h) = (tex.width(), tex.height());
    let t = c.clock;
    let bob = if c.dead() { (t * 2.0).sin() } else { 0.0 };
    let x = (c.pos.x.round() - w / 2.0) * 2.0;
    let y = (c.pos.y.round() - SURFACE as f32 - 1.0 + bob) * 2.0;
    draw_texture_ex(
        tex,
        x,
        y,
        c.life.tint(),
        DrawTextureParams { dest_size: Some(vec2(w, h) * 2.0), flip_x: c.dir < 0.0, ..Default::default() },
    );
    // the water over the submerged part
    let sy = y + (SURFACE as f32 + 2.0) * 2.0;
    let k = if c.dead() { 0.35 } else { 0.6 };
    crate::gfx::rect(
        x + 6.0,
        sy,
        w * 2.0 - 12.0,
        12.0 + (t * 3.0 + c.pos.x).sin() * 2.0,
        Color::new(0.2, 0.62, 0.7, k),
    );
    crate::gfx::rect(x + 4.0, sy - 2.0, w * 2.0 - 8.0, 3.0, Color::new(0.9, 0.98, 0.98, 0.7));
    c.life.draw(vec2(c.pos.x * 2.0, sy - 8.0), vec2(c.pos.x * 2.0, y - 4.0), 30.0, false);
}
