//! Fumées, embruns et éclats, dessinés.

use super::Mood;
use crate::plains::air::{Glints, Plume};
use crate::plains::layout::*;
use pixel_engine::cel::shapes::quads;
use pixel_engine::cel::{flies, Flies, Style};
use pixel_engine::color::Color;
use pixel_engine::geometry::Geo;
use pixel_engine::scene::{Material, Mesh, NodeId, Scene, Stream};
use std::sync::Arc;

pub fn build(scene: &mut Scene, parent: NodeId, st: &Style, mood: Mood, plumes: &[Plume], glints: &[Glints]) -> NodeId {
    let air = scene.group(parent, "air");
    let grade = super::palette::grade(mood);
    for (i, Plume(p, size, tones)) in plumes.iter().enumerate() {
        puffs(scene, air, *p, *size, tones.map(|c| grade(Color::from(c), false)), i as u32 + 4, 0.0);
    }
    let foam = if mood == Mood::Dark { ["#8a97a8", "#4a5566"] } else { ["#f3ffff", "#bfeaf0"] };
    puffs(scene, air, [R + 0.36, POOL_Y + 0.05, FALL_Z], 1.0, foam.map(Color::from), 91, 1.0);

    let mut r = Rng::new(40);
    let data = glints
        .iter()
        .flat_map(|Glints(n, tint, c, d)| {
            let tint = grade(Color::from(*tint), true).f32();
            (0..*n).flat_map(|_| [0, 1, 2].map(|k| (c[k] + (r.next() * 2.0 - 1.0) * d[k]) as f32).into_iter().chain([r.next() as f32]).chain(tint)).collect::<Vec<_>>()
        })
        .collect();
    let m = Material::new("plains/ink-glint", include_str!("shaders/glint.wgsl")).additive();
    scene.mesh(air, quads(Arc::new(m), Stream { layout: vec![4, 3], data }));

    match mood {
        // du pollen dans les rayons
        Mood::Bright => flies(scene, air, st, Flies { n: 260, near: 1.0, far: R * 1.1, low: 0.3, tall: 5.0, size: 0.05 }),
        // des braises, et de la cendre qui ne retombe jamais
        Mood::Dark => {
            flies(scene, air, st, Flies { n: 120, near: 1.0, far: R * 1.1, low: 0.2, tall: 4.0, size: 0.055 });
            let ash = Style { soul: ["#5c6273", "#9aa3b8"], ..st.clone() };
            flies(scene, air, &ash, Flies { n: 420, near: 2.0, far: R * 1.15, low: 0.2, tall: 8.0, size: 0.032 });
        }
    }
    air
}

/// Des boules qui montent, grossissent et s'éteignent ; `spray` les fait jaillir et retomber.
fn puffs(scene: &mut Scene, air: NodeId, [x, y, z]: [f64; 3], size: f32, [low, high]: [Color; 2], seed: u32, spray: f32) {
    const N: usize = 13;
    let g = Geo::sphere(1.0, 14, 10);
    let mut r = Rng::new(seed);
    let data: Vec<f32> = (0..N * (1 + spray as usize)).flat_map(|i| [i as f64 / N as f64, r.next(), r.next(), r.next()]).map(|v| v as f32).collect();
    let [a, b] = [low, high].map(Color::f32);
    let paint = |m: Material| m.param(0, [x as f32, y as f32, z as f32, size]).param(1, [a[0], a[1], a[2], spray]).param(2, [b[0], b[1], b[2], 0.0]);
    let vertices = Stream::zip(&[(3, g.pos.as_flattened()), (3, g.nrm.as_flattened())]);
    let m = Arc::new(paint(Material::new("plains/ink-smoke", include_str!("shaders/smoke.wgsl"))));
    scene.mesh(air, Mesh { material: m, vertices, index: g.index, instances: Some(Stream { layout: vec![4], data }), cast_shadow: false, order: 0, bounds: None });
}
