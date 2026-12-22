//! Textures et sprites, dessinés par le code.

use super::layout::*;
use pixel_engine::color::hex;
use pixel_engine::texture::*;

const TOP: [&str; 4] = ["#4a3f3a", "#5f5147", "#786655", "#937f66"];
const BARE: [&str; 2] = ["#3a3230", "#4b413c"];
/// Couches de terre, de haut en bas.
const LAYERS: [[&str; 3]; 3] = [["#4a3a34", "#5f4a40", "#775c4c"], ["#5a4e55", "#6d6068", "#81737a"], ["#33304a", "#403c5a", "#4f4a6c"]];

fn pick(palette: &[&str], v: f64) -> Rgb {
    let n = palette.len() as f64;
    hex(palette[clamp((v * n).floor(), 0.0, n - 1.0) as usize])
}

/// Le sol vu de dessus.
pub fn ground_texture() -> TextureRef {
    let n = (S * 2.0 * TEXEL) as i64;
    make(n, n, Options::SURFACE, |t| {
        t.fill(|i, j| {
            let (x, z, h) = ((i + 0.5) / TEXEL - S, (j + 0.5) / TEXEL - S, hash2(i, j));
            if hero_d(x, z) < 0.2 {
                pick(&BARE, h)
            } else {
                pick(&TOP, fbm(x * 0.8, z * 0.8) * 1.3 - 0.2 + (h - 0.5) * 0.2)
            }
        });
    })
}

/// Un côté du bloc. Le dessin en fait le tour : les couches se rejoignent à chaque coin.
pub fn side_texture(face: usize) -> TextureRef {
    let face = face as f64;
    make((S * 2.0 * TEXEL) as i64, (H * TEXEL) as i64, Options::SURFACE, |t| {
        t.fill(|i, j| {
            let p = face * S * 2.0 + (i + 0.5) / TEXEL;
            let a = (p / (S * 8.0)) * PI * 2.0;
            let d = (j + 0.5) / TEXEL + (a * 3.0).sin() * 0.18 + (a * 8.0).sin() * 0.09;
            let layer = if d < 1.3 { 0 } else if d < 2.6 { 1 } else { 2 };
            pick(&LAYERS[layer], noise(p * 1.4, d * 3.3) * 0.7 + noise(p * 3.9, d * 6.5) * 0.3 + (hash2(i + face * 211.0, j) - 0.5) * 0.3)
        });
    })
}

/// Seize cases de 16 × 16 ; y monte depuis le sol.
pub mod sprite {
    pub const TUFT: usize = 0;
    pub const BLOOM: usize = 1;
    pub const DRIP: usize = 13;
    pub const DRIP2: usize = 14;
}
pub fn sprite_texture() -> TextureRef {
    sprite_atlas(
        |t| {
            let mut c = t.cell(sprite::TUFT);
            for (x, h) in [(3, 7), (7, 11), (11, 8)] {
                for y in 0..h {
                    c.p((x + (y * 2 > h) as i32) as f64, y as f64, if y > h - 3 { "#c9b98a" } else { "#8a7a5c" });
                }
            }
            let mut c = t.cell(sprite::BLOOM);
            c.stem_of(7.0, 9.0, "#6f7a55", "#4c563c");
            c.disc(7.0, 11.0, 2.0, "#8a3a4a", "#c25a62", "#ee9a90");
            for id in [sprite::DRIP, sprite::DRIP2] {
                let mut c = t.cell(id);
                for x in 0..16 {
                    let h = 3.0 + (hash2((x + id * 37) as f64, 6.0) * 9.0).floor();
                    for y in 0..h as i32 {
                        c.p(x as f64, 15.0 - y as f64, if (y as f64) < h * 0.5 { "#786655" } else { "#4a3f3a" });
                    }
                }
            }
        },
        |_, _| {}, // pas de dessin plus fin quand on s'approche
    )
}

/// Feuillages : cinq tons par plante, du sombre au clair.
pub mod ramp {
    pub const LEAF: usize = 0;
}
pub const RAMPS: [[&str; 5]; 1] = [["#2c3a2c", "#41543a", "#5d734a", "#82965c", "#b0bd7c"]];
