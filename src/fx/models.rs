//! Rotating, lit 3D meshes.

use crate::mesh::Mesh;
use crate::*;

const fn e(name: &'static str, make: fn(&str) -> Effect) -> Entry {
    Entry { name, kind: Kind::Model, make }
}

pub fn list() -> Vec<Entry> {
    vec![
        e("model-cube", |_| spin(Mesh::cube(), (0, 220, 255))),
        e("model-sphere", |_| spin(Mesh::sphere(), (255, 214, 0))),
        e("model-torus", |_| spin(Mesh::torus(), (255, 120, 60))),
        e("model-knot", |_| spin(Mesh::knot(), (180, 120, 255))),
        e("model-gem", |_| spin(Mesh::gem(), (80, 230, 160))),
    ]
}

/// Spins `mesh` slowly on all three axes.
pub fn spin(mesh: Mesh, col: Rgb) -> Effect {
    effect(move |c, t, _| mesh.draw(c, [t * 0.6, t * 0.9, t * 0.25], col))
}
