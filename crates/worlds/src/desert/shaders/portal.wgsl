// Le voile du portail : du sable d'or qui s'enroule. params[0..2] : trois teintes, du sombre au clair
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
struct V { @builtin(position) clip: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(2) uv: vec2f) -> V { return V(clip(to_world(pos)), uv); }
@fragment fn fs(v: V) -> @location(0) vec4f {
  let q = (v.uv * 2.0 - 1.0) * vec2f(1.0, 1.3);
  let d = length(q);
  let t = now();
  let arm = fract(atan2(q.y, q.x) / 6.2831853 * 3.0 + d * 1.5 - t * 0.3 + noise(vec3f(q * 2.0, t * 0.3)) * 0.25);
  var c = mix(P[0].rgb, P[1].rgb, smoothstep(0.42, 0.45, arm));
  c = mix(c, P[2].rgb, smoothstep(0.76, 0.79, arm));
  c = mix(vec3f(1.0, 0.98, 0.9), c, smoothstep(0.17, 0.2, d + sin(t * 2.0) * 0.03));
  return vec4f(c * 1.15, 1.0);
}
