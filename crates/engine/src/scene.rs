//! Scène : un arbre de nœuds qui portent des maillages. Rien ici ne dépend de la carte graphique.

use crate::texture::TextureRef;
use glam::{DMat4, DQuat, DVec3};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeId(pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cull {
    /// Faces arrière cachées ; ce sont elles qui portent l'ombre.
    Back,
    /// Faces avant cachées (contours à l'encre).
    Front,
    /// Visible des deux côtés.
    None,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Blend {
    Opaque,
    Alpha,
    Additive,
}

/// Une matière : un shader WGSL, ses textures et ses réglages.
///
/// Le shader déclare `vs` et `fs`. S'il a besoin d'une ombre découpée ou placée autrement que ses
/// sommets, il déclare aussi `vs_shadow` et `fs_shadow` ; sinon le moteur projette `@location(0)`.
#[derive(Debug)]
pub struct Material {
    /// Nom unique du shader, qui sert aussi de nom de fichier pour le remplacer à chaud.
    pub name: &'static str,
    pub source: &'static str,
    pub textures: Vec<TextureRef>,
    /// Réglages lus par le shader dans `params`.
    pub params: [[f32; 4]; 4],
    pub cull: Cull,
    pub blend: Blend,
    pub depth_write: bool,
    pub depth_test: bool,
}
impl Material {
    pub fn new(name: &'static str, source: &'static str) -> Self {
        Self { name, source, textures: vec![], params: [[0.0; 4]; 4], cull: Cull::Back, blend: Blend::Opaque, depth_write: true, depth_test: true }
    }
    pub fn texture(mut self, t: &TextureRef) -> Self {
        self.textures.push(t.clone());
        self
    }
    pub fn param(mut self, i: usize, v: [f32; 4]) -> Self {
        self.params[i] = v;
        self
    }
    pub fn color(self, i: usize, c: impl Into<crate::color::Color>) -> Self {
        let [r, g, b] = c.into().f32();
        self.param(i, [r, g, b, 0.0])
    }
    pub fn double_sided(mut self) -> Self {
        self.cull = Cull::None;
        self
    }
    pub fn cull(mut self, c: Cull) -> Self {
        self.cull = c;
        self
    }
    /// Lumière ajoutée à l'image, sans écrire la profondeur.
    pub fn additive(mut self) -> Self {
        self.blend = Blend::Additive;
        self.depth_write = false;
        self
    }
    pub fn alpha(mut self) -> Self {
        self.blend = Blend::Alpha;
        self.depth_write = false;
        self
    }
    pub fn through(mut self) -> Self {
        self.depth_test = false;
        self
    }
    /// Le shader fournit sa propre ombre.
    pub fn own_shadow(&self) -> bool {
        self.source.contains("fn vs_shadow")
    }
}

/// Suite de nombres rangés par sommet ou par exemplaire.
#[derive(Clone, Debug, Default)]
pub struct Stream {
    /// Nombre de composantes de chaque attribut, dans l'ordre des `@location`.
    pub layout: Vec<u32>,
    pub data: Vec<f32>,
}
impl Stream {
    pub fn stride(&self) -> usize {
        self.layout.iter().sum::<u32>() as usize
    }
    pub fn count(&self) -> usize {
        self.data.len() / self.stride().max(1)
    }
    /// Entrelace plusieurs listes : `(composantes, valeurs)`.
    pub fn zip(parts: &[(u32, &[f32])]) -> Self {
        let n = parts[0].1.len() / parts[0].0 as usize;
        let mut data = Vec::with_capacity(parts.iter().map(|p| p.1.len()).sum());
        for i in 0..n {
            for (k, v) in parts {
                let k = *k as usize;
                data.extend_from_slice(&v[i * k..(i + 1) * k]);
            }
        }
        Self { layout: parts.iter().map(|p| p.0).collect(), data }
    }
}

/// Premier `@location` des données par exemplaire.
pub const INSTANCE_LOCATION: u32 = 8;

#[derive(Debug)]
pub struct Mesh {
    pub material: Arc<Material>,
    pub vertices: Stream,
    pub index: Vec<u32>,
    pub instances: Option<Stream>,
    pub cast_shadow: bool,
    /// Les plus grands passent après les autres.
    pub order: i32,
    /// Boule qui contient tout, dans le repère du nœud : hors de la vue, rien n'est dessiné.
    /// `None` : toujours dessiné.
    pub bounds: Option<(DVec3, f64)>,
}
/// Boule autour de points rangés tous les `stride` nombres.
pub fn bounds(data: &[f32], stride: usize, margin: f64) -> Option<(DVec3, f64)> {
    let at = |p: &[f32]| DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64);
    let (mut lo, mut hi) = (DVec3::INFINITY, DVec3::NEG_INFINITY);
    for p in data.chunks_exact(stride) {
        lo = lo.min(at(p));
        hi = hi.max(at(p));
    }
    (lo.x <= hi.x).then(|| ((lo + hi) * 0.5, (hi - lo).length() * 0.5 + margin))
}
/// Partage des exemplaires en carreaux de `tile` de côté, d'après leur position.
pub fn tiles(data: Vec<f32>, stride: usize, tile: Option<f64>) -> Vec<Vec<f32>> {
    let Some(tile) = tile else { return vec![data] };
    let mut out: std::collections::BTreeMap<(i32, i32), Vec<f32>> = Default::default();
    for p in data.chunks_exact(stride) {
        let cell = |v: f32| (v as f64 / tile).floor() as i32;
        out.entry((cell(p[0]), cell(p[2]))).or_default().extend(p);
    }
    out.into_values().collect()
}

#[derive(Debug)]
pub struct Node {
    pub name: String,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub position: DVec3,
    pub rotation: DQuat,
    pub scale: DVec3,
    pub visible: bool,
    pub meshes: Vec<Arc<Mesh>>,
    /// Données par exemplaire qui changent d'une image à l'autre.
    pub live: Option<Live>,
}
#[derive(Debug)]
pub struct Live {
    pub data: Vec<f32>,
    /// À augmenter à chaque changement.
    pub version: u64,
}

#[derive(Debug, Default)]
pub struct Scene {
    pub nodes: Vec<Node>,
}

impl Scene {
    pub const ROOT: NodeId = NodeId(0);

    pub fn new() -> Self {
        let mut s = Self::default();
        s.node(None, "racine");
        s
    }
    fn node(&mut self, parent: Option<NodeId>, name: &str) -> NodeId {
        let id = NodeId(self.nodes.len());
        self.nodes.push(Node {
            name: name.into(),
            parent,
            children: vec![],
            position: DVec3::ZERO,
            rotation: DQuat::IDENTITY,
            scale: DVec3::ONE,
            visible: true,
            meshes: vec![],
            live: None,
        });
        if let Some(p) = parent {
            self.nodes[p.0].children.push(id);
        }
        id
    }
    /// Nouveau groupe vide sous `parent`.
    pub fn group(&mut self, parent: NodeId, name: &str) -> NodeId {
        self.node(Some(parent), name)
    }
    pub fn mesh(&mut self, node: NodeId, m: Mesh) {
        self.nodes[node.0].meshes.push(Arc::new(m));
    }
    pub fn at(&mut self, id: NodeId, x: f64, y: f64, z: f64) -> &mut Self {
        self[id].position = DVec3::new(x, y, z);
        self
    }
    pub fn turn(&mut self, id: NodeId, x: f64, y: f64, z: f64) -> &mut Self {
        self[id].rotation = crate::geometry::euler([x, y, z]);
        self
    }
    /// Range `child` sous un autre nœud.
    pub fn attach(&mut self, child: NodeId, parent: NodeId) {
        if let Some(p) = self[child].parent {
            self[p].children.retain(|c| *c != child);
        }
        self[child].parent = Some(parent);
        self[parent].children.push(child);
    }
    /// Matrice monde et visibilité de chaque nœud.
    pub fn world(&self) -> Vec<Option<DMat4>> {
        let mut out = vec![None; self.nodes.len()];
        self.walk(Self::ROOT, DMat4::IDENTITY, &mut out);
        out
    }
    fn walk(&self, id: NodeId, parent: DMat4, out: &mut [Option<DMat4>]) {
        let n = &self[id];
        if !n.visible {
            return;
        }
        let m = parent * DMat4::from_scale_rotation_translation(n.scale, n.rotation, n.position);
        out[id.0] = Some(m);
        for c in &n.children {
            self.walk(*c, m, out);
        }
    }
}
impl std::ops::Index<NodeId> for Scene {
    type Output = Node;
    fn index(&self, i: NodeId) -> &Node {
        &self.nodes[i.0]
    }
}
impl std::ops::IndexMut<NodeId> for Scene {
    fn index_mut(&mut self, i: NodeId) -> &mut Node {
        &mut self.nodes[i.0]
    }
}
