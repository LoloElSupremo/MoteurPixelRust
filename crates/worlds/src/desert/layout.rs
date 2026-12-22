//! Le plan du désert. Relief, pistes, oasis, lieux : sol, modèles, plantes et marche lisent ce fichier.
//!
//! La caméra regarde vers −x −z : le bas de l'écran est le coin (+x, +z), le haut le coin (−x, −z).
//!
//! ```text
//!                       pyramide
//!                 ARÈNE DU SCORPION         (plateau, escalier)
//!                                 colosse
//!        arche          allée des sphinx       pillards
//!    ossements   mer de dunes                      phare du désert
//!                         CARREFOUR     tombeau
//!   ville fortifiée                         défilé
//!                 oasis
//!                                    CAMP DE LA CARAVANE
//!                       nid aux scarabées
//! ```

pub use crate::zone::{line_d, Field, CELL, R};
use pixel_engine::cel::Style;
use pixel_engine::geometry::spline;
pub use pixel_engine::math::*;
use std::sync::LazyLock;

pub const WATER_Y: f64 = -0.3;
/// Hauteur du plateau de la pyramide.
pub const RISE: f64 = 3.0;

// ------------------------------------------------------------------ lieux

/// Un lieu : le sol y est aplani sur `r` unités, à la hauteur `y`.
pub struct Site {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub y: f64,
}
const fn site(x: f64, z: f64, r: f64, y: f64) -> Site {
    Site { x, z, r, y }
}
pub const CAMP: Site = site(20.4, 15.4, 5.2, 0.2);
pub const TOWN: Site = site(-17.6, 17.2, 6.8, 0.25);
pub const CROSS: Site = site(2.6, 1.4, 2.2, 0.3);
pub const BONES: Site = site(-21.6, 3.6, 3.6, 0.2);
pub const NEST: Site = site(7.6, 22.4, 3.4, 0.1);
pub const COLOSSUS: Site = site(0.4, -18.6, 3.8, 0.2);
pub const BANDITS: Site = site(9.6, -21.0, 3.4, 0.2);
/// La mer de dunes, où dort le ver.
pub const PIT: Site = site(-11.6, 1.0, 4.6, -0.1);
pub const BEACON: Site = site(19.6, -20.6, 2.6, 2.8);
pub const ARENA: Site = site(-15.6, -15.6, 5.6, RISE);
pub const SITES: [&Site; 10] = [&CAMP, &TOWN, &CROSS, &BONES, &NEST, &COLOSSUS, &BANDITS, &PIT, &BEACON, &ARENA];

pub const PYRAMID: [f64; 2] = [-22.2, -22.2];
/// Seuil de la pyramide, là où s'ouvre le portail.
#[cfg(test)]
pub const PORTAL: [f64; 2] = [-18.4, -18.4];
pub const ARCH: [f64; 2] = [-24.2, -2.6];
/// Porte taillée dans la mesa du défilé, tournée vers +x.
pub const TOMB: [f64; 2] = [14.5, -6.4];
/// Le navire échoué.
pub const WRECK: [f64; 2] = [-2.8, 23.2];
/// Là où la visite commence.
pub const START: [f64; 2] = [22.4, 18.6];
pub const WAYPOINTS: [[f64; 2]; 3] = [[17.6, 19.0], [4.4, -0.6], [-12.6, 13.4]];

// ------------------------------------------------------------------ pistes et eau

/// Pistes : points de passage, demi-largeur. La première mène du camp à la pyramide.
const ROADS: [(&[[f64; 2]], f64); 9] = [
    (
        &[[32.0, 22.0], [26.0, 20.0], [20.6, 17.4], [15.0, 14.6], [9.6, 11.6], [6.0, 7.4], [2.6, 1.4], [-2.4, -3.2], [-7.0, -7.4], [-11.5, -11.5], [-15.6, -15.6], [-18.6, -18.6]],
        0.8,
    ),
    // au sud de l'oasis, vers la ville
    (&[[15.0, 14.6], [9.4, 17.0], [3.0, 18.2], [-4.0, 18.0], [-9.6, 17.6], [-15.0, 17.4]], 0.6),
    (&[[9.4, 17.0], [8.2, 19.4], [7.6, 21.6]], 0.45),
    // la boucle de l'ouest : ville, ossements, mer de dunes, allée des sphinx
    (&[[-15.6, 13.6], [-17.4, 9.0], [-19.6, 5.0], [-18.0, -0.6], [-13.4, -4.6], [-7.0, -7.4]], 0.5),
    (&[[-19.6, 1.2], [-22.4, -0.6], [-24.2, -2.6]], 0.4),
    // la boucle de l'est : le défilé, le phare, les pillards et le colosse
    (&[[20.6, 15.0], [21.0, 8.6], [18.6, 3.6], [17.2, -1.6], [17.6, -6.4], [16.6, -11.6], [14.4, -15.6]], 0.6),
    (&[[14.4, -15.6], [16.4, -17.6], [19.6, -20.6]], 0.6),
    (&[[14.4, -15.6], [11.6, -18.0], [9.6, -20.0], [5.6, -19.4], [0.8, -16.8]], 0.5),
    (&[[0.8, -16.8], [0.6, -11.0], [2.2, -5.0], [2.6, 1.4]], 0.5),
];
const LAKE: [f64; 4] = [-2.8, 12.2, 5.2, 3.7];
pub const LAKE_MID: [f64; 2] = [LAKE[0], LAKE[1]];
pub const LAKE_R: [f64; 2] = [LAKE[2], LAKE[3]];

/// Ponton de l'oasis : début, fin, demi-largeur, hauteur.
pub const PIER: ([f64; 2], [f64; 2], f64, f64) = ([3.4, 11.4], [-0.4, 12.0], 0.5, 0.12);
/// Hauteur du ponton à cet endroit.
pub fn deck(x: f64, z: f64) -> Option<f64> {
    let ([ax, az], [bx, bz], half, y) = PIER;
    let (dx, dz) = (bx - ax, bz - az);
    let len2 = dx * dx + dz * dz;
    let (px, pz) = (x - ax, z - az);
    let (t, off) = ((px * dx + pz * dz) / len2, (px * dz - pz * dx).abs() / len2.sqrt());
    ((0.0..=1.0).contains(&t) && off < half).then_some(y)
}

static ROAD: LazyLock<Field> = LazyLock::new(|| {
    let lines: Vec<_> = ROADS.iter().map(|(p, half)| (spline(p, p.len() * 6), half)).collect();
    Field::new(|x, z| lines.iter().map(|(l, half)| line_d(l, x, z) - *half).fold(f64::INFINITY, f64::min))
});
static WATER: LazyLock<Field> = LazyLock::new(|| {
    Field::new(|x, z| {
        let [lx, lz, rx, rz] = LAKE;
        let (dx, dz) = ((x - lx) / rx, (z - lz) / rz);
        let a = dz.atan2(dx);
        (dx.hypot(dz) - 1.0 - 0.07 * (3.0 * a + 0.6).sin() - 0.05 * (5.0 * a + 1.0).sin()) * rz
    })
});
static ROCK: LazyLock<Field> = LazyLock::new(|| Field::new(|x, z| rocks(x, z).iter().fold(plateau_d(x, z).min(beacon_d(x, z)), |d, m| d.min(m.0))));
static HEIGHT: LazyLock<Field> = LazyLock::new(|| Field::new(relief));

/// Distance au bord de la piste la plus proche ; négative dessus.
pub fn road_d(x: f64, z: f64) -> f64 {
    ROAD.at(x, z)
}
/// Distance à la rive ; négative dans l'eau.
pub fn water_d(x: f64, z: f64) -> f64 {
    WATER.at(x, z)
}
/// Distance à la roche ; négative sur les mesas.
pub fn rock_d(x: f64, z: f64) -> f64 {
    ROCK.at(x, z)
}
pub fn height(x: f64, z: f64) -> f64 {
    HEIGHT.at(x, z)
}
/// Pente du sol : 1 vaut 45°.
pub fn slope(x: f64, z: f64) -> f64 {
    const E: f64 = 0.15;
    ((height(x + E, z) - height(x - E, z)) / (E * 2.0)).hypot((height(x, z + E) - height(x, z - E)) / (E * 2.0))
}
/// Distance au bord de la zone.
pub fn edge_d(x: f64, z: f64) -> f64 {
    R - x.abs().max(z.abs())
}
/// Distance au lieu aplani le plus proche.
pub fn site_d(x: f64, z: f64) -> f64 {
    SITES.iter().map(|s| (x - s.x).hypot(z - s.z) - s.r).fold(f64::INFINITY, f64::min)
}
/// Distance au dallage de la ville et du carrefour ; négative dessus.
pub fn paved_d(x: f64, z: f64) -> f64 {
    let ragged = (noise(x * 1.7 + 3.0, z * 1.7) - 0.5) * 0.8;
    let town = (x - TOWN.x - 0.6).hypot(z - TOWN.z + 0.4) - 4.0;
    let cross = (x - CROSS.x).hypot(z - CROSS.z) - 1.7;
    let camp = (x - CAMP.x).hypot(z - CAMP.z) - 1.9;
    let walk = line_d(&[[-3.4, -4.1], [-7.0, -7.4], [-11.0, -11.0]], x, z) - 1.05;
    town.min(cross).min(camp).min(walk) + ragged
}

// ------------------------------------------------------------------ relief

const CORNER: [f64; 2] = [-22.0, -22.0];
fn ragged(x: f64, z: f64) -> f64 {
    (noise(x * 0.75 + 9.0, z * 0.75 + 4.0) - 0.5) * 1.3 + (noise(x * 2.0, z * 2.0 + 30.0) - 0.5) * 0.35
}
/// Distance à la falaise du plateau ; négative dessus.
pub fn plateau_d(x: f64, z: f64) -> f64 {
    (x - CORNER[0]).hypot(z - CORNER[1]) - 15.8 + ragged(x, z) * 0.8
}
fn beacon_d(x: f64, z: f64) -> f64 {
    (x - BEACON.x).hypot(z - BEACON.z) - 4.2 + ragged(x, z) * 0.7
}
/// Mesas qu'on ne gravit pas : distance et hauteur. Du plus grand rocher au plus petit : milieu ou axe, rayon, hauteur.
const MESAS: [([f64; 2], [f64; 2], f64, f64); 8] = [
    ([11.3, -2.8], [10.7, -9.8], 3.5, 4.7),
    ([24.0, -1.6], [24.4, -11.0], 3.0, 2.0),
    ([3.4, -26.6], [6.0, -27.0], 1.9, 3.4),
    ([-27.0, 9.6], [-26.6, 11.4], 1.8, 3.0),
    ([-8.0, 26.4], [-6.4, 27.0], 1.5, 1.5),
    ([-6.2, -26.0], [-5.0, -25.0], 1.4, 2.6),
    ([26.6, -14.6], [26.8, -16.4], 1.2, 2.8),
    ([-25.6, -5.8], [-26.6, -4.8], 1.1, 2.4),
];
fn rocks(x: f64, z: f64) -> [(f64, f64); MESAS.len()] {
    MESAS.map(|(a, b, r, h)| (line_d(&[a, b], x, z) - r + ragged(x, z) * (r / 3.5).min(1.0), h))
}
/// Falaise en deux ressauts, selon la distance au bord.
fn step(d: f64) -> f64 {
    smooth(0.25, -0.25, d) * 0.62 + smooth(-0.55, -0.95, d) * 0.38
}
/// Direction du vent, qui pousse les dunes.
pub const WIND: [f64; 2] = [0.86, 0.51];

/// Dunes en vagues : elles montent doucement face au vent et retombent d'un coup.
fn dunes(x: f64, z: f64) -> f64 {
    let s = x * WIND[0] + z * WIND[1];
    let c = z * WIND[0] - x * WIND[1];
    let f = (s / 8.4 + (noise(x * 0.11 + 3.0, z * 0.11 + 8.0) - 0.5) * 2.4 + (c * 0.35).sin() * 0.12).rem_euclid(1.0);
    let wave = if f < 0.7 { (f / 0.7).powf(1.35) } else { 1.0 - smooth(0.7, 1.0, f) };
    let tall = 0.45 + 1.35 * smooth(0.25, 0.75, noise(x * 0.09 + 21.0, z * 0.09 + 2.0)) + 0.5 * smooth(3.0, 0.5, edge_d(x, z));
    wave * tall
}
fn relief(x: f64, z: f64) -> f64 {
    let bumps = (fbm(x * 0.6 + 20.0, z * 0.6 + 11.0) - 0.45) * 0.25;
    let mut free = lerp(0.3, 1.0, smooth(-0.4, 2.6, road_d(x, z)));
    let rock = rock_d(x, z);
    free *= lerp(0.35, 1.0, smooth(0.0, 3.0, rock));
    let mut h = 0.1 + bumps + dunes(x, z) * free;
    for s in SITES {
        let k = smooth(s.r + 3.2, s.r - 0.6, (x - s.x).hypot(z - s.z));
        if s.y < 1.0 {
            h = lerp(h, s.y + bumps * 0.4, k);
        }
    }
    // la mer de dunes : des rides en cercle autour du creux où dort le ver
    let q = (x - PIT.x).hypot(z - PIT.z);
    h += smooth(PIT.r, PIT.r - 1.5, q) * ((q * 2.6).cos() * 0.14 - 0.35 * smooth(3.0, 0.0, q));

    for (d, tall) in rocks(x, z) {
        h = lerp(h, tall + bumps * 1.5, step(d));
    }
    // plateau et butte du phare : une falaise, et une rampe là où passe la piste
    for (d, tall, across, reach) in [
        (plateau_d(x, z), RISE, (x - z).abs() / 2f64.sqrt(), 3.0),
        (beacon_d(x, z), BEACON.y, ((x - BEACON.x) * 0.684 - (z - BEACON.z) * -0.729).abs(), 3.0),
    ] {
        let on = smooth(2.1, 1.5, across) * smooth(reach + 2.4, reach + 1.6, d.abs()) * if tall == RISE || (x - BEACON.x) < 0.0 { 1.0 } else { 0.0 };
        h = lerp(h, tall + bumps * 0.3, lerp(step(d), clamp01(0.5 - d / (reach * 2.0)), on));
    }

    let w = water_d(x, z);
    h = lerp(h, 0.04 + bumps * 0.2, smooth(2.4, 0.4, w));
    h - 0.85 * smooth(0.25, -0.8, w)
}

// ------------------------------------------------------------------ couleurs

pub mod c {
    pub const SAND: &str = "#f2cf96";
    pub const SAND2: &str = "#e3b478";
    pub const CLAY: &str = "#e6b283";
    pub const CLAY2: &str = "#d2966a";
    pub const CLAY3: &str = "#f3d3a4";
    pub const STONE: &str = "#dcbb8c";
    pub const STONE2: &str = "#bf9670";
    pub const STONE3: &str = "#f0d9ae";
    pub const ROCK: &str = "#c98a62";
    pub const ROCK2: &str = "#a5685a";
    pub const WHITE: &str = "#fff4e2";
    pub const RED: &str = "#d8473f";
    pub const BLUE: &str = "#3f86b8";
    pub const TEAL: &str = "#38a7a0";
    pub const PLUM: &str = "#7a4f98";
    pub const DARK: &str = "#33283f";
    pub const IRON: &str = "#575a72";
    pub const WOOD: &str = "#94603f";
    pub const WOOD2: &str = "#6d4433";
    pub const WOOD3: &str = "#c08a57";
    pub const ROPE: &str = "#d9b27c";
    pub const SKIN: &str = "#d99a6c";
    pub const BONE: &str = "#f6ecd4";
    pub const BONE2: &str = "#dccbab";
    pub const GOLD: &str = "#ffcf55";
    pub const GOLD2: &str = "#e2a033";
    pub const EMBER: &str = "#ffa84a";
    pub const LEAF: &str = "#7fb254";
    pub const LEAF2: &str = "#5a9150";
    pub const LEAF3: &str = "#a9cc6c";
    pub const CACTUS: &str = "#5fa06a";
    pub const CACTUS2: &str = "#478a62";
    pub const MAGIC: &str = "#6fe6f0";
    pub const WATER: &str = "#2596c4";
    pub const WATER2: &str = "#5fcbe0";
    pub const FOAM: &str = "#f3ffff";
}

/// La lumière du phare de Whale Bay, un peu plus chaude.
pub fn style() -> Style {
    Style {
        size: R, wide: R / S, below: 6.5, hover: 0.0, middle: 0.0, pitch: 0.56, ink: 0.034, ink_color: "#2a1a34", ramp: [0.14, 0.05, 0.78],
        tint: "#9083b4", key: "#fff0d6", fill: "#4c4668", light: 0.14, paint: 0.24, rim: ("#ffd9a8", 0.5), glow: 1.25, sun: [-0.24, 0.72, 0.68],
        beams: 0.3, pool: 1.4, soul: ["#ffd98a", "#fff6da"], hatch: [0.0, 0.0],
        line: ("#ffffff", 0.03),
        air: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une piste ne va ni dans l'eau, ni contre une falaise.
    #[test]
    fn roads_can_be_walked() {
        for (line, _) in ROADS {
            for [x, z] in spline(line, line.len() * 40) {
                if edge_d(x, z) > 0.5 {
                    assert!(water_d(x, z) > 0.0, "la piste entre dans l'eau en {x:.1} {z:.1}");
                    assert!(slope(x, z) < 1.0, "la piste est trop raide en {x:.1} {z:.1} : {:.2}", slope(x, z));
                }
            }
        }
    }
}
