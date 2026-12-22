//! Textures et sprites du jardin, tous dessinés par le code.

use super::layout::*;
use pixel_engine::color::hex;
use pixel_engine::texture::*;
use std::sync::Arc;

type Pal<const N: usize> = [Rgb; N];
fn pal<const N: usize>(c: [&str; N]) -> Pal<N> {
    c.map(hex)
}
fn at<const N: usize>(p: &Pal<N>, v: f64) -> Rgb {
    p[clamp(v.floor(), 0.0, N as f64 - 1.0) as usize]
}

const GREENS: [&str; 5] = ["#2c6040", "#3b7a42", "#4f9443", "#6bad48", "#8cc250"];

/// La pelouse vue de dessus.
pub fn ground_texture() -> TextureRef {
    let n = (S * 2.0 * TEXEL) as i64;
    let greens = pal(GREENS);
    let dirt = pal(["#6b4a38", "#80593f", "#976c49", "#ab8156"]);
    let soil = pal(["#3d2a2b", "#4d3530", "#5e4236"]);
    let sand = pal(["#8d7757", "#a89067", "#c2ab7c"]);
    let mud = pal(["#2c4b4c", "#38605a", "#54786a"]);
    let petal = pal(["#f7b3c8", "#f08fb0", "#ffd6e0"]);
    make(n, n, Options::SURFACE, |t| {
        t.fill(|i, j| {
            let (x, z) = ((i + 0.5) / TEXEL - S, (j + 0.5) / TEXEL - S);
            let h = hash2(i, j);
            let mut c = at(&greens, (fbm(x * 0.75 + 3.0, z * 0.75 + 5.0) - 0.2) * 7.5 + (h - 0.5) * 0.9);
            let pd = path_d(x, z) + (noise(x * 4.0, z * 4.0) - 0.5) * 0.35;
            if pd < 0.0 {
                c = at(&dirt, 1.3 + (noise(x * 3.0, z * 3.0) - 0.3) * 3.0 + (h - 0.5));
            } else if pd < 0.1 {
                c = greens[0];
            }
            if bed_d(x, z) < 0.0 {
                c = at(&soil, ((x * 3.2 + 50.0) % 1.0) * 1.6 + h * 1.3);
            }
            let w = pond_d(x, z) + (noise(x * 5.0, z * 5.0) - 0.5) * 0.16;
            if w < 0.17 {
                c = at(&sand, h * 1.7 + noise(x * 4.0, z * 4.0) * 1.8);
            }
            if w < -0.1 {
                c = at(&mud, 2.4 + w * 4.0 + h * 0.8);
            }
            let (oak, cherry) = ((x - OAK.x).hypot(z - OAK.z), (x - CHERRY.x).hypot(z - CHERRY.z));
            if w > 0.17 && cherry < 1.9 * hash2(i + 91.0, j + 7.0).sqrt() && h > 0.8 {
                c = at(&petal, hash2(j, i) * 3.0);
            }
            // ombre de contact peinte
            let mut ao = 1.0 - 0.42 * (1.0 - smooth(-0.05, 0.5, house_d(x, z)));
            ao *= 1.0 - 0.38 * (1.0 - smooth(0.2, 1.0, oak));
            ao *= 1.0 - 0.32 * (1.0 - smooth(0.15, 0.7, cherry));
            ao = round(ao * 9.0 + (h - 0.5) * 0.7) / 9.0;
            [c[0] * ao.powf(1.25), c[1] * ao, c[2] * ao.powf(0.75)]
        });
    })
}

/// Couches de terre. `p` fait le tour du bloc, pour qu'elles se rejoignent à chaque coin.
fn strata(p: f64, y: f64, h: f64, half: f64) -> Rgb {
    let a = (p / (half * 8.0)) * PI * 2.0 * scale(half);
    let w = (a * 3.0 + 1.0).sin() * 0.17 + (a * 7.0).sin() * 0.1 + (a * 13.0 + 2.0).sin() * 0.06;
    let d = -y + w;
    let n = noise(p * 1.3, y * 3.1) * 0.7 + noise(p * 3.7, y * 6.0) * 0.3;
    let v = |band: f64| n + (h - 0.5) * 0.35 + band;
    let pick4 = |c: [&str; 4], band: f64| at(&pal(c), v(band) * 4.0);
    if d < 0.5 {
        at(&pal(["#3a2730", "#4b3233", "#5d3f38"]), v(0.0) * 3.0)
    } else if d < 1.4 {
        pick4(SOIL, (d - 0.5) / 0.9 * 0.3 - 0.12)
    } else if d < 1.5 {
        hex(SOIL[0])
    } else if d < 2.2 {
        pick4(["#93593f", "#ab6c48", "#c18455", "#d39c66"], (d * 15.0 + w * 9.0).sin() * 0.16)
    } else if d < 2.3 {
        hex(ROCK[0])
    } else if d < 3.4 {
        pick4(ROCK, (d * 7.0 + w * 12.0).sin() * 0.12)
    } else if d < 3.5 {
        hex(DEEP[0])
    } else {
        pick4(DEEP, 0.0)
    }
}
const SOIL: [&str; 4] = ["#6a4639", "#7f553f", "#946647", "#a87850"];
const ROCK: [&str; 4] = ["#5a5264", "#6b6273", "#7e7583", "#948b94"];
const DEEP: [&str; 4] = ["#38334a", "#453f58", "#544d67", "#655e77"];

/// Combien de fois le jardin tient dans la largeur d'un bloc.
fn scale(half: f64) -> f64 {
    round(half / S)
}
pub fn side_texture(face: usize) -> TextureRef {
    side_of(face, S)
}
/// Face d'un bloc de demi-largeur `half`, avec autant de détails au mètre.
pub fn side_of(face: usize, half: f64) -> TextureRef {
    let many = scale(half) as usize;
    let (wi, hi) = ((half * 2.0 * TEXEL) as i64, (H * TEXEL) as i64);
    let (w, hh) = (wi as f64, hi as f64);
    let f = face as f64;
    let mut r = Rng::new(100 + face as u32 * 17);
    make(wi, hi, Options::SURFACE, |t| {
        t.fill(|i, j| strata(f * half * 2.0 + (i + 0.5) / TEXEL, -(j + 0.5) / TEXEL, hash2(i + f * 200.0, j), half));
        // cailloux : trois tons, éclairés d'en haut à gauche
        for _ in 0..62 * many {
            let cx = r.next() * w;
            let cy = 10.0 + r.next().powf(0.8) * (hh - 14.0);
            let rx = 1.2 + r.next() * r.next() * 5.0;
            let ry = rx * (0.55 + r.next() * 0.3);
            let p = pal(if cy > 55.0 { DEEP } else { ROCK });
            let warm = if cy < 37.0 { 0.35 } else { 0.0 };
            for y in -(ry.ceil() as i64)..=ry.floor() as i64 {
                for x in -(rx.ceil() as i64)..=rx.floor() as i64 {
                    let (x, y) = (x as f64, y as f64);
                    if (x / rx).powi(2) + (y / ry).powi(2) > 1.0 {
                        continue;
                    }
                    let l = -(x / rx) * 0.5 - (y / ry) * 0.8;
                    let c = p[if l > 0.45 { 3 } else if l > -0.15 { 2 } else if l > -0.6 { 1 } else { 0 }];
                    t.set(cx + x, cy + y, mix(c, [178.0, 140.0, 110.0], warm));
                }
            }
        }
        // racines
        for _ in 0..13 * many {
            let mut x = r.next() * w;
            let mut y = 5.0;
            let len = 10.0 + r.next() * 20.0;
            let mut dir = (r.next() - 0.5) * 0.9;
            let mut s = 0.0;
            while s < len {
                dir = clamp(dir + (r.next() - 0.5) * 0.7, -1.1, 1.1);
                x += dir;
                y += 0.85;
                t.set(x, y, hex("#c49a6c"));
                if s < len * 0.55 {
                    t.set(x + 1.0, y, hex("#7d5640"));
                }
                s += 1.0;
            }
        }
        // éclats de minerai tout en bas
        for _ in 0..16 * many {
            let x = r.next() * w;
            let y = 40.0 + r.next() * (hh - 44.0);
            let c = hex(["#f2c45a", "#6fd6d0", "#b58af0"][r.index(3)]);
            t.set(x, y, c);
            if r.next() > 0.4 {
                t.set(x + 1.0, y, mul(c, 0.75));
            }
            if r.next() > 0.5 {
                t.set(x, y + 1.0, mul(c, 0.62));
            }
        }
        // une ammonite
        let fx = 24.0 + r.next() * (w - 48.0);
        let fy = 50.0 + r.next() * 8.0;
        let mut a = 0.0;
        while a < 15.0 {
            let q = 0.6 + a * 0.4;
            t.set(fx + f64::cos(a) * q, fy + f64::sin(a) * q, hex(if a % 0.8 < 0.4 { "#d8c9ae" } else { "#a8957f" }));
            a += 0.12;
        }
        // gazon qui déborde
        let greens = pal(GREENS);
        for i in 0..wi {
            let i = i as f64;
            let len = 4.0 + (noise((f * half * 2.0 + i / TEXEL) * 3.2, 4.0) * 6.0 + hash2(i, f) * 3.0).floor();
            for j in 0..len as i64 {
                let j = j as f64;
                t.set(i, j, mul(at(&greens, 3.0 - (j / len * 4.0).floor()), if j == len - 1.0 { 0.8 } else { 1.0 }));
            }
            t.set(i, len, hex("#2a1d27"));
        }
    })
}

/// Numéros des sprites.
#[allow(non_upper_case_globals)]
pub mod sprite {
    pub const daisy: usize = 0;
    pub const tulip: usize = 1;
    pub const lavender: usize = 2;
    pub const buttercup: usize = 3;
    pub const bluebell: usize = 4;
    pub const carrot: usize = 5;
    pub const tomato: usize = 6;
    pub const sunflower: usize = 7;
    pub const mushroom: usize = 8;
    pub const reed: usize = 9;
    pub const fern: usize = 10;
    pub const lily: usize = 11;
    pub const cabbage: usize = 12;
    pub const drip: usize = 13;
    pub const drip2: usize = 14;
    pub const rose: usize = 15;
}

/// La fleur de tournesol vue de près : deux couronnes de pétales autour d'un cœur grené.
fn sunflower(k: usize, t: &mut Layer) {
    let kf = k as f64;
    let petals = pal(["#c9701a", "#f09a22", "#ffc02e", "#ffdf5e"]);
    let seed = pal(["#4a281c", "#6e3f28", "#8f5632"]);
    let mut j = 8.9 * kf;
    while j < 16.0 * kf {
        for px in 4 * k..13 * k {
            let py = j.floor() as usize;
            let (x, y) = ((px as f64 + 0.5) / kf - 8.5, (py as f64 + 0.5) / kf - 12.4);
            let (q, a) = (x.hypot(y), y.atan2(x));
            let front = 2.35 + 1.2 * (a * 5.0).cos().abs().sqrt();
            let back = 2.2 + 1.25 * (a * 5.0).sin().abs().sqrt();
            let light = (y - x) / 4.5;
            let c = if q < 1.55 {
                Some(at(&seed, 1.1 + light * 2.2 + ((px + py) % 2) as f64 * 0.7 - if q > 1.25 { 0.6 } else { 0.0 }))
            } else if q < front {
                Some(at(&petals, 2.3 + light * 1.4 - if (a * 5.0).cos().abs() < 0.3 { 1.0 } else { 0.0 }))
            } else if q < back {
                Some(petals[if light > 0.0 { 1 } else { 0 }])
            } else {
                None
            };
            if c.is_some() || x.abs() > 0.55 || y > -1.0 {
                t.set(112 * k + px, 16 * k + py, c);
            }
        }
        j += 1.0;
    }
}

pub fn sprite_texture() -> TextureRef {
    sprite_atlas(draw_sprites, sunflower)
}
fn draw_sprites(t: &mut Atlas) {
    let mut c = t.cell(sprite::daisy);
    for (x, h) in [(3., 6.), (8., 9.), (12., 5.)] {
        c.stem(x, h);
        for (a, b) in [(1., 0.), (-1., 0.), (0., 1.), (0., -1.)] {
            c.p(x + a, h + b, if b < 0.0 { "#d5d8ea" } else { "#ffffff" });
        }
        c.p(x, h, "#ffc83d");
    }
    c.p(7., 3., "#5fa347");
    c.p(9., 4., "#5fa347");

    let mut c = t.cell(sprite::tulip);
    for (x, h, a, b) in [(3., 6., "#e8455a", "#ff7d7d"), (8., 9., "#f0683f", "#ffa05c"), (12., 6., "#e8455a", "#ff7d7d")] {
        c.stem(x, h);
        for y in 0..3 {
            let y = h + y as f64;
            c.p(x - 1., y, b);
            c.p(x, y, a);
            c.p(x + 1., y, a);
        }
        c.p(x, h + 2., b);
        c.p(x - 1., 2., "#5fa347");
        c.p(x + 1., 3., "#5fa347");
    }

    let mut c = t.cell(sprite::lavender);
    for (x, h) in [(2., 9), (5., 12), (8., 10), (11., 13), (14., 9)] {
        c.stem_of(x, h as f64 - 5., "#6d9a5a", STEM_ROOT);
        for y in h - 5..h {
            let (odd, y) = (y % 2 == 1, y as f64);
            c.p(x, y, if odd { "#9a78e0" } else { "#7a58c4" });
            if odd { c.p(x - 1., y, "#b99af2") } else { c.p(x + 1., y, "#8c68d4") }
        }
        c.p(x, h as f64, "#cdb4fa");
    }

    let mut c = t.cell(sprite::buttercup);
    for (x, h) in [(4., 5.), (8., 8.), (11., 4.)] {
        c.stem(x, h);
        c.p(x, h, "#ffb52e");
        c.p(x + 1., h, "#ffd94d");
        c.p(x, h + 1., "#ffe98a");
        c.p(x + 1., h + 1., "#ffd94d");
    }

    let mut c = t.cell(sprite::bluebell);
    for (x, h) in [(4., 7.), (9., 9.), (12., 6.)] {
        c.stem(x, h);
        for (a, b, k) in [(-1., 0., "#6fb4ff"), (0., 0., "#4a8ef0"), (1., 0., "#4a8ef0"), (0., 1., "#a5d6ff"), (-1., -2., "#6fb4ff"), (1., -3., "#4a8ef0")] {
            c.p(x + a, h + b, k);
        }
    }

    let mut c = t.cell(sprite::carrot);
    c.p(7., 0., "#ff9142");
    c.p(8., 0., "#e8702c");
    c.p(7., 1., "#ffad5e");
    c.p(8., 1., "#ff9142");
    for (dx, h) in [(-4., 6), (-2., 9), (0., 11), (2., 9), (5., 6)] {
        for y in 2..h {
            let x = round(7.5 + dx * (y as f64 / h as f64));
            c.p(x, y as f64, if y > h - 3 { "#9bd45c" } else { "#4f9a45" });
            if y % 2 == 1 {
                c.p(x + 1., y as f64, "#6fb84e");
            }
        }
    }

    let mut c = t.cell(sprite::tomato);
    for y in 0..15 {
        c.p(8., y as f64, "#9a6b45");
    }
    for y in 2..14 {
        for x in 3..14 {
            let (x, y) = (x as f64, y as f64);
            if hash2(x, y + 60.) > 0.38 && (x - 8.).abs() < 5.5 - y * 0.18 {
                c.p(x, y, if hash2(x + 9., y) > 0.55 { "#5fa84a" } else { "#38783f" });
            }
        }
    }
    for (x, y) in [(5., 4.), (10., 6.), (6., 9.), (10., 11.)] {
        c.p(x, y, "#d8382f");
        c.p(x + 1., y, "#b52a35");
        c.p(x, y + 1., "#ff7a5c");
        c.p(x + 1., y + 1., "#e8483a");
    }

    let mut c = t.cell(sprite::sunflower);
    c.stem_of(8., 11., "#5a9a42", STEM_ROOT);
    for (x, y) in [(6., 4.), (5., 4.), (10., 6.), (11., 6.), (7., 4.), (9., 6.)] {
        c.p(x, y, "#6fb84e");
    }
    c.disc(8., 12., 3., "#f09a22", "#ffc02e", "#ffdf5e");
    for (x, y) in [(-2., 1.), (1., 2.), (2., -1.), (-1., -2.)] {
        c.p(8. + x, 12. + y, "#d9861c");
    }
    for y in -1..=1 {
        for x in -1..=1 {
            c.p(8. + x as f64, 12. + y as f64, if x + y < 0 || y < 0 { "#4a281c" } else { "#6e3f28" });
        }
    }

    let mut c = t.cell(sprite::mushroom);
    for (x, h, w) in [(5., 4, 3), (11., 2, 2)] {
        for y in 0..h {
            c.p(x, y as f64, "#e8d8c0");
            c.p(x + 1., y as f64, "#bfa891");
        }
        let h = h as f64;
        for y in 0..w {
            for k in -w + y..=w - y + 1 {
                c.p(x + k as f64, h + y as f64, if k < 0 { "#ff6a5c" } else if k > w - 2 { "#a82a45" } else { "#d83a45" });
            }
        }
        c.p(x - 1., h + 1., "#ffffff");
        c.p(x + 1., h, "#ffe4e0");
    }

    let mut c = t.cell(sprite::reed);
    for (x, h, head) in [(3., 12, true), (6., 13, false), (10., 15, true), (13., 10, false)] {
        c.stem_of(x, h as f64, "#7a9a4a", STEM_ROOT);
        if head {
            for y in h - 4..h - 1 {
                c.p(x, y as f64, "#8a5636");
                if y > h - 4 {
                    c.p(x + 1., y as f64, "#6b4030");
                }
            }
        }
    }
    for (x, h) in [(1., 8), (5., 9), (8., 11), (12., 8), (15., 7)] {
        for y in 0..h {
            let lean = if y as f64 > h as f64 * 0.6 { 1. } else { 0. };
            c.p(x + lean, y as f64, if y > h - 3 { "#b4cc62" } else { "#5f9048" });
        }
    }

    let mut c = t.cell(sprite::fern);
    for s in [-1., 1.] {
        for (len, lift) in [(7, 0.35), (6, 0.9), (4, 1.7)] {
            for k in 0..=len {
                let odd = k % 2 == 1;
                let k = k as f64;
                let (x, y) = (round(7.5 + s * k), round(k * lift - (k * k) * 0.035 * (1. + lift) + 1.));
                c.p(x, y, "#3f8a4a");
                if odd {
                    c.p(x, y + 1., "#74bf58");
                    c.p(x, y - 1., "#2f6a45");
                }
            }
        }
    }

    let mut c = t.cell(sprite::lily);
    for (x, y, k) in [
        (5., 1., "#f3a0c4"), (10., 1., "#d8709c"), (6., 2., "#ffc6dc"), (9., 2., "#f3a0c4"), (7., 3., "#ffe6f0"), (8., 3., "#ffc6dc"),
        (7., 1., "#f3a0c4"), (8., 1., "#f3a0c4"), (7., 2., "#ffd34d"), (8., 2., "#ffb52e"), (6., 1., "#ffc6dc"), (9., 1., "#d8709c"),
    ] {
        c.p(x, y, k);
    }

    let mut c = t.cell(sprite::cabbage);
    for y in 0..9 {
        for x in 1..15 {
            let (x, y) = (x as f64, y as f64);
            if ((x - 7.5) / 6.8).powi(2) + ((y - 3.) / 5.4).powi(2) > 1. {
                continue;
            }
            let l = (7.5 - x) * 0.09 + (y - 3.) * 0.16 + ((x - 7.5).hypot(y - 4.) * 2.2).sin() * 0.35;
            c.p(x, y, if l > 0.5 { "#d3f0a0" } else if l > 0.1 { "#a0d680" } else if l > -0.4 { "#66ad68" } else { "#3f8258" });
        }
    }

    for id in [sprite::drip, sprite::drip2] {
        let mut c = t.cell(id);
        let k = id as f64;
        for x in 0..16 {
            let x = x as f64;
            let h = 4. + (hash2(x + k * 31., 2.) * 11. * (0.55 + 0.45 * (x * 0.9 + k).sin())).floor();
            for y in 0..h as i64 {
                let y = y as f64;
                c.p(x, 15. - y, if y < 2. { "#8cc250" } else if y < h * 0.5 { "#5da046" } else if y < h - 1. { "#3b7a42" } else { "#2c6040" });
            }
        }
    }

    let mut c = t.cell(sprite::rose);
    c.stem(7., 7.);
    for (x, y) in [(5., 3.), (9., 4.), (6., 4.), (8., 5.)] {
        c.p(x, y, "#4f9a45");
    }
    c.disc(7., 9., 2., "#d85a8a", "#f583ab", "#ffc0d4");
    c.p(7., 9., "#c04478");
    c.disc(12., 5., 1., "#d85a8a", "#f583ab", "#ffc0d4");
    c.p(12., 3., "#4a8a3e");
    c.p(11., 2., "#4a8a3e");
}

/// Lignes de [`RAMPS`].
#[allow(non_upper_case_globals)]
pub mod ramp {
    pub const oak: usize = 0;
    pub const bush: usize = 1;
    pub const cherry: usize = 2;
    pub const ivy: usize = 3;
    pub const lime: usize = 4;
    pub const hedge: usize = 5;
}
/// Cinq tons par plante, du sombre au clair.
pub const RAMPS: [[&str; 5]; 6] = [
    ["#1f4a43", "#2f6b45", "#4a8f46", "#6fa84a", "#9fc858"],
    ["#23513f", "#357a45", "#569c48", "#7ab250", "#a9cf62"],
    ["#8a3f6e", "#c05a86", "#ea86a8", "#ee9cb6", "#f8bfcf"],
    ["#1d453c", "#2a6044", "#3f7f48", "#62a24c", "#96c65a"],
    ["#3a6a3a", "#5c9440", "#86b94a", "#a9c958", "#d0e07a"],
    ["#1c4440", "#286048", "#3b7c50", "#5a9c58", "#8cc06a"],
];

/// Données de l'eau : r, distance à la rive ; g, bruit qui se répète, pour que les rides défilent sans fin.
pub fn pond_texture() -> TextureRef {
    const P: f64 = 20.0;
    let n = S * 2.0 * TEXEL;
    let wrap = |x: f64, y: f64| {
        let (xi, yi) = (x.floor(), y.floor());
        let (u, v) = (smooth(0.0, 1.0, x - xi), smooth(0.0, 1.0, y - yi));
        let q = |a: f64, b: f64| hash2(a % P, (b % P) + 500.0);
        (q(xi, yi) * (1.0 - u) + q(xi + 1.0, yi) * u) * (1.0 - v) + (q(xi, yi + 1.0) * (1.0 - u) + q(xi + 1.0, yi + 1.0) * u) * v
    };
    let t = make(n as i64, n as i64, Options { srgb: false, repeat: true, ..Options::PLAIN }, |t| {
        t.fill(|i, j| {
            let (x, z) = ((i + 0.5) / TEXEL - S, (j + 0.5) / TEXEL - S);
            [clamp01(-pond_d(x, z) / 1.5) * 255.0, wrap(i / n * P, j / n * P) * 255.0, hash2(i, j) * 255.0]
        });
    });
    // un champ lisse ; le shader y découpe des formes nettes à la résolution de l'écran
    let mut t = Arc::into_inner(t).expect("texture neuve");
    t.smooth = true;
    Arc::new(t)
}
