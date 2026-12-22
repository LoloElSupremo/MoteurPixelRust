// Le voile du portail : une spirale qui s'enroule. params[0..2] : trois teintes, du sombre au clair
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
struct V { @builtin(position) clip: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(2) uv: vec2f) -> V { return V(clip(to_world(pos)), uv); }
@fragment fn fs(v: V) -> Out {
  let q = v.uv * 2.0 - 1.0;
  let d = length(q);
  let t = now();
  let arm = fract(atan2(q.y, q.x) / (PI * 2.0) * 3.0 + d * 1.6 - t * 0.35);
  let ripple = fract(d * 3.0 + t * 0.5);
  var c = mix(P[0].rgb, P[1].rgb, step(0.45, arm));
  c = mix(c, P[2].rgb, step(0.8, arm) + step(0.88, ripple) * step(0.3, d));
  c = mix(P[2].rgb * 1.5, c, step(0.16 + sin(t * 2.0) * 0.03, d));
  return Out(vec4f(c * 1.6, 1.0), vec4f(0.0, 0.0, 1.0, 0.0));
}
