//! A small particle world: gravity, drag, attractors (with swirl), wall
//! bounces and ball-to-ball collisions. Positions are in canvas cells; forces
//! work in "square" units (x halved) so motion looks right on 2:1 cells.

use crate::Rgb;

#[derive(Clone, Copy, Debug)]
pub struct Particle {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    /// Seconds before removal; `f64::INFINITY` lives forever.
    pub life: f64,
    pub age: f64,
    pub col: Rgb,
}

impl Particle {
    pub fn new(x: f64, y: f64, vx: f64, vy: f64, life: f64, col: Rgb) -> Self {
        Self { x, y, vx, vy, life, age: 0.0, col }
    }

    /// 0 at birth, 1 at death.
    pub fn fade(&self) -> f64 {
        if self.life.is_finite() { (self.age / self.life).clamp(0.0, 1.0) } else { 0.0 }
    }

    pub fn speed(&self) -> f64 {
        (self.vx * self.vx / 4.0 + self.vy * self.vy).sqrt()
    }
}

/// Pulls (positive `strength`) or pushes (negative) particles; `swirl` adds a sideways spin.
#[derive(Clone, Copy, Debug)]
pub struct Attractor {
    pub x: f64,
    pub y: f64,
    pub strength: f64,
    pub swirl: f64,
}

#[derive(Default)]
pub struct World {
    pub ps: Vec<Particle>,
    pub attractors: Vec<Attractor>,
    /// Cells per second², positive pulls down.
    pub gravity: f64,
    /// Fraction of velocity lost per second.
    pub drag: f64,
    /// Bounce off the canvas edges with this restitution (0..1).
    pub bounce: Option<f64>,
    /// Collide particles as balls of this radius (square units). O(n²): keep n small.
    pub collide: Option<f64>,
    pub w: f64,
    pub h: f64,
}

impl World {
    pub fn step(&mut self, dt: f64) {
        let keep = (1.0 - self.drag * dt).max(0.0);
        for p in &mut self.ps {
            let (mut ax, mut ay) = (0.0, self.gravity);
            for a in &self.attractors {
                let (dx, dy) = ((a.x - p.x) / 2.0, a.y - p.y);
                let d2 = dx * dx + dy * dy + 1.0;
                let d = d2.sqrt();
                let (pull, spin) = (a.strength / d2, a.swirl / d2);
                ax += (dx * pull - dy * spin) / d * 2.0;
                ay += (dy * pull + dx * spin) / d;
            }
            p.vx = (p.vx + ax * dt) * keep;
            p.vy = (p.vy + ay * dt) * keep;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.age += dt;
            if let Some(e) = self.bounce {
                let (mx, my) = ((self.w - 1.0).max(0.0), (self.h - 1.0).max(0.0));
                if p.y > my {
                    p.y = my;
                    p.vy = -p.vy.abs() * e;
                    p.vx *= 0.92;
                }
                if p.y < 0.0 {
                    p.y = 0.0;
                    p.vy = p.vy.abs() * e;
                }
                if p.x < 0.0 {
                    p.x = 0.0;
                    p.vx = p.vx.abs() * e;
                }
                if p.x > mx {
                    p.x = mx;
                    p.vx = -p.vx.abs() * e;
                }
            }
        }
        if let Some(r) = self.collide {
            self.collisions(r);
        }
        self.ps.retain(|p| p.age < p.life);
    }

    /// Equal-mass elastic collisions: push overlapping balls apart, swap normal velocity.
    fn collisions(&mut self, r: f64) {
        let n = self.ps.len();
        for j in 1..n {
            let (left, right) = self.ps.split_at_mut(j);
            let b = &mut right[0];
            for a in left.iter_mut() {
                let (dx, dy) = ((b.x - a.x) / 2.0, b.y - a.y);
                let d = dx.hypot(dy);
                if d >= r || d < 1e-9 {
                    continue;
                }
                let (nx, ny) = (dx / d, dy / d);
                let push = (r - d) / 2.0;
                a.x -= nx * push * 2.0;
                a.y -= ny * push;
                b.x += nx * push * 2.0;
                b.y += ny * push;
                let rel = (b.vx - a.vx) / 2.0 * nx + (b.vy - a.vy) * ny;
                if rel < 0.0 {
                    a.vx += rel * nx * 2.0;
                    a.vy += rel * ny;
                    b.vx -= rel * nx * 2.0;
                    b.vy -= rel * ny;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gravity_and_floor_keep_particles_inside() {
        let mut w = World { gravity: 30.0, bounce: Some(0.5), w: 20.0, h: 10.0, ..Default::default() };
        w.ps.push(Particle::new(5.0, 0.0, 40.0, 0.0, f64::INFINITY, (255, 255, 255)));
        for _ in 0..600 {
            w.step(1.0 / 60.0);
        }
        let p = w.ps[0];
        assert!((0.0..=19.0).contains(&p.x) && (0.0..=9.0).contains(&p.y), "{p:?}");
        assert!(p.y > 8.0, "should settle near the floor: {p:?}");
    }

    #[test]
    fn head_on_collision_swaps_velocity() {
        let mut w = World { collide: Some(1.0), w: 100.0, h: 100.0, ..Default::default() };
        w.ps.push(Particle::new(10.0, 5.0, 4.0, 0.0, f64::INFINITY, (0, 0, 0)));
        w.ps.push(Particle::new(11.5, 5.0, -4.0, 0.0, f64::INFINITY, (0, 0, 0)));
        w.step(0.01);
        assert!(w.ps[0].vx < 0.0 && w.ps[1].vx > 0.0, "{:?}", w.ps);
    }

    #[test]
    fn particles_expire() {
        let mut w = World::default();
        w.ps.push(Particle::new(0.0, 0.0, 0.0, 0.0, 0.5, (0, 0, 0)));
        w.step(0.6);
        assert!(w.ps.is_empty());
    }
}
