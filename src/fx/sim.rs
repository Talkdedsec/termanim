//! Scenes built on the particle world and small simulations.

use crate::physics::{Attractor, Particle, World};
use crate::*;
use std::f64::consts::{PI, TAU};

const fn e(name: &'static str, make: fn(&str) -> Effect) -> Entry {
    Entry { name, kind: Kind::Physics, make }
}

pub fn list() -> Vec<Entry> {
    vec![
        e("fountain", fountain),
        e("vortex", vortex),
        e("galaxy", galaxy),
        e("balls", balls),
        e("sand", sand),
        e("smoke", smoke),
        e("magnets", magnets),
        e("cloth", cloth),
    ]
}

fn fit(w: &mut World, c: &Canvas) {
    w.w = c.w as f64;
    w.h = c.h as f64;
}

fn fountain(_: &str) -> Effect {
    let mut rng = Rng::new();
    let mut w = World { gravity: 30.0, drag: 0.2, bounce: Some(0.45), ..Default::default() };
    let mut acc = 0.0;
    effect(move |c, t, dt| {
        fit(&mut w, c);
        acc += dt;
        let v = (2.0 * 30.0 * w.h * 0.8).sqrt();
        while acc > 1.0 / 240.0 {
            acc -= 1.0 / 240.0;
            let a = -PI / 2.0 + rng.range(-0.22, 0.22) + (t * 0.8).sin() * 0.15;
            let sp = v * rng.range(0.85, 1.05);
            w.ps.push(Particle::new(w.w / 2.0, w.h - 1.0, a.cos() * sp * 2.0, a.sin() * sp, 4.0, (0, 0, 0)));
        }
        w.step(dt);
        for p in &w.ps {
            let s = (p.speed() / v).min(1.0);
            let ch = if s > 0.6 { '|' } else if s > 0.3 { '*' } else if s > 0.1 { 'o' } else { '.' };
            c.set(p.x as i32, p.y as i32, ch, dim(mix((40, 120, 255), (220, 240, 255), s), 1.0 - p.fade() * 0.7));
        }
    })
}

fn vortex(_: &str) -> Effect {
    let mut rng = Rng::new();
    let mut w = World { drag: 0.25, ..Default::default() };
    effect(move |c, t, dt| {
        fit(&mut w, c);
        let (cx, cy) = (w.w / 2.0, w.h / 2.0);
        w.attractors = vec![Attractor { x: cx + (t * 0.5).sin() * cx * 0.2, y: cy, strength: 260.0, swirl: 420.0 }];
        while w.ps.len() < 500 {
            let a = rng.f() * TAU;
            let r = cx.max(cy) * rng.range(0.8, 1.1);
            w.ps.push(Particle::new(cx + a.cos() * r, cy + a.sin() * r / 2.0, 0.0, 0.0, f64::INFINITY, hsv(rng.f(), 0.7, 1.0)));
        }
        w.step(dt);
        let core = w.attractors[0];
        // Swallowed particles respawn at the rim.
        w.ps.retain(|p| ((p.x - core.x) / 2.0).hypot(p.y - core.y) > 1.2);
        for p in &w.ps {
            let s = (p.speed() / 30.0).min(1.0);
            let ch = if s > 0.66 { '*' } else if s > 0.33 { '+' } else { '.' };
            c.set(p.x as i32, p.y as i32, ch, mix(dim(p.col, 0.5), (255, 255, 255), s * 0.6));
        }
        c.set(core.x as i32, core.y as i32, '@', (255, 255, 255));
    })
}

fn galaxy(_: &str) -> Effect {
    let mut rng = Rng::new();
    let mut w = World::default();
    let mut dims = (0, 0);
    effect(move |c, _, dt| {
        fit(&mut w, c);
        let (cx, cy) = (w.w / 2.0, w.h / 2.0);
        let g = 300.0;
        if dims != (c.w, c.h) {
            dims = (c.w, c.h);
            let rmax = (cx / 2.0).min(cy) * 0.95;
            w.attractors = vec![Attractor { x: cx, y: cy, strength: g, swirl: 0.0 }];
            w.ps = (0..700)
                .map(|k| {
                    let r = (rng.f().powf(0.7) * rmax).max(1.0);
                    let a = (k % 2) as f64 * PI + r * 0.35 + rng.range(-0.35, 0.35);
                    // Circular orbit speed for the softened 1/d² pull.
                    let v = (g * r * r / (r * r + 1.0).powf(1.5)).sqrt();
                    let col = mix((255, 240, 200), if k % 2 == 0 { (90, 140, 255) } else { (255, 100, 200) }, r / rmax);
                    Particle::new(cx + a.cos() * r * 2.0, cy + a.sin() * r, -a.sin() * v * 2.0, a.cos() * v, f64::INFINITY, col)
                })
                .collect();
        }
        w.step(dt.min(0.05));
        for p in &w.ps {
            let r = ((p.x - cx) / 2.0).hypot(p.y - cy);
            c.set(p.x as i32, p.y as i32, if r < 3.0 { '@' } else if r < 8.0 { '*' } else { '.' }, p.col);
        }
    })
}

fn balls(_: &str) -> Effect {
    let mut rng = Rng::new();
    let mut w = World { gravity: 25.0, drag: 0.05, bounce: Some(0.88), collide: Some(1.2), ..Default::default() };
    let mut kick = 0.0;
    effect(move |c, t, dt| {
        fit(&mut w, c);
        if w.ps.is_empty() {
            w.ps = (0..30).map(|k| Particle::new(rng.f() * w.w, rng.f() * w.h * 0.5, rng.range(-30.0, 30.0), rng.range(-10.0, 10.0), f64::INFINITY, hsv(k as f64 / 30.0, 0.7, 1.0))).collect();
        }
        if t >= kick {
            kick = t + 6.0;
            for p in &mut w.ps {
                p.vy -= rng.range(10.0, 25.0);
                p.vx += rng.range(-20.0, 20.0);
            }
        }
        // Small substeps keep fast balls from tunnelling through each other.
        for _ in 0..4 {
            w.step(dt / 4.0);
        }
        for p in &w.ps {
            c.set(p.x.round() as i32, p.y.round() as i32, '●', p.col);
        }
    })
}

fn sand(_: &str) -> Effect {
    let mut rng = Rng::new();
    let (mut grid, mut dims, mut flip) = (Vec::<Option<Rgb>>::new(), (0, 0), false);
    effect(move |c, t, _| {
        let (w, h) = (c.w, c.h);
        if dims != (w, h) || grid.len() != w * h {
            dims = (w, h);
            grid = vec![None; w * h];
        }
        if w < 3 || h < 3 {
            return;
        }
        for k in 0..2 {
            let x = ((w as f64 / 2.0) + (t * (0.6 + k as f64 * 0.37) + k as f64 * 2.0).sin() * w as f64 * 0.4) as usize;
            let x = (x + rng.below(3)).min(w - 1);
            if grid[x].is_none() {
                grid[x] = Some(hsv(t * 0.03 + k as f64 * 0.5, 0.55, 0.95));
            }
        }
        for _ in 0..2 {
            flip = !flip;
            for y in (0..h - 1).rev() {
                for i in 0..w {
                    let x = if flip { i } else { w - 1 - i };
                    let Some(g) = grid[y * w + x] else { continue };
                    let below = (y + 1) * w;
                    let side = if rng.f() < 0.5 { [x.wrapping_sub(1), x + 1] } else { [x + 1, x.wrapping_sub(1)] };
                    let target = std::iter::once(x).chain(side).find(|&nx| nx < w && grid[below + nx].is_none());
                    if let Some(nx) = target {
                        grid[below + nx] = Some(g);
                        grid[y * w + x] = None;
                    }
                }
            }
        }
        // Full near the top: start over.
        if grid[2 * w..3 * w].iter().filter(|g| g.is_some()).count() > w / 3 {
            grid.fill(None);
        }
        for (i, g) in grid.iter().enumerate() {
            if let Some(col) = g {
                c.set((i % w) as i32, (i / w) as i32, '█', *col);
            }
        }
    })
}

fn smoke(_: &str) -> Effect {
    let mut rng = Rng::new();
    let mut w = World { gravity: -9.0, drag: 0.9, ..Default::default() };
    let mut acc = 0.0;
    effect(move |c, t, dt| {
        fit(&mut w, c);
        acc += dt;
        let ex = w.w / 2.0 + (t * 0.3).sin() * w.w * 0.15;
        while acc > 1.0 / 120.0 {
            acc -= 1.0 / 120.0;
            w.ps.push(Particle::new(ex + rng.range(-2.0, 2.0), w.h - 1.0, rng.range(-3.0, 3.0), rng.range(-4.0, -1.0), rng.range(3.0, 5.0), (0, 0, 0)));
        }
        for p in &mut w.ps {
            p.vx += ((p.y * 0.25 + t * 1.5).sin() + (p.x * 0.07 - t).cos() * 0.6) * 25.0 * dt;
        }
        w.step(dt);
        const CH: [char; 6] = ['@', '%', '*', '+', ':', '.'];
        for p in &w.ps {
            let f = p.fade();
            let col = if f < 0.12 { mix((255, 140, 40), (150, 150, 150), f / 0.12) } else { dim((170, 170, 175), 1.0 - (f - 0.12) * 0.9) };
            c.set(p.x as i32, p.y as i32, CH[((f * 6.0) as usize).min(5)], col);
        }
    })
}

fn magnets(_: &str) -> Effect {
    const COLS: [Rgb; 3] = [(255, 80, 80), (80, 160, 255), (255, 214, 0)];
    let mut rng = Rng::new();
    let mut w = World { drag: 0.6, ..Default::default() };
    effect(move |c, t, dt| {
        fit(&mut w, c);
        let (cx, cy) = (w.w / 2.0, w.h / 2.0);
        w.attractors = (0..3)
            .map(|k| {
                let f = k as f64;
                let strength = if k == 2 { -250.0 } else { 180.0 };
                Attractor { x: cx + (t * (0.3 + f * 0.17) + f * 2.1).sin() * cx * 0.6, y: cy + (t * (0.4 + f * 0.11) + f).cos() * cy * 0.6, strength, swirl: 60.0 }
            })
            .collect();
        while w.ps.len() < 450 {
            w.ps.push(Particle::new(rng.f() * w.w, rng.f() * w.h, 0.0, 0.0, f64::INFINITY, (0, 0, 0)));
        }
        w.step(dt);
        let (a0, a1) = (w.attractors[0], w.attractors[1]);
        w.ps.retain(|p| [a0, a1].iter().all(|a| ((p.x - a.x) / 2.0).hypot(p.y - a.y) > 1.0) && p.x > -5.0 && p.x < w.w + 5.0 && p.y > -5.0 && p.y < w.h + 5.0);
        for p in &w.ps {
            let near = (0..2).min_by(|&i, &j| {
                let d = |a: &Attractor| ((p.x - a.x) / 2.0).hypot(p.y - a.y);
                d(&w.attractors[i]).total_cmp(&d(&w.attractors[j]))
            });
            let col = COLS[near.unwrap_or(0)];
            c.set(p.x as i32, p.y as i32, if p.speed() > 15.0 { '*' } else { '.' }, col);
        }
        for (k, a) in w.attractors.iter().enumerate() {
            c.set(a.x as i32, a.y as i32, if k == 2 { 'X' } else { '@' }, COLS[k]);
        }
    })
}

/// Verlet cloth pinned along its top edge, blown by a changing wind.
fn cloth(_: &str) -> Effect {
    let (mut pts, mut prev, mut dims, mut acc) = (Vec::<(f64, f64)>::new(), Vec::<(f64, f64)>::new(), (0, 0, 0, 0), 0.0);
    effect(move |c, t, dt| {
        let cols = (c.w / 4).clamp(4, 36);
        let rows = ((c.h as f64 * 0.7) as usize).clamp(3, 22);
        if dims != (c.w, c.h, cols, rows) {
            dims = (c.w, c.h, cols, rows);
            let x0 = c.w as f64 / 4.0 - (cols - 1) as f64 / 2.0;
            pts = (0..rows * cols).map(|i| (x0 + (i % cols) as f64, 1.0 + (i / cols) as f64)).collect();
            prev = pts.clone();
        }
        acc += dt;
        let step = 1.0 / 60.0;
        while acc >= step {
            acc -= step;
            let wind = (t * 0.7).sin() * 12.0 + (t * 2.3).sin() * 5.0;
            for i in cols..pts.len() {
                let (p, q) = (pts[i], prev[i]);
                prev[i] = p;
                pts[i] = (p.0 + (p.0 - q.0) * 0.99 + wind * step * step, p.1 + (p.1 - q.1) * 0.99 + 20.0 * step * step);
            }
            for _ in 0..4 {
                for i in 0..pts.len() {
                    for j in [i + 1, i + cols] {
                        if j >= pts.len() || (j == i + 1 && j % cols == 0) {
                            continue;
                        }
                        let (a, b) = (pts[i], pts[j]);
                        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                        let d = dx.hypot(dy).max(1e-6);
                        let k = (d - 1.0) / d * 0.5;
                        // The top row is pinned and does not move.
                        if i >= cols {
                            pts[i] = (a.0 + dx * k, a.1 + dy * k);
                        }
                        pts[j] = (b.0 - dx * k, b.1 - dy * k);
                    }
                }
            }
        }
        let cell = |p: (f64, f64)| ((p.0 * 2.0).round() as i32, p.1.round() as i32);
        for i in 0..pts.len() {
            let col = hsv(0.55 + (i / cols) as f64 / rows as f64 * 0.4, 0.6, 1.0);
            let a = cell(pts[i]);
            for j in [i + 1, i + cols] {
                if j < pts.len() && !(j == i + 1 && j % cols == 0) {
                    let b = cell(pts[j]);
                    c.line(a.0, a.1, b.0, b.1, None, col);
                }
            }
        }
        for i in 0..cols {
            let a = cell(pts[i]);
            c.set(a.0, a.1, 'o', (255, 214, 0));
        }
    })
}
