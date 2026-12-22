//! Le bloc d'un monde dessiné : couches de terre douces avec une cavité par face, gazon sur le bord,
//! lianes, et la pierre qui pend dessous. Mêmes faces et mêmes cavités que le bloc pixel art.

use super::shapes::{cone, ink, o, Builder, Opts};
use super::Look;
use crate::color::Color;
use crate::geometry::Geo;
use crate::math::{clamp, fbm, lerp, noise, round, sign, smooth, Rng, H, PI, S as USUAL};
pub use crate::pixel::block::{face_turn, Cave};
use crate::scene::{NodeId, Scene};
use glam::{DMat4, DVec3};

/// Arrondi des coins.
const R: f64 = 0.5;

/// Ramène un point du dessus carré sur le coin arrondi.
pub fn inside(x: f64, z: f64, s: f64) -> [f64; 2] {
    let k = s - R;
    let (dx, dz) = (x.abs() - k, z.abs() - k);
    if dx <= 0.0 || dz <= 0.0 {
        return [x, z];
    }
    let m = dx.max(dz) / dx.hypot(dz);
    [sign(x) * (k + dx * m), sign(z) * (k + dz * m)]
}

pub struct Tone<'a> {
    pub rim: &'a dyn Fn(usize, usize) -> &'static str,
    pub boulder: &'a dyn Fn(f64) -> &'static str,
    pub root: &'static str,
    pub shard: &'a [&'static str],
}
pub struct Block<'a> {
    /// Demi-largeur.
    pub size: f64,
    pub height: &'a dyn Fn(f64, f64) -> f64,
    pub caves: &'a [Cave],
    /// Quatre couleurs de terre, de haut en bas.
    pub layers: [&'static str; 4],
    /// Couleur du sol selon x, z et la hauteur. `None` : le monde fait lui-même son sol.
    pub lawn: Option<&'a dyn Fn(f64, f64, f64) -> &'static str>,
    /// Mailles le long d'un côté de la paroi.
    pub fine: usize,
    /// Couleurs de ce qui pend sur le bord ; vide pour un bloc sans herbe.
    pub turf: &'a [&'static str],
    /// Tige, puis feuilles.
    pub vine: &'a [&'static str],
    pub tone: Tone<'a>,
    pub wet: &'a dyn Fn(f64, f64) -> bool,
    pub seed: u32,
    pub boulders: usize,
    pub roots: usize,
    pub vines: usize,
}

/// Bloc commencé : on peut y ajouter des formes avant `finish`.
pub struct BlockParts {
    pub b: Builder,
    pub r: Rng,
}
impl BlockParts {
    pub fn finish(self, look: &Look, scene: &mut Scene, parent: NodeId) -> NodeId {
        self.b.build(look, scene, parent, "bloc", true)
    }
}

pub fn block(a: Block) -> BlockParts {
    let s_ = a.size;
    let height = a.height;
    let mut r = Rng::new(a.seed);
    let mut b = Builder::new();
    let k_: Vec<Color> = a.layers.iter().map(|c| Color::from(*c)).collect();

    if let Some(lawn) = a.lawn {
        let mut g = Geo::plane(s_ * 2.0, s_ * 2.0, 190, 190);
        g.transform(&DMat4::from_rotation_x(-PI / 2.0));
        let mut paint = vec![];
        for p in &mut g.pos {
            let [x, z] = inside(p[0] as f64, p[2] as f64, s_);
            let y = height(x, z);
            *p = [x as f32, y as f32, z as f32];
            paint.push(Color::from(lawn(x, z, y)));
        }
        g.compute_normals();
        b.add(&g, "earth", "#ffffff", Opts { paint: Some(paint), ..ink(0.0) });
    }

    let in_cave = |f: usize, s: f64, y: f64, m: f64| a.caves.iter().any(|c| c.f == f && (s - c.s).abs() < c.w + m && y > c.y - m && y < c.y + c.h + m);
    for f in 0..4 {
        let cave = a.caves.iter().find(|c| c.f == f).expect("il faut une cavité par face");
        let cx = cave.s;
        let cy = cave.y + cave.h * if cave.round { 0.5 } else { 0.4 };
        let at = |s: f64| [[s, s_], [s_, -s], [-s, -s_], [-s_, s]][f];
        let top = |s: f64| {
            let [x, z] = at(s);
            let [x, z] = inside(x, z, s_);
            height(x, z)
        };
        let hole = |s: f64, y: f64| {
            let u = (s - cave.s) / cave.w;
            if cave.round {
                u * u + ((y - cave.y - cave.h / 2.0) / (cave.h / 2.0)).powi(2) < 1.0
            } else {
                u.abs() < 1.0 && y > cave.y && y < cave.y + cave.h * (1.0 - u * u).powf(0.375)
            }
        };
        // la paroi : des couches qui gonflent, comme de la pâte
        let nx = a.fine;
        const NY: usize = 56;
        let edges = [0.0, 0.17, 0.42, 0.7, 1.001];
        let (mut pos, mut col, mut gone) = (vec![], vec![], vec![]);
        for j in 0..=NY {
            for i in 0..=nx {
                let mut s = -s_ + (i as f64 / nx as f64) * s_ * 2.0;
                let mut y = lerp(top(s), -H, j as f64 / NY as f64);
                let out = hole(s, y);
                gone.push(out);
                if out {
                    let (mut lo, mut hi) = (0.0, 1.0);
                    for _ in 0..14 {
                        let m = (lo + hi) / 2.0;
                        if hole(lerp(cx, cx + (s - cx) * 40.0, m), lerp(cy, cy + (y - cy) * 40.0, m)) { lo = m } else { hi = m }
                    }
                    s = cx + (s - cx) * 40.0 * hi;
                    y = cy + (y - cy) * 40.0 * hi;
                }
                let t = top(s);
                let depth = (t - y) / (t + H);
                let d = clamp(depth + (noise(s * 0.8 + f as f64 * 9.0 + 30.0, f as f64 + 5.0) - 0.5) * 0.09 * smooth(0.0, 0.15, depth), 0.0, 1.0);
                let k = edges.iter().position(|e| d < *e).unwrap() - 1;
                let u = (d - edges[k]) / (edges[k + 1] - edges[k]);
                let bulge = (0.05 + k as f64 * 0.022) * (1.0 - (2.0 * u - 1.0).powi(4)).max(0.0).sqrt()
                    + (fbm(s * 1.1 + f as f64 * 13.0 + 50.0, y * 1.5 + 50.0) - 0.5) * 0.3 * smooth(0.0, 0.12, d)
                    - 0.22 * smooth(0.9, 1.0, d)
                    - k as f64 * 0.03;
                let over = (s.abs() - (s_ - R)).max(0.0) / R;
                let w = over * PI / 4.0;
                let q = R + if out { 0.0 } else { bulge };
                let k1 = s_ - R;
                pos.push([(if over > 0.0 { sign(s) * (k1 + q * w.sin()) } else { s }) as f32, y as f32, (k1 + q * w.cos()) as f32]);
                col.push(k_[k].times(0.82 + noise(s * 2.3 + f as f64 * 5.0 + 9.0, y * 5.0 + 40.0) * 0.36));
            }
        }
        let mut index = vec![];
        for j in 0..NY {
            for i in 0..nx {
                let v = j * (nx + 1) + i;
                let c = v + nx + 1;
                for t in [[v, c, v + 1], [v + 1, c, c + 1]] {
                    if !t.iter().all(|v| gone[*v]) {
                        index.extend(t.map(|v| v as u32));
                    }
                }
            }
        }
        b.m = face_turn(f);
        b.add(&indexed(pos, index), "earth", "#ffffff", Opts { paint: Some(col), ..ink(0.9) });

        // le creux derrière l'ouverture
        const N: usize = 40;
        let rings = [[0.0, 1.0], [0.12, 1.03], [0.4, 1.02], [0.7, 0.88], [0.92, 0.55], [1.0, 0.02]];
        let rim: Vec<[f64; 2]> = (0..N)
            .map(|i| {
                if cave.round {
                    let a = i as f64 / N as f64 * PI * 2.0;
                    [a.cos() * cave.w, cave.h / 2.0 + a.sin() * cave.h / 2.0]
                } else if i < 10 {
                    [lerp(-1.0, 1.0, i as f64 / 9.0) * cave.w, 0.0]
                } else {
                    let a = (i - 9) as f64 / (N - 9) as f64 * PI;
                    [a.cos() * cave.w, a.sin().powf(0.75) * cave.h]
                }
            })
            .collect();
        let mut v = vec![];
        for [dd, k] in rings {
            for [x, y] in &rim {
                let c = if cave.round { cave.h / 2.0 } else { 0.0 };
                let w = 1.0 + (noise(x * 2.0 + 20.0, y * 2.0 + dd * 9.0 + 20.0) - 0.5) * 0.14 * if dd > 0.0 { 1.0 } else { 0.0 };
                let yy = cave.y + c + (y - c) * if cave.round { k } else { lerp(1.0, k, 0.8) } * if *y > 0.01 { w } else { 1.0 };
                v.push([(cave.s + x * k * w) as f32, yy as f32, (s_ + 0.03 - dd * cave.d) as f32]);
            }
        }
        let mut index = vec![];
        for q in 0..rings.len() - 1 {
            for i in 0..N {
                let (p, n) = ((q * N + i) as u32, (q * N + (i + 1) % N) as u32);
                let step = N as u32;
                index.extend([p, n, n + step, p, n + step, p + step]);
            }
        }
        b.add(&indexed(v, index), "earth", cave.c, ink(0.0));

        if !cave.frame {
            for (i, [x, y]) in rim.iter().enumerate() {
                if (*y < 0.05 && !cave.round) || r.next() < 0.1 {
                    continue;
                }
                let k = 0.17 + r.next() * 0.13;
                b.rock("stone", (a.tone.rim)(f, i), k, [cave.s + x * 1.05, cave.y + y + 0.03, s_ + 0.06], Opts { r: r.turn3(), s: [1.1, 0.9, 0.8], ..o() });
            }
        }
        for _ in 0..a.boulders {
            let s = lerp(-s_ + 0.5, s_ - 0.5, r.next());
            let y = -0.95 - r.next() * (H - 1.4);
            let k = 0.1 + r.next() * r.next() * 0.26;
            if !in_cave(f, s, y, 0.45) {
                b.rock("stone", (a.tone.boulder)(y), k, [s, y, s_ + 0.02], Opts { r: r.turn3(), s: [1.25, 0.85, 0.7], ..o() });
            }
        }
        for _ in 0..a.roots {
            let mut s = lerp(-s_ + 0.6, s_ - 0.6, r.next());
            let mut y = top(s) - 0.2;
            let mut pts = vec![[s, y, s_ + 0.02]];
            for k in 0..3 {
                s += (r.next() - 0.5) * 0.6;
                y -= 0.28 + r.next() * 0.25;
                if in_cave(f, s, y, 0.05) {
                    break;
                }
                pts.push([s, y, s_ + if k % 2 == 1 { 0.06 } else { 0.12 }]);
            }
            if pts.len() > 2 {
                b.tube("wood", a.tone.root, &pts, [0.075 + r.next() * 0.035, 0.02], o());
            }
        }
        if !a.turf.is_empty() {
            let mut s = -s_ + 0.12;
            while s < s_ - 0.05 {
                let [x, z] = at(s);
                let over = (s.abs() - (s_ - R)).max(0.0) / R;
                let w = over * PI / 4.0;
                let y = top(s);
                let l = 0.1 + r.next().powi(2) * 0.62;
                if !(a.wet)(x, z) {
                    let p = |q: f64, h: f64| [if over > 0.0 { sign(s) * (s_ - R + q * w.sin()) } else { s }, h, s_ - R + q * w.cos()];
                    let c = a.turf[r.index(a.turf.len())];
                    b.limb("leaf", c, p(R - 0.02, y - 0.03), p(R + 0.09, y - 0.1 - l), [0.14, 0.085], ink(0.75));
                }
                s += 0.17 + r.next() * 0.09;
            }
        }
        for i in 0..a.vines {
            let i = i as f64;
            let s = lerp(-s_ + 0.6, s_ - 0.6, r.next());
            let l = 0.8 + r.next() * 1.5;
            let y = top(s);
            let n = (l / 0.17).floor();
            let [x, z] = at(s);
            if (a.wet)(x, z) {
                continue;
            }
            let pts: Vec<[f64; 3]> = (0..=n as usize)
                .map(|k| {
                    let k = k as f64;
                    [s + (k * 0.8 + i).sin() * 0.08, y - k * 0.17, s_ + 0.2 + (k * 1.3 + i).sin() * 0.03]
                })
                .collect();
            b.tube("leaf", a.vine[0], &pts, [0.03, 0.012], o());
            for (k, p) in pts.iter().enumerate().skip(1) {
                let odd = k % 2 == 1;
                let at = [p[0] + if odd { 0.08 } else { -0.08 }, p[1], p[2] + 0.02];
                let turn = [0.0, 0.0, if odd { -0.6 } else { 0.6 }];
                b.ball("leaf", a.vine[1 + k % (a.vine.len() - 1)], 0.085 * (1.1 - k as f64 / n / 2.0), at, Opts { s: [1.2, 0.75, 0.4], r: turn, ..o() });
            }
        }
        b.m = DMat4::IDENTITY;
    }

    // le dessous
    let mut u = Rng::new(a.seed + 400);
    let mut g = Geo::plane(s_ * 2.0 - 0.5, s_ * 2.0 - 0.5, 1, 1);
    g.transform(&DMat4::from_rotation_x(PI / 2.0));
    b.add(&g, "earth", k_[3].times(0.8), Opts { p: DVec3::new(0.0, -H + 0.06, 0.0).into(), ..ink(0.0) });
    for _ in 0..round(130.0 * (s_ / USUAL).powf(1.5)) as usize {
        let x = (u.next() * 2.0 - 1.0) * (s_ - 0.3);
        let z = (u.next() * 2.0 - 1.0) * (s_ - 0.3);
        let edge = s_ - x.abs().max(z.abs());
        if edge > 1.9 {
            continue;
        }
        let l = 0.35 + u.next() * u.next() * 1.2 * (0.5 + 0.5 * (x.abs().min(z.abs()) / s_ * 2.0).cos());
        let w: f64 = 0.24 + u.next() * 0.3;
        let c = a.tone.shard[u.index(a.tone.shard.len())];
        let turn = [PI + (u.next() - 0.5) * 0.3, u.next() * 3.0, (u.next() - 0.5) * 0.3];
        let g = cone(round(w.min(edge + 0.1) * 100.0) / 100.0, round(l * 10.0) / 10.0);
        b.add(&g, "stone", c, Opts { p: [x, -H - l / 2.0 + 0.14, z], r: turn, ..o() });
    }
    BlockParts { b, r }
}
fn indexed(pos: Vec<[f32; 3]>, index: Vec<u32>) -> Geo {
    let n = pos.len();
    let mut g = Geo { pos, nrm: vec![[0.0; 3]; n], uv: vec![[0.0; 2]; n], index };
    g.compute_normals();
    g
}
