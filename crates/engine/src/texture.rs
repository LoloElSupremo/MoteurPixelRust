//! Textures dessinées par le code, comme dans le projet d'origine : aucun fichier image.
//!
//! Chaque texture pixel art est rangée à plusieurs résolutions. Les plus petites servent au dézoom,
//! les plus grandes au zoom ; la carte graphique prend celle dont les texels valent un pixel d'art.
//! Les agrandissements passent par Scale2x (EPX), qui garde les formes et leur donne des bords nets.

use crate::color::hex;
use crate::math::{clamp01, hash2, noise, round, Rng};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// Couleurs sRGB, converties en linéaire à la lecture.
    Srgb,
    /// Données lues telles quelles.
    Linear,
    /// Une seule valeur flottante 16 bits par texel.
    Half,
}

#[derive(Clone, Debug)]
pub struct Level {
    pub w: u32,
    pub h: u32,
    pub bytes: Vec<u8>,
}

/// Texture prête pour la carte graphique, première ligne en bas.
#[derive(Debug)]
pub struct Texture {
    pub levels: Vec<Level>,
    pub format: Format,
    pub repeat: bool,
    /// Filtrage linéaire au lieu du plus proche voisin.
    pub smooth: bool,
}
pub type TextureRef = Arc<Texture>;

/// Comment une texture est agrandie et réduite.
#[derive(Clone, Copy)]
pub struct Options {
    pub srgb: bool,
    pub repeat: bool,
    /// Nombre d'agrandissements et de réductions.
    pub up: u32,
    pub down: u32,
    /// Écart de couleur en dessous duquel deux texels comptent comme semblables.
    pub tol: i32,
    /// Seule la silhouette compte, pas les teintes.
    pub shape_only: bool,
    /// Grain ajouté à chaque agrandissement.
    pub grain: f64,
}
impl Options {
    pub const DEFAULT: Self = Self { srgb: true, repeat: false, up: 2, down: 1, tol: 40, shape_only: false, grain: 0.0 };
    /// Grandes surfaces peintes.
    pub const SURFACE: Self = Self { up: 3, down: 1, grain: 0.05, ..Self::DEFAULT };
    /// Matières qui se répètent.
    pub const TILING: Self = Self { repeat: true, up: 3, down: 2, grain: 0.03, ..Self::DEFAULT };
    /// Sans autres résolutions.
    pub const PLAIN: Self = Self { up: 0, down: 0, ..Self::DEFAULT };
}

pub type Rgb = [f64; 3];
pub fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}
pub fn mul(a: Rgb, k: f64) -> Rgb {
    a.map(|v| v * k)
}
/// Gris, de 0 à 1.
pub fn gray(v: f64) -> Rgb {
    [v * 255.0; 3]
}

/// Toile de dessin : la ligne 0 est en haut.
pub struct Canvas {
    pub w: i64,
    pub h: i64,
    data: Vec<u8>,
    repeat: bool,
}
impl Canvas {
    pub fn set(&mut self, x: f64, y: f64, c: Rgb) {
        self.set_a(x, y, c, 255.0);
    }
    pub fn set_a(&mut self, x: f64, y: f64, c: Rgb, a: f64) {
        let (mut x, mut y) = (round(x) as i64, round(y) as i64);
        if self.repeat {
            x = x.rem_euclid(self.w);
            y = y.rem_euclid(self.h);
        }
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return;
        }
        let i = ((y * self.w + x) * 4) as usize;
        for (k, v) in [c[0], c[1], c[2], a].into_iter().enumerate() {
            self.data[i + k] = v as i64 as u8;
        }
    }
    pub fn get(&self, x: i64, y: i64) -> Rgb {
        let i = ((y * self.w + x) * 4) as usize;
        [0, 1, 2].map(|k| self.data[i + k] as f64)
    }
    /// Appelle `f(x, y)` pour chaque texel, ligne par ligne.
    pub fn fill(&mut self, f: impl Fn(f64, f64) -> Rgb) {
        for j in 0..self.h {
            for i in 0..self.w {
                self.set(i as f64, j as f64, f(i as f64, j as f64));
            }
        }
    }
}

/// Couche en cours d'agrandissement ; `y` se compte depuis le bas.
pub struct Layer {
    pub w: usize,
    pub h: usize,
    px: Vec<u32>,
}
impl Layer {
    pub fn set(&mut self, x: usize, y: usize, c: Option<Rgb>) {
        self.px[y * self.w + x] = c.map_or(0, |c| 0xff00_0000 | (c[2] as u32) << 16 | (c[1] as u32) << 8 | c[0] as u32);
    }
}

pub fn make(w: i64, h: i64, o: Options, draw: impl FnOnce(&mut Canvas)) -> TextureRef {
    make_with(w, h, o, draw, |_, _| {})
}
/// `redraw(facteur, couche)` peut redessiner un détail proprement à chaque agrandissement.
pub fn make_with(w: i64, h: i64, o: Options, draw: impl FnOnce(&mut Canvas), redraw: impl Fn(usize, &mut Layer)) -> TextureRef {
    let mut c = Canvas { w, h, data: vec![0; (w * h * 4) as usize], repeat: o.repeat };
    draw(&mut c);
    let (w, h) = (w as usize, h as usize);
    let mut px = vec![0u32; w * h];
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            px[(h - 1 - y) * w + x] = u32::from_le_bytes(c.data[i..i + 4].try_into().unwrap());
        }
    }
    let mut levels = vec![Layer { w, h, px }];
    for i in 0..o.up {
        let mut l = grow(&levels[0], &o, 7 + i);
        redraw(2 << i, &mut l);
        levels.insert(0, l);
    }
    for _ in 0..o.down {
        levels.push(shrink(levels.last().unwrap()));
    }
    Arc::new(Texture {
        levels: levels.into_iter().map(|l| Level { w: l.w as u32, h: l.h as u32, bytes: bytemuck::cast_slice(&l.px).to_vec() }).collect(),
        format: if o.srgb { Format::Srgb } else { Format::Linear },
        repeat: o.repeat,
        smooth: false,
    })
}

fn opaque(p: u32) -> bool {
    p >> 24 > 127
}
fn alike(a: u32, b: u32, tol: i32, shape_only: bool) -> bool {
    if a == b {
        return true;
    }
    if opaque(a) != opaque(b) {
        return false;
    }
    if !opaque(a) || shape_only {
        return true;
    }
    let d = |s: u32| ((a >> s & 255) as i32 - (b >> s & 255) as i32).abs();
    d(0) + d(8) + d(16) < tol
}

fn grow(l: &Layer, o: &Options, seed: u32) -> Layer {
    let (w, h, px) = (l.w, l.h, &l.px);
    let ww = w * 2;
    let mut out = vec![0u32; ww * h * 2];
    let same = |a, b| alike(a, b, o.tol, o.shape_only);
    for y in 0..h {
        let up = (if y > 0 { y - 1 } else if o.repeat { h - 1 } else { 0 }) * w;
        let dn = (if y < h - 1 { y + 1 } else if o.repeat { 0 } else { y }) * w;
        let row = y * w;
        for x in 0..w {
            let (p, a, d) = (px[row + x], px[up + x], px[dn + x]);
            let c = px[row + if x > 0 { x - 1 } else if o.repeat { w - 1 } else { 0 }];
            let b = px[row + if x < w - 1 { x + 1 } else if o.repeat { 0 } else { x }];
            let (mut tl, mut tr, mut bl, mut br) = (p, p, p, p);
            if !(a == p && b == p && c == p && d == p) {
                let (ca, cd, ab, bd) = (same(c, a), same(c, d), same(a, b), same(b, d));
                if ca && !cd && !ab {
                    tl = a;
                }
                if ab && !ca && !bd {
                    tr = b;
                }
                if cd && !bd && !ca {
                    bl = c;
                }
                if bd && !ab && !cd {
                    br = d;
                }
            }
            let i = y * 2 * ww + x * 2;
            out[i] = tl;
            out[i + 1] = tr;
            out[i + ww] = bl;
            out[i + ww + 1] = br;
        }
    }
    if o.grain > 0.0 {
        let mut r = Rng::new(seed);
        let src = out.clone();
        let near = [1, -1, ww as i64, -(ww as i64)];
        for i in 0..out.len() {
            let k = r.next();
            if k < 0.2 {
                let j = i as i64 + near[(k * 20.0) as usize];
                if j >= 0 && (j as usize) < src.len() {
                    out[i] = src[j as usize];
                }
            } else if k > 1.0 - o.grain {
                let f = if k > 1.0 - o.grain / 2.0 { 1.1 } else { 0.88 };
                let p = src[i];
                let ch = |s: u32| (((p >> s & 255) as f64 * f).min(255.0) as u32) << s;
                out[i] = p & 0xff00_0000 | ch(16) | ch(8) | ch(0);
            }
        }
    }
    Layer { w: ww, h: h * 2, px: out }
}

/// Moitié de taille au vote et non à la moyenne : les teintes restent celles de la palette.
fn shrink(l: &Layer) -> Layer {
    let (w, hh) = (l.w >> 1, l.h >> 1);
    let mut out = vec![0u32; w * hh];
    for y in 0..hh {
        for x in 0..w {
            let i = y * 2 * l.w + x * 2;
            let q: Vec<u32> = [i, i + 1, i + l.w, i + l.w + 1].into_iter().map(|i| l.px[i]).filter(|p| opaque(*p)).collect();
            if q.len() < 2 {
                continue;
            }
            let (mut best, mut votes) = (q[0], -1);
            for p in &q {
                let n = q.iter().filter(|o| alike(*p, **o, 40, false)).count() as i32;
                if n > votes {
                    votes = n;
                    best = *p;
                }
            }
            out[y * w + x] = best;
        }
    }
    Layer { w, h: hh, px: out }
}

// ---------------------------------------------------------------- matières neutres, teintées par la couleur des sommets

/// Matières de base du constructeur : `flat`, `plaster`, `wood`, `bark`, `stone`.
pub fn detail(name: &str) -> TextureRef {
    match name {
        "flat" => make(32, 32, Options::TILING, |c| c.fill(|i, j| gray(0.93 + hash2(i, j) * 0.07))),
        "plaster" => make(64, 64, Options::TILING, |c| {
            c.fill(|i, j| {
                let (n, h) = (noise(i / 6.0, j / 6.0), hash2(i, j));
                gray(if n > 0.72 { 0.9 } else if h > 0.95 { 0.86 } else { 1.0 })
            })
        }),
        "wood" => make(32, 32, Options::TILING, |c| {
            c.fill(|i, j| {
                let plank = (j / 4.0).floor();
                let mut v = 0.86 + hash2(plank, 5.0) * 0.14;
                if j % 4.0 == 3.0 {
                    v *= 0.68;
                } else if noise(i / 7.0 + plank * 9.0, j * 1.7) > 0.66 {
                    v *= 0.86;
                }
                if (i + plank * 13.0) % 32.0 == 0.0 {
                    v *= 0.72;
                }
                gray(v)
            })
        }),
        "bark" => make(32, 32, Options::TILING, |c| {
            c.fill(|i, j| gray(if noise(i / 1.6, j / 6.0) > 0.56 { 0.74 } else if noise(i / 2.0, j / 5.0 + 40.0) > 0.62 { 1.0 } else { 0.88 }))
        }),
        "stone" => make(32, 32, Options::TILING, |c| {
            let mut r = Rng::new(4);
            let mut pts = vec![];
            for y in 0..5 {
                for x in 0..4 {
                    pts.push([x as f64 * 8.0 + (y % 2) as f64 * 4.0 + r.next() * 3.0, y as f64 * 6.4 + r.next() * 2.0, 0.8 + r.next() * 0.2]);
                }
            }
            c.fill(|i, j| {
                let (mut a, mut b, mut v, mut yy) = (1e9, 1e9, 1.0, 0.0);
                for [px, py, pv] in &pts {
                    for ox in [-32.0, 0.0, 32.0] {
                        for oy in [-32.0, 0.0, 32.0] {
                            let d = ((i - px - ox) * 0.8).hypot((j - py - oy) * 1.2);
                            if d < a {
                                b = a;
                                a = d;
                                v = *pv;
                                yy = j - py - oy;
                            } else if d < b {
                                b = d;
                            }
                        }
                    }
                }
                gray(if b - a < 0.95 { 0.56 } else { v * if yy < -1.0 { 1.0 } else { 0.88 } })
            })
        }),
        _ => panic!("matière inconnue : {name}"),
    }
}

/// Bouquets de feuilles (le rouge donne l'ombrage).
pub fn leaf_texture() -> TextureRef {
    const N: i64 = 14;
    make(N * 4, N, Options { srgb: false, up: 3, down: 1, ..Options::DEFAULT }, |c| {
        for k in 0..4 {
            let mut r = Rng::new(k as u32 + 11);
            for _ in 0..13 {
                let (a, q) = (r.next() * 6.283, r.next().sqrt() * 4.4);
                let (cx, cy, v) = (6.5 + a.cos() * q, 6.5 + a.sin() * q, 0.32 + r.next() * 0.5);
                let len = 1 + round(r.next()) as i64;
                let dir = if r.next() > 0.5 { 1.0 } else { -1.0 };
                for s in -len..=len {
                    for w in 0..if s.abs() == len { 1 } else { 2 } {
                        let (x, y) = (round(cx + s as f64 * dir) as i64, round(cy + s as f64 * 0.6 + w as f64) as i64);
                        if (0..N).contains(&x) && (0..N).contains(&y) {
                            c.set((k * N + x) as f64, y as f64, gray(clamp01(v + if w == 0 { 0.22 } else { -0.1 })));
                        }
                    }
                }
            }
        }
    })
}

/// Touffes d'herbe (le rouge donne la hauteur).
pub fn grass_texture() -> TextureRef {
    const N: i64 = 10;
    make(N * 4, N, Options { srgb: false, up: 3, down: 1, shape_only: true, ..Options::DEFAULT }, |c| {
        for k in 0..4 {
            let mut r = Rng::new(k as u32 + 41);
            for b in 0..5 {
                let (x0, h, lean) = (1.5 + b as f64 * 1.7 + r.next(), 4.0 + r.next() * 6.0, (r.next() - 0.5) * 5.0);
                let mut y = 0.0;
                while y < h {
                    let x = round(x0 + lean * (y / 10.0f64).powf(1.7));
                    if x >= 0.0 && x < N as f64 {
                        c.set((k * N) as f64 + x, N as f64 - 1.0 - y, gray(y / 9.0));
                    }
                    y += 1.0;
                }
            }
        }
    })
}

/// Rampes de cinq tons, du sombre au clair, une ligne par plante.
pub fn ramp_texture(rows: &[[&str; 5]]) -> TextureRef {
    make(5, rows.len() as i64, Options::PLAIN, |c| c.fill(|i, j| hex(rows[j as usize][i as usize])))
}

/// Pied d'une tige.
pub const STEM_ROOT: &str = "#2f6a3c";

/// Une case de 16 × 16 du plateau de sprites ; `y = 0` est la ligne du sol.
pub struct Cell<'a> {
    c: &'a mut Canvas,
    ox: f64,
    oy: f64,
}
impl Cell<'_> {
    pub fn p(&mut self, x: f64, y: f64, col: &str) {
        if (0.0..16.0).contains(&x) && (0.0..16.0).contains(&y) {
            self.c.set(self.ox + x, self.oy + 15.0 - y, hex(col));
        }
    }
    pub fn stem(&mut self, x: f64, h: f64) {
        self.stem_of(x, h, "#4a8a3e", STEM_ROOT);
    }
    pub fn stem_of(&mut self, x: f64, h: f64, col: &str, root: &str) {
        let mut y = 0.0;
        while y < h {
            self.p(x, y, if y < 2.0 { root } else { col });
            y += 1.0;
        }
    }
    pub fn disc(&mut self, cx: f64, cy: f64, rad: f64, dark: &str, mid: &str, light: &str) {
        let mut y = -rad;
        while y <= rad {
            let mut x = -rad;
            while x <= rad {
                if x * x + y * y <= rad * rad + 0.6 {
                    self.p(cx + x, cy + y, if y - x > rad * 0.6 { light } else if x - y > rad * 0.6 { dark } else { mid });
                }
                x += 1.0;
            }
            y += 1.0;
        }
    }
}
/// Plateau de 16 sprites de 16 × 16, huit par ligne. `draw` reçoit une fonction `case(id)`.
pub struct Atlas<'a>(&'a mut Canvas);
impl Atlas<'_> {
    pub fn cell(&mut self, id: usize) -> Cell<'_> {
        Cell { c: self.0, ox: (id % 8) as f64 * 16.0, oy: (id / 8) as f64 * 16.0 }
    }
}
pub fn sprite_atlas(draw: impl FnOnce(&mut Atlas), redraw: impl Fn(usize, &mut Layer)) -> TextureRef {
    make_with(128, 32, Options { up: 3, down: 2, ..Options::DEFAULT }, |c| draw(&mut Atlas(c)), redraw)
}

// ---------------------------------------------------------------- nuages et profils

const N: usize = 128;
fn clouds(seed: u32) -> Vec<f64> {
    let mut r = Rng::new(seed);
    let mut out = vec![0f32; N * N];
    let ease = |f: f64| f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let (mut cells, mut amp) = (4usize, 1.0);
    while cells <= 32 {
        let g: Vec<f64> = (0..cells * cells).map(|_| r.next()).collect();
        let at = |x: usize, y: usize| g[(y % cells) * cells + x % cells];
        for y in 0..N {
            for x in 0..N {
                let (u, v) = (x as f64 / N as f64 * cells as f64, y as f64 / N as f64 * cells as f64);
                let (i, j) = (u.floor() as usize, v.floor() as usize);
                let (fu, fv) = (ease(u - i as f64), ease(v - j as f64));
                let add = amp * ((at(i, j) * (1.0 - fu) + at(i + 1, j) * fu) * (1.0 - fv) + (at(i, j + 1) * (1.0 - fu) + at(i + 1, j + 1) * fu) * fv);
                out[y * N + x] = (out[y * N + x] as f64 + add) as f32;
            }
        }
        cells *= 2;
        amp *= 0.55;
    }
    let mut keys: Vec<usize> = (0..N * N).collect();
    keys.sort_by(|p, q| out[*p].total_cmp(&out[*q]));
    let mut rank = vec![0.0; N * N];
    for (i, k) in keys.into_iter().enumerate() {
        rank[k] = (i as f64 / (N * N - 1) as f64) as f32 as f64;
    }
    rank
}
/// Deux motifs de nuages indépendants (rouge, vert), répartis également entre 0 et 1.
pub fn cloud_texture() -> TextureRef {
    let (a, b) = (clouds(11), clouds(29));
    let bytes = a.iter().zip(&b).flat_map(|(a, b)| [(a * 255.0) as u8, (b * 255.0) as u8, 0, 255]).collect();
    Arc::new(Texture { levels: vec![Level { w: N as u32, h: N as u32, bytes }], format: Format::Linear, repeat: true, smooth: true })
}

/// Profil de hauteur sur une ligne, lu en linéaire.
pub fn line_texture(v: &[f64]) -> TextureRef {
    let bytes = v.iter().flat_map(|h| half(*h).to_le_bytes()).collect();
    Arc::new(Texture { levels: vec![Level { w: v.len() as u32, h: 1, bytes }], format: Format::Half, repeat: false, smooth: true })
}
/// Demi-flottant tronqué, comme `DataUtils.toHalfFloat`.
fn half(v: f64) -> u16 {
    let f = (v.clamp(-65504.0, 65504.0) as f32).to_bits();
    let (s, e, m) = ((f >> 16 & 0x8000) as u16, (f >> 23 & 255) as i32 - 127, f & 0x7f_ffff);
    match e {
        i32::MIN..=-28 => s,
        -27..=-15 => s | (0x400 >> (-e - 14)) + (m >> (-e - 1)) as u16,
        _ => s | ((e + 15) << 10) as u16 + (m >> 13) as u16,
    }
}
