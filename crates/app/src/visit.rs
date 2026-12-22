//! La visite : quel monde est ouvert, où en est son intro, et ce que la main fait à la caméra.
//! Rien ici ne connaît la fenêtre.

use pixel_engine::glam::DVec3;
use pixel_engine::render::{Cut, Renderer, Shot};
use pixel_engine::view::View;
use pixel_engine::wgpu;
use pixel_engine::world::{Tick, World, INTRO};
use pixel_worlds::WORLDS;
use std::collections::HashMap;

/// Mondes gardés en mémoire.
const KEPT: usize = 3;
/// Avance de l'horloge des mondes sur celle de la visite.
const AHEAD: f64 = 40.0;

pub struct Visit {
    pub renderer: Renderer,
    pub view: View,
    /// Les derniers mondes ouverts, le plus récent à la fin.
    built: Vec<(usize, World)>,
    open: bool,
    /// De 1 à 0 pendant que le bloc rapetisse avant de disparaître.
    closing: f64,
    grown: bool,
    /// La première image d'un monde prépare la carte graphique : elle ne compte pas dans l'intro.
    fresh: bool,
    pub time: f64,
    age: f64,
    show: f64,
    /// Mouvement réduit : ni intro, ni flottement.
    still: bool,
    size: (u32, u32, f64),
    fingers: HashMap<u64, [f64; 2]>,
    pinch: f64,
    moved: f64,
    /// Départ d'un appui qui n'a pas encore bougé : un simple clic, s'il reste court.
    tap: Option<([f64; 2], f64)>,
    /// Touches de marche : droite, avant.
    stride: [f64; 2],
}

impl Visit {
    pub fn new(renderer: Renderer, still: bool) -> Self {
        Self {
            renderer, view: View::new(), built: vec![], open: false, closing: 0.0, grown: false, fresh: false, time: 0.0, age: 0.0, show: 0.0, still,
            size: (1, 1, 1.0), fingers: HashMap::new(), pinch: 0.0, moved: 0.0, tap: None, stride: [0.0; 2],
        }
    }
    fn world(&mut self) -> Option<&mut World> {
        self.built.last_mut().filter(|_| self.open).map(|w| &mut w.1)
    }
    pub fn drawn(&self) -> bool {
        self.open && self.built.last().is_some_and(|w| w.1.stage.drawn().is_some())
    }
    /// Vrai tant qu'il y a quelque chose à montrer derrière le menu.
    pub fn awake(&self) -> bool {
        self.open || self.show > 0.0
    }
    pub fn dragging(&self) -> bool {
        !self.fingers.is_empty()
    }
    /// `w`, `h` : taille de la fenêtre en pixels ; `dpr` : son facteur d'échelle.
    pub fn resize(&mut self, w: u32, h: u32, dpr: f64) {
        self.size = (w, h, dpr);
        self.view.resize(w, h, dpr);
    }
    /// Construit un monde s'il n'est plus en mémoire, et le met en tête.
    fn fetch(&mut self, i: usize) {
        match self.built.iter().position(|w| w.0 == i) {
            Some(at) => {
                let w = self.built.remove(at);
                self.built.push(w);
            }
            None => self.built.push((i, (WORLDS[i].build)())),
        }
        while self.built.len() > KEPT {
            let old = self.built.remove(0);
            self.renderer.forget(&old.1.stage);
        }
    }

    pub fn enter(&mut self, i: usize) {
        self.fetch(i);
        self.open = true;
        self.closing = 0.0;
        self.grown = false;
        self.fresh = true;
        self.age = if self.still { 20.0 } else { 0.0 };
        self.fingers.clear();
        let w = &mut self.built.last_mut().expect("monde construit").1;
        w.stage.scene[w.stage.root].scale = DVec3::ONE;
        self.view.look_at(w.stage.drawn());
        self.view.survey(w.stage.zone);
        let hero = w.life.hero();
        self.resize(self.size.0, self.size.1, self.size.2);
        self.view.rest(!self.still);
        if let Some(h) = hero {
            self.view.follow(h, 10.0);
        }
        self.tap = None;
        self.stride = [0.0; 2];
    }
    pub fn leave(&mut self) {
        self.fingers.clear();
        if self.open && self.closing == 0.0 {
            self.closing = if self.still { 0.001 } else { 1.0 };
        }
    }
    fn drop(&mut self) {
        self.open = false;
        self.closing = 0.0;
        self.view.look_at(None);
        self.view.survey(None);
        self.resize(self.size.0, self.size.1, self.size.2);
        self.view.rest(false);
    }
    /// Déclenche le grand événement du monde ouvert.
    pub fn event(&mut self) {
        if let Some(w) = self.world() {
            w.life.event();
        }
    }

    /// Avance de `dt` secondes, puis dessine.
    pub fn frame(&mut self, dt: f64) -> wgpu::Texture {
        let dt = dt.clamp(0.0, 0.05);
        self.time += dt;
        let fresh = std::mem::take(&mut self.fresh);
        if self.open && !fresh {
            self.age += dt;
            self.view.steer(dt, self.age, !self.fingers.is_empty());
        }
        let lit = if self.open && !fresh && self.closing == 0.0 { 1.0 } else { 0.0 };
        let gap: f64 = lit - self.show;
        self.show = if gap.abs() < 0.004 { lit } else { self.show + gap * (1.0 - (-dt * if lit > 0.0 { 2.2 } else { 9.0 }).exp()) };

        if self.closing > 0.0 {
            self.closing = (self.closing - dt * 2.4).max(0.0);
            if self.closing == 0.0 {
                self.drop();
            }
        }
        let (age, closing, grown, yaw) = (self.age, self.closing, self.grown, self.view.now.yaw);
        let tick = Tick { time: self.time + AHEAD, dt, age, bob: 0.0, yaw, held: self.still };
        let (sin, cos) = yaw.sin_cos();
        let [side, ahead] = self.stride;
        let mut hero = None;
        if let Some(w) = self.world() {
            w.life.walk([side * cos - ahead * sin, -side * sin - ahead * cos]);
            let root = w.stage.root;
            if closing > 0.0 {
                let k = closing * closing * (3.0 - 2.0 * closing);
                w.stage.scene[root].scale = DVec3::splat(k.max(0.001));
                w.stage.scene.at(root, 0.0, -1.6 * (1.0 - k), 0.0);
            } else {
                w.stage.scene.at(root, 0.0, 0.0, 0.0);
                if age < INTRO {
                    w.grow(age);
                } else if !grown {
                    w.grow(20.0);
                }
            }
            w.update(tick);
            hero = w.life.hero();
        }
        if let Some(h) = hero {
            self.view.follow(h, dt);
        }
        self.grown = age >= INTRO;

        let camera = self.view.camera(self.time, !self.still);
        let lamps = if closing > 0.0 && !self.drawn() { closing } else { 1.0 };
        let shot = Shot { camera, time: self.time, age, show: self.show, lamps, cut: Cut::No };
        let stage = self.built.last().filter(|_| self.open).map(|w| &w.1.stage);
        self.renderer.draw(stage, &shot, self.view.canvas.w, self.view.canvas.h)
    }

    // ---------------------------------------------------------------- la main
    /// Du pixel de la fenêtre aux coordonnées de l'image, de −1 à 1.
    fn on_screen(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let c = self.view.canvas;
        [x / (c.w as f64 * c.px) * 2.0 - 1.0, 1.0 - y / (c.h as f64 * c.px) * 2.0]
    }
    /// Point du modèle sous le pointeur, ou du plan visé.
    fn pick(&self, at: [f64; 2]) -> DVec3 {
        let [x, y] = self.on_screen(at);
        let (origin, dir, plane) = self.view.ray(x, y, self.time, !self.still);
        self.built.last().filter(|_| self.open).and_then(|w| w.1.stage.pick(origin, dir)).unwrap_or(plane)
    }
    pub fn zoom(&mut self, k: f64, at: [f64; 2]) {
        if self.open {
            let spot = self.pick(at);
            self.view.zoom_by(k, || spot);
        }
    }
    pub fn press(&mut self, id: u64, at: [f64; 2], now: f64) {
        if self.open && self.closing == 0.0 {
            self.fingers.insert(id, at);
            self.view.speed = [0.0; 2];
            self.pinch = 0.0;
            self.moved = now;
            self.tap = (self.fingers.len() == 1).then_some((at, now));
        }
    }
    pub fn drag(&mut self, id: u64, at: [f64; 2], now: f64) {
        let Some(f) = self.fingers.get_mut(&id) else { return };
        if self.tap.is_some_and(|(from, _)| (from[0] - at[0]).hypot(from[1] - at[1]) > 5.0 * self.size.2) {
            self.tap = None;
        }
        let (dx, dy) = (at[0] - f[0], at[1] - f[1]);
        *f = at;
        if self.fingers.len() == 2 {
            let p: Vec<_> = self.fingers.values().copied().collect();
            let d = (p[0][0] - p[1][0]).hypot(p[0][1] - p[1][1]);
            if self.pinch > 0.0 {
                self.zoom(d / self.pinch, [(p[0][0] + p[1][0]) / 2.0, (p[0][1] + p[1][1]) / 2.0]);
            }
            self.pinch = d;
            return;
        }
        let dt = (now - self.moved).max(0.006);
        self.moved = now;
        self.view.drag(dx, dy, dt, self.size.0.min(self.size.1) as f64);
    }
    pub fn release(&mut self, id: u64, now: f64) {
        if self.fingers.remove(&id).is_some() {
            self.pinch = 0.0;
            if now - self.moved > 0.09 {
                self.view.speed = [0.0; 2]; // la main s'est arrêtée avant de lâcher
            }
            if let Some((at, _)) = self.tap.take().filter(|t| now - t.1 < 0.35) {
                self.go(at);
            }
        }
    }
    /// Un clic dans une grande zone y envoie le héros.
    fn go(&mut self, at: [f64; 2]) {
        let [x, y] = self.on_screen(at);
        let (origin, dir, _) = self.view.ray(x, y, self.time, !self.still);
        if let Some(w) = self.world() {
            w.life.go(origin, dir);
        }
    }
    /// Touches de marche enfoncées : vers la droite, vers l'avant (−1 à 1).
    pub fn stride(&mut self, to: [f64; 2]) {
        self.stride = to;
    }
    pub fn turn(&mut self, yaw: f64, pitch: f64) {
        if self.open {
            self.view.to.yaw += yaw;
            self.view.to.pitch += pitch;
        }
    }

    /// Vignette du menu : le bloc et son ombre sur fond transparent (couleurs prémultipliées).
    pub fn cover(&mut self, i: usize, size: u32) -> image::RgbaImage {
        let was = self.built.last().map(|w| w.0).filter(|_| self.open);
        self.fetch(i);
        let w = &mut self.built.last_mut().expect("monde construit").1;
        let (time, yaw) = (10.0, std::f64::consts::FRAC_PI_4);
        w.stage.scene[w.stage.root].scale = DVec3::ONE;
        w.stage.scene.at(w.stage.root, 0.0, 0.0, 0.0);
        w.grow(20.0);
        for age in [INTRO - 0.1, 20.0] {
            w.update(Tick { time: time + AHEAD, dt: 0.0, age, bob: 0.0, yaw, held: true });
        }
        // une grande zone tient en peu de pixels : on la dessine plus fine, puis on la réduit
        let (small, fine) = (size, if w.stage.zone.is_some() { 5 } else { 1 });
        let size = size * fine;
        let mut view = View::new();
        let drawn = w.stage.drawn();
        view.look_at(drawn);
        view.survey(w.stage.zone);
        view.frame(size, size, 17.2 / size as f64 * w.stage.zone.map_or(1.0, |half| half / pixel_engine::math::S));
        view.jump(pixel_engine::view::Pose { yaw, pitch: 0.52, zoom: 1.0 }, DVec3::new(0.0, -0.55 + drawn.map_or(0.0, |s| (s.middle + 0.75) * 0.8), 0.0));
        let cuts: &[Cut] = if drawn.is_some() { &[Cut::Block] } else { &[Cut::Shade, Cut::Block] };
        let mut out = vec![0u8; (size * size * 4) as usize];
        for &cut in cuts {
            let shot = Shot { camera: view.camera(time, false), time, age: 20.0, show: 1.0, lamps: 1.0, cut };
            let image = self.renderer.draw(Some(&w.stage), &shot, size, size);
            for (o, p) in out.chunks_exact_mut(4).zip(self.renderer.gpu.read(&image).chunks_exact(4)) {
                let left = 255 - p[3] as u32;
                for k in 0..4 {
                    // une lueur posée sur du vide disparaît, comme dans une image à fond transparent
                    o[k] = (p[k].min(p[3]) as u32 + (o[k] as u32 * left + 127) / 255).min(255) as u8;
                }
            }
        }
        if let Some(was) = was {
            self.fetch(was);
        }
        let out = image::RgbaImage::from_raw(size, size, out).expect("taille de la vignette");
        if fine == 1 { out } else { image::imageops::thumbnail(&out, small, small) }
    }
}
