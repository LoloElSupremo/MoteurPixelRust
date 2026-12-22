//! Particules pour ce qui se passe : étoiles, points de lumière, anneaux, papiers, pétales, bouffées.

use super::shapes::quads;
use super::shaders;
use crate::color::Color;
use crate::math::Rng;
use crate::scene::{Live, Material, NodeId, Scene, Stream};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq)]
pub enum Shape {
    Star,
    Dot,
    Ring,
    Paper,
    Petal,
    Puff,
}

/// Une salve. `..Burst::default()` donne les valeurs habituelles.
#[derive(Clone)]
pub struct Burst<'a> {
    pub at: [f64; 3],
    pub n: usize,
    pub shape: Shape,
    pub colors: &'a [&'a str],
    pub size: f64,
    pub life: f64,
    /// Vitesse vers l'extérieur, puis vers le haut.
    pub out: f64,
    pub up: f64,
    pub flat: bool,
    /// Départ sur un cercle de ce rayon, ou dans une boîte de ce côté.
    pub ring: f64,
    pub cube: f64,
    pub swirl: f64,
    pub pull: f64,
    /// Pesanteur.
    pub fall: f64,
    pub drag: f64,
    pub spin: f64,
    pub flutter: f64,
    pub grow: f64,
    pub power: f64,
    pub wind: f64,
}
impl Default for Burst<'_> {
    fn default() -> Self {
        Self {
            at: [0.0; 3], n: 1, shape: Shape::Star, colors: &["#ffffff"], size: 0.12, life: 1.0, out: 1.0, up: 0.0, flat: false, ring: 0.0, cube: 0.0,
            swirl: 0.0, pull: 0.0, fall: 0.0, drag: 1.0, spin: 2.0, flutter: 0.0, grow: 0.0, power: 1.0, wind: 0.0,
        }
    }
}

#[derive(Clone, Default)]
struct Spark {
    x: [f64; 3],
    v: [f64; 3],
    c: [f64; 2],
    swirl: f64,
    pull: f64,
    fall: f64,
    drag: f64,
    spin: f64,
    turn: f64,
    flutter: f64,
    grow: f64,
    power: f64,
    shape: f32,
    color: [f32; 3],
    size: f64,
    life: f64,
    age: f64,
}

pub struct Sparks {
    list: Vec<Spark>,
    next: usize,
    busy: bool,
    r: Rng,
    node: NodeId,
}
impl Sparks {
    pub fn new(scene: &mut Scene, n: usize) -> Self {
        let node = scene.group(Scene::ROOT, "étincelles");
        let m = Material::new("cel/sparks", shaders::SPARKS).double_sided().alpha();
        scene.mesh(node, quads(Arc::new(m), Stream { layout: vec![4, 4, 4], data: vec![0.0; n * 12] }));
        Self { list: vec![Spark::default(); n], next: 0, busy: false, r: Rng::new(4242), node }
    }
    pub fn emit(&mut self, b: Burst) {
        for _ in 0..b.n {
            let r = &mut self.r;
            let an = r.next() * 6.283;
            let el = if b.flat { 0.0 } else { (r.next() * 2.0 - 1.0).asin() };
            let s = b.out * (0.45 + r.next() * 0.75);
            let k = b.ring * (0.92 + r.next() * 0.16);
            let color = Color::from(b.colors[r.index(b.colors.len())]).f32();
            self.list[self.next] = Spark {
                x: [
                    b.at[0] + an.cos() * k + (r.next() - 0.5) * b.cube,
                    b.at[1] + (r.next() - 0.5) * b.cube * 0.6,
                    b.at[2] + an.sin() * k + (r.next() - 0.5) * b.cube,
                ],
                v: [an.cos() * el.cos() * s + b.wind * 0.86, el.sin() * s + b.up * (0.6 + r.next() * 0.7), an.sin() * el.cos() * s + b.wind * 0.51],
                c: [b.at[0], b.at[2]],
                swirl: b.swirl,
                pull: b.pull,
                fall: b.fall,
                drag: b.drag,
                spin: (r.next() - 0.5) * 2.0 * b.spin,
                turn: if b.spin != 0.0 { r.next() * 6.28 } else { 0.0 },
                flutter: b.flutter,
                grow: b.grow,
                power: b.power,
                shape: b.shape as u8 as f32,
                color,
                size: b.size * (0.6 + r.next() * 0.8),
                life: b.life * (0.65 + r.next() * 0.7),
                age: 0.0,
            };
            self.next = (self.next + 1) % self.list.len();
        }
        self.busy = true;
    }
    /// Un anneau de lumière qui s'ouvre sur place, face au regard.
    pub fn ping(&mut self, at: [f64; 3], color: &str, size: f64, life: f64) {
        let i = self.next;
        self.emit(Burst { at, shape: Shape::Ring, colors: &[color], size: 0.001, life, out: 0.0, spin: 0.0, ..Default::default() });
        let s = &mut self.list[i];
        (s.size, s.grow, s.life) = (size * 0.15, size / life, life);
    }
    pub fn update(&mut self, scene: &mut Scene, dt: f64) {
        if !self.busy {
            return;
        }
        self.busy = false;
        let mut data = vec![0f32; self.list.len() * 12];
        for (i, o) in self.list.iter_mut().enumerate() {
            if o.life <= 0.0 {
                continue;
            }
            self.busy = true;
            o.age += dt;
            if o.age >= o.life {
                o.life = 0.0;
                continue;
            }
            let e = (-o.drag * dt).exp();
            o.v = [o.v[0] * e, o.v[1] * e - o.fall * dt, o.v[2] * e];
            for k in 0..3 {
                o.x[k] += o.v[k] * dt;
            }
            o.turn += o.spin * dt;
            o.size += o.grow * dt;
            if o.swirl != 0.0 || o.pull != 0.0 {
                let (s, c) = (o.swirl * dt).sin_cos();
                let k = (-o.pull * dt).exp();
                let (x, z) = ((o.x[0] - o.c[0]) * k, (o.x[2] - o.c[1]) * k);
                o.x[0] = o.c[0] + x * c - z * s;
                o.x[2] = o.c[1] + x * s + z * c;
            }
            let t = o.age / o.life;
            let k = if o.grow != 0.0 { 1.0 } else { (o.age / 0.1).min(1.0) * (1.0 - t.powi(3)) };
            let flutter = if o.flutter != 0.0 { (o.age * o.flutter + i as f64).cos() } else { 1.0 };
            let power = o.power * if o.grow != 0.0 { 1.0 - t * t } else { ((1.0 - t) * 4.0).min(1.0) };
            data[i * 12..(i + 1) * 12].copy_from_slice(&[
                o.x[0] as f32, o.x[1] as f32, o.x[2] as f32, (o.size * k) as f32, o.color[0], o.color[1], o.color[2], o.shape, o.turn as f32, flutter as f32, power as f32, 0.0,
            ]);
        }
        let version = scene[self.node].live.as_ref().map_or(0, |l| l.version) + 1;
        scene[self.node].live = Some(Live { data, version });
    }
}
