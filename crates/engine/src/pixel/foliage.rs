//! Feuilles, herbe et sprites : des cartes tournées vers le regard, dessinées par milliers d'un coup.

use super::{shaders, Look};
use crate::geometry::Geo;
use crate::math::{noise, round, Rng};
use crate::scene::{bounds, tiles, Material, Mesh, NodeId, Scene, Stream};
use crate::texture::{ramp_texture, TextureRef};
use glam::DVec3;
use std::sync::Arc;

/// Un maillage par carreau, tous de la même matière.
fn sow(scene: &mut Scene, node: NodeId, m: Material, layout: &[u32], data: Vec<f32>, shadow: bool, tile: Option<f64>) {
    let stride = layout.iter().sum::<u32>();
    let m = Arc::new(m);
    for part in tiles(data, stride as usize, tile) {
        let mut mesh = cards(Material::new("", ""), &[(stride, &part)], shadow);
        mesh.material = m.clone();
        mesh.bounds = tile.and_then(|_| bounds(&part, stride as usize, 1.6));
        mesh.instances.as_mut().unwrap().layout = layout.to_vec();
        scene.mesh(node, mesh);
    }
}

/// Maillage de cartes carrées. `instances` : `(composantes, valeurs)` par carte.
pub fn cards(material: Material, instances: &[(u32, &[f32])], cast_shadow: bool) -> Mesh {
    let q = Geo::plane(1.0, 1.0, 1, 1);
    Mesh {
        material: Arc::new(material),
        vertices: Stream::zip(&[(3, q.pos.as_flattened()), (2, q.uv.as_flattened())]),
        index: q.index,
        instances: Some(Stream::zip(instances)),
        cast_shadow,
        order: 0, bounds: None,
    }
}

// ------------------------------------------------------------------ feuilles

/// Réglages d'une feuille.
#[derive(Clone, Copy)]
pub struct Leaf {
    /// Ligne de la rampe de couleurs.
    pub ramp: usize,
    pub size: f64,
    pub sway: f64,
    /// Seconde de l'intro où elle pousse.
    pub delay: f64,
    pub tone: f64,
}
impl Default for Leaf {
    fn default() -> Self {
        Self { ramp: 0, size: 0.5, sway: 1.0, delay: 1.5, tone: 0.0 }
    }
}

pub struct Leaves {
    /// Côté des carreaux qui partagent une grande zone, pour ne dessiner que ce qui se voit.
    pub tile: Option<f64>,
    ramps: Vec<[&'static str; 5]>,
    data: Vec<f32>,
    r: Rng,
    /// Boules et feuilles seules, telles que demandées : le rendu dessiné les refait à sa façon.
    pub masses: Vec<(DVec3, [f64; 3], Leaf)>,
    pub singles: Vec<(DVec3, DVec3, Leaf)>,
    /// Vrai pour ne retenir que les demandes.
    pub noted: bool,
}
impl Leaves {
    pub fn new(ramps: &[[&'static str; 5]]) -> Self {
        Self { tile: None, ramps: ramps.to_vec(), data: vec![], r: Rng::new(77), masses: vec![], singles: vec![], noted: false }
    }
    pub fn add(&mut self, p: DVec3, n: DVec3, o: Leaf) {
        if self.noted {
            return self.singles.push((p, n, o));
        }
        let r = &mut self.r;
        let d = [o.ramp as f64, o.size * (0.82 + r.next() * 0.4), (r.next() * 4.0).floor(), (r.next() * 4.0).floor()];
        let e = [o.sway, o.delay + r.next() * 0.25, o.tone + (r.next() - 0.5) * 0.16, r.next()];
        self.data.extend([p.x, p.y, p.z, n.x, n.y, n.z].iter().chain(&d).chain(&e).map(|v| *v as f32));
    }
    /// Feuilles réparties sur une boule aplatie. Rien sous la hauteur `floor`.
    pub fn blob(&mut self, c: [f64; 3], rad: [f64; 3], density: f64, floor: Option<f64>, o: Leaf) {
        if self.noted {
            return self.masses.push((c.into(), rad, o));
        }
        let [rx, ry, rz] = rad;
        let area = (rx * rz + rx * ry + ry * rz) / 3.0;
        let count = round(density * area) as usize;
        for i in 0..count {
            let y = 1.0 - 2.0 * (i as f64 + 0.5) / count as f64;
            let a = i as f64 * 2.39996 + self.r.next() * 0.7;
            let q = (1.0 - y * y).sqrt();
            let n = DVec3::new(a.cos() * q, y, a.sin() * q);
            let j = 0.9 + self.r.next() * 0.16;
            let v = DVec3::new(c[0] + n.x * rx * j, c[1] + n.y * ry * j, c[2] + n.z * rz * j);
            if floor.is_some_and(|f| v.y < f) {
                continue;
            }
            self.add(v, n, o);
        }
    }
    pub fn build(self, look: &mut Look, scene: &mut Scene, parent: NodeId) -> NodeId {
        let node = scene.group(parent, "feuilles");
        if !self.data.is_empty() {
            let m = Material::new("pixel/leaves", shaders::LEAVES)
                .double_sided()
                .texture(&look.leaf_texture())
                .texture(&ramp_texture(&self.ramps))
                .param(0, [self.ramps.len() as f32, 0.0, 0.0, 0.0]);
            sow(scene, node, m, &[3, 3, 4, 4], self.data, true, self.tile);
        }
        node
    }
}
/// Rayons d'une boule de feuillage ordinaire.
pub fn round_blob(rad: f64) -> [f64; 3] {
    [rad, rad * 0.86, rad]
}

// ------------------------------------------------------------------ pelouse

pub struct Grass<'a> {
    pub ground: TextureRef,
    pub height: &'a dyn Fn(f64, f64) -> f64,
    /// Endroits où rien ne pousse.
    pub bare: &'a dyn Fn(f64, f64) -> bool,
    /// Teinte de base, teinte claire, lumière ajoutée au clair.
    pub tone: [[f32; 3]; 3],
    pub size: f64,
    /// Demi-largeur à couvrir, et côté des carreaux dans une grande zone.
    pub half: f64,
    pub tile: Option<f64>,
}
pub const GRASS_TONE: [[f32; 3]; 3] = [[0.86, 0.93, 0.98], [1.7, 1.45, 1.05], [0.02, 0.035, 0.0]];

pub fn grass(look: &mut Look, scene: &mut Scene, parent: NodeId, g: Grass) -> NodeId {
    let mut r = Rng::new(5);
    let mut data: Vec<f32> = vec![];
    const STEP: f64 = 0.118;
    let half = g.half;
    let mut z = -half + 0.05;
    while z < half {
        let mut x = -half + 0.05;
        while x < half {
            let px = x + (r.next() - 0.5) * STEP * 1.3;
            let pz = z + (r.next() - 0.5) * STEP * 1.3;
            x += STEP;
            if px.abs() > half - 0.03 || pz.abs() > half - 0.03 || (g.bare)(px, pz) {
                continue;
            }
            let tall = noise(px * 0.9 + 31.0, pz * 0.9 + 8.0);
            if r.next() > 0.55 + tall * 0.7 {
                continue;
            }
            let at = [px, (g.height)(px, pz) - 0.02, pz];
            let d = [(0.2 + tall * 0.2 + r.next() * 0.1) * g.size, (r.next() * 4.0).floor(), r.next(), (px.hypot(pz) * 0.12).min(2.5) + 0.7];
            data.extend(at.iter().chain(&d).map(|v| *v as f32));
        }
        z += STEP;
    }
    let mut m = Material::new("pixel/grass", shaders::GRASS).double_sided().texture(&look.grass_texture()).texture(&g.ground);
    for (i, [r, gr, b]) in g.tone.into_iter().enumerate() {
        m = m.param(i, [r, gr, b, 0.0]);
    }
    let node = scene.group(parent, "herbe");
    sow(scene, node, m, &[3, 4], data, false, g.tile);
    node
}

// ------------------------------------------------------------------ fleurs et légumes

/// Réglages d'un sprite.
#[derive(Clone, Copy)]
pub struct Sprite {
    pub sway: f64,
    /// 1 : pend sous son point d'attache.
    pub hang: f64,
    pub delay: Option<f64>,
    /// Direction du bord qu'il suit quand il pend.
    pub along: [f64; 2],
}
impl Default for Sprite {
    fn default() -> Self {
        Self { sway: 1.0, hang: 0.0, delay: None, along: [0.0; 2] }
    }
}
pub struct Sprites {
    /// Comme pour [`Leaves`].
    pub tile: Option<f64>,
    /// Faux pour un champ serré, qui se noierait dans sa propre ombre.
    pub shadow: bool,
    sheet: TextureRef,
    glow: f32,
    data: Vec<f32>,
    r: Rng,
}
/// Un sprite tel qu'il a été planté.
pub struct Planted {
    pub at: [f64; 3],
    pub id: usize,
    pub size: f64,
    pub sway: f64,
    pub delay: f64,
}
impl Sprites {
    /// `glow` (0..1) fait briller les texels les plus clairs.
    pub fn new(sheet: TextureRef, glow: f32) -> Self {
        Self { tile: None, shadow: true, sheet, glow, data: vec![], r: Rng::new(9) }
    }
    pub fn add(&mut self, [x, y, z]: [f64; 3], id: usize, size: f64, o: Sprite) {
        let delay = match o.delay {
            Some(d) => d,
            None => 1.1 + (x.hypot(z) * 0.12).min(2.5) + self.r.next() * 0.3,
        };
        let flip = if self.r.next() > 0.5 { 1.0 } else { 0.0 };
        self.data.extend([x, y, z, id as f64, size, o.sway, o.hang, delay, flip, o.along[0], o.along[1]].map(|v| v as f32));
    }
    /// Ce qui a été planté, pour qui veut le montrer autrement.
    pub fn planted(&self) -> impl Iterator<Item = Planted> + '_ {
        self.data.chunks_exact(11).map(|d| {
            let v = |i: usize| d[i] as f64;
            Planted { at: [v(0), v(1), v(2)], id: d[3] as usize, size: v(4), sway: v(5), delay: v(7) }
        })
    }
    pub fn build(self, scene: &mut Scene, parent: NodeId) -> NodeId {
        let node = scene.group(parent, "sprites");
        if !self.data.is_empty() {
            let m = Material::new("pixel/sprites", shaders::SPRITES).double_sided().texture(&self.sheet).param(0, [self.glow, 0.0, 0.0, 0.0]);
            sow(scene, node, m, &[3, 4, 4], self.data, self.shadow, self.tile);
        }
        node
    }
}
