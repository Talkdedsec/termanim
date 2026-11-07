//! Images and animated GIFs drawn as ASCII, half blocks, braille dots or edges.

use crate::{Canvas, Cell, Effect, effect};
use image::imageops::FilterType;
use image::{AnimationDecoder, RgbaImage};
use std::io::BufReader;
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mode {
    /// Coloured density characters.
    #[default]
    Ascii,
    /// `▀` with separate top/bottom colours: two pixels per cell, the most detail in colour.
    Blocks,
    /// 2x4 braille dots per cell: the most detail in shape.
    Braille,
    /// Sobel edges drawn with `- | / \`.
    Edges,
}

impl Mode {
    pub const ALL: [Mode; 4] = [Mode::Ascii, Mode::Blocks, Mode::Braille, Mode::Edges];

    pub fn name(self) -> &'static str {
        match self {
            Mode::Ascii => "ascii",
            Mode::Blocks => "blocks",
            Mode::Braille => "braille",
            Mode::Edges => "edges",
        }
    }

    pub fn parse(s: &str) -> Option<Mode> {
        Mode::ALL.into_iter().find(|m| m.name() == s)
    }
}

/// Decoded frames with their display time in seconds (one frame for still images).
pub struct Clip {
    pub frames: Vec<(RgbaImage, f64)>,
}

/// Longest GIFs are cut here so a huge file cannot eat all memory.
const MAX_FRAMES: usize = 600;

impl Clip {
    pub fn open(path: impl AsRef<Path>) -> Result<Clip, String> {
        let path = path.as_ref();
        let is_gif = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("gif"));
        if is_gif {
            let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
            let dec = image::codecs::gif::GifDecoder::new(BufReader::new(file)).map_err(|e| e.to_string())?;
            let mut frames = vec![];
            for f in dec.into_frames().take(MAX_FRAMES) {
                let f = f.map_err(|e| e.to_string())?;
                let (n, d) = f.delay().numer_denom_ms();
                let secs = (n as f64 / d.max(1) as f64 / 1000.0).max(0.02);
                frames.push((f.into_buffer(), secs));
            }
            if frames.is_empty() {
                return Err("gif has no frames".into());
            }
            return Ok(Clip { frames });
        }
        let img = image::open(path).map_err(|e| e.to_string())?.to_rgba8();
        Ok(Clip { frames: vec![(img, 1.0)] })
    }

    fn total(&self) -> f64 {
        self.frames.iter().map(|f| f.1).sum()
    }

    fn at(&self, t: f64) -> usize {
        let mut t = t.rem_euclid(self.total().max(1e-6));
        for (i, f) in self.frames.iter().enumerate() {
            if t < f.1 {
                return i;
            }
            t -= f.1;
        }
        self.frames.len() - 1
    }
}

fn lum(p: &image::Rgba<u8>) -> f64 {
    (0.3 * p[0] as f64 + 0.59 * p[1] as f64 + 0.11 * p[2] as f64) / 255.0
}

const RAMP: &[u8] = b" .'`^\",:;Il!i><~+_-?][}{1)(|\\/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$";

/// Pixel grid size for the image fitted into `w`x`h` cells, with `(px, py)` pixels per cell.
fn fit(img: &RgbaImage, w: usize, h: usize, px: u32, py: u32) -> (u32, u32) {
    let (iw, ih) = (img.width().max(1) as f64, img.height().max(1) as f64);
    // A cell is about twice as tall as wide.
    let k = (w as f64 / iw).min(2.0 * h as f64 / ih);
    let cols = ((iw * k) as u32).clamp(1, w.max(1) as u32);
    let rows = ((ih * k / 2.0) as u32).clamp(1, h.max(1) as u32);
    (cols * px, rows * py)
}

/// Draws one picture into the canvas, centred.
pub fn draw(c: &mut Canvas, img: &RgbaImage, mode: Mode) {
    if c.w == 0 || c.h == 0 {
        return;
    }
    let (px, py) = match mode {
        Mode::Ascii | Mode::Edges => (1, 1),
        Mode::Blocks => (1, 2),
        Mode::Braille => (2, 4),
    };
    let (tw, th) = fit(img, c.w, c.h, px, py);
    let small = image::imageops::resize(img, tw, th, FilterType::Triangle);
    let (cols, rows) = (tw / px, th / py);
    let (ox, oy) = ((c.w as i32 - cols as i32) / 2, (c.h as i32 - rows as i32) / 2);
    let at = |x: u32, y: u32| *small.get_pixel(x.min(tw - 1), y.min(th - 1));
    let rgb = |p: image::Rgba<u8>| (p[0], p[1], p[2]);
    // Stretch brightness to the picture's own range so dark images still show detail.
    let (lo, hi) = small.pixels().filter(|p| p[3] >= 64).map(lum).fold((1.0f64, 0.0f64), |(a, b), v| (a.min(v), b.max(v)));
    let span = (hi - lo).max(0.05);
    let lum = |p: &image::Rgba<u8>| ((lum(p) - lo) / span).clamp(0.0, 1.0);
    for cy in 0..rows {
        for cx in 0..cols {
            let (x, y) = (ox + cx as i32, oy + cy as i32);
            match mode {
                Mode::Ascii => {
                    let p = at(cx, cy);
                    if p[3] >= 64 {
                        let ch = RAMP[((lum(&p) * (RAMP.len() - 1) as f64) as usize).min(RAMP.len() - 1)] as char;
                        c.set(x, y, ch, rgb(p));
                    }
                }
                Mode::Blocks => {
                    let (top, bot) = (at(cx, cy * 2), at(cx, cy * 2 + 1));
                    match (top[3] >= 64, bot[3] >= 64) {
                        (true, true) => c.put(x, y, Cell { ch: '▀', fg: rgb(top), bg: Some(rgb(bot)) }),
                        (true, false) => c.set(x, y, '▀', rgb(top)),
                        (false, true) => c.set(x, y, '▄', rgb(bot)),
                        _ => {}
                    }
                }
                Mode::Braille => {
                    const BITS: [[u32; 4]; 2] = [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]];
                    let (mut bits, mut sum, mut n) = (0, (0u32, 0u32, 0u32), 0u32);
                    for dx in 0..2 {
                        for dy in 0..4 {
                            let p = at(cx * 2 + dx, cy * 4 + dy);
                            // Ordered dither keeps mid-tones from turning into flat blobs.
                            let thr = [0.2, 0.6, 0.4, 0.8][((dx + dy * 2) % 4) as usize];
                            if p[3] >= 64 && lum(&p) > thr * 0.8 {
                                bits |= BITS[dx as usize][dy as usize];
                                sum = (sum.0 + p[0] as u32, sum.1 + p[1] as u32, sum.2 + p[2] as u32);
                                n += 1;
                            }
                        }
                    }
                    if n > 0 {
                        let ch = char::from_u32(0x2800 + bits).unwrap_or(' ');
                        c.set(x, y, ch, ((sum.0 / n) as u8, (sum.1 / n) as u8, (sum.2 / n) as u8));
                    }
                }
                Mode::Edges => {
                    let l = |dx: i32, dy: i32| lum(&at((cx as i32 + dx).max(0) as u32, (cy as i32 + dy).max(0) as u32));
                    let gx = (l(1, -1) + 2.0 * l(1, 0) + l(1, 1)) - (l(-1, -1) + 2.0 * l(-1, 0) + l(-1, 1));
                    let gy = (l(-1, 1) + 2.0 * l(0, 1) + l(1, 1)) - (l(-1, -1) + 2.0 * l(0, -1) + l(1, -1));
                    let mag = gx.hypot(gy * 2.0);
                    if mag > 0.35 {
                        // Edge runs perpendicular to the gradient.
                        let a = gy.atan2(gx).to_degrees().rem_euclid(180.0);
                        let ch = if !(22.5..157.5).contains(&a) { '|' } else if a < 67.5 { '\\' } else if a < 112.5 { '-' } else { '/' };
                        let p = at(cx, cy);
                        c.set(x, y, ch, crate::mix(rgb(p), (255, 255, 255), 0.4));
                    }
                }
            }
        }
    }
}

/// Plays a clip (stills stay put, GIFs loop with their own timing).
pub fn clip_effect(clip: Clip, mode: Mode) -> Effect {
    let mut cache: Vec<Option<(usize, usize, Canvas)>> = (0..clip.frames.len()).map(|_| None).collect();
    effect(move |c, t, _| {
        let i = clip.at(t);
        // Resizing every frame is slow; keep each frame's last render per canvas size.
        let hit = matches!(&cache[i], Some((w, h, _)) if (*w, *h) == (c.w, c.h));
        if !hit {
            let mut pic = Canvas::new(c.w, c.h);
            draw(&mut pic, &clip.frames[i].0, mode);
            cache[i] = Some((c.w, c.h, pic));
        }
        if let Some((_, _, pic)) = &cache[i] {
            c.overlay(pic);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mode_draws_a_gradient() {
        let img = RgbaImage::from_fn(64, 32, |x, y| image::Rgba([(x * 4) as u8, (y * 8) as u8, 128, 255]));
        for m in Mode::ALL {
            let mut c = Canvas::new(40, 12);
            draw(&mut c, &img, m);
            let lit = c.cells().iter().filter(|x| x.ch != ' ').count();
            assert!(lit > 0, "{m:?} drew nothing");
        }
        let mut tiny = Canvas::new(1, 1);
        draw(&mut tiny, &img, Mode::Braille);
    }

    #[test]
    fn clip_timing_loops() {
        let f = || RgbaImage::new(2, 2);
        let clip = Clip { frames: vec![(f(), 0.1), (f(), 0.2)] };
        assert_eq!(clip.at(0.05), 0);
        assert_eq!(clip.at(0.15), 1);
        assert_eq!(clip.at(0.35), 0);
    }
}
