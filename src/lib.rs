//! ASCII animations for the terminal: a character canvas, an ANSI renderer
//! and a catalogue of loaders, text effects and scenes.

mod font;
pub mod fx;
#[cfg(feature = "audio")]
pub mod audio;
#[cfg(feature = "export")]
pub mod export;
pub mod inline;
#[cfg(feature = "media")]
pub mod media;
pub mod mesh;
pub mod physics;
pub mod script;
mod term;
mod theme;

pub use font::{ADVANCE, big_pixels, big_text, big_width};
pub use term::{Settings, gallery, play, play_with};
pub use theme::Theme;

use std::fmt::Write as _;

pub type Rgb = (u8, u8, u8);

/// One animation. Called once per frame with a cleared canvas, seconds since
/// start `t` and seconds since the previous frame `dt`.
pub type Effect = Box<dyn FnMut(&mut Canvas, f64, f64)>;

/// Boxes a closure as an [`Effect`].
pub fn effect(f: impl FnMut(&mut Canvas, f64, f64) + 'static) -> Effect {
    Box::new(f)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Loader,
    Text,
    Scene,
    Physics,
    Model,
    /// Live audio visualizers (they open a sound device when first drawn).
    Audio,
}

#[derive(Clone, Copy)]
pub struct Entry {
    pub name: &'static str,
    pub kind: Kind,
    /// Builds the effect from the user's text ("" picks the effect's default).
    pub make: fn(&str) -> Effect,
}

/// Every built-in effect, loaders first.
pub fn effects() -> Vec<Entry> {
    #[allow(unused_mut)] // only extended when the audio feature is on
    let mut v = [fx::loaders::list(), fx::text::list(), fx::scenes::list(), fx::sim::list(), fx::models::list()].concat();
    #[cfg(feature = "audio")]
    v.extend(audio::list());
    v
}

pub fn find(name: &str) -> Option<Entry> {
    effects().into_iter().find(|e| e.name == name)
}

#[derive(Clone, Copy, PartialEq)]
pub struct Cell {
    pub ch: char,
    pub fg: Rgb,
    /// `None` keeps the terminal's own background.
    pub bg: Option<Rgb>,
}

pub const BLANK: Cell = Cell { ch: ' ', fg: (255, 255, 255), bg: None };

#[derive(Clone)]
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    cells: Vec<Cell>,
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Self {
        Self { w, h, cells: vec![BLANK; w * h] }
    }

    pub fn resize(&mut self, w: usize, h: usize) {
        *self = Self::new(w, h);
    }

    pub fn clear(&mut self) {
        self.cells.fill(BLANK);
    }

    pub fn cx(&self) -> i32 {
        self.w as i32 / 2
    }

    pub fn cy(&self) -> i32 {
        self.h as i32 / 2
    }

    fn idx(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h)
            .then(|| y as usize * self.w + x as usize)
    }

    /// Out-of-bounds writes are ignored, so effects can draw past the edges.
    pub fn set(&mut self, x: i32, y: i32, ch: char, fg: Rgb) {
        self.put(x, y, Cell { ch, fg, bg: None });
    }

    pub fn put(&mut self, x: i32, y: i32, cell: Cell) {
        if let Some(i) = self.idx(x, y) {
            self.cells[i] = cell;
        }
    }

    pub fn cell(&self, x: i32, y: i32) -> Option<Cell> {
        self.idx(x, y).map(|i| self.cells[i])
    }

    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    pub fn cells_mut(&mut self) -> &mut [Cell] {
        &mut self.cells
    }

    /// Draws `src` over this canvas; blank cells without a background stay transparent.
    pub fn overlay(&mut self, src: &Canvas) {
        for (d, s) in self.cells.iter_mut().zip(&src.cells) {
            if s.ch != ' ' || s.bg.is_some() {
                *d = *s;
            }
        }
    }

    pub fn text(&mut self, x: i32, y: i32, s: &str, fg: Rgb) {
        for (i, ch) in s.chars().enumerate() {
            self.set(x + i as i32, y, ch, fg);
        }
    }

    /// Draws `s` horizontally centered on row `y`.
    pub fn center(&mut self, y: i32, s: &str, fg: Rgb) {
        let x = self.cx() - s.chars().count() as i32 / 2;
        self.text(x, y, s, fg);
    }

    /// Rotates row `y` by `dx` cells (wrapping).
    pub fn shift_row(&mut self, y: i32, dx: i32) {
        if y < 0 || y as usize >= self.h || self.w == 0 {
            return;
        }
        let y = y as usize;
        let d = dx.rem_euclid(self.w as i32) as usize;
        self.cells[y * self.w..(y + 1) * self.w].rotate_right(d);
    }

    /// Bresenham line; `ch: None` picks `- | / \` from the slope.
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, ch: Option<char>, fg: Rgb) {
        // Projected points can blow up to i32::MAX; skip instead of looping forever.
        if [x0, y0, x1, y1].iter().any(|v| v.abs() > 10_000) {
            return;
        }
        let ch = ch.unwrap_or_else(|| {
            let (dx, dy) = ((x1 - x0) as f64, ((y1 - y0) * 2) as f64);
            if dx.abs() > dy.abs() * 2.0 {
                '-'
            } else if dy.abs() > dx.abs() * 2.0 {
                '|'
            } else if (dx > 0.0) == (dy > 0.0) {
                '\\'
            } else {
                '/'
            }
        });
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
        let (mut x, mut y, mut err) = (x0, y0, dx + dy);
        loop {
            self.set(x, y, ch, fg);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    /// Writes the whole canvas as ANSI (24-bit colour) into `out`, starting at the top-left.
    pub fn render(&self, out: &mut String) {
        out.clear();
        out.push_str("\x1b[0m");
        let (mut fg, mut bg) = (None, None);
        for y in 0..self.h {
            let _ = write!(out, "\x1b[{};1H", y + 1);
            for c in &self.cells[y * self.w..(y + 1) * self.w] {
                if c.bg != bg {
                    match c.bg {
                        Some(b) => _ = write!(out, "\x1b[48;2;{};{};{}m", b.0, b.1, b.2),
                        None => out.push_str("\x1b[49m"),
                    }
                    bg = c.bg;
                }
                if c.ch != ' ' && fg != Some(c.fg) {
                    let _ = write!(out, "\x1b[38;2;{};{};{}m", c.fg.0, c.fg.1, c.fg.2);
                    fg = Some(c.fg);
                }
                out.push(c.ch);
            }
        }
        out.push_str("\x1b[0m");
    }
}

/// `h` wraps around 0..1; `s` and `v` are 0..1.
pub fn hsv(h: f64, s: f64, v: f64) -> Rgb {
    let (s, v) = (s.clamp(0.0, 1.0), v.clamp(0.0, 1.0));
    let h = h.rem_euclid(1.0) * 6.0;
    let f = h - h.floor();
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    let (r, g, b) = match h as i32 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    ((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}

pub fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t).round() as u8;
    (f(a.0, b.0), f(a.1, b.1), f(a.2, b.2))
}

pub fn dim(c: Rgb, f: f64) -> Rgb {
    mix((0, 0, 0), c, f)
}

/// Brightness 0..1 to a density character.
pub fn ramp(v: f64) -> char {
    const R: &[u8] = b" .:-=+*#%@";
    R[(v.clamp(0.0, 1.0) * (R.len() - 1) as f64).round() as usize] as char
}

pub fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Stable pseudo-random value for a pair of integers.
pub fn hash(a: i64, b: i64) -> u64 {
    let mut x = (a as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^ (x >> 29)
}

/// Small xorshift generator; effects only need cheap, non-crypto randomness.
pub struct Rng(u64);

impl Rng {
    pub fn new() -> Self {
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64);
        Self(hash(n as i64, 0x5eed) | 1)
    }

    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// 0..1
    pub fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }

    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.next() % n as u64) as usize }
    }
}

impl Default for Rng {
    fn default() -> Self {
        Self::new()
    }
}
