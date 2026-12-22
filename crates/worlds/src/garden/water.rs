//! L'étang, le ruisseau qui tombe et le bassin de la grotte.

use super::layout::{PI, POOL_Y, S, WATER_Y};
use super::textures::pond_texture;
use pixel_engine::geometry::Geo;
use pixel_engine::glam::DMat4;
use pixel_engine::pixel::liquid::{fall, surface, Fall};
use pixel_engine::scene::{Material, NodeId, Scene};

const POND: &str = include_str!("shaders/pond.wgsl");

pub fn build(scene: &mut Scene, parent: NodeId) -> NodeId {
    let group = scene.group(parent, "eau");
    let data = pond_texture();
    let flat = DMat4::from_rotation_x(-PI / 2.0);

    let mut g = Geo::plane(S - 0.55, 3.5, 1, 1);
    g.transform(&flat);
    let pond = scene.group(group, "étang");
    scene.at(pond, (S + 0.55) / 2.0 + 0.03, WATER_Y, 2.45);
    scene.mesh(pond, surface(&g, Material::new("garden/pond", POND).texture(&data), false));

    fall(scene, group, Fall { x: S, z: 2.5, width: 0.78, top: WATER_Y, bottom: POOL_Y - 0.02, tones: ["#2f9ab4", "#5cc9d0", "#a6ecea", "#f2fffb"], glow: 0.16 });

    let mut g = Geo::circle(1.2, 20);
    g.transform(&flat);
    let pool = scene.group(group, "bassin");
    scene.at(pool, S - 0.02, POOL_Y, 2.5);
    scene.mesh(pool, surface(&g, Material::new("garden/pond", POND).texture(&data).param(0, [1.0, 0.0, 0.0, 0.0]), false));
    group
}
