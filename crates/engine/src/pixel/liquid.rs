//! Un liquide qui passe le bord de la face 1 (+x) et se courbe en tombant.

use super::shaders;
use crate::color::Color;
use crate::geometry::Geo;
use crate::scene::{Material, Mesh, NodeId, Scene, Stream};
use std::sync::Arc;

pub struct Fall<'a> {
    /// Abscisse du bord.
    pub x: f64,
    pub z: f64,
    pub width: f64,
    pub top: f64,
    pub bottom: f64,
    /// Quatre teintes, du sombre à l'écume.
    pub tones: [&'a str; 4],
    pub glow: f32,
}

/// La nappe qui passe le bord.
pub fn fall_shape(f: &Fall) -> Geo {
    let mut g = Geo::plane(f.width, 1.0, 8, 24);
    for p in &mut g.pos {
        let (s, v) = (p[0] as f64, 0.5 - p[1] as f64);
        let y = f.top + (f.bottom - f.top) * v;
        let out = 0.035 + 0.3 * v.powf(0.45);
        *p = [(f.x + if v == 0.0 { 0.0 } else { out }) as f32, y as f32, (f.z - s * (1.0 + v * 0.25)) as f32];
    }
    g.compute_normals();
    g
}
pub fn fall(scene: &mut Scene, parent: NodeId, f: Fall) -> NodeId {
    let g = fall_shape(&f);
    let mut m = Material::new("pixel/fall", shaders::FALL).double_sided();
    for (i, c) in f.tones.into_iter().enumerate() {
        let [r, gr, b] = Color::from(c).f32();
        m = m.param(i, [r, gr, b, f.glow]);
    }
    let node = scene.group(parent, "chute");
    scene.mesh(node, surface(&g, m, true));
    node
}

/// Maillage ordinaire : position, normale, UV.
pub fn surface(g: &Geo, m: Material, cast_shadow: bool) -> Mesh {
    Mesh {
        material: Arc::new(m),
        vertices: Stream::zip(&[(3, g.pos.as_flattened()), (3, g.nrm.as_flattened()), (2, g.uv.as_flattened())]),
        index: g.index.clone(),
        instances: None,
        cast_shadow,
        order: 0, bounds: None,
    }
}
