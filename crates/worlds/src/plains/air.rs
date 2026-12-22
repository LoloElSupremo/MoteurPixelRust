//! Ce qui flotte dans l'air : pollen, fumées, écume et étincelles.

use super::layout::*;
use pixel_engine::geometry::Geo;
use pixel_engine::pixel::foliage::cards;
use pixel_engine::pixel::particles::{seeds, sparkles, splash};
use pixel_engine::scene::{Material, Mesh, NodeId, Scene, Stream};
use std::sync::Arc;

/// Une fumée : source, taille, teintes du bas et du haut.
pub struct Plume(pub [f64; 3], pub f32, pub [&'static str; 2]);
/// Un essaim d'étincelles : nombre, teinte, milieu, demi-étendue.
pub struct Glints(pub usize, pub &'static str, pub [f64; 3], pub [f64; 3]);

pub fn build(scene: &mut Scene, parent: NodeId, plumes: &[Plume], glints: &[Glints]) -> NodeId {
    let air = scene.group(parent, "air");
    let m = Material::new("plains/pollen", include_str!("shaders/pollen.wgsl")).additive().color(0, "#ffe9a8");
    scene.mesh(air, cards(m, &[(4, &seeds(420, 1))], false));
    for (i, p) in plumes.iter().enumerate() {
        smoke(scene, air, p, i as u32 + 4);
    }
    splash(scene, air, [R + 0.36, POOL_Y + 0.05, FALL_Z], ["#ffffff", "#9fe8ea"]);
    sparkles(scene, air, |s| {
        for Glints(n, tint, c, d) in glints {
            s.put(*n, tint, |r| [0, 1, 2].map(|k| c[k] + (r.next() * 2.0 - 1.0) * d[k]));
        }
    });
    air
}

fn smoke(scene: &mut Scene, air: NodeId, Plume([x, y, z], size, [low, high]): &Plume, seed: u32) {
    const N: usize = 15;
    let g = Geo::icosahedron(1.0, 1).non_indexed();
    let mut r = Rng::new(seed);
    let data = (0..N).flat_map(|i| [i as f64 / N as f64, r.next(), r.next(), r.next()]).map(|v| v as f32).collect();
    let m = Material::new("plains/smoke", include_str!("shaders/smoke.wgsl")).param(0, [*x as f32, *y as f32, *z as f32, *size]).color(1, *low).color(2, *high);
    let vertices = Stream::zip(&[(3, g.pos.as_flattened()), (3, g.nrm.as_flattened())]);
    let instances = Some(Stream { layout: vec![4], data });
    scene.mesh(air, Mesh { material: Arc::new(m), vertices, index: vec![], instances, cast_shadow: false, order: 0, bounds: None });
}
