use super::V8;
use crate::*;
use std::f64::consts::{PI, TAU};

const fn e(name: &'static str, make: fn(&str) -> Effect) -> Entry {
    Entry { name, kind: Kind::Scene, make }
}

pub fn list() -> Vec<Entry> {
    vec![
        e("fire", fire),
        e("starfield", starfield),
        e("hyperspace", hyperspace),
        e("snow", snow),
        e("rain", rain),
        e("plasma", plasma),
        e("fireworks", fireworks),
        e("tunnel", tunnel),
        e("donut", donut),
        e("cube", cube),
        e("life", life),
        e("ocean", ocean),
        e("metaballs", metaballs),
        e("mandelbrot", mandelbrot),
        e("spiral", spiral),
        e("dna", dna),
        e("radar", radar),
        e("bouncer", bouncer),
        e("aquarium", aquarium),
        e("ecg", ecg),
        e("maze", maze),
        e("swarm", swarm),
    ]
}

/// Cell centre relative to the canvas centre, x halved so circles look round.
fn polar(c: &Canvas, x: usize, y: usize) -> (f64, f64) {
    ((x as f64 - c.w as f64 / 2.0) / 2.0, y as f64 - c.h as f64 / 2.0)
}

fn fire_col(v: f64) -> Rgb {
    if v < 0.35 {
        mix((40, 0, 0), (200, 30, 0), v / 0.35)
    } else if v < 0.65 {
        mix((200, 30, 0), (255, 150, 0), (v - 0.35) / 0.3)
    } else if v < 0.9 {
        mix((255, 150, 0), (255, 240, 80), (v - 0.65) / 0.25)
    } else {
        mix((255, 240, 80), (255, 255, 230), (v - 0.9) / 0.1)
    }
}

fn fire(_: &str) -> Effect {
    let mut rng = Rng::new();
    let (mut buf, mut dims) = (Vec::<f64>::new(), (0, 0));
    effect(move |c, _, _| {
        let (w, h) = (c.w, c.h);
        if dims != (w, h) {
            dims = (w, h);
            buf = vec![0.0; w * h];
        }
        if w == 0 || h == 0 {
            return;
        }
        for x in 0..w {
            buf[(h - 1) * w + x] = 0.8 + rng.f() * 0.2;
        }
        // Average loss per row so flames reach ~60% of the height.
        let decay = 2.0 / (h as f64 * 0.6).max(1.0);
        for y in 1..h {
            for x in 0..w {
                let dst = (x as i64 + 1 - rng.below(3) as i64).clamp(0, w as i64 - 1) as usize;
                buf[(y - 1) * w + dst] = (buf[y * w + x] - rng.f() * decay).max(0.0);
            }
        }
        for (i, &v) in buf.iter().enumerate() {
            if v > 0.04 {
                c.set((i % w) as i32, (i / w) as i32, ramp(v), fire_col(v));
            }
        }
    })
}

fn starfield(_: &str) -> Effect {
    let mut rng = Rng::new();
    let mut st: Vec<(f64, f64, f64)> = (0..400).map(|_| (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.f())).collect();
    effect(move |c, _, dt| {
        let (cx, cy) = (c.w as f64 / 2.0, c.h as f64 / 2.0);
        for s in st.iter_mut() {
            s.2 -= dt * 0.35;
            if s.2 <= 0.02 {
                *s = (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), 1.0);
            }
            let ch = if s.2 < 0.25 { '@' } else if s.2 < 0.5 { '*' } else if s.2 < 0.75 { '+' } else { '.' };
            let g = (60.0 + 195.0 * (1.0 - s.2)) as u8;
            c.set((cx + s.0 / s.2 * cx) as i32, (cy + s.1 / s.2 * cy) as i32, ch, (g, g, g));
        }
    })
}

fn hyperspace(_: &str) -> Effect {
    let mut rng = Rng::new();
    let mut st: Vec<[f64; 3]> = (0..220).map(|_| [rng.f() * TAU, rng.range(0.02, 1.2), rng.range(0.6, 1.6)]).collect();
    effect(move |c, _, dt| {
        let (cx, cy) = (c.w as f64 / 2.0, c.h as f64 / 2.0);
        let r = cy.max(cx / 2.0) * 1.2;
        for s in st.iter_mut() {
            s[1] += s[1] * s[2] * dt * 1.4 + dt * 0.02;
            if s[1] > 1.5 {
                *s = [rng.f() * TAU, rng.range(0.02, 0.1), rng.range(0.6, 1.6)];
            }
            let (ca, sa) = (s[0].cos(), s[0].sin());
            let (r0, r1) = (s[1] * r * 0.75, s[1] * r);
            let g = (50.0 + 205.0 * s[1].min(1.0)) as u8;
            let p = |r: f64| ((cx + ca * r * 2.0) as i32, (cy + sa * r) as i32);
            let ((x0, y0), (x1, y1)) = (p(r0), p(r1));
            c.line(x0, y0, x1, y1, None, (g, g, 255));
        }
    })
}

fn snow(_: &str) -> Effect {
    let mut rng = Rng::new();
    let (mut flakes, mut ground) = (Vec::<[f64; 4]>::new(), Vec::<f64>::new());
    effect(move |c, t, dt| {
        let (w, h) = (c.w, c.h);
        if ground.len() != w {
            ground = vec![0.0; w];
            flakes.clear();
        }
        if w == 0 {
            return;
        }
        let (wf, hf) = (w as f64, h as f64);
        while flakes.len() < (w * h / 18).max(1) {
            flakes.push([rng.f() * wf, -rng.f() * hf, rng.range(2.0, 6.0), rng.f() * TAU]);
        }
        for f in flakes.iter_mut() {
            f[1] += f[2] * dt;
            f[0] = (f[0] + (t * 1.3 + f[3]).sin() * dt * 1.5).rem_euclid(wf);
            let col = (f[0] as usize).min(w - 1);
            if f[1] >= hf - ground[col] {
                ground[col] += 0.1;
                ground[(col + 1) % w] += 0.04;
                ground[(col + w - 1) % w] += 0.04;
                *f = [rng.f() * wf, -1.0, rng.range(2.0, 6.0), rng.f() * TAU];
                continue;
            }
            let ch = if f[2] > 4.5 { '*' } else if f[2] > 3.0 { '+' } else { '.' };
            c.set(f[0] as i32, f[1] as i32, ch, (230, 240, 255));
        }
        if ground.iter().cloned().fold(0.0, f64::max) > hf * 0.35 {
            ground.fill(0.0);
        }
        for (x, &g) in ground.iter().enumerate() {
            let full = g.floor() as i32;
            for k in 0..full {
                c.set(x as i32, h as i32 - 1 - k, '█', (220, 230, 245));
            }
            let frac = g - g.floor();
            if frac > 0.12 {
                c.set(x as i32, h as i32 - 1 - full, V8[(frac * 8.0) as usize], (220, 230, 245));
            }
        }
    })
}

fn rain(_: &str) -> Effect {
    let mut rng = Rng::new();
    let (mut drops, mut splash) = (Vec::<[f64; 3]>::new(), Vec::<(f64, f64)>::new());
    effect(move |c, _, dt| {
        let (w, h) = (c.w as f64, c.h as f64);
        while drops.len() < (c.w * c.h / 30).max(1) {
            drops.push([rng.f() * w, -rng.f() * h, rng.range(15.0, 30.0)]);
        }
        for d in drops.iter_mut() {
            d[1] += d[2] * dt;
            d[0] = (d[0] + d[2] * dt * 0.25).rem_euclid(w.max(1.0));
            if d[1] >= h - 1.0 {
                splash.push((d[0], 0.25));
                *d = [rng.f() * w, -rng.f() * 4.0, rng.range(15.0, 30.0)];
            }
            c.set(d[0] as i32, d[1] as i32, '\\', dim((90, 140, 255), d[2] / 30.0));
        }
        for s in splash.iter_mut() {
            s.1 -= dt;
            let (x, y) = (s.0 as i32, c.h as i32 - 1);
            if s.1 > 0.15 {
                c.set(x, y, 'o', (150, 190, 255));
            } else {
                c.set(x - 1, y, '.', (120, 160, 255));
                c.set(x + 1, y, '.', (120, 160, 255));
            }
        }
        splash.retain(|s| s.1 > 0.0);
    })
}

fn plasma(_: &str) -> Effect {
    effect(|c, t, _| {
        for y in 0..c.h {
            for x in 0..c.w {
                let (fx, fy) = (x as f64 / 8.0, y as f64 / 4.0);
                let v = (fx + t).sin() + ((fy + t) / 2.0).sin() + ((fx + fy + t) / 2.0).sin() + ((fx * fx + fy * fy).sqrt() + t).sin();
                let v = (v + 4.0) / 8.0;
                c.set(x as i32, y as i32, ramp(v), hsv(v + t * 0.1, 0.8, 1.0));
            }
        }
    })
}

struct Spark {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    life: f64,
    col: Rgb,
    rocket: bool,
}

fn fireworks(_: &str) -> Effect {
    let mut rng = Rng::new();
    let (mut ps, mut next) = (Vec::<Spark>::new(), 0.0);
    effect(move |c, t, dt| {
        let (w, h) = (c.w as f64, c.h as f64);
        let g = h * 1.2;
        if t >= next {
            next = t + rng.range(0.3, 0.9);
            let rise = rng.range(0.5, 0.8) * h;
            ps.push(Spark {
                x: rng.range(w * 0.15, w * 0.85),
                y: h,
                vx: rng.range(-3.0, 3.0),
                vy: -(2.0 * g * rise).sqrt(),
                life: 1.0,
                col: hsv(rng.f(), 0.7, 1.0),
                rocket: true,
            });
        }
        let mut born = vec![];
        for p in ps.iter_mut() {
            if p.rocket {
                p.vy += g * dt;
            } else {
                p.vy += g * 0.25 * dt;
                p.vx *= 1.0 - dt * 0.8;
                p.vy *= 1.0 - dt * 0.8;
                p.life -= dt * 0.7;
            }
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            if p.rocket && p.vy >= 0.0 {
                p.life = 0.0;
                for k in 0..60 {
                    let a = k as f64 / 60.0 * TAU;
                    let sp = rng.range(0.4, 1.0) * h * 0.5;
                    born.push(Spark { x: p.x, y: p.y, vx: a.cos() * sp * 2.0, vy: a.sin() * sp, life: 1.0, col: p.col, rocket: false });
                }
            }
        }
        ps.retain(|p| p.life > 0.0 && p.y < h + 2.0);
        ps.extend(born);
        for p in &ps {
            let (ch, col) = if p.rocket {
                ('|', (255, 200, 120))
            } else {
                let ch = if p.life > 0.7 { '@' } else if p.life > 0.45 { '*' } else if p.life > 0.2 { '+' } else { '.' };
                (ch, dim(p.col, p.life.max(0.2)))
            };
            c.set(p.x as i32, p.y as i32, ch, col);
        }
    })
}

fn tunnel(_: &str) -> Effect {
    effect(|c, t, _| {
        for y in 0..c.h {
            for x in 0..c.w {
                let (dx, dy) = polar(c, x, y);
                let r = dx.hypot(dy).max(0.3);
                let b = (r / (c.h as f64 * 0.6)).min(1.0);
                if b < 0.08 {
                    continue;
                }
                let (u, v) = (8.0 / r + t * 2.0, dy.atan2(dx) / PI * 4.0 + t * 0.25);
                let chk = ((u.floor() + v.floor()) as i64).rem_euclid(2) == 0;
                c.set(x as i32, y as i32, ramp(if chk { b } else { b * 0.35 }), hsv(u * 0.03, 0.6, 0.4 + 0.6 * b));
            }
        }
    })
}

fn donut(_: &str) -> Effect {
    const LUM: &[u8] = b".,-~:;=!*#$@";
    let mut zbuf: Vec<f64> = vec![];
    effect(move |c, t, _| {
        let (w, h) = (c.w, c.h);
        zbuf.clear();
        zbuf.resize(w * h, 0.0);
        let (ca, sa, cb, sb) = (t.cos(), t.sin(), (t * 0.5).cos(), (t * 0.5).sin());
        let (r1, r2, k2) = (1.0, 2.0, 5.0);
        let k1 = (h as f64).min(w as f64 / 2.0) * k2 * 3.0 / (8.0 * (r1 + r2));
        let mut th: f64 = 0.0;
        while th < TAU {
            let (ct, st) = (th.cos(), th.sin());
            let mut ph: f64 = 0.0;
            while ph < TAU {
                let (cp, sp) = (ph.cos(), ph.sin());
                let (ox, oy) = (r2 + r1 * ct, r1 * st);
                let x = ox * (cb * cp + sa * sb * sp) - oy * ca * sb;
                let y = ox * (sb * cp - sa * cb * sp) + oy * ca * cb;
                let ooz = 1.0 / (k2 + ca * ox * sp + oy * sa);
                let xp = (w as f64 / 2.0 + k1 * ooz * x * 2.0) as i32;
                let yp = (h as f64 / 2.0 - k1 * ooz * y) as i32;
                let l = cp * ct * sb - ca * ct * sp - sa * st + cb * (ca * st - ct * sa * sp);
                if l > 0.0 && xp >= 0 && yp >= 0 && (xp as usize) < w && (yp as usize) < h {
                    let i = yp as usize * w + xp as usize;
                    if ooz > zbuf[i] {
                        zbuf[i] = ooz;
                        let ch = LUM[((l * 8.0) as usize).min(LUM.len() - 1)] as char;
                        c.set(xp, yp, ch, hsv(0.08 - l * 0.03, 0.75, 0.35 + l * 0.46));
                    }
                }
                ph += 0.02;
            }
            th += 0.07;
        }
    })
}

fn cube(_: &str) -> Effect {
    effect(|c, t, _| {
        let (ax, ay, az) = (t * 0.7, t * 0.9, t * 0.4);
        let s = (c.h as f64 * 0.5).min(c.w as f64 / 4.0);
        let (cx, cy) = (c.w as f64 / 2.0, c.h as f64 / 2.0);
        let pts: Vec<(i32, i32, f64)> = (0..8)
            .map(|i| {
                let b = |bit: i32| if i & bit != 0 { 1.0 } else { -1.0 };
                let (x, y, z) = (b(1), b(2), b(4));
                let (y, z) = (y * ax.cos() - z * ax.sin(), y * ax.sin() + z * ax.cos());
                let (x, z) = (x * ay.cos() + z * ay.sin(), -x * ay.sin() + z * ay.cos());
                let (x, y) = (x * az.cos() - y * az.sin(), x * az.sin() + y * az.cos());
                let z = z + 3.5;
                ((cx + x / z * s * 2.0) as i32, (cy + y / z * s) as i32, z)
            })
            .collect();
        for i in 0..8 {
            for bit in [1, 2, 4] {
                if i & bit == 0 {
                    let (a, b) = (pts[i], pts[i | bit]);
                    let near = ((5.23 - (a.2 + b.2) / 2.0) / 3.46).clamp(0.0, 1.0);
                    c.line(a.0, a.1, b.0, b.1, None, dim((0, 220, 255), 0.35 + 0.65 * near));
                }
            }
        }
        for p in &pts {
            c.set(p.0, p.1, '@', (255, 255, 255));
        }
    })
}

fn life(_: &str) -> Effect {
    let mut rng = Rng::new();
    let (mut g, mut dims, mut acc, mut generation) = (Vec::<u16>::new(), (0, 0), 0.0, 0);
    effect(move |c, _, dt| {
        let (w, h) = (c.w, c.h);
        if dims != (w, h) || generation > 500 {
            dims = (w, h);
            g = (0..w * h).map(|_| (rng.f() < 0.3) as u16).collect();
            generation = 0;
        }
        if w == 0 || h == 0 {
            return;
        }
        acc += dt;
        while acc >= 0.07 {
            acc -= 0.07;
            generation += 1;
            let old = g.clone();
            for y in 0..h {
                for x in 0..w {
                    let mut n = 0;
                    for dy in [h - 1, 0, 1] {
                        for dx in [w - 1, 0, 1] {
                            if (dx, dy) != (0, 0) && old[(y + dy) % h * w + (x + dx) % w] > 0 {
                                n += 1;
                            }
                        }
                    }
                    let i = y * w + x;
                    g[i] = match (old[i] > 0, n) {
                        (true, 2 | 3) => old[i].saturating_add(1),
                        (false, 3) => 1,
                        _ => 0,
                    };
                }
            }
        }
        for (i, &age) in g.iter().enumerate() {
            if age > 0 {
                let col = hsv(0.15 + age.min(80) as f64 / 80.0 * 0.5, 0.8, 1.0);
                c.set((i % w) as i32, (i / w) as i32, '█', col);
            }
        }
    })
}

fn ocean(_: &str) -> Effect {
    effect(|c, t, _| {
        let (w, h) = (c.w as i32, c.h as i32);
        let hz = (h as f64 * 0.45) as i32;
        let (mx, my) = (w as f64 * 0.75, h as f64 * 0.18);
        for y in 0..hz {
            for x in 0..w {
                let (dx, dy) = ((x as f64 - mx) / 2.0, y as f64 - my);
                if dx * dx + dy * dy < 4.0 {
                    c.set(x, y, '█', (240, 240, 210));
                } else if hash(x as i64, y as i64) % 61 == 0 {
                    let tw = (t * 2.0 + (hash(y as i64, x as i64) % 100) as f64).sin() * 0.5 + 0.5;
                    c.set(x, y, if tw > 0.7 { '*' } else { '.' }, dim((255, 255, 255), 0.3 + 0.7 * tw));
                }
            }
        }
        for x in 0..w {
            let xf = x as f64;
            let surf = hz as f64 + (xf * 0.15 + t * 1.5).sin() + (xf * 0.05 - t * 0.7).sin() * 1.2;
            for y in (surf.ceil() as i32).max(0)..h {
                let d = (y - hz) as f64 / (h - hz).max(1) as f64;
                let v = (xf * 0.3 + y as f64 * 1.7 - t * 2.0).sin() * 0.5 + 0.5;
                let ch = if y as f64 - surf < 1.0 || v > 0.8 {
                    '~'
                } else if v > 0.55 {
                    '-'
                } else if v > 0.42 {
                    '.'
                } else {
                    continue;
                };
                let moonlit = (xf - mx).abs() < 3.0 + d * 8.0 && v > 0.55;
                c.set(x, y, ch, if moonlit { (230, 230, 190) } else { mix((120, 200, 255), (0, 40, 110), d) });
            }
        }
    })
}

fn metaballs(_: &str) -> Effect {
    effect(|c, t, _| {
        let (cx, cy) = (c.w as f64 / 2.0, c.h as f64 / 2.0);
        let rad = (c.h as f64 * 0.18).max(1.0);
        let balls: Vec<(f64, f64)> = (0..5)
            .map(|i| {
                let f = i as f64;
                (cx + (t * (0.4 + f * 0.13) + f * 1.7).sin() * cx * 0.6, cy + (t * (0.5 + f * 0.11) + f * 2.3).cos() * cy * 0.6)
            })
            .collect();
        for y in 0..c.h {
            for x in 0..c.w {
                let s: f64 = balls
                    .iter()
                    .map(|&(bx, by)| {
                        let (dx, dy) = ((x as f64 - bx) / 2.0, y as f64 - by);
                        rad * rad / (dx * dx + dy * dy + 0.01)
                    })
                    .sum();
                if s > 1.0 {
                    let ch = if s > 2.2 { '█' } else if s > 1.6 { '▓' } else if s > 1.2 { '▒' } else { '░' };
                    c.set(x as i32, y as i32, ch, mix((255, 80, 0), (255, 220, 80), (s - 1.0) / 2.0));
                }
            }
        }
    })
}

fn mandelbrot(_: &str) -> Effect {
    effect(|c, t, _| {
        let (w, h) = (c.w as f64, c.h as f64);
        let tt = t % 24.0;
        let sx = 3.0 * 0.6f64.powf(tt) / w.max(1.0);
        let max = (40.0 + tt * 7.0) as u32;
        let (ox, oy) = (-0.743_643_887_037_151, 0.131_825_904_205_330);
        for y in 0..c.h {
            for x in 0..c.w {
                let (x0, y0) = (ox + (x as f64 - w / 2.0) * sx, oy + (y as f64 - h / 2.0) * sx * 2.0);
                let (mut zx, mut zy, mut i) = (0.0f64, 0.0f64, 0);
                while zx * zx + zy * zy < 4.0 && i < max {
                    (zx, zy) = (zx * zx - zy * zy + x0, 2.0 * zx * zy + y0);
                    i += 1;
                }
                if i < max {
                    let f = i as f64 / 24.0;
                    c.set(x as i32, y as i32, ramp(0.35 + f.fract() * 0.65), hsv(f * 0.5 + t * 0.02, 0.8, 1.0));
                }
            }
        }
    })
}

fn spiral(_: &str) -> Effect {
    effect(|c, t, _| {
        let fade = (c.h as f64 * 1.25).max(1.0);
        for y in 0..c.h {
            for x in 0..c.w {
                let (dx, dy) = polar(c, x, y);
                let r = dx.hypot(dy);
                let v = (dy.atan2(dx) * 3.0 - (r + 1.0).ln() * 5.0 + t * 3.0).sin();
                if v > 0.2 {
                    let col = hsv(r * 0.02 - t * 0.1, 0.7, (1.0 - r / fade).max(0.3));
                    c.set(x as i32, y as i32, ramp(0.3 + (v - 0.2) / 0.8 * 0.7), col);
                }
            }
        }
    })
}

fn dna(_: &str) -> Effect {
    const PAIRS: [(Rgb, Rgb); 4] = [
        ((255, 90, 90), (90, 200, 255)),
        ((90, 200, 255), (255, 90, 90)),
        ((120, 230, 120), (255, 200, 60)),
        ((255, 200, 60), (120, 230, 120)),
    ];
    effect(|c, t, _| {
        let cx = c.w as f64 / 2.0;
        let amp = (c.w as f64 / 4.0).min(14.0);
        let (c1, c2) = ((0, 220, 255), (255, 80, 200));
        for y in 0..c.h as i32 {
            let ph = y as f64 * 0.35 + t * 2.0;
            let (x1, x2) = (cx + ph.sin() * amp, cx - ph.sin() * amp);
            if y % 2 == 0 {
                let (l, r) = (x1.min(x2) as i32, x1.max(x2) as i32);
                let (ca, cb) = PAIRS[(hash(y as i64, 1) % 4) as usize];
                for x in l + 1..r {
                    c.set(x, y, '=', dim(if x < (l + r) / 2 { ca } else { cb }, 0.6));
                }
            }
            if ph.cos() > 0.0 {
                c.set(x2 as i32, y, 'o', dim(c2, 0.45));
                c.set(x1 as i32, y, 'O', c1);
            } else {
                c.set(x1 as i32, y, 'o', dim(c1, 0.45));
                c.set(x2 as i32, y, 'O', c2);
            }
        }
    })
}

fn radar(_: &str) -> Effect {
    effect(|c, t, _| {
        let (cx, cy) = (c.w as f64 / 2.0, c.h as f64 / 2.0);
        let r = (cy - 1.0).min(cx / 2.0 - 1.0).max(1.0);
        let sweep = (t * 1.8).rem_euclid(TAU);
        for y in 0..c.h {
            for x in 0..c.w {
                let (dx, dy) = polar(c, x, y);
                let d = dx.hypot(dy);
                if d > r + 0.5 {
                    continue;
                }
                let lag = (sweep - dy.atan2(dx)).rem_euclid(TAU);
                if lag < 1.2 {
                    let b = 1.0 - lag / 1.2;
                    let col = (0, (60.0 + 195.0 * b) as u8, (30.0 + 50.0 * b) as u8);
                    c.set(x as i32, y as i32, ['░', '▒', '▓'][((b * 2.99) as usize).min(2)], col);
                } else if (d - r).abs() < 0.5 || (d - r * 0.66).abs() < 0.3 || (d - r * 0.33).abs() < 0.3 || dx.abs() < 0.3 || dy.abs() < 0.5 {
                    c.set(x as i32, y as i32, '·', (0, 110, 50));
                }
            }
        }
        let seed = (t / 20.0) as i64;
        for k in 0..6 {
            let ang = (hash(k, seed) % 6283) as f64 / 1000.0;
            let dist = 0.15 + (hash(k + 10, seed) % 800) as f64 / 1000.0;
            let b = 1.0 - (sweep - ang).rem_euclid(TAU) / TAU;
            if b > 0.25 {
                c.set((cx + ang.cos() * dist * r * 2.0) as i32, (cy + ang.sin() * dist * r) as i32, '●', dim((140, 255, 140), b));
            }
        }
    })
}

fn bouncer(s: &str) -> Effect {
    let s = if s.is_empty() { "TERMANIM" } else { s };
    let n = s.chars().count();
    let rows = [format!("╭{}╮", "─".repeat(n + 2)), format!("│ {s} │"), format!("╰{}╯", "─".repeat(n + 2))];
    let bw = (n + 4) as f64;
    let (mut x, mut y, mut vx, mut vy, mut hue) = (0.0, 0.0, 14.0f64, 7.0f64, 0.1);
    effect(move |c, _, dt| {
        x += vx * dt;
        y += vy * dt;
        let (mw, mh) = ((c.w as f64 - bw).max(0.0), (c.h as f64 - 3.0).max(0.0));
        if x <= 0.0 || x >= mw {
            x = x.clamp(0.0, mw);
            vx = if x <= 0.0 { vx.abs() } else { -vx.abs() };
            hue += 0.17;
        }
        if y <= 0.0 || y >= mh {
            y = y.clamp(0.0, mh);
            vy = if y <= 0.0 { vy.abs() } else { -vy.abs() };
            hue += 0.17;
        }
        let col = hsv(hue, 0.7, 1.0);
        for (k, r) in rows.iter().enumerate() {
            c.text(x as i32, y as i32 + k as i32, r, col);
        }
    })
}

struct Fish {
    x: f64,
    y: f64,
    v: f64,
    k: usize,
    col: Rgb,
}

fn aquarium(_: &str) -> Effect {
    const RIGHT: [&str; 4] = ["><>", "><(((º>", "><=>", "><_>"];
    const LEFT: [&str; 4] = ["<><", "<º)))><", "<=><", "<_><"];
    let mut rng = Rng::new();
    let (mut fish, mut bubbles, mut dims, mut acc) = (Vec::<Fish>::new(), Vec::<(f64, f64)>::new(), (0, 0), 0.0);
    effect(move |c, t, dt| {
        let (w, h) = (c.w as f64, c.h as f64);
        if dims != (c.w, c.h) {
            dims = (c.w, c.h);
            let n = (c.w * c.h / 160).clamp(3, 24);
            fish = (0..n)
                .map(|_| {
                    let dir = if rng.f() < 0.5 { 1.0 } else { -1.0 };
                    Fish { x: rng.f() * w, y: rng.range(1.0, (h - 4.0).max(1.0)), v: rng.range(3.0, 10.0) * dir, k: rng.below(4), col: hsv(rng.f(), 0.7, 1.0) }
                })
                .collect();
            bubbles.clear();
        }
        acc += dt;
        while acc > 0.25 {
            acc -= 0.25;
            bubbles.push((rng.f() * w, h - 2.0));
        }
        let bottom = c.h as i32 - 1;
        for x in 0..c.w as i32 {
            c.set(x, bottom, '▒', (150, 130, 80));
        }
        let mut x = 3;
        while x < c.w as i32 {
            for k in 0..3 + (hash(x as i64, 7) % 4) as i32 {
                let sway = ((t * 1.5 + k as f64 * 0.7 + x as f64).sin() > 0.0) as i32;
                c.set(x + sway, bottom - 1 - k, if sway == 1 { ')' } else { '(' }, (40, 180, 80));
            }
            x += 7 + (hash(x as i64, 3) % 6) as i32;
        }
        for b in bubbles.iter_mut() {
            b.1 -= dt * 3.0;
            b.0 += (t * 3.0 + b.1).sin() * dt;
            let up = 1.0 - b.1 / h;
            c.set(b.0 as i32, b.1 as i32, if up < 0.3 { '.' } else if up < 0.7 { 'o' } else { 'O' }, (150, 200, 255));
        }
        bubbles.retain(|b| b.1 > 0.0);
        for f in fish.iter_mut() {
            f.x += f.v * dt;
            let s = if f.v > 0.0 { RIGHT[f.k] } else { LEFT[f.k] };
            let len = s.chars().count() as f64;
            if f.v > 0.0 && f.x > w {
                f.x = -len;
            }
            if f.v < 0.0 && f.x < -len {
                f.x = w;
            }
            c.text(f.x.floor() as i32, f.y as i32, s, f.col);
        }
    })
}

/// One heartbeat (P wave, QRS spike, T wave) over phase 0..1.
fn beat(p: f64) -> f64 {
    let p = p.rem_euclid(1.0);
    let g = |c: f64, w: f64, a: f64| a * (-((p - c) / w).powi(2)).exp();
    g(0.15, 0.03, 0.12) + g(0.30, 0.01, -0.15) + g(0.33, 0.012, 1.0) + g(0.36, 0.012, -0.25) + g(0.6, 0.05, 0.25)
}

fn ecg(s: &str) -> Effect {
    let l = s.to_string();
    effect(move |c, t, _| {
        let (cy, amp) = (c.h as f64 * 0.55, c.h as f64 * 0.4);
        let w = c.w;
        let mut prev: Option<(i32, i32)> = None;
        for x in 0..w {
            let ts = t - (w - 1 - x) as f64 * 0.02;
            let y = (cy - beat(ts * 1.2) * amp) as i32;
            let b = x as f64 / w as f64;
            let col = (0, (60.0 + 195.0 * b) as u8, (30.0 + 50.0 * b) as u8);
            match prev {
                Some((px, py)) => c.line(px, py, x as i32, y, None, col),
                None => c.set(x as i32, y, '-', col),
            }
            prev = Some((x as i32, y));
        }
        if let Some((x, y)) = prev {
            c.set(x, y, '●', (255, 255, 255));
        }
        c.text(1, 0, "HR 72 BPM", (0, 255, 120));
        c.text(1, 1, &l, (200, 200, 200));
    })
}

struct Maze {
    mw: usize,
    mh: usize,
    open: Vec<bool>,
    seen: Vec<bool>,
    stack: Vec<(usize, usize)>,
    done: Option<f64>,
}

impl Maze {
    fn new(w: usize, h: usize) -> Self {
        let (mw, mh) = ((w.saturating_sub(1) / 2).max(1), (h.saturating_sub(1) / 2).max(1));
        let mut m = Maze { mw, mh, open: vec![false; (2 * mw + 1) * (2 * mh + 1)], seen: vec![false; mw * mh], stack: vec![(0, 0)], done: None };
        m.seen[0] = true;
        m.carve(1, 1);
        m
    }

    fn carve(&mut self, gx: usize, gy: usize) {
        self.open[gy * (2 * self.mw + 1) + gx] = true;
    }

    /// One step of a randomized depth-first search.
    fn step(&mut self, rng: &mut Rng) {
        let Some(&(i, j)) = self.stack.last() else { return };
        let mut nb = vec![];
        if i > 0 {
            nb.push((i - 1, j));
        }
        if i + 1 < self.mw {
            nb.push((i + 1, j));
        }
        if j > 0 {
            nb.push((i, j - 1));
        }
        if j + 1 < self.mh {
            nb.push((i, j + 1));
        }
        nb.retain(|&(a, b)| !self.seen[b * self.mw + a]);
        if nb.is_empty() {
            self.stack.pop();
            return;
        }
        let (ni, nj) = nb[rng.below(nb.len())];
        self.seen[nj * self.mw + ni] = true;
        self.carve(i + ni + 1, j + nj + 1);
        self.carve(2 * ni + 1, 2 * nj + 1);
        self.stack.push((ni, nj));
    }
}

fn maze(_: &str) -> Effect {
    let mut rng = Rng::new();
    let (mut m, mut dims, mut acc) = (None::<Maze>, (0, 0), 0.0);
    effect(move |c, t, dt| {
        let expired = m.as_ref().is_some_and(|m| m.done.is_some_and(|d| t - d > 2.5));
        if dims != (c.w, c.h) || expired || m.is_none() {
            dims = (c.w, c.h);
            m = Some(Maze::new(c.w, c.h));
        }
        let Some(mz) = m.as_mut() else { return };
        // About 8 seconds per maze whatever the screen size.
        acc += dt * (mz.mw * mz.mh) as f64 * 2.0 / 8.0;
        while acc >= 1.0 {
            acc -= 1.0;
            mz.step(&mut rng);
        }
        if mz.stack.is_empty() && mz.done.is_none() {
            mz.done = Some(t);
        }
        let gw = 2 * mz.mw + 1;
        let (ox, oy) = ((c.w as i32 - gw as i32) / 2, (c.h as i32 - (2 * mz.mh + 1) as i32) / 2);
        for (i, &open) in mz.open.iter().enumerate() {
            if !open {
                c.set(ox + (i % gw) as i32, oy + (i / gw) as i32, '█', (45, 55, 90));
            }
        }
        let mut prev: Option<(usize, usize)> = None;
        for &(i, j) in &mz.stack {
            c.set(ox + 2 * i as i32 + 1, oy + 2 * j as i32 + 1, '·', (0, 180, 255));
            if let Some((pi, pj)) = prev {
                c.set(ox + (i + pi + 1) as i32, oy + (j + pj + 1) as i32, '·', (0, 180, 255));
            }
            prev = Some((i, j));
        }
        if let Some((i, j)) = prev {
            c.set(ox + 2 * i as i32 + 1, oy + 2 * j as i32 + 1, '@', (255, 214, 0));
        }
    })
}

fn swarm(_: &str) -> Effect {
    let mut rng = Rng::new();
    let (mut ps, mut dims) = (Vec::<[f64; 4]>::new(), (0, 0));
    effect(move |c, t, dt| {
        let (w, h) = (c.w as f64, c.h as f64);
        if dims != (c.w, c.h) {
            dims = (c.w, c.h);
            ps = (0..160).map(|_| [rng.f() * w, rng.f() * h, 0.0, 0.0]).collect();
        }
        let (tx, ty) = (w / 2.0 + (t * 0.7).sin() * w * 0.35, h / 2.0 + (t * 1.13).sin() * h * 0.35);
        let n = ps.len() as f64;
        for (i, p) in ps.iter_mut().enumerate() {
            let ax = (tx - p[0]) * 1.5 + rng.range(-1.0, 1.0) * w * 0.3;
            let ay = (ty - p[1]) * 1.5 + rng.range(-1.0, 1.0) * h * 0.3;
            p[2] = (p[2] + ax * dt) * (1.0 - dt * 0.9);
            p[3] = (p[3] + ay * dt) * (1.0 - dt * 0.9);
            p[0] += p[2] * dt;
            p[1] += p[3] * dt;
            let sp = (p[2] * p[2] / 4.0 + p[3] * p[3]).sqrt() / h.max(1.0);
            let ch = if sp > 0.8 { '#' } else if sp > 0.4 { '*' } else if sp > 0.15 { '+' } else { '.' };
            c.set(p[0] as i32, p[1] as i32, ch, hsv(i as f64 / n * 0.35 + t * 0.05, 0.7, 1.0));
        }
        c.set(tx as i32, ty as i32, '@', (255, 255, 255));
    })
}
