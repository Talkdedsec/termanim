//! Built-in effects and the ASCII frame player.

pub mod loaders;
pub mod models;
pub mod scenes;
pub mod sim;
pub mod text;

use crate::{Effect, Rgb, effect};

pub(crate) const GOLD: Rgb = (255, 214, 0);
pub(crate) const SOFT: Rgb = (200, 200, 200);
pub(crate) const GRAY: Rgb = (70, 70, 70);
/// Eighth blocks growing left-to-right (`H8`) and bottom-to-top (`V8`), index 0..=8.
pub(crate) const H8: [char; 9] = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉', '█'];
pub(crate) const V8: [char; 9] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

/// Plays ASCII art frames separated by lines that contain only `---`, centered.
pub fn frames(src: &str, fps: f64) -> Effect {
    let mut fr: Vec<Vec<String>> = vec![vec![]];
    for l in src.lines() {
        if l.trim_end() == "---" {
            fr.push(vec![]);
        } else if let Some(f) = fr.last_mut() {
            f.push(l.to_string());
        }
    }
    fr.retain(|f| !f.is_empty());
    if fr.is_empty() {
        fr.push(vec![]);
    }
    // One box for all frames so the art does not jump around between frames.
    let fw = fr.iter().flatten().map(|l| l.chars().count()).max().unwrap_or(0) as i32;
    let fh = fr.iter().map(Vec::len).max().unwrap_or(0) as i32;
    effect(move |c, t, _| {
        let f = &fr[(t * fps) as usize % fr.len()];
        let (x0, y0) = (c.cx() - fw / 2, c.cy() - fh / 2);
        for (i, l) in f.iter().enumerate() {
            c.text(x0, y0 + i as i32, l, (220, 220, 220));
        }
    })
}
