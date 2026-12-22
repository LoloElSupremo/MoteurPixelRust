//! Le menu : une galerie à plat, trois mondes sur trois par écran, dessinée sans carte graphique.

use ab_glyph::{Font, FontRef, ScaleFont};
use image::{imageops, RgbaImage};
use pixel_engine::color::hex;
use pixel_engine::studio::STUDIO;
use pixel_worlds::WORLDS;

const COLUMNS: usize = 3;
const PAGE: usize = 9;
/// Tailles des vignettes : pixel art (agrandies par pixels entiers) et dessinées (ajustées).
const PIXEL: [u32; 2] = [146, 104];
const DRAWN: [u32; 2] = [720, 360];
/// Taille d'un pixel d'art, en pixels d'interface.
const ART: f64 = 2.0;
const TEXT: &str = "#c9c7c1";
const BORDER: f64 = 2.0;
/// Hauteur du nom, marges comprises.
const NAME: f64 = 34.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}
impl Rect {
    fn has(&self, [x, y]: [f64; 2]) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
    fn inset(&self, d: f64) -> Rect {
        Rect { x: self.x + d, y: self.y + d, w: self.w - d * 2.0, h: self.h - d * 2.0 }
    }
}

pub struct Menu {
    font: FontRef<'static>,
    covers: Vec<Option<(u32, RgbaImage)>>,
    /// Carte sous le pointeur, carte choisie au clavier.
    hover: Option<usize>,
    pub focus: Option<usize>,
    /// Couleur de chaque carte, entre repos (0) et choisie (1).
    heat: Vec<f64>,
    scroll: f64,
    pub size: (u32, u32, f64),
    pub open: bool,
    /// Opacité, pour les fondus.
    pub alpha: f64,
    stale: bool,
}

impl Menu {
    pub fn new() -> Self {
        let n = WORLDS.len();
        Self {
            font: FontRef::try_from_slice(include_bytes!("../assets/Jersey10.ttf")).expect("police du menu"),
            covers: vec![None; n], hover: None, focus: None, heat: vec![0.0; n], scroll: 0.0, size: (1, 1, 1.0), open: true, alpha: 1.0, stale: true,
        }
    }
    pub fn resize(&mut self, w: u32, h: u32, dpr: f64) {
        self.size = (w, h, dpr);
        self.scroll_by(0.0);
        self.stale = true;
    }
    fn gap(&self) -> f64 {
        let (_, h, dpr) = self.size;
        (h as f64 / dpr * 0.015).clamp(10.0, 20.0) * dpr
    }
    fn row(&self) -> f64 {
        (self.size.1 as f64 - self.gap() * 4.0) / 3.0
    }
    fn places(&self) -> usize {
        WORLDS.len().div_ceil(PAGE).max(1) * PAGE
    }
    fn card(&self, i: usize) -> Rect {
        let (gap, h) = (self.gap(), self.row());
        let w = (self.size.0 as f64 - gap * 4.0) / COLUMNS as f64;
        Rect { x: gap + (i % COLUMNS) as f64 * (w + gap), y: gap + (i / COLUMNS) as f64 * (h + gap) - self.scroll, w, h }
    }
    /// Place de l'image dans une carte.
    fn picture(&self, i: usize) -> Rect {
        let dpr = self.size.2;
        let r = self.card(i).inset(BORDER * dpr);
        Rect { h: (r.h - NAME * dpr).max(1.0), ..r }
    }
    pub fn scroll_by(&mut self, d: f64) {
        let rows = (self.places() / COLUMNS) as f64;
        let most = rows * (self.row() + self.gap()) + self.gap() - self.size.1 as f64;
        let to = (self.scroll + d).clamp(0.0, most.max(0.0));
        self.stale |= to != self.scroll;
        self.scroll = to;
    }
    pub fn at(&self, p: [f64; 2]) -> Option<usize> {
        (0..WORLDS.len()).find(|&i| self.card(i).has(p))
    }
    pub fn point(&mut self, p: Option<[f64; 2]>) -> Option<usize> {
        self.hover = p.and_then(|p| self.at(p));
        self.hover
    }
    /// Déplace le choix au clavier.
    pub fn step(&mut self, d: isize) {
        let to = self.focus.map_or(Some(0), |i| i.checked_add_signed(d)).filter(|&i| i < WORLDS.len());
        let Some(to) = to else { return };
        self.focus = Some(to);
        let (r, gap) = (self.card(to), self.gap());
        self.scroll_by((r.y - gap).min(0.0) + (r.y + r.h + gap - self.size.1 as f64).max(0.0));
    }
    pub fn show(&mut self) {
        self.open = true;
        self.stale = true;
    }
    pub fn hide(&mut self) {
        (self.open, self.focus, self.hover) = (false, None, None);
    }
    fn goal(&self, i: usize) -> f64 {
        (self.hover == Some(i) || self.focus == Some(i)) as u8 as f64
    }
    /// Avance les fondus. Vrai si l'image du menu doit être refaite.
    pub fn advance(&mut self, dt: f64) -> bool {
        let to = |v: &mut f64, goal: f64, d: f64| *v += (goal - *v).clamp(-d, d);
        to(&mut self.alpha, self.open as u8 as f64, dt / if self.open { 0.25 } else { 0.35 });
        for i in 0..self.heat.len() {
            let (was, goal) = (self.heat[i], self.goal(i));
            to(&mut self.heat[i], goal, dt / 0.15);
            self.stale |= was != self.heat[i];
        }
        std::mem::take(&mut self.stale)
    }
    pub fn moving(&self) -> bool {
        self.stale || self.alpha != self.open as u8 as f64 || (0..self.heat.len()).any(|i| self.heat[i] != self.goal(i))
    }

    /// Prochaine vignette à faire : numéro du monde et taille.
    pub fn missing(&self) -> Option<(usize, u32)> {
        (0..WORLDS.len()).map(|i| (i, self.want(i))).find(|&(i, size)| self.covers[i].as_ref().is_none_or(|c| c.0 != size))
    }
    fn want(&self, i: usize) -> u32 {
        let r = self.picture(i);
        let side = r.w.min(r.h);
        if WORLDS[i].drawn {
            return DRAWN[(side <= DRAWN[1] as f64) as usize];
        }
        let room = |n: u32| (side / n as f64).floor();
        PIXEL[!(room(PIXEL[0]) >= (ART * self.size.2).round() || room(PIXEL[1]) < 1.0) as usize]
    }
    pub fn set_cover(&mut self, i: usize, image: RgbaImage) {
        self.covers[i] = Some((image.width(), image));
        self.stale = true;
    }

    /// Dessine la galerie.
    pub fn draw(&self) -> RgbaImage {
        let (w, h, dpr) = self.size;
        let mut out = RgbaImage::from_pixel(w, h, pixel(rgb(STUDIO.far)));
        for i in 0..self.places() {
            let r = self.card(i);
            if r.y > h as f64 || r.y + r.h < 0.0 {
                continue;
            }
            let Some(meta) = WORLDS.get(i) else {
                fill(&mut out, r, rgb(STUDIO.floor));
                fill(&mut out, r.inset(BORDER * dpr), rgb(STUDIO.far));
                continue;
            };
            // la bordure n'existe que sur la carte choisie : au repos, elle se confond avec la carte
            fill(&mut out, r, mix(rgb(STUDIO.floor), rgb(meta.tint), self.heat[i]));
            fill(&mut out, r.inset(BORDER * dpr), rgb(STUDIO.floor));
            if let Some((size, image)) = &self.covers[i] {
                let box_ = self.picture(i);
                let side = box_.w.min(box_.h);
                let image = if meta.drawn {
                    imageops::resize(image, side.max(1.0) as u32, side.max(1.0) as u32, imageops::FilterType::Triangle)
                } else {
                    let k = (side / *size as f64).floor().min((ART * dpr).round()).max(1.0) as u32;
                    imageops::resize(image, size * k, size * k, imageops::FilterType::Nearest)
                };
                let at = [box_.x + (box_.w - image.width() as f64) / 2.0, box_.y + (box_.h - image.height() as f64) / 2.0];
                put(&mut out, &image, at, box_);
            }
            let line = Rect { x: r.x + (BORDER + 14.0) * dpr, y: r.y + r.h - (BORDER + 8.0 + 24.0) * dpr, w: r.w, h: 24.0 * dpr };
            self.write(&mut out, meta.name, line, mix(rgb(TEXT), rgb(meta.tint), self.heat[i]));
        }
        out
    }
    /// Écrit un nom, centré en hauteur dans sa ligne.
    fn write(&self, out: &mut RgbaImage, text: &str, line: Rect, color: [f64; 3]) {
        let em = 24.0 * self.size.2 as f32;
        let f = self.font.as_scaled(em * self.font.height_unscaled() / self.font.units_per_em().expect("police"));
        let base = (line.y as f32 + (line.h as f32 - f.ascent() + f.descent()) / 2.0 + f.ascent()).round();
        let mut x = line.x as f32;
        for c in text.chars() {
            let id = f.glyph_id(c);
            if let Some(g) = f.outline_glyph(id.with_scale_and_position(f.scale(), ab_glyph::point(x, base))) {
                let b = g.px_bounds();
                g.draw(|gx, gy, a| {
                    let (px, py) = (b.min.x as i64 + gx as i64, b.min.y as i64 + gy as i64);
                    if px >= 0 && py >= 0 && px < out.width() as i64 && py < out.height() as i64 {
                        let p = out.get_pixel_mut(px as u32, py as u32);
                        for k in 0..3 {
                            p[k] = (p[k] as f64 + (color[k] * 255.0 - p[k] as f64) * a.min(1.0) as f64).round() as u8;
                        }
                    }
                });
            }
            x += f.h_advance(id);
        }
    }
}

/// Composantes sRGB, de 0 à 1.
pub fn rgb(c: &str) -> [f64; 3] {
    hex(c).map(|v| v / 255.0)
}
fn mix(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
fn pixel(c: [f64; 3]) -> image::Rgba<u8> {
    let [r, g, b] = c.map(|v| (v * 255.0).round() as u8);
    image::Rgba([r, g, b, 255])
}
fn fill(out: &mut RgbaImage, r: Rect, c: [f64; 3]) {
    let c = pixel(c).0;
    let clip = |v: f64, most: u32| v.round().clamp(0.0, most as f64) as usize;
    let (x0, x1) = (clip(r.x, out.width()), clip(r.x + r.w, out.width()));
    let (y0, y1) = (clip(r.y, out.height()), clip(r.y + r.h, out.height()));
    let row = out.width() as usize * 4;
    for y in y0..y1 {
        out.as_mut()[y * row + x0 * 4..y * row + x1.max(x0) * 4].as_chunks_mut::<4>().0.fill(c);
    }
}
/// Pose une image aux couleurs prémultipliées, sans déborder de `clip`.
fn put(out: &mut RgbaImage, image: &RgbaImage, [x, y]: [f64; 2], clip: Rect) {
    let (x, y) = (x.round() as i64, y.round() as i64);
    for (ix, iy, p) in image.enumerate_pixels() {
        let (px, py) = (x + ix as i64, y + iy as i64);
        if p[3] == 0 || px < 0 || py < 0 || px >= out.width() as i64 || py >= out.height() as i64 || !clip.has([px as f64, py as f64]) {
            continue;
        }
        let o = out.get_pixel_mut(px as u32, py as u32);
        for k in 0..3 {
            o[k] = (p[k] as u32 + (o[k] as u32 * (255 - p[3] as u32) + 127) / 255).min(255) as u8;
        }
    }
}
