use super::{GOLD, GRAY, SOFT};
use crate::*;
use std::f64::consts::TAU;

const fn e(name: &'static str, make: fn(&str) -> Effect) -> Entry {
    Entry { name, kind: Kind::Text, make }
}

pub fn list() -> Vec<Entry> {
    vec![
        e("typewriter", typewriter),
        e("matrix", matrix),
        e("glitch", glitch),
        e("decrypt", decrypt),
        e("wave", wave),
        e("rainbow", rainbow),
        e("marquee", marquee),
        e("fade-in", fade_in),
        e("bounce", bounce),
        e("shimmer", shimmer),
        e("boot-log", boot_log),
        e("hexdump", hexdump),
        e("neon", neon),
        e("flap", flap),
        e("explode", explode),
        e("stopwatch", stopwatch),
    ]
}

const ALNUM: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

fn txt(s: &str) -> String {
    if s.is_empty() { "TERMANIM".into() } else { s.into() }
}

/// Top-left that centers `s` in the big font.
fn origin(c: &Canvas, s: &str) -> (i32, i32) {
    (c.cx() - big_width(s) / 2, c.cy() - 2)
}

fn typewriter(s: &str) -> Effect {
    let lines = [format!("> {}", txt(s)), "> booting core modules...".into(), "> linking assets...".into(), "> all systems nominal".into()];
    let total: usize = lines.iter().map(|l| l.chars().count()).sum();
    let wmax = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as i32;
    let speed = 20.0;
    let cycle = total as f64 / speed + 3.0;
    effect(move |c, t, _| {
        let mut left = ((t % cycle) * speed) as usize;
        let (x0, y0) = (c.cx() - wmax / 2, c.cy() - 2);
        let (mut cur, mut done) = ((x0, y0), true);
        for (i, l) in lines.iter().enumerate() {
            let n = l.chars().count();
            let k = left.min(n);
            let shown: String = l.chars().take(k).collect();
            let y = y0 + i as i32;
            c.text(x0, y, &shown, if i == 0 { GOLD } else { (120, 220, 120) });
            cur = (x0 + k as i32, y);
            left -= k;
            if k < n {
                done = false;
                break;
            }
        }
        if !done || (t * 2.0) as i64 % 2 == 0 {
            c.set(cur.0, cur.1, '█', SOFT);
        }
    })
}

fn matrix(s: &str) -> Effect {
    const CH: &[u8] = b"0123456789ABCDEF<>/\\|=+*#$%&@";
    let msg = if s.is_empty() { String::new() } else { format!(" {s} ") };
    let mut rng = Rng::new();
    let mut cols: Vec<(f64, f64, f64)> = vec![]; // head y, speed, trail length
    effect(move |c, t, dt| {
        if cols.len() != c.w {
            let h = c.h as f64;
            cols = (0..c.w).map(|_| (-rng.f() * h, rng.range(6.0, 20.0), rng.range(4.0, 16.0))).collect();
        }
        let tick = (t * 8.0) as i64;
        for (x, d) in cols.iter_mut().enumerate() {
            d.0 += d.1 * dt;
            if d.0 - d.2 > c.h as f64 {
                *d = (-rng.f() * 8.0, rng.range(6.0, 20.0), rng.range(4.0, 16.0));
            }
            for k in 0..d.2 as i32 {
                let y = d.0 as i32 - k;
                let ch = CH[(hash(x as i64, y as i64 * 31 + tick / (1 + k as i64 % 3)) % CH.len() as u64) as usize] as char;
                let fg = if k == 0 { (220, 255, 220) } else { dim((0, 255, 70), 1.0 - k as f64 / d.2) };
                c.set(x as i32, y, ch, fg);
            }
        }
        if !msg.is_empty() {
            c.center(c.cy(), &msg, (255, 255, 255));
        }
    })
}

fn glitch(s: &str) -> Effect {
    let s = txt(s);
    let mut rng = Rng::new();
    effect(move |c, t, _| {
        let (x, y) = origin(c, &s);
        let burst = (t * 1.3).fract() < 0.18 || rng.f() < 0.03;
        if burst {
            let dx = rng.below(3) as i32 + 1;
            big_text(c, x - dx, y, &s, '█', |_, _, _| Some((255, 0, 80)));
            big_text(c, x + dx, y, &s, '█', |_, _, _| Some((0, 220, 255)));
        }
        big_text(c, x, y, &s, '█', |_, _, _| Some((240, 240, 240)));
        if burst {
            for row in 0..5 {
                if rng.f() < 0.4 {
                    c.shift_row(y + row, rng.below(7) as i32 - 3);
                }
            }
            for _ in 0..12 {
                let px = x - 4 + rng.below(big_width(&s) as usize + 8) as i32;
                let py = y - 1 + rng.below(7) as i32;
                c.set(px, py, ['▓', '▒', '░', '#'][rng.below(4)], hsv(rng.f(), 0.6, 1.0));
            }
        }
    })
}

fn decrypt(s: &str) -> Effect {
    let s = txt(s);
    let cycle = 3.0 + s.chars().count() as f64 * 0.12;
    effect(move |c, t, _| {
        let tt = t % cycle;
        let tick = (t * 20.0) as i64;
        let locked = |i: usize| tt > 0.5 + i as f64 * 0.12;
        let shown: String = s
            .chars()
            .enumerate()
            .map(|(i, ch)| if locked(i) || ch == ' ' { ch } else { ALNUM[(hash(i as i64, tick) % 36) as usize] as char })
            .collect();
        let (x, y) = origin(c, &s);
        big_text(c, x, y, &shown, '█', |i, _, _| Some(if locked(i) { (240, 240, 240) } else { (0, 200, 90) }));
    })
}

fn wave(s: &str) -> Effect {
    let s = txt(s);
    effect(move |c, t, _| {
        let (x, y) = origin(c, &s);
        for (i, ch) in s.chars().enumerate() {
            let off = ((t * 4.0 - i as f64 * 0.6).sin() * 2.0).round() as i32;
            let col = hsv(i as f64 * 0.07 + t * 0.1, 0.7, 1.0);
            big_text(c, x + i as i32 * ADVANCE, y + off, &ch.to_string(), '█', |_, _, _| Some(col));
        }
    })
}

fn rainbow(s: &str) -> Effect {
    let s = txt(s);
    effect(move |c, t, _| {
        let (x, y) = origin(c, &s);
        big_text(c, x, y, &s, '█', |_, px, py| Some(hsv(px as f64 * 0.015 + py as f64 * 0.03 - t * 0.4, 0.75, 1.0)));
    })
}

fn marquee(s: &str) -> Effect {
    let s = txt(s);
    effect(move |c, t, _| {
        let span = (c.w as i32 + big_width(&s)).max(1);
        let x = c.w as i32 - (t * 25.0) as i32 % span;
        big_text(c, x, c.cy() - 2, &s, '█', |_, _, _| Some(GOLD));
    })
}

fn fade_in(s: &str) -> Effect {
    let s = txt(s);
    let cycle = s.chars().count() as f64 * 0.25 + 3.5;
    effect(move |c, t, _| {
        let tt = t % cycle;
        let out = 1.0 - ((tt - (cycle - 1.0)) / 0.8).clamp(0.0, 1.0);
        let (x, y) = origin(c, &s);
        big_text(c, x, y, &s, '█', |i, _, _| {
            let a = ((tt - i as f64 * 0.25) / 0.6).clamp(0.0, 1.0) * out;
            (a > 0.03).then(|| dim(GOLD, a))
        });
    })
}

fn bounce(s: &str) -> Effect {
    let s = txt(s);
    effect(move |c, t, _| {
        let (x, y) = origin(c, &s);
        for (i, ch) in s.chars().enumerate() {
            let off = ((t * 3.0 + i as f64 * 0.45).sin().abs() * 4.0).round() as i32;
            let col = hsv(0.05 + i as f64 * 0.03, 0.8, 1.0);
            big_text(c, x + i as i32 * ADVANCE, y + 1 - off, &ch.to_string(), '█', |_, _, _| Some(col));
        }
    })
}

fn shimmer(s: &str) -> Effect {
    let s = txt(s);
    effect(move |c, t, _| {
        let (x, y) = origin(c, &s);
        let band = (t * 30.0) % (big_width(&s) as f64 + 40.0) - 20.0;
        big_text(c, x, y, &s, '█', |_, px, py| {
            let d = ((px - x) as f64 + (py - y) as f64 * 2.0 - band).abs();
            Some(mix((70, 70, 90), (255, 255, 255), (1.0 - d / 4.0).max(0.0)))
        });
    })
}

fn boot_log(s: &str) -> Effect {
    const SVC: &[&str] = &[
        "network manager", "journal daemon", "device manager", "disk encryption", "audio service",
        "display server", "bluetooth stack", "firewall rules", "time sync", "package cache",
        "login service", "graphics driver", "virtual memory", "crash reporter", "print spooler",
        "session bus", "task scheduler", "ssh daemon", "update agent", "power profiles",
    ];
    let title = format!("{} boot sequence", txt(s));
    let mut rng = Rng::new();
    let mut lines: Vec<(String, u8)> = vec![];
    let (mut acc, mut clock) = (0.0, 0.0);
    effect(move |c, _, dt| {
        acc += dt;
        while acc > 0.09 {
            acc -= 0.09;
            clock += rng.range(0.01, 0.4);
            let r = rng.f();
            let st = if r < 0.08 { 1 } else if r < 0.11 { 2 } else { 0 };
            let svc = SVC[rng.below(SVC.len())];
            let msg = match st {
                1 => format!("Waiting for {svc}..."),
                2 => format!("Failed to start {svc}."),
                _ => format!("Started {svc}."),
            };
            lines.push((format!("[{clock:>11.6}] {msg}"), st));
            if lines.len() > 400 {
                lines.drain(..200);
            }
        }
        c.text(0, 0, &title, GOLD);
        let start = lines.len().saturating_sub(c.h.saturating_sub(1));
        for (k, (l, st)) in lines[start..].iter().enumerate() {
            let y = k as i32 + 1;
            let (tag, col) = match st {
                1 => ("[ WAIT ] ", (255, 200, 0)),
                2 => ("[FAILED] ", (255, 70, 70)),
                _ => ("[  OK  ] ", (80, 220, 120)),
            };
            c.text(0, y, tag, col);
            c.text(9, y, l, SOFT);
        }
    })
}

fn hexdump(s: &str) -> Effect {
    let title = format!("hexdump {}.bin", txt(s).to_lowercase());
    let mut rng = Rng::new();
    let mut rows: Vec<(u64, [u8; 16])> = vec![];
    let (mut acc, mut off) = (0.0, 0u64);
    effect(move |c, _, dt| {
        acc += dt;
        while acc > 0.05 {
            acc -= 0.05;
            let mut b = [0u8; 16];
            for x in b.iter_mut() {
                *x = if rng.f() < 0.5 { 32 + rng.below(95) as u8 } else { rng.below(256) as u8 };
            }
            rows.push((off, b));
            off += 16;
            if rows.len() > 400 {
                rows.drain(..200);
            }
        }
        c.text(0, 0, &title, GOLD);
        let start = rows.len().saturating_sub(c.h.saturating_sub(1));
        for (k, (o, b)) in rows[start..].iter().enumerate() {
            let y = k as i32 + 1;
            c.text(0, y, &format!("{o:08x}"), (0, 200, 255));
            for (j, &v) in b.iter().enumerate() {
                let col = match v {
                    0 => GRAY,
                    32..=126 => SOFT,
                    _ => (255, 140, 60),
                };
                c.text(10 + j as i32 * 3 + (j >= 8) as i32, y, &format!("{v:02x}"), col);
                let ch = if (32..=126).contains(&v) { v as char } else { '.' };
                c.set(61 + j as i32, y, ch, col);
            }
            c.set(60, y, '|', GRAY);
            c.set(77, y, '|', GRAY);
        }
    })
}

fn neon(s: &str) -> Effect {
    let s = txt(s);
    effect(move |c, t, _| {
        let col = (255, 60, 200);
        let tick = (t * 12.0) as i64;
        if hash(1, tick) % 40 == 0 {
            return; // whole sign blinks off
        }
        let (x, y) = origin(c, &s);
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            big_text(c, x + dx, y + dy, &s, '░', |_, _, _| Some(dim(col, 0.35)));
        }
        big_text(c, x, y, &s, '█', |i, _, _| (hash(i as i64 + 7, tick) % 29 != 0).then_some(col));
    })
}

fn flap(s: &str) -> Effect {
    let s = txt(s);
    effect(move |c, t, _| {
        let tt = t % 6.0;
        let (x, y) = origin(c, &s);
        for (i, ch) in s.chars().enumerate() {
            let lx = x + i as i32 * ADVANCE;
            for yy in -1..6 {
                for xx in -1..7 {
                    c.set(lx + xx, y + yy, '█', (35, 35, 35));
                }
            }
            let up = ch.to_ascii_uppercase();
            let steps = ((tt - i as f64 * 0.15).max(0.0) / 0.04) as usize;
            let (shown, locked) = match ALNUM.iter().position(|&a| a as char == up) {
                Some(ti) => (ALNUM[steps.min(ti)] as char, steps >= ti),
                None => (ch, true),
            };
            let col = if locked { (240, 240, 240) } else { GOLD };
            big_text(c, lx, y, &shown.to_string(), '█', |_, _, _| Some(col));
        }
    })
}

fn explode(s: &str) -> Effect {
    let s = txt(s);
    let pix = big_pixels(&s);
    let mut rng = Rng::new();
    let vel: Vec<(f64, f64)> = pix
        .iter()
        .map(|_| {
            let (a, sp) = (rng.f() * TAU, rng.range(0.4, 1.0));
            (a.cos() * sp * 2.0, a.sin() * sp)
        })
        .collect();
    let bw = big_width(&s);
    effect(move |c, t, _| {
        let tt = t % 6.0;
        let f = if tt < 1.5 {
            0.0
        } else if tt < 2.5 {
            1.0 - (2.5 - tt).powi(3)
        } else if tt < 3.5 {
            1.0
        } else if tt < 5.0 {
            1.0 - smooth((tt - 3.5) / 1.5)
        } else {
            0.0
        };
        let (x0, y0) = ((c.cx() - bw / 2) as f64, (c.cy() - 2) as f64);
        let k = c.h as f64 * 0.8;
        for (&(i, px, py), &(vx, vy)) in pix.iter().zip(&vel) {
            let ch = if f < 0.05 { '█' } else if f < 0.5 { '▓' } else { '*' };
            let (x, y) = (x0 + px as f64 + vx * f * k, y0 + py as f64 + vy * f * k);
            c.set(x.round() as i32, y.round() as i32, ch, hsv(i as f64 * 0.08 + f * 0.3, 0.6 + 0.4 * f, 1.0));
        }
    })
}

fn stopwatch(s: &str) -> Effect {
    let l = s.to_string();
    effect(move |c, t, _| {
        let cs = (t * 100.0) as u64;
        let time = format!("{:02}:{:02}.{:02}", cs / 6000 % 60, cs / 100 % 60, cs % 100);
        let (x, y) = origin(c, &time);
        let blink = t.fract() < 0.5;
        big_text(c, x, y, &time, '█', |i, _, _| Some(if i == 2 { if blink { GOLD } else { GRAY } } else { (240, 240, 240) }));
        if !l.is_empty() {
            c.center(y + 7, &l, SOFT);
        }
    })
}
