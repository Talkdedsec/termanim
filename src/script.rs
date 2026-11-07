//! Timeline scripts: play effects one after another with transitions and layers.
//!
//! ```text
//! # intro.tm
//! fps 30
//! theme neon
//! text WELCOME
//! play 3 matrix
//! fade 0.8
//! play 4 neon text="SYSTEM ONLINE"
//! wipe 0.5
//! play 3 fire + wave text=HOT     # wave drawn on top of fire
//! loop
//! ```

use crate::{Canvas, Effect, Entry, Theme, dim, effect, find, hash};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Transition {
    /// Through black.
    Fade,
    /// Left-to-right reveal.
    Wipe,
    /// Random cells switch over.
    Dissolve,
    /// New scene pushes the old one out to the left.
    Slide,
}

impl Transition {
    fn parse(s: &str) -> Option<Transition> {
        Some(match s {
            "fade" => Transition::Fade,
            "wipe" => Transition::Wipe,
            "dissolve" => Transition::Dissolve,
            "slide" => Transition::Slide,
            _ => return None,
        })
    }
}

struct Item {
    layers: Vec<(Entry, String)>,
    secs: f64,
    enter: Option<(Transition, f64)>,
}

pub struct Script {
    items: Vec<Item>,
    pub looped: bool,
    pub fps: Option<u32>,
    pub theme: Option<Theme>,
}

/// Splits on whitespace, keeping `"quoted strings"` (also inside `key="a b"`) together.
fn tokens(line: &str) -> Vec<String> {
    let (mut out, mut cur, mut quoted) = (vec![], String::new(), false);
    for ch in line.chars() {
        match ch {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn secs(s: Option<&String>, n: usize) -> Result<f64, String> {
    s.and_then(|v| v.parse::<f64>().ok())
        .filter(|v| v.is_finite() && *v > 0.0)
        .ok_or(format!("line {n}: expected seconds, got '{}'", s.map_or("", |v| v)))
}

impl Script {
    pub fn parse(src: &str) -> Result<Script, String> {
        let mut s = Script { items: vec![], looped: false, fps: None, theme: None };
        let (mut text, mut pending) = (String::new(), None);
        for (i, raw) in src.lines().enumerate() {
            let n = i + 1;
            let line = raw.split('#').next().unwrap_or("");
            let tk = tokens(line);
            let Some(cmd) = tk.first() else { continue };
            match cmd.as_str() {
                "fps" => s.fps = Some(secs(tk.get(1), n)?.clamp(1.0, 120.0) as u32),
                "theme" => s.theme = Some(tk.get(1).and_then(|t| Theme::parse(t)).ok_or(format!("line {n}: unknown theme"))?),
                "text" => text = tk[1..].join(" "),
                "loop" => s.looped = true,
                "play" => {
                    let dur = secs(tk.get(1), n)?;
                    let mut layers = vec![];
                    for part in tk[2..].split(|t| t == "+") {
                        let name = part.first().ok_or(format!("line {n}: missing effect name"))?;
                        let e = find(name).ok_or(format!("line {n}: unknown effect '{name}'"))?;
                        let mut t = text.clone();
                        for kv in &part[1..] {
                            match kv.split_once('=') {
                                Some(("text", v)) => t = v.to_string(),
                                _ => return Err(format!("line {n}: unknown option '{kv}'")),
                            }
                        }
                        layers.push((e, t));
                    }
                    if layers.is_empty() {
                        return Err(format!("line {n}: play needs an effect"));
                    }
                    s.items.push(Item { layers, secs: dur, enter: pending.take() });
                }
                t => match Transition::parse(t) {
                    Some(tr) => pending = Some((tr, secs(tk.get(1), n)?)),
                    None => return Err(format!("line {n}: unknown command '{t}'")),
                },
            }
        }
        if s.items.is_empty() {
            return Err("script has no play lines".into());
        }
        Ok(s)
    }

    pub fn duration(&self) -> f64 {
        self.items.iter().map(|i| i.secs).sum()
    }

    /// Index of the item playing at `t` and the time since it started.
    fn locate(&self, t: f64) -> (usize, f64) {
        let mut t = t;
        for (i, it) in self.items.iter().enumerate() {
            if t < it.secs {
                return (i, t);
            }
            t -= it.secs;
        }
        let last = self.items.len() - 1;
        (last, self.items[last].secs)
    }

    pub fn into_effect(self) -> Effect {
        let total = self.duration();
        let build = |it: &Item| -> Vec<Effect> { it.layers.iter().map(|(e, t)| (e.make)(t)).collect() };
        let mut cur: Option<(usize, Vec<Effect>, f64)> = None;
        let mut prev: Option<(Vec<Effect>, f64)> = None;
        let (mut a, mut b, mut tmp) = (Canvas::new(0, 0), Canvas::new(0, 0), Canvas::new(0, 0));
        effect(move |c, t, dt| {
            let tt = if self.looped { t % total } else { t.min(total) };
            let (i, local) = self.locate(tt);
            if cur.as_ref().is_none_or(|x| x.0 != i) {
                prev = cur.take().map(|(_, fx, start)| (fx, start));
                cur = Some((i, build(&self.items[i]), t - local));
            }
            for cv in [&mut a, &mut b, &mut tmp] {
                if (cv.w, cv.h) != (c.w, c.h) {
                    cv.resize(c.w, c.h);
                }
            }
            if let Some((_, fx, start)) = cur.as_mut() {
                layers(fx, &mut b, &mut tmp, t - *start, dt);
            }
            match (self.items[i].enter, prev.as_mut()) {
                (Some((tr, d)), Some((fx, start))) if local < d => {
                    layers(fx, &mut a, &mut tmp, t - *start, dt);
                    blend(c, &a, &b, tr, local / d);
                }
                _ => {
                    prev = None;
                    c.overlay(&b);
                }
            }
        })
    }
}

fn layers(fx: &mut [Effect], out: &mut Canvas, tmp: &mut Canvas, t: f64, dt: f64) {
    out.clear();
    for f in fx {
        tmp.clear();
        f(tmp, t, dt);
        out.overlay(tmp);
    }
}

/// Mixes scene `a` into scene `b` at progress `p` (0..1).
fn blend(c: &mut Canvas, a: &Canvas, b: &Canvas, tr: Transition, p: f64) {
    let w = c.w as i32;
    for y in 0..c.h as i32 {
        for x in 0..w {
            let from_b = match tr {
                Transition::Fade => p >= 0.5,
                Transition::Wipe => (x as f64) < p * w as f64,
                Transition::Dissolve => (hash(x as i64, y as i64) % 1000) as f64 / 1000.0 < p,
                Transition::Slide => {
                    let shift = (p * w as f64) as i32;
                    let cell = if x >= w - shift { b.cell(x - (w - shift), y) } else { a.cell(x + shift, y) };
                    if let Some(cell) = cell {
                        c.put(x, y, cell);
                    }
                    continue;
                }
            };
            let Some(mut cell) = (if from_b { b } else { a }).cell(x, y) else { continue };
            if tr == Transition::Fade {
                let k = if from_b { p * 2.0 - 1.0 } else { 1.0 - p * 2.0 };
                cell.fg = dim(cell.fg, k);
                cell.bg = cell.bg.map(|bg| dim(bg, k));
            }
            c.put(x, y, cell);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_layers_text_and_transitions() {
        let s = Script::parse("fps 24\ntext HI\nplay 2 matrix\nfade 0.5\nplay 3 fire + wave text=\"HOT STUFF\" # c\nloop\n").unwrap();
        assert_eq!((s.fps, s.looped, s.items.len()), (Some(24), true, 2));
        assert_eq!(s.items[0].layers[0].1, "HI");
        assert_eq!(s.items[1].layers[1].1, "HOT STUFF");
        assert_eq!(s.items[1].enter, Some((Transition::Fade, 0.5)));
        assert_eq!(s.duration(), 5.0);
    }

    #[test]
    fn reports_line_numbers() {
        let e = Script::parse("play 1 fire\nplay 2 nope\n").err().unwrap();
        assert!(e.contains("line 2") && e.contains("nope"), "{e}");
        assert!(Script::parse("fade 1\n").is_err());
        assert!(Script::parse("play x fire\n").is_err());
    }

    #[test]
    fn plays_through_every_transition() {
        let src = "play 0.3 fire\nfade 0.2\nplay 0.3 plasma\nwipe 0.2\nplay 0.3 matrix\ndissolve 0.2\nplay 0.3 donut\nslide 0.2\nplay 0.3 cube + wave\nloop";
        let mut f = Script::parse(src).unwrap().into_effect();
        let mut c = Canvas::new(30, 10);
        for k in 0..60 {
            c.clear();
            f(&mut c, k as f64 * 0.05, 0.05);
        }
    }
}
