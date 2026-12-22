//! Où se trouve chaque chose. Textures, modèles et plantations lisent ce fichier : on déplace ici, et nulle part ailleurs.

pub use pixel_engine::math::*;

/// La grande chose de ce monde, et sa place. Pas au même endroit que celle d'un autre monde.
pub struct Hero {
    pub x: f64,
    pub z: f64,
    pub r: f64,
}
pub const HERO: Hero = Hero { x: 0.0, z: 0.0, r: 1.6 };
/// Distance au bord de la grande chose : négative dessous.
pub fn hero_d(x: f64, z: f64) -> f64 {
    (x - HERO.x).hypot(z - HERO.z) - HERO.r
}
/// Relief du sol ; les côtés du bloc le suivent.
pub fn height(x: f64, z: f64) -> f64 {
    let edge = (S - x.abs()).min(S - z.abs());
    (fbm(x * 0.8 + 3.0, z * 0.8 + 7.0) - 0.45) * 0.4 * smooth(0.0, 1.0, edge) * smooth(0.0, 0.8, hero_d(x, z))
}
