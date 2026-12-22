//! Où se trouve chaque chose dans le jardin. Textures, modèles et plantations lisent tous ce fichier.

pub use pixel_engine::math::*;

/// Ligne des clôtures.
pub const E: f64 = S - 0.28;
// sols des cavités des quatre faces
pub const POOL_Y: f64 = -3.0;
pub const BURROW_Y: f64 = -2.8;
pub const GEODE_Y: f64 = -2.45;
pub const MINE_Y: f64 = -3.6;
pub const WATER_Y: f64 = -0.13;

pub struct Spot {
    pub x: f64,
    pub z: f64,
}
pub struct Area {
    pub x: f64,
    pub z: f64,
    pub w: f64,
    pub d: f64,
}
pub const HOUSE: Area = Area { x: -1.55, z: -1.95, w: 4.0, d: 3.1 };
pub const OAK: Spot = Spot { x: 3.15, z: -2.9 };
pub const CHERRY: Spot = Spot { x: -3.75, z: 1.35 };
pub const BEDS: [Area; 3] = [Area { x: -4.25, z: 4.2, w: 1.0, d: 1.5 }, Area { x: -2.9, z: 4.2, w: 1.0, d: 1.5 }, Area { x: -1.55, z: 4.2, w: 1.0, d: 1.5 }];

/// Distance à la rive de l'étang et de son ruisseau ; négative dans l'eau.
pub fn pond_d(x: f64, z: f64) -> f64 {
    let (dx, dz) = ((x - 2.45) / 1.6, (z - 2.45) / 1.4);
    let a = dz.atan2(dx);
    let d1 = (dx.hypot(dz) - 1.0 - 0.07 * (3.0 * a + 1.0).sin() - 0.05 * (5.0 * a + 2.0).sin()) * 1.4;
    let d2 = (2.6 - x).max(0.0).hypot(z - 2.5) - 0.42;
    d1.min(d2)
}
/// Chemin sinueux de la porte au portillon.
pub fn path_x(z: f64) -> f64 {
    lerp(-2.3, 0.35, smooth(-0.3, 3.4, z)) + (z * 1.3).sin() * 0.12
}
pub fn path_d(x: f64, z: f64) -> f64 {
    if z < -0.45 { 9.0 } else { (x - path_x(z)).abs() - 0.42 }
}
fn area_d(a: &Area, x: f64, z: f64) -> f64 {
    ((x - a.x).abs() - a.w / 2.0).max((z - a.z).abs() - a.d / 2.0)
}
pub fn house_d(x: f64, z: f64) -> f64 {
    area_d(&HOUSE, x, z)
}
pub fn bed_d(x: f64, z: f64) -> f64 {
    BEDS.iter().map(|b| area_d(b, x, z)).fold(f64::INFINITY, f64::min)
}
pub fn height(x: f64, z: f64) -> f64 {
    let d = pond_d(x, z);
    let edge = (S - x.abs()).min(S - z.abs());
    let free = house_d(x, z).min(bed_d(x, z));
    let bump = (fbm(x * 0.7 + 20.0, z * 0.7 + 11.0) - 0.45) * 0.34 * smooth(0.0, 1.1, edge) * smooth(0.0, 0.9, free) * smooth(0.1, 0.9, d);
    bump - 0.6 * smooth(0.15, -0.45, d)
}
