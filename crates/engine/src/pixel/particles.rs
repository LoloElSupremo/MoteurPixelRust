//! Particules prêtes à l'emploi. Chacune est une fonction du temps évaluée par la carte graphique.

use super::foliage::cards;
use super::shaders;
use crate::color::Color;
use crate::math::Rng;
use crate::scene::{Material, NodeId, Scene};

/// Quatre nombres au hasard par particule.
pub fn seeds(n: usize, seed: u32) -> Vec<f32> {
    let mut r = Rng::new(seed);
    (0..n * 4).map(|_| r.next() as f32).collect()
}

pub fn dust(scene: &mut Scene, parent: NodeId, tint: &str) {
    let m = Material::new("pixel/dust", shaders::DUST).additive().color(0, tint);
    scene.mesh(parent, cards(m, &[(4, &seeds(230, 1))], false));
}

pub fn splash(scene: &mut Scene, parent: NodeId, at: [f64; 3], tones: [&str; 2]) {
    let m = Material::new("pixel/splash", shaders::SPLASH).param(0, [at[0] as f32, at[1] as f32, at[2] as f32, 0.0]).color(1, tones[0]).color(2, tones[1]);
    scene.mesh(parent, cards(m, &[(4, &seeds(46, 5))], false));
}

/// Étoiles : `fill` en pose avec `stars.put(nombre, couleur, |r| position)`.
pub struct Stars {
    r: Rng,
    at: Vec<f32>,
    color: Vec<f32>,
}
impl Stars {
    pub fn put(&mut self, n: usize, color: &str, mut f: impl FnMut(&mut Rng) -> [f64; 3]) {
        for _ in 0..n {
            self.at.extend(f(&mut self.r).map(|v| v as f32));
            self.color.extend(Color::from(color).f32());
        }
    }
}
pub fn sparkles(scene: &mut Scene, parent: NodeId, fill: impl FnOnce(&mut Stars)) {
    let mut s = Stars { r: Rng::new(15), at: vec![], color: vec![] };
    fill(&mut s);
    let m = Material::new("pixel/sparkles", shaders::SPARKLES).additive();
    scene.mesh(parent, cards(m, &[(4, &seeds(s.at.len() / 3, 7)), (3, &s.at), (3, &s.color)], false));
}
