use super::*;

/// The stucco colours of a southern gateway's tiers.
const STUCCO: [Rgb; 4] = [[212, 84, 60], [238, 200, 84], [70, 122, 176], [238, 230, 216]];

/// One tier of a southern gateway: a leaning wall of coloured stucco with a row of pilasters and dark niches, each with
/// a pale figure, and a white cornice.
fn tier(s: &mut Sc, hw: f32, d: (f32, f32), z: (f32, f32), c: Rgb, seed: u32) {
    let pal = ramp6(c);
    s.frustum((hw, hw - 2.0), d, z, &pal, Skin::Plaster, seed);
    let n = (hw / 7.0) as i32;
    for i in -n..=n {
        let x = i as f32 * 7.0 + 3.5;
        if x.abs() > hw - 4.0 {
            continue;
        }
        let (px, py) = s.p(x, d.0, (z.0 + z.1) * 0.5 - 1.0);
        let (px, py) = (px as i32, py as i32);
        s.cv.rect(px - 2, py - 4, 4, 7, pal[1]);
        s.cv.rect(px - 1, py - 3, 2, 5, [40, 28, 32]);
        s.cv.set(px - 1, py - 1, [236, 226, 206]);
        s.cv.set(px - 2, py - 4, pal[5]);
    }
    s.block((-hw - 2.0, hw + 2.0), (d.0 - 2.0, d.1 + 1.0), (z.1 - 2.0, z.1 + 1.0), &marble(), Skin::Polished, seed + 1);
}

/// A curved northern tower: a profile that bulges and then draws in, ribbed with horizontal courses and two vertical
/// bands, lit on the left, crowned by a ribbed disc and a gilded pot.
fn shikhara(cv: &mut Cv, cx: f32, base_y: f32, h: f32, w0: f32, pal: &Pal, seed: u32) {
    for i in 0..h as i32 {
        let t = i as f32 / h;
        let w = w0 * (1.0 - t.powf(1.7)) * (1.0 + 0.1 * (t * PI).sin()) + 1.5 * (1.0 - t);
        let y = base_y - i as f32;
        for px in (cx - w).floor() as i32..=(cx + w).ceil() as i32 {
            let u = ((px as f32 + 0.5 - cx) / w.max(0.5)).clamp(-1.0, 1.0);
            let nz = (1.0 - u * u).max(0.0).sqrt();
            let mut l = 0.42 + facing(u * 0.95, -0.2, nz) * 0.44;
            if i % 5 == 0 {
                l -= 0.1;
            }
            if (u.abs() - 0.52).abs() < 0.07 {
                l -= 0.13;
            }
            l += (vnoise(px as f32 * 0.5, y * 0.4, seed) - 0.5) * 0.06;
            cv.set(px, y as i32, pal[tone(l, px, y as i32, 0.35)]);
        }
    }
    let top = base_y - h;
    let disc = ramp6([208, 164, 120]);
    lump(cv, cx, top + 1.0, w0 * 0.34, 3.0, &disc, seed, 0.04, 0.04, 0.0);
    finial(cv, cx as i32, top as i32 - 3);
}

/// A southern temple gateway. `v % 3`: 0 a great gopura of seven tiers in blue, red and yellow stucco on a granite base,
/// with a barrel roof and seven gold finials; 1 a smaller gateway of four tiers in white and ochre; 2 a gateway of five
/// tiers in brown stone with red bands. The door is in the middle of the granite base.
pub fn gopura(v: u32) -> Sprite {
    let seed = v * 27 + 6;
    let (gr, t, gd) = (granite(), teak(), gold());
    let mat = [176, 60, 56];
    let mut s = Sc::new(260, 280, 116, 264);
    let (hw0, n, th) = match v % 3 {
        0 => (60.0f32, 7, 15.0f32),
        1 => (46.0, 4, 14.0),
        _ => (52.0, 5, 15.0),
    };
    s.block((-hw0 - 4.0, hw0 + 4.0), (0.0, 36.0), (0.0, 28.0), &gr, Skin::Ashlar(14.0, 5.0), seed);
    s.door(0.0, 0.0, 0.0, 22.0, 31.0, &gr, &t, mat);
    s.front(-hw0 - 4.0, hw0 + 4.0, 22.0, 28.0, 0.0, &marble(), Skin::Polished, 0.55, seed + 1);
    let mut z = 28.0;
    for k in 0..n {
        let hw = hw0 - 2.0 - k as f32 * (hw0 - 16.0) / n as f32;
        let c = match v % 3 {
            0 => STUCCO[k % 4],
            1 => [[238, 232, 218], [226, 184, 112]][k % 2],
            _ => [[170, 134, 104], [186, 70, 56]][k % 2],
        };
        tier(&mut s, hw, (3.0 + k as f32, 33.0 - k as f32), (z, z + th), c, seed + 10 + k as u32);
        z += th;
    }
    let hw = hw0 - 2.0 - n as f32 * (hw0 - 16.0) / n as f32 + 2.0;
    let roof = ramp6(match v % 3 {
        0 => [70, 122, 176],
        1 => [200, 150, 96],
        _ => [150, 80, 60],
    });
    s.gable_x((-hw, hw), (2.0 + n as f32, 34.0 - n as f32), z, 12.0, 3.0, 2.0, &roof, &marble(), seed + 40);
    for i in 0..(n as i32).min(7) {
        let x = -hw + 2.0 + i as f32 * (2.0 * hw - 4.0) / (n as f32 - 1.0).max(1.0);
        let (cx, cy) = s.p(x, 18.0, z + 12.0);
        lump(&mut s.cv, cx, cy - 3.0, 2.6, 3.2, &gd, seed + 50 + i as u32, 0.03, 0.1, 0.0);
        s.cv.rect(cx as i32, cy as i32 - 8, 1, 3, gd[5]);
    }
    s.finish()
}

/// A sanctum with a tower, enterable. `v % 3`: 0 a southern vimana, a stepped pyramid of tiers under a round cap and a
/// gold pot; 1 a northern temple under a curved spire with a ribbed disc and two small spires on the porch; 2 a small
/// shrine under a pile of three tiled roofs. The door is in the middle of the porch.
pub fn vimana(v: u32) -> Sprite {
    let seed = v * 33 + 7;
    let (b, r, gr, t, gd) = (buff(), red(), granite(), teak(), gold());
    let mat = [176, 60, 56];
    let mut s = Sc::new(220, 250, 96, 232);
    match v % 3 {
        0 => {
            s.block((-26.0, 26.0), (10.0, 38.0), (0.0, 44.0), &b, Skin::Ashlar(10.0, 4.0), seed);
            s.block((-34.0, 34.0), (0.0, 18.0), (0.0, 28.0), &b, Skin::Ashlar(10.0, 4.0), seed + 1);
            s.door(0.0, 0.0, 0.0, 17.0, 26.0, &b, &t, mat);
            for x in [-30.0, 30.0] {
                s.column(x, -1.0, 0.0, 28.0, 5, &gr, 0, seed);
            }
            s.block((-36.0, 36.0), (-3.0, 20.0), (28.0, 32.0), &gr, Skin::Polished, seed + 2);
            for k in 0..4 {
                let hw = 28.0 - k as f32 * 5.0;
                let z = 44.0 + k as f32 * 12.0;
                s.frustum(
                    (hw, hw - 2.0),
                    (12.0 + k as f32 * 2.0, 36.0 - k as f32 * 2.0),
                    (z, z + 12.0),
                    if k % 2 == 0 { &b } else { &r },
                    Skin::Ashlar(8.0, 3.0),
                    seed + 3 + k as u32,
                );
                s.block(
                    (-hw - 1.5, hw + 1.5),
                    (11.0 + k as f32 * 2.0, 37.0 - k as f32 * 2.0),
                    (z + 10.0, z + 12.5),
                    &gr,
                    Skin::Polished,
                    seed + 9 + k as u32,
                );
            }
            s.dome(0.0, 24.0, 92.0, 12.0, 12.0, 4.8, &b, 0, seed + 20);
            let (cx, cy) = s.p(0.0, 24.0, 104.0);
            lump(&mut s.cv, cx, cy - 3.0, 3.0, 4.0, &gd, seed, 0.03, 0.1, 0.0);
            s.cv.rect(cx as i32, cy as i32 - 11, 1, 5, gd[5]);
        }
        1 => {
            s.block((-26.0, 26.0), (12.0, 38.0), (0.0, 40.0), &b, Skin::Ashlar(10.0, 4.0), seed);
            s.block((-34.0, 34.0), (0.0, 20.0), (0.0, 26.0), &b, Skin::Ashlar(10.0, 4.0), seed + 1);
            s.door(0.0, 0.0, 0.0, 17.0, 24.0, &b, &t, mat);
            s.block((-36.0, 36.0), (-2.0, 22.0), (26.0, 29.0), &gr, Skin::Polished, seed + 2);
            let (cx, cy) = s.p(0.0, 25.0, 40.0);
            shikhara(&mut s.cv, cx, cy, 96.0, 25.0, &b, seed + 3);
            for x in [-24.0, 24.0] {
                let (px, py) = s.p(x, 10.0, 29.0);
                shikhara(&mut s.cv, px, py, 34.0, 9.0, &b, seed + 9);
            }
        }
        _ => {
            s.block((-28.0, 28.0), (0.0, 30.0), (0.0, 36.0), &gr, Skin::Ashlar(10.0, 4.0), seed);
            s.door(0.0, 0.0, 0.0, 16.0, 24.0, &gr, &t, mat);
            s.front(-28.0, 28.0, 28.0, 36.0, 0.0, &r, Skin::Polished, 0.55, seed + 1);
            let roof = ramp6([190, 104, 70]);
            for k in 0..3 {
                let hw = 36.0 - k as f32 * 9.0;
                let z = 36.0 + k as f32 * 14.0;
                s.hip(
                    (-hw, hw),
                    (-1.0 + k as f32 * 3.0, 31.0 - k as f32 * 3.0),
                    z,
                    14.0,
                    4.0,
                    &roof,
                    seed + 4 + k as u32,
                );
            }
            let (cx, cy) = s.p(0.0, 15.0, 78.0);
            lump(&mut s.cv, cx, cy - 3.0, 3.0, 4.0, &gd, seed, 0.03, 0.1, 0.0);
            s.cv.rect(cx as i32, cy as i32 - 11, 1, 5, gd[5]);
        }
    }
    s.finish()
}

/// A flight of river steps. `v % 3`: 0 a broad flight with a kiosk at each end of the landing; 1 a flight with a small
/// shrine in a niche behind the landing; 2 a two-stage flight with a bathing platform and a bollard at each side. Not
/// a wall: it is a stair seen from the front, and the hero can walk down it.
pub fn ghat(v: u32) -> Sprite {
    let seed = v * 25 + 3;
    let (b, w, r, gd) = (buff(), marble(), red(), gold());
    let mut s = Sc::new(220, 130, 100, 112);
    match v % 3 {
        0 => {
            s.block((-70.0, 70.0), (14.0, 26.0), (0.0, 34.0), &b, Skin::Ashlar(14.0, 4.0), seed);
            s.steps((-70.0, 70.0), 8, 4.0, 4.0, 32.0, &b, seed + 1);
            for x in [-62.0, 62.0] {
                kiosk(&mut s, x, 20.0, 34.0, 5.0, 12.0, &w, &w, seed + 2);
            }
        }
        1 => {
            s.block((-60.0, 60.0), (14.0, 28.0), (0.0, 30.0), &b, Skin::Ashlar(14.0, 4.0), seed);
            s.steps((-60.0, 60.0), 7, 4.0, 4.0, 28.0, &b, seed + 1);
            s.block((-14.0, 14.0), (18.0, 28.0), (30.0, 56.0), &r, Skin::Ashlar(8.0, 3.0), seed + 2);
            s.arch_hole(0.0, 18.0, 30.0, 12.0, 20.0, &r, [40, 28, 36], true);
            s.hip((-14.0, 14.0), (18.0, 28.0), 56.0, 9.0, 3.0, &gd, seed + 3);
        }
        _ => {
            s.block((-66.0, 66.0), (12.0, 26.0), (0.0, 30.0), &b, Skin::Ashlar(14.0, 4.0), seed);
            s.steps((-66.0, 66.0), 4, 4.0, 4.0, 28.0, &b, seed + 1);
            s.block((-50.0, 50.0), (-26.0, -14.0), (0.0, 12.0), &w, Skin::Slabs(14.0, 3.0), seed + 2);
            s.steps((-50.0, 50.0), 3, 4.0, 4.0, 12.0, &b, seed + 3);
            for x in [-64.0, 64.0] {
                s.drum(x, 4.0, 3.0, 1.2, 0.0, 14.0, &r, Skin::Polished, seed + 4);
            }
        }
    }
    // marigold garlands along the lip of the landing
    for i in -12..=12 {
        let (x, y) = s.p(i as f32 * 5.0, 14.0, 33.0);
        if rnd(i, 2, seed) < 0.8 {
            s.cv.set(x as i32, y as i32 + 1, if i % 2 == 0 { [246, 160, 30] } else { [252, 206, 60] });
        }
    }
    s.finish()
}

/// A pillar of lamps. `v % 3`: 0 a granite pillar with three rings of small lamp niches, 1 a brass tower of five rings, 2
/// a tall gilded flagstaff on a stone base. The lamps are lit: a small warm point in every niche (the flames themselves
/// are drawn by `ambient.rs`).
pub fn lamp_pillar(v: u32) -> Sprite {
    let seed = v * 15 + 1;
    let (gr, gd) = (granite(), gold());
    let mut s = Sc::new(80, 150, 40, 140);
    s.block((-9.0, 9.0), (-4.0, 8.0), (0.0, 7.0), &gr, Skin::Ashlar(9.0, 3.0), seed);
    match v % 3 {
        0 => {
            s.drum(0.0, 2.0, 4.0, 1.6, 7.0, 90.0, &gr, Skin::Polished, seed + 1);
            for z in [34.0, 54.0, 74.0] {
                s.block((-9.0, 9.0), (-3.0, 7.0), (z, z + 3.0), &gr, Skin::Polished, seed + 2);
                for x in [-7.0, -3.5, 0.0, 3.5, 7.0] {
                    let (px, py) = s.p(x, -3.0, z + 3.5);
                    s.cv.rect(px as i32, py as i32 - 2, 2, 2, [250, 196, 70]);
                    s.cv.set(px as i32, py as i32 - 3, [255, 236, 150]);
                }
            }
            s.dome(0.0, 2.0, 90.0, 6.0, 7.0, 2.4, &gr, 0, seed + 3);
        }
        1 => {
            s.drum(0.0, 2.0, 3.6, 1.4, 7.0, 100.0, &gd, Skin::Polished, seed + 1);
            for k in 0..5 {
                let z = 28.0 + k as f32 * 15.0;
                let hw = 8.0 - k as f32 * 0.8;
                s.drum(0.0, 2.0, hw, hw * 0.4, z, z + 2.5, &gd, Skin::Polished, seed + 2 + k as u32);
                for x in [-hw + 1.0, 0.0, hw - 1.0] {
                    let (px, py) = s.p(x, -hw * 0.4 + 2.0, z + 4.0);
                    s.cv.rect(px as i32, py as i32 - 2, 2, 2, [250, 196, 70]);
                    s.cv.set(px as i32, py as i32 - 3, [255, 236, 150]);
                }
            }
            s.dome(0.0, 2.0, 100.0, 5.0, 6.0, 2.0, &gd, 0, seed + 9);
        }
        _ => {
            s.drum(0.0, 2.0, 3.0, 1.2, 7.0, 118.0, &gd, Skin::Polished, seed + 1);
            s.drum(0.0, 2.0, 6.0, 2.4, 7.0, 14.0, &gr, Skin::Polished, seed + 2);
            let (cx, cy) = s.p(0.0, 2.0, 118.0);
            lump(&mut s.cv, cx, cy - 2.0, 3.0, 3.0, &gd, seed, 0.03, 0.1, 0.0);
            for i in 0..12 {
                s.cv.rect(cx as i32 + 2, cy as i32 + 4 + i, 6 - i / 3, 1, [236, 120, 40]);
            }
        }
    }
    s.finish()
}
