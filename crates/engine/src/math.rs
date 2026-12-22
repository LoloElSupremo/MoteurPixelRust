//! Maths partagées et mesures communes à tous les blocs (1 unité ≈ 16 texels).
//!
//! Les générateurs aléatoires et les bruits reproduisent au bit près ceux du projet d'origine :
//! c'est ce qui place chaque feuille, chaque tuile et chaque caillou au même endroit.

/// Demi-largeur du bloc.
pub const S: f64 = 5.75;
/// Épaisseur du bloc sous la pelouse.
pub const H: f64 = 4.25;
/// Texels par unité.
pub const TEXEL: f64 = 16.0;
pub const PI: f64 = std::f64::consts::PI;

pub fn clamp(x: f64, a: f64, b: f64) -> f64 {
    b.min(a.max(x))
}
pub fn clamp01(x: f64) -> f64 {
    clamp(x, 0.0, 1.0)
}
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
/// Transition douce de 0 à 1 entre `a` et `b` (accepte `a > b`).
pub fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = clamp01((x - a) / (b - a));
    t * t * (3.0 - 2.0 * t)
}
/// Signe à la JavaScript : 0 pour 0.
pub fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}
/// Arrondi à la JavaScript : les demis vont vers le haut.
pub fn round(x: f64) -> f64 {
    (x + 0.5).floor()
}
pub fn hypot(x: f64, y: f64) -> f64 {
    x.hypot(y)
}

/// Générateur pseudo-aléatoire à graine (mulberry32).
#[derive(Clone, Debug)]
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(seed)
    }
    /// Nombre suivant dans `[0, 1)`.
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let a = self.0;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
    /// Entier dans `0..n`.
    pub fn index(&mut self, n: usize) -> usize {
        ((self.next() * n as f64) as usize).min(n - 1)
    }
    /// Élément au hasard.
    pub fn pick<T: Copy>(&mut self, list: &[T]) -> T {
        list[self.index(list.len())]
    }
    /// Trois angles au hasard dans `[0, 3)`, pour les pierres.
    pub fn turn3(&mut self) -> [f64; 3] {
        [self.next() * 3.0, self.next() * 3.0, self.next() * 3.0]
    }
}

/// Valeur aléatoire stable d'une case de grille, dans `[0, 1)`.
pub fn hash2(x: f64, y: f64) -> f64 {
    let (x, y) = (x as i64 as i32, y as i64 as i32);
    let mut h = x.wrapping_mul(374761393).wrapping_add(y.wrapping_mul(668265263));
    h = (h ^ ((h as u32) >> 13) as i32).wrapping_mul(1274126177);
    ((h ^ ((h as u32) >> 16) as i32) as u32) as f64 / 4294967296.0
}

/// Bruit de valeur lissé.
pub fn noise(x: f64, y: f64) -> f64 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (u, v) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    lerp(
        lerp(hash2(xi, yi), hash2(xi + 1.0, yi), u),
        lerp(hash2(xi, yi + 1.0), hash2(xi + 1.0, yi + 1.0), u),
        v,
    )
}

/// Trois octaves de bruit.
pub fn fbm(x: f64, y: f64) -> f64 {
    noise(x, y) * 0.55 + noise(x * 2.1 + 7.0, y * 2.1 + 3.0) * 0.3 + noise(x * 4.3 + 1.0, y * 4.3 + 9.0) * 0.15
}

#[cfg(test)]
mod tests {
    use super::*;

    // Valeurs relevées dans le projet d'origine (Node 22).
    #[test]
    fn same_numbers_as_the_original() {
        include!("math_reference.in");
    }
}
