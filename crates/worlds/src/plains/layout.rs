//! Le plan de la zone. Relief, routes, rivière, lieux : textures, modèles, forêts et marche lisent ce fichier.
//!
//! Vue du départ, la caméra regarde vers −x −z : le bas de l'écran est le coin (+x, +z), le haut le coin (−x, −z).
//!
//! ```text
//!                      portail
//!                  ARÈNE DU BOSS          (plateau, falaise)
//!            donjon                carcasse        tour en ruine
//!                 rampe                       camp gobelin
//!   moulin ———————— CARREFOUR ———————————————     |
//!   ~~~ lac ~~~~~~~~~ pont ~~~~~~~~~~~~~~~~~~~~ gué ~~~~ cascade
//!   cimetière   cercle de pierres     prairie aux slimes
//!                      CAMPEMENT
//!                          entrée
//! ```

pub use pixel_engine::math::*;
use pixel_engine::geometry::spline;
use std::sync::LazyLock;

/// Demi-largeur de la zone.
pub const R: f64 = 28.0;
pub const WATER_Y: f64 = -0.34;
/// Hauteur du plateau de l'arène.
pub const RISE: f64 = 2.7;
/// Bassin sous la cascade, dans la tranche du bloc.
pub const POOL_Y: f64 = -3.0;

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
pub const CAMP: Site = site(18.0, 17.2, 6.2, 0.1);
pub const CROSS: Site = site(0.0, 0.0, 2.2, 0.1);
pub const FARM: Site = site(-12.6, 1.2, 3.4, 0.1);
pub const CIRCLE: Site = site(-4.5, 20.8, 3.3, 1.0);
pub const GRAVES: Site = site(-18.0, 23.8, 2.6, 0.15);
pub const GOBLINS: Site = site(14.6, -13.6, 4.4, 0.2);
pub const TOWER: Site = site(21.8, -22.0, 3.0, 1.5);
pub const BONES: Site = site(6.3, -20.8, 3.6, 0.0);
pub const ARENA: Site = site(-18.4, -18.4, 6.6, RISE);
pub const PORTAL: [f64; 2] = [-24.6, -24.6];
pub const SITES: [&Site; 9] = [&CAMP, &CROSS, &FARM, &CIRCLE, &GRAVES, &GOBLINS, &TOWER, &BONES, &ARENA];

pub const HOUSE: [f64; 2] = [13.4, 13.6];
/// Là où la visite commence.
pub const START: [f64; 2] = [21.6, 20.6];
pub const WAYPOINTS: [[f64; 2]; 2] = [[22.6, 17.4], [-1.9, 2.3]];

/// Champs de blé : milieu et demi-côtés.
pub const FIELDS: [[f64; 4]; 2] = [[-19.6, 3.6, 3.2, 2.7], [-10.6, 5.6, 2.4, 1.3]];
pub fn field_d(x: f64, z: f64) -> f64 {
    FIELDS.iter().map(|[a, b, w, d]| ((x - a).abs() - w).max((z - b).abs() - d)).fold(f64::INFINITY, f64::min)
}

// ------------------------------------------------------------------ routes et eau

/// Routes : points de passage, demi-largeur. La première mène de l'entrée au portail.
const ROADS: [(&[[f64; 2]], f64); 9] = [
    (
        &[[32.0, 23.8], [25.5, 22.2], [19.5, 20.8], [13.5, 18.8], [9.0, 15.6], [5.6, 11.8], [3.2, 8.5], [1.6, 5.0], [0.0, 0.8], [-3.6, -3.6], [-8.4, -8.2], [-12.5, -12.5], [-18.4, -18.4], [-24.6, -24.6]],
        0.8,
    ),
    (&[[13.5, 18.8], [12.7, 17.4], [12.6, 15.8]], 0.4),
    (&[[0.0, 0.8], [-5.0, 1.6], [-9.0, 0.4], [-12.6, 1.8], [-15.6, 6.4], [-17.4, 9.6]], 0.5),
    (&[[5.6, 11.8], [2.6, 15.6], [-1.0, 18.4], [-4.5, 20.8], [-10.0, 23.4], [-18.0, 23.8]], 0.45),
    // la boucle : du campement au camp gobelin par le gué
    (&[[19.5, 20.8], [21.4, 14.0], [21.2, 7.0], [17.8, 1.4], [16.8, -2.6], [16.0, -7.4], [14.6, -12.0]], 0.5),
    (&[[0.0, 0.8], [5.4, -2.6], [9.6, -7.4], [14.6, -12.0]], 0.6),
    (&[[14.6, -12.0], [18.6, -16.6], [21.0, -20.6]], 0.45),
    (&[[-3.6, -3.6], [-1.8, -10.0], [1.8, -15.6], [5.6, -19.0]], 0.5),
    (&[[-1.8, -10.0], [-2.6, -15.6], [-4.9, -19.6]], 0.45),
];
const RIVER: &[[f64; 2]] = &[[-19.0, 15.6], [-12.6, 11.8], [-6.0, 8.8], [1.6, 5.0], [8.0, 2.8], [13.0, -0.8], [16.8, -2.6], [22.0, -3.4], [28.0, -4.1], [33.0, -4.6]];
const LAKE: [f64; 4] = [-19.4, 15.6, 5.8, 4.8];
pub const LAKE_MID: [f64; 2] = [LAKE[0], LAKE[1]];
pub const ISLAND: [f64; 2] = [-20.6, 16.0];
/// Endroit où la rivière quitte la zone.
pub const FALL_Z: f64 = -4.1;

/// Passages au-dessus de l'eau : début, fin, demi-largeur.
pub struct Deck {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub half: f64,
    /// Hauteur au bord et bosse au milieu.
    pub y: f64,
    pub arch: f64,
}
pub const BRIDGE: Deck = Deck { from: [2.75, 7.7], to: [0.55, 2.4], half: 0.95, y: 0.08, arch: 0.42 };
pub const PIER: Deck = Deck { from: [-17.6, 10.0], to: [-19.7, 15.0], half: 0.5, y: 0.1, arch: 0.0 };
pub const FORD: Deck = Deck { from: [17.0, -0.9], to: [16.7, -4.4], half: 0.6, y: -0.18, arch: 0.0 };
impl Deck {
    /// Où tombe un point : avancée de 0 à 1, écart au milieu.
    fn along(&self, x: f64, z: f64) -> (f64, f64) {
        let (dx, dz) = (self.to[0] - self.from[0], self.to[1] - self.from[1]);
        let len2 = dx * dx + dz * dz;
        let (px, pz) = (x - self.from[0], z - self.from[1]);
        ((px * dx + pz * dz) / len2, ((px * dz - pz * dx) / len2.sqrt()).abs())
    }
    pub fn top(&self, t: f64) -> f64 {
        self.y + self.arch * (1.0 - (t * 2.0 - 1.0).powi(2))
    }
    fn at(&self, x: f64, z: f64) -> Option<f64> {
        let (t, off) = self.along(x, z);
        ((0.0..=1.0).contains(&t) && off < self.half).then(|| self.top(t))
    }
}
/// Hauteur du pont, du ponton ou du gué à cet endroit.
pub fn deck(x: f64, z: f64) -> Option<f64> {
    [&BRIDGE, &PIER, &FORD].into_iter().find_map(|d| d.at(x, z))
}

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
fn line_d(line: &[[f64; 2]], x: f64, z: f64) -> f64 {
    let mut best = f64::INFINITY;
    for w in line.windows(2) {
        let ([ax, az], [bx, bz]) = (w[0], w[1]);
        let (dx, dz) = (bx - ax, bz - az);
        let t = clamp01(((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz));
        best = best.min((x - ax - dx * t).hypot(z - az - dz * t));
    }
    best
}
static ROAD: LazyLock<Field> = LazyLock::new(|| {
    let lines: Vec<_> = ROADS.iter().map(|(p, half)| (spline(p, p.len() * 6), half)).collect();
    Field::new(|x, z| lines.iter().map(|(l, half)| line_d(l, x, z) - *half).fold(f64::INFINITY, f64::min))
});
static WATER: LazyLock<Field> = LazyLock::new(|| {
    let river = spline(RIVER, RIVER.len() * 6);
    Field::new(|x, z| {
        let wobble = (noise(x * 0.9 + 4.0, z * 0.9) - 0.5) * 0.45;
        let [lx, lz, rx, rz] = LAKE;
        let (dx, dz) = ((x - lx) / rx, (z - lz) / rz);
        let a = dz.atan2(dx);
        let lake = (dx.hypot(dz) - 1.0 - 0.05 * (3.0 * a).sin() - 0.04 * (5.0 * a + 1.0).sin()) * rz;
        let island = 1.5 - (x - ISLAND[0]).hypot(z - ISLAND[1]);
        (line_d(&river, x, z) - 1.35 + wobble).min(lake).max(island + wobble * 0.4)
    })
});
static HEIGHT: LazyLock<Field> = LazyLock::new(|| Field::new(relief));

/// Distance au bord de la route la plus proche ; négative dessus.
pub fn road_d(x: f64, z: f64) -> f64 {
    ROAD.at(x, z)
}
/// Distance à la rive ; négative dans l'eau.
pub fn water_d(x: f64, z: f64) -> f64 {
    WATER.at(x, z)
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

const PLATEAU: [f64; 2] = [-22.0, -22.0];
fn plateau_r(a: f64) -> f64 {
    15.0 + 0.8 * (5.0 * a + 1.0).sin()
}
/// Distance à la falaise ; négative sur le plateau.
pub fn plateau_d(x: f64, z: f64) -> f64 {
    let (dx, dz) = (x - PLATEAU[0], z - PLATEAU[1]);
    dx.hypot(dz) - plateau_r(dz.atan2(dx))
}
/// Point au pied de la falaise dans la direction `a`, à `out` unités devant elle.
pub fn cliff(a: f64, out: f64) -> [f64; 2] {
    let r = plateau_r(a) + out;
    [PLATEAU[0] + a.cos() * r, PLATEAU[1] + a.sin() * r]
}
/// Direction de la bouche du donjon.
pub const DUNGEON: f64 = 0.14;

fn relief(x: f64, z: f64) -> f64 {
    let bumps = (fbm(x * 0.7 + 20.0, z * 0.7 + 11.0) - 0.45) * 0.3;
    let mut h = ((fbm(x * 0.13 + 31.0, z * 0.13 + 17.0) - 0.42) * 2.6).max(-0.1) + bumps;
    let mut calm = 1.0;
    for s in SITES {
        let k = smooth(s.r + 3.0, s.r - 0.6, (x - s.x).hypot(z - s.z));
        if s.y < RISE {
            h = lerp(h, s.y, k);
        }
        calm *= 1.0 - k;
    }
    h = lerp(h, 0.08 + bumps * 0.3, smooth(0.5, -1.0, field_d(x, z)));

    // le plateau : une falaise, et une rampe là où passe la route
    let p = plateau_d(x, z);
    let across = (x - z).abs() / 2f64.sqrt();
    let on_ramp = smooth(2.2, 1.6, across) * smooth(5.0, 4.0, p.abs());
    let climb = lerp(smooth(0.3, -0.3, p), smooth(2.7, -2.7, p), on_ramp);
    h = lerp(h, RISE + bumps * 1.2 * calm, climb);

    let w = water_d(x, z);
    h = lerp(h, 0.02 + bumps * 0.2, smooth(2.0, 0.3, w));
    h - 0.85 * smooth(0.22, -0.7, w)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La route ne traverse l'eau que là où l'on peut passer.
    #[test]
    fn roads_cross_water_on_decks() {
        for (line, _) in ROADS {
            for [x, z] in spline(line, line.len() * 40) {
                if x.abs() < R && z.abs() < R && water_d(x, z) < -0.05 {
                    assert!(deck(x, z).is_some(), "la route entre dans l'eau en {x:.1} {z:.1}");
                }
            }
        }
    }
}
