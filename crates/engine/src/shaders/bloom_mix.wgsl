struct Bloom { params: vec4f }
@group(0) @binding(0) var<uniform> B: Bloom;
@group(0) @binding(1) var smp: sampler;
@group(0) @binding(2) var t0: texture_2d<f32>;
@group(0) @binding(3) var t1: texture_2d<f32>;
@group(0) @binding(4) var t2: texture_2d<f32>;
@group(0) @binding(5) var t3: texture_2d<f32>;
@group(0) @binding(6) var t4: texture_2d<f32>;
fn factor(f: f32) -> f32 { return mix(f, 1.2 - f, B.params.y); }
@fragment fn combine(v: Screen) -> @location(0) vec4f {
  return (factor(1.0) * textureSample(t0, smp, v.uv) + factor(0.8) * textureSample(t1, smp, v.uv) + factor(0.6) * textureSample(t2, smp, v.uv)
    + factor(0.4) * textureSample(t3, smp, v.uv) + factor(0.2) * textureSample(t4, smp, v.uv)) * B.params.x;
}
