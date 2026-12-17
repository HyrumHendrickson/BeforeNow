//! Pixel canvas shared by the renderer: every pixel is tagged with a material (`Part`) and one of four
//! tones (0 = shadow, 1 = base, 2 = light, 3 = highlight). Colours are resolved later from a per-hero palette.

use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Skin,
    Hair,
    Top,
    Over,
    Bottom,
    Boot,
    Accent,
    Eye,
    White,
    Lip,
    Metal,
    Gold,
    Wood,
    Cape,
    Fur,
    Leather,
    Bone,
    Leaf,
    Blue,
    Red,
    Outline,
}

impl Part {
    /// Every part, in order: a part's number indexes a figure's palette.
    pub const ALL: [Part; 21] = [
        Part::Skin,
        Part::Hair,
        Part::Top,
        Part::Over,
        Part::Bottom,
        Part::Boot,
        Part::Accent,
        Part::Eye,
        Part::White,
        Part::Lip,
        Part::Metal,
        Part::Gold,
        Part::Wood,
        Part::Cape,
        Part::Fur,
        Part::Leather,
        Part::Bone,
        Part::Leaf,
        Part::Blue,
        Part::Red,
        Part::Outline,
    ];
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Px {
    pub part: Part,
    pub tone: u8,
    /// For outline pixels: the material they border.
    pub src: Part,
}

pub struct Canvas {
    px: Vec<Option<Px>>,
    pub w: i32,
    pub h: i32,
}

impl Canvas {
    pub fn sized(w: i32, h: i32) -> Self {
        Canvas { px: vec![None; (w * h) as usize], w, h }
    }

    pub fn get(&self, x: i32, y: i32) -> Option<Px> {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { None } else { self.px[(y * self.w + x) as usize] }
    }

    pub fn put(&mut self, x: i32, y: i32, part: Part, tone: u8) {
        self.put_px(x, y, Px { part, tone, src: part });
    }

    pub fn put_px(&mut self, x: i32, y: i32, px: Px) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = Some(px);
        }
    }

    /// Dark outline around everything painted, tinted by the neighbouring material.
    pub fn outline_in(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let mut add: Vec<(i32, i32, Part)> = Vec::new();
        for y in y0.max(0)..=y1.min(self.h - 1) {
            for x in x0.max(0)..=x1.min(self.w - 1) {
                if self.get(x, y).is_some() {
                    continue;
                }
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    if let Some(n) = self.get(x + dx, y + dy) {
                        if n.part != Part::Outline {
                            add.push((x, y, n.part));
                            break;
                        }
                    }
                }
            }
        }
        for (x, y, src) in add {
            self.put_px(x, y, Px { part: Part::Outline, tone: 0, src });
        }
    }
}

// ---------------------------------------------------------------------------
// Colour
// ---------------------------------------------------------------------------

pub type Rgb = (u8, u8, u8);

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8;
    (m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

fn mul(c: Rgb, f: (f32, f32, f32)) -> Rgb {
    let m = |x: u8, k: f32| (x as f32 * k).round().clamp(0.0, 255.0) as u8;
    (m(c.0, f.0), m(c.1, f.1), m(c.2, f.2))
}

/// Four tones from a base colour. Shadows shift cool (warm for skin), lights shift warm.
pub fn tones(base: Rgb, part: Part) -> [Color; 4] {
    let (dark, light, high) = match part {
        Part::Skin | Part::Lip => {
            (mul(base, (0.74, 0.58, 0.56)), mix(base, (255, 232, 200), 0.22), mix(base, (255, 240, 220), 0.45))
        }
        Part::Metal | Part::Gold | Part::Bone => {
            (mul(base, (0.55, 0.58, 0.72)), mix(base, (255, 255, 255), 0.35), mix(base, (255, 255, 255), 0.75))
        }
        _ => (mul(base, (0.60, 0.58, 0.74)), mix(base, (255, 244, 220), 0.20), mix(base, (255, 246, 226), 0.42)),
    };
    let c = |(r, g, b): Rgb| Color::from_rgba(r, g, b, 255);
    [c(dark), c(base), c(light), c(high)]
}
