// Fumée et embruns : des boules cernées d'encre, qui gonflent puis se vident.
// params[0] : source, taille ; params[1..2] : teintes du bas et du haut ; [1].w : 1 pour des embruns
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
struct V { @builtin(position) clip: vec4f, @location(0) normal: vec3f, @location(1) world: vec3f, @location(2) age: f32 }
@vertex fn vs(@location(0) q: vec3f, @location(1) nrm: vec3f, @location(8) a: vec4f) -> V {
  let t = now();
  let spray = P[1].w;
  let life = mix(8.5, 1.1, spray);
  let age = fract(t / life + a.x + a.w * spray);
  let drift = pow(age, 1.5);
  let rise = vec3f(drift * 1.7 + sin(age * 7.0 + t * 0.5) * 0.16 * age, age * 2.7, drift * 0.5 + cos(age * 6.0 + a.y * 6.0) * 0.12 * age);
  let leap = vec3f(age * (0.15 + a.y * 0.6), age * (1.0 - age) * (1.1 + a.z), (a.y * a.z * 2.0 - 0.5 + a.w - 0.5) * (0.7 + age * 0.6));
  let full = mix(age * 0.42 + 0.1, 0.13, spray) * (a.z * 0.4 + 0.8) * smoothstep(0.0, 0.08, age) * (1.0 - smoothstep(0.55, 1.0, age));
  let size = full * step(age * life, grown() - 2.6) * P[0].w;
  let w = q * size * vec3f(1.0, 0.85, 1.0) + P[0].xyz + mix(rise, leap, spray) * P[0].w;
  return V(clip(w), nrm, w, age);
}
@fragment fn fs(v: V) -> @location(0) vec4f {
  let n = normalize(v.normal);
  let c = aplat(mix(P[1].rgb, P[2].rgb, v.age), n, v.world, v.clip);
  let edge = dot(n, normalize(eye() - v.world));
  return vec4f(mix(INK, c, smoothstep(0.24, 0.3, edge + P[1].w)), 1.0);
}
