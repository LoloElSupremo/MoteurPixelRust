//! Le rendu pixel art : matières, végétation, bloc de terre et particules.

pub mod block;
pub mod builder;
pub mod foliage;
pub mod liquid;
pub mod particles;

use crate::scene::Material;
use crate::texture::{detail, grass_texture, leaf_texture, TextureRef};
use std::collections::HashMap;
use std::sync::Arc;

pub mod shaders {
    //! Les shaders du rendu pixel art. Tous se compilent à la suite de `frame.wgsl` et `common.wgsl`.
    pub const COMMON: &str = include_str!("../shaders/pixel/common.wgsl");
    pub const PARTICLES: &str = include_str!("../shaders/pixel/particles.wgsl");
    pub const POST: &str = include_str!("../shaders/pixel/post.wgsl");
    pub const SOLID: &str = include_str!("../shaders/pixel/solid.wgsl");
    pub const GLOW: &str = include_str!("../shaders/pixel/glow.wgsl");
    pub const EARTH: &str = include_str!("../shaders/pixel/earth.wgsl");
    pub const LEAVES: &str = include_str!("../shaders/pixel/leaves.wgsl");
    pub const GRASS: &str = include_str!("../shaders/pixel/grass.wgsl");
    pub const SPRITES: &str = include_str!("../shaders/pixel/sprites.wgsl");
    pub const FALL: &str = include_str!("../shaders/pixel/fall.wgsl");
    pub const DUST: &str = include_str!("../shaders/pixel/dust.wgsl");
    pub const SPLASH: &str = include_str!("../shaders/pixel/splash.wgsl");
    pub const SPARKLES: &str = include_str!("../shaders/pixel/sparkles.wgsl");
}

/// Matières et textures partagées par les objets d'un monde pixel art.
#[derive(Default)]
pub struct Look {
    textures: HashMap<&'static str, TextureRef>,
    materials: HashMap<&'static str, Arc<Material>>,
    /// Le constructeur livre alors des modèles dessinés à l'encre au lieu de pixel art.
    pub redraw: Option<crate::cel::redraw::Redraw>,
}
impl Look {
    pub fn new() -> Self {
        Self::default()
    }
    /// Matière du constructeur : `flat`, `plaster`, `wood`, `bark`, `stone`, `tile`, `glow`.
    pub fn solid(&mut self, name: &'static str) -> Arc<Material> {
        let textures = &mut self.textures;
        self.materials
            .entry(name)
            .or_insert_with(|| builder::solid_material(name, |t| textures.entry(t).or_insert_with(|| detail(t)).clone()))
            .clone()
    }
    /// Ajoute ou remplace une matière du constructeur.
    pub fn set(&mut self, name: &'static str, m: Material) {
        self.materials.insert(name, Arc::new(m));
    }
    pub fn leaf_texture(&mut self) -> TextureRef {
        self.textures.entry("*feuilles").or_insert_with(leaf_texture).clone()
    }
    pub fn grass_texture(&mut self) -> TextureRef {
        self.textures.entry("*herbe").or_insert_with(grass_texture).clone()
    }
}
