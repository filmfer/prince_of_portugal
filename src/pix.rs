//! ZX Spectrum palette, a CPU pixel buffer and a tiny 5x7 bitmap font.
use macroquad::prelude::*;

pub const VW: f32 = 256.0;
pub const VH: f32 = 192.0;

/// Transparent palette index (only meaningful in sprite buffers).
pub const TRANSP: u8 = 255;

/// Spectrum colour indices: bit0 = blue, bit1 = red, bit2 = green, +8 = BRIGHT.
pub mod c {
    pub const BLACK: u8 = 0;
    pub const BLUE: u8 = 1;
    pub const RED: u8 = 2;
    pub const MAGENTA: u8 = 3;
    pub const GREEN: u8 = 4;
    pub const CYAN: u8 = 5;
    pub const YELLOW: u8 = 6;
    pub const WHITE: u8 = 7;
    pub const B_BLUE: u8 = 9;
    pub const B_RED: u8 = 10;
    pub const B_MAGENTA: u8 = 11;
    pub const B_GREEN: u8 = 12;
    pub const B_CYAN: u8 = 13;
    pub const B_YELLOW: u8 = 14;
    pub const B_WHITE: u8 = 15;
}

/// Convert a Spectrum palette index into a colour.
pub fn zx(i: u8) -> Color {
    if i == TRANSP {
        return Color::new(0.0, 0.0, 0.0, 0.0);
    }
    let v = if i >= 8 { 1.0 } else { 0.84 };
    let k = i & 7;
    Color::new(
        if k & 2 != 0 { v } else { 0.0 },
        if k & 4 != 0 { v } else { 0.0 },
        if k & 1 != 0 { v } else { 0.0 },
        1.0,
    )
}

/// Immediate-mode rectangle in palette colour (virtual 256x192 coordinates).
pub fn rect(x: f32, y: f32, w: f32, h: f32, col: u8) {
    draw_rectangle(x.floor(), y.floor(), w, h, zx(col));
}

// ---------------------------------------------------------------------------
// CPU pixel buffer
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct PixBuf {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u8>,
}

impl PixBuf {
    pub fn new(w: i32, h: i32, fill: u8) -> Self {
        PixBuf { w, h, px: vec![fill; (w * h) as usize] }
    }

    pub fn set(&mut self, x: i32, y: i32, col: u8) {
        if col == TRANSP || x < 0 || y < 0 || x >= self.w || y >= self.h {
            return;
        }
        self.px[(y * self.w + x) as usize] = col;
    }

    pub fn get(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return TRANSP;
        }
        self.px[(y * self.w + x) as usize]
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, col: u8) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, col);
            }
        }
    }

    /// Line with a square brush of width `w` (1..3).
    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, w: i32, col: u8) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0) as i32;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let x = (x0 + (x1 - x0) * t).round() as i32;
            let y = (y0 + (y1 - y0) * t).round() as i32;
            let o = (w - 1) / 2;
            self.rect(x - o, y - o, w, w, col);
        }
    }

    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, col: u8) {
        let ri = r.ceil() as i32 + 1;
        for yy in -ri..=ri {
            for xx in -ri..=ri {
                let dx = xx as f32;
                let dy = yy as f32;
                if dx * dx + dy * dy <= r * r + 0.3 {
                    self.set((cx + dx).round() as i32, (cy + dy).round() as i32, col);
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

    pub fn text(&mut self, s: &str, x: i32, y: i32, scale: i32, col: u8) {
        text_pixels(s, |px, py| self.rect(x + px * scale, y + py * scale, scale, scale, col));
    }

    pub fn text_centered(&mut self, s: &str, y: i32, scale: i32, col: u8) {
        let x = (self.w - text_w(s, scale)) / 2;
        self.text(s, x, y, scale, col);
    }

    /// Spectrum "bitmap only" version: everything not black becomes `ink`.
    pub fn mono(&self, ink: u8) -> PixBuf {
        let mut o = self.clone();
        for p in o.px.iter_mut() {
            if *p != TRANSP && *p != c::BLACK {
                *p = ink;
            }
        }
        o
    }

    /// Rotate 90 degrees counter-clockwise (square buffers only) and rest on the bottom row.
    pub fn rotate_ccw_grounded(&self) -> PixBuf {
        let n = self.w;
        let mut o = PixBuf::new(n, n, TRANSP);
        let mut maxy = 0;
        for y in 0..n {
            for x in 0..n {
                let p = self.get(x, y);
                if p != TRANSP {
                    let ny = n - 1 - x;
                    o.set(y, ny, p);
                    maxy = maxy.max(ny);
                }
            }
        }
        let shift = (n - 1) - maxy;
        let mut g = PixBuf::new(n, n, TRANSP);
        g.blit(&o, 0, shift);
        g
    }

    pub fn to_image(&self) -> Image {
        let mut bytes = Vec::with_capacity((self.w * self.h * 4) as usize);
        for &p in &self.px {
            let col = zx(p);
            bytes.extend_from_slice(&[
                (col.r * 255.0) as u8,
                (col.g * 255.0) as u8,
                (col.b * 255.0) as u8,
                (col.a * 255.0) as u8,
            ]);
        }
        Image { bytes, width: self.w as u16, height: self.h as u16 }
    }

    pub fn to_texture(&self) -> Texture2D {
        let t = Texture2D::from_image(&self.to_image());
        t.set_filter(FilterMode::Nearest);
        t
    }
}

// ---------------------------------------------------------------------------
// 5x7 font (original glyph set), uppercase + digits + punctuation + PT accents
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

#[derive(Clone, Copy)]
enum Accent {
    None,
    Acute,
    Grave,
    Tilde,
    Circ,
    Cedilla,
}

fn decompose(ch: char) -> (char, Accent) {
    use Accent::*;
    match ch {
        'á' | 'Á' => ('A', Acute),
        'à' | 'À' => ('A', Grave),
        'ã' | 'Ã' => ('A', Tilde),
        'â' | 'Â' => ('A', Circ),
        'é' | 'É' => ('E', Acute),
        'ê' | 'Ê' => ('E', Circ),
        'í' | 'Í' => ('I', Acute),
        'ó' | 'Ó' => ('O', Acute),
        'ô' | 'Ô' => ('O', Circ),
        'õ' | 'Õ' => ('O', Tilde),
        'ú' | 'Ú' => ('U', Acute),
        'ç' | 'Ç' => ('C', Cedilla),
        c => (c.to_ascii_uppercase(), None),
    }
}

/// Calls `f(x, y)` for every lit pixel of `s` at scale 1 (6 px advance).
pub fn text_pixels(s: &str, mut f: impl FnMut(i32, i32)) {
    for (i, ch) in s.chars().enumerate() {
        let ox = i as i32 * 6;
        let (base, acc) = decompose(ch);
        let g = glyph(base);
        for (row, bits) in g.iter().enumerate() {
            for bit in 0..5 {
                if bits & (0x10 >> bit) != 0 {
                    f(ox + bit, row as i32);
                }
            }
        }
        let marks: &[(i32, i32)] = match acc {
            Accent::None => &[],
            Accent::Acute => &[(3, -2), (2, -1)],
            Accent::Grave => &[(1, -2), (2, -1)],
            Accent::Circ => &[(2, -2), (1, -1), (3, -1)],
            Accent::Tilde => &[(1, -2), (2, -2), (4, -2), (0, -1), (3, -1)],
            Accent::Cedilla => &[(2, 7), (1, 8)],
        };
        for (mx, my) in marks {
            f(ox + mx, *my);
        }
    }
}

pub fn text_w(s: &str, scale: i32) -> i32 {
    (s.chars().count() as i32 * 6 - 1).max(0) * scale
}

/// Draw text immediately (virtual coordinates).
pub fn txt(s: &str, x: f32, y: f32, scale: f32, col: u8) {
    let color = zx(col);
    let (x, y) = (x.floor(), y.floor());
    text_pixels(s, |px, py| {
        draw_rectangle(x + px as f32 * scale, y + py as f32 * scale, scale, scale, color)
    });
}

pub fn txt_c(s: &str, y: f32, scale: f32, col: u8) {
    let w = text_w(s, 1) as f32 * scale;
    txt(s, ((VW - w) / 2.0).floor(), y, scale, col);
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

/// Cheap deterministic hash for decorative noise (stars, bricks).
pub fn hash(a: i32, b: i32) -> u32 {
    let mut h = (a as u32).wrapping_mul(374761393) ^ (b as u32).wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^ (h >> 16)
}
