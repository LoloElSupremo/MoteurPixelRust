//! Le rendu dessiné : aplats, trait d'encre, lampes en anneaux et brume.

pub mod block;
pub mod crop;
pub mod redraw;
pub mod shapes;
pub mod sparks;

use crate::color::Color;
use crate::geometry::Geo;
use crate::math::PI;
use crate::scene::{Material, Mesh, NodeId, Scene, Stream};
use crate::studio::STUDIO;
use glam::DVec3;
use sparks::Sparks;
use std::fmt::Write;
use std::sync::Arc;

pub mod shaders {
    pub const COMMON: &str = include_str!("../shaders/cel/common.wgsl");
    pub const POST: &str = include_str!("../shaders/cel/post.wgsl");
    pub const BODY: &str = include_str!("../shaders/cel/body.wgsl");
    pub const OUTLINE: &str = include_str!("../shaders/cel/outline.wgsl");
    pub const RIM: &str = include_str!("../shaders/cel/rim.wgsl");
    pub const FLAME: &str = include_str!("../shaders/cel/flame.wgsl");
    pub const HALO: &str = include_str!("../shaders/cel/halo.wgsl");
    pub const STUDIO: &str = include_str!("../shaders/cel/studio.wgsl");
    pub const BEAMS: &str = include_str!("../shaders/cel/beams.wgsl");
    pub const FLIES: &str = include_str!("../shaders/cel/flies.wgsl");
    pub const SPARKS: &str = include_str!("../shaders/cel/sparks.wgsl");
    pub const AIR: &str = include_str!("../shaders/cel/air.wgsl");
    pub const MISTY: &str = include_str!("../shaders/cel/misty.wgsl");
    pub const CROP: &str = include_str!("../shaders/cel/crop.wgsl");
    pub const CROP_INK: &str = include_str!("../shaders/cel/crop_ink.wgsl");
}

/// L'air d'un monde dessiné : rayons entre les nuages, brume qui coule au sol, halo de ce qui brille.
#[derive(Clone, Debug)]
pub struct Air {
    /// Rayons du soleil : couleur et force.
    pub ray: (&'static str, f64),
    /// Part du ciel qui laisse passer la lumière, 0 à 1.
    pub open: f64,
    /// Brume : couleur, épaisseur au sol, hauteur où elle se perd.
    pub mist: (&'static str, f64, f64),
    /// Voile léger dans tout l'air.
    pub veil: f64,
    /// Lumière que les lampes laissent dans la brume.
    pub lamps: f64,
    /// Force du halo, et éclat de ce qui brille de soi-même.
    pub halo: f64,
    pub emit: f64,
    /// Étalonnage : noir écrasé, contraste, saturation, assombrissement des coins.
    pub grade: [f64; 4],
}

/// Tout ce qui fait le style d'un monde dessiné.
#[derive(Clone, Debug)]
pub struct Style {
    /// Demi-largeur du bloc, et largeur par rapport à un bloc ordinaire.
    pub size: f64,
    pub wide: f64,
    /// Distance du sol sous le bloc.
    pub below: f64,
    /// Ampleur du flottement.
    pub hover: f64,
    /// Hauteur que la caméra regarde, et inclinaison de départ.
    pub middle: f64,
    pub pitch: f64,
    pub ink: f64,
    pub ink_color: &'static str,
    /// Bord de l'ombre, douceur, seuil de la lumière vive.
    pub ramp: [f64; 3],
    /// Couleur de l'ombre, du soleil et du regard.
    pub tint: &'static str,
    pub key: &'static str,
    pub fill: &'static str,
    pub light: f64,
    /// Irrégularité du bord de l'ombre.
    pub paint: f64,
    pub rim: (&'static str, f64),
    /// Force des lampes.
    pub glow: f64,
    pub sun: [f64; 3],
    pub beams: f64,
    pub pool: f64,
    /// Couleurs des lucioles.
    pub soul: [&'static str; 2],
    /// Gravure : nombre de tailles dans la hauteur de l'image, et clarté du papier entre elles. À 0, l'ombre est un aplat.
    pub hatch: [f64; 2],
    /// Liseré des silhouettes à détacher : couleur et largeur.
    pub line: (&'static str, f64),
    /// Rayons et brume ; `None` pour une image nette, sans passe de plus.
    pub air: Option<Air>,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            size: crate::math::S, wide: 1.0, below: crate::math::H + 2.3, hover: 1.0, middle: -0.75, pitch: 0.46, ink: 0.034, ink_color: "#241a38",
            ramp: [0.14, 0.05, 0.78], tint: "#8a83b8", key: "#ffffff", fill: "#4c4668", light: 0.14, paint: 0.26, rim: ("#ffd9a8", 0.5), glow: 1.25,
            sun: [-0.35, 0.72, 0.6], beams: 0.5, pool: 1.0, soul: ["#9fe8ff", "#f2fdff"], hatch: [0.0, 0.0], line: ("#ffffff", 0.03), air: None,
        }
    }
}
impl Style {
    pub fn sun_dir(&self) -> DVec3 {
        DVec3::from(self.sun).normalize()
    }
    /// Constantes WGSL lues par les shaders du dossier `cel`.
    pub fn prelude(&self) -> String {
        let mut s = String::new();
        for (name, c) in [("INK", self.ink_color), ("TINT", self.tint), ("KEY", self.key), ("FILL", self.fill), ("RIM", self.rim.0), ("LINE", self.line.0), ("FOG", STUDIO.far)] {
            let c = Color::from(c);
            writeln!(s, "const {name} = vec3f({:?}, {:?}, {:?});", c.r, c.g, c.b).unwrap();
        }
        let numbers = [
            ("EDGE", self.ramp[0]), ("SOFT", self.ramp[1]), ("HIGH", self.ramp[2]), ("LIGHT", self.light), ("PAINT", self.paint), ("RIM_POWER", self.rim.1),
            ("GLOW", self.glow), ("BEAMS", self.beams), ("POOL", self.pool), ("NEAR", 90.0), ("FAR", 150.0),
            ("HATCH", self.hatch[0]), ("HATCH_PAPER", self.hatch[1]), ("LINE_WIDE", self.line.1),
        ];
        for (name, v) in numbers {
            writeln!(s, "const {name} = {v:?};").unwrap();
        }
        writeln!(s, "const EMIT = {:?};", self.air.as_ref().map_or(1.0, |a| a.emit)).unwrap();
        if let Some(a) = &self.air {
            for (name, c) in [("RAY", a.ray.0), ("MIST", a.mist.0)] {
                let c = Color::from(c);
                writeln!(s, "const {name} = vec3f({:?}, {:?}, {:?});", c.r, c.g, c.b).unwrap();
            }
            let [black, contrast, colour, corners] = a.grade;
            let numbers = [
                ("RAY_POWER", a.ray.1), ("OPEN", a.open), ("MIST_THICK", a.mist.1), ("MIST_TALL", a.mist.2), ("VEIL", a.veil), ("LAMP_AIR", a.lamps), ("HALO", a.halo),
                ("BLACK", black), ("CONTRAST", contrast), ("COLOUR", colour), ("CORNERS", corners), ("SIZE", self.size),
            ];
            for (name, v) in numbers {
                writeln!(s, "const {name} = {v:?};").unwrap();
            }
        }
        s
    }
}

/// Matières partagées par les objets d'un monde dessiné.
pub struct Look {
    pub body: Arc<Material>,
    pub outline: Arc<Material>,
    pub rim: Arc<Material>,
    pub flame: Arc<Material>,
    pub halo: Arc<Material>,
}
impl Default for Look {
    fn default() -> Self {
        Self {
            body: Arc::new(Material::new("cel/body", shaders::BODY)),
            outline: Arc::new(Material::new("cel/outline", shaders::OUTLINE).cull(crate::scene::Cull::Front)),
            rim: Arc::new(Material::new("cel/rim", shaders::RIM).cull(crate::scene::Cull::Front)),
            flame: Arc::new(Material::new("cel/flame", shaders::FLAME)),
            halo: Arc::new(Material::new("cel/halo", shaders::HALO).additive()),
        }
    }
}

/// Le décor autour du bloc : sol du studio, nappes de lumière et étincelles.
pub fn set(scene: &mut Scene, st: &Style) -> Sparks {
    let floor = scene.group(Scene::ROOT, "studio");
    let mut g = Geo::circle(120.0, 64);
    g.transform(&glam::DMat4::from_rotation_x(-PI / 2.0));
    scene[floor].position.y = -st.below;
    let m = Material::new("cel/studio", shaders::STUDIO).param(0, [st.size as f32, 0.0, 0.0, 0.0]);
    let vertices = Stream::zip(&[(3, g.pos.as_flattened())]);
    scene.mesh(floor, Mesh { material: Arc::new(m), vertices, index: g.index, instances: None, cast_shadow: false, order: 0, bounds: None });

    let beams = scene.group(Scene::ROOT, "rayons");
    let mut rnd = lehmer(31);
    let wide = 15.0 * st.wide;
    let data = (0..7).flat_map(|_| [(rnd() - 0.5) * wide, (rnd() - 0.5) * wide, 0.8 + rnd() * 1.9, rnd()]).map(|v| v as f32).collect();
    let m = Material::new("cel/beams", shaders::BEAMS).double_sided().additive().param(0, [-st.below as f32, (26.0 * st.wide) as f32, 0.0, 0.0]);
    let mut mesh = shapes::quads(Arc::new(m), Stream { layout: vec![4], data });
    mesh.vertices.data = vec![-1., 0., 0., 1., 0., 0., -1., 1., 0., 1., 1., 0.];
    mesh.order = 9;
    scene.mesh(beams, mesh);
    Sparks::new(scene, 700)
}

/// Lucioles.
pub struct Flies {
    pub n: usize,
    pub near: f64,
    pub far: f64,
    pub low: f64,
    pub tall: f64,
    pub size: f64,
}
pub fn flies(scene: &mut Scene, parent: NodeId, st: &Style, f: Flies) {
    let mut rnd = lehmer(53);
    let data = (0..f.n * 4).map(|_| rnd() as f32).collect();
    let [a, b] = st.soul.map(|c| Color::from(c).f32());
    let m = Material::new("cel/flies", shaders::FLIES)
        .double_sided()
        .additive()
        .param(0, [f.near as f32, f.far as f32, f.low as f32, f.tall as f32])
        .param(1, [a[0], a[1], a[2], f.size as f32])
        .param(2, [b[0], b[1], b[2], 0.0]);
    scene.mesh(parent, shapes::quads(Arc::new(m), Stream { layout: vec![4], data }));
}
/// Générateur de Lehmer, celui des particules du rendu dessiné.
fn lehmer(seed: u64) -> impl FnMut() -> f64 {
    let mut r = seed;
    move || {
        r = r * 16807 % 2147483647;
        r as f64 / 2147483647.0
    }
}
