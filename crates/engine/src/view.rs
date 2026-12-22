//! La caméra : où elle est, comment elle glisse d'un point à l'autre, et ce qu'elle voit.

use crate::cel;
use crate::math::{clamp, lerp, round, H};
use crate::studio::STUDIO;
use glam::{DMat4, DVec3, DVec4};

/// Unités du monde qui tiennent dans le petit côté de la vue.
pub const VIEW: f64 = 17.6;
/// Objectif des mondes dessinés.
const LENS: f64 = 22.0;
const WIDE: f64 = 19.2;
/// Taille d'un pixel d'art en pixels CSS, et nombre minimal de lignes de l'image.
const PIXEL: f64 = 2.0;
const LINES: f64 = 300.0;

const FRONT: f64 = std::f64::consts::FRAC_PI_4;
const LO: f64 = 0.16;
const HI: f64 = 1.25;
const NEAR: f64 = 4.0;
const FAR: f64 = 0.65;
/// Grande zone : bornes du zoom et du tangage. De loin, la vue la montre en entier.
const ZONE_NEAR: f64 = 2.6;
const ZONE_LO: f64 = 0.34;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub yaw: f64,
    pub pitch: f64,
    pub zoom: f64,
}

/// Taille de l'image : `w` × `h` pixels d'art, chacun de `px` pixels d'écran.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Canvas {
    pub w: u32,
    pub h: u32,
    pub px: f64,
}

#[derive(Clone, Debug)]
pub struct View {
    pub now: Pose,
    pub to: Pose,
    pub speed: [f64; 2],
    /// Point autour duquel la caméra tourne.
    pub focus: DVec3,
    target: DVec3,
    /// Le zoom garde ce point en place à l'écran.
    pub anchor: Option<DVec3>,
    pub canvas: Canvas,
    lens: Option<Lens>,
    half_h: f64,
    /// Demi-largeur de la grande zone regardée.
    zone: Option<f64>,
}
#[derive(Clone, Copy, Debug)]
struct Lens {
    wide: f64,
    pitch: f64,
}

/// Ce que le rendu a besoin de savoir de la caméra.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub right: DVec3,
    pub up: DVec3,
    /// Du modèle vers la caméra.
    pub dir: DVec3,
    pub position: DVec3,
    pub view: DMat4,
    pub proj: DMat4,
    /// Demi-largeur et demi-hauteur de ce qui est vu.
    pub half: [f64; 2],
    pub near: f64,
    pub far: f64,
    /// Taille d'un pixel d'art dans le monde.
    pub px: f64,
    pub yaw: f64,
    pub zoom: f64,
    /// Hauteur du sol du studio.
    pub floor: f64,
    /// Point visé.
    pub focus: DVec3,
}

impl View {
    pub fn new() -> Self {
        let rest = Pose { yaw: FRONT, pitch: 0.56, zoom: 1.0 };
        let target = DVec3::new(0.0, -0.75, 0.0);
        Self {
            now: rest, to: rest, speed: [0.0; 2], focus: target, target, anchor: None, canvas: Canvas { w: 1, h: 1, px: 1.0 }, lens: None, half_h: 1.0, zone: None,
        }
    }
    /// Largeur vue au zoom 1, par rapport à un bloc ordinaire. Une grande zone ne se voit pas d'un coup.
    fn wide(&self) -> f64 {
        self.lens.filter(|_| self.zone.is_none()).map_or(1.0, |l| l.wide)
    }
    /// Choisit l'objectif du monde regardé. À faire suivre d'un `resize`.
    pub fn look_at(&mut self, drawn: Option<&cel::Style>) {
        self.lens = drawn.map(|s| Lens { wide: s.wide, pitch: s.pitch });
        self.target.y = drawn.map_or(-0.75, |s| s.middle);
    }
    /// Prépare la vue d'une grande zone, ou d'un bloc ordinaire. À appeler après `look_at`.
    pub fn survey(&mut self, zone: Option<f64>) {
        self.zone = zone;
    }
    /// Zoom qui fait tenir toute la zone à l'écran.
    fn whole(half: f64) -> f64 {
        VIEW / (half * 3.05)
    }
    /// Bornes du zoom.
    fn range(&self) -> (f64, f64) {
        self.zone.map_or((FAR, NEAR), |r| (Self::whole(r), ZONE_NEAR))
    }
    /// Suit le héros d'une grande zone ; en prenant du recul, la vue se recentre sur la zone entière.
    pub fn follow(&mut self, hero: DVec3, dt: f64) {
        let Some(half) = self.zone else { return };
        let far = Self::whole(half);
        let near = crate::math::smooth(far, far * 2.4, self.now.zoom);
        // près du bord, elle le laisse s'écarter du milieu plutôt que de montrer le vide
        let keep = half - (5.5 / self.now.zoom.max(1.0)).min(5.5);
        let hero = DVec3::new(hero.x.clamp(-keep, keep), hero.y, hero.z.clamp(-keep, keep));
        let to = self.target.lerp(hero + DVec3::Y * 0.7, near);
        self.focus += (to - self.focus) * (1.0 - (-dt * 7.0).exp());
    }
    /// Se place au repos, ou au départ de l'intro.
    pub fn rest(&mut self, intro: bool) {
        self.to = Pose { yaw: FRONT, pitch: self.lens.map_or(0.56, |l| l.pitch), zoom: 1.0 };
        self.now = if intro { Pose { yaw: FRONT - 1.9, pitch: if self.lens.is_some() { 0.8 } else { 0.95 }, zoom: 0.72 } } else { self.to };
        if let (true, Some(half)) = (intro, self.zone) {
            self.now = Pose { yaw: FRONT - 0.5, pitch: 0.8, zoom: Self::whole(half) };
        }
        self.speed = [0.0; 2];
        self.focus = self.target;
        self.anchor = None;
    }
    /// Se place d'un coup.
    pub fn jump(&mut self, p: Pose, focus: DVec3) {
        (self.now, self.to, self.speed, self.focus, self.anchor) = (p, p, [0.0; 2], focus, None);
    }
    /// `w`, `h` : taille de la fenêtre en pixels ; `dpr` : pixels par pixel CSS.
    pub fn resize(&mut self, w: u32, h: u32, dpr: f64) {
        let (w, h) = (w.max(1) as f64, h.max(1) as f64);
        let px = if self.lens.is_some() { (w.min(h) / 1800.0).max(1.0) } else { round(PIXEL * dpr).min(((w * 1.15).min(h) / LINES).floor()).max(1.0) };
        self.canvas = Canvas { w: (w / px).ceil() as u32, h: (h / px).ceil() as u32, px };
        let (wide, room) = self.lens.map_or((VIEW, 1.0), |_| (WIDE * self.wide(), 0.96));
        self.half_h = wide / 2.0 * (room / self.aspect()).max(1.0);
    }
    /// Cadrage libre, pour les vignettes : `unit` est la taille d'un pixel dans le monde.
    pub fn frame(&mut self, w: u32, h: u32, unit: f64) {
        self.canvas = Canvas { w, h, px: 1.0 };
        self.half_h = h as f64 * unit * self.wide() / 2.0;
    }
    fn aspect(&self) -> f64 {
        self.canvas.w as f64 / self.canvas.h as f64
    }
    /// Un pixel de la vue, en unités du monde.
    fn unit(&self) -> f64 {
        self.half_h * 2.0 / self.canvas.h as f64
    }

    pub fn drag(&mut self, dx: f64, dy: f64, dt: f64, window: f64) {
        let k = 4.2 / window;
        let (yaw, pitch) = (-dx * k, dy * k * 0.7);
        self.to.yaw += yaw;
        self.to.pitch += pitch;
        self.speed = [clamp(lerp(self.speed[0], yaw / dt, 0.35), -4.5, 4.5), clamp(lerp(self.speed[1], pitch / dt, 0.35), -2.0, 2.0)];
    }
    pub fn zoom_by(&mut self, k: f64, anchor: impl FnOnce() -> DVec3) {
        let (far, near) = self.range();
        self.to.zoom = clamp(self.to.zoom * k, far, near);
        if k > 1.0 && self.zone.is_none() {
            self.anchor = Some(anchor());
        }
    }
    /// Fait glisser la vue. `held` : un doigt tient le bloc ; `age` : seconde de l'intro.
    pub fn steer(&mut self, dt: f64, age: f64, held: bool) {
        let lo = if self.zone.is_some() { ZONE_LO } else { LO };
        if held {
            self.to.pitch = clamp(self.to.pitch, lo - 0.08, HI + 0.08);
        } else {
            self.to.yaw += self.speed[0] * dt;
            self.to.pitch += self.speed[1] * dt;
            self.speed = self.speed.map(|v| v * (-dt * 3.2).exp());
            self.to.pitch = lerp(self.to.pitch, clamp(self.to.pitch, lo, HI), 1.0 - (-dt * 9.0).exp());
        }
        let ease = 1.0 - (-dt * if age < 3.0 && !held { 1.9 } else { 15.0 }).exp();
        self.now.yaw += (self.to.yaw - self.now.yaw) * ease;
        self.now.pitch += (self.to.pitch - self.now.pitch) * ease;
        let was = self.now.zoom.max(1.0);
        self.now.zoom += (self.to.zoom - self.now.zoom) * (1.0 - (-dt * if age < 3.0 { 2.2 } else { 10.0 }).exp());
        if self.zone.is_some() {
            return; // `follow` s'occupe du point visé
        }
        let now = self.now.zoom.max(1.0);
        if let (true, Some(a)) = (now > was, self.anchor) {
            self.focus = (self.focus - a) * (was / now) + a;
        } else if now < was {
            self.focus = (self.focus - self.target) * ((now - 1.0) / (was - 1.0)) + self.target;
        }
    }

    /// `hover` : le studio monte et descend sous un bloc pixel art, toujours par pixels entiers.
    pub fn camera(&self, time: f64, hover: bool) -> Camera {
        let Pose { yaw, pitch, zoom } = self.now;
        let cp = pitch.cos();
        let dir = DVec3::new(yaw.sin() * cp, pitch.sin(), yaw.cos() * cp);
        let right = DVec3::new(yaw.cos(), 0.0, -yaw.sin());
        let up = dir.cross(right);
        let (hh, aspect) = (self.half_h, self.aspect());
        let look = |position: DVec3| DMat4::from_cols(right.extend(0.0), up.extend(0.0), dir.extend(0.0), position.extend(1.0)).inverse();
        if self.lens.is_some() {
            let spread = (LENS * std::f64::consts::PI / 360.0).tan();
            // devant un bloc, l'objectif se resserre ; dans une grande zone, la caméra s'approche
            let (away, k, near, far) = match self.zone {
                Some(r) => {
                    let away = hh / spread / zoom;
                    (away, spread, (away - r * 1.7).max(away * 0.2), away + r * 6.0)
                }
                None => (hh / spread, spread / zoom, 4.0, 170.0),
            };
            let position = self.focus + dir * away;
            let proj = DMat4::from_cols(
                DVec4::new(1.0 / (k * aspect), 0.0, 0.0, 0.0),
                DVec4::new(0.0, 1.0 / k, 0.0, 0.0),
                DVec4::new(0.0, 0.0, -far / (far - near), -1.0),
                DVec4::new(0.0, 0.0, -far * near / (far - near), 0.0),
            );
            let half = [hh * aspect / zoom, hh / zoom];
            return Camera { right, up, dir, position, view: look(position), proj, half, near, far, px: self.unit() / zoom, yaw, zoom, floor: 0.0, focus: self.focus };
        }
        if let Some(r) = self.zone {
            // la vue avance par pixels entiers : le décor glisse sans scintiller
            let px = self.unit() / zoom;
            let whole = |axis: DVec3| axis * (round(self.focus.dot(axis) / px) * px - self.focus.dot(axis));
            let centre = self.focus + whole(right) + whole(up);
            let away = r * 4.0;
            let position = centre + dir * away;
            let half = [hh * aspect / zoom, hh / zoom];
            let (near, far) = (1.0, away * 2.2);
            return Camera {
                right, up, dir, position, view: look(position), proj: ortho(half[0], half[1], near, far), half, near, far, px, yaw, zoom,
                floor: -H - STUDIO.gap, focus: centre,
            };
        }
        let step = self.unit() / zoom / cp;
        let sway = if hover { round((time / STUDIO.period * std::f64::consts::TAU).sin() * STUDIO.sway / step) * step } else { 0.0 };
        let centre = self.focus - DVec3::Y * sway;
        let position = centre + dir * 40.0;
        let half = [hh * aspect / zoom, hh / zoom];
        let (near, far) = (1.0, 90.0);
        Camera {
            right, up, dir, position, view: look(position), proj: ortho(half[0], half[1], near, far), half, near, far,
            px: self.unit() / zoom, yaw, zoom, floor: -H - STUDIO.gap - sway, focus: centre,
        }
    }
    /// Rayon sous un point de l'écran (−1 à 1), et le point du plan de visée.
    pub fn ray(&self, x: f64, y: f64, time: f64, hover: bool) -> (DVec3, DVec3, DVec3) {
        let c = self.camera(time, hover);
        if self.lens.is_some() {
            let at = self.focus + c.right * (x * c.half[0]) + c.up * (y * c.half[1]);
            return (c.position, (at - c.position).normalize(), at);
        }
        let origin = c.position + c.right * (x * c.half[0]) + c.up * (y * c.half[1]);
        (origin, -c.dir, origin - c.dir * (c.position - c.focus).length())
    }
}
impl Default for View {
    fn default() -> Self {
        Self::new()
    }
}
/// Projection sans perspective, profondeur de 0 à 1.
pub fn ortho(half_w: f64, half_h: f64, near: f64, far: f64) -> DMat4 {
    DMat4::from_cols(
        DVec4::new(1.0 / half_w, 0.0, 0.0, 0.0),
        DVec4::new(0.0, 1.0 / half_h, 0.0, 0.0),
        DVec4::new(0.0, 0.0, -1.0 / (far - near), 0.0),
        DVec4::new(0.0, 0.0, -near / (far - near), 1.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn views() -> [View; 2] {
        let style = cel::Style::default();
        [None, Some(&style)].map(|s| {
            let mut v = View::new();
            v.look_at(s);
            v.resize(1200, 800, 1.0);
            v.rest(false);
            v
        })
    }
    /// Le rayon sous un point de l'écran doit retomber sur ce point.
    #[test]
    fn rays_match_the_picture() {
        for v in views() {
            let c = v.camera(3.0, true);
            for (x, y) in [(0.0, 0.0), (0.4, -0.7), (-0.9, 0.3)] {
                let (o, d, _) = v.ray(x, y, 3.0, true);
                let p = (c.proj * c.view).project_point3(o + d * 40.0);
                assert!((p.x - x).abs() < 1e-9 && (p.y - y).abs() < 1e-9, "{p} au lieu de {x} {y}");
            }
        }
    }
    /// Le zoom d'une grande zone dessinée garde la même image autour du héros, de loin comme de près.
    #[test]
    fn drawn_zone_keeps_its_scale() {
        let style = cel::Style { size: 28.0, wide: 4.9, ..Default::default() };
        let mut v = View::new();
        v.look_at(Some(&style));
        v.survey(Some(28.0));
        v.resize(1200, 800, 1.0);
        for zoom in [View::whole(28.0), 1.0, ZONE_NEAR] {
            v.jump(Pose { yaw: 0.7, pitch: 0.5, zoom }, DVec3::new(20.0, 1.0, -20.0));
            let c = v.camera(3.0, true);
            let p = (c.proj * c.view).project_point3(v.focus + c.right * c.half[0]);
            assert!((p.x - 1.0).abs() < 1e-9 && p.y.abs() < 1e-9 && (0.0..1.0).contains(&p.z), "{p}");
            let (o, d, _) = v.ray(0.4, -0.7, 3.0, true);
            let p = (c.proj * c.view).project_point3(o + d * o.distance(v.focus));
            assert!((p.x - 0.4).abs() < 1e-9 && (p.y + 0.7).abs() < 1e-9, "{p}");
        }
    }
    #[test]
    fn zoom_stays_within_limits_and_comes_back() {
        for mut v in views() {
            let rest = v.focus;
            v.zoom_by(100.0, || DVec3::new(2.0, 0.0, 1.0));
            (0..200).for_each(|_| v.steer(0.05, 10.0, false));
            assert!((v.now.zoom - NEAR).abs() < 1e-3 && v.focus.distance(rest) > 0.5);
            v.zoom_by(0.001, || unreachable!());
            (0..200).for_each(|_| v.steer(0.05, 10.0, false));
            assert!((v.now.zoom - FAR).abs() < 1e-3 && v.focus.distance(rest) < 1e-3);
        }
    }
}
