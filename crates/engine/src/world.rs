//! Ce qu'un monde doit fournir au moteur.

use crate::cel;
use crate::math::{lerp, H};
use crate::scene::{NodeId, Scene};
use crate::studio::STUDIO;
use glam::{DVec3, Vec3Swizzles};

/// Éclairage d'un monde pixel art.
#[derive(Clone, Debug)]
pub struct Light {
    /// Soleil, contre-jour, lumière du regard : couleur et puissance.
    pub key: (&'static str, f64),
    pub rim: (&'static str, f64),
    pub fill: (&'static str, f64),
    pub sky: &'static str,
    pub earth: &'static str,
    pub sky_power: f64,
    /// Rayons, du plus faible au plus fort.
    pub rays: [&'static str; 2],
    /// Lumière qui atteint le sol du studio.
    pub pool: [f64; 3],
}
impl Default for Light {
    fn default() -> Self {
        Self {
            key: ("#ffd9a0", 4.1), rim: ("#ffffff", 0.0), fill: ("#ffffff", 1.0), sky: "#ffffff", earth: "#ffffff", sky_power: 0.0,
            rays: ["#ffc47c", "#ffefc8"], pool: [0.0; 3],
        }
    }
}

/// L'un des deux rendus.
#[derive(Clone, Debug)]
pub enum Look {
    Pixel(Light),
    Drawn(cel::Style),
}

/// Lampe ponctuelle. Un bloc en a six au plus ; dans une grande zone, seules les six plus proches du regard éclairent.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub color: &'static str,
    pub power: f64,
    pub reach: f64,
    pub at: [f64; 3],
}
pub const MAX_LAMPS: usize = 6;

/// Forme simple que le pointeur peut toucher.
#[derive(Clone, Copy, Debug)]
pub enum Solid {
    Cuboid([f64; 3], [f64; 3]),
    Ball([f64; 3], f64),
}
impl Solid {
    /// Distance le long du rayon.
    pub fn hit(&self, origin: DVec3, dir: DVec3) -> Option<f64> {
        match *self {
            Solid::Cuboid(a, b) => {
                let (t0, t1) = ((DVec3::from(a) - origin) / dir, (DVec3::from(b) - origin) / dir);
                let (near, far) = (t0.min(t1).max_element(), t0.max(t1).min_element());
                (near <= far && far >= 0.0).then_some(if near >= 0.0 { near } else { far })
            }
            Solid::Ball(c, r) => {
                let to = DVec3::from(c) - origin;
                let mid = to.dot(dir);
                let off = to.length_squared() - mid * mid;
                let half = (r * r - off).max(0.0).sqrt();
                (off <= r * r && mid + half >= 0.0).then_some(if mid - half >= 0.0 { mid - half } else { mid + half })
            }
        }
    }
}

/// Un monde construit : sa scène et tout ce que le moteur doit savoir pour la montrer.
pub struct Stage {
    pub scene: Scene,
    /// Le bloc et tout ce qui est posé dessus.
    pub root: NodeId,
    /// Caché sur les vignettes du menu : trop petit pour s'y voir.
    pub air: Vec<NodeId>,
    pub solids: Vec<Solid>,
    pub look: Look,
    pub lamps: Vec<Lamp>,
    pub sparks: Option<cel::sparks::Sparks>,
    /// Demi-largeur d'une grande zone à parcourir, au lieu d'un bloc posé dans le studio.
    pub zone: Option<f64>,
}
impl Stage {
    pub fn new(look: Look) -> Self {
        let mut scene = Scene::new();
        let root = scene.group(Scene::ROOT, "monde");
        let sparks = match &look {
            Look::Drawn(st) => Some(cel::set(&mut scene, st)),
            Look::Pixel(_) => None,
        };
        Self { scene, root, air: vec![], solids: vec![], look, lamps: vec![], sparks, zone: None }
    }
    pub fn drawn(&self) -> Option<&cel::Style> {
        match &self.look {
            Look::Drawn(st) => Some(st),
            Look::Pixel(_) => None,
        }
    }
    /// Le bloc d'un monde dessiné monte, descend et penche un peu.
    fn float(&mut self, t: f64, on: bool) {
        let Some(hover) = self.drawn().map(|s| if on { s.hover } else { 0.0 }) else { return };
        let y = ((t / STUDIO.period * std::f64::consts::TAU).sin() + (t * 0.41).sin() * 0.35 * (hover - 1.0)) * STUDIO.sway * hover;
        let root = &mut self.scene[self.root];
        root.position.y += y;
        root.rotation = crate::geometry::euler([(t * 0.7).sin() * 0.007 * hover, 0.0, (t * 0.6).cos() * 0.008 * hover]);
    }
    /// Point du modèle sous un rayon.
    pub fn pick(&self, origin: DVec3, dir: DVec3) -> Option<DVec3> {
        self.solids.iter().filter_map(|s| s.hit(origin, dir)).min_by(f64::total_cmp).map(|d| origin + dir * d)
    }
}

/// Ce qui s'est passé depuis la dernière image.
#[derive(Clone, Copy, Debug)]
pub struct Tick {
    pub time: f64,
    pub dt: f64,
    /// Secondes depuis le début de l'intro.
    pub age: f64,
    /// Hauteur du bloc qui flotte.
    pub bob: f64,
    pub yaw: f64,
    /// Le bloc ne flotte pas : captures et mouvement réduit.
    pub held: bool,
}

/// Durée de l'intro, en secondes.
pub const INTRO: f64 = 6.0;

/// L'intro : les choses jaillissent l'une après l'autre.
pub struct Growth(pub f64);
fn spring(t: f64) -> f64 {
    if t <= 0.0 {
        0.0001
    } else if t >= 1.6 {
        1.0
    } else {
        1.0 - (-5.2 * t).exp() * (9.5 * t).cos()
    }
}
impl Growth {
    /// Le bloc monte du sol.
    pub fn block(&self, s: &mut Scene, id: NodeId) {
        let c = spring(self.0 / 1.1);
        s[id].scale = DVec3::new(lerp(0.4, 1.0, c), c.max(0.001), 0.0).xyx();
        s[id].position.y = -H * (1.0 - c);
    }
    /// Un objet pousse à partir de `delay` secondes.
    pub fn sprout(&self, s: &mut Scene, id: NodeId, delay: f64) {
        let c = spring(self.0 - delay);
        s[id].visible = self.0 > delay;
        s[id].scale = DVec3::new(lerp(0.6, 1.0, c), c.max(0.001), 0.0).xyx();
    }
    /// Un objet apparaît d'un coup.
    pub fn after(&self, s: &mut Scene, id: NodeId, delay: f64) {
        s[id].visible = self.0 > delay;
    }
}

/// La vie d'un monde : son intro et ses mouvements.
pub trait Life {
    fn grow(&mut self, stage: &mut Stage, g: &Growth);
    fn update(&mut self, stage: &mut Stage, t: &Tick);
    /// Déclenche tout de suite le grand événement du monde, s'il en a un.
    fn event(&mut self) {}

    // --- grandes zones seulement
    /// Celui que la caméra suit.
    fn hero(&self) -> Option<DVec3> {
        None
    }
    /// Envoie le héros au point du sol sous ce rayon.
    fn go(&mut self, _origin: DVec3, _dir: DVec3) {}
    /// Direction donnée au clavier, sur le sol : x, z. Nulle quand rien n'est enfoncé.
    fn walk(&mut self, _dir: [f64; 2]) {}
}

pub struct World {
    pub stage: Stage,
    pub life: Box<dyn Life>,
}
impl World {
    pub fn update(&mut self, mut t: Tick) {
        self.stage.float(t.time, !t.held);
        t.bob = self.stage.scene[self.stage.root].position.y;
        self.life.update(&mut self.stage, &t);
        if let Some(s) = &mut self.stage.sparks {
            s.update(&mut self.stage.scene, t.dt);
        }
    }
    pub fn grow(&mut self, age: f64) {
        self.life.grow(&mut self.stage, &Growth(age));
    }
}

/// Carte d'identité d'un monde : lisible sans le construire.
#[derive(Clone, Copy)]
pub struct Meta {
    pub id: &'static str,
    pub name: &'static str,
    /// Couleur de la carte du menu sous le pointeur.
    pub tint: &'static str,
    pub drawn: bool,
    /// Lieux à voir de près : nom, puis lacet, tangage, zoom et point visé.
    pub views: &'static [(&'static str, [f64; 6])],
    pub build: fn() -> World,
}
