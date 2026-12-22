// Fumée de la cheminée : des boules qui grossissent et s'effacent par la trame.
struct V { @builtin(position) clip: vec4f, @location(0) normal: vec3f, @location(1) world: vec3f, @location(2) age: f32, @location(3) hole: f32 }
@vertex fn vs(@location(0) q: vec3f, @location(1) nrm: vec3f, @location(8) a: vec4f) -> V {
  let t = now();
  let age = fract(t / 8.5 + a.x);
  let drift = pow(age, 1.5);
  let p = vec3f(-0.5, 5.0, -2.67) + vec3f(
    drift * 1.7 + sin(age * 7.0 + t * 0.5) * 0.16 * age,
    age * 2.7,
    drift * 0.5 + cos(age * 6.0 + a.y * 6.0) * 0.12 * age);
  let size = (age * 0.42 + 0.1) * (a.z * 0.4 + 0.8) * smoothstep(0.0, 0.06, age) * step(age * 8.5, grown() - 2.6);
  let w = q * size * vec3f(1.0, 0.85, 1.0) + p;
  return V(clip(w), view_normal(nrm), w, age, smoothstep(0.35, 1.0, age));
}
@fragment fn fs(v: V) -> Out {
  if (!(bayer(v.clip) > v.hole)) { discard; }
  let n = normalize(v.normal);
  let c = mix(vec3f(0.6938717613, 0.5775804404, 0.6038273389), vec3f(1.0, 0.9215818672, 0.8069522577), v.age);
  let w = normalize((vec4f(n, 0.0) * F.view).xyz);
  return Out(vec4f(lambert_with(c, w, v.world, 1.0), 1.0), vec4f(n, 0.0));
}
