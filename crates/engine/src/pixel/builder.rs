//! Le constructeur : on empile des formes colorées, il les fond en un maillage par matière.

use super::{shaders, Look};
use crate::color::{glow_color, Color};
use crate::geometry::{between, euler, Geo};
use crate::math::{round, Rng, PI};
use crate::scene::{Material, Mesh, NodeId, Scene, Stream};
use glam::{DMat4, DQuat, DVec3};
use std::sync::Arc;

/// Réglages d'une forme. `..o()` donne les valeurs habituelles.
#[derive(Clone)]
pub struct Opts {
    pub p: [f64; 3],
    pub r: [f64; 3],
    pub s: [f64; 3],
    /// Éclaircit ou assombrit la couleur.
    pub k: f64,
    /// Garde les UV de la forme au lieu de les projeter.
    pub keep_uv: bool,
    /// Tourne le fil du bois d'un quart de tour.
    pub turn: bool,
    pub q: Option<DQuat>,
    /// Nombre de côtés ; 0 prend la valeur habituelle.
    pub seg: usize,
    pub detail: usize,
    pub width: f64,
}
/// Réglages habituels.
pub fn o() -> Opts {
    Opts { p: [0.0; 3], r: [0.0; 3], s: [1.0; 3], k: 1.0, keep_uv: false, turn: false, q: None, seg: 0, detail: 1, width: 0.0 }
}
/// Raccourci : nombre de côtés.
pub fn seg(n: usize) -> Opts {
    Opts { seg: n, ..o() }
}
/// Raccourci : rotation.
pub fn rot(r: [f64; 3]) -> Opts {
    Opts { r, ..o() }
}

/// Position, normale, UV, couleur, joint.
const LAYOUT: [u32; 5] = [3, 3, 2, 3, 2];

/// Une forme, telle qu'elle a été demandée : chaque rendu la modèle à sa façon.
#[derive(Clone)]
pub(crate) enum Shape {
    Any(Geo),
    Cuboid([f64; 3]),
    /// Rayons bas et haut, hauteur.
    Cyl([f64; 3]),
    Ball(f64),
    Rock(f64),
    Limb([[f64; 3]; 2], [f64; 2]),
}
pub(crate) struct Step {
    pub shape: Shape,
    pub mat: &'static str,
    pub color: Color,
    pub o: Opts,
    pub m: DMat4,
}
/// Ce que seul le rendu dessiné sait montrer.
pub(crate) struct Light {
    pub color: Color,
    pub size: f64,
    pub p: [f64; 3],
    pub m: DMat4,
    /// Une flamme, et pas seulement une lueur.
    pub flame: bool,
}

pub struct Builder {
    pub(crate) steps: Vec<Step>,
    pub(crate) lights: Vec<Light>,
    /// Repère dans lequel tombent les formes suivantes.
    pub m: DMat4,
}
impl Default for Builder {
    fn default() -> Self {
        Self::new()
    }
}

impl Builder {
    pub fn new() -> Self {
        Self { steps: vec![], lights: vec![], m: DMat4::IDENTITY }
    }

    fn step(&mut self, shape: Shape, mat: &'static str, color: impl Into<Color>, o: Opts) -> &mut Self {
        let mut color: Color = color.into();
        if o.k != 1.0 {
            color = color.times(o.k);
        }
        self.steps.push(Step { shape, mat, color, o, m: self.m });
        self
    }
    /// Ajoute une forme. Matières : `flat`, `plaster`, `wood`, `bark`, `stone`, `tile`, `glow`.
    pub fn add(&mut self, geo: &Geo, mat: &'static str, color: impl Into<Color>, o: Opts) -> &mut Self {
        self.step(Shape::Any(geo.clone()), mat, color, o)
    }
    pub fn cuboid(&mut self, mat: &'static str, color: impl Into<Color>, s: [f64; 3], p: [f64; 3], o: Opts) -> &mut Self {
        self.step(Shape::Cuboid(s), mat, color, Opts { p, width: s[0], ..o })
    }
    /// Cylindre droit : rayons bas et haut.
    pub fn cyl(&mut self, mat: &'static str, color: impl Into<Color>, s: [f64; 3], p: [f64; 3], o: Opts) -> &mut Self {
        self.step(Shape::Cyl(s), mat, color, Opts { p, ..o })
    }
    pub fn ball(&mut self, mat: &'static str, color: impl Into<Color>, r: f64, p: [f64; 3], o: Opts) -> &mut Self {
        self.step(Shape::Ball(r), mat, color, Opts { p, ..o })
    }
    pub fn rock(&mut self, mat: &'static str, color: impl Into<Color>, r: f64, p: [f64; 3], o: Opts) -> &mut Self {
        self.step(Shape::Rock(r), mat, color, Opts { p, ..o })
    }
    /// Branche : cylindre effilé entre deux points.
    pub fn limb(&mut self, mat: &'static str, color: impl Into<Color>, a: [f64; 3], b: [f64; 3], r: [f64; 2], o: Opts) -> &mut Self {
        let (from, to) = (DVec3::from(a), DVec3::from(b));
        let p = ((from + to) * 0.5).into();
        self.step(Shape::Limb([a, b], r), mat, color, Opts { p, q: Some(between(DVec3::Y, (to - from).normalize())), ..o })
    }
    /// Lueur autour d'une lampe, visible dans le rendu dessiné.
    pub fn halo(&mut self, color: impl Into<Color>, size: f64, p: [f64; 3]) -> &mut Self {
        self.lights.push(Light { color: color.into(), size, p, m: self.m, flame: false });
        self
    }
    /// Flamme qui vacille, visible dans le rendu dessiné.
    pub fn fire(&mut self, color: impl Into<Color>, size: f64, p: [f64; 3]) -> &mut Self {
        self.lights.push(Light { color: color.into(), size, p, m: self.m, flame: true });
        self
    }

    /// Crée le groupe sous `parent`, avec un maillage par matière.
    pub fn build(self, look: &mut Look, scene: &mut Scene, parent: NodeId, name: &str) -> NodeId {
        if let Some(r) = &look.redraw {
            return r.model(self).build(&r.look, scene, parent, name, true);
        }
        let node = scene.group(parent, name);
        for (mat, data) in self.bake() {
            let bounds = crate::scene::bounds(&data, LAYOUT.iter().sum::<u32>() as usize, 0.05);
            scene.mesh(
                node,
                Mesh {
                    material: look.solid(mat),
                    vertices: Stream { layout: LAYOUT.to_vec(), data },
                    index: vec![],
                    instances: None,
                    cast_shadow: !matches!(mat, "glow" | "crystal"),
                    order: 0,
                    bounds,
                },
            );
        }
        node
    }
    /// Fond les formes en une liste de sommets par matière.
    fn bake(self) -> Vec<(&'static str, Vec<f32>)> {
        let mut parts: Vec<(&'static str, Vec<f32>)> = vec![];
        for Step { shape, mat, color, o, m } in self.steps {
            let sides = |usual| if o.seg > 0 { o.seg } else { usual };
            let mut g = match shape {
                Shape::Any(g) => g,
                Shape::Cuboid([w, h, d]) => Geo::cuboid(w, h, d),
                Shape::Cyl([r0, r1, h]) => Geo::cylinder(r1, r0, h, sides(8)),
                Shape::Ball(r) => Geo::icosahedron(r, o.detail),
                Shape::Rock(r) => Geo::dodecahedron(r),
                Shape::Limb([a, b], [r0, r1]) => Geo::cylinder(r1, r0, DVec3::from(a).distance(b.into()) * 1.04, sides(7)),
            }
            .non_indexed();
            if !o.keep_uv {
                box_uv(&mut g, o.s, o.turn, o.p);
            }
            let edge: Vec<[f32; 2]> = g.pos.iter().map(|p| if mat == "tile" { [(p[0] as f64 + o.width / 2.0) as f32, o.width as f32] } else { [0.0; 2] }).collect();
            g.transform(&DMat4::from_scale_rotation_translation(o.s.into(), o.q.unwrap_or_else(|| euler(o.r)), o.p.into()));
            g.transform(&m);
            let c = color.f32();
            let i = parts.iter().position(|p| p.0 == mat).unwrap_or_else(|| {
                parts.push((mat, vec![]));
                parts.len() - 1
            });
            let out = &mut parts[i].1;
            for i in 0..g.count() {
                out.extend(g.pos[i]);
                out.extend(g.nrm[i]);
                out.extend(g.uv[i]);
                out.extend(c);
                out.extend(edge[i]);
            }
        }
        parts
    }
}

fn box_uv(g: &mut Geo, s: [f64; 3], turn: bool, o: [f64; 3]) {
    let shift = o[0] * 0.37 + o[2] * 0.61;
    g.uv = vec![[0.0; 2]; g.count()];
    for i in (0..g.count()).step_by(3) {
        let [ax, ay, az] = g.nrm[i].map(f32::abs);
        for j in i..i + 3 {
            let [x, y, z] = [0, 1, 2].map(|k| g.pos[j][k] as f64 * s[k]);
            let (a, b) = if ay >= ax && ay >= az { (x, z) } else if ax >= az { (z, y) } else { (x, y) };
            let (a, b) = if turn { (b, a) } else { (a, b) };
            g.uv[j] = [(a / 2.0 + shift) as f32, (b / 2.0) as f32];
        }
    }
}

pub(super) fn solid_material(mat: &'static str, texture: impl FnOnce(&'static str) -> crate::texture::TextureRef) -> Arc<Material> {
    Arc::new(match mat {
        "glow" | "crystal" => Material::new("pixel/glow", shaders::GLOW).double_sided(),
        "tile" => Material::new("pixel/solid", shaders::SOLID).texture(&texture("flat")).param(0, [0.55, 1.0, 0.0, 0.0]),
        "bark" => Material::new("pixel/solid", shaders::SOLID).texture(&texture("bark")).param(0, [0.6, 0.0, 0.0, 0.0]),
        _ => Material::new("pixel/solid", shaders::SOLID).texture(&texture(mat)).param(0, [1.0, 0.0, 0.0, 0.0]),
    })
}

pub fn lantern(b: &mut Builder, [x, y, z]: [f64; 3], k: f64) {
    b.cuboid("glow", glow_color("#ffb04a", 2.6), [0.13 * k, 0.17 * k, 0.13 * k], [x, y, z], o());
    b.cuboid("flat", "#46364a", [0.2 * k, 0.04 * k, 0.2 * k], [x, y - 0.1 * k, z], o());
    b.add(&Geo::cone(0.16 * k, 0.12 * k, 4), "flat", "#46364a", Opts { p: [x, y + 0.14 * k, z], r: [0.0, PI / 4.0, 0.0], ..o() });
    b.halo("#ffb04a", 1.1 * k, [x, y, z]);
}

/// Bouquet de prismes lumineux, chaque facette ayant son ton.
#[allow(clippy::too_many_arguments)]
pub fn crystals(b: &mut Builder, at: [f64; 3], dir: [f64; 3], pal: [&str; 3], n: usize, size: f64, r: &mut Rng) {
    let d = DVec3::from(dir).normalize();
    for i in 0..n {
        let j = DVec3::new(r.next() - 0.5, r.next() - 0.5, r.next() - 0.5) * if i > 0 { 1.0 } else { 0.1 };
        let v = (d + j).normalize();
        let len = size * if i > 0 { 0.4 + r.next() * 0.5 } else { 1.0 };
        let rad = len * (0.15 + r.next() * 0.06);
        let q = between(DVec3::Y, v);
        let base = DVec3::from(at) + DVec3::new(r.next() - 0.5, (r.next() - 0.5) * 0.3, r.next() - 0.5) * if i > 0 { size * 0.7 } else { 0.0 };
        for (geo, off) in [(Geo::cylinder(rad, rad * 0.8, len * 0.7, 6), len * 0.35), (Geo::cone(rad, len * 0.32, 6), len * 0.86)] {
            let g = geo.non_indexed();
            let mut by: [Vec<DVec3>; 3] = Default::default();
            for t in g.pos.chunks_exact(3) {
                let (cx, cz) = (t[0][0] as f64 + t[1][0] as f64 + t[2][0] as f64, t[0][2] as f64 + t[1][2] as f64 + t[2][2] as f64);
                let a = ((cz.atan2(cx) + PI) / (PI * 2.0) * 6.0).floor() as usize;
                by[[0, 1, 2, 1, 0, 1][a % 6]].extend(t.iter().map(|p| crate::geometry::d3(*p)));
            }
            for (k, list) in by.iter().enumerate() {
                if !list.is_empty() {
                    b.add(&Geo::triangles(list), "crystal", glow_color(pal[k], [0.75, 1.0, 1.35][k]), Opts { p: (base + v * off).into(), q: Some(q), ..o() });
                }
            }
        }
    }
}

/// Arrondi à la JavaScript, utile pour placer des piquets.
pub fn rounded(x: f64) -> usize {
    round(x) as usize
}
