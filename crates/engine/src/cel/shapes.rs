//! Modèles du rendu dessiné. Les mêmes appels que le constructeur pixel art, mais tout sort arrondi,
//! avec un trait d'encre dont le poids suit la taille de la pièce.

use super::Look;
use crate::color::Color;
use crate::geometry::{between, euler, spline, CatmullRom, Geo};
use crate::math::{lerp, noise, sign, Rng, PI};
use crate::scene::{bounds, Mesh, NodeId, Scene, Stream};
use glam::{DMat4, DQuat, DVec3};
use std::collections::HashMap;

// ------------------------------------------------------------------ formes

fn round_box(w: f64, h: f64, d: f64, r: f64, fine: usize, taper: f64) -> Geo {
    let n = fine * 2 + 1;
    let mut g = Geo::cuboid_grid(1.0, 1.0, 1.0, n);
    let half = 0.5 / n as f64;
    let r = r.min(w / 2.0).min(h / 2.0).min(d / 2.0);
    for (p, m) in g.pos.iter_mut().zip(&mut g.nrm) {
        let [x, y, z] = p.map(|v| v as f64);
        let v = DVec3::new(x - sign(x) * half, y - sign(y) * half, z - sign(z) * half).normalize();
        let q = [sign(x) * (w / 2.0 - r) + v.x * r, sign(y) * (h / 2.0 - r) + v.y * r, sign(z) * (d / 2.0 - r) + v.z * r];
        let k = 1.0 + (taper - 1.0) * (q[1] / h + 0.5);
        *p = [(q[0] * k) as f32, q[1] as f32, (q[2] * k) as f32];
        *m = v.as_vec3().into();
    }
    g
}
/// Surface de révolution. `steps` : passe une courbe par les points ; `fold` : plis de tissu.
pub fn lathe(pts: &[[f64; 2]], seg: usize, steps: usize, fold: f64) -> Geo {
    let p = if steps > 0 { spline(pts, steps) } else { pts.to_vec() };
    let mut g = Geo::lathe(&p, if fold > 0.0 { 60 } else { seg });
    if fold > 0.0 {
        let top = pts[pts.len() - 1][1];
        for p in &mut g.pos {
            let [x, y, z] = p.map(|v| v as f64);
            let w = x.atan2(z);
            let k = 1.0 + fold * ((w * 8.0 + y * 1.5).sin() + 0.4 * (w * 13.0).sin()) * (1.0 - y / top).max(0.0);
            *p = [(x * k) as f32, y as f32, (z * k) as f32];
        }
        g.compute_normals();
    }
    g
}
/// Cône arrondi.
pub fn cone(r: f64, h: f64) -> Geo {
    let pts = [
        [0.001, -h / 2.0],
        [r * 0.8, -h / 2.0],
        [r, -h / 2.0 + r * 0.22],
        [r * 0.7, -h * 0.1],
        [r * 0.32, h * 0.28],
        [r * 0.12, h / 2.0 - r * 0.05],
        [0.001, h / 2.0],
    ];
    let big = r > 0.12;
    lathe(&pts, if big { 16 } else { 9 }, if big { 14 } else { 8 }, 0.0)
}
pub fn torus(radius: f64, tube: f64) -> Geo {
    Geo::torus(radius, tube, 9, if radius > 0.3 { 32 } else { 16 }, PI * 2.0)
}
fn drum(r0: f64, r1: f64, h: f64, seg: usize) -> Geo {
    let b = r0.min(r1).min(h / 2.0) * 0.35;
    let l = h / 2.0;
    lathe(&[[0.001, -l], [r0 - b, -l], [r0 - b * 0.3, -l + b * 0.3], [r0, -l + b], [r1, l - b], [r1 - b * 0.3, l - b * 0.3], [r1 - b, l], [0.001, l]], seg, 0, 0.0)
}
fn capsule(r0: f64, r1: f64, l: f64, seg: usize) -> Geo {
    let q: [f64; 3] = [0.0, 0.5, 0.87];
    let mut a = vec![[0.001, -l / 2.0 - r0]];
    a.extend(q.iter().rev().map(|k| [r0 * (1.0 - k * k).sqrt(), -l / 2.0 - r0 * k]));
    a.extend(q.iter().map(|k| [(r1 * (1.0 - k * k).sqrt()).max(0.001), l / 2.0 + r1 * k]));
    a.push([0.0005, l / 2.0 + r1]);
    lathe(&a, seg, 0, 0.0)
}
fn stone(seed: usize) -> Geo {
    let mut g = Geo::sphere(1.0, 14, 10);
    for p in &mut g.pos {
        let [x, y, z] = p.map(|v| v as f64);
        let k = 0.86 + (noise(x * 1.7 + seed as f64 * 9.0 + 20.0, y * 1.7 + z * 1.3 + 20.0) - 0.5) * 0.7;
        *p = [(x * k) as f32, (y * k) as f32, (z * k) as f32];
    }
    g.compute_normals();
    g
}
fn tube(pts: &[[f64; 3]], r0: f64, r1: f64, n: usize, radial: usize) -> Geo {
    let k = CatmullRom::new(pts.iter().map(|p| DVec3::from(*p)).collect(), false);
    let mut g = Geo::tube(&k, n, 1.0, radial);
    for i in 0..=n {
        let q = k.at(i as f64 / n as f64);
        let r = r0 + ((r1 - r0) * i as f64) / n as f64;
        for p in &mut g.pos[i * (radial + 1)..(i + 1) * (radial + 1)] {
            *p = ((crate::geometry::d3(*p) - q) * r + q).as_vec3().into();
        }
    }
    g
}
/// Les coins d'une forme anguleuse partagent une direction, pour que l'encre se referme autour.
fn closed(p: &[[f32; 3]], n: &[[f32; 3]]) -> Vec<[f32; 3]> {
    let key = |p: &[f32; 3]| p.map(|v| crate::math::round(v as f64 * 2e3) as i64);
    let mut sum: HashMap<[i64; 3], DVec3> = HashMap::new();
    for (p, n) in p.iter().zip(n) {
        *sum.entry(key(p)).or_default() += crate::geometry::d3(*n);
    }
    p.iter()
        .map(|p| {
            let s = sum[&key(p)];
            let l = s.length();
            (s / if l == 0.0 { 1.0 } else { l }).as_vec3().into()
        })
        .collect()
}

// ------------------------------------------------------------------ constructeur

/// Réglages d'une forme. `..o()` donne les valeurs habituelles.
#[derive(Clone)]
pub struct Opts {
    pub p: [f64; 3],
    pub r: [f64; 3],
    pub s: [f64; 3],
    pub q: Option<DQuat>,
    /// Part de lumière propre, 0 à 1.
    pub shine: Option<f64>,
    /// Une couleur par sommet.
    pub paint: Option<Vec<Color>>,
    /// Poids du trait d'encre ; 0 l'enlève.
    pub ink: Option<f64>,
    /// Forme à arêtes vives.
    pub sharp: bool,
    /// Arrondi des boîtes, en part du plus petit côté.
    pub round: f64,
    pub taper: f64,
    pub seg: usize,
    pub steps: Option<usize>,
    pub fold: f64,
}
pub fn o() -> Opts {
    Opts { p: [0.0; 3], r: [0.0; 3], s: [1.0; 3], q: None, shine: None, paint: None, ink: None, sharp: false, round: 0.32, taper: 1.0, seg: 22, steps: None, fold: 0.0 }
}
pub fn ink(k: f64) -> Opts {
    Opts { ink: Some(k), ..o() }
}
pub fn size(s: [f64; 3]) -> Opts {
    Opts { s, ..o() }
}
pub fn rot(r: [f64; 3]) -> Opts {
    Opts { r, ..o() }
}

struct Part {
    pos: Vec<[f32; 3]>,
    nrm: Vec<[f32; 3]>,
    hull: Vec<[f32; 3]>,
    tone: Vec<[f32; 4]>,
    index: Vec<u32>,
    ink: bool,
}

/// Surface et trait d'encre d'un modèle : sommets et triangles.
pub struct Mould {
    pub body: Option<(Stream, Vec<u32>)>,
    pub hull: Option<(Stream, Vec<u32>)>,
}

#[derive(Default)]
pub struct Builder {
    pub m: DMat4,
    /// Borde la silhouette d'un liseré clair, par-dessus l'encre.
    pub lined: bool,
    body: Vec<Part>,
    flame: Vec<Part>,
    halos: Vec<([f64; 4], Color)>,
    rocks: usize,
}

impl Builder {
    pub fn new() -> Self {
        Self::default()
    }
    /// Matières : `glow` brille d'elle-même, `flame` vacille, tout autre nom est une surface ordinaire.
    pub fn add(&mut self, g: &Geo, mat: &str, color: impl Into<Color>, o: Opts) -> &mut Self {
        let m = self.m * DMat4::from_scale_rotation_translation(o.s.into(), o.q.unwrap_or_else(|| euler(o.r)), o.p.into());
        let shine = o.shine.unwrap_or(if mat == "glow" { 1.0 } else { 0.0 });
        let tone = |c: Color| [c.r, c.g, c.b].map(|v| ((v.min(1.0).sqrt() * 255.0) as u8) as f32 / 255.0);
        let color = tone(color.into());
        let shine = ((shine * 255.0) as u8) as f32 / 255.0;
        let tones = (0..g.count())
            .map(|i| {
                let [r, g, b] = o.paint.as_ref().map_or(color, |p| tone(p[i]));
                [r, g, b, shine]
            })
            .collect();
        let (mut lo, mut hi) = (DVec3::splat(1e9), DVec3::splat(-1e9));
        for p in &g.pos {
            lo = lo.min(crate::geometry::d3(*p));
            hi = hi.max(crate::geometry::d3(*p));
        }
        let scale = (m.determinant() / (o.s[0] * o.s[1] * o.s[2])).abs().cbrt();
        let thin = ((hi - lo) * DVec3::from(o.s)).min_element() * scale;
        let mut t = g.clone();
        t.transform(&m);

        let flame = mat == "flame";
        let mut inked = false;
        let hull = if flame {
            let seed = (self.flame.len() as f64 * 0.137) % 1.0;
            let tall = hi.y - lo.y;
            g.pos.iter().map(|p| [((p[1] as f64 - lo.y) / tall).powf(1.5) as f32, seed as f32, (tall * scale * o.s[1]) as f32]).collect()
        } else {
            let w = o.ink.unwrap_or(if mat == "glow" { 0.0 } else { (thin / 0.24).clamp(0.28, 1.0) });
            inked = w != 0.0;
            let dir = if o.sharp { closed(&t.pos, &t.nrm) } else { t.nrm.clone() };
            dir.into_iter().map(|n| n.map(|v| (v as f64 * w) as f32)).collect()
        };
        let index = if t.index.is_empty() { (0..t.pos.len() as u32).collect() } else { t.index };
        let part = Part { pos: t.pos, nrm: t.nrm, hull, tone: tones, index, ink: inked };
        if flame { self.flame.push(part) } else { self.body.push(part) }
        self
    }
    pub fn cuboid(&mut self, mat: &str, color: impl Into<Color>, s: [f64; 3], p: [f64; 3], o: Opts) -> &mut Self {
        let low = s[0].min(s[1]).min(s[2]);
        self.add(&round_box(s[0], s[1], s[2], low * o.round, if low > 0.1 { 2 } else { 1 }, o.taper), mat, color, Opts { p, ..o })
    }
    pub fn cyl(&mut self, mat: &str, color: impl Into<Color>, [r0, r1, h]: [f64; 3], p: [f64; 3], o: Opts) -> &mut Self {
        self.add(&drum(r0, r1, h, if r0.max(r1) > 0.15 { 24 } else { 12 }), mat, color, Opts { p, ..o })
    }
    pub fn ball(&mut self, mat: &str, color: impl Into<Color>, r: f64, p: [f64; 3], o: Opts) -> &mut Self {
        let (w, h) = if r > 0.4 { (30, 22) } else if r > 0.1 { (18, 13) } else { (11, 8) };
        self.add(&Geo::sphere(r, w, h), mat, color, Opts { p, ..o })
    }
    pub fn rock(&mut self, mat: &str, color: impl Into<Color>, r: f64, p: [f64; 3], o: Opts) -> &mut Self {
        self.rocks += 1;
        let s = o.s.map(|v| v * r * 1.12);
        self.add(&stone(self.rocks % 7), mat, color, Opts { p, s, ..o })
    }
    pub fn limb(&mut self, mat: &str, color: impl Into<Color>, a: [f64; 3], b: [f64; 3], [r0, r1]: [f64; 2], o: Opts) -> &mut Self {
        let (a, b) = (DVec3::from(a), DVec3::from(b));
        let l = (b - a).length();
        let g = capsule(r0, r1, l, if r0.max(r1) > 0.07 { 14 } else { 8 });
        self.add(&g, mat, color, Opts { p: ((a + b) * 0.5).into(), q: Some(between(DVec3::Y, (b - a) / l)), ..o })
    }
    pub fn tube(&mut self, mat: &str, color: impl Into<Color>, pts: &[[f64; 3]], [r0, r1]: [f64; 2], o: Opts) -> &mut Self {
        let wide = r0.max(r1);
        let big = wide > 0.06;
        let color = color.into();
        let o = Opts { ink: Some(o.ink.unwrap_or((wide * 2.0 / 0.24).clamp(0.3, 1.0))), ..o };
        let steps = o.steps.unwrap_or(if big { 18 } else { 12 });
        self.add(&tube(pts, r0, r1, steps, if big { 12 } else { 7 }), mat, color, o.clone());
        self.ball(mat, color, r0, pts[0], o.clone());
        self.ball(mat, color, r1, pts[pts.len() - 1], o)
    }
    pub fn lathe(&mut self, mat: &str, color: impl Into<Color>, pts: &[[f64; 2]], o: Opts) -> &mut Self {
        self.add(&lathe(pts, o.seg, o.steps.unwrap_or(20), o.fold), mat, color, o)
    }
    pub fn dome(&mut self, mat: &str, color: impl Into<Color>, r: f64, p: [f64; 3], o: Opts) -> &mut Self {
        self.add(&Geo::sphere_with(r, 20, 9, 0.0, PI * 2.0, 0.0, PI / 2.0), mat, color, Opts { p, ..o })
    }
    /// Flamme de hauteur `h`, avec la lumière autour.
    pub fn fire(&mut self, color: impl Into<Color>, h: f64, p: [f64; 3], halo: f64) -> &mut Self {
        let color = color.into();
        self.add(&lathe(&[[0.001, 0.0], [0.2, 0.1], [0.27, 0.3], [0.13, 0.68], [0.001, 1.0]], 12, 12, 0.0), "flame", color, Opts { p, s: [h; 3], ..o() });
        if halo > 0.0 {
            self.halo(color, h * 2.6 * halo, [p[0], p[1] + h * 0.4, p[2]]);
        }
        self
    }
    pub fn halo(&mut self, color: impl Into<Color>, size: f64, p: [f64; 3]) -> &mut Self {
        let at = self.m.transform_point3(p.into());
        self.halos.push(([at.x, at.y, at.z, size * self.m.determinant().cbrt()], color.into()));
        self
    }
    /// Exécute `draw` avec le constructeur déplacé par `m`.
    pub fn within(&mut self, m: DMat4, draw: impl FnOnce(&mut Self)) {
        let was = self.m;
        self.m *= m;
        draw(self);
        self.m = was;
    }

    /// Le modèle à part, pour en planter des milliers d'exemplaires avec [`super::crop`].
    pub fn mould(self) -> Mould {
        let pack = |list: Vec<&Part>| (!list.is_empty()).then(|| join(list.into_iter()));
        Mould { body: pack(self.body.iter().collect()), hull: pack(self.body.iter().filter(|p| p.ink).collect()) }
    }
    pub fn build(self, look: &Look, scene: &mut Scene, parent: NodeId, name: &str, shadow: bool) -> NodeId {
        let node = scene.group(parent, name);
        for (list, material, cast_shadow) in [(&self.body, &look.body, shadow), (&self.flame, &look.flame, false)] {
            if !list.is_empty() {
                let (vertices, index) = join(list.iter());
                let bounds = bounds(&vertices.data, vertices.stride(), 0.3);
                scene.mesh(node, Mesh { material: material.clone(), vertices, index, instances: None, cast_shadow, order: 0, bounds });
            }
        }
        if self.body.iter().any(|p| p.ink) {
            let (vertices, index) = join(self.body.iter().filter(|p| p.ink));
            let bounds = bounds(&vertices.data, vertices.stride(), 0.3);
            for material in [Some(&look.outline), self.lined.then_some(&look.rim)].into_iter().flatten() {
                scene.mesh(node, Mesh { material: material.clone(), vertices: vertices.clone(), index: index.clone(), instances: None, cast_shadow: false, order: 0, bounds });
            }
        }
        if !self.halos.is_empty() {
            let data = self.halos.iter().flat_map(|(a, c)| a.map(|v| v as f32).into_iter().chain(c.f32())).collect();
            let mut m = quads(look.halo.clone(), Stream { layout: vec![4, 3], data });
            m.order = 7;
            scene.mesh(node, m);
        }
        node
    }
}
fn join<'a>(parts: impl Iterator<Item = &'a Part>) -> (Stream, Vec<u32>) {
    let (mut data, mut index) = (vec![], vec![]);
    let mut base = 0;
    for p in parts {
        for i in 0..p.pos.len() {
            data.extend(p.pos[i]);
            data.extend(p.nrm[i]);
            data.extend(p.hull[i]);
            data.extend(p.tone[i]);
        }
        index.extend(p.index.iter().map(|i| i + base));
        base += p.pos.len() as u32;
    }
    (Stream { layout: vec![3, 3, 3, 4], data }, index)
}
/// Carrés de −1 à 1, un par exemplaire.
pub fn quads(material: std::sync::Arc<crate::scene::Material>, instances: Stream) -> Mesh {
    Mesh {
        material,
        vertices: Stream { layout: vec![3], data: vec![-1., -1., 0., 1., -1., 0., -1., 1., 0., 1., 1., 0.] },
        index: vec![0, 1, 2, 1, 3, 2],
        instances: Some(instances),
        cast_shadow: false,
        order: 8, bounds: None,
    }
}

/// Bouquet de prismes à pointe, chaque facette ayant son ton. `pal` : sombre, moyen, clair.
#[allow(clippy::too_many_arguments)]
pub fn crystals(b: &mut Builder, at: [f64; 3], dir: [f64; 3], pal: [&str; 3], n: usize, size: f64, r: &mut Rng, shine: f64) {
    let d = DVec3::from(dir).normalize();
    let tones = pal.map(Color::from);
    for i in 0..n {
        let j = DVec3::new(r.next() - 0.5, r.next() - 0.5, r.next() - 0.5) * if i > 0 { 1.1 } else { 0.1 };
        let v = (d + j).normalize();
        let l = size * if i > 0 { 0.38 + r.next() * 0.5 } else { 1.0 };
        let w = l * (0.15 + r.next() * 0.05);
        let base = DVec3::from(at) + DVec3::new(r.next() - 0.5, (r.next() - 0.5) * 0.3, r.next() - 0.5) * if i > 0 { size * 0.7 } else { 0.0 };
        let ring = |k: f64, y: f64, j: usize| {
            let a = j as f64 / 6.0 * PI * 2.0;
            DVec3::new(a.cos() * k, y, a.sin() * k)
        };
        let top = DVec3::new(w * 0.15, l, 0.0);
        let (mut pos, mut tone) = (vec![], vec![]);
        for j in 0..6 {
            let k = (j + 1) % 6;
            let (a, b) = (|j| ring(w * 0.7, 0.0, j), |j| ring(w, l * 0.68, j));
            pos.extend([a(j), b(j), a(k), a(k), b(j), b(k), b(j), top, b(k)]);
            tone.extend([tones[[0, 1, 2, 1, 0, 1][j]]; 6]);
            tone.extend([tones[[1, 2, 2, 1, 1, 2][j]]; 3]);
        }
        let o = Opts { p: base.into(), q: Some(between(DVec3::Y, v)), shine: Some(shine), sharp: true, paint: Some(tone), ink: Some((w / 0.1).min(1.0)), ..o() };
        b.add(&Geo::triangles(&pos), "crystal", "#ffffff", o);
    }
}

/// Repère placé en (x, y, z) et tourné de `ry`.
pub fn at(x: f64, y: f64, z: f64, ry: f64) -> DMat4 {
    DMat4::from_rotation_translation(euler([0.0, ry, 0.0]), DVec3::new(x, y, z))
}
/// Rayon entre deux valeurs, pratique pour les tours.
pub fn taper(a: f64, b: f64, t: f64) -> f64 {
    lerp(a, b, t)
}
