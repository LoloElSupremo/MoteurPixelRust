//! Pose des images finies sur la fenêtre : le monde, agrandi en pixels carrés et nets, puis le menu par-dessus.

use super::{attach, Gpu, SCREEN};

pub struct Blit {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
}
/// Une image à poser.
pub struct Layer<'a> {
    pub image: &'a wgpu::Texture,
    /// Pixels d'écran par pixel de l'image.
    pub px: f64,
    pub smooth: bool,
    pub alpha: f64,
}
const SOURCE: &str = "
@group(0) @binding(0) var<uniform> P: vec4f; // taille d'un pixel d'art, lissage, sortie sRGB, opacité
@group(0) @binding(1) var src: texture_2d<f32>;
@group(0) @binding(2) var smp: sampler;
fn linear(c: vec3f) -> vec3f { return select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045)); }
@fragment fn blit(v: Screen) -> @location(0) vec4f {
  let at = v.clip.xy / P.x;
  let size = vec2f(textureDimensions(src));
  var c = textureLoad(src, vec2u(min(at, size - 1.0)), 0).rgb;
  if (P.y > 0.5) { c = textureSampleLevel(src, smp, at / size, 0.0).rgb; }
  if (P.z > 0.5) { c = linear(c); }
  return vec4f(c, P.w);
}";

impl Blit {
    pub fn new(g: &Gpu, format: wgpu::TextureFormat) -> Self {
        let (layout, pipes) = g.simple(false, 1);
        let module = g.shader("pose", &format!("{SCREEN}{SOURCE}"));
        let target = wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState::ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL };
        Self { pipeline: g.screen_pipeline("pose", &module, "blit", target, &pipes), layout, format }
    }
    /// Efface avec `back` (couleur sRGB, de 0 à 1), puis pose les images l'une sur l'autre.
    pub fn draw(&self, g: &Gpu, e: &mut wgpu::CommandEncoder, to: &wgpu::TextureView, back: [f64; 3], layers: &[Layer]) {
        use wgpu::BindingResource::*;
        let srgb = self.format.remove_srgb_suffix() != self.format;
        let [r, g_, b] = back.map(|c| if srgb { crate::color::to_linear(c) } else { c });
        let binds: Vec<_> = layers
            .iter()
            .map(|l| {
                let p = [l.px as f32, l.smooth as u8 as f32, srgb as u8 as f32, l.alpha as f32];
                let p = g.buffer("pose", bytemuck::cast_slice(&p), wgpu::BufferUsages::UNIFORM);
                let view = l.image.create_view(&Default::default());
                g.bind_to(&self.layout, vec![p.as_entire_binding(), TextureView(&view), Sampler(&g.linear)])
            })
            .collect();
        let mut pass = e.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("pose"),
            color_attachments: &[Some(attach(to, None, wgpu::Color { r, g: g_, b, a: 1.0 }))],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        for b in &binds {
            pass.set_bind_group(0, b, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}
