//! Accès à la carte graphique et petites fabriques.

use super::{gpu_format, Kind, DEPTH};
use crate::texture::Texture;
use std::borrow::Cow;
use wgpu::util::DeviceExt;

pub struct Gpu {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    frame: wgpu::BindGroupLayout,
    object: wgpu::BindGroupLayout,
    /// Une disposition par nombre de textures.
    material: Vec<wgpu::BindGroupLayout>,
    post_pixel: wgpu::BindGroupLayout,
    post_drawn: wgpu::BindGroupLayout,
    post_misty: wgpu::BindGroupLayout,
    air: wgpu::BindGroupLayout,
    nearest: wgpu::Sampler,
    nearest_repeat: wgpu::Sampler,
    pub linear: wgpu::Sampler,
    linear_repeat: wgpu::Sampler,
    compare: wgpu::Sampler,
}
const MAX_TEXTURES: usize = 4;
const BOTH: wgpu::ShaderStages = wgpu::ShaderStages::VERTEX_FRAGMENT;

fn uniform(binding: u32, dynamic: bool) -> wgpu::BindGroupLayoutEntry {
    let ty = wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: dynamic, min_binding_size: None };
    wgpu::BindGroupLayoutEntry { binding, visibility: BOTH, ty, count: None }
}
fn image(binding: u32, sample_type: wgpu::TextureSampleType) -> wgpu::BindGroupLayoutEntry {
    let ty = wgpu::BindingType::Texture { sample_type, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false };
    wgpu::BindGroupLayoutEntry { binding, visibility: BOTH, ty, count: None }
}
/// Profondeur à plusieurs relevés par pixel.
fn deep(binding: u32) -> wgpu::BindGroupLayoutEntry {
    let ty = wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: wgpu::TextureViewDimension::D2, multisampled: true };
    wgpu::BindGroupLayoutEntry { binding, visibility: BOTH, ty, count: None }
}
fn sampler(binding: u32, ty: wgpu::SamplerBindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility: BOTH, ty: wgpu::BindingType::Sampler(ty), count: None }
}
const FLOAT: wgpu::TextureSampleType = wgpu::TextureSampleType::Float { filterable: true };
const FILTER: wgpu::SamplerBindingType = wgpu::SamplerBindingType::Filtering;

impl Gpu {
    /// Sans `surface` : pour les captures hors écran.
    pub async fn new(instance: wgpu::Instance, surface: Option<&wgpu::Surface<'_>>) -> Result<Self, String> {
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, compatible_surface: surface, ..Default::default() })
            .await
            .map_err(|e| format!("aucune carte graphique utilisable : {e}"))?;
        log::info!("carte graphique : {:?}", adapter.get_info());
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor { label: Some("moteur"), required_limits: wgpu::Limits::default().using_resolution(adapter.limits()), ..Default::default() })
            .await
            .map_err(|e| format!("carte graphique refusée : {e}"))?;
        let layout = |label, entries: &[wgpu::BindGroupLayoutEntry]| device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(label), entries });
        let depth = wgpu::TextureSampleType::Depth;
        let compare = wgpu::SamplerBindingType::Comparison;
        let frame = layout("image", &[uniform(0, false), image(1, depth), sampler(2, compare), image(3, FLOAT), sampler(4, FILTER)]);
        let object = layout("objet", &[uniform(0, true)]);
        let material = (0..=MAX_TEXTURES)
            .map(|n| {
                let mut e = vec![uniform(0, false)];
                for i in 0..n as u32 {
                    e.extend([image(1 + i * 2, FLOAT), sampler(2 + i * 2, FILTER)]);
                }
                layout("matière", &e)
            })
            .collect();
        let post_pixel = layout("finition pixel", &[image(0, FLOAT), image(1, FLOAT), image(2, depth), image(3, FLOAT), sampler(4, FILTER)]);
        let post_drawn = layout("finition dessinée", &[image(0, FLOAT)]);
        let post_misty = layout("finition brumeuse", &[image(0, FLOAT), image(1, FLOAT), deep(2), image(3, FLOAT), sampler(4, FILTER)]);
        let air = layout("air", &[deep(0)]);
        let sampler = |filter: wgpu::FilterMode, address: wgpu::AddressMode, compare| {
            device.create_sampler(&wgpu::SamplerDescriptor {
                address_mode_u: address,
                address_mode_v: address,
                mag_filter: filter,
                min_filter: filter,
                mipmap_filter: wgpu::MipmapFilterMode::Nearest,
                compare,
                ..Default::default()
            })
        };
        use wgpu::{AddressMode::*, FilterMode::*};
        Ok(Self {
            frame, object, material, post_pixel, post_drawn, post_misty, air,
            nearest: sampler(Nearest, ClampToEdge, None),
            nearest_repeat: sampler(Nearest, Repeat, None),
            linear: sampler(Linear, ClampToEdge, None),
            linear_repeat: sampler(Linear, Repeat, None),
            compare: sampler(Linear, ClampToEdge, Some(wgpu::CompareFunction::LessEqual)),
            instance, adapter, device, queue,
        })
    }

    pub(crate) fn uniform(&self, label: &str, size: u64) -> wgpu::Buffer {
        self.device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
    }
    pub(crate) fn buffer(&self, label: &str, contents: &[u8], usage: wgpu::BufferUsages) -> wgpu::Buffer {
        self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents, usage: usage | wgpu::BufferUsages::COPY_DST })
    }
    pub(crate) fn target(&self, label: &str, width: u32, height: u32, format: wgpu::TextureFormat, sample_count: u32) -> wgpu::TextureView {
        let mut usage = wgpu::TextureUsages::RENDER_ATTACHMENT;
        if sample_count == 1 || format == DEPTH {
            usage |= wgpu::TextureUsages::TEXTURE_BINDING;
        }
        let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
        let t = self.device.create_texture(&wgpu::TextureDescriptor { label: Some(label), size, mip_level_count: 1, sample_count, dimension: wgpu::TextureDimension::D2, format, usage, view_formats: &[], texture_binding_view_dimension: None });
        t.create_view(&Default::default())
    }
    /// Envoie une texture avec toutes ses résolutions.
    pub fn texture(&self, t: &Texture) -> wgpu::TextureView {
        let (format, bytes) = gpu_format(t.format);
        let size = |w, h| wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
        let gpu = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("texture"),
            size: size(t.levels[0].w, t.levels[0].h),
            mip_level_count: t.levels.len() as u32,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        for (i, l) in t.levels.iter().enumerate() {
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture: &gpu, mip_level: i as u32, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                &l.bytes,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(l.w * bytes), rows_per_image: Some(l.h) },
                size(l.w, l.h),
            );
        }
        gpu.create_view(&Default::default())
    }
    /// Image simple, quatre octets par pixel, lue telle quelle.
    pub fn picture(&self, data: &[u8], width: u32, height: u32) -> wgpu::Texture {
        let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
        let usage = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST;
        let t = self.device.create_texture(&wgpu::TextureDescriptor { label: Some("image"), size, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8Unorm, usage, view_formats: &[], texture_binding_view_dimension: None });
        self.queue.write_texture(t.as_image_copy(), data, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(width * 4), rows_per_image: Some(height) }, size);
        t
    }
    pub(crate) fn sampler(&self, t: &Texture) -> &wgpu::Sampler {
        match (t.smooth, t.repeat) {
            (false, false) => &self.nearest,
            (false, true) => &self.nearest_repeat,
            (true, false) => &self.linear,
            (true, true) => &self.linear_repeat,
        }
    }
    pub(crate) fn shader(&self, name: &str, code: &str) -> wgpu::ShaderModule {
        self.device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(name), source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(code)) })
    }

    fn bind(&self, layout: &wgpu::BindGroupLayout, list: Vec<wgpu::BindingResource>) -> wgpu::BindGroup {
        let entries: Vec<_> = list.into_iter().enumerate().map(|(i, resource)| wgpu::BindGroupEntry { binding: i as u32, resource }).collect();
        self.device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &entries })
    }
    pub(crate) fn frame_bind(&self, frame: &wgpu::Buffer, shadow: &wgpu::TextureView, cloud: &wgpu::TextureView) -> wgpu::BindGroup {
        use wgpu::BindingResource::*;
        self.bind(&self.frame, vec![frame.as_entire_binding(), TextureView(shadow), Sampler(&self.compare), TextureView(cloud), Sampler(&self.linear_repeat)])
    }
    pub(crate) fn object_bind(&self, b: &wgpu::Buffer) -> wgpu::BindGroup {
        self.bind(&self.object, vec![wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: b, offset: 0, size: std::num::NonZeroU64::new(128) })])
    }
    pub(crate) fn material_bind(&self, params: &wgpu::Buffer, textures: &[(&wgpu::TextureView, &wgpu::Sampler)]) -> wgpu::BindGroup {
        let mut list = vec![params.as_entire_binding()];
        for (t, s) in textures {
            list.extend([wgpu::BindingResource::TextureView(t), wgpu::BindingResource::Sampler(s)]);
        }
        self.bind(&self.material[textures.len()], list)
    }
    pub(crate) fn air_bind(&self, depth: &wgpu::TextureView) -> wgpu::BindGroup {
        self.bind(&self.air, vec![wgpu::BindingResource::TextureView(depth)])
    }
    /// Couleur seule, ou couleur, normales (l'air, en dessin), profondeur et halo.
    pub(crate) fn post_bind(&self, kind: Kind, views: &[&wgpu::TextureView]) -> wgpu::BindGroup {
        let mut list: Vec<_> = views.iter().map(|v| wgpu::BindingResource::TextureView(v)).collect();
        if kind != Kind::Drawn {
            list.push(wgpu::BindingResource::Sampler(&self.linear));
        }
        self.bind(self.post(kind), list)
    }
    fn pipeline_layout(&self, list: &[&wgpu::BindGroupLayout]) -> wgpu::PipelineLayout {
        let list: Vec<_> = list.iter().map(|l| Some(*l)).collect();
        self.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &list, immediate_size: 0 })
    }
    pub(crate) fn scene_layout(&self, textures: usize) -> wgpu::PipelineLayout {
        self.pipeline_layout(&[&self.frame, &self.object, &self.material[textures]])
    }
    fn post(&self, kind: Kind) -> &wgpu::BindGroupLayout {
        match kind {
            Kind::Pixel => &self.post_pixel,
            Kind::Drawn => &self.post_drawn,
            Kind::Misty => &self.post_misty,
        }
    }
    pub(crate) fn post_layout(&self, kind: Kind) -> wgpu::PipelineLayout {
        self.pipeline_layout(&[&self.frame, self.post(kind)])
    }
    pub(crate) fn air_layout(&self) -> wgpu::PipelineLayout {
        self.pipeline_layout(&[&self.frame, &self.air])
    }
    /// Un réglage, puis des textures ou un échantillonneur.
    pub(crate) fn simple(&self, sampler_first: bool, textures: u32) -> (wgpu::BindGroupLayout, wgpu::PipelineLayout) {
        let mut e = vec![uniform(0, false)];
        if sampler_first {
            e.push(sampler(1, FILTER));
            e.extend((0..textures).map(|i| image(2 + i, FLOAT)));
        } else {
            e.extend([image(1, FLOAT), sampler(2, FILTER)]);
        }
        let l = self.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &e });
        let p = self.pipeline_layout(&[&l]);
        (l, p)
    }
    pub(crate) fn bind_to(&self, layout: &wgpu::BindGroupLayout, list: Vec<wgpu::BindingResource>) -> wgpu::BindGroup {
        self.bind(layout, list)
    }
    /// Passe qui couvre toute l'image.
    pub(crate) fn screen_pipeline(&self, name: &str, module: &wgpu::ShaderModule, entry: &str, target: impl Into<wgpu::ColorTargetState>, layout: &wgpu::PipelineLayout) -> wgpu::RenderPipeline {
        self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(name),
            layout: Some(layout),
            vertex: wgpu::VertexState { module, entry_point: Some("screen"), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState { module, entry_point: Some(entry), compilation_options: Default::default(), targets: &[Some(target.into())] }),
            multiview_mask: None,
            cache: None,
        })
    }
    /// Relit une image finie : quatre octets par pixel, première ligne en haut.
    pub fn read(&self, t: &wgpu::Texture) -> Vec<u8> {
        let (w, h) = (t.width(), t.height());
        let row = (w * 4).next_multiple_of(256);
        let b = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("relecture"),
            size: (row * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut e = self.device.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(
            t.as_image_copy(),
            wgpu::TexelCopyBufferInfo { buffer: &b, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) } },
            t.size(),
        );
        self.queue.submit([e.finish()]);
        b.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("relecture de l'image"));
        self.device.poll(wgpu::PollType::wait_indefinitely()).expect("attente de la carte graphique");
        let data = b.slice(..).get_mapped_range().expect("relecture de l'image");
        data.chunks(row as usize).flat_map(|r| r[..w as usize * 4].to_vec()).collect()
    }
    pub fn depth_format() -> wgpu::TextureFormat {
        DEPTH
    }
}
