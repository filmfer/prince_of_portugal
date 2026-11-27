//! Colours, CPU pixel buffers and a smoothed bitmap font.
//!
//! The game logic works on a 256x192 *logical* screen; everything is rendered at
//! 2x (512x384 physical pixels) so art can carry twice the detail.
use macroquad::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

pub const VW: f32 = 256.0;
pub const VH: f32 = 192.0;
pub const PW: u32 = 512;
pub const PH: u32 = 384;

/// 0xRRGGBBAA; 0 means transparent.
pub type Rgb = u32;
pub const TRANSP: Rgb = 0;

pub const fn rgb(r: u8, g: u8, b: u8) -> Rgb {
    ((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | 0xFF
}
pub fn channels(c: Rgb) -> (f32, f32, f32, f32) {
    (
        ((c >> 24) & 0xFF) as f32,
        ((c >> 16) & 0xFF) as f32,
        ((c >> 8) & 0xFF) as f32,
        (c & 0xFF) as f32,
    )
}
pub fn col(c: Rgb) -> Color {
    let (r, g, b, a) = channels(c);
    Color::new(r / 255.0, g / 255.0, b / 255.0, a / 255.0)
}
pub fn cola(c: Rgb, alpha: f32) -> Color {
    let mut k = col(c);
    k.a = alpha;
    k
}
fn pack(r: f32, g: f32, b: f32) -> Rgb {
    rgb(r.clamp(0.0, 255.0) as u8, g.clamp(0.0, 255.0) as u8, b.clamp(0.0, 255.0) as u8)
}
/// Multiply brightness (f < 1 darker, f > 1 lighter).
pub fn shade(c: Rgb, f: f32) -> Rgb {
    if c == TRANSP {
        return c;
    }
    let (r, g, b, _) = channels(c);
    pack(r * f, g * f, b * f)
}
pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let (r1, g1, b1, _) = channels(a);
    let (r2, g2, b2, _) = channels(b);
    let t = t.clamp(0.0, 1.0);
    pack(r1 + (r2 - r1) * t, g1 + (g2 - g1) * t, b1 + (b2 - b1) * t)
}
pub fn lum(c: Rgb) -> f32 {
    let (r, g, b, _) = channels(c);
    (0.3 * r + 0.59 * g + 0.11 * b) / 255.0
}

/// Named colours (Spectrum primaries kept for the retro flavour, plus richer tones).
#[allow(dead_code)]
pub mod c {
    use super::{rgb, Rgb};
    pub const BLACK: Rgb = rgb(0, 0, 0);
    pub const INK: Rgb = rgb(14, 10, 18);
    pub const WHITE: Rgb = rgb(215, 215, 215);
    pub const B_WHITE: Rgb = rgb(255, 255, 255);
    pub const BLUE: Rgb = rgb(0, 0, 215);
    pub const B_BLUE: Rgb = rgb(40, 70, 255);
    pub const RED: Rgb = rgb(215, 0, 0);
    pub const B_RED: Rgb = rgb(255, 40, 30);
    pub const MAGENTA: Rgb = rgb(215, 0, 215);
    pub const GREEN: Rgb = rgb(0, 215, 0);
    pub const B_GREEN: Rgb = rgb(80, 255, 80);
    pub const CYAN: Rgb = rgb(0, 215, 215);
    pub const B_CYAN: Rgb = rgb(90, 255, 255);
    pub const YELLOW: Rgb = rgb(215, 215, 0);
    pub const B_YELLOW: Rgb = rgb(255, 230, 60);
    pub const GOLD: Rgb = rgb(232, 180, 40);
    pub const GOLD_DK: Rgb = rgb(150, 100, 20);
    pub const STEEL: Rgb = rgb(170, 178, 192);
    pub const STEEL_HI: Rgb = rgb(235, 240, 250);
    pub const STEEL_DK: Rgb = rgb(92, 98, 112);
    pub const SKIN: Rgb = rgb(238, 190, 150);
    pub const SKIN_DK: Rgb = rgb(196, 140, 104);
    pub const SKIN_OLIVE: Rgb = rgb(206, 156, 112);
    pub const BROWN: Rgb = rgb(110, 66, 34);
    pub const BROWN_DK: Rgb = rgb(70, 40, 20);
    pub const LEATHER: Rgb = rgb(132, 82, 44);
    pub const AZUL: Rgb = rgb(30, 70, 170);
    pub const NAVY: Rgb = rgb(24, 34, 96);
    pub const CRIMSON: Rgb = rgb(170, 24, 36);
    pub const PURPLE: Rgb = rgb(120, 40, 140);
    pub const TEAL: Rgb = rgb(20, 120, 120);
    pub const OLIVE: Rgb = rgb(96, 110, 40);
    pub const PARCHMENT: Rgb = rgb(232, 214, 168);
}

/// Cheap deterministic hash for decorative noise.
pub fn hash(a: i32, b: i32) -> u32 {
    let mut h = (a as u32).wrapping_mul(374761393) ^ (b as u32).wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^ (h >> 16)
}
/// Smooth value noise (bilinear between hashed lattice points), 0..1.
pub fn vnoise(x: f32, y: f32, seed: i32) -> f32 {
    let (x0, y0) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let sm = |t: f32| t * t * (3.0 - 2.0 * t);
    let (fx, fy) = (sm(fx), sm(fy));
    let n = |a: i32, b: i32| noise(a + seed * 131, b);
    let top = n(x0, y0) * (1.0 - fx) + n(x0 + 1, y0) * fx;
    let bot = n(x0, y0 + 1) * (1.0 - fx) + n(x0 + 1, y0 + 1) * fx;
    top * (1.0 - fy) + bot * fy
}

/// Hash mapped to 0..1.
pub fn noise(a: i32, b: i32) -> f32 {
    (hash(a, b) % 10_000) as f32 / 10_000.0
}

// ---------------------------------------------------------------------------
// Pixel buffer
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct PixBuf {
    pub w: i32,
    pub h: i32,
    pub px: Vec<Rgb>,
}

impl PixBuf {
    pub fn new(w: i32, h: i32, fill: Rgb) -> Self {
        PixBuf { w, h, px: vec![fill; (w * h).max(0) as usize] }
    }
    #[inline]
    pub fn set(&mut self, x: i32, y: i32, c: Rgb) {
        if c == TRANSP || x < 0 || y < 0 || x >= self.w || y >= self.h {
            return;
        }
        self.px[(y * self.w + x) as usize] = c;
    }
    /// Overwrite including transparency.
    pub fn put(&mut self, x: i32, y: i32, c: Rgb) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return;
        }
        self.px[(y * self.w + x) as usize] = c;
    }
    #[inline]
    pub fn get(&self, x: i32, y: i32) -> Rgb {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return TRANSP;
        }
        self.px[(y * self.w + x) as usize]
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for yy in y.max(0)..(y + h).min(self.h) {
            for xx in x.max(0)..(x + w).min(self.w) {
                self.set(xx, yy, c);
            }
        }
    }
    /// Rectangle painted by a material function of the absolute pixel position.
    pub fn rect_with(&mut self, x: i32, y: i32, w: i32, h: i32, f: impl Fn(i32, i32) -> Rgb) {
        for yy in y.max(0)..(y + h).min(self.h) {
            for xx in x.max(0)..(x + w).min(self.w) {
                let c = f(xx, yy);
                self.set(xx, yy, c);
            }
        }
    }
    #[allow(dead_code)]
    pub fn vgrad(&mut self, x: i32, y: i32, w: i32, h: i32, top: Rgb, bottom: Rgb) {
        for yy in 0..h {
            let c = mix(top, bottom, yy as f32 / (h - 1).max(1) as f32);
            self.rect(x, y + yy, w, 1, c);
        }
    }
    /// Multiply brightness of existing opaque pixels inside a rectangle.
    #[allow(dead_code)]
    pub fn tint(&mut self, x: i32, y: i32, w: i32, h: i32, f: impl Fn(i32, i32) -> f32) {
        for yy in y.max(0)..(y + h).min(self.h) {
            for xx in x.max(0)..(x + w).min(self.w) {
                let p = self.get(xx, yy);
                if p != TRANSP {
                    self.put(xx, yy, shade(p, f(xx, yy)));
                }
            }
        }
    }
    /// Line drawn with a round-ish brush of width `w`, coloured by a material.
    pub fn line_with(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, f: &dyn Fn(i32, i32) -> Rgb) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0) as i32;
        let r = w / 2.0;
        let ri = r.ceil() as i32;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let cx = x0 + (x1 - x0) * t;
            let cy = y0 + (y1 - y0) * t;
            for dy in -ri..=ri {
                for dx in -ri..=ri {
                    let (px, py) = ((cx + dx as f32).round(), (cy + dy as f32).round());
                    let (ex, ey) = (px - cx, py - cy);
                    if ex * ex + ey * ey <= r * r + 0.25 {
                        let c = f(px as i32, py as i32);
                        self.set(px as i32, py as i32, c);
                    }
                }
            }
        }
    }
    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, c: Rgb) {
        self.line_with(x0, y0, x1, y1, w, &|_, _| c);
    }
    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, c: Rgb) {
        self.circle_with(cx, cy, r, &|_, _| c);
    }
    pub fn circle_with(&mut self, cx: f32, cy: f32, r: f32, f: &dyn Fn(i32, i32) -> Rgb) {
        let ri = r.ceil() as i32 + 1;
        for yy in -ri..=ri {
            for xx in -ri..=ri {
                let (dx, dy) = (xx as f32, yy as f32);
                if dx * dx + dy * dy <= r * r + 0.3 {
                    let (px, py) = ((cx + dx).round() as i32, (cy + dy).round() as i32);
                    let c = f(px, py);
                    self.set(px, py, c);
                }
            }
        }
    }
    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Rgb) {
        for yy in -(ry.ceil() as i32)..=ry.ceil() as i32 {
            for xx in -(rx.ceil() as i32)..=rx.ceil() as i32 {
                let (dx, dy) = (xx as f32 / rx, yy as f32 / ry);
                if dx * dx + dy * dy <= 1.0 {
                    self.set((cx + xx as f32).round() as i32, (cy + yy as f32).round() as i32, c);
                }
            }
        }
    }
    pub fn blit(&mut self, src: &PixBuf, x: i32, y: i32) {
        for yy in 0..src.h {
            for xx in 0..src.w {
                let p = src.get(xx, yy);
                if p != TRANSP {
                    self.set(x + xx, y + yy, p);
                }
            }
        }
    }
    /// Add a dark outline around all opaque pixels (sprite polish).
    pub fn outline(&mut self, c: Rgb) {
        let src = self.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                if src.get(x, y) == TRANSP {
                    let near = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| src.get(x + dx, y + dy) != TRANSP);
                    if near {
                        self.put(x, y, c);
                    }
                }
            }
        }
    }
    /// Light from the upper left: rim highlight and core shadow.
    pub fn light(&mut self, hi: f32, lo: f32) {
        let src = self.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                let p = src.get(x, y);
                if p == TRANSP {
                    continue;
                }
                if src.get(x - 1, y) == TRANSP || src.get(x, y - 1) == TRANSP {
                    self.put(x, y, shade(p, hi));
                } else if src.get(x + 1, y) == TRANSP || src.get(x, y + 1) == TRANSP {
                    self.put(x, y, shade(p, lo));
                }
            }
        }
    }
    /// Rotate 90 degrees counter-clockwise (square buffers) and rest on the bottom row.
    pub fn rotate_ccw_grounded(&self) -> PixBuf {
        let n = self.w;
        let mut o = PixBuf::new(n, n, TRANSP);
        let mut maxy = 0;
        for y in 0..n {
            for x in 0..n {
                let p = self.get(x, y);
                if p != TRANSP {
                    let ny = n - 1 - x;
                    o.put(y, ny, p);
                    maxy = maxy.max(ny);
                }
            }
        }
        let mut g = PixBuf::new(n, n, TRANSP);
        g.blit(&o, 0, (n - 1) - maxy);
        g
    }
    /// Black & white ordered-dither version (used by the tape loading effect).
    pub fn dither_mono(&self) -> PixBuf {
        const BAYER: [[f32; 4]; 4] =
            [[0.0, 8.0, 2.0, 10.0], [12.0, 4.0, 14.0, 6.0], [3.0, 11.0, 1.0, 9.0], [15.0, 7.0, 13.0, 5.0]];
        let mut o = self.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                let l = lum(self.get(x, y));
                let th = (BAYER[(y & 3) as usize][(x & 3) as usize] + 0.5) / 16.0;
                o.put(x, y, if l * 1.3 > th { c::BLACK } else { c::B_WHITE });
            }
        }
        o
    }
    pub fn text(&mut self, s: &str, x: i32, y: i32, scale: i32, color: Rgb) {
        let bits = smooth_text_bits(s, scale.max(1) as f32);
        let top = mix(color, c::B_WHITE, 0.25);
        let bottom = shade(color, 0.72);
        for yy in 0..bits.h {
            let c = mix(top, bottom, yy as f32 / bits.h as f32);
            for xx in 0..bits.w {
                if bits.get(xx, yy) {
                    self.set(x + xx, y - 2 * scale + yy, c);
                } else if bits.get(xx - 1, yy - 1) {
                    self.set(x + xx, y - 2 * scale + yy, c::INK);
                }
            }
        }
    }
    pub fn text_centered(&mut self, s: &str, y: i32, scale: i32, color: Rgb) {
        let w = (s.chars().count() as i32 * 6 - 1) * scale;
        self.text(s, (self.w - w) / 2, y, scale, color);
    }
    pub fn to_image(&self) -> Image {
        let mut bytes = Vec::with_capacity(self.px.len() * 4);
        for &p in &self.px {
            bytes.extend_from_slice(&p.to_be_bytes());
        }
        Image { bytes, width: self.w as u16, height: self.h as u16 }
    }
    pub fn to_texture(&self) -> Texture2D {
        let t = Texture2D::from_image(&self.to_image());
        t.set_filter(FilterMode::Nearest);
        t
    }
}

/// Draw a rectangle in *physical* pixel units (1 = half a logical pixel).
pub fn prect(x: f32, y: f32, w: f32, h: f32, c: Rgb) {
    draw_rectangle(x.floor() * 0.5, y.floor() * 0.5, w * 0.5, h * 0.5, col(c));
}
pub fn prect_a(x: f32, y: f32, w: f32, h: f32, c: Rgb, a: f32) {
    draw_rectangle(x.floor() * 0.5, y.floor() * 0.5, w * 0.5, h * 0.5, cola(c, a));
}
/// Draw a texture whose pixels are physical pixels at a logical position.
pub fn draw_phys(tex: &Texture2D, x: f32, y: f32, flip_x: bool, tint: Color) {
    let x = (x * 2.0).round() / 2.0;
    let y = (y * 2.0).round() / 2.0;
    draw_texture_ex(tex, x, y, tint, DrawTextureParams {
        dest_size: Some(vec2(tex.width() / 2.0, tex.height() / 2.0)),
        flip_x,
        ..Default::default()
    });
}

// ---------------------------------------------------------------------------
// Font: original 5x7 glyphs, smoothed with the EPX (Scale2x) algorithm.
// ---------------------------------------------------------------------------

fn glyph(ch: char) -> [u8; 7] {
    match ch {
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x11, 0x19, 0x15, 0x13, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0A],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x11, 0x0A, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        '.' => [0, 0, 0, 0, 0, 0x0C, 0x0C],
        ',' => [0, 0, 0, 0, 0x0C, 0x04, 0x08],
        ':' => [0, 0x0C, 0x0C, 0, 0x0C, 0x0C, 0],
        ';' => [0, 0x0C, 0x0C, 0, 0x0C, 0x04, 0x08],
        '!' => [0x04, 0x04, 0x04, 0x04, 0x04, 0, 0x04],
        '?' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0, 0x04],
        '-' => [0, 0, 0, 0x1F, 0, 0, 0],
        '\'' => [0x04, 0x04, 0x08, 0, 0, 0, 0],
        '"' => [0x0A, 0x0A, 0, 0, 0, 0, 0],
        '(' => [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02],
        ')' => [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08],
        '[' => [0x0E, 0x08, 0x08, 0x08, 0x08, 0x08, 0x0E],
        ']' => [0x0E, 0x02, 0x02, 0x02, 0x02, 0x02, 0x0E],
        '/' => [0x01, 0x01, 0x02, 0x04, 0x08, 0x10, 0x10],
        '+' => [0, 0x04, 0x04, 0x1F, 0x04, 0x04, 0],
        '=' => [0, 0, 0x1F, 0, 0x1F, 0, 0],
        '>' => [0x08, 0x04, 0x02, 0x01, 0x02, 0x04, 0x08],
        '<' => [0x02, 0x04, 0x08, 0x10, 0x08, 0x04, 0x02],
        '*' => [0, 0x04, 0x15, 0x0E, 0x15, 0x04, 0],
        '#' => [0x0A, 0x0A, 0x1F, 0x0A, 0x1F, 0x0A, 0x0A],
        _ => [0; 7],
    }
}

fn decompose(ch: char) -> (char, &'static [(i32, i32)]) {
    const ACUTE: &[(i32, i32)] = &[(3, -2), (2, -1)];
    const GRAVE: &[(i32, i32)] = &[(1, -2), (2, -1)];
    const CIRC: &[(i32, i32)] = &[(2, -2), (1, -1), (3, -1)];
    const TILDE: &[(i32, i32)] = &[(1, -2), (2, -2), (4, -2), (0, -1), (3, -1)];
    const CED: &[(i32, i32)] = &[(2, 7), (1, 8)];
    match ch {
        'á' | 'Á' => ('A', ACUTE),
        'à' | 'À' => ('A', GRAVE),
        'ã' | 'Ã' => ('A', TILDE),
        'â' | 'Â' => ('A', CIRC),
        'é' | 'É' => ('E', ACUTE),
        'ê' | 'Ê' => ('E', CIRC),
        'í' | 'Í' => ('I', ACUTE),
        'ó' | 'Ó' => ('O', ACUTE),
        'ô' | 'Ô' => ('O', CIRC),
        'õ' | 'Õ' => ('O', TILDE),
        'ú' | 'Ú' => ('U', ACUTE),
        'ç' | 'Ç' => ('C', CED),
        c => (c.to_ascii_uppercase(), &[]),
    }
}

pub struct Bits {
    pub w: i32,
    pub h: i32,
    b: Vec<bool>,
}
impl Bits {
    fn new(w: i32, h: i32) -> Self {
        Bits { w, h, b: vec![false; (w * h) as usize] }
    }
    pub fn get(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h && self.b[(y * self.w + x) as usize]
    }
    fn set(&mut self, x: i32, y: i32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.b[(y * self.w + x) as usize] = true;
        }
    }
}

/// 1x bitmap of a string: 6 px advance, rows 2..9 hold the glyphs (room for accents).
fn text_bits(s: &str) -> Bits {
    let n = s.chars().count() as i32;
    let mut b = Bits::new((n * 6).max(1), 11);
    for (i, ch) in s.chars().enumerate() {
        let ox = i as i32 * 6;
        let (base, marks) = decompose(ch);
        for (row, bits) in glyph(base).iter().enumerate() {
            for bit in 0..5 {
                if bits & (0x10 >> bit) != 0 {
                    b.set(ox + bit, row as i32 + 2);
                }
            }
        }
        for (mx, my) in marks {
            b.set(ox + mx, my + 2);
        }
    }
    b
}

/// EPX / Scale2x: doubles resolution while rounding diagonal edges.
fn epx(s: &Bits) -> Bits {
    let mut o = Bits::new(s.w * 2, s.h * 2);
    for y in 0..s.h {
        for x in 0..s.w {
            let p = s.get(x, y);
            let a = s.get(x, y - 1);
            let b = s.get(x + 1, y);
            let cc = s.get(x - 1, y);
            let d = s.get(x, y + 1);
            let mut q = [p; 4];
            if cc == a && cc != d && a != b {
                q[0] = a;
            }
            if a == b && a != cc && b != d {
                q[1] = b;
            }
            if d == cc && d != b && cc != a {
                q[2] = cc;
            }
            if b == d && b != a && d != cc {
                q[3] = d;
            }
            for (k, v) in q.iter().enumerate() {
                if *v {
                    o.set(x * 2 + (k as i32 % 2), y * 2 + (k as i32 / 2));
                }
            }
        }
    }
    o
}

/// Text bitmap where one font pixel becomes `scale` output pixels (scale 1, 2, 4).
pub fn smooth_text_bits(s: &str, scale: f32) -> Bits {
    let mut b = text_bits(s);
    let mut k = 1.0;
    while k < scale {
        b = epx(&b);
        k *= 2.0;
    }
    b
}

thread_local! {
    static TEXT_CACHE: RefCell<HashMap<(String, Rgb, u32), Texture2D>> = RefCell::new(HashMap::new());
}

fn text_texture(s: &str, color: Rgb, scale: f32) -> Texture2D {
    let key = (s.to_string(), color, (scale * 100.0) as u32);
    if let Some(t) = TEXT_CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return t;
    }
    // physical pixels per font pixel = 2 * scale
    let bits = smooth_text_bits(s, scale * 2.0);
    let mut pb = PixBuf::new(bits.w + 2, bits.h + 2, TRANSP);
    let top = mix(color, c::B_WHITE, 0.3);
    let bottom = shade(color, 0.75);
    for y in 0..bits.h {
        let cc = mix(top, bottom, y as f32 / bits.h as f32);
        for x in 0..bits.w {
            if bits.get(x, y) {
                pb.put(x, y, cc);
            } else if bits.get(x - 1, y - 1) || bits.get(x - 2, y - 2) && scale >= 2.0 {
                pb.put(x, y, c::INK);
            }
        }
    }
    let t = pb.to_texture();
    TEXT_CACHE.with(|c| {
        let mut m = c.borrow_mut();
        if m.len() > 600 {
            m.clear();
        }
        m.insert(key, t.clone());
    });
    t
}

/// Draw text with its cap line at logical (x, y). `scale` is 0.5, 1 or 2 logical px per font px.
pub fn txt(s: &str, x: f32, y: f32, scale: f32, color: Rgb) {
    if s.is_empty() {
        return;
    }
    let t = text_texture(s, color, scale);
    draw_phys(&t, x.floor(), y.floor() - 2.0 * scale, false, WHITE);
}

pub fn text_w(s: &str, scale: f32) -> f32 {
    (s.chars().count() as f32 * 6.0 - 1.0).max(0.0) * scale
}

pub fn txt_c(s: &str, y: f32, scale: f32, color: Rgb) {
    txt(s, ((VW - text_w(s, scale)) / 2.0).floor(), y, scale, color);
}

/// Word wrap to a number of characters per line.
pub fn wrap(s: &str, width: usize) -> Vec<String> {
    let mut out = Vec::new();
    for para in s.split('\n') {
        let mut line = String::new();
        for word in para.split_whitespace() {
            if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
                out.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        out.push(line);
    }
    out
}
