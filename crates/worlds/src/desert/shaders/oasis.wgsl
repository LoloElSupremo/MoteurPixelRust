// L'eau de l'oasis : celle de Whale Bay, dont l'écume suit la rive. params[0..2] : eau, eau claire, écume ; w : demi-zone
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
@group(2) @binding(1) var plan: texture_2d<f32>;
@group(2) @binding(2) var plan_smp: sampler;
struct V { @builtin(position) clip: vec4f, @location(0) world: vec3f }
@vertex fn vs(@location(0) pos: vec3f) -> V {
  let w = to_world(pos);
  return V(clip(w), w);
}
@fragment fn fs(v: V) -> @location(0) vec4f {
  let p = v.world.xz;
  let t = now();
  let shore = -(textureSample(plan, plan_smp, (p + P[0].w) / (P[0].w * 2.0)).g * 8.0 - 2.0);
  let w = noise(vec3f(p.x * 0.9, t * 0.3, p.y * 0.9));
  let l = abs(noise(vec3f(p.x * 1.3 + w, t * 0.35 + 9.0, p.y * 1.3 - w)));
  let deep = mix(P[0].rgb, P[1].rgb, step(0.1, w) * 0.45);
  let line = 1.0 - smoothstep(0.022, 0.035, l);
  // des ronds qui viennent mourir sur le bord
  let ring = abs(shore - 0.34 - sin(t * 0.8) * 0.07 + w * 0.2);
  let foam = max(line * 0.6, (1.0 - smoothstep(0.03, 0.05, ring)) * 0.85);
  let c = mix(mix(deep, P[1].rgb, 1.0 - smoothstep(0.5, 0.95, shore + w * 0.3)), P[2].rgb, foam);
  return vec4f(mix(c * mix(vec3f(1.0), TINT, 0.0), c * TINT, 1.0 - sunlight(v.world, vec3f(0.0, 1.0, 0.0), v.clip)), 1.0);
}
