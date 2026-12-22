// Le sol de la zone : peint vu de dessus, et de la roche là où il se dresse. params[0].x : force du contour
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
@group(2) @binding(1) var tex: texture_2d<f32>;
@group(2) @binding(2) var smp: sampler;
@group(2) @binding(3) var rock: texture_2d<f32>;
@group(2) @binding(4) var rock_smp: sampler;

struct V { @builtin(position) clip: vec4f, @location(0) normal: vec3f, @location(1) world: vec3f, @location(2) up: vec3f }
@vertex fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f) -> V {
  let w = to_world(pos);
  return V(clip(w), view_normal(nrm), w, nrm);
}
@fragment fn fs(v: V) -> Out {
  let p = v.world;
  let top = textureSampleBias(tex, smp, vec2f((p.x + S) / (S * 2.0), 1.0 - (p.z + S) / (S * 2.0)), -0.5).rgb;
  let a = textureSampleBias(rock, rock_smp, vec2f(p.x, p.y) / 4.0, -0.5).rgb;
  let b = textureSampleBias(rock, rock_smp, vec2f(p.z, p.y) / 4.0, -0.5).rgb;
  let n = normalize(v.normal);
  let up = normalize(v.up);
  let wall = select(a, b, abs(up.x) > abs(up.z));
  let steep = step(up.y, 0.66) * step(-0.05, p.y);
  return Out(vec4f(lambert(mix(top, wall, steep), n, p, p), 1.0), vec4f(n, P[0].x));
}
