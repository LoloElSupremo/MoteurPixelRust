//! Halo autour de ce qui brille : seuil, cinq flous de plus en plus larges, mélange.

use super::{attach, Gpu, COLOR, SCREEN};

const THRESHOLD: f32 = 1.1;
const STRENGTH: f32 = 0.2;
const RADIUS: f32 = 0.2;
const REACH: [usize; 5] = [6, 10, 14, 18, 22];

struct Pass {
    pipeline: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
    to: wgpu::TextureView,
}
pub struct Bloom {
    passes: Vec<Pass>,
    pub result: wgpu::TextureView,
}

/// Flou gaussien qui lit deux texels à la fois.
fn blur(reach: usize) -> String {
    let sigma = reach as f64 / 3.0;
    let c: Vec<f64> = (0..reach).map(|i| 0.39894 * (-0.5 * (i * i) as f64 / (sigma * sigma)).exp() / sigma).collect();
    let (mut at, mut weight) = (vec![], vec![]);
    let mut i = 1;
    while i < reach {
        if i + 1 < reach {
            let w = c[i] + c[i + 1];
            weight.push(w);
            at.push((i as f64 * c[i] + (i + 1) as f64 * c[i + 1]) / w);
        } else {
            weight.push(c[i]);
            at.push(i as f64);
        }
        i += 2;
    }
    let n = at.len();
    let list = |v: &[f64]| v.iter().map(|x| format!("{x:?}")).collect::<Vec<_>>().join(", ");
    format!(
        "const AT = array<f32, {n}>({});\nconst WEIGHT = array<f32, {n}>({});\n\
         @fragment fn blur(v: Screen) -> @location(0) vec4f {{\n\
           var at = AT; var weight = WEIGHT;\n\
           var sum = textureSampleLevel(src, smp, v.uv, 0.0).rgb * {:?};\n\
           for (var i = 0; i < {n}; i++) {{\n\
             let o = B.params.xy * at[i];\n\
             sum += (textureSampleLevel(src, smp, v.uv + o, 0.0).rgb + textureSampleLevel(src, smp, v.uv - o, 0.0).rgb) * weight[i];\n\
           }}\n\
           return vec4f(sum, 1.0);\n\
         }}\n",
        list(&at),
        list(&weight),
        c[0]
    )
}

impl Bloom {
    pub fn new(g: &Gpu, color: &wgpu::TextureView, w: u32, h: u32) -> Self {
        let source = include_str!("../shaders/bloom.wgsl");
        let (layout, pipes) = g.simple(false, 1);
        let params = |v: [f32; 4]| g.buffer("halo", bytemuck::cast_slice(&v), wgpu::BufferUsages::UNIFORM);
        let bind = |p: [f32; 4], t: &wgpu::TextureView| {
            use wgpu::BindingResource::*;
            g.bind_to(&layout, vec![params(p).as_entire_binding(), TextureView(t), Sampler(&g.linear)])
        };
        let (mut w, mut h) = ((w / 2).max(1), (h / 2).max(1));
        let bright = g.target("clair", w, h, COLOR, 1);
        let module = g.shader("halo", &format!("{SCREEN}{source}"));
        let mut passes = vec![Pass { pipeline: g.screen_pipeline("clair", &module, "bright", COLOR, &pipes), bind: bind([THRESHOLD, 0.0, 0.0, 0.0], color), to: bright.clone() }];
        let mut from = bright;
        let mut blurred = vec![];
        for reach in REACH {
            let module = g.shader("flou", &format!("{SCREEN}{source}{}", blur(reach)));
            for dir in [[1.0 / w as f32, 0.0], [0.0, 1.0 / h as f32]] {
                let to = g.target("flou", w, h, COLOR, 1);
                passes.push(Pass { pipeline: g.screen_pipeline("flou", &module, "blur", COLOR, &pipes), bind: bind([dir[0], dir[1], 0.0, 0.0], &from), to: to.clone() });
                from = to;
            }
            blurred.push(from.clone());
            (w, h) = ((w / 2).max(1), (h / 2).max(1));
        }
        let (layout, pipes) = g.simple(true, 5);
        let module = g.shader("mélange", &format!("{SCREEN}{}", include_str!("../shaders/bloom_mix.wgsl")));
        let p = params([STRENGTH, RADIUS, 0.0, 0.0]);
        let mut list = vec![p.as_entire_binding(), wgpu::BindingResource::Sampler(&g.linear)];
        list.extend(blurred.iter().map(wgpu::BindingResource::TextureView));
        let size = blurred[0].texture().size();
        let result = g.target("halo", size.width, size.height, COLOR, 1);
        passes.push(Pass { pipeline: g.screen_pipeline("mélange", &module, "combine", COLOR, &pipes), bind: g.bind_to(&layout, list), to: result.clone() });
        Self { passes, result }
    }
    pub fn draw(&self, _g: &Gpu, e: &mut wgpu::CommandEncoder) {
        for p in &self.passes {
            let mut r = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("halo"),
                color_attachments: &[Some(attach(&p.to, None, wgpu::Color::TRANSPARENT))],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            r.set_pipeline(&p.pipeline);
            r.set_bind_group(0, &p.bind, &[]);
            r.draw(0..3, 0..1);
        }
    }
}
