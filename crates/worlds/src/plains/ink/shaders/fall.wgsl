// La cascade : des filets d'encre et d'écume qui tombent. params[0..2] : eau, eau claire, écume
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
struct V { @builtin(position) clip: vec4f, @location(0) normal: vec3f, @location(1) world: vec3f, @location(2) uv: vec2f }
@vertex fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(2) uv: vec2f) -> V {
  let w = to_world(pos);
  return V(clip(w), (O.normal * vec4f(nrm, 0.0)).xyz, w, uv);
}
@fragment fn fs(v: V) -> @location(0) vec4f {
  let t = now();
  let drop = 1.0 - v.uv.y;
  let x = v.uv.x + noise(vec3f(v.uv.x * 6.0, drop * 1.5 - t * 1.2, 2.0)) * 0.05;
  let a = noise(vec3f(x * 9.0, drop * 1.3 - t * 1.7, 5.0));
  let b = abs(noise(vec3f(x * 15.0, drop * 1.0 - t * 2.1, 11.0)));
  let foot = smoothstep(0.7, 1.0, drop + a * 0.25);
  if (abs(v.uv.x - 0.5) > 0.47 + a * 0.05) { discard; }
  var c = mix(P[0].rgb, P[1].rgb, step(0.02, a));
  c = mix(c, P[2].rgb, max((1.0 - smoothstep(0.05, 0.08, b)) * 0.85, step(0.55, foot)));
  c = mix(c, P[2].rgb, 1.0 - smoothstep(0.03, 0.05, drop + a * 0.02));
  return vec4f(cel(c, normalize(v.normal + vec3f(0.6, 0.4, 0.0)), v.world, v.clip), 1.0);
}
