//! Record any effect into frames and save them as GIF, animated SVG or plain text.

use crate::{Canvas, Cell, Effect, Rgb, Theme};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

const BG: Rgb = (26, 26, 26);

/// Runs `fx` off screen and keeps `secs * fps` frames. A short warm-up first
/// lets stateful scenes (fire, snow, sand) start already filled in.
pub fn record(mut fx: Effect, cols: usize, rows: usize, fps: f64, secs: f64, theme: Theme) -> Vec<Canvas> {
    let dt = 1.0 / fps;
    let mut c = Canvas::new(cols, rows);
    let warm = (fps * 1.5) as usize;
    let mut frames = vec![];
    for i in 0..warm + (fps * secs).ceil() as usize {
        c.clear();
        fx(&mut c, i as f64 * dt, dt);
        if i >= warm {
            theme.apply(&mut c);
            frames.push(c.clone());
        }
    }
    frames
}

/// Frames as text separated by `---` lines: playable again with `termanim frames`.
pub fn to_text(frames: &[Canvas]) -> String {
    let mut s = String::new();
    for (k, f) in frames.iter().enumerate() {
        if k > 0 {
            s.push_str("---\n");
        }
        for row in f.cells().chunks(f.w.max(1)) {
            let line: String = row.iter().map(|c| c.ch).collect();
            s.push_str(line.trim_end());
            s.push('\n');
        }
    }
    s
}

fn hex(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
}

/// Animated SVG (pure CSS, plays in browsers and GitHub READMEs). A single frame is a still.
pub fn to_svg(frames: &[Canvas], fps: f64) -> String {
    const CW: f64 = 8.4;
    const LH: f64 = 17.0;
    let (w, h) = frames.first().map_or((0, 0), |f| (f.w, f.h));
    let n = frames.len().max(1);
    let (pw, ph) = (w as f64 * CW + 32.0, h as f64 * LH + 32.0);
    let anim = if n > 1 {
        format!("g{{visibility:hidden;animation:k {:.3}s step-end infinite}}@keyframes k{{0%{{visibility:visible}}{:.4}%{{visibility:hidden}}}}", n as f64 / fps, 100.0 / n as f64)
    } else {
        String::new()
    };
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{pw}\" height=\"{ph}\" viewBox=\"0 0 {pw} {ph}\">\n<style>text{{font:14px Consolas,'DejaVu Sans Mono',Menlo,monospace;white-space:pre}}{anim}</style>\n<rect width=\"100%\" height=\"100%\" rx=\"10\" fill=\"{}\"/>\n",
        hex(BG)
    );
    // Coarse colours merge more cells into one <text>, keeping the file small.
    let q = |c: Rgb| {
        let f = |v: u8| (v / 40 * 40).saturating_add(20);
        (f(c.0), f(c.1), f(c.2))
    };
    for (k, f) in frames.iter().enumerate() {
        let _ = write!(s, "<g style=\"animation-delay:{:.3}s\">", k as f64 / fps);
        for (y, row) in f.cells().chunks(f.w.max(1)).enumerate() {
            let mut x = 0;
            while x < row.len() {
                if let Some(bg) = row[x].bg {
                    let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{CW}\" height=\"{LH}\" fill=\"{}\"/>", 16.0 + x as f64 * CW, 16.0 + y as f64 * LH, hex(q(bg)));
                }
                if row[x].ch == ' ' {
                    x += 1;
                    continue;
                }
                let (start, fg) = (x, q(row[x].fg));
                let mut run = String::new();
                while x < row.len() && row[x].bg.is_none() && (row[x].ch == ' ' || q(row[x].fg) == fg) {
                    match row[x].ch {
                        '&' => run.push_str("&amp;"),
                        '<' => run.push_str("&lt;"),
                        '>' => run.push_str("&gt;"),
                        c => run.push(c),
                    }
                    x += 1;
                }
                if x == start {
                    // Cell with its own background: emit it alone.
                    run.push(row[x].ch);
                    x += 1;
                }
                let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{}\">{}</text>", 16.0 + start as f64 * CW, 16.0 + (y as f64 + 0.8) * LH, hex(fg), run.trim_end());
            }
        }
        s.push_str("</g>\n");
    }
    s.push_str("</svg>\n");
    s
}

/// A monospace font from `path`, or the first common system one found.
pub fn load_font(path: Option<&Path>) -> Result<fontdue::Font, String> {
    const DEFAULTS: [&str; 6] = [
        "C:\\Windows\\Fonts\\consola.ttf",
        "C:\\Windows\\Fonts\\CascadiaMono.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
        "/System/Library/Fonts/Menlo.ttc",
        "/Library/Fonts/Courier New.ttf",
    ];
    let bytes = match path {
        Some(p) => std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?,
        None => DEFAULTS.iter().find_map(|p| std::fs::read(p).ok()).ok_or("no monospace font found, pass --font <file.ttf>")?,
    };
    fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).map_err(|e| e.to_string())
}

struct Raster<'a> {
    font: &'a fontdue::Font,
    px: f32,
    cw: usize,
    ch: usize,
    ascent: f32,
    glyphs: HashMap<char, (fontdue::Metrics, Vec<u8>)>,
}

impl Raster<'_> {
    fn new(font: &fontdue::Font, px: f32) -> Raster<'_> {
        let lm = font.horizontal_line_metrics(px);
        let ascent = lm.map_or(px * 0.8, |m| m.ascent);
        let height = lm.map_or(px * 1.2, |m| m.ascent - m.descent);
        let cw = font.metrics('M', px).advance_width.round().max(1.0) as usize;
        Raster { font, px, cw, ch: height.ceil().max(1.0) as usize, ascent, glyphs: HashMap::new() }
    }

    /// Coverage (0..1) of block, shade and braille characters drawn as shapes,
    /// so they tile without gaps whatever the font has.
    fn shape(ch: char, fx: f32, fy: f32) -> Option<f32> {
        let on = |b: bool| if b { 1.0 } else { 0.0 };
        Some(match ch {
            '█' => 1.0,
            '▀' => on(fy < 0.5),
            '▄' => on(fy >= 0.5),
            '▌' => on(fx < 0.5),
            '▐' => on(fx >= 0.5),
            '░' => 0.25,
            '▒' => 0.5,
            '▓' => 0.75,
            '▔' => on(fy < 0.125),
            '▁'..='▇' => on(fy >= 1.0 - (ch as u32 - '▁' as u32 + 1) as f32 / 8.0),
            // U+2589 '▉' (7/8) down to U+258F '▏' (1/8).
            '▉'..='▏' => on(fx < (0x258F + 1 - ch as u32) as f32 / 8.0),
            '\u{2800}'..='\u{28FF}' => {
                const BITS: [[u32; 4]; 2] = [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]];
                let (col, row) = ((fx * 2.0) as usize, (fy * 4.0) as usize);
                let bit = BITS[col.min(1)][row.min(3)];
                let (dx, dy) = (fx * 2.0 - col as f32 - 0.5, fy * 4.0 - row as f32 - 0.5);
                on((ch as u32 - 0x2800) & bit != 0 && dx * dx + dy * dy < 0.12)
            }
            _ => return None,
        })
    }

    fn paint(&mut self, img: &mut image::RgbaImage, cx: usize, cy: usize, cell: Cell) {
        let (x0, y0) = (cx * self.cw, cy * self.ch);
        let bg = cell.bg.unwrap_or(BG);
        let blend = |a: Rgb, b: Rgb, k: f32| {
            let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k).round() as u8;
            image::Rgba([f(a.0, b.0), f(a.1, b.1), f(a.2, b.2), 255])
        };
        for y in 0..self.ch {
            for x in 0..self.cw {
                img.put_pixel((x0 + x) as u32, (y0 + y) as u32, blend(bg, bg, 0.0));
            }
        }
        if cell.ch == ' ' {
            return;
        }
        if Self::shape(cell.ch, 0.5, 0.5).is_some() {
            for y in 0..self.ch {
                for x in 0..self.cw {
                    let k = Self::shape(cell.ch, (x as f32 + 0.5) / self.cw as f32, (y as f32 + 0.5) / self.ch as f32).unwrap_or(0.0);
                    img.put_pixel((x0 + x) as u32, (y0 + y) as u32, blend(bg, cell.fg, k));
                }
            }
            return;
        }
        let (font, px) = (self.font, self.px);
        let (m, bmp) = self.glyphs.entry(cell.ch).or_insert_with(|| font.rasterize(cell.ch, px));
        let base = y0 as i32 + self.ascent.round() as i32;
        for gy in 0..m.height {
            for gx in 0..m.width {
                let k = bmp[gy * m.width + gx] as f32 / 255.0;
                let (x, y) = (x0 as i32 + m.xmin + gx as i32, base - m.height as i32 - m.ymin + gy as i32);
                // Keep glyphs inside their own cell.
                if k > 0.0 && x >= x0 as i32 && y >= y0 as i32 && x < (x0 + self.cw) as i32 && y < (y0 + self.ch) as i32 {
                    img.put_pixel(x as u32, y as u32, blend(bg, cell.fg, k));
                }
            }
        }
    }
}

/// Encodes frames as a looping GIF using `font` at `px` pixels.
pub fn to_gif(frames: &[Canvas], fps: f64, font: &fontdue::Font, px: f32) -> Result<Vec<u8>, String> {
    use image::codecs::gif::{GifEncoder, Repeat};
    let mut r = Raster::new(font, px);
    let mut out = vec![];
    {
        let mut enc = GifEncoder::new_with_speed(&mut out, 10);
        enc.set_repeat(Repeat::Infinite).map_err(|e| e.to_string())?;
        let delay = image::Delay::from_numer_denom_ms(1000, fps.max(1.0) as u32);
        for f in frames {
            let mut img = image::RgbaImage::new((f.w * r.cw).max(1) as u32, (f.h * r.ch).max(1) as u32);
            for (i, cell) in f.cells().iter().enumerate() {
                r.paint(&mut img, i % f.w, i / f.w, *cell);
            }
            enc.encode_frame(image::Frame::from_parts(img, 0, 0, delay)).map_err(|e| e.to_string())?;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames() -> Vec<Canvas> {
        record((crate::find("fire").unwrap().make)(""), 20, 6, 10.0, 0.5, Theme::Original)
    }

    #[test]
    fn records_and_writes_text_and_svg() {
        let f = frames();
        assert_eq!(f.len(), 5);
        let txt = to_text(&f);
        assert_eq!(txt.matches("---\n").count(), 4);
        let svg = to_svg(&f, 10.0);
        assert!(svg.starts_with("<svg") && svg.matches("<g ").count() == 5);
    }

    #[test]
    fn block_shapes_cover_the_right_half() {
        assert_eq!(Raster::shape('▀', 0.5, 0.2), Some(1.0));
        assert_eq!(Raster::shape('▀', 0.5, 0.8), Some(0.0));
        assert_eq!(Raster::shape('▁', 0.5, 0.95), Some(1.0));
        assert_eq!(Raster::shape('▉', 0.8, 0.5), Some(1.0));
        assert_eq!(Raster::shape('▏', 0.5, 0.5), Some(0.0));
        assert_eq!(Raster::shape('a', 0.5, 0.5), None);
    }

    #[test]
    fn gif_encodes_when_a_font_exists() {
        let Ok(font) = load_font(None) else { return };
        let gif = to_gif(&frames(), 10.0, &font, 14.0).unwrap();
        assert_eq!(&gif[..3], b"GIF");
    }
}
