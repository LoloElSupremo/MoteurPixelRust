//! Le studio où flotte chaque monde. Un changement ici vaut partout.

use crate::color::Color;
use crate::math::S;

pub struct Studio {
    /// Sol autour du bloc, au loin, et lignes entre les dalles.
    pub floor: &'static str,
    pub far: &'static str,
    pub line: &'static str,
    /// 0 cache les lignes.
    pub line_strength: f64,
    /// Dalles le long d'un côté du bloc.
    pub tiles: f64,
    /// Luminosité des coins.
    pub vignette: f64,
    /// Le bloc flotte : distance au sol, amplitude, secondes pour un aller-retour.
    pub gap: f64,
    pub sway: f64,
    pub period: f64,
}
pub const STUDIO: Studio =
    Studio { floor: "#222325", far: "#17181a", line: "#3b3c3f", line_strength: 0.55, tiles: 5.0, vignette: 0.8, gap: 1.5, sway: 0.17, period: 6.5 };

impl Studio {
    /// Constantes WGSL.
    pub fn prelude(&self) -> String {
        let c = |c: &str| {
            let c = Color::from(c);
            format!("vec3f({:?}, {:?}, {:?})", c.r, c.g, c.b)
        };
        format!(
            "const STUDIO_FLOOR = {};\nconst STUDIO_FAR = {};\nconst STUDIO_LINE = {};\nconst STUDIO_LINES = {:?};\nconst STUDIO_TILES = {:?};\nconst STUDIO_TILE = {:?};\nconst STUDIO_VIGNETTE = {:?};\n",
            c(self.floor), c(self.far), c(self.line), self.line_strength, self.tiles, S * 2.0 / self.tiles, self.vignette
        )
    }
}
