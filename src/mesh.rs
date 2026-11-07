//! Triangle meshes: an OBJ loader, a few built-in shapes and a z-buffered,
//! lit ASCII rasterizer.

use crate::{Canvas, Rgb, dim, ramp};

type V3 = [f64; 3];

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<V3>,
    pub tris: Vec<[usize; 3]>,
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm(a: V3) -> V3 {
    let l = dot(a, a).sqrt().max(1e-12);
    [a[0] / l, a[1] / l, a[2] / l]
}

impl Mesh {
    /// Reads `v` and `f` lines (polygons are fan-triangulated; `a/b/c` and negative indices work).
    pub fn parse_obj(src: &str) -> Result<Mesh, String> {
        let mut m = Mesh::default();
        for (n, line) in src.lines().enumerate() {
            let mut it = line.split_whitespace();
            match it.next() {
                Some("v") => {
                    let v: Vec<f64> = it.take(3).map(|s| s.parse().map_err(|_| format!("line {}: bad number '{s}'", n + 1))).collect::<Result<_, _>>()?;
                    if v.len() < 3 {
                        return Err(format!("line {}: vertex needs 3 numbers", n + 1));
                    }
                    m.verts.push([v[0], v[1], v[2]]);
                }
                Some("f") => {
                    let idx: Vec<usize> = it
                        .map(|s| {
                            let i: i64 = s.split('/').next().unwrap_or("").parse().map_err(|_| format!("line {}: bad index '{s}'", n + 1))?;
                            let len = m.verts.len() as i64;
                            let k = if i < 0 { len + i } else { i - 1 };
                            if k < 0 || k >= len {
                                return Err(format!("line {}: index {i} out of range", n + 1));
                            }
                            Ok(k as usize)
                        })
                        .collect::<Result<_, _>>()?;
                    for k in 1..idx.len().saturating_sub(1) {
                        m.tris.push([idx[0], idx[k], idx[k + 1]]);
                    }
                }
                _ => {}
            }
        }
        if m.tris.is_empty() {
            return Err("no faces found".into());
        }
        m.normalize();
        Ok(m)
    }

    /// Centers the mesh and scales it to fit a unit sphere.
    pub fn normalize(&mut self) {
        if self.verts.is_empty() {
            return;
        }
        let mut lo = [f64::MAX; 3];
        let mut hi = [f64::MIN; 3];
        for v in &self.verts {
            for k in 0..3 {
                lo[k] = lo[k].min(v[k]);
                hi[k] = hi[k].max(v[k]);
            }
        }
        let c = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0];
        let r = self.verts.iter().map(|v| dot(sub(*v, c), sub(*v, c)).sqrt()).fold(0.0, f64::max).max(1e-9);
        for v in &mut self.verts {
            *v = [(v[0] - c[0]) / r, (v[1] - c[1]) / r, (v[2] - c[2]) / r];
        }
    }

    /// A (u, v) grid of points joined into quads; `wrap_v` closes the second direction.
    fn grid(n: usize, m: usize, wrap_v: bool, f: impl Fn(f64, f64) -> V3) -> Mesh {
        let rows = if wrap_v { m } else { m + 1 };
        let mut mesh = Mesh::default();
        for j in 0..rows {
            for i in 0..n {
                mesh.verts.push(f(i as f64 / n as f64, j as f64 / m as f64));
            }
        }
        for j in 0..m {
            for i in 0..n {
                let j2 = if wrap_v { (j + 1) % m } else { j + 1 };
                let (a, b, c, d) = (j * n + i, j * n + (i + 1) % n, j2 * n + (i + 1) % n, j2 * n + i);
                mesh.tris.push([a, b, c]);
                mesh.tris.push([a, c, d]);
            }
        }
        mesh.normalize();
        mesh
    }

    pub fn cube() -> Mesh {
        let verts = (0..8).map(|i| [if i & 1 == 0 { -1.0 } else { 1.0 }, if i & 2 == 0 { -1.0 } else { 1.0 }, if i & 4 == 0 { -1.0 } else { 1.0 }]).collect();
        let quads = [[0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]];
        let tris = quads.iter().flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]).collect();
        let mut m = Mesh { verts, tris };
        m.normalize();
        m
    }

    pub fn sphere() -> Mesh {
        use std::f64::consts::{PI, TAU};
        Self::grid(28, 14, false, |u, v| {
            let (a, b) = (u * TAU, v * PI);
            [b.sin() * a.cos(), b.cos(), b.sin() * a.sin()]
        })
    }

    pub fn torus() -> Mesh {
        use std::f64::consts::TAU;
        Self::grid(36, 16, true, |u, v| {
            let (a, b) = (u * TAU, v * TAU);
            [(2.0 + b.cos()) * a.cos(), b.sin(), (2.0 + b.cos()) * a.sin()]
        })
    }

    /// A (2,3) torus knot as a tube.
    pub fn knot() -> Mesh {
        use std::f64::consts::TAU;
        let curve = |s: f64| {
            let s = s * TAU;
            [(2.0 + (3.0 * s).cos()) * (2.0 * s).cos(), (2.0 + (3.0 * s).cos()) * (2.0 * s).sin(), (3.0 * s).sin()]
        };
        Self::grid(120, 10, true, |u, v| {
            let p = curve(u);
            let t = norm(sub(curve(u + 1e-4), p));
            let n = norm(cross(t, [0.0, 0.0, 1.0]));
            let b = cross(t, n);
            let a = v * TAU;
            let r = 0.45;
            [p[0] + (n[0] * a.cos() + b[0] * a.sin()) * r, p[1] + (n[1] * a.cos() + b[1] * a.sin()) * r, p[2] + (n[2] * a.cos() + b[2] * a.sin()) * r]
        })
    }

    /// Octahedron, a faceted "gem".
    pub fn gem() -> Mesh {
        let verts = vec![[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.4, 0.0], [0.0, -1.4, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]];
        let tris = vec![[0, 2, 4], [4, 2, 1], [1, 2, 5], [5, 2, 0], [0, 4, 3], [4, 1, 3], [1, 5, 3], [5, 0, 3]];
        let mut m = Mesh { verts, tris };
        m.normalize();
        m
    }

    /// Draws the mesh rotated by `rot` (radians around x, y, z), lit from the upper left.
    pub fn draw(&self, c: &mut Canvas, rot: V3, col: Rgb) {
        let (w, h) = (c.w, c.h);
        if w == 0 || h == 0 {
            return;
        }
        let (sx, cx) = rot[0].sin_cos();
        let (sy, cy) = rot[1].sin_cos();
        let (sz, cz) = rot[2].sin_cos();
        let world: Vec<V3> = self
            .verts
            .iter()
            .map(|v| {
                let (y, z) = (v[1] * cx - v[2] * sx, v[1] * sx + v[2] * cx);
                let (x, z) = (v[0] * cy + z * sy, -v[0] * sy + z * cy);
                let (x, y) = (x * cz - y * sz, x * sz + y * cz);
                [x, y, z + 3.0]
            })
            .collect();
        let scale = (h as f64 * 1.15).min(w as f64 / 2.0 * 1.15);
        let (ox, oy) = (w as f64 / 2.0, h as f64 / 2.0);
        let screen: Vec<(f64, f64, f64)> = world.iter().map(|p| (ox + p[0] / p[2] * scale * 2.0, oy - p[1] / p[2] * scale, 1.0 / p[2])).collect();
        let light = norm([-0.5, 0.7, -0.6]);
        let mut zbuf = vec![0.0f64; w * h];
        for t in &self.tris {
            let (a, b, d) = (world[t[0]], world[t[1]], world[t[2]]);
            let mut n = norm(cross(sub(b, a), sub(d, a)));
            // Face the camera whatever the file's winding order.
            let centre = [(a[0] + b[0] + d[0]) / 3.0, (a[1] + b[1] + d[1]) / 3.0, (a[2] + b[2] + d[2]) / 3.0];
            if dot(n, centre) > 0.0 {
                n = [-n[0], -n[1], -n[2]];
            }
            let lit = (dot(n, light).max(0.0) * 0.85 + 0.15).min(1.0);
            let ch = ramp(0.15 + lit * 0.85);
            let fg = dim(col, 0.25 + lit * 0.75);
            let (p0, p1, p2) = (screen[t[0]], screen[t[1]], screen[t[2]]);
            let area = (p1.0 - p0.0) * (p2.1 - p0.1) - (p2.0 - p0.0) * (p1.1 - p0.1);
            if area.abs() < 1e-9 {
                continue;
            }
            let x0 = p0.0.min(p1.0).min(p2.0).floor().max(0.0) as usize;
            let x1 = (p0.0.max(p1.0).max(p2.0).ceil() as usize).min(w - 1);
            let y0 = p0.1.min(p1.1).min(p2.1).floor().max(0.0) as usize;
            let y1 = (p0.1.max(p1.1).max(p2.1).ceil() as usize).min(h - 1);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                    let w0 = ((p1.0 - px) * (p2.1 - py) - (p2.0 - px) * (p1.1 - py)) / area;
                    let w1 = ((p2.0 - px) * (p0.1 - py) - (p0.0 - px) * (p2.1 - py)) / area;
                    let w2 = 1.0 - w0 - w1;
                    if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                        continue;
                    }
                    let z = w0 * p0.2 + w1 * p1.2 + w2 * p2.2;
                    let i = y * w + x;
                    if z > zbuf[i] {
                        zbuf[i] = z;
                        c.set(x as i32, y as i32, ch, fg);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obj_quads_and_negative_indices() {
        let m = Mesh::parse_obj("v 0 0 0\nv 2 0 0\nv 2 2 0\nv 0 2 0\nf 1/1 2/2 3/3 4/4\nf -1 -2 -3\n").unwrap();
        assert_eq!(m.tris.len(), 3);
        assert!(m.verts.iter().all(|v| dot(*v, *v) <= 1.0 + 1e-9));
    }

    #[test]
    fn obj_errors_are_reported() {
        assert!(Mesh::parse_obj("v 0 0\n").is_err());
        assert!(Mesh::parse_obj("v 0 0 0\nf 1 2 3\n").is_err());
        assert!(Mesh::parse_obj("# empty\n").is_err());
    }

    #[test]
    fn cube_draws_something() {
        let mut c = Canvas::new(40, 20);
        Mesh::cube().draw(&mut c, [0.5, 0.5, 0.0], (255, 255, 255));
        assert!(c.cells().iter().filter(|x| x.ch != ' ').count() > 50);
    }
}
