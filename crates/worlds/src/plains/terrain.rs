//! Le sol, la tranche du bloc et l'eau.

use super::layout::*;
use super::textures;
use crate::garden::textures::{ramp, side_of, sprite};
use pixel_engine::geometry::Geo;
use pixel_engine::glam::{DMat4, DVec3};
use pixel_engine::pixel::block::{block, Block, Cave, Tone};
use pixel_engine::pixel::builder::{crystals, lantern, o, seg, Builder, Opts};
use pixel_engine::pixel::foliage::{Leaves, Sprites};
use pixel_engine::pixel::liquid::{fall, surface, Fall};
use pixel_engine::pixel::Look;
use pixel_engine::scene::{bounds, Material, Mesh, NodeId, Scene, Stream};
use pixel_engine::texture::TextureRef;
use pixel_engine::world::Lamp;
use std::sync::Arc;

/// Mailles par carreau.
const PATCH: usize = 40;

/// Le sol, en carreaux : seuls ceux qui se voient sont dessinés.
pub fn ground(scene: &mut Scene, parent: NodeId, painted: &TextureRef) -> NodeId {
    let node = scene.group(parent, "sol");
    let m = Material::new("plains/terrain", include_str!("shaders/terrain.wgsl")).texture(painted).texture(&textures::cliff_texture()).param(0, [0.12, 0.0, 0.0, 0.0]);
    let m = Arc::new(m.double_sided());
    let many = (R * 2.0 / CELL) as usize / PATCH;
    let p = |i: usize| i as f64 * CELL - R;
    for tj in 0..many {
        for ti in 0..many {
            let mut data = vec![];
            for j in 0..=PATCH {
                for i in 0..=PATCH {
                    let (x, z) = (p(ti * PATCH + i), p(tj * PATCH + j));
                    let e = CELL;
                    let n = DVec3::new(height(x - e, z) - height(x + e, z), e * 2.0, height(x, z - e) - height(x, z + e)).normalize();
                    data.extend([x, height(x, z), z, n.x, n.y, n.z].map(|v| v as f32));
                }
            }
            let mut index = vec![];
            let at = |i: usize, j: usize| (j * (PATCH + 1) + i) as u32;
            for j in 0..PATCH {
                for i in 0..PATCH {
                    let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
                    index.extend([a, c, b, b, c, d]);
                }
            }
            let bounds = bounds(&data, 6, 0.1);
            scene.mesh(node, Mesh { material: m.clone(), vertices: Stream { layout: vec![3, 3], data }, index, instances: None, cast_shadow: true, order: 0, bounds });
        }
    }
    node
}

/// Deux cavités sur les faces que l'on voit d'abord : la grotte de la cascade et une galerie de cristaux.
pub const CAVES: [Cave; 2] = [
    Cave { f: 1, s: -FALL_Z, y: POOL_Y - 0.35, w: 2.3, h: 2.1, d: 2.2, c: "#7a7390", mat: "stone", round: false, frame: false },
    Cave { f: 0, s: -6.5, y: -3.3, w: 2.6, h: 2.0, d: 2.6, c: "#4a3f6c", mat: "stone", round: false, frame: false },
];

pub fn slab(look: &mut Look, scene: &mut Scene, parent: NodeId, leaves: &mut Leaves, sprites: &mut Sprites) -> NodeId {
    let mut parts = block(
        scene,
        parent,
        leaves,
        sprites,
        Block {
            half: R,
            ground: None,
            side: &|f| side_of(f, R),
            height: &height,
            caves: &CAVES,
            gap: Some((1, -FALL_Z)),
            wet: &|x, z| water_d(x, z) < 0.1,
            turf: [sprite::drip, sprite::drip2],
            vine: ramp::ivy,
            tone: Tone {
                rim: &|_| "#8f88a2",
                boulder: &|y| if y > -1.45 { "#b59275" } else if y > -2.3 { "#a89a9a" } else if y > -3.4 { "#8d859a" } else { "#6e6788" },
                root: "#a87b58",
                shard: &["#5f5878", "#6e6788", "#4e4866"],
            },
            seed: 33,
            boulders: 110,
            roots: 30,
            vines: 24,
        },
    );
    dress(&mut parts.b, &mut parts.r);
    parts.finish(look, scene)
}
/// Ce que cachent les deux cavités.
pub fn dress(b: &mut Builder, r: &mut Rng) {
    // bassin de la cascade
    b.add(&Geo::sphere_with(2.1, 14, 6, 0.0, PI * 2.0, PI / 2.0, PI / 2.0), "stone", "#837c98", Opts { p: [R - 0.02, POOL_Y + 0.02, FALL_Z], s: [1.0, 0.5, 1.0], ..o() });
    for i in 0..=17 {
        let a = -PI / 2.0 + (i as f64 / 17.0) * PI;
        let turn = [r.next() * 3.0, r.next() * 3.0, 0.0];
        let k = 0.22 + r.next() * 0.09;
        b.rock("stone", if i % 2 == 1 { "#9a93ab" } else { "#857d98" }, k, [R + a.cos() * 2.0, POOL_Y + 0.03, FALL_Z + a.sin() * 2.0], Opts { r: turn, s: [1.0, 0.8, 1.0], ..o() });
    }
    let cyan = ["#2fb6d8", "#4fe0f0", "#b5fbff"];
    crystals(b, [R - 0.6, POOL_Y - 0.05, FALL_Z + 1.6], [0.25, 1.0, 0.1], cyan, 8, 1.2, r);
    crystals(b, [R - 0.6, POOL_Y - 0.05, FALL_Z - 1.6], [0.3, 1.0, -0.15], cyan, 7, 1.0, r);
    // galerie
    for i in 0..7 {
        let x = -8.7 + i as f64 * 0.72;
        let up = i % 2 == 0;
        crystals(b, [x, if up { -3.3 } else { -1.75 }, R - 0.7 - r.next() * 0.7], [0.1, if up { 1.0 } else { -1.0 }, 0.5], ["#7a3fd0", "#a86bf0", "#e8c8ff"], 6, 0.7 + r.next() * 0.4, r);
    }
    lantern(b, [-6.5, -1.95, R - 0.3], 1.1);
}

/// La cascade, du bord du bloc au bassin.
pub const FALL: Fall = Fall { x: R, z: FALL_Z, width: 2.3, top: WATER_Y, bottom: POOL_Y - 0.02, tones: ["#2f9ab4", "#5cc9d0", "#a6ecea", "#f2fffb"], glow: 0.16 };

pub fn water(scene: &mut Scene, parent: NodeId) -> NodeId {
    const WATER: &str = include_str!("shaders/water.wgsl");
    let group = scene.group(parent, "eau");
    let data = textures::water_texture();
    let flat = DMat4::from_rotation_x(-PI / 2.0);
    let mut g = Geo::plane(R * 2.0, R * 2.0, 1, 1);
    g.transform(&flat);
    let open = scene.group(group, "rivière");
    scene.at(open, 0.0, WATER_Y, 0.0);
    scene.mesh(open, surface(&g, Material::new("plains/water", WATER).texture(&data), false));

    fall(scene, group, FALL);
    let mut g = Geo::circle(2.0, 24);
    g.transform(&flat);
    let pool = scene.group(group, "bassin");
    scene.at(pool, R - 0.02, POOL_Y, FALL_Z);
    scene.mesh(pool, surface(&g, Material::new("plains/water", WATER).texture(&data).param(0, [1.0, R as f32 + 0.35, FALL_Z as f32, 0.0]), false));

    ford(&mut Look::new(), scene, group);
    group
}
/// Le gué : de grosses pierres plates.
pub fn ford(look: &mut Look, scene: &mut Scene, parent: NodeId) {
    let mut b = Builder::new();
    let mut r = Rng::new(5);
    for i in 0..6 {
        let t = (i as f64 + 0.4) / 6.0;
        let (x, z) = (lerp(FORD.from[0], FORD.to[0], t) + (r.next() - 0.5) * 0.3, lerp(FORD.from[1], FORD.to[1], t));
        b.cyl("stone", ["#b5abb0", "#a39aa4"][i % 2], [0.5, 0.42, 0.34], [x, FORD.y - 0.16, z], Opts { r: [0.0, r.next() * 3.0, 0.0], s: [1.15, 1.0, 0.8], ..seg(8) });
    }
    b.build(look, scene, parent, "gué");
}

/// Lumières de la tranche : la grotte de la cascade et la galerie de cristaux.
pub fn lamps() -> [Lamp; 2] {
    [
        Lamp { color: "#4fe6ff", power: 6.5, reach: 5.0, at: [R - 0.1, POOL_Y + 0.9, FALL_Z] },
        Lamp { color: "#b46bff", power: 6.0, reach: 5.0, at: [-6.5, -2.3, R + 0.2] },
    ]
}
