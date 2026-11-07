//! Records effects into an animated SVG (used for the README images).
//! cargo run --release --example record -- <out.svg> <cols> <rows> <fps> <secs-per-effect> <effect> [effect...]

use std::fmt::Write as _;
use termanim::{Canvas, find};

const CW: f64 = 8.4; // cell width for a 14px monospace font
const LH: f64 = 17.0;

fn esc(ch: char, out: &mut String) {
    match ch {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        c => out.push(c),
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    assert!(a.len() >= 6, "usage: record <out.svg> <cols> <rows> <fps> <secs> <effect>...");
    let (w, h): (usize, usize) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let (fps, secs): (f64, f64) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    let per = (fps * secs) as usize;

    let mut frames = vec![];
    for name in &a[5..] {
        let e = find(name).unwrap_or_else(|| panic!("unknown effect {name}"));
        let mut fx = (e.make)("");
        let mut c = Canvas::new(w, h);
        // Warm up so stateful scenes (fire, snow) start filled in.
        for i in 0..(fps * 2.0) as usize {
            c.clear();
            fx(&mut c, i as f64 / fps, 1.0 / fps);
        }
        for i in 0..per {
            c.clear();
            let t = 2.0 + i as f64 / fps;
            fx(&mut c, t, 1.0 / fps);
            frames.push(svg_frame(&c));
        }
    }

    let n = frames.len();
    let total = n as f64 / fps;
    let (pw, ph) = (w as f64 * CW + 32.0, h as f64 * LH + 32.0);
    // A single frame is a still image (e.g. for social cards): no animation rules.
    let anim = if n > 1 {
        format!("g{{visibility:hidden;animation:k {total:.3}s step-end infinite}}@keyframes k{{0%{{visibility:visible}}{:.4}%{{visibility:hidden}}}}", 100.0 / n as f64)
    } else {
        String::new()
    };
    let mut s = String::new();
    let _ = write!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{pw}" height="{ph}" viewBox="0 0 {pw} {ph}">
<style>text{{font:14px Consolas,'DejaVu Sans Mono',Menlo,monospace;white-space:pre}}{anim}</style>
<rect width="100%" height="100%" rx="10" fill="#1a1a1a"/>
"##
    );
    for (i, f) in frames.iter().enumerate() {
        let _ = write!(s, "<g style=\"animation-delay:{:.3}s\">{f}</g>\n", i as f64 / fps);
    }
    s.push_str("</svg>\n");
    std::fs::write(&a[0], s).expect("write svg");
}

/// One frame: a <text> per row, a <tspan> per run of same-coloured cells.
fn svg_frame(c: &Canvas) -> String {
    let mut out = String::new();
    let mut plain = String::new();
    c.render(&mut plain);
    // Re-read the rendered ANSI so this tool needs nothing beyond the public API.
    let mut rows: Vec<Vec<(char, (u8, u8, u8))>> = vec![];
    let mut col = (255, 255, 255);
    let mut it = plain.chars().peekable();
    while let Some(ch) = it.next() {
        if ch != '\x1b' {
            if let Some(r) = rows.last_mut() {
                r.push((ch, col));
            }
            continue;
        }
        let mut seq = String::new();
        for c2 in it.by_ref() {
            seq.push(c2);
            if c2.is_ascii_alphabetic() {
                break;
            }
        }
        if seq.ends_with('H') {
            rows.push(vec![]);
        } else if let Some(rgb) = seq.strip_prefix("[38;2;").and_then(|s| s.strip_suffix('m')) {
            let v: Vec<u8> = rgb.split(';').filter_map(|x| x.parse().ok()).collect();
            if v.len() == 3 {
                // Coarse colours merge more cells per <text>, keeping the SVG small.
                let q = |c: u8| (c / 40 * 40).saturating_add(20);
                col = (q(v[0]), q(v[1]), q(v[2]));
            }
        }
    }
    for (y, r) in rows.iter().enumerate() {
        let mut x = 0;
        while x < r.len() {
            if r[x].0 == ' ' {
                x += 1;
                continue;
            }
            let start = x;
            let fg = r[x].1;
            let mut run = String::new();
            while x < r.len() && (r[x].0 == ' ' || r[x].1 == fg) {
                esc(r[x].0, &mut run);
                x += 1;
            }
            let run = run.trim_end();
            let _ = write!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#{:02x}{:02x}{:02x}\">{run}</text>",
                16.0 + start as f64 * CW,
                16.0 + (y as f64 + 0.8) * LH,
                fg.0,
                fg.1,
                fg.2
            );
        }
    }
    out
}
