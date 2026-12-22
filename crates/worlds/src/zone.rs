//! Ce que partagent les grandes zones : une grille de mesures, les chemins et celui qu'on dirige.

use pixel_engine::glam::DVec3;
use pixel_engine::math::{clamp, clamp01, lerp, smooth, PI};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Demi-largeur d'une zone.
pub const R: f64 = 28.0;

/// Une valeur relevée partout sur une grille, lue entre les points : distances et relief ne se calculent qu'une fois.
pub struct Field(Vec<f32>);
/// Pas de la grille ; c'est aussi celui du maillage du sol.
pub const CELL: f64 = 0.2;
const N: usize = 281;
impl Field {
    pub fn new(f: impl Fn(f64, f64) -> f64) -> Self {
        let p = |i: usize| i as f64 * CELL - R;
        Self((0..N * N).map(|i| f(p(i % N), p(i / N)) as f32).collect())
    }
    /// Valeur en un point.
    pub fn at(&self, x: f64, z: f64) -> f64 {
        let on = |v: f64| clamp((v + R) / CELL, 0.0, (N - 1) as f64 - 1e-6);
        let (u, v) = (on(x), on(z));
        let (i, j) = (u as usize, v as usize);
        let (fu, fv) = (u - i as f64, v - j as f64);
        let q = |i: usize, j: usize| self.0[j * N + i] as f64;
        // mêmes deux triangles que le maillage du sol
        if fu + fv < 1.0 {
            q(i, j) + (q(i + 1, j) - q(i, j)) * fu + (q(i, j + 1) - q(i, j)) * fv
        } else {
            q(i + 1, j + 1) + (q(i, j + 1) - q(i + 1, j + 1)) * (1.0 - fu) + (q(i + 1, j) - q(i + 1, j + 1)) * (1.0 - fv)
        }
    }
    /// Ajoute une valeur autour d'un point, de plein effet au milieu à rien à `r`.
    pub fn splat(&mut self, x: f64, z: f64, r: f64, k: f64) {
        let on = |v: f64| (clamp((v + R) / CELL, 0.0, (N - 1) as f64)) as usize;
        for j in on(z - r)..=on(z + r) {
            for i in on(x - r)..=on(x + r) {
                let d = (i as f64 * CELL - R - x).hypot(j as f64 * CELL - R - z);
                self.0[j * N + i] += (k * smooth(r, r * 0.3, d)) as f32;
            }
        }
    }
}

/// Distance à une ligne brisée.
pub fn line_d(line: &[[f64; 2]], x: f64, z: f64) -> f64 {
    let mut best = f64::INFINITY;
    for w in line.windows(2) {
        let ([ax, az], [bx, bz]) = (w[0], w[1]);
        let (dx, dz) = (bx - ax, bz - az);
        let t = clamp01(((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz));
        best = best.min((x - ax - dx * t).hypot(z - az - dz * t));
    }
    best
}

// ------------------------------------------------------------------ marche

/// Côté d'une case.
const STEP: f64 = 0.25;
const SIDE: i32 = (R * 2.0 / STEP) as i32;
/// Place que prend un marcheur.
const BODY: f64 = 0.26;

/// Ce qu'on ne traverse pas.
#[derive(Clone, Copy)]
pub enum Block {
    Round([f64; 2], f64),
    /// Milieu et demi-côtés.
    Square([f64; 2], [f64; 2]),
}

/// Le relief d'une zone, tel que le voit un marcheur.
#[derive(Clone, Copy)]
pub struct Land {
    /// Hauteur sous les pieds.
    pub floor: fn(f64, f64) -> f64,
    /// Vrai là où l'on tient debout.
    pub firm: fn(f64, f64) -> bool,
    /// Vrai sur un passage aménagé, que rien ne bouche.
    pub deck: fn(f64, f64) -> bool,
    /// Hauteurs extrêmes du sol, et surface de l'eau.
    pub top: f64,
    pub low: f64,
    pub water: f64,
}
pub struct Ground {
    land: Land,
    free: Vec<bool>,
}
type Cell = (i32, i32);

fn cell([x, z]: [f64; 2]) -> Cell {
    (((x + R) / STEP).floor() as i32, ((z + R) / STEP).floor() as i32)
}
fn middle((i, j): Cell) -> [f64; 2] {
    [(i as f64 + 0.5) * STEP - R, (j as f64 + 0.5) * STEP - R]
}

impl Ground {
    pub fn new(land: Land, blocks: &[Block]) -> Self {
        let mut free: Vec<bool> = (0..SIDE * SIDE)
            .map(|i| {
                let [x, z] = middle((i % SIDE, i / SIDE));
                R - x.abs().max(z.abs()) > 0.7 && ((land.deck)(x, z) || (land.firm)(x, z))
            })
            .collect();
        for b in blocks {
            let ([x, z], [w, d]) = match *b {
                Block::Round(c, r) => (c, [r; 2]),
                Block::Square(c, s) => (c, s),
            };
            let (a, e) = (cell([x - w - BODY, z - d - BODY]), cell([x + w + BODY, z + d + BODY]));
            for j in a.1.max(0)..=e.1.min(SIDE - 1) {
                for i in a.0.max(0)..=e.0.min(SIDE - 1) {
                    let [px, pz] = middle((i, j));
                    let hit = match *b {
                        Block::Round(_, r) => (px - x).hypot(pz - z) < r + BODY,
                        Block::Square(..) => ((px - x).abs() - w).max((pz - z).abs() - d) < BODY,
                    };
                    if hit && !(land.deck)(px, pz) {
                        free[(j * SIDE + i) as usize] = false;
                    }
                }
            }
        }
        Self { land, free }
    }
    fn open(&self, (i, j): Cell) -> bool {
        (0..SIDE).contains(&i) && (0..SIDE).contains(&j) && self.free[(j * SIDE + i) as usize]
    }
    pub fn free(&self, x: f64, z: f64) -> bool {
        self.open(cell([x, z]))
    }
    /// Case libre la plus proche.
    fn near(&self, c: Cell) -> Option<Cell> {
        (0..40i32).find_map(|r| {
            let ring = (-r..=r).flat_map(|k| [(k, -r), (k, r), (-r, k), (r, k)]);
            ring.map(|(a, b)| (c.0 + a, c.1 + b)).filter(|c| self.open(*c)).min_by_key(|(i, j)| (i - c.0).pow(2) + (j - c.1).pow(2))
        })
    }
    /// Vrai si la ligne droite est libre.
    pub fn clear(&self, a: [f64; 2], b: [f64; 2]) -> bool {
        let n = ((b[0] - a[0]).hypot(b[1] - a[1]) / (STEP * 0.4)).ceil().max(1.0);
        (0..=n as usize).all(|i| {
            let t = i as f64 / n;
            self.free(lerp(a[0], b[0], t), lerp(a[1], b[1], t))
        })
    }
    /// Étapes pour aller de `from` à `to`, ou au plus près si rien n'y mène (A*).
    pub fn path(&self, from: [f64; 2], to: [f64; 2]) -> Option<Vec<[f64; 2]>> {
        let start = self.near(cell(from))?;
        let to = if self.free(to[0], to[1]) { to } else { middle(self.near(cell(to))?) };
        let (mut to, mut goal) = (to, cell(to));
        let at = |(i, j): Cell| (j * SIDE + i) as usize;
        let guess = |(i, j): Cell| {
            let (a, b) = ((i - goal.0).abs(), (j - goal.1).abs());
            10 * a.max(b) + 4 * a.min(b)
        };
        let mut cost = vec![i32::MAX; self.free.len()];
        let mut back = vec![start; self.free.len()];
        let mut heap = BinaryHeap::from([Reverse((guess(start), 0, start))]);
        cost[at(start)] = 0;
        while let Some(Reverse((_, c, p))) = heap.pop() {
            if p == goal {
                break;
            }
            if c > cost[at(p)] {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let q = (p.0 + dx, p.1 + dy);
                // en diagonale, on ne coupe pas les coins
                if !self.open(q) || !self.open((p.0 + dx, p.1)) || !self.open((p.0, p.1 + dy)) {
                    continue;
                }
                let next = c + if dx != 0 && dy != 0 { 14 } else { 10 };
                if next < cost[at(q)] {
                    cost[at(q)] = next;
                    back[at(q)] = p;
                    heap.push(Reverse((next + guess(q), next, q)));
                }
            }
        }
        if cost[at(goal)] == i32::MAX {
            // un recoin fermé : on s'en approche autant qu'on peut
            let seen = (0..SIDE).flat_map(|j| (0..SIDE).map(move |i| (i, j))).filter(|&c| cost[at(c)] < i32::MAX);
            goal = seen.min_by_key(|(i, j)| (i - goal.0).pow(2) + (j - goal.1).pow(2))?;
            to = middle(goal);
        }
        let mut steps = vec![to];
        let mut p = goal;
        while p != start {
            p = back[at(p)];
            steps.push(middle(p));
        }
        steps.reverse();
        // on tend le fil : chaque étape est la plus lointaine visible de la précédente
        let mut out = vec![];
        let (mut here, mut i) = (if self.free(from[0], from[1]) { from } else { middle(start) }, 0);
        while i < steps.len() {
            let far = (i..steps.len()).rev().find(|&k| self.clear(here, steps[k])).unwrap_or(i);
            here = steps[far];
            out.push(here);
            i = far + 1;
        }
        Some(out)
    }
    pub fn floor(&self, x: f64, z: f64) -> f64 {
        (self.land.floor)(x, z)
    }
    /// Point du sol que touche un rayon venu d'en haut.
    pub fn hit(&self, origin: DVec3, dir: DVec3) -> Option<[f64; 2]> {
        if dir.y > -0.05 {
            return None;
        }
        let at = |y: f64| origin + dir * ((y - origin.y) / dir.y);
        let (top, low) = (at(self.land.top), at(self.land.low));
        let n = (top.distance(low) / 0.06).ceil();
        (0..=n as usize)
            .map(|i| top.lerp(low, i as f64 / n))
            .find(|p| p.x.abs().max(p.z.abs()) < R && p.y <= self.floor(p.x, p.z).max(self.land.water))
            .map(|p| [p.x, p.z])
    }
}

/// Tourne de `a` vers `b` par le plus court chemin.
pub fn turn(a: f64, b: f64, k: f64) -> f64 {
    let d = (b - a + PI).rem_euclid(PI * 2.0) - PI;
    a + d * k
}

/// Celui qu'on dirige, au clic ou au clavier. Il ne sait pas à quoi il ressemble.
pub struct Walker {
    pub at: [f64; 2],
    y: f64,
    pub yaw: f64,
    /// Étapes qu'il lui reste.
    path: Vec<[f64; 2]>,
    /// Direction tenue au clavier.
    pub keys: [f64; 2],
    speed: f64,
    /// Avancée du pas, et allure de 0 à 1.
    pub step: f64,
    pub walk: f64,
    /// Dernier point cliqué, et secondes depuis.
    pub aim: ([f64; 2], f64),
}
const PACE: f64 = 3.3;

impl Walker {
    pub fn new(at: [f64; 2], y: f64, yaw: f64) -> Self {
        Self { at, y, yaw, path: vec![], keys: [0.0; 2], speed: 0.0, step: 0.0, walk: 0.0, aim: (at, 9.0) }
    }
    /// Les pieds, à la hauteur du sol.
    pub fn feet(&self) -> DVec3 {
        DVec3::new(self.at[0], self.y, self.at[1])
    }
    pub fn go(&mut self, ground: &Ground, to: [f64; 2]) {
        if let Some(path) = ground.path(self.at, to) {
            self.aim = (*path.last().unwrap_or(&self.at), 0.0);
            self.path = path;
        }
    }
    pub fn update(&mut self, ground: &Ground, dt: f64) {
        let dt = dt.min(0.1);
        let held = self.keys[0].hypot(self.keys[1]);
        if held > 0.1 {
            self.path.clear();
        }
        // elle s'élance et s'arrête en douceur
        let going = held > 0.1 || !self.path.is_empty();
        self.speed += ((if going { PACE } else { 0.0 }) - self.speed) * (1.0 - (-14.0 * dt).exp());
        let mut left = self.speed * dt;
        let was = self.at;
        if held > 0.1 {
            let [dx, dz] = self.keys.map(|k| k / held * left);
            // contre un obstacle, elle glisse le long
            for [a, b] in [[dx, dz], [dx, 0.0], [0.0, dz]] {
                let to = [self.at[0] + a, self.at[1] + b];
                if ground.free(to[0], to[1]) {
                    self.at = to;
                    break;
                }
            }
        } else {
            while let (Some(&to), true) = (self.path.first(), left > 0.0) {
                let d = (to[0] - self.at[0]).hypot(to[1] - self.at[1]);
                if d <= left {
                    self.at = to;
                    self.path.remove(0);
                    left -= d;
                } else {
                    self.at = [0, 1].map(|i| self.at[i] + (to[i] - self.at[i]) / d * left);
                    left = 0.0;
                }
            }
        }
        let (dx, dz) = (self.at[0] - was[0], self.at[1] - was[1]);
        let gone = dx.hypot(dz);
        if gone > 1e-5 {
            self.yaw = turn(self.yaw, dx.atan2(dz), 1.0 - (-12.0 * dt).exp());
        }
        self.step += gone * 4.4;
        self.y += (ground.floor(self.at[0], self.at[1]) - self.y) * (1.0 - (-18.0 * dt).exp());
        self.walk = if dt > 0.0 { clamp01(gone / dt / PACE) } else { 0.0 };
        self.aim.1 += dt;
    }
}
