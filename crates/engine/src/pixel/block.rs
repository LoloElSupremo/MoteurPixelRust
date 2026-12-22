//! Le bloc sur lequel repose chaque monde : le sol, quatre faces de terre en couches creusées chacune
//! d'une cavité, des rochers, des racines, du gazon sur le bord, des lianes, et la pierre brisée dessous.
//! Faces : 0 regarde vers +z, 1 vers +x, 2 vers −z, 3 vers −x.

use super::builder::{o, seg, Builder, Opts};
use super::foliage::{Leaf, Leaves, Sprite, Sprites};
use super::{shaders, Look};
use crate::geometry::Geo;
use crate::math::{lerp, Rng, H, PI, S as BLOCK};
use crate::scene::{Material, Mesh, NodeId, Scene, Stream};
use crate::texture::{line_texture, TextureRef};
use glam::{DMat4, DVec3};
use std::sync::Arc;

/// Une cavité. Une par face au plus.
#[derive(Clone)]
pub struct Cave {
    pub f: usize,
    /// Centre le long de la face, sol, demi-largeur, hauteur, profondeur.
    pub s: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub d: f64,
    pub c: &'static str,
    pub mat: &'static str,
    pub round: bool,
    /// Un cadre remplace les pierres du pourtour.
    pub frame: bool,
}

pub struct Tone<'a> {
    pub rim: &'a dyn Fn(usize) -> &'static str,
    pub boulder: &'a dyn Fn(f64) -> &'static str,
    pub root: &'static str,
    pub shard: &'a [&'static str],
}

pub struct Block<'a> {
    /// Demi-largeur.
    pub half: f64,
    /// Dessus du bloc ; `None` quand le monde fabrique son propre sol.
    pub ground: Option<TextureRef>,
    pub side: &'a dyn Fn(usize) -> TextureRef,
    pub height: &'a dyn Fn(f64, f64) -> f64,
    pub caves: &'a [Cave],
    pub tone: Tone<'a>,
    /// Sprites du gazon qui pend, rampe des lianes.
    pub turf: [usize; 2],
    pub vine: usize,
    /// Face et endroit où quelque chose tombe : rien d'autre n'y pousse.
    pub gap: Option<(usize, f64)>,
    pub wet: &'a dyn Fn(f64, f64) -> bool,
    pub seed: u32,
    pub boulders: usize,
    pub roots: usize,
    pub vines: usize,
}

/// Bloc commencé : on peut encore y ajouter des formes avant `finish`.
pub struct BlockParts {
    pub node: NodeId,
    pub b: Builder,
    pub r: Rng,
}
impl BlockParts {
    pub fn finish(self, look: &mut Look, scene: &mut Scene) -> NodeId {
        self.b.build(look, scene, self.node, "terre");
        self.node
    }
}

/// Place devant la face `f` ce qui est modelé devant la face 0.
pub fn face_turn(f: usize) -> DMat4 {
    DMat4::from_rotation_y(f as f64 * PI / 2.0)
}
fn earth(geo: &Geo, material: Material) -> Mesh {
    let v = Stream::zip(&[(3, geo.pos.as_flattened()), (3, geo.nrm.as_flattened()), (2, geo.uv.as_flattened())]);
    Mesh { material: Arc::new(material), vertices: v, index: geo.index.clone(), instances: None, cast_shadow: true, order: 0, bounds: None }
}

/// Position sur la face `f`, à `s` de son centre.
fn on_face(f: usize, s: f64, half: f64) -> [f64; 2] {
    match f {
        0 => [s, half],
        1 => [half, -s],
        2 => [-s, -half],
        _ => [-half, s],
    }
}

pub fn block(scene: &mut Scene, parent: NodeId, leaves: &mut Leaves, sprites: &mut Sprites, a: Block) -> BlockParts {
    let node = scene.group(parent, "bloc");
    let mut r = Rng::new(a.seed);
    let height = a.height;
    let half = a.half;
    // un grand bloc garde la même densité de détails
    let k = (half / BLOCK).round().max(1.0) as usize;
    let steps = 120 * if k > 1 { k / 2 + 1 } else { 1 };

    let flat = line_texture(&[0.0]);
    if let Some(ground) = &a.ground {
        let mut g = Geo::plane(half * 2.0, half * 2.0, steps, steps);
        g.transform(&DMat4::from_rotation_x(-PI / 2.0));
        for p in &mut g.pos {
            p[1] = height(p[0] as f64, p[2] as f64) as f32;
        }
        g.compute_normals();
        scene.mesh(node, earth(&g, Material::new("pixel/earth", shaders::EARTH).texture(ground).texture(&flat).param(0, [0.12, 0.0, H as f32, 0.0])));
    }

    let mut b = Builder::new();
    let in_cave = |f: usize, s: f64, y: f64, m: f64| a.caves.iter().any(|c| c.f == f && (s - c.s).abs() < c.w + m && y > c.y - m && y < c.y + c.h + m);
    let in_gap = |f: usize, s: f64, m: f64| a.gap.is_some_and(|(gf, gs)| f == gf && (s - gs).abs() < m);

    for f in 0..4 {
        let at = |s: f64| on_face(f, s, half);
        let rise = |s: f64| {
            let [x, z] = at(s);
            height(x, z)
        };
        let lift = |s: f64| {
            let h = rise(s);
            if h.abs() < 0.2 { 0.0 } else { h }
        };
        let out = [[0.0, 1.0], [1.0, 0.0], [0.0, -1.0], [-1.0, 0.0]][f];
        let turned = face_turn(f);
        let cave = a.caves.iter().find(|c| c.f == f);

        let step = |i: usize| -half + (i as f64 / steps as f64) * half * 2.0;
        let mut shape = vec![[-half, -H], [half, -H]];
        shape.extend((0..=steps).rev().map(|i| [step(i), rise(step(i))]));
        const N: usize = 26;
        let mut rim = vec![];
        for (cave, i) in cave.iter().flat_map(|c| (0..N).map(move |i| (*c, i))) {
            let j = 1.0 + (r.next() - 0.5) * 0.12;
            rim.push(if cave.round {
                let t = i as f64 / N as f64 * PI * 2.0;
                [t.cos() * cave.w * j, cave.h / 2.0 + t.sin() * cave.h / 2.0 * j]
            } else if i < 7 {
                [lerp(-1.0, 1.0, i as f64 / 6.0) * cave.w, 0.0]
            } else {
                let t = (i - 6) as f64 / (N - 6) as f64 * PI;
                [t.cos() * cave.w * j, t.sin().powf(0.75) * cave.h * j]
            });
        }
        let holes: Vec<Vec<_>> = cave.iter().map(|cave| rim.iter().rev().map(|[x, y]: &[f64; 2]| [x + cave.s, y + cave.y]).collect()).collect();
        let mut g = Geo::shape(&shape, &holes);
        for (uv, p) in g.uv.iter_mut().zip(&g.pos) {
            *uv = [((p[0] as f64 + half) / (half * 2.0)) as f32, (1.0 + p[1] as f64 / H) as f32];
        }
        g.translate(0.0, 0.0, half);
        g.transform(&turned);
        let tops: Vec<f64> = (0..=steps).map(|i| rise(step(i))).collect();
        let hilly = tops.iter().fold(0f64, |m, h| m.max(h.abs())) >= 0.2;
        let line = if hilly { line_texture(&tops) } else { flat.clone() };
        let m = Material::new("pixel/earth", shaders::EARTH).texture(&(a.side)(f)).texture(&line).param(0, [1.0, hilly as u8 as f32, H as f32, 0.0]);
        scene.mesh(node, earth(&g, m.double_sided()));

        b.m = turned;
        // creux derrière l'ouverture
        if let Some(cave) = cave {
            let rings = [[0.0, 1.0], [0.12, 1.04], [0.4, 1.02], [0.7, 0.86], [0.92, 0.55], [1.0, 0.0]];
            let pt = |i: usize, q: usize| {
                let ([x, y], [dd, k]) = (rim[i % N], rings[q]);
                let cy = if cave.round { cave.h / 2.0 } else { 0.0 };
                DVec3::new(cave.s + x * k, cave.y + cy + (y - cy) * if cave.round { k } else { lerp(1.0, k, 0.8) }, half - dd * cave.d)
            };
            let mut v = vec![];
            for q in 0..rings.len() - 1 {
                for i in 0..N {
                    let (pa, pb, pc, pd) = (pt(i, q), pt(i + 1, q), pt(i + 1, q + 1), pt(i, q + 1));
                    v.extend([pa, pb, pc, pa, pc, pd]);
                }
            }
            b.add(&Geo::triangles(&v), cave.mat, cave.c, o());
        }

        for (cave, [x, y]) in cave.iter().flat_map(|c| rim.iter().map(move |p| (*c, p))) {
            // pierres posées autour
            if (*y < 0.05 && !cave.round) || cave.frame || r.next() < 0.18 {
                continue;
            }
            let rr = 0.13 + r.next() * 0.15;
            b.rock("stone", (a.tone.rim)(f), rr, [cave.s + x * 1.04, cave.y + y + 0.03, half + 0.02], Opts { r: r.turn3(), s: [1.15, 0.9, 0.75], ..o() });
        }
        for _ in 0..a.boulders {
            // à demi enfouies dans la face
            let s = lerp(-half + 0.3, half - 0.3, r.next());
            let y = -0.95 - r.next() * (H - 1.35);
            if in_cave(f, s, y, 0.45) || in_gap(f, s, 1.5) {
                continue;
            }
            let rr = 0.09 + r.next() * r.next() * 0.28;
            b.rock("stone", (a.tone.boulder)(y), rr, [s, y, half - rr * 0.25], Opts { r: r.turn3(), s: [1.2, 0.85, 0.7], ..o() });
        }
        for _ in 0..a.roots {
            let mut s = lerp(-half + 0.4, half - 0.4, r.next());
            let mut y = lift(s) - 0.25;
            if in_gap(f, s, 0.9) {
                continue;
            }
            let mut rad = 0.075 + r.next() * 0.05;
            let n = 2 + (r.next() * 3.0) as usize;
            for k in 0..n {
                let s2 = s + (r.next() - 0.5) * 0.55;
                let y2 = y - 0.25 - r.next() * 0.3;
                if in_cave(f, s2, y2, 0.0) {
                    break;
                }
                b.limb("bark", a.tone.root, [s, y, half + 0.03], [s2, y2, half + if k % 2 == 1 { 0.05 } else { 0.01 }], [rad, rad * 0.68], seg(5));
                s = s2;
                y = y2;
                rad *= 0.68;
            }
        }
        b.m = DMat4::IDENTITY;

        let mut s = -half + 0.1;
        while s < half {
            // gazon qui pend sur le bord ; aucune carte ne dépasse un coin
            let size = 0.5 + r.next() * 0.38;
            let lim = half - size / 2.0 - 0.02;
            let [x, z] = at(s.min(lim).max(-lim));
            s += 0.17;
            if (a.wet)(x, z) {
                continue;
            }
            let id = if r.next() > 0.5 { a.turf[0] } else { a.turf[1] };
            let delay = 0.5 + r.next() * 0.4;
            let along = [out[1], -out[0]];
            sprites.add([x + out[0] * 0.05, height(x, z) + 0.03, z + out[1] * 0.05], id, size, Sprite { hang: 1.0, sway: 0.5, delay: Some(delay), along });
        }
        for i in 0..a.vines {
            let s = lerp(-half + 0.3, half - 0.3, r.next());
            if in_gap(f, s, 0.8) {
                continue;
            }
            let len = 0.5 + r.next() * 1.35;
            let n = DVec3::new(out[0], 0.25, out[1]).normalize();
            let mut k = 0.0;
            while k < len / 0.14 {
                let [x, z] = at(s + (k * 0.6 + i as f64).sin() * 0.13);
                let p = DVec3::new(x + out[0] * 0.08, lift(s) - 0.05 - k * 0.14, z + out[1] * 0.08);
                leaves.add(p, n, Leaf { ramp: a.vine, size: 0.38 - 0.16 * ((k * 0.14) / len), sway: 0.35, delay: 0.9 + k * 0.06, tone: -0.06 });
                k += 1.0;
            }
        }
    }

    // le dessous, arraché du sol : des éclats pendent, plus longs vers le milieu de chaque côté
    let mut u = Rng::new(a.seed + 400);
    let shard = a.tone.shard;
    for _ in 0..120 * k * k {
        let x = (u.next() * 2.0 - 1.0) * (half - 0.12);
        let z = (u.next() * 2.0 - 1.0) * (half - 0.12);
        let edge = half - x.abs().max(z.abs());
        if edge > 1.5 {
            continue;
        }
        let len = 0.22 + u.next() * u.next() * 0.95 * (0.5 + 0.5 * (x.abs().min(z.abs()) / BLOCK * 2.0).cos());
        let rad: f64 = 0.16 + u.next() * 0.26;
        let c = shard[u.index(shard.len())];
        let turn = [PI + (u.next() - 0.5) * 0.3, u.next() * 3.0, (u.next() - 0.5) * 0.3];
        b.add(&Geo::cone(rad.min(edge + 0.1), len, 5), "stone", c, Opts { p: [x, -H - len / 2.0 + 0.03, z], r: turn, ..o() });
    }
    for i in 0..9 * k {
        let s = (u.next() * 2.0 - 1.0) * half * 0.8;
        let k = half - BLOCK * (0.28 - u.next() * 0.2);
        let f = i % 4;
        let rr = 0.06 + u.next() * 0.09;
        let y = -H - 0.42 - u.next() * 0.35;
        let p = [if f % 2 == 1 { if f == 1 { k } else { -k } } else { s }, y, if f % 2 == 1 { s } else if f > 0 { -k } else { k }];
        b.rock("stone", shard[i % shard.len()], rr, p, Opts { r: [u.next() * 3.0, u.next() * 3.0, 0.0], ..o() });
    }
    BlockParts { node, b, r }
}
