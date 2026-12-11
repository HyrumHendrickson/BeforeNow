//! Virtual screen, presentation and the 5x7 bitmap font.
//!
//! The game draws into a 1920x1080 render target and the target is scaled to
//! the window. Whole-number scales use nearest-neighbour filtering (perfectly
//! crisp pixels); other window sizes fall back to smooth scaling.

use macroquad::prelude::*;

/// Menu ("UI") coordinate space. Menus are laid out on a 960x540 grid; each UI unit is `PX` render pixels.
pub const VW: f32 = 960.0;
pub const VH: f32 = 540.0;
/// Render-target size in pixels (the world and the heroes are drawn at this resolution).
pub const RW: f32 = 1920.0;
pub const RH: f32 = 1080.0;
pub const PX: f32 = RW / VW;

thread_local! {
    static TARGET: std::cell::RefCell<Option<RenderTarget>> = const { std::cell::RefCell::new(None) };
}

fn camera(w: f32, h: f32) {
    let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, w, h));
    TARGET.with(|t| cam.render_target = t.borrow().clone());
    set_camera(&cam);
}

/// Draw in menu units (960x540) until the next call to `use_native`.
pub fn use_ui() {
    camera(VW, VH);
}

/// Draw in render pixels (1920x1080), as the world and the heroes do.
pub fn use_native() {
    camera(RW, RH);
}

pub fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}

pub fn rect(x: f32, y: f32, w: f32, h: f32, c: Color) {
    draw_rectangle(x, y, w, h, c);
}

pub fn in_rect(p: Vec2, x: f32, y: f32, w: f32, h: f32) -> bool {
    p.x >= x && p.x < x + w && p.y >= y && p.y < y + h
}

// ---------------------------------------------------------------------------
// Screen / presentation
// ---------------------------------------------------------------------------

pub struct Screen {
    target: RenderTarget,
    scale: f32,
    ox: f32,
    oy: f32,
    sharp: bool,
    /// Shows the virtual screen as fully opaque. Translucent drawing lowers the target's alpha (a half-transparent
    /// layer leaves it at 0.75), and shown as it is that would darken every faded sprite and cross-fade.
    present: Option<Material>,
}

const PRESENT_VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    color = color0 / 255.0;
    uv = texcoord;
}";

const PRESENT_FRAGMENT: &str = "#version 100
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = vec4((color * texture2D(Texture, uv)).rgb, 1.0);
}";

impl Screen {
    pub fn new() -> Self {
        let target = render_target(RW as u32, RH as u32);
        target.texture.set_filter(FilterMode::Nearest);
        TARGET.with(|t| *t.borrow_mut() = Some(target.clone()));
        let present = load_material(
            ShaderSource::Glsl { vertex: PRESENT_VERTEX, fragment: PRESENT_FRAGMENT },
            MaterialParams::default(),
        )
        .ok();
        Screen { target, scale: 1.0, ox: 0.0, oy: 0.0, sharp: true, present }
    }

    /// Start a frame: everything drawn until `end` lands in the virtual screen.
    pub fn begin(&mut self) {
        let (sw, sh) = (screen_width(), screen_height());
        let s = (sw / RW).min(sh / RH);
        let fl = s.floor();
        // Snap to the whole-number scale when we are only slightly above it.
        self.scale = if s >= 1.0 && s - fl < 0.12 { fl } else { s };
        self.sharp = self.scale >= 1.0 && (self.scale - self.scale.round()).abs() < 1e-3;
        self.ox = ((sw - RW * self.scale) / 2.0).floor();
        self.oy = ((sh - RH * self.scale) / 2.0).floor();

        use_ui();
        clear_background(BLACK);
    }

    /// Finish the frame: blit the virtual screen to the window.
    pub fn end(&self) {
        set_default_camera();
        clear_background(BLACK);
        self.target.texture.set_filter(if self.sharp { FilterMode::Nearest } else { FilterMode::Linear });
        if let Some(m) = &self.present {
            gl_use_material(m);
        }
        draw_texture_ex(
            &self.target.texture,
            self.ox,
            self.oy,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(RW * self.scale, RH * self.scale)),
                flip_y: true,
                ..Default::default()
            },
        );
        if self.present.is_some() {
            gl_use_default_material();
        }
    }

    /// Mouse position in menu (UI) coordinates.
    pub fn mouse(&self) -> Vec2 {
        let (mx, my) = mouse_position();
        vec2((mx - self.ox) / self.scale / PX, (my - self.oy) / self.scale / PX)
    }
}

// ---------------------------------------------------------------------------
// 5x7 bitmap font (upper case, digits and a little punctuation)
// ---------------------------------------------------------------------------

fn glyph(c: char) -> Option<[&'static str; 7]> {
    Some(match c {
        'A' => [".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"],
        'B' => ["####.", "#...#", "#...#", "####.", "#...#", "#...#", "####."],
        'C' => [".####", "#....", "#....", "#....", "#....", "#....", ".####"],
        'D' => ["####.", "#...#", "#...#", "#...#", "#...#", "#...#", "####."],
        'E' => ["#####", "#....", "#....", "####.", "#....", "#....", "#####"],
        'F' => ["#####", "#....", "#....", "####.", "#....", "#....", "#...."],
        'G' => [".####", "#....", "#....", "#.###", "#...#", "#...#", ".###."],
        'H' => ["#...#", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"],
        'I' => ["#####", "..#..", "..#..", "..#..", "..#..", "..#..", "#####"],
        'J' => ["..###", "...#.", "...#.", "...#.", "...#.", "#..#.", ".##.."],
        'K' => ["#...#", "#..#.", "#.#..", "##...", "#.#..", "#..#.", "#...#"],
        'L' => ["#....", "#....", "#....", "#....", "#....", "#....", "#####"],
        'M' => ["#...#", "##.##", "#.#.#", "#.#.#", "#...#", "#...#", "#...#"],
        'N' => ["#...#", "##..#", "#.#.#", "#..##", "#...#", "#...#", "#...#"],
        'O' => [".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."],
        'P' => ["####.", "#...#", "#...#", "####.", "#....", "#....", "#...."],
        'Q' => [".###.", "#...#", "#...#", "#...#", "#.#.#", "#..#.", ".##.#"],
        'R' => ["####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#"],
        'S' => [".####", "#....", "#....", ".###.", "....#", "....#", "####."],
        'T' => ["#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#.."],
        'U' => ["#...#", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."],
        'V' => ["#...#", "#...#", "#...#", "#...#", "#...#", ".#.#.", "..#.."],
        'W' => ["#...#", "#...#", "#...#", "#.#.#", "#.#.#", "##.##", "#...#"],
        'X' => ["#...#", "#...#", ".#.#.", "..#..", ".#.#.", "#...#", "#...#"],
        'Y' => ["#...#", "#...#", ".#.#.", "..#..", "..#..", "..#..", "..#.."],
        'Z' => ["#####", "....#", "...#.", "..#..", ".#...", "#....", "#####"],
        '0' => [".###.", "#...#", "#..##", "#.#.#", "##..#", "#...#", ".###."],
        '1' => ["..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###."],
        '2' => [".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#####"],
        '3' => ["####.", "....#", "....#", ".###.", "....#", "....#", "####."],
        '4' => ["...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#."],
        '5' => ["#####", "#....", "####.", "....#", "....#", "#...#", ".###."],
        '6' => [".###.", "#....", "#....", "####.", "#...#", "#...#", ".###."],
        '7' => ["#####", "....#", "...#.", "..#..", ".#...", ".#...", ".#..."],
        '8' => [".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###."],
        '9' => [".###.", "#...#", "#...#", ".####", "....#", "....#", ".###."],
        '-' => [".....", ".....", ".....", "#####", ".....", ".....", "....."],
        '/' => ["....#", "....#", "...#.", "..#..", ".#...", "#....", "#...."],
        ':' => [".....", "..#..", "..#..", ".....", "..#..", "..#..", "....."],
        '.' => [".....", ".....", ".....", ".....", ".....", ".##..", ".##.."],
        '!' => ["..#..", "..#..", "..#..", "..#..", "..#..", ".....", "..#.."],
        '?' => [".###.", "#...#", "....#", "...#.", "..#..", ".....", "..#.."],
        ' ' => [".....", ".....", ".....", ".....", ".....", ".....", "....."],
        _ => return None,
    })
}

pub fn text_w(s: &str, sc: f32) -> f32 {
    s.chars().count() as f32 * 6.0 * sc - sc
}

pub fn text(s: &str, x: f32, y: f32, sc: f32, c: Color) {
    let mut cx = x;
    for ch in s.chars() {
        if let Some(gl) = glyph(ch.to_ascii_uppercase()) {
            for (r, row) in gl.iter().enumerate() {
                // Merge horizontal runs into one rectangle each.
                let b = row.as_bytes();
                let mut col = 0;
                while col < 5 {
                    if b[col] == b'#' {
                        let start = col;
                        while col < 5 && b[col] == b'#' {
                            col += 1;
                        }
                        rect(cx + start as f32 * sc, y + r as f32 * sc, (col - start) as f32 * sc, sc, c);
                    } else {
                        col += 1;
                    }
                }
            }
        }
        cx += 6.0 * sc;
    }
}

pub fn text_shadow(s: &str, x: f32, y: f32, sc: f32, c: Color) {
    let off = (sc / 2.0).floor().max(1.0);
    text(s, x + off, y + off, sc, Color::from_rgba(0, 0, 0, 200));
    text(s, x, y, sc, c);
}

pub fn text_center(s: &str, y: f32, sc: f32, c: Color) {
    let x = ((VW - text_w(s, sc)) / 2.0).floor();
    text_shadow(s, x, y, sc, c);
}

pub fn text_center_at(s: &str, cx: f32, y: f32, sc: f32, c: Color) {
    let x = (cx - text_w(s, sc) / 2.0).floor();
    text_shadow(s, x, y, sc, c);
}

// ---------------------------------------------------------------------------
// Buttons
// ---------------------------------------------------------------------------

pub fn draw_button(label: &str, x: f32, y: f32, w: f32, h: f32, sc: f32, selected: bool) {
    let (border, fill, ink) = if selected {
        (rgb(244, 212, 72), rgb(84, 90, 168), rgb(255, 255, 255))
    } else {
        (rgb(18, 18, 30), rgb(48, 52, 100), rgb(200, 204, 236))
    };
    rect(x - 2.0, y - 2.0, w + 4.0, h + 4.0, border);
    rect(x, y, w, h, fill);
    rect(x, y, w, 2.0, Color::from_rgba(255, 255, 255, 50)); // bevel
    rect(x, y + h - 2.0, w, 2.0, Color::from_rgba(0, 0, 0, 70));
    let tx = (x + (w - text_w(label, sc)) / 2.0).floor();
    let ty = (y + (h - 7.0 * sc) / 2.0).floor();
    text_shadow(label, tx, ty, sc, ink);
}

/// Vertical menu of centered buttons. Returns the index that was activated.
/// Mouse: hover + click. Keyboard: up/down (or W/S) and Enter/Space.
pub fn menu(items: &[&str], y0: f32, sel: &mut usize, mouse: Vec2, click: bool) -> Option<usize> {
    let (bw, bh, gap) = (320.0, 56.0, 16.0);
    let x = ((VW - bw) / 2.0).floor();
    let n = items.len();

    if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
        *sel = (*sel + 1) % n;
    }
    if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
        *sel = (*sel + n - 1) % n;
    }

    let mouse_moved = mouse_delta_position() != Vec2::ZERO;
    let mut activated = None;
    for (i, label) in items.iter().enumerate() {
        let y = y0 + i as f32 * (bh + gap);
        let hover = in_rect(mouse, x, y, bw, bh);
        if hover && mouse_moved {
            *sel = i;
        }
        if hover && click {
            activated = Some(i);
        }
        draw_button(label, x, y, bw, bh, 3.0, *sel == i);
    }
    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
        activated = Some(*sel);
    }
    activated
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_glyphs_are_5x7() {
        for c in ('A'..='Z').chain('0'..='9').chain(['-', '/', ':', '.', '!', '?', ' ']) {
            let gl = glyph(c).unwrap_or_else(|| panic!("missing {c}"));
            assert!(gl.iter().all(|r| r.len() == 5), "{c}");
        }
    }
}
