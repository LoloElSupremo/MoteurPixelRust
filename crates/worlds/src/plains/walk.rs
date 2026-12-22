//! Où l'on peut marcher, et comment aller d'un point à l'autre.

use super::layout::*;
use pixel_engine::glam::DVec3;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Côté d'une case.
const STEP: f64 = 0.25;
const N: i32 = (R * 2.0 / STEP) as i32;
/// Place que prend un marcheur.
const BODY: f64 = 0.26;

/// Ce qu'on ne traverse pas.
#[derive(Clone, Copy)]
pub enum Block {
    Round([f64; 2], f64),
    /// Milieu et demi-côtés.
    Square([f64; 2], [f64; 2]),
}

pub struct Ground {
    free: Vec<bool>,
}
type Cell = (i32, i32);

fn cell([x, z]: [f64; 2]) -> Cell {
    (((x + R) / STEP).floor() as i32, ((z + R) / STEP).floor() as i32)
}
fn middle((i, j): Cell) -> [f64; 2] {
    [(i as f64 + 0.5) * STEP - R, (j as f64 + 0.5) * STEP - R]
}

/// Hauteur sous les pieds.
pub fn floor(x: f64, z: f64) -> f64 {
    let h = height(x, z);
    deck(x, z).map_or(h, |d| d.max(h))
}

impl Ground {
    pub fn new(blocks: &[Block]) -> Self {
        let mut free: Vec<bool> = (0..N * N)
            .map(|i| {
                let [x, z] = middle((i % N, i / N));
                edge_d(x, z) > 0.7 && (deck(x, z).is_some() || (water_d(x, z) > 0.0 && slope(x, z) < 1.0))
            })
            .collect();
        for b in blocks {
            let ([x, z], [w, d]) = match *b {
                Block::Round(c, r) => (c, [r; 2]),
                Block::Square(c, s) => (c, s),
            };
            let (a, e) = (cell([x - w - BODY, z - d - BODY]), cell([x + w + BODY, z + d + BODY]));
            for j in a.1.max(0)..=e.1.min(N - 1) {
                for i in a.0.max(0)..=e.0.min(N - 1) {
                    let [px, pz] = middle((i, j));
                    let hit = match *b {
                        Block::Round(_, r) => (px - x).hypot(pz - z) < r + BODY,
                        Block::Square(..) => ((px - x).abs() - w).max((pz - z).abs() - d) < BODY,
                    };
                    if hit && deck(px, pz).is_none() {
                        free[(j * N + i) as usize] = false;
                    }
                }
            }
        }
        Self { free }
    }
    fn open(&self, (i, j): Cell) -> bool {
        (0..N).contains(&i) && (0..N).contains(&j) && self.free[(j * N + i) as usize]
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
    /// Étapes pour aller de `from` à `to`, ou au point libre le plus proche (A*). `None` s'il n'y a pas de chemin.
    pub fn path(&self, from: [f64; 2], to: [f64; 2]) -> Option<Vec<[f64; 2]>> {
        let start = self.near(cell(from))?;
        let to = if self.free(to[0], to[1]) { to } else { middle(self.near(cell(to))?) };
        let goal = cell(to);
        let at = |(i, j): Cell| (j * N + i) as usize;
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
            return None;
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
}

/// Point du sol que touche un rayon venu d'en haut.
pub fn hit(origin: DVec3, dir: DVec3) -> Option<[f64; 2]> {
    if dir.y > -0.05 {
        return None;
    }
    // du sommet du plateau jusqu'au fond de l'eau
    let at = |y: f64| origin + dir * ((y - origin.y) / dir.y);
    let (top, low) = (at(RISE + 1.5), at(-1.5));
    let n = (top.distance(low) / 0.06).ceil();
    (0..=n as usize)
        .map(|i| top.lerp(low, i as f64 / n))
        .find(|p| p.x.abs().max(p.z.abs()) < R && p.y <= floor(p.x, p.z).max(WATER_Y))
        .map(|p| [p.x, p.z])
}
