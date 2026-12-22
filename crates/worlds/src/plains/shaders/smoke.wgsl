// Fumée : des boules qui grossissent et s'effacent par la trame. params[0] : source, taille ; params[1..2] : teintes
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
struct V { @builtin(position) clip: vec4f, @location(0) normal: vec3f, @location(1) world: vec3f, @location(2) age: f32, @location(3) hole: f32 }
@vertex fn vs(@location(0) q: vec3f, @location(1) nrm: vec3f, @location(8) a: vec4f) -> V {
  let t = now();
  let age = fract(t / 8.5 + a.x);
  let drift = pow(age, 1.5);
  let p = P[0].xyz + vec3f(drift * 1.7 + sin(age * 7.0 + t * 0.5) * 0.16 * age, age * 2.7, drift * 0.5 + cos(age * 6.0 + a.y * 6.0) * 0.12 * age) * P[0].w;
  let size = (age * 0.42 + 0.1) * (a.z * 0.4 + 0.8) * smoothstep(0.0, 0.06, age) * step(age * 8.5, grown() - 2.6) * P[0].w;
  let w = q * size * vec3f(1.0, 0.85, 1.0) + p;
  return V(clip(w), view_normal(nrm), w, age, smoothstep(0.35, 1.0, age));
}
@fragment fn fs(v: V) -> Out {
  if (!(bayer(v.clip) > v.hole)) { discard; }
  let n = normalize(v.normal);
  let w = normalize((vec4f(n, 0.0) * F.view).xyz);
  return Out(vec4f(lambert_with(mix(P[1].rgb, P[2].rgb, v.age), w, v.world, 1.0), 1.0), vec4f(n, 0.0));
}
