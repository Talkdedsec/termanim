use super::{GOLD, GRAY, H8, SOFT, V8};
use crate::*;

const fn e(name: &'static str, make: fn(&str) -> Effect) -> Entry {
    Entry { name, kind: Kind::Loader, make }
}

fn label(s: &str) -> String {
    if s.is_empty() { "Loading".into() } else { s.into() }
}

/// A frame-list spinner followed by the label, centered.
fn spin(frames: &'static [&'static str], speed: f64, col: Rgb, s: &str) -> Effect {
    let l = label(s);
    effect(move |c, t, _| {
        let f = frames[(t * speed) as usize % frames.len()];
        let fw = f.chars().count() as i32;
        let x = c.cx() - (fw + 2 + l.chars().count() as i32) / 2;
        c.text(x, c.cy(), f, col);
        c.text(x + fw + 2, c.cy(), &l, SOFT);
    })
}

macro_rules! spinners {
    ($($f:ident $name:literal $speed:literal $col:expr, [$($fr:literal),+];)+) => {
        $(fn $f(s: &str) -> Effect { spin(&[$($fr),+], $speed, $col, s) })+
        const SPINNERS: &[Entry] = &[$(e($name, $f)),+];
    };
}

spinners! {
    spin_line "spin-line" 10.0 GOLD, ["|", "/", "-", "\\"];
    spin_dots "spin-dots" 4.0 GOLD, ["   ", ".  ", ".. ", "..."];
    spin_braille "spin-braille" 12.0 (0, 220, 255), ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
    spin_arc "spin-arc" 10.0 (255, 120, 200), ["◜", "◠", "◝", "◞", "◡", "◟"];
    spin_arrow "spin-arrow" 10.0 (120, 255, 160), ["←", "↖", "↑", "↗", "→", "↘", "↓", "↙"];
    spin_quad "spin-quadrant" 8.0 GOLD, ["▖", "▘", "▝", "▗"];
    spin_grow "spin-grow" 14.0 (0, 200, 140), ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█", "▇", "▆", "▅", "▄", "▃", "▂"];
    spin_ball "spin-ball" 12.0 (255, 140, 60), ["(●     )", "( ●    )", "(  ●   )", "(   ●  )", "(    ● )", "(     ●)", "(    ● )", "(   ●  )", "(  ●   )", "( ●    )"];
    spin_pipe "spin-pipe" 10.0 (160, 160, 255), ["┤", "┘", "┴", "└", "├", "┌", "┬", "┐"];
    spin_clock "spin-clock" 6.0 (255, 255, 255), ["◴", "◷", "◶", "◵"];
    spin_star "spin-star" 8.0 GOLD, ["✶", "✸", "✹", "✺", "✹", "✷"];
    spin_box "spin-box" 8.0 (0, 220, 255), ["▌", "▀", "▐", "▄"];
    spin_flip "spin-flip" 10.0 SOFT, ["_", "_", "_", "-", "`", "`", "'", "´", "-", "_", "_", "_"];
    spin_trigram "spin-trigram" 6.0 (255, 120, 200), ["☱", "☲", "☴"];
}

pub fn list() -> Vec<Entry> {
    let mut v = SPINNERS.to_vec();
    v.extend([
        e("progress", progress),
        e("progress-smooth", progress_smooth),
        e("progress-multi", progress_multi),
        e("progress-rainbow", progress_rainbow),
        e("scanner", scanner),
        e("equalizer", equalizer),
        e("snake-box", snake_box),
        e("jump-dots", jump_dots),
        e("percent", percent),
    ]);
    v
}

fn bar_width(c: &Canvas) -> i32 {
    (c.w as i32 - 12).clamp(10, 40)
}

fn progress(s: &str) -> Effect {
    let l = label(s);
    effect(move |c, t, _| {
        let p = (t / 4.0).fract();
        let w = bar_width(c);
        let fill = (p * w as f64) as i32;
        let bar: String = (0..w).map(|i| if i < fill { '#' } else { '-' }).collect();
        c.center(c.cy() - 1, &l, SOFT);
        c.center(c.cy() + 1, &format!("[{bar}] {:>3}%", (p * 100.0) as i32), (120, 220, 120));
    })
}

fn progress_smooth(s: &str) -> Effect {
    let l = label(s);
    effect(move |c, t, _| {
        let p = smooth((t / 3.0).fract());
        let w = bar_width(c);
        let (x0, y) = (c.cx() - w / 2, c.cy());
        let v = p * w as f64;
        for i in 0..w {
            let f = (v - i as f64).clamp(0.0, 1.0);
            if f <= 0.0 {
                c.set(x0 + i, y, '░', GRAY);
            } else {
                let col = mix((0, 200, 120), (0, 160, 255), i as f64 / w as f64);
                c.set(x0 + i, y, H8[((f * 8.0).round() as usize).clamp(1, 8)], col);
            }
        }
        c.center(y - 2, &l, SOFT);
        c.text(x0 + w + 2, y, &format!("{:>3}%", (p * 100.0) as i32), SOFT);
    })
}

fn progress_multi(_: &str) -> Effect {
    const FILES: [&str; 5] = ["kernel.img", "assets.pak", "music.ogg", "textures.zip", "update.bin"];
    effect(|c, t, _| {
        let w = (c.w as i32 - 30).clamp(10, 30);
        let x0 = c.cx() - (14 + w + 6) / 2;
        let y0 = c.cy() - 2;
        for (i, f) in FILES.iter().enumerate() {
            let p = ((t * (0.15 + i as f64 * 0.07) + i as f64 * 0.37) % 1.25).min(1.0);
            let (y, fill) = (y0 + i as i32, (p * w as f64) as i32);
            c.text(x0, y, f, SOFT);
            let done = if p >= 1.0 { (80, 220, 120) } else { (0, 180, 255) };
            for k in 0..w {
                let (ch, col) = if k < fill { ('━', done) } else { ('─', GRAY) };
                c.set(x0 + 14 + k, y, ch, col);
            }
            let tail = if p >= 1.0 { " done".to_string() } else { format!(" {:>3}%", (p * 100.0) as i32) };
            c.text(x0 + 14 + w, y, &tail, if p >= 1.0 { done } else { SOFT });
        }
    })
}

fn progress_rainbow(s: &str) -> Effect {
    let l = label(s);
    effect(move |c, t, _| {
        let p = (t / 5.0).fract();
        let w = bar_width(c);
        let (x0, y) = (c.cx() - w / 2, c.cy());
        let fill = (p * w as f64) as i32;
        let shine = (t * 25.0) % (w as f64 + 10.0) - 5.0;
        for i in 0..w {
            if i < fill {
                let glow = (1.0 - (i as f64 - shine).abs() / 3.0).max(0.0);
                let base = hsv(i as f64 / w as f64 * 0.8 + t * 0.1, 0.8, 0.9);
                c.set(x0 + i, y, '█', mix(base, (255, 255, 255), glow * 0.7));
            } else {
                c.set(x0 + i, y, '░', GRAY);
            }
        }
        c.center(y - 2, &l, SOFT);
    })
}

fn scanner(s: &str) -> Effect {
    let l = label(s);
    effect(move |c, t, _| {
        let w = 24;
        let (x0, y) = (c.cx() - w / 2, c.cy());
        let pos = ((t * 2.5).sin() * 0.5 + 0.5) * (w - 1) as f64;
        for i in 0..w {
            let b = (1.0 - (i as f64 - pos).abs() / 5.0).max(0.0);
            if b > 0.0 {
                let ch = [' ', '░', '▒', '▓', '█'][(b * 4.0).round() as usize];
                c.set(x0 + i, y, ch, dim((255, 40, 40), 0.3 + 0.7 * b));
            } else {
                c.set(x0 + i, y, '·', GRAY);
            }
        }
        c.center(y + 2, &l, SOFT);
    })
}

fn equalizer(_: &str) -> Effect {
    effect(|c, t, _| {
        let n = ((c.w as i32 - 4) / 3).clamp(4, 24);
        let hh = (c.h as i32 - 4).clamp(3, 12);
        let (x0, base) = (c.cx() - n * 3 / 2, c.cy() + hh / 2);
        for i in 0..n {
            let f = i as f64;
            let v = ((t * 3.1 + f * 0.7).sin() + (t * 5.3 + f * 1.3).sin() * 0.6 + (t * 1.7 - f * 0.4).sin() * 0.4) / 4.0 + 0.5;
            let top = v.clamp(0.05, 1.0) * hh as f64;
            for r in 0..hh {
                let fill = (top - r as f64).clamp(0.0, 1.0);
                if fill <= 0.0 {
                    break;
                }
                let k = r as f64 / hh as f64;
                let col = if k < 0.6 { mix((0, 220, 90), (255, 220, 0), k / 0.6) } else { mix((255, 220, 0), (255, 50, 50), (k - 0.6) / 0.4) };
                let ch = V8[((fill * 8.0).round() as usize).clamp(1, 8)];
                c.set(x0 + i * 3, base - r, ch, col);
                c.set(x0 + i * 3 + 1, base - r, ch, col);
            }
        }
    })
}

fn snake_box(s: &str) -> Effect {
    let l = label(s);
    effect(move |c, t, _| {
        let (bw, bh) = (24, 7);
        let (x0, y0) = (c.cx() - bw / 2, c.cy() - bh / 2);
        let mut per = vec![];
        per.extend((0..bw).map(|x| (x0 + x, y0)));
        per.extend((1..bh).map(|y| (x0 + bw - 1, y0 + y)));
        per.extend((0..bw - 1).rev().map(|x| (x0 + x, y0 + bh - 1)));
        per.extend((1..bh - 1).rev().map(|y| (x0, y0 + y)));
        let n = per.len();
        let head = (t * 20.0) as usize % n;
        for (k, &(x, y)) in per.iter().enumerate() {
            let d = (head + n - k) % n;
            if d < 10 {
                c.set(x, y, '■', mix(GRAY, GOLD, 1.0 - d as f64 / 10.0));
            } else {
                c.set(x, y, '·', GRAY);
            }
        }
        c.center(c.cy(), &l, SOFT);
    })
}

fn jump_dots(s: &str) -> Effect {
    let l = label(s);
    effect(move |c, t, _| {
        let x0 = c.cx() - 6;
        for i in 0..5 {
            let off = ((t * 5.0 - i as f64 * 0.7).sin().max(0.0) * 2.0).round() as i32;
            c.set(x0 + i * 3, c.cy() - off, '●', hsv(i as f64 / 5.0, 0.7, 1.0));
        }
        c.center(c.cy() + 2, &l, SOFT);
    })
}

fn percent(_: &str) -> Effect {
    effect(|c, t, _| {
        let p = ((t / 6.0).fract() * 1.2).min(1.0);
        let s = format!("{}%", (p * 100.0) as i32);
        let col = mix((255, 60, 60), (80, 230, 120), p);
        let (x, y) = (c.cx() - big_width(&s) / 2, c.cy() - 3);
        big_text(c, x, y, &s, '█', |_, _, _| Some(col));
        let w = 30;
        let fill = (p * w as f64) as i32;
        for k in 0..w {
            c.set(c.cx() - w / 2 + k, y + 7, '━', if k < fill { col } else { GRAY });
        }
    })
}
