//! Le studio où flotte chaque monde. Un changement ici vaut partout.

use crate::color::Color;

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
    /// Constantes WGSL. `half` : demi-largeur de ce qui flotte.
    pub fn prelude(&self, half: f64) -> String {
        // autour d'une grande zone, plus de dalles, et une lueur du sol à sa mesure
        let k = (half / crate::math::S).round().max(1.0);
        let tiles = self.tiles * k;
        let c = |c: &str| {
            let c = Color::from(c);
            format!("vec3f({:?}, {:?}, {:?})", c.r, c.g, c.b)
        };
        format!(
            "const STUDIO_FLOOR = {};\nconst STUDIO_FAR = {};\nconst STUDIO_LINE = {};\nconst STUDIO_LINES = {:?};\nconst STUDIO_TILES = {:?};\nconst STUDIO_TILE = {:?};\nconst STUDIO_VIGNETTE = {:?};\nconst STUDIO_SPREAD = {:?};\n",
            c(self.floor), c(self.far), c(self.line), self.line_strength, tiles, half * 2.0 / tiles, self.vignette, k * k
        )
    }
}
