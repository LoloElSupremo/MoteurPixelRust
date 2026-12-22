//! La carte graphique : ombres, scène, halo et finition.
//!
//! Le moteur dessine dans une petite image (un texel par pixel d'art), que l'application agrandit
//! ensuite sur la fenêtre avec [`Blit`].

mod bloom;
mod blit;
mod gpu;
mod light;

pub use blit::{Blit, Layer};
pub use gpu::Gpu;

use crate::math::S;
use crate::scene::{Blend, Cull, Material, Mesh, NodeId};
use crate::studio::STUDIO;
use crate::texture::{cloud_texture, Format, Texture};
use crate::view::Camera;
use crate::world::{Look, Stage};
use crate::{cel, pixel};
use bloom::Bloom;
use bytemuck::{Pod, Zeroable};
use glam::Mat4;
use light::Sun;
use std::collections::HashMap;
use std::sync::Arc;

pub(crate) const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
pub(crate) const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// Format de l'image finie : valeurs déjà en sRGB.
pub const OUTPUT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const OBJECT_STEP: u64 = 256;

pub(crate) const FRAME: &str = include_str!("../shaders/frame.wgsl");
pub(crate) const SCREEN: &str = include_str!("../shaders/screen.wgsl");
pub(crate) const SRGB: &str = include_str!("../shaders/srgb.wgsl");
const SHADOW: &str = include_str!("../shaders/shadow.wgsl");

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub(crate) struct LampData {
    pub at: [f32; 4],
    pub color: [f32; 4],
}
/// Même ordre que `Frame` dans frame.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub(crate) struct FrameData {
    pub view: Mat4,
    pub proj: Mat4,
    pub camera: Mat4,
    pub shadow: Mat4,
    pub sun: [f32; 4],
    pub sun_right: [f32; 4],
    pub sun_up: [f32; 4],
    pub key: [f32; 4],
    pub rim_dir: [f32; 4],
    pub rim: [f32; 4],
    pub fill_dir: [f32; 4],
    pub fill: [f32; 4],
    pub sky: [f32; 4],
    pub earth: [f32; 4],
    pub ray_dim: [f32; 4],
    pub ray_lit: [f32; 4],
    pub pool: [f32; 4],
    pub half: [f32; 4],
    pub lens: [f32; 4],
    pub lamps: [LampData; 6],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ObjectData {
    model: Mat4,
    normal: Mat4,
}

/// Ce qu'il faut savoir pour dessiner une image.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub camera: Camera,
    pub time: f64,
    /// Seconde de l'intro.
    pub age: f64,
    /// 0 : lumières éteintes ; 1 : allumées.
    pub show: f64,
    /// Force des lampes du monde, 1 en temps normal.
    pub lamps: f64,
    pub cut: Cut,
}
/// Découpe pour les vignettes du menu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cut {
    /// Image entière.
    No,
    /// Le bloc seul sur fond transparent.
    Block,
    /// Son ombre seule.
    Shade,
}

#[derive(PartialEq, Eq, Hash, Clone)]
struct PipeKey {
    material: &'static str,
    world: u64,
    cull: Cull,
    blend: Blend,
    depth: (bool, bool),
    layout: Vec<u32>,
    instances: Vec<u32>,
    shadow: bool,
}
struct GpuMesh {
    _keep: Arc<Mesh>,
    vertices: wgpu::Buffer,
    count: u32,
    index: Option<(wgpu::Buffer, u32)>,
    instances: Option<(wgpu::Buffer, u32)>,
    version: u64,
}
struct GpuMaterial {
    _keep: Arc<Material>,
    bind: wgpu::BindGroup,
}
/// Ce que devient l'image après la scène.
#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub(crate) enum Kind {
    Pixel,
    Drawn,
    /// Dessinée, avec rayons, brume et halo.
    Misty,
}
struct Targets {
    size: (u32, u32),
    kind: Kind,
    color: wgpu::TextureView,
    normal: Option<wgpu::TextureView>,
    multi: Option<wgpu::TextureView>,
    depth: wgpu::TextureView,
    output: wgpu::Texture,
    output_view: wgpu::TextureView,
    post: wgpu::BindGroup,
    bloom: Option<Bloom>,
    /// L'air, à demi-résolution : lumière ajoutée, et part de l'image qui passe.
    air: Option<(wgpu::TextureView, wgpu::BindGroup)>,
}
struct ShadowMap {
    size: u32,
    view: wgpu::TextureView,
    bind: wgpu::BindGroup,
}

struct Item<'a> {
    mesh: &'a Arc<Mesh>,
    node: NodeId,
    object: u32,
    z: f32,
}

pub struct Renderer {
    pub gpu: Arc<Gpu>,
    frame: wgpu::Buffer,
    light: wgpu::Buffer,
    light_bind: wgpu::BindGroup,
    objects: wgpu::Buffer,
    objects_bind: wgpu::BindGroup,
    capacity: usize,
    cloud: wgpu::TextureView,
    shadows: HashMap<u32, ShadowMap>,
    pipelines: HashMap<PipeKey, wgpu::RenderPipeline>,
    posts: HashMap<(Kind, u64), wgpu::RenderPipeline>,
    airs: HashMap<u64, wgpu::RenderPipeline>,
    textures: HashMap<usize, (Arc<Texture>, wgpu::TextureView)>,
    materials: HashMap<usize, GpuMaterial>,
    meshes: HashMap<(usize, usize), GpuMesh>,
    targets: Option<Targets>,
}

fn hash(s: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

/// Source d'un shader : celle du programme, ou un fichier du dossier `PIXEL_SHADERS` s'il existe.
fn source(name: &str, built_in: &str) -> String {
    std::env::var("PIXEL_SHADERS").ok().and_then(|d| std::fs::read_to_string(format!("{d}/{name}.wgsl")).ok()).unwrap_or_else(|| built_in.into())
}

/// Début commun à tous les shaders d'un rendu.
fn prelude(stage: Option<&Stage>) -> String {
    let zone = stage.and_then(|s| s.zone);
    let half = zone.unwrap_or(S);
    let studio = STUDIO.prelude(half);
    match stage.map(|s| &s.look) {
        Some(Look::Drawn(st)) => format!("{studio}{}{}", st.prelude(), source("cel/common", cel::shaders::COMMON)),
        _ => format!("{studio}const S = {half:?};\nconst ZONE = {};\n{}{}", zone.is_some(), source("pixel/common", pixel::shaders::COMMON), pixel::shaders::PARTICLES),
    }
}

impl Renderer {
    pub fn new(gpu: Arc<Gpu>) -> Self {
        let d = &gpu.device;
        let frame = gpu.uniform("image", size_of::<FrameData>() as u64);
        let light = gpu.uniform("soleil", size_of::<FrameData>() as u64);
        let cloud = gpu.texture(&cloud_texture());
        let dummy = gpu.target("ombre vide", 1, 1, DEPTH, 1);
        let light_bind = gpu.frame_bind(&light, &dummy, &cloud);
        let capacity = 256;
        let objects = gpu.uniform("objets", capacity as u64 * OBJECT_STEP);
        let objects_bind = gpu.object_bind(&objects);
        let _ = d;
        Self {
            frame, light, light_bind, objects, objects_bind, capacity, cloud, shadows: HashMap::new(), pipelines: HashMap::new(), posts: HashMap::new(), airs: HashMap::new(),
            textures: HashMap::new(), materials: HashMap::new(), meshes: HashMap::new(), targets: None, gpu,
        }
    }

    /// Libère ce qui appartient à un monde qu'on ne montrera plus.
    pub fn forget(&mut self, stage: &Stage) {
        for (i, n) in stage.scene.nodes.iter().enumerate() {
            for m in &n.meshes {
                self.meshes.remove(&(Arc::as_ptr(m) as usize, i));
                self.materials.remove(&(Arc::as_ptr(&m.material) as usize));
                for t in &m.material.textures {
                    self.textures.remove(&(Arc::as_ptr(t) as usize));
                }
            }
        }
    }

    /// Dessine une image de `w` × `h` et la rend. Sans monde : le studio vide.
    pub fn draw(&mut self, stage: Option<&Stage>, shot: &Shot, w: u32, h: u32) -> wgpu::Texture {
        let style = stage.and_then(Stage::drawn);
        let drawn = style.is_some();
        let kind = style.map_or(Kind::Pixel, |s| if s.air.is_some() { Kind::Misty } else { Kind::Drawn });
        let zone = stage.is_some_and(|s| s.zone.is_some());
        let start = prelude(stage);
        let world = hash(&start);

        let sun = Sun::new(stage, &shot.camera);
        let (frame, light) = light::frame(stage, shot, &sun, w, h);
        let q = &self.gpu.queue;
        q.write_buffer(&self.frame, 0, bytemuck::bytes_of(&frame));
        q.write_buffer(&self.light, 0, bytemuck::bytes_of(&light));
        self.shadow_map(sun.map);
        self.fit(w, h, kind);

        // --- ce qu'il y a à dessiner
        let mut objects: Vec<u8> = vec![];
        let (mut solid, mut clear, mut casting) = (vec![], vec![], vec![]);
        let (eye, light_eye) = (shot.camera.view, sun.eye());
        let light_half = [sun.half; 2];
        // en perspective, ce qui est loin tient dans moins de place
        let away = shot.camera.position.distance(shot.camera.focus);
        let eye_half = |z: f64| shot.camera.half.map(|h| if drawn { h * (-z / away).max(0.0) } else { h });
        if let Some(stage) = stage {
            let matrices = stage.scene.world();
            for (i, m) in matrices.iter().enumerate() {
                let node = &stage.scene.nodes[i];
                let Some(m) = m.filter(|_| !node.meshes.is_empty()) else { continue };
                if shot.cut != Cut::No && (stage.air.contains(&NodeId(i)) || (drawn && node.parent == Some(crate::scene::Scene::ROOT))) {
                    continue;
                }
                let object = (objects.len() as u64 / OBJECT_STEP) as u32;
                let data = ObjectData { model: m.as_mat4(), normal: glam::DMat4::from_mat3(crate::geometry::normal_matrix(&m)).as_mat4() };
                objects.extend(bytemuck::bytes_of(&data));
                objects.resize((object as u64 + 1) as usize * OBJECT_STEP as usize, 0);
                let z = (shot.camera.view * m.w_axis).z as f32;
                for mesh in &node.meshes {
                    let item = || Item { mesh, node: NodeId(i), object, z };
                    // ce qui a une étendue connue n'est dessiné que s'il se voit, lui ou son ombre
                    let seen = |view: &glam::DMat4, half: &dyn Fn(f64) -> [f64; 2]| {
                        (drawn && !zone) || mesh.bounds.is_none_or(|(c, r)| {
                            let p = view.transform_point3(m.transform_point3(c));
                            let r = r * m.x_axis.length().max(m.y_axis.length()).max(m.z_axis.length());
                            let half = half(p.z);
                            // le bord oblique d'une vue en perspective laisse dépasser un peu plus
                            let r = if drawn { r * 1.1 } else { r };
                            p.x.abs() < half[0] + r && p.y.abs() < half[1] + r
                        })
                    };
                    if mesh.cast_shadow && seen(&light_eye, &|_| light_half) {
                        casting.push(item());
                    }
                    if !seen(&eye, &eye_half) {
                        continue;
                    }
                    if mesh.material.blend == Blend::Opaque { solid.push(item()) } else { clear.push(item()) }
                }
            }
        }
        solid.sort_by(|a, b| a.mesh.order.cmp(&b.mesh.order).then(b.z.total_cmp(&a.z)));
        clear.sort_by(|a, b| a.mesh.order.cmp(&b.mesh.order).then(a.z.total_cmp(&b.z)));
        self.room(objects.len() as u64 / OBJECT_STEP);
        if !objects.is_empty() {
            self.gpu.queue.write_buffer(&self.objects, 0, &objects);
        }
        if let Some(stage) = stage {
            for i in solid.iter().chain(&clear) {
                self.upload(i, stage);
                self.pipeline(i.mesh, world, &start, drawn, false);
            }
            for i in &casting {
                self.upload(i, stage);
                self.pipeline(i.mesh, world, &start, drawn, true);
            }
        }
        self.post_pipeline(kind, world, &start);

        let t = self.targets.as_ref().unwrap();
        let map = &self.shadows[&sun.map];
        let mut e = self.gpu.device.create_command_encoder(&Default::default());
        {
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ombres"),
                color_attachments: &[],
                depth_stencil_attachment: Some(clear_depth(&map.view)),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            p.set_bind_group(0, &self.light_bind, &[]);
            self.render(&mut p, &casting, world, true);
        }
        {
            let black = wgpu::Color::TRANSPARENT;
            let far = crate::color::Color::from(STUDIO.far);
            let back = if drawn && shot.cut == Cut::No { wgpu::Color { r: far.r, g: far.g, b: far.b, a: 1.0 } } else { black };
            let color = match &t.multi {
                Some(m) => attach(m, Some(&t.color), back),
                None => attach(&t.color, None, back),
            };
            let mut colors = vec![Some(color)];
            if let Some(n) = &t.normal {
                colors.push(Some(attach(n, None, black)));
            }
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scène"),
                color_attachments: &colors,
                depth_stencil_attachment: Some(clear_depth(&t.depth)),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            p.set_bind_group(0, &map.bind, &[]);
            self.render(&mut p, &solid, world, false);
            self.render(&mut p, &clear, world, false);
        }
        if let Some((to, bind)) = &t.air {
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("air"),
                color_attachments: &[Some(attach(to, None, wgpu::Color::TRANSPARENT))],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            p.set_pipeline(&self.airs[&world]);
            p.set_bind_group(0, &map.bind, &[]);
            p.set_bind_group(1, bind, &[]);
            p.draw(0..3, 0..1);
        }
        if let Some(b) = &t.bloom {
            b.draw(&self.gpu, &mut e);
        }
        {
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("finition"),
                color_attachments: &[Some(attach(&t.output_view, None, wgpu::Color::TRANSPARENT))],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            p.set_pipeline(&self.posts[&(kind, world)]);
            p.set_bind_group(0, &map.bind, &[]);
            p.set_bind_group(1, &t.post, &[]);
            p.draw(0..3, 0..1);
        }
        self.gpu.queue.submit([e.finish()]);
        t.output.clone()
    }

    fn render(&self, p: &mut wgpu::RenderPass, items: &[Item], world: u64, shadow: bool) {
        for i in items {
            let m = &self.meshes[&(Arc::as_ptr(i.mesh) as usize, i.node.0)];
            p.set_pipeline(&self.pipelines[&key(i.mesh, world, shadow)]);
            p.set_bind_group(1, &self.objects_bind, &[i.object * OBJECT_STEP as u32]);
            p.set_bind_group(2, &self.materials[&(Arc::as_ptr(&i.mesh.material) as usize)].bind, &[]);
            p.set_vertex_buffer(0, m.vertices.slice(..));
            let n = m.instances.as_ref().map_or(1, |(b, n)| {
                p.set_vertex_buffer(1, b.slice(..));
                *n
            });
            match &m.index {
                Some((b, count)) => {
                    p.set_index_buffer(b.slice(..), wgpu::IndexFormat::Uint32);
                    p.draw_indexed(0..*count, 0, 0..n);
                }
                None => p.draw(0..m.count, 0..n),
            }
        }
    }

    fn room(&mut self, n: u64) {
        if n as usize > self.capacity {
            self.capacity = (n as usize).next_power_of_two();
            self.objects = self.gpu.uniform("objets", self.capacity as u64 * OBJECT_STEP);
            self.objects_bind = self.gpu.object_bind(&self.objects);
        }
    }
    fn shadow_map(&mut self, size: u32) {
        let (gpu, frame, cloud) = (&self.gpu, &self.frame, &self.cloud);
        self.shadows.entry(size).or_insert_with(|| {
            let view = gpu.target("ombres", size, size, DEPTH, 1);
            ShadowMap { size, bind: gpu.frame_bind(frame, &view, cloud), view }
        });
        debug_assert_eq!(self.shadows[&size].size, size);
    }
    fn fit(&mut self, w: u32, h: u32, kind: Kind) {
        if self.targets.as_ref().is_some_and(|t| t.size == (w, h) && t.kind == kind) {
            return;
        }
        let drawn = kind != Kind::Pixel;
        let g = &self.gpu;
        let color = g.target("couleur", w, h, COLOR, 1);
        let normal = (!drawn).then(|| g.target("normales", w, h, COLOR, 1));
        let samples = if drawn { 4 } else { 1 };
        let multi = drawn.then(|| g.target("couleur ×4", w, h, COLOR, samples));
        let depth = g.target("profondeur", w, h, DEPTH, samples);
        let bloom = (kind != Kind::Drawn).then(|| Bloom::new(g, &color, w, h));
        let output = g.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("image"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: OUTPUT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let mut views = vec![&color];
        let air = (kind == Kind::Misty).then(|| (g.target("air", w.div_ceil(2), h.div_ceil(2), COLOR, 1), g.air_bind(&depth)));
        if let (Some(n), Some(b)) = (normal.as_ref().or(air.as_ref().map(|a| &a.0)), &bloom) {
            views.extend([n, &depth, &b.result]);
        }
        let post = g.post_bind(kind, &views);
        let output_view = output.create_view(&Default::default());
        self.targets = Some(Targets { size: (w, h), kind, color, normal, multi, depth, output, output_view, post, bloom, air });
    }

    fn upload(&mut self, i: &Item, stage: &Stage) {
        let g = self.gpu.clone();
        let live = stage.scene[i.node].live.as_ref();
        let m = self.meshes.entry((Arc::as_ptr(i.mesh) as usize, i.node.0)).or_insert_with(|| GpuMesh {
            _keep: i.mesh.clone(),
            vertices: g.buffer("sommets", bytemuck::cast_slice(&i.mesh.vertices.data), wgpu::BufferUsages::VERTEX),
            count: i.mesh.vertices.count() as u32,
            index: (!i.mesh.index.is_empty()).then(|| (g.buffer("triangles", bytemuck::cast_slice(&i.mesh.index), wgpu::BufferUsages::INDEX), i.mesh.index.len() as u32)),
            instances: i.mesh.instances.as_ref().map(|s| (g.buffer("exemplaires", bytemuck::cast_slice(&s.data), wgpu::BufferUsages::VERTEX), s.count() as u32)),
            version: 0,
        });
        if let (Some(l), Some((b, _))) = (live, &m.instances) {
            if l.version != m.version {
                g.queue.write_buffer(b, 0, bytemuck::cast_slice(&l.data));
                m.version = l.version;
            }
        }
        let mat = &i.mesh.material;
        let id = Arc::as_ptr(mat) as usize;
        if !self.materials.contains_key(&id) {
            let params = g.buffer("réglages", bytemuck::cast_slice(&mat.params), wgpu::BufferUsages::UNIFORM);
            for t in &mat.textures {
                self.textures.entry(Arc::as_ptr(t) as usize).or_insert_with(|| (t.clone(), g.texture(t)));
            }
            let views: Vec<_> = mat.textures.iter().map(|t| (&self.textures[&(Arc::as_ptr(t) as usize)].1, g.sampler(t))).collect();
            let bind = g.material_bind(&params, &views);
            self.materials.insert(id, GpuMaterial { _keep: mat.clone(), bind });
        }
    }

    fn pipeline(&mut self, mesh: &Mesh, world: u64, start: &str, drawn: bool, shadow: bool) {
        let k = key(mesh, world, shadow);
        if self.pipelines.contains_key(&k) {
            return;
        }
        let m = &mesh.material;
        let g = &self.gpu;
        let own = m.own_shadow();
        let code = format!("{FRAME}\n{start}\n{}\n{}", if own { "" } else { SHADOW }, source(m.name, m.source));
        let module = g.shader(m.name, &code);
        let attributes = |layout: &[u32], first: u32| {
            let mut offset = 0;
            layout
                .iter()
                .enumerate()
                .map(|(i, n)| {
                    let format = [wgpu::VertexFormat::Float32, wgpu::VertexFormat::Float32x2, wgpu::VertexFormat::Float32x3, wgpu::VertexFormat::Float32x4][*n as usize - 1];
                    let a = wgpu::VertexAttribute { format, offset, shader_location: first + i as u32 };
                    offset += *n as u64 * 4;
                    a
                })
                .collect::<Vec<_>>()
        };
        let va = attributes(&k.layout, 0);
        let ia = attributes(&k.instances, crate::scene::INSTANCE_LOCATION);
        let mut buffers = vec![Some(wgpu::VertexBufferLayout { array_stride: mesh.vertices.stride() as u64 * 4, step_mode: wgpu::VertexStepMode::Vertex, attributes: &va })];
        if let Some(s) = &mesh.instances {
            buffers.push(Some(wgpu::VertexBufferLayout { array_stride: s.stride() as u64 * 4, step_mode: wgpu::VertexStepMode::Instance, attributes: &ia }));
        }
        let blend = match m.blend {
            Blend::Opaque => None,
            Blend::Alpha => Some(wgpu::BlendState {
                color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::SrcAlpha, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add },
                alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add },
            }),
            Blend::Additive => Some(wgpu::BlendState {
                color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::SrcAlpha, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add },
                alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add },
            }),
        };
        let mut colors = vec![Some(wgpu::ColorTargetState { format: COLOR, blend, write_mask: wgpu::ColorWrites::ALL })];
        if !drawn {
            colors.push(Some(wgpu::ColorTargetState { format: COLOR, blend: None, write_mask: wgpu::ColorWrites::ALL }));
        }
        // une forme pleine projette ses faces arrière : pas d'ombre parasite sur elle-même
        let cull = match (m.cull, shadow) {
            (Cull::None, _) => None,
            (Cull::Back, false) | (Cull::Front, true) => Some(wgpu::Face::Back),
            (Cull::Front, false) | (Cull::Back, true) => Some(wgpu::Face::Front),
        };
        let pipe = g.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(m.name),
            layout: Some(&g.scene_layout(m.textures.len())),
            vertex: wgpu::VertexState { module: &module, entry_point: Some(if shadow { "vs_shadow" } else { "vs" }), compilation_options: Default::default(), buffers: &buffers },
            primitive: wgpu::PrimitiveState { cull_mode: cull, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(m.depth_write || shadow),
                depth_compare: Some(if m.depth_test || shadow { wgpu::CompareFunction::LessEqual } else { wgpu::CompareFunction::Always }),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState { count: if drawn && !shadow { 4 } else { 1 }, ..Default::default() },
            fragment: match (shadow, own) {
                (false, _) => Some(wgpu::FragmentState { module: &module, entry_point: Some("fs"), compilation_options: Default::default(), targets: &colors }),
                (true, true) => Some(wgpu::FragmentState { module: &module, entry_point: Some("fs_shadow"), compilation_options: Default::default(), targets: &[] }),
                (true, false) => None,
            },
            multiview_mask: None,
            cache: None,
        });
        self.pipelines.insert(k, pipe);
    }

    fn post_pipeline(&mut self, kind: Kind, world: u64, start: &str) {
        let g = &self.gpu;
        if kind == Kind::Misty {
            self.airs.entry(world).or_insert_with(|| {
                let code = format!("{FRAME}\n{start}\n{SCREEN}\n{}", source("cel/air", cel::shaders::AIR));
                g.screen_pipeline("cel/air", &g.shader("cel/air", &code), "air", COLOR, &g.air_layout())
            });
        }
        self.posts.entry((kind, world)).or_insert_with(|| {
            let (name, text) = match kind {
                Kind::Pixel => ("pixel/post", pixel::shaders::POST),
                Kind::Drawn => ("cel/post", cel::shaders::POST),
                Kind::Misty => ("cel/misty", cel::shaders::MISTY),
            };
            let code = format!("{FRAME}\n{start}\n{SCREEN}\n{SRGB}\n{}", source(name, text));
            g.screen_pipeline(name, &g.shader(name, &code), "post", OUTPUT, &g.post_layout(kind))
        });
    }
    /// Demi-largeur du bloc d'un monde.
    pub fn block_size(stage: &Stage) -> f64 {
        stage.drawn().map_or(S, |s| s.size)
    }
}

fn key(mesh: &Mesh, world: u64, shadow: bool) -> PipeKey {
    let m = &mesh.material;
    PipeKey {
        material: m.name,
        world,
        cull: m.cull,
        blend: m.blend,
        depth: (m.depth_write, m.depth_test),
        layout: mesh.vertices.layout.clone(),
        instances: mesh.instances.as_ref().map_or(vec![], |s| s.layout.clone()),
        shadow,
    }
}
fn clear_depth(view: &wgpu::TextureView) -> wgpu::RenderPassDepthStencilAttachment<'_> {
    wgpu::RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
        stencil_ops: None,
    }
}
pub(crate) fn attach<'a>(view: &'a wgpu::TextureView, resolve: Option<&'a wgpu::TextureView>, c: wgpu::Color) -> wgpu::RenderPassColorAttachment<'a> {
    wgpu::RenderPassColorAttachment {
        view,
        resolve_target: resolve,
        depth_slice: None,
        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(c), store: wgpu::StoreOp::Store },
    }
}
pub(crate) fn gpu_format(f: Format) -> (wgpu::TextureFormat, u32) {
    match f {
        Format::Srgb => (wgpu::TextureFormat::Rgba8UnormSrgb, 4),
        Format::Linear => (wgpu::TextureFormat::Rgba8Unorm, 4),
        Format::Half => (wgpu::TextureFormat::R16Float, 2),
    }
}
