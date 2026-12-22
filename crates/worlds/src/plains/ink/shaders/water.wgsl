// L'eau de Whale Bay, qui descend la rivière et borde les rives d'écume.
// params[0..2] : eau, eau claire, écume ; [0].w : demi-zone ; [1].w : 1 pour le bassin ; [3] : la chute, le milieu du bassin, son rayon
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
  let pool = P[1].w;
  let river = -(textureSample(plan, plan_smp, (p + P[0].w) / (P[0].w * 2.0)).g * 8.0 - 2.0);
  let shore = mix(river, P[3].w - length(p - vec2f(P[3].z, P[3].y)), pool);
  // le courant : tout glisse vers la chute
  let q = p - vec2f(t * 0.32, t * -0.09) * (1.0 - pool);
  let w = noise(vec3f(q.x * 0.9, t * 0.3, q.y * 0.9));
  let l = abs(noise(vec3f(q.x * 1.0 + w, t * 0.35 + 9.0, q.y * 1.7 - w)));
  let deep = mix(P[0].rgb, P[1].rgb, step(0.1, w) * 0.45);
  let line = 1.0 - smoothstep(0.022, 0.035, l);
  let ring = abs(shore - 0.3 - sin(t * 0.8) * 0.06 + w * 0.2);
  var foam = max(line * 0.6, (1.0 - smoothstep(0.03, 0.05, ring)) * 0.85);
  // ce que la chute remue
  let d = length(p - P[3].xy);
  let burst = fract(d * 1.1 - t * 0.6) + w * 0.4;
  foam = max(foam, pool * max(1.0 - smoothstep(0.1, 0.16, burst), 1.0 - smoothstep(0.45, 0.52, d + w * 0.4)));
  let c = mix(mix(deep, P[1].rgb, 1.0 - smoothstep(0.4, 0.85, shore + w * 0.3)), P[2].rgb, foam);
  let lit = mix(c * TINT, c, sunlight(v.world, vec3f(0.0, 1.0, 0.0), v.clip) * 0.8 + 0.2);
  // le ciel y pose un reflet là où les lampes l'éclairent
  return vec4f(lit + (c * 0.6 + 0.04) * lamplight(v.world, vec3f(0.0, 1.0, 0.0), 0.07), 1.0);
}
