//! Où se trouve chaque chose dans la baie, et toutes ses couleurs.

pub use pixel_engine::math::{fbm, lerp, smooth, Rng, H, PI};
use pixel_engine::cel::Style;

/// Demi-largeur du bloc, et largeur par rapport à un bloc ordinaire.
pub const S: f64 = 6.4;
pub const WIDE: f64 = S / pixel_engine::math::S;

pub struct Spot {
    pub x: f64,
    pub z: f64,
}
/// Sur la falaise, au fond.
pub const TOWER: Spot = Spot { x: -2.9, z: -2.9 };
/// Hauteur d'une bande peinte de la tour.
pub const STRIPE: f64 = 0.86;
pub const HUT: Spot = Spot { x: 2.7, z: -4.3 };
/// Ouverte vers le spectateur.
pub const BAY: Spot = Spot { x: 1.2, z: 1.0 };
pub const BAY_R: [f64; 2] = [3.7, 3.5];
/// Hauteur de l'eau.
pub const SEA: f64 = 0.06;

pub fn height(x: f64, z: f64) -> f64 {
    let edge = (S - x.abs()).min(S - z.abs());
    let cliff = 1.0 - smooth(1.4, 3.3, (x - TOWER.x).hypot(z - TOWER.z));
    let bay = 1.0 - smooth(0.72, 1.08, ((x - BAY.x) / BAY_R[0]).hypot((z - BAY.z) / BAY_R[1]));
    0.32 + cliff * 1.7 + (fbm(x * 0.8 + 40.0, z * 0.8 + 40.0) - 0.5) * 0.35 * smooth(0.0, 1.0, edge) - bay * 1.2
}

/// Couleurs.
pub mod c {
    pub const SAND: &str = "#f2cf96";
    pub const WET: &str = "#c99a6a";
    pub const GRASS: &str = "#8db56a";
    pub const GRASS2: &str = "#6d9a58";
    pub const ROCK: &str = "#b9a4a0";
    pub const ROCK2: &str = "#8d7f92";
    pub const WHITE: &str = "#fff4e2";
    pub const RED: &str = "#d8473f";
    pub const DARK: &str = "#33283f";
    pub const IRON: &str = "#575a72";
    pub const WOOD: &str = "#94603f";
    pub const WOOD2: &str = "#6d4433";
    pub const WOOD3: &str = "#c08a57";
    pub const ROOF: &str = "#4f7fb0";
    pub const COAT: &str = "#ffc23d";
    pub const SKIN: &str = "#f0b48a";
    pub const WHALE: &str = "#4f7fc0";
    pub const BELLY: &str = "#e6eef5";
    pub const WATER: &str = "#2596c4";
    pub const WATER2: &str = "#5fcbe0";
    pub const FOAM: &str = "#f3ffff";
    pub const EMBER: &str = "#ffa84a";
    pub const CRAB: &str = "#ee6a48";
    pub const PEARL: &str = "#bff4ff";
    pub const GOLD: &str = "#ffcf55";
}

/// Début de soirée : soleil chaud, ombre fraîche.
pub fn style() -> Style {
    Style {
        size: S, wide: WIDE, below: 6.5, hover: 1.2, middle: 0.9, pitch: 0.46, ink: 0.034, ink_color: "#241a38", ramp: [0.14, 0.05, 0.78],
        tint: "#8a83b8", key: "#fff0d6", fill: "#4c4668", light: 0.14, paint: 0.26, rim: ("#ffd9a8", 0.5), glow: 1.25, sun: [-0.35, 0.72, 0.6],
        beams: 0.5, pool: 1.4, soul: ["#9fe8ff", "#f2fdff"], hatch: [0.0, 0.0],
        line: ("#ffffff", 0.03),
        air: None,
    }
}
