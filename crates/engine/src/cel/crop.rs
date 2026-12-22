//! Un modèle dessiné, planté des milliers de fois : arbres, touffes, fleurs, boules de feuillage.

use super::shaders;
use super::shapes::Mould;
use crate::color::Color;
use crate::scene::{bounds, tiles, Cull, Material, Mesh, NodeId, Scene, Stream};
use std::sync::Arc;

/// Un exemplaire.
#[derive(Clone, Copy)]
pub struct Item {
    pub at: [f64; 3],
    pub yaw: f64,
    pub size: [f64; 3],
    /// Multiplie les couleurs du modèle.
    pub tint: Color,
    /// Ampleur du balancement au vent.
    pub sway: f64,
    /// Seconde de l'intro où il pousse.
    pub delay: f64,
}
/// Comment une plantation se dessine.
#[derive(Clone, Copy)]
pub struct Crop {
    /// 1 pour une boule de feuillage, touchée par taches et qui bouge d'un bloc.
    pub leafy: f64,
    pub shadow: bool,
    /// Lames et pétales sans épaisseur.
    pub thin: bool,
    /// Côté des carreaux, pour ne dessiner que ce qui se voit.
    pub tile: f64,
    /// Rayon du plus grand exemplaire.
    pub reach: f64,
}

pub fn sow(scene: &mut Scene, parent: NodeId, mould: &Mould, items: &[Item], c: Crop) {
    const LAYOUT: [u32; 3] = [4, 4, 4];
    if items.is_empty() {
        return;
    }
    let data: Vec<f32> = items
        .iter()
        .flat_map(|i| {
            let ([x, y, z], [w, h, d], t) = (i.at, i.size, i.tint);
            [x, y, z, i.yaw, w, h, d, i.sway, t.r, t.g, t.b, i.delay].map(|v| v as f32)
        })
        .collect();
    let params = [c.leafy as f32, c.thin as u8 as f32, 0.0, 0.0];
    let body = Material::new("cel/crop", shaders::CROP).param(0, params).cull(if c.thin { Cull::None } else { Cull::Back });
    let hull = Material::new("cel/crop-ink", shaders::CROP_INK).param(0, params).cull(Cull::Front);
    let (body, hull) = (Arc::new(body), Arc::new(hull));
    let node = scene.group(parent, "plantation");
    for part in tiles(data, 12, Some(c.tile)) {
        let bounds = bounds(&part, 12, c.reach);
        for (mesh, material, cast_shadow) in [(&mould.body, &body, c.shadow), (&mould.hull, &hull, false)] {
            let Some((vertices, index)) = mesh else { continue };
            let instances = Some(Stream { layout: LAYOUT.to_vec(), data: part.clone() });
            scene.mesh(node, Mesh { material: material.clone(), vertices: vertices.clone(), index: index.clone(), instances, cast_shadow, order: 0, bounds });
        }
    }
}
