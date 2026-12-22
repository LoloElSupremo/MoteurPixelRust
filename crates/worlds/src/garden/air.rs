//! Ce qui flotte dans l'air : poussière, lucioles, pétales, fumée, éclaboussures et étincelles.

use super::layout::*;
use pixel_engine::color::Color;
use pixel_engine::geometry::Geo;
use pixel_engine::pixel::foliage::cards;
use pixel_engine::pixel::particles::{dust, seeds, sparkles, splash};
use pixel_engine::scene::{Material, Mesh, NodeId, Scene, Stream};
use std::sync::Arc;

pub fn build(scene: &mut Scene, parent: NodeId) -> NodeId {
    let air = scene.group(parent, "air");
    dust(scene, air, "#ffe2a0");
    let m = Material::new("garden/fireflies", include_str!("shaders/fireflies.wgsl")).additive();
    scene.mesh(air, cards(m, &[(4, &seeds(26, 2))], false));
    petals(scene, air);
    smoke(scene, air);
    splash(scene, air, [S + 0.36, POOL_Y + 0.05, 2.5], ["#ffffff", "#9fe8ea"]);
    sparkles(scene, air, |s| {
        s.put(9, "#c8fbff", |r| [S - 0.5 + r.next() * 0.5, POOL_Y + 0.2 + r.next() * 1.1, if r.next() > 0.5 { 1.3 + r.next() * 0.6 } else { 3.0 + r.next() * 0.6 }]);
        s.put(10, "#e6c8ff", |r| {
            let a = r.next() * 6.28;
            [-S + 0.25, GEODE_Y + a.sin() * 0.85, 0.5 + a.cos()]
        });
        s.put(7, "#fffbe0", |r| [1.6 + r.next() * 1.9, -0.08, 1.7 + r.next() * 1.6]);
        s.put(3, "#ffe79a", |r| [-1.0 + (r.next() - 0.5) * 0.5, MINE_Y + 0.95, -S + 0.2 + r.next() * 0.3]);
    });
    air
}

fn petals(scene: &mut Scene, air: NodeId) {
    const N: usize = 110;
    let mut r = Rng::new(6);
    let (mut from, mut color) = (vec![], vec![]);
    for i in 0..N {
        let pink = i < 78;
        let (c, reach, y, tones) =
            if pink { (CHERRY, 1.1, 2.5, ["#ffd6e2", "#fba9c4", "#f58bb0"]) } else { (OAK, 1.7, 3.9, ["#c8e06a", "#8cc250", "#f0c65a"]) };
        let a = r.next() * 6.28;
        let q = r.next().sqrt() * reach;
        from.extend([c.x + a.cos() * q, y + (r.next() - 0.5) * 0.9, c.z + a.sin() * q].map(|v| v as f32));
        color.extend(Color::from(tones[i % 3]).f32());
    }
    let m = Material::new("garden/petals", include_str!("shaders/petals.wgsl")).double_sided();
    scene.mesh(air, cards(m, &[(4, &seeds(N, 3)), (3, &from), (3, &color)], false));
}

fn smoke(scene: &mut Scene, air: NodeId) {
    const N: usize = 15;
    let g = Geo::icosahedron(1.0, 1).non_indexed();
    let mut r = Rng::new(4);
    let data = (0..N).flat_map(|i| [i as f64 / N as f64, r.next(), r.next(), r.next()]).map(|v| v as f32).collect();
    scene.mesh(
        air,
        Mesh {
            material: Arc::new(Material::new("garden/smoke", include_str!("shaders/smoke.wgsl"))),
            vertices: Stream::zip(&[(3, g.pos.as_flattened()), (3, g.nrm.as_flattened())]),
            index: vec![],
            instances: Some(Stream { layout: vec![4], data }),
            cast_shadow: false,
            order: 0, bounds: None,
        },
    );
}
