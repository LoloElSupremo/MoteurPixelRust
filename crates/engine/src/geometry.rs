//! Formes de base et leurs opérations. Mêmes sommets, mêmes normales, mêmes UV et même ordre
//! que les géométries de Three.js : les textures et les arêtes tombent donc aux mêmes endroits.

use glam::{DMat3, DMat4, DQuat, DVec2, DVec3, EulerRot};
use std::f64::consts::PI;

#[derive(Clone, Debug, Default)]
pub struct Geo {
    pub pos: Vec<[f32; 3]>,
    pub nrm: Vec<[f32; 3]>,
    pub uv: Vec<[f32; 2]>,
    /// Vide : les sommets se suivent trois par trois.
    pub index: Vec<u32>,
}

fn f3(v: DVec3) -> [f32; 3] {
    [v.x as f32, v.y as f32, v.z as f32]
}
pub fn d3(v: [f32; 3]) -> DVec3 {
    DVec3::new(v[0] as f64, v[1] as f64, v[2] as f64)
}
fn unit(v: DVec3) -> DVec3 {
    let l = v.length();
    v / if l == 0.0 { 1.0 } else { l }
}

/// Angles d'Euler XYZ, comme `Object3D.rotation`.
pub fn euler(r: [f64; 3]) -> DQuat {
    DQuat::from_euler(EulerRot::XYZ, r[0], r[1], r[2])
}

/// Rotation la plus courte entre deux directions unitaires.
pub fn between(a: DVec3, b: DVec3) -> DQuat {
    let r = a.dot(b) + 1.0;
    let q = if r < 1e-8 {
        if a.x.abs() > a.z.abs() {
            DQuat::from_xyzw(-a.y, a.x, 0.0, 0.0)
        } else {
            DQuat::from_xyzw(0.0, -a.z, a.y, 0.0)
        }
    } else {
        let c = a.cross(b);
        DQuat::from_xyzw(c.x, c.y, c.z, r)
    };
    q.normalize()
}

/// Matrice des normales : inverse transposée.
pub fn normal_matrix(m: &DMat4) -> DMat3 {
    let n = DMat3::from_mat4(*m);
    if n.determinant() == 0.0 {
        DMat3::ZERO
    } else {
        n.inverse().transpose()
    }
}

impl Geo {
    pub fn count(&self) -> usize {
        self.pos.len()
    }
    /// Triangles isolés à partir d'une simple liste de points ; normales plates.
    pub fn triangles(v: &[DVec3]) -> Geo {
        let mut g = Geo { pos: v.iter().map(|p| f3(*p)).collect(), ..Default::default() };
        g.compute_normals();
        g
    }
    fn push(&mut self, p: DVec3, n: DVec3, uv: [f64; 2]) {
        self.pos.push(f3(p));
        self.nrm.push(f3(n));
        self.uv.push([uv[0] as f32, uv[1] as f32]);
    }

    /// Dédouble les sommets partagés.
    pub fn non_indexed(&self) -> Geo {
        if self.index.is_empty() {
            return self.clone();
        }
        let i = || self.index.iter().map(|i| *i as usize);
        Geo {
            pos: i().map(|i| self.pos[i]).collect(),
            nrm: i().filter_map(|i| self.nrm.get(i).copied()).collect(),
            uv: i().filter_map(|i| self.uv.get(i).copied()).collect(),
            index: vec![],
        }
    }

    pub fn transform(&mut self, m: &DMat4) {
        let n = normal_matrix(m);
        for p in &mut self.pos {
            *p = f3(m.transform_point3(d3(*p)));
        }
        for v in &mut self.nrm {
            *v = f3(unit(n * d3(*v)));
        }
    }
    pub fn translate(&mut self, x: f64, y: f64, z: f64) {
        self.transform(&DMat4::from_translation(DVec3::new(x, y, z)));
    }

    pub fn compute_normals(&mut self) {
        let mut n = vec![[0f32; 3]; self.pos.len()];
        let add = |n: &mut [[f32; 3]], i: usize, v: DVec3| n[i] = f3(d3(n[i]) + v);
        if self.index.is_empty() {
            for t in 0..self.pos.len() / 3 {
                let [a, b, c] = [0, 1, 2].map(|k| d3(self.pos[t * 3 + k]));
                let v = (c - b).cross(a - b);
                for k in 0..3 {
                    n[t * 3 + k] = f3(v);
                }
            }
        } else {
            for t in self.index.chunks_exact(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|k| d3(self.pos[k as usize]));
                let v = (c - b).cross(a - b);
                for k in t {
                    add(&mut n, *k as usize, v);
                }
            }
        }
        self.nrm = n.into_iter().map(|v| f3(unit(d3(v)))).collect();
    }

    // ------------------------------------------------------------------ formes

    pub fn cuboid(w: f64, h: f64, d: f64) -> Geo {
        Self::cuboid_grid(w, h, d, 1)
    }
    /// Boîte dont chaque face est divisée en `n` × `n`.
    pub fn cuboid_grid(w: f64, h: f64, d: f64, n: usize) -> Geo {
        let mut g = Geo::default();
        // axes u, v, w ; sens de u et de v ; dimensions
        let faces = [
            (2, 1, 0, -1.0, -1.0, d, h, w),
            (2, 1, 0, 1.0, -1.0, d, h, -w),
            (0, 2, 1, 1.0, 1.0, w, d, h),
            (0, 2, 1, 1.0, -1.0, w, d, -h),
            (0, 1, 2, 1.0, -1.0, w, h, d),
            (0, 1, 2, -1.0, -1.0, w, h, -d),
        ];
        let cut = n as f64;
        for (u, v, ax, ud, vd, w, h, d) in faces {
            let base = g.pos.len() as u32;
            for iy in 0..=n {
                for ix in 0..=n {
                    let (mut p, mut m) = ([0.0; 3], [0.0; 3]);
                    p[u] = (ix as f64 * (w / cut) - w / 2.0) * ud;
                    p[v] = (iy as f64 * (h / cut) - h / 2.0) * vd;
                    p[ax] = d / 2.0;
                    m[ax] = if d > 0.0 { 1.0 } else { -1.0 };
                    g.push(p.into(), m.into(), [ix as f64 / cut, 1.0 - iy as f64 / cut]);
                }
            }
            let row = n as u32 + 1;
            for iy in 0..n as u32 {
                for ix in 0..n as u32 {
                    let (a, b) = (base + ix + row * iy, base + ix + row * (iy + 1));
                    g.index.extend([a, b, a + 1, b, b + 1, a + 1]);
                }
            }
        }
        g
    }
    /// Contour plein étiré de z = 0 à z = `depth`, arêtes vives.
    pub fn extrude(outline: &[[f64; 2]], depth: f64) -> Geo {
        // même ordre de découpe que three.js : l'encre dépend du nombre de triangles à chaque coin
        let back: Vec<[f64; 2]> = outline.iter().rev().copied().collect();
        let mut index: Vec<u32> = vec![];
        earcut::Earcut::new().earcut(back.iter().copied(), &[], &mut index);
        let at = |i: u32| DVec3::new(back[i as usize][0], back[i as usize][1], 0.0);
        let mut v = vec![];
        for t in index.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(at);
            let up = DVec3::new(0.0, 0.0, depth);
            let (a, c) = if (b - a).cross(c - a).z < 0.0 { (c, a) } else { (a, c) };
            v.extend([c, b, a, a + up, b + up, c + up]);
        }
        let n = outline.len();
        for i in 0..n {
            let [a, b] = [outline[i], outline[(i + 1) % n]].map(|p| DVec3::new(p[0], p[1], 0.0));
            let up = DVec3::new(0.0, 0.0, depth);
            v.extend([a, b, a + up, b, b + up, a + up]);
        }
        Geo::triangles(&v)
    }

    pub fn cylinder(top: f64, bottom: f64, h: f64, seg: usize) -> Geo {
        Self::cylinder_with(top, bottom, h, seg, 1, false, 0.0, PI * 2.0)
    }
    pub fn cone(r: f64, h: f64, seg: usize) -> Geo {
        Self::cylinder(0.0, r, h, seg)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn cylinder_with(top: f64, bottom: f64, h: f64, seg: usize, rows: usize, open: bool, from: f64, arc: f64) -> Geo {
        let mut g = Geo::default();
        let slope = (bottom - top) / h;
        for y in 0..=rows {
            let v = y as f64 / rows as f64;
            let r = v * (bottom - top) + top;
            for x in 0..=seg {
                let u = x as f64 / seg as f64;
                let (s, c) = (u * arc + from).sin_cos();
                g.push(DVec3::new(r * s, -v * h + h / 2.0, r * c), unit(DVec3::new(s, slope, c)), [u, 1.0 - v]);
            }
        }
        let at = |y: usize, x: usize| (y * (seg + 1) + x) as u32;
        for x in 0..seg {
            for y in 0..rows {
                let (a, b, c, d) = (at(y, x), at(y + 1, x), at(y + 1, x + 1), at(y, x + 1));
                if top > 0.0 || y != 0 {
                    g.index.extend([a, b, d]);
                }
                if bottom > 0.0 || y != rows - 1 {
                    g.index.extend([b, c, d]);
                }
            }
        }
        for (r, sign) in [(top, 1.0), (bottom, -1.0)] {
            if open || r <= 0.0 {
                continue;
            }
            let start = g.pos.len() as u32;
            let n = DVec3::new(0.0, sign, 0.0);
            for _ in 0..seg {
                g.push(DVec3::new(0.0, h / 2.0 * sign, 0.0), n, [0.5, 0.5]);
            }
            let ring = g.pos.len() as u32;
            for x in 0..=seg {
                let (s, c) = (x as f64 / seg as f64 * arc + from).sin_cos();
                g.push(DVec3::new(r * s, h / 2.0 * sign, r * c), n, [c * 0.5 + 0.5, s * 0.5 * sign + 0.5]);
            }
            for x in 0..seg as u32 {
                let (c, i) = (start + x, ring + x);
                g.index.extend(if sign > 0.0 { [i, i + 1, c] } else { [i + 1, i, c] });
            }
        }
        g
    }

    pub fn sphere(r: f64, w: usize, h: usize) -> Geo {
        Self::sphere_with(r, w, h, 0.0, PI * 2.0, 0.0, PI)
    }
    pub fn sphere_with(r: f64, w: usize, h: usize, phi0: f64, phi: f64, theta0: f64, theta: f64) -> Geo {
        let (mut g, end) = (Geo::default(), (theta0 + theta).min(PI));
        for iy in 0..=h {
            let v = iy as f64 / h as f64;
            let y = r * (theta0 + v * theta).cos();
            let ring = (r * r - y * y).sqrt();
            let shift = if iy == 0 && theta0 == 0.0 {
                0.5 / w as f64
            } else if iy == h && end == PI {
                -0.5 / w as f64
            } else {
                0.0
            };
            for ix in 0..=w {
                let u = ix as f64 / w as f64;
                let (s, c) = (phi0 + u * phi).sin_cos();
                let p = DVec3::new(-ring * c, y, ring * s);
                g.push(p, unit(p), [u + shift, 1.0 - v]);
            }
        }
        let at = |y: usize, x: usize| (y * (w + 1) + x) as u32;
        for iy in 0..h {
            for ix in 0..w {
                let (a, b, c, d) = (at(iy, ix + 1), at(iy, ix), at(iy + 1, ix), at(iy + 1, ix + 1));
                if iy != 0 || theta0 > 0.0 {
                    g.index.extend([a, b, d]);
                }
                if iy != h - 1 || end < PI {
                    g.index.extend([b, c, d]);
                }
            }
        }
        g
    }

    pub fn torus(radius: f64, tube: f64, radial: usize, tubular: usize, arc: f64) -> Geo {
        let mut g = Geo::default();
        for j in 0..=radial {
            let (sv, cv) = (j as f64 / radial as f64 * PI * 2.0).sin_cos();
            for i in 0..=tubular {
                let (su, cu) = (i as f64 / tubular as f64 * arc).sin_cos();
                let p = DVec3::new((radius + tube * cv) * cu, (radius + tube * cv) * su, tube * sv);
                g.push(p, unit(p - DVec3::new(radius * cu, radius * su, 0.0)), [i as f64 / tubular as f64, j as f64 / radial as f64]);
            }
        }
        let w = tubular as u32 + 1;
        for j in 1..=radial as u32 {
            for i in 1..=tubular as u32 {
                let (a, b, c, d) = (w * j + i - 1, w * (j - 1) + i - 1, w * (j - 1) + i, w * j + i);
                g.index.extend([a, b, d, b, c, d]);
            }
        }
        g
    }

    pub fn circle(r: f64, seg: usize) -> Geo {
        let mut g = Geo::default();
        g.push(DVec3::ZERO, DVec3::Z, [0.5, 0.5]);
        for s in 0..=seg {
            let (sn, c) = (s as f64 / seg as f64 * PI * 2.0).sin_cos();
            g.push(DVec3::new(r * c, r * sn, 0.0), DVec3::Z, [(c + 1.0) / 2.0, (sn + 1.0) / 2.0]);
        }
        for i in 1..=seg as u32 {
            g.index.extend([i, i + 1, 0]);
        }
        g
    }

    /// Plan dans XY, tourné vers +z.
    pub fn plane(w: f64, h: f64, gx: usize, gy: usize) -> Geo {
        let mut g = Geo::default();
        let (sx, sy) = (w / gx as f64, h / gy as f64);
        for iy in 0..=gy {
            let y = iy as f64 * sy - h / 2.0;
            for ix in 0..=gx {
                g.push(DVec3::new(ix as f64 * sx - w / 2.0, -y, 0.0), DVec3::Z, [ix as f64 / gx as f64, 1.0 - iy as f64 / gy as f64]);
            }
        }
        let w = gx as u32 + 1;
        for iy in 0..gy as u32 {
            for ix in 0..gx as u32 {
                let (a, b, c, d) = (ix + w * iy, ix + w * (iy + 1), ix + 1 + w * (iy + 1), ix + 1 + w * iy);
                g.index.extend([a, b, d, b, c, d]);
            }
        }
        g
    }

    pub fn lathe(points: &[[f64; 2]], seg: usize) -> Geo {
        Self::lathe_with(points, seg, 0.0, PI * 2.0)
    }
    pub fn lathe_with(points: &[[f64; 2]], seg: usize, from: f64, arc: f64) -> Geo {
        let last = points.len() - 1;
        let mut normals = vec![];
        let mut prev = DVec2::ZERO;
        for j in 0..=last {
            if j == last {
                normals.push(prev.normalize_or_zero());
                break;
            }
            let (dx, dy) = (points[j + 1][0] - points[j][0], points[j + 1][1] - points[j][1]);
            let n = DVec2::new(dy, -dx);
            normals.push(if j == 0 { n } else { n + prev }.normalize_or_zero());
            prev = n;
        }
        let mut g = Geo::default();
        for i in 0..=seg {
            let (s, c) = (from + i as f64 * (1.0 / seg as f64) * arc).sin_cos();
            for (j, p) in points.iter().enumerate() {
                g.push(
                    DVec3::new(p[0] * s, p[1], p[0] * c),
                    DVec3::new(normals[j].x * s, normals[j].y, normals[j].x * c),
                    [i as f64 / seg as f64, j as f64 / last as f64],
                );
            }
        }
        let n = points.len() as u32;
        for i in 0..seg as u32 {
            for j in 0..last as u32 {
                let a = j + i * n;
                let (b, c, d) = (a + n, a + n + 1, a + 1);
                g.index.extend([a, b, d, c, d, b]);
            }
        }
        g
    }

    pub fn icosahedron(r: f64, detail: usize) -> Geo {
        let t = (1.0 + 5f64.sqrt()) / 2.0;
        let v = [
            [-1.0, t, 0.0], [1.0, t, 0.0], [-1.0, -t, 0.0], [1.0, -t, 0.0], [0.0, -1.0, t], [0.0, 1.0, t],
            [0.0, -1.0, -t], [0.0, 1.0, -t], [t, 0.0, -1.0], [t, 0.0, 1.0], [-t, 0.0, -1.0], [-t, 0.0, 1.0],
        ];
        let i = [
            0, 11, 5, 0, 5, 1, 0, 1, 7, 0, 7, 10, 0, 10, 11, 1, 5, 9, 5, 11, 4, 11, 10, 2, 10, 7, 6, 7, 1, 8, 3, 9, 4, 3, 4, 2, 3, 2, 6, 3, 6, 8, 3, 8,
            9, 4, 9, 5, 2, 4, 11, 6, 2, 10, 8, 6, 7, 9, 8, 1,
        ];
        Self::polyhedron(&v, &i, r, detail)
    }
    pub fn dodecahedron(r: f64) -> Geo {
        let t = (1.0 + 5f64.sqrt()) / 2.0;
        let u = 1.0 / t;
        let v = [
            [-1.0, -1.0, -1.0], [-1.0, -1.0, 1.0], [-1.0, 1.0, -1.0], [-1.0, 1.0, 1.0], [1.0, -1.0, -1.0], [1.0, -1.0, 1.0], [1.0, 1.0, -1.0], [1.0, 1.0, 1.0],
            [0.0, -u, -t], [0.0, -u, t], [0.0, u, -t], [0.0, u, t], [-u, -t, 0.0], [-u, t, 0.0], [u, -t, 0.0], [u, t, 0.0],
            [-t, 0.0, -u], [t, 0.0, -u], [-t, 0.0, u], [t, 0.0, u],
        ];
        let i = [
            3, 11, 7, 3, 7, 15, 3, 15, 13, 7, 19, 17, 7, 17, 6, 7, 6, 15, 17, 4, 8, 17, 8, 10, 17, 10, 6, 8, 0, 16, 8, 16, 2, 8, 2, 10, 0, 12, 1, 0, 1, 18, 0,
            18, 16, 6, 10, 2, 6, 2, 13, 6, 13, 15, 2, 16, 18, 2, 18, 3, 2, 3, 13, 18, 1, 9, 18, 9, 11, 18, 11, 3, 4, 14, 12, 4, 12, 0, 4, 0, 8, 11, 9, 5, 11,
            5, 19, 11, 19, 7, 19, 5, 14, 19, 14, 4, 19, 4, 17, 1, 12, 14, 1, 14, 5, 1, 5, 9,
        ];
        Self::polyhedron(&v, &i, r, 0)
    }

    fn polyhedron(v: &[[f64; 3]], index: &[usize], radius: f64, detail: usize) -> Geo {
        let cols = detail + 1;
        let mut out: Vec<DVec3> = vec![];
        for f in index.chunks_exact(3) {
            let [a, b, c] = [f[0], f[1], f[2]].map(|i| DVec3::from(v[i]));
            let mix = |p: DVec3, q: DVec3, t: f64| p + (q - p) * t;
            let grid: Vec<Vec<DVec3>> = (0..=cols)
                .map(|i| {
                    let t = i as f64 / cols as f64;
                    let (aj, bj, rows) = (mix(a, c, t), mix(b, c, t), cols - i);
                    (0..=rows).map(|j| if j == 0 && i == cols { aj } else { mix(aj, bj, j as f64 / rows as f64) }).collect()
                })
                .collect();
            for i in 0..cols {
                for j in 0..2 * (cols - i) - 1 {
                    let k = j / 2;
                    if j % 2 == 0 {
                        out.extend([grid[i][k + 1], grid[i + 1][k], grid[i][k]]);
                    } else {
                        out.extend([grid[i][k + 1], grid[i + 1][k + 1], grid[i + 1][k]]);
                    }
                }
            }
        }
        for p in &mut out {
            *p = unit(*p) * radius;
        }
        let mut g = Geo { pos: out.iter().map(|p| f3(*p)).collect(), uv: vec![[0.0; 2]; out.len()], ..Default::default() };
        if detail == 0 {
            g.compute_normals();
        } else {
            g.nrm = g.pos.iter().map(|p| f3(unit(d3(*p)))).collect();
        }
        g
    }

    /// Surface plane d'un contour, percée d'un trou éventuel (algorithme earcut).
    pub fn shape(outline: &[[f64; 2]], holes: &[Vec<[f64; 2]>]) -> Geo {
        let area = |c: &[[f64; 2]]| {
            let n = c.len();
            (0..n).map(|q| { let p = (q + n - 1) % n; c[p][0] * c[q][1] - c[q][0] * c[p][1] }).sum::<f64>() * 0.5
        };
        let mut outer = outline.to_vec();
        if outer.len() > 1 && outer[0] == outer[outer.len() - 1] {
            outer.pop();
        }
        if area(&outer) < 0.0 {
            outer.reverse();
        }
        let mut starts = vec![];
        for h in holes {
            let mut h = h.clone();
            if h.len() > 1 && h[0] == h[h.len() - 1] {
                h.pop();
            }
            if area(&h) > 0.0 {
                h.reverse();
            }
            starts.push(outer.len() as u32);
            outer.extend(h);
        }
        let mut index: Vec<u32> = vec![];
        earcut::Earcut::new().earcut(outer.iter().copied(), &starts, &mut index);
        Geo {
            pos: outer.iter().map(|p| [p[0] as f32, p[1] as f32, 0.0]).collect(),
            nrm: vec![[0.0, 0.0, 1.0]; outer.len()],
            uv: outer.iter().map(|p| [p[0] as f32, p[1] as f32]).collect(),
            index,
        }
    }

    /// Tuyau le long d'une courbe. `radius(u)` donne le rayon, `u` de 0 à 1.
    pub fn tube(path: &CatmullRom, tubular: usize, radius: f64, radial: usize) -> Geo {
        let closed = path.closed;
        let frames = path.frames(tubular);
        let mut g = Geo::default();
        for i in 0..=tubular {
            let k = if closed && i == tubular { 0 } else { i };
            let p = path.at(k as f64 / tubular as f64);
            let (n, b) = frames[k];
            for j in 0..=radial {
                let (s, c) = (j as f64 / radial as f64 * PI * 2.0).sin_cos();
                let d = unit(n * -c + b * s);
                g.push(p + d * radius, d, [i as f64 / tubular as f64, j as f64 / radial as f64]);
            }
        }
        let w = radial as u32 + 1;
        for j in 1..=tubular as u32 {
            for i in 1..=radial as u32 {
                let (a, b, c, d) = (w * (j - 1) + i - 1, w * j + i - 1, w * j + i, w * (j - 1) + i);
                g.index.extend([a, b, d, b, c, d]);
            }
        }
        g
    }
}

/// Courbe de Catmull-Rom centripète passant par tous ses points.
pub struct CatmullRom {
    pub points: Vec<DVec3>,
    pub closed: bool,
    /// Variante « catmullrom » à tension fixe au lieu de la centripète.
    pub tension: Option<f64>,
    lengths: Vec<f64>,
}

impl CatmullRom {
    pub fn new(points: Vec<DVec3>, closed: bool) -> Self {
        Self::with_tension(points, closed, None)
    }
    pub fn with_tension(points: Vec<DVec3>, closed: bool, tension: Option<f64>) -> Self {
        let mut c = Self { points, closed, tension, lengths: vec![] };
        let mut last = c.point(0.0);
        let mut sum = 0.0;
        let mut lengths = vec![0.0];
        for p in 1..=200 {
            let q = c.point(p as f64 / 200.0);
            sum += q.distance(last);
            lengths.push(sum);
            last = q;
        }
        c.lengths = lengths;
        c
    }
    pub fn length(&self) -> f64 {
        *self.lengths.last().unwrap()
    }
    pub fn point(&self, t: f64) -> DVec3 {
        let pts = &self.points;
        let l = pts.len() as i64;
        let p = (l - if self.closed { 0 } else { 1 }) as f64 * t;
        let mut i = p.floor() as i64;
        let mut w = p - i as f64;
        if self.closed {
            if i <= 0 {
                i += (i.abs() / l + 1) * l;
            }
        } else if w == 0.0 && i == l - 1 {
            i = l - 2;
            w = 1.0;
        }
        let at = |k: i64| pts[(k % l) as usize];
        let p0 = if self.closed || i > 0 { at(i - 1) } else { pts[0] - pts[1] + pts[0] };
        let (p1, p2) = (at(i), at(i + 1));
        let p3 = if self.closed || i + 2 < l { at(i + 2) } else { pts[l as usize - 1] - pts[l as usize - 2] + pts[l as usize - 1] };
        let (t1, t2) = if let Some(k) = self.tension {
            ((p2 - p0) * k, (p3 - p1) * k)
        } else {
            let d = |a: DVec3, b: DVec3| a.distance_squared(b).powf(0.25);
            let (mut d0, mut d1, mut d2) = (d(p0, p1), d(p1, p2), d(p2, p3));
            if d1 < 1e-4 {
                d1 = 1.0;
            }
            if d0 < 1e-4 {
                d0 = d1;
            }
            if d2 < 1e-4 {
                d2 = d1;
            }
            (
                ((p1 - p0) / d0 - (p2 - p0) / (d0 + d1) + (p2 - p1) / d1) * d1,
                ((p2 - p1) / d1 - (p3 - p1) / (d1 + d2) + (p3 - p2) / d2) * d1,
            )
        };
        p1 + t1 * w + (p1 * -3.0 + p2 * 3.0 - t1 * 2.0 - t2) * (w * w) + (p1 * 2.0 - p2 * 2.0 + t1 + t2) * (w * w * w)
    }
    fn map(&self, u: f64) -> f64 {
        let l = &self.lengths;
        let target = u * l[l.len() - 1];
        let (mut lo, mut hi) = (0i64, l.len() as i64 - 1);
        while lo <= hi {
            let i = (lo + hi) / 2;
            let c = l[i as usize] - target;
            if c < 0.0 {
                lo = i + 1;
            } else if c > 0.0 {
                hi = i - 1;
            } else {
                hi = i;
                break;
            }
        }
        let i = hi.max(0) as usize;
        if l[i] == target || i + 1 >= l.len() {
            return i as f64 / (l.len() - 1) as f64;
        }
        (i as f64 + (target - l[i]) / (l[i + 1] - l[i])) / (l.len() - 1) as f64
    }
    /// Point à la fraction `u` de la longueur.
    pub fn at(&self, u: f64) -> DVec3 {
        self.point(self.map(u))
    }
    pub fn tangent_at(&self, u: f64) -> DVec3 {
        let t = self.map(u);
        unit(self.point((t + 0.0001).min(1.0)) - self.point((t - 0.0001).max(0.0)))
    }
    /// Repères (normale, binormale) qui tournent le moins possible.
    fn frames(&self, seg: usize) -> Vec<(DVec3, DVec3)> {
        let tan: Vec<DVec3> = (0..=seg).map(|i| self.tangent_at(i as f64 / seg as f64)).collect();
        let a = tan[0].abs();
        let (mut min, mut n) = (f64::MAX, DVec3::ZERO);
        if a.x <= min {
            min = a.x;
            n = DVec3::X;
        }
        if a.y <= min {
            min = a.y;
            n = DVec3::Y;
        }
        if a.z <= min {
            n = DVec3::Z;
        }
        let v = unit(tan[0].cross(n));
        let mut nrm = vec![tan[0].cross(v)];
        for i in 1..=seg {
            let mut n = nrm[i - 1];
            let v = tan[i - 1].cross(tan[i]);
            if v.length() > f64::EPSILON {
                n = DQuat::from_axis_angle(unit(v), tan[i - 1].dot(tan[i]).clamp(-1.0, 1.0).acos()) * n;
            }
            nrm.push(n);
        }
        if self.closed {
            let mut th = nrm[0].dot(nrm[seg]).clamp(-1.0, 1.0).acos() / seg as f64;
            if tan[0].dot(nrm[0].cross(nrm[seg])) > 0.0 {
                th = -th;
            }
            for i in 1..=seg {
                nrm[i] = DQuat::from_axis_angle(tan[i], th * i as f64) * nrm[i];
            }
        }
        nrm.into_iter().zip(tan).map(|(n, t)| (n, t.cross(n))).collect()
    }
}

/// Courbe plane de Catmull-Rom uniforme : `n + 1` points régulièrement espacés en paramètre.
pub fn spline(points: &[[f64; 2]], n: usize) -> Vec<[f64; 2]> {
    let last = points.len() - 1;
    (0..=n)
        .map(|k| {
            let p = last as f64 * (k as f64 / n as f64);
            let i = p.floor() as usize;
            let t = p - i as f64;
            let q = [points[i.saturating_sub(1)], points[i], points[(i + 1).min(last)], points[(i + 2).min(last)]];
            [0, 1].map(|c| {
                let (p0, p1, p2, p3) = (q[0][c], q[1][c], q[2][c], q[3][c]);
                let (v0, v1) = ((p2 - p0) * 0.5, (p3 - p1) * 0.5);
                (2.0 * p1 - 2.0 * p2 + v0 + v1) * (t * t * t) + (-3.0 * p1 + 3.0 * p2 - 2.0 * v0 - v1) * (t * t) + v0 * t + p1
            })
        })
        .collect()
}
