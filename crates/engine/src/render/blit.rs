//! Agrandit l'image finie sur la fenêtre, pixels carrés et nets pour le pixel art.

use super::{attach, Gpu, SCREEN};

pub struct Blit {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
}
const SOURCE: &str = "
@group(0) @binding(0) var<uniform> P: vec4f; // taille d'un pixel d'art, lissage, sortie sRGB
@group(0) @binding(1) var src: texture_2d<f32>;
@group(0) @binding(2) var smp: sampler;
@fragment fn blit(v: Screen) -> @location(0) vec4f {
  let at = v.clip.xy / P.x;
  let size = vec2f(textureDimensions(src));
  var c = textureLoad(src, vec2u(min(at, size - 1.0)), 0).rgb;
  if (P.y > 0.5) { c = textureSampleLevel(src, smp, at / size, 0.0).rgb; }
  if (P.z > 0.5) { c = select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045)); }
  return vec4f(c, 1.0);
}";

impl Blit {
    pub fn new(g: &Gpu, format: wgpu::TextureFormat) -> Self {
        let (layout, pipes) = g.simple(false, 1);
        let module = g.shader("agrandissement", &format!("{SCREEN}{SOURCE}"));
        Self { pipeline: g.screen_pipeline("agrandissement", &module, "blit", format, &pipes), layout }
    }
    pub fn draw(&self, g: &Gpu, e: &mut wgpu::CommandEncoder, image: &wgpu::Texture, px: f64, smooth: bool, to: &wgpu::TextureView, format: wgpu::TextureFormat) {
        use wgpu::BindingResource::*;
        let p = g.buffer("agrandissement", bytemuck::cast_slice(&[px as f32, smooth as u8 as f32, (format.remove_srgb_suffix() != format) as u8 as f32, 0.0]), wgpu::BufferUsages::UNIFORM);
        let view = image.create_view(&Default::default());
        let bind = g.bind_to(&self.layout, vec![p.as_entire_binding(), TextureView(&view), Sampler(&g.linear)]);
        let mut r = e.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("agrandissement"),
            color_attachments: &[Some(attach(to, None, wgpu::Color::BLACK))],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        r.set_pipeline(&self.pipeline);
        r.set_bind_group(0, &bind, &[]);
        r.draw(0..3, 0..1);
    }
}
