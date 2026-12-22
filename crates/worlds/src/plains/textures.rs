//! Textures et sprites de la plaine, tous dessinés par le code.

use super::layout::*;
use pixel_engine::color::hex;
use pixel_engine::texture::*;
use std::sync::Arc;

fn pick(palette: &[&str], v: f64) -> Rgb {
    hex(palette[clamp(v.floor(), 0.0, palette.len() as f64 - 1.0) as usize])
}

const LUSH: [&str; 5] = ["#2f6a3e", "#3f8042", "#559a44", "#72b04a", "#93c552"];
const DRY: [&str; 5] = ["#5a7d38", "#789440", "#97ab49", "#b6bf57", "#cfcf6c"];
const DIRT: [&str; 4] = ["#80593f", "#976c49", "#ab8156", "#bd9665"];
const SAND: [&str; 3] = ["#8d7757", "#a89067", "#c2ab7c"];
const MUD: [&str; 3] = ["#2c4b4c", "#38605a", "#54786a"];
const SOIL: [&str; 3] = ["#5b4030", "#6f5038", "#846243"];
const SLAB: [&str; 4] = ["#7d7683", "#8f8793", "#a29aa2", "#b3abb0"];

/// Un dallage usé : `None` là où l'herbe a repris le dessus.
fn slabs(x: f64, z: f64, h: f64, worn: f64) -> Option<Rgb> {
    let row = (z / 0.5).floor();
    let u = x / 0.7 + (row % 2.0) * 0.5;
    let (fu, fz) = (u - u.floor(), z / 0.5 - row);
    let id = hash2(u.floor() + 300.0, row + 300.0);
    if fbm(x * 0.8 + 50.0, z * 0.8 + 9.0) + (id - 0.5) * 0.25 < worn {
        return None;
    }
    let joint = !(0.09..=0.95).contains(&fu) || !(0.12..=0.92).contains(&fz);
    Some(if joint { hex("#5b5a50") } else { pick(&SLAB, id * 3.2 + (h - 0.5) * 0.9 + if fz < 0.3 { 0.5 } else { 0.0 }) })
}

/// Le sol vu de dessus. `shade` : ombre peinte sous les arbres et contre les murs, de 0 à 1.
pub fn ground_texture(shade: &Field) -> TextureRef {
    let n = (R * 2.0 * TEXEL) as i64;
    make(n, n, Options { up: 2, ..Options::SURFACE }, |t| {
        t.fill(|i, j| {
            let (x, z) = ((i + 0.5) / TEXEL - R, (j + 0.5) / TEXEL - R);
            let h = hash2(i, j);
            let fine = noise(x * 4.0, z * 4.0);
            // deux herbes : grasse près de l'eau, blonde sur les hauteurs
            let gold = fbm(x * 0.16 + 60.0, z * 0.16 + 40.0) + smooth(5.0, 0.0, water_d(x, z)) * -0.25 + (h - 0.5) * 0.12;
            let tone = (fbm(x * 0.6 + 3.0, z * 0.6 + 5.0) - 0.2) * 7.5 + (h - 0.5) * 0.9;
            let mut c = pick(if gold > 0.53 { &DRY } else { &LUSH }, tone);

            let rd = road_d(x, z) + (fine - 0.5) * 0.5 + (noise(x * 1.3, z * 1.3) - 0.5) * 0.4;
            if rd < 0.0 {
                c = pick(&DIRT, 1.0 + (noise(x * 3.0, z * 3.0) - 0.3) * 3.2 + (h - 0.5));
                if (noise(x * 1.7 + 9.0, z * 1.7) > 0.72 && rd > -0.45) || h > 0.985 {
                    c = pick(&LUSH, 1.0 + h * 2.0); // touffes au milieu de la route
                }
            } else if rd < 0.1 {
                c = hex(LUSH[0]);
            }
            let f = field_d(x, z) + (fine - 0.5) * 0.2;
            if f < 0.0 {
                c = pick(&SOIL, (((x * 2.6 + 80.0) % 1.0) * 1.8 + h * 1.2).min(2.9));
            }
            // place du campement, carrefour, cercle de pierres, arène
            for (s, r, worn) in [(&CAMP, 3.4, 0.36), (&CROSS, 1.9, 0.4), (&CIRCLE, 2.6, 0.42), (&TOWER, 2.6, 0.4)] {
                let d = (x - s.x).hypot(z - s.z) + (fine - 0.5) * 0.7;
                if d < r {
                    if let Some(s) = slabs(x, z, h, worn + smooth(r - 1.2, r, d) * 0.2) {
                        c = s;
                    }
                }
            }
            let d = (x - ARENA.x).hypot(z - ARENA.z);
            if d < ARENA.r - 0.3 + (fine - 0.5) * 0.5 {
                c = arena(x, z, d, h);
            }
            let w = water_d(x, z) + (noise(x * 5.0, z * 5.0) - 0.5) * 0.2;
            if w < 0.26 {
                c = pick(&SAND, h * 1.7 + fine * 1.8);
            }
            if w < -0.06 {
                c = pick(&MUD, 2.4 + w * 2.4 + h * 0.8);
            }
            // pied de falaise
            let foot = 1.0 - 0.3 * smooth(0.9, 0.2, plateau_d(x, z).abs());
            let ao = (1.0 - 0.62 * clamp01(shade.at(x, z))) * foot;
            let ao = round(ao * 9.0 + (h - 0.5) * 0.7) / 9.0;
            [c[0] * ao.powf(1.25), c[1] * ao, c[2] * ao.powf(0.75)]
        });
    })
}

/// Le sol de l'arène : des anneaux de dalles autour d'une étoile gravée.
fn arena(x: f64, z: f64, d: f64, h: f64) -> Rgb {
    let a = (z - ARENA.z).atan2(x - ARENA.x) + PI;
    let ring = (d / 0.8).floor();
    let n = (ring * 6.0 + 4.0).max(6.0);
    let u = a / (PI * 2.0) * n + ring * 0.37;
    let (fu, fd) = (u - u.floor(), d / 0.8 - ring);
    let id = hash2(u.floor().rem_euclid(n) + 700.0, ring + 40.0);
    let width = d.max(0.6) * PI * 2.0 / n;
    if fd < 0.09 || fu * width < 0.08 {
        return hex("#4c4654");
    }
    if fbm(x * 1.1 + 5.0, z * 1.1 + 70.0) + (id - 0.5) * 0.3 < 0.34 {
        return pick(&LUSH, 0.6 + h * 2.4); // mousse
    }
    // l'étoile
    let star = (a * 4.0).cos().abs().powf(0.6) * 2.6 + 1.2;
    if (d - star).abs() < 0.1 || (d - 4.3).abs() < 0.08 {
        return hex("#c9a85c");
    }
    pick(&SLAB, id * 3.4 + (h - 0.5) * 0.9)
}

/// Paroi de la falaise : bancs de pierre fendus, qui se répètent tous les quatre mètres.
pub fn cliff_texture() -> TextureRef {
    const P: f64 = 64.0;
    make(64, 64, Options::TILING, |t| {
        t.fill(|i, j| {
            let wave = ((i / P * PI * 2.0).sin() * 1.6 + (i / P * PI * 6.0).sin()).round();
            let y = (j + wave).rem_euclid(P);
            let (bank, in_bank) = ((y / 10.67).floor(), y % 10.67);
            let shift = hash2(bank, 3.0) * P;
            let wide = 9.0 + (hash2(bank, 8.0) * 3.0).floor() * 3.5;
            let n = (P / wide).round();
            let u = (i + shift).rem_euclid(P) / P * n;
            let id = hash2(u.floor() + 20.0, bank + 20.0);
            let side = (u - u.floor()) * P / n;
            if in_bank < 1.0 {
                return hex("#4e4654");
            }
            if side < 1.0 {
                return hex("#5a5160");
            }
            let light = if in_bank < 2.6 { 1.3 } else if in_bank > 8.6 { -0.8 } else { 0.0 };
            pick(&["#5f5563", "#74697a", "#8a7e8a", "#a19599", "#b8aca8"], 1.2 + id * 1.6 + light + (hash2(i, j) - 0.5) * 0.9)
        })
    })
}

/// Données de l'eau : r, distance à la rive ; g, bruit qui se répète ; b, courant.
pub fn water_texture() -> TextureRef {
    const PER: f64 = 8.0;
    const P: f64 = 98.0;
    let n = R * 2.0 * PER;
    let wrap = |x: f64, y: f64| {
        let (xi, yi) = (x.floor(), y.floor());
        let (u, v) = (smooth(0.0, 1.0, x - xi), smooth(0.0, 1.0, y - yi));
        let q = |a: f64, b: f64| hash2(a % P, b % P + 500.0);
        lerp(lerp(q(xi, yi), q(xi + 1.0, yi), u), lerp(q(xi, yi + 1.0), q(xi + 1.0, yi + 1.0), u), v)
    };
    let t = make(n as i64, n as i64, Options { srgb: false, repeat: true, ..Options::PLAIN }, |t| {
        t.fill(|i, j| {
            let (x, z) = ((i + 0.5) / PER - R, (j + 0.5) / PER - R);
            [clamp01(-water_d(x, z) / 1.5) * 255.0, wrap(i / n * P, j / n * P) * 255.0, smooth(-14.0, -9.0, x) * 255.0]
        });
    });
    let mut t = Arc::into_inner(t).expect("texture neuve");
    t.smooth = true;
    Arc::new(t)
}

/// Sprites propres à la plaine ; le reste vient du jardin.
pub mod sprite {
    pub const WHEAT: usize = 0;
    pub const WHEAT2: usize = 1;
    pub const TALL: usize = 2;
    pub const TALL2: usize = 3;
    pub const POPPY: usize = 4;
    pub const CORNFLOWER: usize = 5;
    pub const THISTLE: usize = 6;
    pub const CLOVER: usize = 7;
    pub const STUBBLE: usize = 8;
}
pub fn sprite_texture() -> TextureRef {
    sprite_atlas(draw, |_, _| {})
}
fn draw(t: &mut Atlas) {
    for (id, tilt) in [(sprite::WHEAT, 0.0), (sprite::WHEAT2, 1.0)] {
        let mut c = t.cell(id);
        for (x, h) in [(1., 11.), (4., 13.), (6., 10.), (9., 14.), (11., 11.), (14., 12.)] {
            c.stem_of(x, h - 4., "#e8bc52", "#b8953e");
            for k in 0..5 {
                let (y, k2) = (h - 4. + k as f64, k % 2);
                let lean = if k > 2 { tilt } else { 0. };
                c.p(x + lean, y, if k2 == 0 { "#ffe27a" } else { "#f2c04a" });
                c.p(x + lean + if k2 == 0 { 1. } else { -1. }, y, if k2 == 0 { "#e0a83c" } else { "#fff0a4" });
            }
        }
    }
    for (id, seed) in [(sprite::TALL, 3.0), (sprite::TALL2, 17.0)] {
        let mut c = t.cell(id);
        for b in 0..8 {
            let b = b as f64;
            let h = 7. + (hash2(b, seed) * 8.).floor();
            let lean = (hash2(b + 40., seed) - 0.5) * 6.;
            let mut y = 0.;
            while y < h {
                let x = round(1. + b * 1.9 + lean * (y / 14f64).powf(1.6));
                c.p(x, y, if y > h - 3. { "#e2d58a" } else if y > h * 0.55 { "#b9bd5c" } else if y > 2. { "#86a045" } else { "#5a7d38" });
                y += 1.;
            }
        }
    }
    let mut c = t.cell(sprite::POPPY);
    for (x, h) in [(3., 7.), (8., 10.), (12., 6.)] {
        c.stem_of(x, h, "#5f9048", "#3b7a42");
        for (a, b, k) in [(-1., 0., "#d8322f"), (0., 0., "#3a1c24"), (1., 0., "#b3232f"), (-1., 1., "#ff6a4c"), (0., 1., "#ef4438"), (1., 1., "#d8322f"), (0., 2., "#ff8a68")] {
            c.p(x + a, h + b, k);
        }
    }
    let mut c = t.cell(sprite::CORNFLOWER);
    for (x, h) in [(4., 8.), (9., 6.), (12., 10.)] {
        c.stem_of(x, h, "#6d9a5a", "#3b7a42");
        for (a, b, k) in [(-1., 1., "#7f9bff"), (0., 0., "#4a63d8"), (1., 1., "#5c78ee"), (0., 1., "#8a5ad0"), (-1., 0., "#5c78ee"), (1., 0., "#4a63d8"), (0., 2., "#a9bcff")] {
            c.p(x + a, h + b, k);
        }
    }
    let mut c = t.cell(sprite::THISTLE);
    for (x, h) in [(5., 9.), (10., 11.)] {
        c.stem_of(x, h, "#6f9a68", "#3f6a48");
        for y in [3., 6.] {
            c.p(x - 1., y, "#8ab37c");
            c.p(x + 1., y + 1., "#8ab37c");
        }
        c.disc(x, h, 1., "#4f7a50", "#6f9a68", "#8ab37c");
        for (a, k) in [(-1., "#d68af0"), (0., "#c066e0"), (1., "#9a48c0")] {
            c.p(x + a, h + 1., k);
            c.p(x + a, h + 2., k);
        }
        c.p(x, h + 3., "#efb8ff");
    }
    let mut c = t.cell(sprite::CLOVER);
    for (x, y) in [(2., 1.), (5., 3.), (8., 1.), (11., 3.), (13., 1.)] {
        c.p(x, y - 1., "#3b7a42");
        c.p(x - 1., y, "#5fa347");
        c.p(x + 1., y, "#4f9443");
        c.p(x, y + 1., "#ffffff");
        c.p(x + 1., y + 1., "#e6c8e0");
        c.p(x, y + 2., "#ffe8f6");
    }
    let mut c = t.cell(sprite::STUBBLE);
    for (x, h) in [(2., 4), (5., 5), (8., 3), (11., 5), (14., 4)] {
        for y in 0..h {
            c.p(x, y as f64, if y > 2 { "#e2c06a" } else { "#a8843e" });
        }
    }
}

/// Lignes de [`ramps`] ajoutées à celles du jardin.
pub mod ramp {
    pub const PINE: usize = 6;
    pub const GOLD: usize = 7;
    pub const RUST: usize = 8;
    pub const HEATHER: usize = 9;
}
pub fn ramps() -> Vec<[&'static str; 5]> {
    let mut all = crate::garden::textures::RAMPS.to_vec();
    all.extend([
        ["#17393f", "#20524a", "#2f6d50", "#4a8a55", "#78aa62"],
        ["#8a6a26", "#b88a2e", "#dcae3c", "#f0cb58", "#fbe48c"],
        ["#7a3a24", "#a9502a", "#d06e34", "#e89448", "#f8bc70"],
        ["#4c3a68", "#6d4c8c", "#9268b0", "#b58ad0", "#d8b6ea"],
    ]);
    all
}
