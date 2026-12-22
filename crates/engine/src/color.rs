//! Couleurs : écrites en hexadécimal (`#rrggbb`), calculées en linéaire.

/// Couleur linéaire. Les composantes peuvent dépasser 1 pour les matières qui brillent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}

/// Octets sRGB d'une couleur écrite `#rrggbb`.
pub fn hex(s: &str) -> [f64; 3] {
    let v = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or_else(|_| panic!("couleur invalide : {s}"));
    [(v >> 16 & 255) as f64, (v >> 8 & 255) as f64, (v & 255) as f64]
}

/// sRGB vers linéaire, avec les constantes exactes de Three.js.
pub fn to_linear(c: f64) -> f64 {
    if c < 0.04045 {
        c * 0.0773993808
    } else {
        (c * 0.9478672986 + 0.0521327014).powf(2.4)
    }
}

impl Color {
    pub const WHITE: Color = Color { r: 1.0, g: 1.0, b: 1.0 };
    pub fn new(r: f64, g: f64, b: f64) -> Self {
        Self { r, g, b }
    }
    pub fn times(self, k: f64) -> Self {
        Self { r: self.r * k, g: self.g * k, b: self.b * k }
    }
    pub fn lerp(self, o: Color, t: f64) -> Self {
        Self { r: self.r + (o.r - self.r) * t, g: self.g + (o.g - self.g) * t, b: self.b + (o.b - self.b) * t }
    }
    pub fn f32(self) -> [f32; 3] {
        [self.r as f32, self.g as f32, self.b as f32]
    }
}

impl From<&str> for Color {
    fn from(s: &str) -> Self {
        let [r, g, b] = hex(s);
        Color { r: to_linear(r / 255.0), g: to_linear(g / 255.0), b: to_linear(b / 255.0) }
    }
}
impl From<[f64; 3]> for Color {
    fn from([r, g, b]: [f64; 3]) -> Self {
        Color { r, g, b }
    }
}

/// Couleur qui brille d'elle-même (`k` > 1 déclenche le halo).
pub fn glow_color(c: &str, k: f64) -> Color {
    Color::from(c).times(k)
}
