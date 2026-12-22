// Brins d'herbe teintés par la texture du sol sous eux. params[0..2] : teinte de base, teinte claire, ajout
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
@group(2) @binding(1) var tex: texture_2d<f32>;
@group(2) @binding(2) var smp: sampler;
@group(2) @binding(3) var ground: texture_2d<f32>;
@group(2) @binding(4) var ground_smp: sampler;

struct V {
  @builtin(position) clip: vec4f,
  @location(0) uv: vec2f,
  @location(1) ground: vec2f,
  @location(2) tone: f32,
  @location(3) shade: vec3f,
  @location(4) world: vec3f,
}
@vertex fn vs(@location(0) q: vec3f, @location(1) uv: vec2f, @location(8) at: vec3f, @location(9) d: vec4f) -> V {
  let h = d.x * pop(d.w);
  let bend = wind(at) * (q.y + 0.5) * 0.1;
  let p = snap(at) + cam_right() * (q.x * (d.x + 0.08) + bend) + vec3f(0.0, (q.y + 0.5) * h * 1.25, 0.0);
  let g = vec2f((at.x + S) / (S * 2.0), 1.0 - (at.z + S) / (S * 2.0));
  return V(clip(p), vec2f((uv.x + d.y) / 4.0, uv.y), g, d.z, at + vec3f(0.0, 0.1, 0.0), p);
}
@fragment fn fs(v: V) -> Out {
  let t = textureSampleBias(tex, smp, v.uv, -1.0);
  let beside = textureSampleBias(tex, smp, v.uv + dpdx(v.uv), -1.0).a;
  if (!(t.a > 0.5)) { discard; }
  let base = textureSampleLevel(ground, ground_smp, v.ground, 0.0).rgb;
  let k = floor(t.r * 3.4 + v.tone * 0.8) / 3.4;
  let rim = step(beside, 0.5) * step(art_px(), 0.024);
  let c = mix(base * P[0].rgb, base * P[1].rgb + P[2].rgb, k) * mix(vec3f(1.0), vec3f(0.6, 0.74, 0.78), rim);
  let n = view_normal(vec3f(0.0, 1.0, 0.0));
  return Out(vec4f(lambert(c, n, v.world, v.shade), 1.0), vec4f(n, 0.0));
}
