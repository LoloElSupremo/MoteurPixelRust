// Des aplats de couleur qui dérivent, avec un filet d'écume. params[0..2] : eau, eau claire, écume
@group(2) @binding(0) var<uniform> P: array<vec4f, 4>;
struct V { @builtin(position) clip: vec4f, @location(0) world: vec3f, @location(1) uv: vec2f }
@vertex fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(2) uv: vec2f) -> V {
  let w = to_world(pos);
  return V(clip(w), w, uv);
}
@fragment fn fs(v: V) -> @location(0) vec4f {
  let p = v.world.xz;
  let t = now();
  let w = noise(vec3f(p.x * 0.9, t * 0.3, p.y * 0.9));
  let l = abs(noise(vec3f(p.x * 1.3 + w, t * 0.35 + 9.0, p.y * 1.3 - w)));
  let away = length(v.uv - 0.5) * 2.0;
  let deep = mix(P[0].rgb, P[1].rgb, step(0.1, w) * 0.45);
  let line = 1.0 - smoothstep(0.022, 0.035, l);
  return vec4f(mix(mix(deep, P[1].rgb, smoothstep(0.55, 0.8, away)), P[2].rgb, line * 0.7), 1.0);
}
